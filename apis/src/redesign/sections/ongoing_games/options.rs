use crate::{redesign::parts::list_sort::Direction, responses::GameResponse};
use std::{cmp::Ordering, time::Duration};
use uuid::Uuid;

use super::urgency::time_left;

const MAX_CARDS: usize = 20;

#[derive(Clone, Copy, PartialEq, Eq)]
pub struct OngoingSort {
    pub my_turn_first: bool,
    pub against_humans_first: bool,
    pub least_time_first: bool,
}

impl Default for OngoingSort {
    fn default() -> Self {
        Self {
            my_turn_first: true,
            against_humans_first: true,
            least_time_first: true,
        }
    }
}

fn opponent_is_bot(game: &GameResponse, user_id: Option<Uuid>) -> bool {
    if Some(game.white_player.uid) == user_id {
        game.black_player.bot
    } else {
        game.white_player.bot
    }
}

pub fn ordered_games<'a>(
    games: impl Iterator<Item = &'a GameResponse>,
    user_id: Option<Uuid>,
    sort: &OngoingSort,
) -> Vec<GameResponse> {
    let mut list: Vec<(GameResponse, Option<Duration>)> =
        games.map(|game| (game.clone(), time_left(game))).collect();
    list.sort_by(|(left, left_time), (right, right_time)| {
        let mut order = Ordering::Equal;
        if sort.my_turn_first {
            let mine = |game: &GameResponse| Some(game.current_player_id) == user_id;
            order = mine(right).cmp(&mine(left));
        }
        if sort.against_humans_first {
            order = order
                .then_with(|| opponent_is_bot(left, user_id).cmp(&opponent_is_bot(right, user_id)));
        }
        if sort.least_time_first {
            let key = |time: &Option<Duration>| time.unwrap_or(Duration::MAX);
            order = order
                .then_with(|| Direction::Ascending.apply(key(left_time).cmp(&key(right_time))));
        }
        order.then_with(|| left.game_id.0.cmp(&right.game_id.0))
    });
    list.truncate(MAX_CARDS);
    list.into_iter().map(|(game, _)| game).collect()
}
