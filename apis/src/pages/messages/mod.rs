mod actions;
mod page;
mod routes;
mod thread;

pub(super) use page::render_messages;
pub(crate) use page::MessagesPage;
use shared_types::{GameId, GameThread};

// /message routes are the source of truth for the open thread.

const MESSAGE_ROOT_PATH: &str = "/message";

fn message_game_href(game_id: &GameId, thread: GameThread) -> String {
    format!("/message/game/{}/{}", game_id.0, thread.slug())
}
