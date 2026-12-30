use crate::{
    redesign::parts::{
        list_filter::{pairing_choice, time_choice, Facts, ListFilter},
        list_sort::{time_key, Direction},
    },
    responses::GameResponse,
};
use hive_lib::GameType;
use std::cmp::Ordering;

const MAX_LIVE_GAMES: usize = 20;

#[derive(Clone, Copy, PartialEq, Eq)]
pub struct LiveSort {
    pub time: Option<Direction>,
    pub players_rating: Option<Direction>,
    pub rated_first: bool,
    pub full_first: bool,
    pub humans_first: bool,
}

impl Default for LiveSort {
    fn default() -> Self {
        Self {
            time: None,
            players_rating: None,
            rated_first: true,
            full_first: true,
            humans_first: true,
        }
    }
}

fn ratings(game: &GameResponse) -> (u64, u64) {
    (
        game.white_player.rating_for_speed(&game.speed),
        game.black_player.rating_for_speed(&game.speed),
    )
}

fn best_rating(game: &GameResponse) -> u64 {
    let (white, black) = ratings(game);
    white.max(black)
}

fn is_full(game: &GameResponse) -> bool {
    game.game_type != GameType::Base
}

fn pairing(game: &GameResponse) -> usize {
    pairing_choice(game.white_player.bot, game.black_player.bot)
}

fn facts(game: &GameResponse) -> Facts {
    Facts {
        full: is_full(game),
        rated: game.rated,
        time: time_choice(game.time_mode, game.time_base, game.time_increment),
        rating: best_rating(game),
        pairing: pairing(game),
    }
}

fn compare(left: &GameResponse, right: &GameResponse, sort: &LiveSort) -> Ordering {
    let mut order = Ordering::Equal;
    if sort.rated_first {
        order = right.rated.cmp(&left.rated);
    }
    if sort.full_first {
        order = order.then_with(|| is_full(right).cmp(&is_full(left)));
    }
    if sort.humans_first {
        order = order.then_with(|| pairing(left).cmp(&pairing(right)));
    }
    if let Some(direction) = sort.time {
        let key =
            |game: &GameResponse| time_key(game.time_mode, game.time_base, game.time_increment);
        order = order.then_with(|| direction.apply(key(left).cmp(&key(right))));
    }
    if let Some(direction) = sort.players_rating {
        order = order.then_with(|| direction.apply(best_rating(left).cmp(&best_rating(right))));
    }
    order
        .then_with(|| {
            let combined = |game: &GameResponse| {
                let (white, black) = ratings(game);
                white + black
            };
            combined(right).cmp(&combined(left))
        })
        .then_with(|| left.game_id.0.cmp(&right.game_id.0))
}

/// The championship has no flag of its own; its tournaments say so in their name.
pub fn is_whc(game: &GameResponse) -> bool {
    game.tournament
        .as_ref()
        .is_some_and(|tournament| names_championship(&tournament.name))
}

fn names_championship(name: &str) -> bool {
    let name = name.to_lowercase();
    name.contains("world hive championship")
        || name.split(|c: char| !c.is_alphanumeric()).any(|word| {
            word.strip_prefix("whc")
                .is_some_and(|rest| rest.chars().all(|c| c.is_ascii_digit()))
        })
}

pub fn shown_live_games(
    games: impl Iterator<Item = GameResponse>,
    filter: &ListFilter,
    sort: &LiveSort,
) -> Vec<GameResponse> {
    let mut shown: Vec<GameResponse> = games
        .filter(|game| !game.finished && filter.matches(facts(game)))
        .collect();
    shown.sort_by(|left, right| {
        is_whc(right)
            .cmp(&is_whc(left))
            .then_with(|| compare(left, right, sort))
    });
    shown.truncate(MAX_LIVE_GAMES);
    shown
}

#[cfg(test)]
mod championship_tests {
    use super::names_championship;

    #[test]
    fn only_the_championship_itself_counts() {
        for name in [
            "WHC",
            "WHC2027 Group A",
            "Hive WHC: final",
            "World Hive Championship",
        ] {
            assert!(names_championship(name), "{name}");
        }
        for name in ["Whchess open", "Bowhcup", "World Hive Community Arena"] {
            assert!(!names_championship(name), "{name}");
        }
    }
}
