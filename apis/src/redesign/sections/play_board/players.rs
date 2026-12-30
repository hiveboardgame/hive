use crate::{
    common::{CurrentConfirm, MoveConfirm},
    components::{
        atoms::{profile_link::ProfileLink, rating::Rating, status_indicator::StatusIndicator},
        molecules::{live_timer::LiveTimer, rating_and_change::RatingAndChangeDynamic},
    },
    i18n::*,
    providers::{
        game_state::{GameStateStore, GameStateStoreFields},
        timer::TimerSignal,
        ApiRequestsProvider,
    },
    redesign::parts::avatar::Avatar,
    responses::UserResponse,
};
use hive_lib::{Color, GameStatus};
use leptos::prelude::*;
use leptos_icons::Icon;
use shared_types::{GameSpeed, TimeMode};

fn use_player(side: Signal<Color>) -> Memo<Option<UserResponse>> {
    let game_response = expect_context::<GameStateStore>().game_response();
    Memo::new(move |_| {
        let side = side.get();
        game_response.with(|game| {
            game.as_ref().map(|game| match side {
                Color::White => game.white_player.clone(),
                Color::Black => game.black_player.clone(),
            })
        })
    })
}

fn use_to_move(side: Signal<Color>) -> Memo<bool> {
    let game_state = expect_context::<GameStateStore>();
    let state = game_state.state();
    let timer = expect_context::<TimerSignal>().signal;
    Memo::new(move |_| {
        let side = side.get();
        let clock_runs = timer.with(|timer| {
            timer.ordinary_clock_running && (side == Color::White) == timer.turn.is_multiple_of(2)
        });
        clock_runs
            || state.with(|state| {
                state.game_status == GameStatus::InProgress && state.turn_color == side
            })
    })
}

/// The rating this game is played at, its change once over, and a berserk mark.
#[component]
fn PlayerRating(side: Signal<Color>) -> impl IntoView {
    let i18n = use_i18n();
    let game_state = expect_context::<GameStateStore>();
    let game_response = game_state.game_response();
    let finished = game_state.is_finished();
    let player = use_player(side);
    let current = move || {
        let speed = game_response.with(|game| {
            game.as_ref().map(|game| match game.speed {
                GameSpeed::Untimed => GameSpeed::Correspondence,
                speed => speed,
            })
        })?;
        player.with(|player| player.as_ref()?.ratings.get(&speed).cloned())
    };
    let berserked = move || {
        let side = side.get();
        game_response.with(|game| {
            game.as_ref().is_some_and(|game| match side {
                Color::White => game.white_berserked,
                Color::Black => game.black_berserked,
            })
        })
    };
    view! {
        <span class="flex gap-1 items-center type-small">
            <Show
                when=move || finished.get()
                fallback=move || {
                    view! {
                        <span class="opacity-70">
                            {move || {
                                current()
                                    .map(|rating| {
                                        view! {
                                            <Rating value=rating.rating certainty=rating.certainty />
                                        }
                                    })
                            }}
                        </span>
                    }
                }
            >
                <span class="flex gap-1 items-center [&>p]:m-0">
                    {move || view! { <RatingAndChangeDynamic side=side.get() /> }}
                </span>
            </Show>
            <Show when=berserked>
                <span
                    role="img"
                    aria-label=move || t_string!(i18n, tournaments.ui.berserked)
                    title=move || t_string!(i18n, tournaments.ui.berserked)
                >
                    <Icon icon=icondata_bs::BsLightningFill attr:class="text-amber-400 size-3" />
                </span>
            </Show>
        </span>
    }
}

#[component]
fn Clock(side: Signal<Color>) -> impl IntoView {
    let timer = expect_context::<TimerSignal>().signal;
    let timed = Memo::new(move |_| {
        timer.with(|timer| {
            matches!(
                timer.time_mode,
                TimeMode::Correspondence | TimeMode::RealTime
            )
        })
    });
    view! {
        <Show
            when=move || timed.get()
            fallback=|| view! { <Icon icon=icondata_bi::BiInfiniteRegular attr:class="size-5" /> }
        >
            <span class="[&>div]:!px-1 [&>div]:rounded-md [&>div]:!font-heading [&>div]:!text-[length:inherit] [&>div]:!resize-none">
                <LiveTimer side compact=true />
            </span>
        </Show>
    }
}

#[component]
pub fn OpponentCard(side: Signal<Color>) -> impl IntoView {
    let player = use_player(side);
    let to_move = use_to_move(side);
    view! {
        <div
            data-game-player-color=move || side.get().to_string()
            class="flex items-center h-11 shrink-0"
        >
            {move || {
                player
                    .get()
                    .map(|player| {
                        view! {
                            <Avatar
                                name=player.username.clone()
                                bot=player.bot
                                class="rounded-r-none rounded-l-xl size-[42px]"
                            />
                            <span
                                class="flex flex-col justify-center px-1 h-[42px] min-w-[85px]"
                                class=("bg-(--hg-turn)", move || to_move.get())
                                class=("text-white", move || to_move.get())
                            >
                                <span class="flex gap-0.5 items-center w-0 min-w-full type-small">
                                    <StatusIndicator
                                        username=player.username.clone()
                                        deleted=player.deleted
                                        show_unknown=false
                                    />
                                    <ProfileLink
                                        patreon=player.patreon
                                        username=player.username.clone()
                                        bot=player.bot
                                        chat_muted=player.chat_muted
                                        deleted=player.deleted
                                        extend_tw_classes="truncate min-w-0"
                                    />
                                </span>
                                <span class="flex gap-1 justify-between items-baseline">
                                    <PlayerRating side />
                                    <span class="text-base tabular-nums leading-5 font-heading">
                                        <Clock side />
                                    </span>
                                </span>
                            </span>
                        }
                    })
            }}
        </div>
    }
}

/// With clock confirmation, pressing this plays the selected move.
#[component]
pub fn OwnClock(
    side: Signal<Color>,
    player_color: Memo<Color>,
    #[prop(into)] named: Signal<bool>,
) -> impl IntoView {
    let game_state = expect_context::<GameStateStore>();
    let current_confirm = expect_context::<CurrentConfirm>().0;
    let api = expect_context::<ApiRequestsProvider>().0;
    let player = use_player(side);
    let to_move = use_to_move(side);
    let confirms = move || {
        side.get() == player_color.get()
            && current_confirm.get() == MoveConfirm::Clock
            && game_state.is_move_allowed(false)
    };
    view! {
        <button
            type="button"
            id="timer"
            data-game-player-color=move || side.get().to_string()
            class="flex gap-2 items-center pr-3.5 pl-1 h-11 rounded-3xl outline-none focus-visible:ring-2 glass focus-visible:ring-ring"
            class=("!bg-(--hg-turn)", move || to_move.get())
            class=("text-white", move || to_move.get())
            class=("cursor-pointer", confirms)
            on:click=move |_| {
                if confirms() {
                    game_state.move_active(None, api.get_untracked());
                }
            }
        >
            {move || {
                player
                    .get()
                    .map(|player| {
                        view! { <Avatar name=player.username bot=player.bot class="size-9" /> }
                    })
            }}
            <span class="flex flex-col items-start leading-tight">
                <Show when=move || named.get()>
                    <span class="flex gap-1 items-center max-w-40 type-micro">
                        <span class="truncate">
                            {move || {
                                player
                                    .with(|player| {
                                        player.as_ref().map(|player| player.username.clone())
                                    })
                            }}
                        </span>
                        <PlayerRating side />
                    </span>
                </Show>
                <span class="text-2xl font-semibold tabular-nums leading-7 font-heading">
                    <Clock side />
                </span>
            </span>
        </button>
    }
}
