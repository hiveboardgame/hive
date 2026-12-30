use crate::responses::GameResponse;
use chrono::Utc;
use shared_types::TimeMode;
use std::time::Duration;

pub fn time_left(game: &GameResponse) -> Option<Duration> {
    if let Some(due_at) = game.arena_move_due_at {
        return Some((due_at - Utc::now()).to_std().unwrap_or_default());
    }
    if game.time_mode == TimeMode::Untimed || game.clock_is_held() {
        return None;
    }
    game.time_left().ok()
}
