use crate::{
    components::atoms::{download_pgn::DownloadPgnAction, gc_button::use_game_control_disabled},
    hooks::{
        analysis_href::use_analysis_href,
        finished_game::{use_finished_game_actions, FinishedGameActions},
    },
    i18n::*,
    providers::{
        game_state::{GameStateStore, GameStateStoreFields},
        AuthContext,
        AuthIdentity,
    },
    redesign::{
        primitives::{
            float_menu::{FloatMenu, FloatMenuAction, FloatMenuHeading, FloatMenuSwitch},
            switch::Switch,
        },
        sections::{board_settings::BoardSettings, game_details::GameDetails},
    },
};
use hive_lib::GameControl;
use leptos::prelude::*;
use leptos_router::hooks::use_navigate;
use shared_types::GameSpeed;

#[component]
pub fn PlayMenu(
    open: RwSignal<bool>,
    user_is_player: Signal<bool>,
    can_flip: Signal<bool>,
    flipped: RwSignal<bool>,
    show_nav: Signal<bool>,
    #[prop(into)] on_nav: Callback<bool>,
    #[prop(into)] on_result: Callback<()>,
) -> impl IntoView {
    let i18n = use_i18n();
    let game_state = expect_context::<GameStateStore>();
    let game_response = game_state.game_response();
    let finished = game_state.is_finished();
    // Analysis stays closed while a live game runs.
    let analysis_open = Signal::derive(move || {
        finished.get()
            || game_response.with(|game| {
                game.as_ref().is_some_and(|game| {
                    matches!(game.speed, GameSpeed::Correspondence | GameSpeed::Untimed)
                })
            })
    });
    let analysis_href = use_analysis_href();
    let navigate = use_navigate();
    let to_analysis = Callback::new(move |_: bool| {
        navigate(&analysis_href(), Default::default());
    });
    view! {
        <FloatMenu
            open
            label=move || t_string!(i18n, redesign.board.more)
            class="right-16 bottom-[9.5rem] max-h-[calc(100%-17.5rem)]"
        >
            <div class="flex gap-2 items-start py-1.5 px-3 border-b border-border/60">
                <div class="flex flex-col mr-auto">
                    <span class="type-body">{move || t_string!(i18n, redesign.board.mode)}</span>
                    <Show when=move || !analysis_open.get()>
                        <span class="type-micro text-muted-foreground">
                            {move || t_string!(i18n, redesign.board.mode_locked)}
                        </span>
                    </Show>
                </div>
                <span class="type-small">{move || t_string!(i18n, redesign.board.mode_play)}</span>
                <span>
                    <Switch
                        checked=true
                        disabled=Signal::derive(move || !analysis_open.get())
                        label=move || t_string!(i18n, redesign.board.mode_play)
                        on_change=to_analysis
                    />
                </span>
            </div>
            // A running casual game needs no reminder of what was picked.
            <Show when=move || {
                finished.get()
                    || game_response
                        .with(|game| game.as_ref().is_some_and(|game| game.tournament.is_some()))
            }>
                <GameDetails />
            </Show>
            <FloatMenuHeading title=move || t_string!(i18n, redesign.board.section_board) />
            <BoardSettings before_annotations=move || {
                view! {
                    <FloatMenuSwitch
                        label=move || t_string!(i18n, redesign.board.move_navigation)
                        checked=show_nav
                        on_change=on_nav
                    />
                }
            } />
            <Show when=move || can_flip.get()>
                <FloatMenuAction
                    label=move || t_string!(i18n, redesign.board.flip)
                    icon=icondata_lu::LuRefreshCw
                    on_press=move |()| flipped.update(|flipped| *flipped = !*flipped)
                />
            </Show>
            // Live games get theirs once they are over, from the result panel.
            <Show when=move || !finished.get() && analysis_open.get()>
                <Download />
            </Show>
            <Show when=move || finished.get()>
                <FloatMenuHeading title=move || t_string!(i18n, redesign.board.section_actions) />
                <div class="flex border-b divide-x empty:hidden border-border/60 shrink-0 *:flex-1 *:min-w-0 *:border-b-0 divide-border/60">
                    <FloatMenuAction
                        label=move || t_string!(i18n, redesign.board.result)
                        icon=icondata_lu::LuTrophy
                        on_press=move |()| {
                            open.set(false);
                            on_result.run(());
                        }
                    />
                    <Download />
                </div>
                <div class="flex border-b divide-x empty:hidden border-border/60 shrink-0 *:flex-1 *:min-w-0 *:border-b-0 divide-border/60">
                    <FinishedActions user_is_player />
                </div>
            </Show>
            <Show when=move || user_is_player.get() && !finished.get()>
                <FloatMenuHeading title=move || t_string!(i18n, redesign.board.section_actions) />
                <Controls />
            </Show>
        </FloatMenu>
    }
}

#[component]
fn Download() -> impl IntoView {
    let i18n = use_i18n();
    let game_response = expect_context::<GameStateStore>().game_response();
    move || {
        game_response.get().map(|game| {
            view! {
                <DownloadPgnAction
                    game=StoredValue::new(game)
                    class="justify-start px-3 w-full h-10 rounded-none border-0 shadow-none shrink-0"
                    label=move || t_string!(i18n, redesign.analysis.download)
                />
            }
        })
    }
}

#[component]
fn FinishedActions(user_is_player: Signal<bool>) -> impl IntoView {
    let i18n = use_i18n();
    let game_response = expect_context::<GameStateStore>().game_response();
    let casual_or_rated = move || {
        game_response.with(|game| game.as_ref().is_some_and(|game| game.tournament.is_none()))
    };
    let FinishedGameActions {
        rematch,
        rematch_text,
        rematch_sent,
        new_opponent,
        realtime_blocked,
        ..
    } = use_finished_game_actions();
    view! {
        <Show when=move || user_is_player.get() && casual_or_rated()>
            <FloatMenuAction
                label=move || rematch_text.get()
                icon=icondata_lu::LuRefreshCw
                disabled=Signal::derive(move || rematch_sent.get() || realtime_blocked.get())
                on_press=move |()| rematch.run(())
            />
            <FloatMenuAction
                label=move || t_string!(i18n, tournaments.pairing.new_game)
                icon=icondata_lu::LuPlay
                mask="/assets/redesign/icons/new-game.svg"
                disabled=realtime_blocked
                on_press=move |()| new_opponent.run(())
            />
        </Show>
    }
}

#[component]
fn Controls() -> impl IntoView {
    let i18n = use_i18n();
    let game_state = expect_context::<GameStateStore>();
    let identity = expect_context::<AuthContext>().identity;
    let user_color = game_state.user_color_as_signal(identity);
    let game_response = game_state.game_response();
    let state = game_state.state();
    let pending = game_state.game_control_pending();
    // Memos, so an opponent's move does not rebuild the rows and disarm a confirmation.
    let color = Memo::new(move |_| user_color.get());
    let casual_or_rated = Memo::new(move |_| {
        game_response.with(|game| game.as_ref().is_some_and(|game| game.tournament.is_none()))
    });
    let takebacks = Memo::new(move |_| casual_or_rated.get() && game_state.takeback_allowed());
    let abortable = Memo::new(move |_| {
        casual_or_rated.get()
            && state.with(|state| state.turn <= 1)
            && !game_response.with(|game| {
                game.as_ref().is_some_and(|game| {
                    game.game_start.is_resumed_move_opening(
                        game.tournament.is_none(),
                        game.game_status.clone(),
                        game.turn,
                    )
                })
            })
    });
    let draw_offered = Memo::new(
        move |_| matches!(pending.get(), Some(GameControl::DrawOffer(from)) if Some(from) == color.get()),
    );
    let takeback_requested = Memo::new(move |_| {
        matches!(
            pending.get(),
            Some(GameControl::TakebackRequest(from)) if Some(from) == color.get()
        )
    });
    // Offering over the opponent's request would replace it; they are answered above the board.
    let answer_first = Signal::derive(move || {
        matches!(
            pending.get(),
            Some(GameControl::DrawOffer(from) | GameControl::TakebackRequest(from))
                if Some(from) != color.get()
        )
    });
    move || {
        color.get().map(|color| {
            view! {
                <Show when=move || takebacks.get()>
                    <Control
                        control=GameControl::TakebackRequest(color)
                        icon=icondata_lu::LuArrowLeft
                        blocked=answer_first
                        label=move || {
                            if takeback_requested.get() {
                                t_string!(i18n, redesign.board.takeback_requested)
                            } else {
                                t_string!(i18n, game.request_takeback)
                            }
                        }
                    />
                </Show>
                <Control
                    control=GameControl::DrawOffer(color)
                    icon=icondata_lu::LuHandshake
                    blocked=answer_first
                    label=move || {
                        if draw_offered.get() {
                            t_string!(i18n, redesign.board.draw_offered)
                        } else {
                            t_string!(i18n, game.offer_draw)
                        }
                    }
                />
                <Show when=move || abortable.get()>
                    <Control
                        control=GameControl::Abort(color)
                        icon=icondata_lu::LuLogOut
                        label=move || t_string!(i18n, game.abort)
                    />
                </Show>
                <Control
                    control=GameControl::Resign(color)
                    icon=icondata_lu::LuFlag
                    label=move || t_string!(i18n, game.resign)
                    danger=true
                />
            }
        })
    }
}

#[component]
fn Control(
    control: GameControl,
    icon: icondata_core::Icon,
    #[prop(into)] label: TextProp,
    #[prop(optional)] blocked: Signal<bool>,
    #[prop(optional)] danger: bool,
) -> impl IntoView {
    let i18n = use_i18n();
    let game_state = expect_context::<GameStateStore>();
    let identity = expect_context::<AuthContext>().identity;
    let disabled = use_game_control_disabled(control);
    view! {
        <FloatMenuAction
            label
            icon
            danger
            disabled=Signal::derive(move || disabled.get() || blocked.get())
            confirm=Signal::derive(move || {
                Some(t_string!(i18n, redesign.board.tap_again).to_string())
            })
            on_press=move |()| {
                if let Some(user_id) = identity.get_untracked().and_then(AuthIdentity::user_id) {
                    game_state.send_game_control(control, user_id);
                }
            }
        />
    }
}
