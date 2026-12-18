use crate::{
    color::Color,
    game_error::GameError,
    game_result::GameResult,
    game_status::GameStatus,
    game_type::GameType,
    state::State,
};
use pest::unicode::DECIMAL_NUMBER;
use serde::{Deserialize, Serialize};
use std::{
    fmt,
    fs::File,
    io::{self, BufRead},
    path::PathBuf,
};

#[derive(Debug, Clone, Serialize, Default, Deserialize, PartialEq, Eq)]
pub struct History {
    pub moves: Vec<(String, String)>,
    pub hashes: Vec<u64>,
    pub result: GameResult,
    pub game_type: GameType,
}

impl fmt::Display for History {
    fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
        let mut his = String::new();
        for (i, (piece, pos)) in self.moves.iter().enumerate() {
            his += &format!("{}. {piece} {pos}", i + 1);
        }
        write!(f, "{his}")
    }
}

impl History {
    pub fn new() -> Self {
        History {
            moves: Vec::new(),
            hashes: Vec::new(),
            result: GameResult::Unknown,
            game_type: GameType::default(),
        }
    }

    pub fn new_from_gamestate(
        moves: Vec<(String, String)>,
        hashes: &[u64],
        result: GameResult,
        game_type: GameType,
    ) -> Self {
        History {
            hashes: hashes.to_owned(),
            moves,
            result,
            game_type,
        }
    }

    pub fn new_from_str(moves: &str, game_type: GameType) -> Result<Self, GameError> {
        let mut history = History {
            game_type,
            ..History::new()
        };
        if moves.is_empty() {
            return Ok(history);
        }
        for mov in moves.split_terminator(';') {
            history.push_move_str(mov)?;
        }
        Ok(history)
    }

    pub fn record_hash(&mut self, hash: u64) {
        self.hashes.push(hash)
    }

    pub fn record_move<S1, S2>(&mut self, piece: S1, pos: S2)
    where
        S1: Into<String>,
        S2: Into<String>,
    {
        self.moves.push((piece.into(), pos.into()));
    }

    pub fn move_is_pass(&self, turn: usize) -> bool {
        if let Some(mov) = self.moves.get(turn) {
            return mov.0 == "pass";
        }
        false
    }

    pub fn last_move_is_pass(&self) -> bool {
        if let Some(mov) = self.moves.last() {
            return mov.0 == "pass";
        }
        false
    }

    fn parse_game_result(&mut self, str: &str) {
        match str {
            "\"1-0\"]" => self.result = GameResult::Winner(Color::White),
            "\"0-1\"]" => self.result = GameResult::Winner(Color::Black),
            "\"1/2-1/2\"]" => self.result = GameResult::Draw,
            _ => self.result = GameResult::Unknown,
        }
    }

    fn parse_game_type(&mut self, line: &str) -> Result<(), GameError> {
        const TAG_START: &str = "[GameType \"";
        let game_type = line
            .match_indices(TAG_START)
            .find_map(|(start, _)| {
                let (value, _) = line[start + TAG_START.len()..].split_once("\"]")?;
                let suffix = value.strip_prefix("Base")?;
                let valid_suffix = (2..=4).contains(&suffix.len())
                    && suffix
                        .bytes()
                        .all(|flag| matches!(flag, b'+' | b'M' | b'L' | b'P'));
                (suffix.is_empty() || valid_suffix).then_some(value)
            })
            .ok_or_else(|| GameError::ParsingError {
                found: line.to_string(),
                typ: "game string".to_string(),
            })?;
        self.game_type = game_type.parse()?;
        Ok(())
    }

    fn parse_pgn_line(&mut self, line: &str) -> Result<(), GameError> {
        if line.contains("[Result") {
            if let Some(result) = line.split_whitespace().nth(1) {
                self.parse_game_result(result);
            }
        }
        if line.contains("[GameType") {
            self.parse_game_type(line)?;
        }
        if line.contains('[') {
            return Ok(());
        }

        let mut tokens = line.split_whitespace();
        let Some(turn) = tokens
            .next()
            .filter(|turn| turn.chars().any(DECIMAL_NUMBER))
        else {
            return Ok(());
        };
        let Some(piece) = tokens.next() else {
            return Ok(());
        };
        match tokens.next() {
            Some(position) => self.record_move(piece, position),
            None if piece == "pass" || self.moves.is_empty() => self.record_move(piece, ""),
            None => {
                return Err(GameError::ParsingError {
                    found: piece.to_owned(),
                    typ: format!("move, in self on turn {turn}"),
                });
            }
        }
        Ok(())
    }

    pub fn from_filepath(file_path: PathBuf) -> Result<Self, GameError> {
        let mut history = History::new();
        match File::open(file_path) {
            Ok(file) => {
                for line in io::BufReader::new(file).lines().map_while(Result::ok) {
                    history.parse_pgn_line(&line)?;
                }
            }
            Err(e) => {
                println!("Couldn't open file because: {e}");
            }
        }
        Ok(history)
    }

    pub fn from_pgn_str(string: &str) -> Result<Self, GameError> {
        let mut history = History::new();
        for line in string.lines() {
            history.parse_pgn_line(line)?;
        }
        Ok(history)
    }

    /// Parses UHP and replays its moves to validate the history against the game rules.
    pub fn from_uhp_str(string: &str) -> Result<Self, GameError> {
        let mut history = Self::parse_uhp_str_without_replay(string)?;

        let declared_result = std::mem::take(&mut history.result);
        match State::replay_history(&history) {
            Ok(mut state) => {
                // Replay is suppressed (`State::replaying`), so a threefold on the final ply
                // never reaches `game_status` - but it is still the game's result.
                state.finish_repetition_at_final_ply();
                history.result = match state.game_status {
                    GameStatus::Finished(result) => result,
                    _ => GameResult::Unknown,
                };
            }
            Err((turn, error)) => {
                history.result = declared_result;
                history.moves.truncate(turn);
                return Err(GameError::PartialHistory {
                    history,
                    turn,
                    reason: error.to_string(),
                });
            }
        }

        Ok(history)
    }

    /// Parses UHP syntax without replaying moves or validating them against the game rules.
    pub fn parse_uhp_str_without_replay(string: &str) -> Result<Self, GameError> {
        let mut history = History::new();
        let mut parts = string
            .split(';')
            .map(str::trim)
            .filter(|token| !token.is_empty())
            .peekable();

        if parts.peek().is_some_and(|token| token.starts_with("Base")) {
            history.game_type = parts.next().expect("peeked UHP game type").parse()?;
        }

        if let Some(result) = parts
            .peek()
            .and_then(|token| Self::parse_uhp_game_status(token))
        {
            history.result = result;
            parts.next();
        }

        if let Some(token) = parts.peek().copied() {
            if Self::is_uhp_turn(token) {
                parts.next();
            } else if Self::looks_like_metadata(token) {
                return Err(GameError::ParsingError {
                    found: token.to_string(),
                    typ: "UHP metadata string".to_string(),
                });
            }
        }

        for token in parts {
            match history.push_move_str(token) {
                Ok(piece) => history.upgrade_game_type_for_piece(piece),
                Err(error) => {
                    let turn = history.moves.len();
                    return Err(GameError::PartialHistory {
                        history,
                        turn,
                        reason: error.to_string(),
                    });
                }
            }
        }

        Ok(history)
    }

    fn push_move_str<'a>(&mut self, mov: &'a str) -> Result<&'a str, GameError> {
        let mut tokens = mov.split_whitespace();
        let piece = tokens.next().ok_or_else(|| GameError::ParsingError {
            found: mov.to_string(),
            typ: "Piece".to_string(),
        })?;

        if let Some(position) = tokens.next() {
            self.moves.push((piece.to_string(), position.to_string()));
        } else {
            match piece {
                "pass" => {
                    self.moves.push(("pass".to_string(), "".to_string()));
                }
                _ if self.moves.is_empty() => {
                    self.moves.push((piece.to_string(), "".to_string()));
                }
                any => {
                    return Err(GameError::ParsingError {
                        found: any.to_owned(),
                        typ: format!("as position at turn {}", self.moves.len()),
                    })
                }
            }
        }
        Ok(piece)
    }

    fn upgrade_game_type_for_piece(&mut self, piece: &str) {
        if piece == "pass" {
            return;
        }
        let mut chars = piece.chars();
        match (chars.next(), chars.next()) {
            (Some('w') | Some('b'), Some('M')) => {
                self.game_type = self.game_type.add_m();
            }
            (Some('w') | Some('b'), Some('L')) => {
                self.game_type = self.game_type.add_l();
            }
            (Some('w') | Some('b'), Some('P')) => {
                self.game_type = self.game_type.add_p();
            }
            _ => {}
        }
    }

    fn parse_uhp_game_status(token: &str) -> Option<GameResult> {
        match token {
            "NotStarted" | "InProgress" => Some(GameResult::Unknown),
            "Draw" => Some(GameResult::Draw),
            "WhiteWins" => Some(GameResult::Winner(Color::White)),
            "BlackWins" => Some(GameResult::Winner(Color::Black)),
            _ => None,
        }
    }

    fn is_uhp_turn(token: &str) -> bool {
        token
            .strip_prefix("White[")
            .or_else(|| token.strip_prefix("Black["))
            .and_then(|turn| turn.strip_suffix(']'))
            .is_some_and(|turn| !turn.is_empty() && turn.chars().all(DECIMAL_NUMBER))
    }

    fn looks_like_metadata(token: &str) -> bool {
        token
            .chars()
            .next()
            .map(|c| c.is_ascii_uppercase())
            .unwrap_or(false)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const FULL_METADATA_GAME: &str = r#"Base+MLP;InProgress;White[29];wA1;bA1 /wA1;wQ \wA1;bA2 /bA1;wA2 wQ/;bL bA1\;wA3 wA2\;bQ -bA1;wA2 /bA2;bL -wA2;wA3 -bQ;bA3 -bL;wM wA1-;bA3 -wA3;wM bA2\;bM \bA3;wM -bM;bP bM/;wG1 /wM;bP \wA3;wG2 wG1\;bA3 bL\;wS1 wA1/;bS1 bP/;wS1 bA1\;bS1 -wQ;wL wA1-;bS1 \wL;wQ \bS1;bG1 bP/;wG3 -wM;bA3 \wQ;wL -wA1;bS2 bG1/;wB1 wA2\;bS2 /bA3;wL bS1\;bG2 -bA3;wL bS2\;bG2 wQ/;wB1 wA2;bG3 -bS2;wL -wA1;wA3 -bG1;wB1 /bQ;bP -wA3;wB1 bQ;bB1 bS1-;wB2 -wB1;bM wA2\;wB2 /wB1;bL -wB2;wS2 wM\;bB2 bB1/;wS2 -wB1;bM \wA3"#;
    const IMPLICIT_METADATA_GAME: &str = r#"wA1;bG1 -wA1;wQ wA1/;bA1 -bG1;wA2 \wQ;bQ bA1\;wA2 \bA1;bA2 bQ\;wA3 wA1\;bA2 /wA2;wA3 /bA2;bA3 /bQ;wA2 bA3\;bG2 \bA2;wQ \wA1;bG2 bA2\;wA1 \bA2;bA1 /wA3;wS1 wA2\;bB1 -bG1;wS1 bG1\;bG2 -wQ;wQ bG2/;bG1 -wQ;wQ bG1/;bS1 bG2-;wG1 \wA1;bA1 wA2-;wG1 bA2\;bS1 wQ/;wA3 bA1-;bS2 bS1-;wG2 wS1/;bS2 -bS1;wG2 bQ\;bA3 -wA2;wB1 wS1/;bB2 bS1-;wB1 wS1;bB2 bS1;wB1 bQ;bG3 bG2-;wB1 wG1\;bA3 bG3-;wA2 bA3\;bB2 bS2;wG3 /wB1;bS1 \bA3;"#;
    const BASE_DECLARED_GAME: &str = r#"Base;InProgress;Black[18];wL;bL wL\;wQ -wL;bA1 bL\;wA1 wL/;bA2 bA1/;wA2 \wA1;bQ bA2\;wA2 /bA1;bA2 -wQ;wA3 /wA2;bP /bA2;wA3 bQ/;bP bA2\;wS1 wA3-;bG1 /bA2;wA2 wA3\;bA3 -bA2;wA1 -wA3;bQ /wA2;wG1 \wS1;bA3 \wG1;wS1 bQ\;bG2 bG1\;wM wG1\;bG3 -bA3;wM \bA2;bG2 \wL;wM /bA1;bS1 bP\;wG2 /wS1;bG1 -bG2;wM /bS1;bS2 /bA2;wG3 wG1\"#;
    const RESULT_MISMATCH_GAME: &str = "Base;WhiteWins;White[2];wS1;bS1 wS1-;";
    const PARTIAL_GAME: &str = "Base;InProgress;White[2];wS1;bS1 wS1-;wQ bad_input;bQ -bS1;wQ wS1/";
    const QUEEN_FIRST_BAD: &str = r#"wQ;bG1 -wQ;wA1 wQ/;bA1 -bG1;bad_input bad_input"#;

    #[test]
    fn parses_pgn_tags_and_decimal_turn_numbers() {
        let history = History::from_pgn_str(
            "[GameType \"ignored\"] [GameType \"Base+MLP\"]\n\
             [Result \"1/2-1/2\"]\n\
             ١. wA1\n\
             2. bA1 -wA1\n\
             Ⅲ. bA2 -wA1\n\
             3. pass",
        )
        .expect("valid PGN");
        assert_eq!(history.game_type, GameType::MLP);
        assert_eq!(history.result, GameResult::Draw);
        assert_eq!(
            history.moves,
            [
                ("wA1".to_string(), "".to_string()),
                ("bA1".to_string(), "-wA1".to_string()),
                ("pass".to_string(), "".to_string()),
            ]
        );
    }

    #[test]
    fn recognizes_unicode_decimal_uhp_turns() {
        assert!(History::is_uhp_turn("White[١٢]"));
        assert!(History::is_uhp_turn("Black[2]"));
        assert!(!History::is_uhp_turn("White[Ⅲ]"));
        assert!(!History::is_uhp_turn("Black[]"));
    }

    #[test]
    fn parses_full_metadata_game_string() {
        let history = History::from_uhp_str(FULL_METADATA_GAME).expect("valid UHP");
        assert_eq!(history.moves.len(), 56);
        assert_eq!(history.game_type, GameType::MLP);
        assert_eq!(history.result, GameResult::Unknown);
    }

    #[test]
    fn parses_moves_when_metadata_missing() {
        let history = History::from_uhp_str(IMPLICIT_METADATA_GAME).expect("implicit UHP");
        assert_eq!(history.moves.len(), 48);
        assert_eq!(history.game_type, GameType::Base);
        assert_eq!(history.result, GameResult::Unknown);
        assert_eq!(history.moves.first().map(|m| m.0.as_str()), Some("wA1"));
    }

    #[test]
    fn upgrades_game_type_based_on_moves() {
        let history = History::from_uhp_str(BASE_DECLARED_GAME).expect("upgrade game type");
        assert_eq!(history.moves.len(), 35);
        assert_eq!(history.game_type, GameType::MLP);
    }

    #[test]
    fn prefers_computed_result_over_declared_state() {
        let history = History::from_uhp_str(RESULT_MISMATCH_GAME).expect("mismatch resilience");
        assert_eq!(history.moves.len(), 2);
        assert_eq!(history.result, GameResult::Unknown);
    }

    /// Suppressed replay never sets `game_status`, so a UHP that ends on its third repetition
    /// used to come back `Unknown` instead of `Draw`.
    #[test]
    fn computes_a_draw_for_a_final_ply_threefold() {
        let uhp =
            std::fs::read_to_string("./test_pgns/regressions/shuffle_check.uhp").expect("fixture");
        let history = History::from_uhp_str(&uhp).expect("valid UHP");
        assert_eq!(history.result, GameResult::Draw);
    }

    #[test]
    fn returns_partial_history_error() {
        match History::from_uhp_str(PARTIAL_GAME) {
            Err(GameError::PartialHistory {
                history,
                turn,
                reason,
            }) => {
                assert_eq!(turn, 2);
                assert_eq!(history.moves.len(), 2);
                assert_eq!(history.moves[0].0, "wS1");
                assert_eq!(history.moves[1].0, "bS1");
                assert!(reason.contains("bad_input"));
            }
            other => panic!("expected partial history error, got {other:?}"),
        }
    }

    #[test]
    fn replay_errors_report_early_turns_and_preserve_declared_results() {
        for (uhp, expected_turn, expected_result, expected_reason) in [
            (
                "Base;WhiteWins;White[1];not-a-piece",
                0,
                GameResult::Winner(Color::White),
                None,
            ),
            (
                "Base;BlackWins;Black[1];wS1;not-a-piece -wS1",
                1,
                GameResult::Winner(Color::Black),
                None,
            ),
            (
                "wS1 bad_input;not-a-piece -wS1",
                0,
                GameResult::Unknown,
                Some("bad_input"),
            ),
        ] {
            match History::from_uhp_str(uhp) {
                Err(GameError::PartialHistory {
                    history,
                    turn,
                    reason,
                }) => {
                    assert_eq!(turn, expected_turn);
                    assert_eq!(history.moves.len(), expected_turn);
                    assert_eq!(history.result, expected_result);
                    if let Some(expected_reason) = expected_reason {
                        assert!(reason.contains(expected_reason));
                    } else {
                        assert!(!reason.is_empty());
                    }
                }
                other => panic!("expected partial history error, got {other:?}"),
            }
        }
    }

    #[test]
    fn parse_uhp_keeps_moves_for_caller_validation() {
        let history = History::parse_uhp_str_without_replay(PARTIAL_GAME).unwrap();
        assert_eq!(history.moves.len(), 5);
        assert_eq!(
            history
                .moves
                .get(2)
                .map(|(piece, position)| (piece.as_str(), position.as_str())),
            Some(("wQ", "bad_input")),
        );
    }

    #[test]
    fn q_first_still_returns_partial_history_error() {
        match History::from_uhp_str(QUEEN_FIRST_BAD) {
            Err(GameError::PartialHistory {
                history,
                turn,
                reason,
            }) => {
                assert_eq!(turn, 4);
                assert_eq!(history.moves.len(), 4);
                assert_eq!(history.moves[0].0, "wQ");
                assert!(reason.contains("bad_input"));
            }
            other => panic!("expected partial history error, got {other:?}"),
        }
    }
}
