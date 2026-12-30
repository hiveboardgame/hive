use crate::{i18n::*, redesign::primitives::option_row::Indicator};
use leptos_i18n::I18nContext;
use shared_types::TimeMode;
use std::cmp::Ordering;

#[derive(Clone, Copy, PartialEq, Eq)]
pub enum Direction {
    Descending,
    Ascending,
}

impl Direction {
    pub fn apply(self, order: Ordering) -> Ordering {
        match self {
            Self::Ascending => order,
            Self::Descending => order.reverse(),
        }
    }

    pub fn indicator(direction: Option<Self>) -> Indicator {
        match direction {
            None => Indicator::Off,
            Some(Self::Descending) => Indicator::Descending,
            Some(Self::Ascending) => Indicator::Ascending,
        }
    }

    pub fn cycle(direction: &mut Option<Self>) {
        *direction = match direction {
            None => Some(Self::Descending),
            Some(Self::Descending) => Some(Self::Ascending),
            Some(Self::Ascending) => None,
        };
    }

    pub fn hint(i18n: I18nContext<Locale, I18nKeys>, direction: Option<Self>) -> Option<String> {
        match direction {
            None => None,
            Some(Self::Descending) => Some(t_string!(i18n, redesign.sort.descending).to_string()),
            Some(Self::Ascending) => Some(t_string!(i18n, redesign.sort.ascending).to_string()),
        }
    }
}

pub fn time_key(mode: TimeMode, base: Option<i32>, increment: Option<i32>) -> i64 {
    let (base, increment) = (
        i64::from(base.unwrap_or(0)),
        i64::from(increment.unwrap_or(0)),
    );
    match mode {
        TimeMode::RealTime => base + 40 * increment,
        TimeMode::Correspondence => 1_000_000_000 + base + increment,
        TimeMode::Untimed => i64::MAX,
    }
}
