use super::{
    chat::{ChatButton, ChatToast},
    game_ended::GameEnded,
    menu::PlayMenu,
    players::{OpponentCard, OwnClock},
    requests::PendingRequest,
};
use crate::{
    common::{CurrentConfirm, MoveConfirm},
    components::{
        atoms::{next_game_button::NextGameButton, realtime_paused_notice::RealtimePausedNotice},
        layouts::base_layout::ControlsSignal,
        molecules::{
            arena_berserk_button::ArenaBerserkButton,
            arena_opening_deadline::ArenaOpeningDeadline,
            play_history_button::HistoryButton,
        },
        organisms::{
            board::BoardRecenter,
            reserve::{Alignment, Reserve},
        },
    },
    hiveground::HivegroundInteraction,
    hooks::{
        finished_game::{use_finished_game_actions, FinishedGameActions},
        history_nav::PlayHistoryNavigation,
    },
    i18n::*,
    providers::{
        game_state::{GameStateStore, GameStateStoreFields},
        games::GamesSignal,
    },
    redesign::{
        primitives::{
            button::{Button, ButtonVariant},
            float_button::{FloatButton, FLOAT_BUTTON_CLASS},
        },
        sections::board_settings::RememberedSettings,
    },
};
use hive_lib::{Board as HiveBoard, Color};
use leptos::prelude::*;
use leptos_icons::Icon;
use shared_types::TimeMode;

/// The phone game screen: the board fills it and everything else floats above.
#[component]
pub fn PlayBoard(
    player_color: Memo<Color>,
    user_is_player: Signal<bool>,
    interaction: HivegroundInteraction,
    history_board: Memo<HiveBoard>,
    children: Children,
) -> impl IntoView {
    let i18n = use_i18n();
    let game_state = expect_context::<GameStateStore>();
    let controls = expect_context::<ControlsSignal>();
    let games = expect_context::<GamesSignal>();
    let recenter = expect_context::<BoardRecenter>().0;
    provide_context(RememberedSettings::default());
    let flipped = RwSignal::new(false);
    let finished = game_state.is_finished();
    // Players keep their own clock and reserve at the bottom while they still have to move.
    // Confirming by clock needs their own clock down here, so it pins the board.
    let current_confirm = expect_context::<CurrentConfirm>().0;
    let can_flip = Signal::derive(move || {
        finished.get() || !user_is_player.get() || current_confirm.get() != MoveConfirm::Clock
    });
    let bottom_color = Signal::derive(move || {
        if flipped.get() && can_flip.get() {
            player_color.get().opposite_color()
        } else {
            player_color.get()
        }
    });
    let top_color = Signal::derive(move || bottom_color.get().opposite_color());
    // Unset, the move buttons follow the game: there once it is over or history is open.
    let nav_choice = RwSignal::new(None::<bool>);
    let show_nav = Signal::derive(move || {
        nav_choice
            .get()
            .unwrap_or_else(|| finished.get() || !controls.hidden.get())
    });
    let result_open = RwSignal::new(false);
    let menu_open = RwSignal::new(false);
    let chat_open = RwSignal::new(false);
    // The component stays mounted when moving on to the next game.
    let route_game = game_state.game_id();
    Effect::watch(
        move || route_game.get(),
        move |_, _, _| {
            flipped.set(false);
            nav_choice.set(None);
            menu_open.set(false);
            chat_open.set(false);
        },
        false,
    );
    // The result pops up when the game ends while being watched, not when an old game is opened.
    let game_id = game_state.game_id();
    Effect::watch(
        move || (game_id.get(), finished.get()),
        move |(id, is_finished), previous, _| {
            let just_ended = *is_finished
                && previous
                    .is_some_and(|(previous_id, was_finished)| previous_id == id && !was_finished);
            // A first load reports the game as running before its response arrives.
            let watched = game_state.state().with_untracked(|state| state.turn > 0);
            result_open.set(just_ended && watched);
            if just_ended {
                menu_open.set(false);
            }
        },
        false,
    );
    view! {
        <div class="overflow-hidden relative h-full hg-board-screen font-body text-foreground">
            <div class="flex absolute inset-0 flex-col">{children()}</div>

            <div class="flex absolute inset-x-2 z-20 flex-col gap-2 pointer-events-none top-[calc(0.5rem+env(safe-area-inset-top))]">
                <div class="flex gap-2 items-start pointer-events-auto">
                    <a
                        href="/"
                        class=format!("{FLOAT_BUTTON_CLASS} no-link-style")
                        aria-label=move || t_string!(i18n, redesign.board.back)
                    >
                        <Icon icon=icondata_lu::LuChevronLeft attr:class="size-6" />
                    </a>
                    // One bar for the opponent, so that their pieces leave the corner to the way back.
                    <div class="flex overflow-hidden flex-1 items-center min-w-0 h-11 rounded-xl glass">
                        <OpponentCard side=top_color />
                        <div class="flex-1 min-w-0 h-full">
                            <Reserve
                                alignment=Alignment::Overlapped
                                color=top_color
                                interaction
                                history_board
                            />
                        </div>
                    </div>
                </div>
            </div>
            <div class="flex absolute left-2 z-20 flex-col gap-2 items-start pointer-events-none top-[calc(3.75rem+env(safe-area-inset-top))] hg-next-games">
                <NextGameButton time_mode=TimeMode::RealTime games />
                <NextGameButton time_mode=TimeMode::Correspondence games />
                <NextGameButton time_mode=TimeMode::Untimed games />
            </div>

            <div class="flex absolute inset-x-2 z-20 flex-col gap-2 pointer-events-none bottom-[calc(0.375rem+env(safe-area-inset-bottom))]">
                <Show when=move || game_state.realtime_start_blocked() && !finished.get()>
                    <div class="pointer-events-auto">
                        <RealtimePausedNotice />
                    </div>
                </Show>
                <ArenaOpeningDeadline class="self-center w-max rounded-md max-w-[90%]" />
                <PendingRequest />
                <ChatToast open=chat_open />
                <div class="flex justify-between items-end">
                    // Beside the button column, so that neither pushes the other up the board.
                    <div class="flex flex-col flex-1 gap-2 items-start min-w-0">
                        <Show when=move || finished.get() && !result_open.get()>
                            <div class="self-center">
                                <FinishedShortcuts user_is_player result_open />
                            </div>
                        </Show>
                        <Show when=move || show_nav.get()>
                            <div class="flex gap-2 self-center *:pointer-events-auto hg-nav-row">
                                <HistoryButton action=PlayHistoryNavigation::First chevrons=true />
                                <HistoryButton
                                    action=PlayHistoryNavigation::Previous
                                    chevrons=true
                                />
                                <HistoryButton action=PlayHistoryNavigation::Next chevrons=true />
                                <HistoryButton action=PlayHistoryNavigation::Last chevrons=true />
                            </div>
                        </Show>
                        <div class="flex gap-2 items-center pointer-events-auto">
                            <OwnClock
                                side=bottom_color
                                player_color
                                named=Signal::derive(move || !user_is_player.get())
                            />
                            <ArenaBerserkButton compact=true />
                        </div>
                    </div>
                    <div class="flex flex-col gap-2 pointer-events-auto">
                        <FloatButton
                            label=move || t_string!(i18n, redesign.board.more)
                            expanded=Signal::derive(move || menu_open.get())
                            on_press=move |()| menu_open.update(|open| *open = !*open)
                        >
                            <Icon icon=icondata_lu::LuEllipsisVertical attr:class="size-6" />
                        </FloatButton>
                        <ChatButton open=chat_open />
                        <FloatButton
                            label=move || t_string!(i18n, redesign.board.recenter)
                            on_press=move |()| recenter.notify()
                        >
                            <Icon icon=icondata_lu::LuLocateFixed attr:class="size-6" />
                        </FloatButton>
                    </div>
                </div>
                <div class="flex justify-center p-0.5 rounded-xl pointer-events-auto h-[4.5rem] glass">
                    <Reserve
                        alignment=Alignment::FixedRow
                        color=bottom_color
                        interaction
                        history_board
                    />
                </div>
            </div>
            <PlayMenu
                open=menu_open
                user_is_player
                can_flip
                flipped
                show_nav
                on_nav=move |on| nav_choice.set(Some(on))
                on_result=move |()| result_open.set(true)
            />
            <GameEnded open=result_open />
        </div>
    }
}

#[component]
fn FinishedShortcuts(user_is_player: Signal<bool>, result_open: RwSignal<bool>) -> impl IntoView {
    let i18n = use_i18n();
    let game_response = expect_context::<GameStateStore>().game_response();
    let casual_or_rated = move || {
        game_response.with(|game| game.as_ref().is_some_and(|game| game.tournament.is_none()))
    };
    let FinishedGameActions {
        rematch,
        rematch_offered_to_me,
        realtime_blocked,
        ..
    } = use_finished_game_actions();
    view! {
        <div class="flex gap-2 justify-center">
            <Button
                variant=ButtonVariant::Outline
                class="rounded-full pointer-events-auto glass"
                on:click=move |_| result_open.set(true)
            >
                {move || t_string!(i18n, redesign.board.result)}
            </Button>
            <Show when=move || {
                user_is_player.get() && casual_or_rated() && rematch_offered_to_me.get()
            }>
                <Button
                    class="rounded-full pointer-events-auto"
                    attr:disabled=move || realtime_blocked.get()
                    on:click=move |_| rematch.run(())
                >
                    {move || t_string!(i18n, redesign.game_ended.accept_rematch)}
                </Button>
            </Show>
        </div>
    }
}
