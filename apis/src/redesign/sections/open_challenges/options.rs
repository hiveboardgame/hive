use super::challenge_entry::ChallengeEntry;
use crate::redesign::parts::{
    list_filter::{time_choice, Facts, ListFilter},
    list_sort::{time_key, Direction},
};
use hive_lib::GameType;
use std::{cmp::Ordering, str::FromStr};

#[derive(Clone, Copy, PartialEq, Eq)]
pub struct ChallengeSort {
    pub created: Option<Direction>,
    pub time: Option<Direction>,
    pub rating: Option<Direction>,
    pub rated_first: bool,
    pub full_first: bool,
}

impl Default for ChallengeSort {
    fn default() -> Self {
        Self {
            created: None,
            time: None,
            rating: None,
            rated_first: true,
            full_first: true,
        }
    }
}

fn is_full(entry: &ChallengeEntry) -> bool {
    GameType::from_str(&entry.group.challenge.game_type).unwrap_or_default() != GameType::Base
}

fn facts(entry: &ChallengeEntry) -> Facts {
    let challenge = &entry.group.challenge;
    Facts {
        full: is_full(entry),
        rated: challenge.rated,
        time: time_choice(
            challenge.time_mode,
            challenge.time_base,
            challenge.time_increment,
        ),
        rating: entry.player().1,
        pairing: 0,
    }
}

fn compare(left: &ChallengeEntry, right: &ChallengeEntry, sort: &ChallengeSort) -> Ordering {
    let (a, b) = (&left.group.challenge, &right.group.challenge);
    let mut order = left.rank_value().cmp(&right.rank_value());
    order = order.then_with(|| left.player().0.bot.cmp(&right.player().0.bot));
    if sort.rated_first {
        order = order.then_with(|| b.rated.cmp(&a.rated));
    }
    if sort.full_first {
        order = order.then_with(|| is_full(right).cmp(&is_full(left)));
    }
    if let Some(direction) = sort.created {
        order = order.then_with(|| direction.apply(a.created_at.cmp(&b.created_at)));
    }
    if let Some(direction) = sort.time {
        let key = |c: &crate::responses::ChallengeResponse| {
            time_key(c.time_mode, c.time_base, c.time_increment)
        };
        order = order.then_with(|| direction.apply(key(a).cmp(&key(b))));
    }
    if let Some(direction) = sort.rating {
        order = order.then_with(|| direction.apply(left.player().1.cmp(&right.player().1)));
    }
    order
}

pub fn shown_entries(
    entries: &[ChallengeEntry],
    filter: &ListFilter,
    sort: &ChallengeSort,
) -> Vec<ChallengeEntry> {
    let mut shown: Vec<ChallengeEntry> = entries
        .iter()
        .filter(|entry| filter.matches(facts(entry)))
        .cloned()
        .collect();
    shown.sort_by(|left, right| compare(left, right, sort));
    shown
}
