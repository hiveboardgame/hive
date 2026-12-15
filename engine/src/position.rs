use crate::{board::Board, direction::Direction, game_error::GameError, piece::Piece};
use pest::unicode::DECIMAL_NUMBER;
use serde::{Deserialize, Serialize};
use std::fmt;

/// Position represented via [odd-r horizontal](https://www.redblobgames.com/grids/hexagons/#coordinates-offset) coordinates
#[derive(Debug, PartialEq, Eq, Hash, Clone, Copy, PartialOrd, Ord, Deserialize, Serialize)]
pub struct Position {
    pub q: i32,
    pub r: i32,
}

#[derive(Debug, PartialEq, Eq, Clone, Copy)]
#[repr(usize)]
pub enum Rotation {
    C = 0,
    CC = 1,
}

impl fmt::Display for Position {
    fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
        write!(f, "q:{}, r:{}", self.q, self.r)
    }
}

impl Position {
    pub fn new(q: i32, r: i32) -> Self {
        Self { q, r }
    }

    pub fn initial_spawn_position() -> Self {
        Self { q: 16, r: 16 }
    }

    pub fn is_neighbor(&self, to: Position) -> bool {
        let diff = (to.q - self.q, to.r - self.r);
        matches!(
            diff,
            (0, -1) | (0, 1) | (1, -1) | (-1, 1) | (-1, 0) | (1, 0)
        )
    }

    // this implements "odd-r horizontal" which offsets odd rows to the right
    pub fn direction(&self, to: Position) -> Direction {
        let diff = (to.q - self.q, to.r - self.r);
        match diff {
            (0, -1) => Direction::NW,
            (0, 1) => Direction::SE,

            (1, -1) => Direction::NE,
            (-1, 1) => Direction::SW,

            (-1, 0) => Direction::W,
            (1, 0) => Direction::E,
            // This panic is okay, because if it ever gets called with an invalid move, it
            // implies there is a problem with the engine itself, not with user input
            (q, r) => {
                panic!("(odd) Direction of movement unknown, from: {self} to: {to} ({q},{r})")
            }
        }
    }

    pub fn common_adjacent_positions(&self, to: Position) -> (Position, Position) {
        let (dir1, dir2) = self.direction(to).adjacent_directions();
        (self.to(dir1), self.to(dir2))
    }

    pub fn positions_around(&self) -> impl Iterator<Item = Position> {
        [
            Position::new(self.q, self.r - 1),     // NW
            Position::new(self.q, self.r + 1),     //SE
            Position::new(self.q + 1, self.r - 1), // NE
            Position::new(self.q - 1, self.r + 1), // SW
            Position::new(self.q - 1, self.r),     // W
            Position::new(self.q + 1, self.r),     // E
        ]
        .into_iter()
    }

    pub fn to(&self, direction: Direction) -> Position {
        match direction {
            Direction::NW => Position::new(self.q, self.r - 1),
            Direction::SE => Position::new(self.q, self.r + 1),
            Direction::NE => Position::new(self.q + 1, self.r - 1),
            Direction::SW => Position::new(self.q - 1, self.r + 1),
            Direction::W => Position::new(self.q - 1, self.r),
            Direction::E => Position::new(self.q + 1, self.r),
        }
    }

    pub fn from_string(s: &str, board: &Board) -> Result<Position, GameError> {
        if s.starts_with('.') || s.is_empty() {
            return Ok(Position::initial_spawn_position());
        }

        let bytes = s.as_bytes();
        let piece_start = bytes.windows(2).position(|pair| {
            matches!(
                pair,
                [
                    b'w' | b'b',
                    b'A' | b'B' | b'G' | b'M' | b'L' | b'P' | b'S' | b'Q'
                ]
            )
        });
        if let Some(start) = piece_start {
            let bug_end = start + 2;
            let digit_len = s[bug_end..]
                .chars()
                .next()
                .filter(|&digit| DECIMAL_NUMBER(digit))
                .map_or(0, char::len_utf8);
            let end = bug_end + digit_len;
            let piece: Piece = s[start..end].parse()?;
            if let Some(mut position) = board.position_of_piece(piece) {
                let before = match bytes[..start].last() {
                    Some(b'\\') => Some(Direction::NW),
                    Some(b'-') => Some(Direction::W),
                    Some(b'/') => Some(Direction::SW),
                    _ => None,
                };
                let after = match bytes.get(end) {
                    Some(b'/') => Some(Direction::NE),
                    Some(b'-') => Some(Direction::E),
                    Some(b'\\') => Some(Direction::SE),
                    _ => None,
                };
                for direction in [before, after].into_iter().flatten() {
                    position = position.to(direction);
                }
                return Ok(position);
            }
        }
        Err(GameError::ParsingError {
            found: s.to_string(),
            typ: "position".to_string(),
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn keeps_both_direction_markers_with_a_unicode_digit() {
        let mut board = Board::new();
        let origin = Position::initial_spawn_position();
        board.insert(origin, "wQ".parse().unwrap(), true);

        assert_eq!(
            Position::from_string("prefix -wQ١/ suffix", &board).unwrap(),
            origin.to(Direction::W).to(Direction::NE)
        );
    }

    #[test]
    fn tests_direction_and_to() {
        for position in [Position::new(0, 0), Position::new(0, 1)] {
            for direction in Direction::all() {
                let new_position = position.to(direction);
                let opposite_direction = new_position.direction(position);
                let initial_position = new_position.to(opposite_direction);
                assert_eq!(position, initial_position);
            }
        }
    }

    #[test]
    fn tests_direction_and_to_circles() {
        use Direction::*;
        let pos = Position::new(0, 0);
        let nw = pos.to(Direction::NW);
        let sw = nw.to(Direction::SW);
        let e = sw.to(Direction::E);
        assert_eq!(e, pos);
        let dirs = vec![NW, NW, SW, SW, E, E];
        let pos_0_0 = Position::new(0, 0);
        let mut pos = Position::new(0, 0);
        for direction in dirs {
            pos = pos.to(direction)
        }
        assert_eq!(pos_0_0, pos);
        let dirs = vec![NW, SW, SE, E, NE, NW, SW];
        let pos_0_0 = Position::new(0, 0);
        let mut pos = Position::new(0, 0);
        for direction in dirs {
            pos = pos.to(direction)
        }
        assert_eq!(pos_0_0, pos);
    }
}
