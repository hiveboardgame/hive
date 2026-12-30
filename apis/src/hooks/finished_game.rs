use crate::{
    common::ChallengeAction,
    i18n::*,
    providers::{
        challenges::ChallengeStateSignal,
        game_state::{GameStateStore, GameStateStoreFields},
        ApiRequestsProvider,
        AuthContext,
        AuthIdentity,
        RealtimeGames,
    },
};
use hive_lib::ColorChoice;
use leptos::prelude::*;
use leptos_router::hooks::use_navigate;
use shared_types::{ChallengeDetails, ChallengeVisibility};

/// What can follow a finished casual or rated game outside a tournament.
#[derive(Clone, Copy)]
pub struct FinishedGameActions {
    pub rematch: Callback<()>,
    pub rematch_text: Signal<String>,
    pub rematch_offered_to_me: Signal<bool>,
    pub rematch_sent: Signal<bool>,
    pub new_opponent: Callback<()>,
    pub realtime_blocked: Signal<bool>,
}

pub fn use_finished_game_actions() -> FinishedGameActions {
    let i18n = use_i18n();
    let game_state = expect_context::<GameStateStore>();
    let auth_context = expect_context::<AuthContext>();
    let api = expect_context::<ApiRequestsProvider>().0;
    let identity = auth_context.identity;
    let game_response = game_state.game_response();
    let realtime_games = expect_context::<RealtimeGames>();
    let realtime_blocked = Signal::derive(move || {
        game_response.with(|game| {
            game.as_ref()
                .is_some_and(|game| realtime_games.blocks(game.time_mode))
        })
    });
    let navigate = use_navigate();
    let new_opponent = Callback::new(move |()| {
        let Some(details) = game_response.with_untracked(|game| {
            let game = game.as_ref()?;
            Some(ChallengeDetails {
                rated: game.rated,
                game_type: game.game_type,
                visibility: ChallengeVisibility::Public,
                opponent: None,
                color_choice: ColorChoice::Random,
                time_mode: game.time_mode,
                time_base: game.time_base,
                time_increment: game.time_increment,
                band_upper: None,
                band_lower: None,
            })
        }) else {
            return;
        };
        api.get().challenge(ChallengeAction::Create(details));
        navigate("/", Default::default());
    });
    let challenge_state = expect_context::<ChallengeStateSignal>();
    let rematch_present = Memo::new(move |_| {
        game_response.with(|game_response| {
            let game_response = game_response.as_ref()?;
            let game_type = game_response.game_type.to_string();
            challenge_state.signal.with(|state| {
                state
                    .challenges
                    .values()
                    .find(|challenge| {
                        challenge.visibility == ChallengeVisibility::Direct
                            && challenge.opponent.as_ref().is_some_and(|opponent| {
                                opponent.uid == game_response.black_player.uid
                                    || opponent.uid == game_response.white_player.uid
                            })
                            && (challenge.challenger.uid == game_response.black_player.uid
                                || challenge.challenger.uid == game_response.white_player.uid)
                            && challenge.game_type == game_type
                            && challenge.time_mode == game_response.time_mode
                            && challenge.time_base == game_response.time_base
                            && challenge.time_increment == game_response.time_increment
                    })
                    .map(|challenge| (challenge.challenge_id.clone(), challenge.challenger.uid))
            })
        })
    });

    let my_id = move || identity.get().and_then(AuthIdentity::user_id);
    let rematch_sent = Signal::derive(move || {
        rematch_present.with(|challenge| {
            challenge
                .as_ref()
                .is_some_and(|(_, challenger_id)| Some(*challenger_id) == my_id())
        })
    });
    let rematch_offered_to_me = Signal::derive(move || {
        rematch_present.with(|challenge| {
            challenge
                .as_ref()
                .is_some_and(|(_, challenger_id)| Some(*challenger_id) != my_id())
        })
    });
    let rematch_text = Signal::derive(move || {
        if rematch_sent.get() {
            t_string!(i18n, game.rematch_sent).to_string()
        } else if rematch_offered_to_me.get() {
            t_string!(i18n, common.accept).to_string()
        } else {
            t_string!(i18n, game.rematch).to_string()
        }
    });
    let rematch = Callback::new(move |()| {
        if let Some(challenge_id) =
            rematch_present.with_untracked(|challenge| challenge.as_ref().map(|(id, _)| id.clone()))
        {
            let api = api.get();
            api.challenge_accept(challenge_id);
        } else if let Some(user_id) = identity.get_untracked().and_then(AuthIdentity::user_id) {
            if let Some(details) = game_response.with_untracked(|game| {
                let game = game.as_ref()?;
                // TODO: color and opponent
                let (color_choice, opponent) = if user_id == game.black_player.uid {
                    (ColorChoice::White, Some(game.white_player.username.clone()))
                } else if user_id == game.white_player.uid {
                    (ColorChoice::Black, Some(game.black_player.username.clone()))
                } else {
                    unreachable!();
                };
                Some(ChallengeDetails {
                    rated: game.rated,
                    game_type: game.game_type,
                    visibility: ChallengeVisibility::Direct,
                    opponent,
                    color_choice,
                    time_mode: game.time_mode,
                    time_base: game.time_base,
                    time_increment: game.time_increment,
                    band_upper: None,
                    band_lower: None,
                })
            }) {
                let challenge_action = ChallengeAction::Create(details);
                let api = api.get();
                api.challenge(challenge_action);
            }
        }
    });
    FinishedGameActions {
        rematch,
        rematch_text,
        rematch_offered_to_me,
        rematch_sent,
        new_opponent,
        realtime_blocked,
    }
}
