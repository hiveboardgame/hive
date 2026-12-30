use crate::common::hex_width;
use hive_lib::Position;
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ReserveLayout {
    SingleRow,
    DoubleRow,
    /// One row that keeps a place for every bug of the game, queen first.
    FixedRow,
    /// The fixed row with each piece tucked under the one before it.
    Overlapped,
}

impl ReserveLayout {
    /// How far right of its hex a slot is drawn.
    pub fn shift(self, position: Position) -> f32 {
        match self {
            Self::Overlapped => position.q as f32 * (OVERLAPPED_STEP - hex_width()),
            _ => 0.0,
        }
    }
}

const OVERLAPPED_STEP: f32 = 38.0;
