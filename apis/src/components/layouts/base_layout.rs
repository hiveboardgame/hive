use crate::{
    components::{
        atoms::{og::OG, tile_definitions::TileDefinitions, title::Title},
        molecules::{
            alert::Alert,
            hex_grid::HexGridDefinitions,
            install_nudge::InstallNudge,
            tournament_ready_popup::TournamentReadyPopup,
            web_push_nudge::WebPushNudge,
        },
        organisms::{footer::Footer, header::Header},
    },
    hooks::{
        install_nudge::use_install_nudge_active,
        reload_on_new_release::{use_reload_on_new_release, UpdateAvailable},
        site_footer::SiteFooter,
        sync_user_locale::use_sync_user_locale,
        web_push_nav_listener::use_web_push_nav_listener,
        web_push_reconcile::use_web_push_reconcile,
    },
    hydration::hydration_ready,
    i18n::{t, use_i18n},
    providers::{
        game_state::{GameStateStore, GameStateStoreFields},
        refocus::RefocusSignal,
        websocket::{ConnectionReadyState, WebsocketContext},
        AuthContext,
        Config,
        PingContext,
        UpdateNotifier,
        FRESH_WINDOW_SECS,
    },
    redesign::{
        routes::{has_phone_board, is_redesigned},
        sections::bottom_nav::BottomNav,
    },
};
use cfg_if::cfg_if;
use chrono::Utc;
use hive_lib::GameControl;
use leptos::prelude::*;
use leptos_meta::*;
use leptos_router::hooks::use_location;
use leptos_use::{use_interval_fn, use_media_query, use_window_focus, utils::Pausable};

cfg_if! { if #[cfg(not(feature = "ssr"))] {
    use leptos_use::utils::IS_IOS;
    use std::sync::RwLock;
    use web_sys::js_sys::Function;

    static IOS_WORKAROUND: RwLock<bool> = RwLock::new(false);
}}

#[derive(Clone)]
pub struct ControlsSignal {
    pub hidden: RwSignal<bool>,
    pub notify: Signal<bool>,
}

#[derive(Clone, Copy)]
pub struct OrientationSignal {
    pub orientation_vertical: Signal<bool>,
    pub height_lock: RwSignal<Option<f64>>,
    /// Portrait and below Tailwind's `sm`: where the new board layouts apply.
    pub phone: Signal<bool>,
}

#[component]
pub fn BaseLayout(children: ChildrenFn) -> impl IntoView {
    let i18n = use_i18n();
    let config = expect_context::<Config>().0;
    let ping = expect_context::<PingContext>();
    let ws = expect_context::<WebsocketContext>();
    let ws_ready = ws.ready_state;
    let auth_context = expect_context::<AuthContext>();
    let gamestate = expect_context::<GameStateStore>();
    let mut refocus = expect_context::<RefocusSignal>();
    let update_notifier = expect_context::<UpdateNotifier>();
    let orientation_vertical = use_media_query("(orientation: portrait), (max-width: 640px)");
    let phone = use_media_query("(orientation: portrait) and (max-width: 639px)");
    provide_context(OrientationSignal {
        phone,
        orientation_vertical,
        height_lock: RwSignal::new(None),
    });
    use_sync_user_locale();
    let update_available = use_reload_on_new_release();
    provide_context(UpdateAvailable(update_available));
    let pathname = use_location().pathname;
    let redesigned_page = Memo::new(move |_| pathname.with(|path| is_redesigned(path)));
    // The bottom bar is there too, so nudges have to clear it.
    let has_bottom_bar =
        Memo::new(move |_| redesigned_page.get() || pathname.with(|path| path == "/tournaments"));
    let board_page = Memo::new(move |_| pathname.with(|path| has_phone_board(path)));
    // The tutorial frames a page without scripts, so it never hydrates: show the
    // server's markup, without the chrome around it.
    let page_preview = Memo::new(move |_| pathname.with(|path| path == "/tutorial/page-preview"));
    use_web_push_nav_listener();
    use_web_push_reconcile();
    let install_nudge_active = use_install_nudge_active();

    #[cfg(not(feature = "ssr"))]
    {
        if *IS_IOS {
            if let Ok(mut ios_workaround) = IOS_WORKAROUND.write() {
                if !*ios_workaround {
                    *ios_workaround = true;
                    if let Some(body) = document().body() {
                        let children = body.children();
                        for i in 0..children.length() {
                            let _ = children
                                .get_with_index(i)
                                .expect("checked index")
                                .add_event_listener_with_callback("click", &Function::default());
                        }
                    }
                }
            }
        }
    }

    let user_color = gamestate.user_color_as_signal(auth_context.identity);
    let pending_game_control = gamestate.game_control_pending();
    let has_gamecontrol = Memo::new(move |_| {
        if let Some(color) = user_color() {
            let opp_color = color.opposite_color();
            matches!(
                pending_game_control.get(),
                Some(GameControl::TakebackRequest(color) | GameControl::DrawOffer(color)) if color == opp_color
            )
        } else {
            false
        }
    });
    let hide_controls = ControlsSignal {
        hidden: RwSignal::new(true),
        notify: has_gamecontrol.into(),
    };

    provide_context(hide_controls);

    let site_footer = SiteFooter::provide();

    let hydrated = hydration_ready();

    let focused = use_window_focus();
    let _ = Effect::watch(
        focused,
        move |focused, _, _| {
            if *focused {
                refocus.refocus();
            } else {
                refocus.unfocus();
            }
        },
        true,
    );

    // Zombie-socket detector: socket says Open but we haven't seen a
    // server ping in a while. Force a fresh connection — but only with a
    // backoff between attempts and a grace window after each reopen, so a
    // server-wide ping hiccup doesn't cause every visible client to
    // reconnect every tick in lockstep.
    const REOPEN_MIN_GAP_MS: i64 = 500;
    const REOPEN_MAX_GAP_MS: i64 = 30_000;
    const REOPEN_JITTER_MAX_MS: i64 = 500;
    let last_reopen_at = StoredValue::new(None::<chrono::DateTime<Utc>>);
    let next_reopen_gap_ms = StoredValue::new(REOPEN_MIN_GAP_MS);
    let Pausable { .. } = use_interval_fn(
        move || {
            let ws = ws.clone();
            // Untracked: this closure runs on a 1Hz timer, not as a reactive
            // effect. Subscribing to ws_ready/last_updated would re-fire the
            // body on every state transition, double-triggering the detector.
            if ws_ready.get_untracked() != ConnectionReadyState::Open {
                // Connecting/Closing/Closed: let the WS provider's own
                // backoff handle it. Don't reset our own state — if we're
                // mid-reopen we want the cooldown to keep growing on
                // sustained failure.
                return;
            }
            let now = Utc::now();
            let last_ping = ping.last_updated.get_untracked();
            let stale = now.signed_duration_since(last_ping).num_seconds() >= FRESH_WINDOW_SECS;
            if !stale {
                // Re-arm the backoff only when freshness comes from a *real*
                // server ping. After a reopen we synthetically advance
                // last_updated to grant a grace window, and that artificial
                // freshness must not reset the backoff — otherwise sustained
                // failures keep retrying at MIN_GAP because every other tick
                // looks fresh.
                let real_ping_seen = match last_reopen_at.get_value() {
                    Some(t_reopen) => last_ping > t_reopen,
                    None => true,
                };
                if real_ping_seen {
                    next_reopen_gap_ms.set_value(REOPEN_MIN_GAP_MS);
                }
                return;
            }
            // Jitter spreads simultaneous reopens across clients during a
            // server-wide hiccup so we don't thunder-herd the reconnect.
            let jitter = (web_sys::js_sys::Math::random() * REOPEN_JITTER_MAX_MS as f64) as i64;
            let required_gap = next_reopen_gap_ms.get_value() + jitter;
            if let Some(prev) = last_reopen_at.get_value() {
                if now.signed_duration_since(prev).num_milliseconds() < required_gap {
                    return;
                }
            }
            ws.open();
            last_reopen_at.set_value(Some(now));
            // Grace window: the just-reopened socket needs FRESH_WINDOW_SECS
            // to receive its first server ping; without this bump, the next
            // staleness check fires immediately on stale `last_updated`.
            ping.mark_active();
            let new_gap = (next_reopen_gap_ms.get_value() * 2).min(REOPEN_MAX_GAP_MS);
            next_reopen_gap_ms.set_value(new_gap);
        },
        1000,
    );
    let manifest_href = format!(
        "/manifest.webmanifest?lang={}",
        untrack(move || i18n.get_locale())
    );
    // Link's href is static in leptos_meta; update the existing head element on locale changes.
    #[cfg(not(feature = "ssr"))]
    Effect::new(move |_| {
        let href = format!("/manifest.webmanifest?lang={}", i18n.get_locale());
        if let Ok(Some(manifest)) = document().query_selector("link[rel=manifest]") {
            let _ = manifest.set_attribute("href", &href);
        }
    });
    view! {
        <Title />
        <OG />
        <Link rel="manifest" href=manifest_href />
        <Html attr:class=move || {
            config
                .with(|cfg| match cfg.prefers_dark {
                    true => "dark",
                    false => "",
                })
        } />

        <Body />
        <TileDefinitions />
        <HexGridDefinitions />
        <p
            role="status"
            class="my-8 mx-auto text-center"
            class:hidden=move || hydrated.get() || page_preview.get()
        >
            {t!(i18n, common.loading)}
        </p>
        <div class=move || {
            let display = if hydrated.get() || page_preview.get() { "flex" } else { "hidden" };
            format!(
                "flex-col w-full min-h-screen standalone:min-h-[var(--app-height)] text-xs sm:text-sm touch-manipulation ui-app-background {display}",
            )
        }>
            <Show when=move || !redesigned_page.get() && !page_preview.get()>
                // The phone board screens have no header. CSS, so SSR renders the same.
                <div class=move || { if board_page.get() { "max-sm:portrait:hidden" } else { "" } }>
                    <Header update_available />
                </div>
            </Show>
            <Alert />
            // Not redesigned yet, but reached from the bottom bar, which must not vanish.
            <Show when=move || pathname.with(|path| path == "/tournaments")>
                <div class="order-last lg:hidden h-[63px] shrink-0"></div>
                <div class="lg:hidden font-body text-foreground">
                    <BottomNav />
                </div>
            </Show>
            <InstallNudge active=install_nudge_active redesigned=has_bottom_bar />
            <WebPushNudge install_nudge_active=install_nudge_active redesigned=has_bottom_bar />
            <TournamentReadyPopup ready_signal=update_notifier.tournament_ready />
            <Show when=move || { !page_preview.get() && ws_ready() != ConnectionReadyState::Open }>
                <div class="flex absolute top-1/2 left-1/2 gap-2 items-center -translate-x-1/2 -translate-y-1/2 z-[60]">
                    <div class="rounded-full border-t-2 border-b-2 border-blue-500 animate-spin size-10"></div>
                    <div class="text-lg font-bold text-ladybug-red">
                        {t!(i18n, common.connecting)}
                    </div>
                </div>
            </Show>
            <main class=move || {
                if site_footer.is_shown() { "flex flex-1 flex-col" } else { "" }
            }>{children()}</main>
            <Show when=move || site_footer.is_shown()>
                <Footer />
            </Show>
        </div>
    }
}
