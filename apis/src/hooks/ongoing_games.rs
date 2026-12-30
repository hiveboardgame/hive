use crate::{
    functions::games::get::get_batch_from_options,
    providers::{
        games::{GamesSignal, OngoingGames},
        websocket::{ConnectionReadyState, WebsocketContext},
        AuthContext,
    },
};
use leptos::{prelude::*, task::spawn_local_scoped_with_cancellation};
use shared_types::{GameProgress, GamesQueryOptions};

const BATCH_SIZE: usize = 50;

/// Loads the user's unfinished games and reloads them after a reconnect or wake.
/// Moves in between arrive over the websocket.
pub fn use_ongoing_games() -> RwSignal<OngoingGames> {
    let ongoing = expect_context::<GamesSignal>().ongoing;
    let websocket = expect_context::<WebsocketContext>();
    let user = expect_context::<AuthContext>().user;
    let player = Memo::new(move |_| {
        user.with(|user| user.as_ref().map(|user| (user.id, user.username.clone())))
    });
    Effect::new(move |_| {
        websocket.wake_resync_epoch.track();
        let connected = websocket.ready_state.get() == ConnectionReadyState::Open;
        let player = player.get();
        ongoing.update(|ongoing| ongoing.begin_load(player.as_ref().map(|(id, _)| *id)));
        let Some((id, username)) = player.filter(|_| connected) else {
            return;
        };
        spawn_local_scoped_with_cancellation(async move {
            let options = GamesQueryOptions {
                player1: Some(username),
                game_progress: GameProgress::Playing,
                batch_size: BATCH_SIZE,
                include_total: false,
                ..Default::default()
            };
            match get_batch_from_options(options).await {
                Ok(batch) => {
                    let is_complete = batch.next_batch.is_none();
                    ongoing.update(|ongoing| ongoing.finish_load(id, batch.games, is_complete));
                }
                Err(error) => log::warn!("loading ongoing games failed: {error}"),
            }
        });
    });
    ongoing
}
