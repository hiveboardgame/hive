use crate::{
    board::Board,
    bug::Bug,
    color::Color,
    mid_move_board::MidMoveBoard,
    piece::Piece,
    position::Position,
};
use std::collections::{hash_map::Entry, HashMap, VecDeque};

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct RouteStep {
    pub position: Position,
    pub level: usize,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum RouteKind {
    Walk,
    Jump,
    Throw,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Route {
    pub kind: RouteKind,
    pub steps: Vec<RouteStep>,
}

impl Board {
    /// Read on the board before the move. A mosquito does not climb when one of its bugs can get
    /// there without, since that would look like a different bug's move.
    pub fn route(&self, mover: Color, piece: Piece, from: Position, to: Position) -> Option<Route> {
        if from == to || self.top_piece(from) != Some(piece) {
            return None;
        }
        // A piece that could reach the target itself is drawn moving itself, not thrown.
        if piece.is_color(mover) && !self.is_pinned(piece) {
            if let Some(route) = self.own_route(from, to) {
                return Some(route);
            }
        }
        self.throw_route(mover, from, to)
    }

    fn own_route(&self, from: Position, to: Position) -> Option<Route> {
        match self.top_bug(from)? {
            Bug::Mosquito if self.level(from) == 1 => self
                .neighbors(from)
                .filter_map(|stack| stack.top_piece().map(|piece| piece.bug()))
                .filter(|bug| *bug != Bug::Mosquito)
                .filter_map(|bug| self.route_as(bug, from, to))
                .min_by_key(|route| {
                    let climbs = route.kind == RouteKind::Walk
                        && route.steps.iter().any(|step| step.level > 0);
                    (climbs, route.steps.len())
                }),
            Bug::Mosquito => self.route_as(Bug::Beetle, from, to),
            bug => self.route_as(bug, from, to),
        }
    }

    // Multi-step routes are rebuilt from the generators' own steps, so finding one proves the
    // move legal; single steps need the generator's word.
    fn route_as(&self, bug: Bug, from: Position, to: Position) -> Option<Route> {
        let (kind, positions) = match bug {
            Bug::Ant => (RouteKind::Walk, self.ant_positions(from, to)?),
            Bug::Spider => (RouteKind::Walk, self.spider_positions(from, to)?),
            Bug::Ladybug => (RouteKind::Walk, self.ladybug_positions(from, to)?),
            Bug::Grasshopper => (RouteKind::Jump, self.grasshopper_positions(from, to)?),
            Bug::Beetle | Bug::Pillbug | Bug::Queen => {
                let reachable =
                    !Bug::scan_moves_as_bug_while(bug, from, self, &mut |pos| pos != to);
                (RouteKind::Walk, reachable.then(|| vec![from, to])?)
            }
            Bug::Mosquito => return None,
        };
        Some(self.route_through(kind, &positions))
    }

    fn throw_route(&self, mover: Color, from: Position, to: Position) -> Option<Route> {
        let (_, thrower) = self
            .ability_pieces_around(mover, from)
            .find(|(_, ability)| Bug::can_throw_piece_to(*ability, from, to, self))?;
        Some(self.route_through(RouteKind::Throw, &[from, thrower, to]))
    }

    fn route_through(&self, kind: RouteKind, positions: &[Position]) -> Route {
        let steps = positions
            .iter()
            .enumerate()
            .map(|(index, position)| RouteStep {
                position: *position,
                level: if index == 0 {
                    self.level(*position).saturating_sub(1)
                } else {
                    self.level(*position)
                },
            })
            .collect();
        Route { kind, steps }
    }

    fn ant_positions(&self, from: Position, to: Position) -> Option<Vec<Position>> {
        let board = MidMoveBoard::new(self, from);
        let mut came_from = HashMap::from([(from, from)]);
        let mut frontier = VecDeque::from([from]);
        while let Some(position) = frontier.pop_front() {
            if position == to {
                let mut path = vec![to];
                let mut current = to;
                while current != from {
                    current = *came_from.get(&current)?;
                    path.push(current);
                }
                path.reverse();
                return Some(path);
            }
            for next in Bug::crawl_negative_space(position, &board) {
                if let Entry::Vacant(entry) = came_from.entry(next) {
                    entry.insert(position);
                    frontier.push_back(next);
                }
            }
        }
        None
    }

    fn spider_positions(&self, from: Position, to: Position) -> Option<Vec<Position>> {
        let board = MidMoveBoard::new(self, from);
        for first in Bug::crawl_negative_space(from, &board) {
            for second in Bug::crawl_negative_space(first, &board).filter(|pos| *pos != from) {
                if Bug::crawl_negative_space(second, &board)
                    .any(|third| third == to && third != from && third != first)
                {
                    return Some(vec![from, first, second, to]);
                }
            }
        }
        None
    }

    fn ladybug_positions(&self, from: Position, to: Position) -> Option<Vec<Position>> {
        for first in Bug::climb(from, self) {
            let riding_level = self.level(first) + 1;
            for second in self.positions_taken_around(first).filter(|pos| {
                *pos != from && !self.gated(riding_level.max(self.level(*pos) + 1), first, *pos)
            }) {
                if self
                    .positions_available_around(second)
                    .any(|third| third == to && !self.gated(self.level(second) + 1, second, to))
                {
                    return Some(vec![from, first, second, to]);
                }
            }
        }
        None
    }

    fn grasshopper_positions(&self, from: Position, to: Position) -> Option<Vec<Position>> {
        self.positions_taken_around(from).find_map(|first| {
            let direction = from.direction(first);
            let mut path = vec![from];
            let mut current = first;
            while self.occupied(current) {
                path.push(current);
                current = current.to(direction);
            }
            (current == to).then(|| {
                path.push(to);
                path
            })
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{
        fuzz_tests::{play_random_action, Rng, GAME_TYPES},
        game_result::GameResult,
        state::State,
    };

    fn piece(bug: Bug, color: Color, order: usize) -> Piece {
        Piece::new_from(bug, color, order)
    }

    fn board_with(pieces: &[(i32, i32, Piece)]) -> Board {
        let mut board = Board::new();
        for (q, r, piece) in pieces {
            board.insert(Position::new(*q, *r), *piece, true);
        }
        board
    }

    fn positions(route: &Route) -> Vec<(i32, i32, usize)> {
        route
            .steps
            .iter()
            .map(|step| (step.position.q, step.position.r, step.level))
            .collect()
    }

    fn assert_route_is_legal(board: &Board, from: Position, to: Position, route: &Route) {
        let first = route.steps.first().expect("a route has a start");
        let last = route.steps.last().expect("a route has an end");
        assert_eq!(first.position, from);
        assert_eq!(first.level, board.level(from) - 1);
        assert_eq!(last.position, to);
        assert_eq!(last.level, board.level(to));
        for step in &route.steps[1..] {
            assert_eq!(step.level, board.level(step.position));
        }
        let pairs = route.steps.windows(2);
        match route.kind {
            RouteKind::Walk => {
                let level_without_mover =
                    |position: Position| board.level(position) - usize::from(position == from);
                for pair in pairs {
                    let (a, b) = (pair[0], pair[1]);
                    assert!(a.position.is_neighbor(b.position), "{route:?}");
                    if a.level == 0 && b.level == 0 {
                        let (left, right) = a.position.common_adjacent_positions(b.position);
                        let (left, right) = (level_without_mover(left), level_without_mover(right));
                        assert!(left > 0 || right > 0, "{route:?} leaves the hive");
                        assert!(left == 0 || right == 0, "{route:?} squeezes through a gate");
                    }
                }
                let mut seen = route
                    .steps
                    .iter()
                    .map(|step| step.position)
                    .collect::<Vec<_>>();
                seen.sort();
                seen.dedup();
                assert_eq!(seen.len(), route.steps.len(), "{route:?} revisits a hex");
            }
            RouteKind::Jump => {
                let direction = from.direction(route.steps[1].position);
                for pair in pairs {
                    assert_eq!(pair[0].position.to(direction), pair[1].position);
                }
                for step in &route.steps[1..route.steps.len() - 1] {
                    assert!(board.occupied(step.position));
                }
            }
            RouteKind::Throw => {
                assert_eq!(route.steps.len(), 3);
                let thrower = route.steps[1].position;
                assert!(thrower.is_neighbor(from) && thrower.is_neighbor(to));
                assert!(matches!(
                    board.top_bug(thrower),
                    Some(Bug::Pillbug | Bug::Mosquito)
                ));
            }
        }
    }

    #[test]
    fn a_queen_crawls_one_hex() {
        let queen = piece(Bug::Queen, Color::White, 0);
        let board = board_with(&[(0, 0, piece(Bug::Queen, Color::Black, 0)), (1, 0, queen)]);
        let route = board
            .route(
                Color::White,
                queen,
                Position::new(1, 0),
                Position::new(1, -1),
            )
            .expect("legal crawl");
        assert_eq!(route.kind, RouteKind::Walk);
        assert_eq!(positions(&route), vec![(1, 0, 0), (1, -1, 0)]);
    }

    #[test]
    fn an_ant_takes_the_shortest_way_round() {
        let ant = piece(Bug::Ant, Color::White, 1);
        let board = board_with(&[
            (0, 0, piece(Bug::Queen, Color::Black, 0)),
            (1, 0, piece(Bug::Queen, Color::White, 0)),
            (2, 0, piece(Bug::Spider, Color::White, 1)),
            (3, 0, ant),
        ]);
        let from = Position::new(3, 0);
        let to = Position::new(-1, 0);
        let route = board
            .route(Color::White, ant, from, to)
            .expect("legal ant move");
        assert_route_is_legal(&board, from, to, &route);
        assert_eq!(route.steps.len(), 6);
    }

    #[test]
    fn an_ant_never_enters_a_gated_pocket() {
        let ant = piece(Bug::Ant, Color::White, 1);
        let board = board_with(&[
            (1, -1, piece(Bug::Queen, Color::White, 0)),
            (2, -1, piece(Bug::Queen, Color::Black, 0)),
            (2, 0, piece(Bug::Spider, Color::White, 1)),
            (1, 1, piece(Bug::Spider, Color::Black, 1)),
            (0, 1, piece(Bug::Beetle, Color::White, 1)),
            (3, 0, ant),
        ]);
        let from = Position::new(3, 0);
        let pocket = Position::new(1, 0);
        assert!(board.gated(1, Position::new(0, 0), pocket));
        assert_eq!(board.route(Color::White, ant, from, pocket), None);
        let mouth = Position::new(0, 0);
        let route = board
            .route(Color::White, ant, from, mouth)
            .expect("the pocket's mouth is reachable");
        assert_route_is_legal(&board, from, mouth, &route);
    }

    #[test]
    fn a_spider_takes_exactly_three_steps() {
        let spider = piece(Bug::Spider, Color::White, 1);
        let board = board_with(&[
            (0, 0, piece(Bug::Queen, Color::Black, 0)),
            (1, 0, piece(Bug::Queen, Color::White, 0)),
            (2, 0, spider),
        ]);
        let from = Position::new(2, 0);
        for to in board.moves_for_piece(Color::White, spider) {
            let route = board
                .route(Color::White, spider, from, to)
                .expect("every spider target has a route");
            assert_route_is_legal(&board, from, to, &route);
            assert_eq!(route.steps.len(), 4);
        }
    }

    #[test]
    fn a_grasshopper_jumps_along_the_line_it_clears() {
        let grasshopper = piece(Bug::Grasshopper, Color::White, 1);
        let mut board = board_with(&[
            (0, 0, piece(Bug::Queen, Color::Black, 0)),
            (1, 0, piece(Bug::Queen, Color::White, 0)),
            (2, 0, grasshopper),
        ]);
        board.insert(
            Position::new(0, 0),
            piece(Bug::Beetle, Color::White, 1),
            false,
        );
        let from = Position::new(2, 0);
        let to = Position::new(-1, 0);
        let route = board
            .route(Color::White, grasshopper, from, to)
            .expect("legal jump");
        assert_eq!(route.kind, RouteKind::Jump);
        assert_eq!(
            positions(&route),
            vec![(2, 0, 0), (1, 0, 1), (0, 0, 2), (-1, 0, 0)]
        );
    }

    #[test]
    fn a_beetle_climbs_on_and_drops_off() {
        let beetle = piece(Bug::Beetle, Color::White, 1);
        let mut board = board_with(&[
            (0, 0, piece(Bug::Queen, Color::Black, 0)),
            (1, 0, piece(Bug::Queen, Color::White, 0)),
            (2, 0, beetle),
        ]);
        let climb = board
            .route(
                Color::White,
                beetle,
                Position::new(2, 0),
                Position::new(1, 0),
            )
            .expect("legal climb");
        assert_eq!(positions(&climb), vec![(2, 0, 0), (1, 0, 1)]);

        board
            .move_piece(
                beetle,
                Position::new(2, 0),
                Position::new(1, 0),
                3,
                Color::White,
            )
            .expect("climb plays");
        let drop = board
            .route(
                Color::White,
                beetle,
                Position::new(1, 0),
                Position::new(1, -1),
            )
            .expect("legal drop");
        assert_eq!(positions(&drop), vec![(1, 0, 1), (1, -1, 0)]);
    }

    #[test]
    fn a_ladybug_goes_up_over_and_down() {
        let ladybug = piece(Bug::Ladybug, Color::White, 0);
        let board = board_with(&[
            (0, 0, piece(Bug::Queen, Color::Black, 0)),
            (1, 0, piece(Bug::Queen, Color::White, 0)),
            (2, 0, ladybug),
        ]);
        let from = Position::new(2, 0);
        let to = Position::new(-1, 0);
        let route = board
            .route(Color::White, ladybug, from, to)
            .expect("legal ladybug move");
        assert_eq!(
            positions(&route),
            vec![(2, 0, 0), (1, 0, 1), (0, 0, 1), (-1, 0, 0)]
        );
    }

    #[test]
    fn a_mosquito_moves_like_the_bug_it_copies() {
        let mosquito = piece(Bug::Mosquito, Color::White, 0);
        let board = board_with(&[
            (0, 0, piece(Bug::Queen, Color::Black, 0)),
            (1, 0, piece(Bug::Grasshopper, Color::White, 1)),
            (2, 0, mosquito),
        ]);
        let route = board
            .route(
                Color::White,
                mosquito,
                Position::new(2, 0),
                Position::new(-1, 0),
            )
            .expect("mosquito jumps as a grasshopper");
        assert_eq!(route.kind, RouteKind::Jump);
    }

    #[test]
    fn a_mosquito_slides_rather_than_copying_a_longer_route() {
        let mosquito = piece(Bug::Mosquito, Color::White, 0);
        let queen = piece(Bug::Queen, Color::Black, 0);
        let ladybug = piece(Bug::Ladybug, Color::White, 0);
        let (from, to) = (Position::new(0, 0), Position::new(1, -1));
        for (first, second) in [(queen, ladybug), (ladybug, queen)] {
            let board = board_with(&[(1, 0, first), (0, 1, second), (0, 0, mosquito)]);
            let route = board
                .route(Color::White, mosquito, from, to)
                .expect("legal crawl");
            assert_eq!(positions(&route), vec![(0, 0, 0), (1, -1, 0)]);
        }
    }

    #[test]
    fn a_mosquito_takes_a_longer_slide_over_a_shorter_climb() {
        let mosquito = piece(Bug::Mosquito, Color::White, 0);
        let board = board_with(&[
            (0, 0, piece(Bug::Ladybug, Color::White, 0)),
            (1, 0, piece(Bug::Ant, Color::Black, 1)),
            (2, 0, piece(Bug::Queen, Color::Black, 0)),
            (1, -1, mosquito),
        ]);
        let (from, to) = (Position::new(1, -1), Position::new(0, 1));
        let climb = board.ladybug_positions(from, to).expect("a ladybug hop");
        let route = board
            .route(Color::White, mosquito, from, to)
            .expect("legal ant move");
        assert!(route.steps.len() > climb.len());
        assert!(route.steps.iter().all(|step| step.level == 0));
        assert_route_is_legal(&board, from, to, &route);
    }

    #[test]
    fn a_mosquito_on_the_hive_moves_like_a_beetle() {
        let mosquito = piece(Bug::Mosquito, Color::White, 0);
        let mut board = board_with(&[
            (0, 0, piece(Bug::Queen, Color::Black, 0)),
            (1, 0, piece(Bug::Queen, Color::White, 0)),
            (2, 0, piece(Bug::Beetle, Color::White, 1)),
            (2, -1, mosquito),
        ]);
        board
            .move_piece(
                mosquito,
                Position::new(2, -1),
                Position::new(2, 0),
                4,
                Color::White,
            )
            .expect("mosquito climbs as a beetle");
        let route = board
            .route(
                Color::White,
                mosquito,
                Position::new(2, 0),
                Position::new(1, 0),
            )
            .expect("mosquito steps across the top");
        assert_eq!(positions(&route), vec![(2, 0, 1), (1, 0, 1)]);
    }

    #[test]
    fn a_thrown_piece_is_lifted_over_the_pillbug() {
        let enemy = piece(Bug::Ant, Color::Black, 1);
        let board = board_with(&[
            (0, 0, piece(Bug::Queen, Color::White, 0)),
            (-1, 0, piece(Bug::Queen, Color::Black, 0)),
            (1, 1, enemy),
            (1, 0, piece(Bug::Pillbug, Color::White, 0)),
            (-2, 0, piece(Bug::Spider, Color::Black, 1)),
        ]);
        let (from, to) = (Position::new(1, 1), Position::new(2, 0));
        assert!(board.is_valid_move(Color::White, enemy, from, to));
        let route = board
            .route(Color::White, enemy, from, to)
            .expect("legal throw");
        assert_eq!(route.kind, RouteKind::Throw);
        assert_eq!(positions(&route), vec![(1, 1, 0), (1, 0, 1), (2, 0, 0)]);
    }

    #[test]
    fn an_own_piece_walks_where_it_can_and_is_thrown_where_it_cannot() {
        let queen = piece(Bug::Queen, Color::White, 0);
        let board = board_with(&[
            (2, 0, piece(Bug::Queen, Color::Black, 0)),
            (0, 0, queen),
            (1, 0, piece(Bug::Pillbug, Color::White, 0)),
            (3, 0, piece(Bug::Ant, Color::Black, 1)),
        ]);
        let from = Position::new(0, 0);
        let walk = board
            .route(Color::White, queen, from, Position::new(1, -1))
            .expect("legal crawl");
        assert_eq!(walk.kind, RouteKind::Walk);
        let thrown_to = Position::new(1, 1);
        assert!(board.is_valid_move(Color::White, queen, from, thrown_to));
        let throw = board
            .route(Color::White, queen, from, thrown_to)
            .expect("legal throw");
        assert_eq!(positions(&throw), vec![(0, 0, 0), (1, 0, 1), (1, 1, 0)]);
    }

    #[test]
    fn no_route_without_a_legal_move() {
        let queen = piece(Bug::Queen, Color::White, 0);
        let board = board_with(&[(0, 0, piece(Bug::Queen, Color::Black, 0)), (1, 0, queen)]);
        assert_eq!(
            board.route(
                Color::White,
                queen,
                Position::new(1, 0),
                Position::new(5, 5)
            ),
            None
        );
        assert_eq!(
            board.route(
                Color::Black,
                queen,
                Position::new(1, 0),
                Position::new(1, -1)
            ),
            None
        );
        let unplayed = piece(Bug::Ant, Color::White, 1);
        assert_eq!(
            board.route(
                Color::White,
                unplayed,
                Position::new(2, 0),
                Position::new(1, -1)
            ),
            None
        );
    }

    #[test]
    fn every_legal_move_in_random_games_has_a_legal_route() {
        for seed in 0..60 {
            let mut rng = Rng::new(seed);
            let mut state = State::new(GAME_TYPES[rng.pick(GAME_TYPES.len())], false);
            for _ in 0..120 {
                let mover = state.turn_color;
                for ((piece, from), targets) in state.board.moves(mover) {
                    for to in targets {
                        let route = state
                            .board
                            .route(mover, piece, from, to)
                            .unwrap_or_else(|| panic!("seed {seed}: {piece} {from} -> {to}"));
                        assert_route_is_legal(&state.board, from, to, &route);
                    }
                }
                if !play_random_action(&mut state, &mut rng) {
                    break;
                }
            }
        }
    }

    #[test]
    fn no_illegal_move_in_random_games_has_a_route() {
        for seed in 0..30 {
            let mut rng = Rng::new(seed);
            let mut state = State::new(GAME_TYPES[rng.pick(GAME_TYPES.len())], false);
            for _ in 0..120 {
                let mover = state.turn_color;
                let legal = state
                    .board
                    .moves(mover)
                    .into_iter()
                    .flat_map(|((piece, from), targets)| {
                        targets.into_iter().map(move |to| (piece, from, to))
                    })
                    .collect::<std::collections::HashSet<_>>();
                let near = state
                    .board
                    .all_taken_positions()
                    .flat_map(|position| position.positions_around().chain([position]))
                    .flat_map(|position| position.positions_around().chain([position]))
                    .collect::<std::collections::HashSet<_>>();
                let checks_routes = state.board.queen_played(mover)
                    && state.board.game_result() == GameResult::Unknown;
                for from in state.board.all_taken_positions().filter(|_| checks_routes) {
                    let Some(piece) = state.board.top_piece(from) else {
                        continue;
                    };
                    if state.board.last_moved == Some((piece, from)) {
                        continue;
                    }
                    for to in &near {
                        let routed = state.board.route(mover, piece, from, *to).is_some();
                        assert_eq!(
                            routed,
                            legal.contains(&(piece, from, *to)),
                            "seed {seed}: {piece} {from} -> {to}"
                        );
                    }
                }
                if !play_random_action(&mut state, &mut rng) {
                    break;
                }
            }
        }
    }
}
