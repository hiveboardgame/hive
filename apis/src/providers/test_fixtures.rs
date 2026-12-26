use crate::responses::{GameResponse, UserResponse};
use chrono::Utc;
use hive_lib::{GameStatus, GameType};
use shared_types::{
    Conclusion,
    GameId,
    GameSpeed,
    GameStart,
    Takeback,
    TimeMode,
    TournamentGameResult,
};
use std::collections::HashMap;
use uuid::Uuid;

pub(super) fn game_response() -> GameResponse {
    let player = |username: &str| UserResponse {
        username: username.to_string(),
        uid: Uuid::new_v4(),
        patreon: false,
        bot: false,
        chat_muted: false,
        admin: false,
        deleted: false,
        ratings: HashMap::new(),
        takeback: Takeback::Always,
        lang: None,
    };
    let now = Utc::now();
    GameResponse {
        uuid: Uuid::new_v4(),
        game_id: GameId("response-game".to_string()),
        tournament: None,
        current_player_id: Uuid::new_v4(),
        turn: 0,
        finished: false,
        game_status: GameStatus::InProgress,
        game_type: GameType::Base,
        tournament_queen_rule: false,
        white_player: player("white"),
        black_player: player("black"),
        moves: HashMap::new(),
        spawns: Vec::new(),
        rated: false,
        reserve_black: HashMap::new(),
        reserve_white: HashMap::new(),
        history: Vec::new(),
        game_control_history: Vec::new(),
        white_rating: None,
        black_rating: None,
        white_rating_change: None,
        black_rating_change: None,
        time_mode: TimeMode::Untimed,
        time_base: None,
        time_increment: None,
        speed: GameSpeed::Untimed,
        black_time_left: None,
        white_time_left: None,
        white_berserked: false,
        black_berserked: false,
        last_interaction: None,
        finished_at: None,
        arena_move_due_at: None,
        created_at: now,
        updated_at: now,
        hashes: Vec::new(),
        conclusion: Conclusion::Unknown,
        repetitions: Vec::new(),
        game_start: GameStart::Immediate,
        move_times: Vec::new(),
        tournament_game_result: TournamentGameResult::Unknown,
    }
}
