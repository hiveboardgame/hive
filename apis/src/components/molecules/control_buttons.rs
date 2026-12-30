use crate::{
    components::{
        atoms::gc_button::{AcceptDenyGc, ConfirmButton},
        molecules::arena_game_follow_up::ArenaGameFollowUp,
    },
    hooks::finished_game::{use_finished_game_actions, FinishedGameActions},
    i18n::*,
    providers::{
        game_state::{GameStateStore, GameStateStoreFields},
        AuthContext,
        AuthIdentity,
    },
};
use hive_lib::GameControl;
use leptos::{either::EitherOf4, prelude::*};
use leptos_router::hooks::use_navigate;
use shared_types::tournament::Format;

const FINISHED_GAME_BUTTON_CLASS: &str =
    "ui-button m-1 h-8 min-h-8 grow rounded px-2 py-1 leading-none";

#[component]
pub fn ControlButtons() -> impl IntoView {
    let i18n = use_i18n();
    let game_state = expect_context::<GameStateStore>();
    let auth_context = expect_context::<AuthContext>();
    let identity = auth_context.identity;
    let user_id = move || {
        identity
            .get_untracked()
            .and_then(AuthIdentity::user_id)
            .expect("Control buttons show only for logged in players")
    };
    let is_finished = game_state.is_finished();
    let user_color = game_state.user_color_as_signal(identity);
    let color = Memo::new(move |_| {
        user_color
            .get()
            .expect("User_id is one of the players in this game")
    });
    let pending = game_state.game_control_pending();
    let game_response = game_state.game_response();
    let state = game_state.state();
    let turn = Memo::new(move |_| state.with(|state| state.turn));
    let not_tournament = Memo::new(move |_| {
        game_response.with(|game_response| {
            game_response
                .as_ref()
                .is_some_and(|gr| gr.tournament.is_none())
        })
    });
    let resumed_move_opening = Memo::new(move |_| {
        game_response.with(|game_response| {
            game_response.as_ref().is_some_and(|game| {
                game.game_start.is_resumed_move_opening(
                    game.tournament.is_none(),
                    game.game_status.clone(),
                    game.turn,
                )
            })
        })
    });
    let takeback_allowed = Memo::new(move |_| game_state.takeback_allowed());
    //TODO: Check whether this button works as intended
    let navigate_to_tournament = move |_| {
        let navigate = use_navigate();
        navigate(
            &format!(
                "/tournament/{}",
                game_response.with(|game_response| {
                    game_response.as_ref().map_or(String::new(), |gr| {
                        gr.tournament
                            .as_ref()
                            .map_or(String::new(), |t| t.tournament_id.to_string())
                    })
                })
            ),
            Default::default(),
        );
    };
    let pending_draw = Signal::derive(move || match pending.get() {
        Some(GameControl::DrawOffer(gc_color)) => gc_color.opposite_color() == color(),

        _ => false,
    });

    let pending_takeback = move || match pending.get() {
        Some(GameControl::TakebackRequest(gc_color)) => gc_color.opposite_color() == color(),

        _ => false,
    };

    let FinishedGameActions {
        rematch,
        rematch_text,
        rematch_offered_to_me,
        rematch_sent,
        new_opponent,
        realtime_blocked,
    } = use_finished_game_actions();
    let realtime_blocked_title = move || {
        realtime_blocked
            .get()
            .then(|| t_string!(i18n, messages.errors.realtime_games_paused))
    };
    // Remount account-specific actions when the game or signed-in account changes.
    let arena = Memo::new(move |_| {
        game_response.with(|game| {
            let game = game.as_ref()?;
            let tournament = game.tournament.as_ref()?;
            (tournament.format == Format::Arena)
                .then(|| (game.game_id.clone(), identity.get(), tournament.clone()))
        })
    });
    move || {
        if is_finished() {
            if let Some((_, _, arena)) = arena.get() {
                EitherOf4::A(view! { <ArenaGameFollowUp tournament_id=arena.tournament_id /> })
            } else if not_tournament() {
                EitherOf4::B(view! {
                    <button
                        class=move || {
                            let tone = if rematch_offered_to_me.get() {
                                "ui-button-success"
                            } else {
                                "ui-button-primary"
                            };
                            format!("{FINISHED_GAME_BUTTON_CLASS} {tone}")
                        }

                        prop:disabled=move || rematch_sent.get() || realtime_blocked.get()
                        title=realtime_blocked_title
                        on:click=move |_| rematch.run(())
                    >
                        {move || rematch_text.get()}
                    </button>
                    <button
                        class=format!("{FINISHED_GAME_BUTTON_CLASS} ui-button-primary")
                        prop:disabled=move || realtime_blocked.get()
                        title=realtime_blocked_title
                        on:click=move |_| new_opponent.run(())
                    >
                        New Game
                    </button>
                })
            } else {
                EitherOf4::C(view! {
                    <button
                        class=format!("{FINISHED_GAME_BUTTON_CLASS} ui-button-primary")
                        on:click=navigate_to_tournament
                    >
                        View tournament
                    </button>
                })
            }
        } else {
            EitherOf4::D(view! {
                <div class="flex flex-col w-full">
                    <div class="flex justify-around items-center grow shrink">
                        <Show when=not_tournament>
                            <div class="flex relative items-center">
                                <ConfirmButton
                                    game_control=GameControl::Abort(color())
                                    user_id=user_id()

                                    hidden=Signal::derive(move || {
                                        turn() > 1 || resumed_move_opening.get()
                                    })
                                />
                                <Show when=takeback_allowed>
                                    <ConfirmButton
                                        game_control=GameControl::TakebackRequest(color())
                                        user_id=user_id()
                                        hidden=Signal::derive(move || {
                                            pending_takeback() || turn() == 0
                                                || (turn() < 2 && !resumed_move_opening.get())
                                        })
                                    />

                                    <AcceptDenyGc
                                        game_control=GameControl::TakebackAccept(color())

                                        user_id=user_id()
                                        hidden=Signal::derive(move || !pending_takeback())
                                    />
                                    <AcceptDenyGc
                                        game_control=GameControl::TakebackReject(color())
                                        user_id=user_id()
                                        hidden=Signal::derive(move || !pending_takeback())
                                    />
                                </Show>
                            </div>
                        </Show>
                        <div class="flex relative items-center">
                            <ConfirmButton
                                game_control=GameControl::DrawOffer(color())
                                user_id=user_id()
                                hidden=pending_draw
                            />

                            <AcceptDenyGc
                                game_control=GameControl::DrawAccept(color())
                                user_id=user_id()
                                hidden=Signal::derive(move || !pending_draw())
                            />
                            <AcceptDenyGc
                                game_control=GameControl::DrawReject(color())
                                user_id=user_id()
                                hidden=Signal::derive(move || !pending_draw())
                            />
                        </div>
                        <ConfirmButton
                            game_control=GameControl::Resign(color())
                            user_id=user_id()
                        />
                    </div>

                    <div class="flex justify-center w-full h-5">
                        <Show when=pending_takeback>
                            <span class="font-bold">
                                {move || t_string!(i18n, game.opponent_wants_a_takeback)}
                            </span>
                        </Show>
                        <Show when=pending_draw>
                            <span class="font-bold">
                                {move || t_string!(i18n, game.opponent_offers_a_draw)}
                            </span>
                        </Show>
                    </div>
                </div>
            })
        }
    }
}
