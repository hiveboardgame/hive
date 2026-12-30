use shared_types::{GameSpeed, TimeMode};

pub const TIME_PRESETS: [(i32, i32); 5] = [(60, 2), (180, 3), (300, 4), (600, 10), (1200, 20)];
pub const CUSTOM_TIME: usize = TIME_PRESETS.len();
pub const RATING_BANDS: [&str; 4] = ["<1000", "1000–1500", "1500–2000", ">2000"];
pub const PAIRINGS: usize = 3;

#[derive(Clone, Copy, PartialEq, Eq)]
pub struct ListFilter {
    pub variant: [bool; 2],
    pub mode: [bool; 2],
    pub time: [bool; CUSTOM_TIME + 1],
    pub rating: [bool; 4],
    pub pairing: [bool; PAIRINGS],
}

impl Default for ListFilter {
    fn default() -> Self {
        Self {
            variant: [true; 2],
            mode: [true; 2],
            time: [true; CUSTOM_TIME + 1],
            rating: [true; 4],
            pairing: [true; PAIRINGS],
        }
    }
}

#[derive(Clone, Copy)]
pub struct Facts {
    pub full: bool,
    pub rated: bool,
    pub time: usize,
    pub rating: u64,
    pub pairing: usize,
}

impl ListFilter {
    pub fn matches(&self, facts: Facts) -> bool {
        self.variant[usize::from(facts.full)]
            && self.mode[usize::from(!facts.rated)]
            && self.time[facts.time]
            && self.rating[rating_band(facts.rating)]
            && self.pairing[facts.pairing]
    }
}

pub fn time_choice(mode: TimeMode, base: Option<i32>, increment: Option<i32>) -> usize {
    if mode != TimeMode::RealTime {
        return CUSTOM_TIME;
    }
    TIME_PRESETS
        .iter()
        .position(|(preset_base, preset_increment)| {
            Some(*preset_base) == base && Some(*preset_increment) == increment
        })
        .unwrap_or(CUSTOM_TIME)
}

pub fn preset_speed(index: usize) -> GameSpeed {
    let (base, increment) = TIME_PRESETS[index];
    GameSpeed::from_base_increment(Some(base), Some(increment))
}

fn rating_band(rating: u64) -> usize {
    match rating {
        0..1000 => 0,
        1000..1500 => 1,
        1500..=2000 => 2,
        _ => 3,
    }
}

pub fn pairing_choice(first_is_bot: bool, second_is_bot: bool) -> usize {
    usize::from(first_is_bot) + usize::from(second_is_bot)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn default_filter_matches_everything() {
        let facts = Facts {
            full: false,
            rated: false,
            time: CUSTOM_TIME,
            rating: 2500,
            pairing: 2,
        };
        assert!(ListFilter::default().matches(facts));
    }

    #[test]
    fn unchecked_group_hides_matching_items() {
        let mut filter = ListFilter::default();
        filter.mode[0] = false;
        let facts = |rated| Facts {
            full: true,
            rated,
            time: 0,
            rating: 1200,
            pairing: 0,
        };
        assert!(!filter.matches(facts(true)));
        assert!(filter.matches(facts(false)));
    }

    #[test]
    fn rating_band_edges() {
        assert_eq!(rating_band(999), 0);
        assert_eq!(rating_band(1000), 1);
        assert_eq!(rating_band(1500), 2);
        assert_eq!(rating_band(2000), 2);
        assert_eq!(rating_band(2001), 3);
    }

    #[test]
    fn only_realtime_presets_are_named_times() {
        assert_eq!(time_choice(TimeMode::RealTime, Some(180), Some(3)), 1);
        assert_eq!(
            time_choice(TimeMode::RealTime, Some(181), Some(3)),
            CUSTOM_TIME
        );
        assert_eq!(
            time_choice(TimeMode::Correspondence, Some(60), Some(2)),
            CUSTOM_TIME
        );
    }
}
