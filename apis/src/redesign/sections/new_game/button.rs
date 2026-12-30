use super::settings::{GameSettings, QuickSettings};
use crate::{
    common::{login_redirect_url, ChallengeAction},
    components::{atoms::realtime_paused_notice::RealtimePausedNotice, molecules::modal::Modal},
    i18n::*,
    pages::{challenge_bot::ChallengeBot, challenge_create::ChallengeCreate},
    providers::{
        challenge_params_cookie,
        ApiRequestsProvider,
        AuthContext,
        ChallengeParams,
        RealtimeGames,
    },
    redesign::{
        parts::speed_icon::SpeedIcon,
        primitives::{
            button::{Button, ButtonLink, ButtonSize, ButtonVariant},
            mask_icon::MaskIcon,
            sheet::Sheet,
        },
    },
};
use codee::string::FromToStringCodec;
use hive_lib::{ColorChoice, GameType};
use leptos::{ev, html::Dialog, prelude::*};
use leptos_icons::Icon;
use leptos_router::hooks::{use_navigate, use_query_map};
use leptos_use::{
    use_cookie_with_options,
    use_event_listener,
    use_timeout_fn,
    SameSite,
    UseCookieOptions,
    UseTimeoutFnReturn,
};
use reactive_stores::Store;
use shared_types::{ChallengeDetails, ChallengeVisibility, GameSpeed, TimeMode};

const PRESETS: [(i32, i32); 5] = [(1, 2), (3, 3), (5, 4), (10, 10), (20, 20)];
const DEFAULT_PRESET: usize = 0;
const PRESET_COOKIE: &str = "hg-new-game-preset";
const PRESET_MAX_AGE: i64 = 1000 * 60 * 60 * 24 * 365;

fn preset_speed((minutes, increment): (i32, i32)) -> GameSpeed {
    GameSpeed::from_base_increment(Some(minutes * 60), Some(increment))
}

#[component]
pub fn NewGameButton() -> impl IntoView {
    let i18n = use_i18n();
    let open = RwSignal::new(false);
    let auth = expect_context::<AuthContext>();
    let api = expect_context::<ApiRequestsProvider>().0;
    let realtime = expect_context::<RealtimeGames>();
    let params = expect_context::<Store<ChallengeParams>>();
    let (_, set_cookie) = challenge_params_cookie();
    // Remembered, so that Create never sends a time control picked by nobody.
    let (stored_preset, store_preset) = use_cookie_with_options::<usize, FromToStringCodec>(
        PRESET_COOKIE,
        UseCookieOptions::default()
            .same_site(SameSite::Lax)
            .max_age(PRESET_MAX_AGE)
            .path("/"),
    );
    let preset = RwSignal::new(DEFAULT_PRESET);
    Effect::new(move |_| {
        if let Some(stored) = stored_preset.get().filter(|stored| *stored < PRESETS.len()) {
            preset.set(stored);
        }
    });
    let query = use_query_map();
    Effect::new(move |_| {
        if query.with(|query| query.get("new").is_some()) {
            open.set(true);
        }
    });
    let editing = RwSignal::new(false);
    let choosing_time = RwSignal::new(false);
    let created = RwSignal::new(false);
    let UseTimeoutFnReturn {
        start: hide_toast, ..
    } = use_timeout_fn(move |_: ()| created.set(false), 4000.0);
    let draft = RwSignal::new(QuickSettings::read(params));
    Effect::new(move |_| {
        if !open.get() {
            editing.set(false);
            choosing_time.set(false);
        }
    });
    let custom_dialog = NodeRef::<Dialog>::new();
    let bot_dialog = NodeRef::<Dialog>::new();
    let _ = use_event_listener(custom_dialog, ev::close, move |_| {
        set_cookie.set(Some(params.get()));
    });
    let logged_in = move || auth.user.with(|user| user.is_some());
    let require_login = move || {
        use_navigate()(&untrack(login_redirect_url), Default::default());
    };
    let paused = Signal::derive(move || realtime.blocks(TimeMode::RealTime));
    let create = Callback::new(move |visibility: ChallengeVisibility| {
        if !logged_in() {
            require_login();
            return;
        }
        let preset = PRESETS[preset.get_untracked()];
        let (minutes, increment) = preset;
        let settings = QuickSettings::read(params);
        let rating = auth.user.with_untracked(|user| {
            user.as_ref()
                .map(|account| account.user.rating_for_speed(&preset_speed(preset)) as i32)
        });
        api.get()
            .challenge(ChallengeAction::Create(ChallengeDetails {
                rated: settings.rated,
                game_type: if settings.full {
                    GameType::MLP
                } else {
                    GameType::Base
                },
                visibility,
                opponent: None,
                color_choice: ColorChoice::Random,
                time_mode: TimeMode::RealTime,
                time_base: Some(minutes * 60),
                time_increment: Some(increment),
                band_upper: rating.and_then(|rating| settings.band_above(rating)),
                band_lower: rating.and_then(|rating| settings.band_below(rating)),
            }));
        open.set(false);
        created.set(true);
        hide_toast(());
    });
    let open_dialog = move |dialog: NodeRef<Dialog>| {
        if !logged_in() {
            require_login();
            return;
        }
        open.set(false);
        // The sheet closes in an effect. Opening after it keeps focus out of the closed sheet.
        request_animation_frame(move || {
            if let Some(dialog) = dialog.get_untracked() {
                let _ = dialog.show_modal();
            }
        });
    };
    view! {
        <Button
            attr:id="tutorial-new-game"
            size=ButtonSize::Floating
            class="fixed right-4 z-30 bottom-[calc(63px+0.75rem+env(safe-area-inset-bottom))] xl:right-[calc((100vw-72rem)/2+0.75rem)]"
            on:click=move |_| open.set(true)
        >
            <MaskIcon src="/assets/redesign/icons/new-game.svg" />
            {move || t_string!(i18n, redesign.new_game.title)}
        </Button>
        <Show when=move || created.get()>
            <p
                role="status"
                class="flex fixed inset-x-8 z-50 gap-2 justify-center items-center mx-auto max-w-sm rounded-md border toast-in h-[34px] top-[calc(56px+env(safe-area-inset-top))] border-border bg-popover text-foreground type-small"
            >
                <Icon icon=icondata_lu::LuCircleCheck attr:class="size-4" />
                {move || t_string!(i18n, redesign.new_game.created)}
            </p>
        </Show>
        <Sheet
            open
            title=move || {
                if choosing_time.get() {
                    t_string!(i18n, redesign.new_game.time_control)
                } else if editing.get() {
                    t_string!(i18n, redesign.settings.title)
                } else {
                    t_string!(i18n, redesign.new_game.title)
                }
            }
            close_label=move || t_string!(i18n, common.close)
        >
            <RealtimePausedNotice />
            <Show when=move || choosing_time.get()>
                <p class="-mt-4 type-body text-muted-foreground">
                    {move || t_string!(i18n, redesign.new_game.time_hint)}
                </p>
                <div class="grid gap-2">
                    {PRESETS
                        .iter()
                        .enumerate()
                        .map(|(index, (minutes, increment))| {
                            view! {
                                <Button
                                    variant=ButtonVariant::Outline
                                    class="h-9 aria-pressed:bg-muted"
                                    attr:aria-pressed=move || (preset.get() == index).to_string()
                                    on:click=move |_| {
                                        preset.set(index);
                                        store_preset.set(Some(index));
                                        choosing_time.set(false);
                                    }
                                >
                                    <SpeedIcon speed=preset_speed((*minutes, *increment)) />
                                    {format!("{minutes} + {increment}")}
                                </Button>
                            }
                        })
                        .collect_view()}
                    <Button
                        variant=ButtonVariant::Outline
                        on:click=move |_| choosing_time.set(false)
                    >
                        {move || t_string!(i18n, common.cancel)}
                    </Button>
                </div>
            </Show>
            <Show
                when=move || editing.get() && !choosing_time.get()
                fallback=move || {
                    view! {
                        <Show when=move || !choosing_time.get()>
                            <div class="flex flex-col gap-2">
                                <div class="flex gap-2">
                                    <Button
                                        variant=ButtonVariant::Outline
                                        class="flex-1 h-10"
                                        attr:aria-label=move || {
                                            t_string!(i18n, redesign.new_game.time_control)
                                        }
                                        on:click=move |_| choosing_time.set(true)
                                    >
                                        {move || {
                                            let (minutes, increment) = PRESETS[preset.get()];
                                            view! {
                                                <SpeedIcon speed=preset_speed((minutes, increment)) />
                                                {format!("{minutes} + {increment}")}
                                            }
                                        }}
                                    </Button>
                                    <Button
                                        variant=ButtonVariant::Outline
                                        class="px-0 w-10 h-10"
                                        attr:aria-label=move || {
                                            t_string!(i18n, redesign.settings.title)
                                        }
                                        on:click=move |_| {
                                            draft.set(QuickSettings::read(params));
                                            editing.set(true);
                                        }
                                    >
                                        <Icon
                                            icon=icondata_lu::LuEllipsisVertical
                                            attr:class="size-4"
                                        />
                                    </Button>
                                </div>
                                <Button
                                    attr:disabled=paused
                                    on:click=move |_| create.run(ChallengeVisibility::Public)
                                >
                                    {move || t_string!(i18n, redesign.new_game.create)}
                                </Button>
                            </div>
                            <div class="flex flex-col gap-2">
                                <Button
                                    variant=ButtonVariant::Outline
                                    class="h-9"
                                    on:click=move |_| open_dialog(bot_dialog)
                                >
                                    <Icon icon=icondata_lu::LuCpu attr:class="size-4" />
                                    {move || t_string!(i18n, redesign.new_game.play_bot)}
                                </Button>
                                <Button
                                    variant=ButtonVariant::Outline
                                    class="h-9"
                                    attr:disabled=paused
                                    on:click=move |_| create.run(ChallengeVisibility::Private)
                                >
                                    <Icon icon=icondata_lu::LuContact attr:class="size-4" />
                                    {move || t_string!(i18n, redesign.new_game.friend)}
                                </Button>
                                <ButtonLink
                                    href="/tournaments"
                                    variant=ButtonVariant::Outline
                                    class="h-9"
                                >
                                    <Icon icon=icondata_lu::LuTrophy attr:class="size-4" />
                                    {move || t_string!(i18n, common.tournaments)}
                                </ButtonLink>
                                <Button
                                    variant=ButtonVariant::Outline
                                    class="h-9"
                                    on:click=move |_| open_dialog(custom_dialog)
                                >
                                    <MaskIcon src="/assets/redesign/icons/new-game.svg" />
                                    {move || t_string!(i18n, redesign.new_game.custom)}
                                </Button>
                            </div>
                        </Show>
                    }
                }
            >
                <GameSettings
                    draft
                    rating=Signal::derive(move || {
                        let speed = preset_speed(PRESETS[preset.get()]);
                        auth.user
                            .with(|user| {
                                user.as_ref()
                                    .map(|account| account.user.rating_for_speed(&speed) as i32)
                            })
                    })
                    on_cancel=move |()| editing.set(false)
                    on_save=move |()| {
                        draft.get_untracked().write(params);
                        set_cookie.set(Some(params.get_untracked()));
                        editing.set(false);
                    }
                />
            </Show>
        </Sheet>
        <Modal dialog_el=custom_dialog aria_label=move || t_string!(i18n, redesign.new_game.custom)>
            <div class="hg-skin">
                <ChallengeCreate />
            </div>
        </Modal>
        <Modal dialog_el=bot_dialog aria_label=move || t_string!(i18n, common.play_bot)>
            <div class="hg-skin">
                <ChallengeBot />
            </div>
        </Modal>
    }
}
