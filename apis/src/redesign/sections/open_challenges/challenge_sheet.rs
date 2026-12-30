use super::challenge_entry::ChallengeEntry;
use crate::{
    common::{
        challenge_action_flags,
        challenge_displayed_color,
        color_choice_label,
        display_username,
        login_redirect_url,
        ChallengeViewerRole,
    },
    components::atoms::realtime_paused_notice::RealtimePausedNotice,
    hooks::clipboard_copy::use_clipboard_copy,
    i18n::*,
    providers::{ApiRequestsProvider, AuthContext, RealtimeGames},
    redesign::{
        parts::{game_meta_chips::GameMetaChips, player_label::PlayerLabel},
        primitives::{
            button::{Button, ButtonVariant},
            sheet::Sheet,
        },
    },
};
use hive_lib::{ColorChoice, GameType};
use leptos::prelude::*;
use leptos_router::hooks::use_navigate;
use shared_types::{ChallengeId, TimeMode};
use std::str::FromStr;

#[component]
pub fn ChallengeSheet(
    entry: Memo<Option<ChallengeEntry>>,
    selected: RwSignal<Option<ChallengeId>>,
) -> impl IntoView {
    let i18n = use_i18n();
    let open = RwSignal::new(false);
    Effect::new(move |_| open.set(entry.with(Option::is_some)));
    Effect::new(move |_| {
        if !open.get() {
            selected.set(None);
        }
    });
    view! {
        <Sheet
            open
            title=move || t_string!(i18n, game.challenge)
            close_label=move || t_string!(i18n, common.close)
        >
            {move || entry.get().map(|entry| view! { <ChallengeDetails entry open /> })}
        </Sheet>
    }
}

#[component]
fn ChallengeDetails(entry: ChallengeEntry, open: RwSignal<bool>) -> impl IntoView {
    let i18n = use_i18n();
    let api = expect_context::<ApiRequestsProvider>().0;
    let realtime = expect_context::<RealtimeGames>();
    let is_admin = expect_context::<AuthContext>().admin;
    let clipboard = use_clipboard_copy();
    let confirming_admin_cancel = RwSignal::new(false);
    let role = entry.role;
    let is_guest = role == ChallengeViewerRole::Anonymous;
    let (player, rating) = entry.player();
    let name = display_username(i18n, player.deleted, &player.username);
    let bot = player.bot;
    let ids = StoredValue::new(entry.group.challenge_ids.clone());
    let challenger = StoredValue::new(name.clone());
    let challenge = entry.group.challenge;
    let game_type = GameType::from_str(&challenge.game_type).unwrap_or_default();
    let color = StoredValue::new(challenge_displayed_color(&challenge, role));
    let time_mode = challenge.time_mode;
    let (rated, speed, clock) = (challenge.rated, challenge.speed, challenge.time_control());
    let challenge = StoredValue::new(challenge);
    let flags = Memo::new(move |_| {
        challenge.with_value(|challenge| {
            challenge_action_flags(challenge, role, is_admin.get().unwrap_or(false), true)
        })
    });
    let id = move || challenge.with_value(|challenge| challenge.challenge_id.clone());
    let cancel_all = move || {
        api.get().challenges_cancel(ids.get_value());
        open.set(false);
    };
    view! {
        <Show when=move || !is_guest && flags.get().accept>
            <p class="-mt-3 type-body">
                {move || {
                    t_string!(
                        i18n, redesign.challenge.accept_question, name = challenger.get_value()
                    )
                        .to_string()
                }}
            </p>
        </Show>
        <div class="flex gap-2 justify-between items-center">
            <PlayerLabel name rating bot />
            <span class="flex gap-1.5 items-center sm:gap-2 shrink-0">
                <GameMetaChips game_type rated speed clock />
            </span>
        </div>
        // A random colour is the usual case and goes without saying.
        <p class="empty:hidden type-small text-muted-foreground">
            {move || {
                color
                    .with_value(|color| {
                        (!matches!(color, ColorChoice::Random))
                            .then(|| {
                                format!(
                                    "{}: {}",
                                    t_string!(i18n, home.challenge_details.plays.title),
                                    color_choice_label(i18n, color),
                                )
                            })
                    })
            }}
        </p>
        <RealtimePausedNotice applies=time_mode == TimeMode::RealTime />
        <div class="flex flex-col gap-2">
            <Show when=move || is_guest>
                <Button on:click=move |_| {
                    use_navigate()(&untrack(login_redirect_url), Default::default());
                }>{move || t_string!(i18n, redesign.challenge.log_in)}</Button>
            </Show>
            <Show when=move || !is_guest && flags.get().accept>
                <Button variant=ButtonVariant::Outline on:click=move |_| open.set(false)>
                    {move || t_string!(i18n, common.cancel)}
                </Button>
                <Button
                    attr:disabled=move || realtime.blocks(time_mode)
                    on:click=move |_| {
                        api.get().challenge_accept(id());
                        open.set(false);
                    }
                >
                    {move || t_string!(i18n, common.accept)}
                </Button>
            </Show>
            <Show when=move || flags.get().copy_link>
                <Button on:click=move |_| {
                    let origin = window().location().origin().unwrap_or_default();
                    (clipboard.copy_text)(format!("{origin}/challenge/{}", id()));
                }>
                    {move || {
                        if clipboard.copied.get() {
                            t_string!(i18n, common.copied)
                        } else {
                            t_string!(i18n, home.challenge.copy_link)
                        }
                    }}
                </Button>
            </Show>
            <Show when=move || flags.get().cancel>
                <Button variant=ButtonVariant::Outline on:click=move |_| cancel_all()>
                    {move || t_string!(i18n, game.cancel_challenge)}
                </Button>
            </Show>
            <Show when=move || flags.get().decline>
                <Button variant=ButtonVariant::Outline on:click=move |_| cancel_all()>
                    {move || t_string!(i18n, common.decline)}
                </Button>
            </Show>
            <Show when=move || flags.get().admin_cancel>
                <Show
                    when=move || confirming_admin_cancel.get()
                    fallback=move || {
                        view! {
                            <Button
                                variant=ButtonVariant::Outline
                                on:click=move |_| confirming_admin_cancel.set(true)
                            >
                                {move || {
                                    t_string!(i18n, home.challenge_details.admin_cancel_title)
                                }}
                            </Button>
                        }
                    }
                >
                    <p role="status" class="text-center type-small">
                        {move || t_string!(i18n, home.challenge_details.admin_cancel_confirm)}
                    </p>
                    <Button variant=ButtonVariant::Outline on:click=move |_| cancel_all()>
                        {move || {
                            t_string!(i18n, home.challenge_details.admin_cancel_confirm_button)
                        }}
                    </Button>
                    <Button
                        variant=ButtonVariant::Outline
                        on:click=move |_| confirming_admin_cancel.set(false)
                    >
                        {move || {
                            t_string!(i18n, home.challenge_details.admin_cancel_dismiss_button)
                        }}
                    </Button>
                </Show>
            </Show>
        </div>
    }
}
