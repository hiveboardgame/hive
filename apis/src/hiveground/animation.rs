use super::{build::reserve_slot_position, config::ReserveLayout};
use crate::common::{hex_width, AnimationTiming, SvgPos};
use hive_lib::{Board, Color, GameType, Piece, Position, RouteKind};
use shared_types::GameId;
use std::str::FromStr;

const PASS: &str = "pass";
const ARC_HEIGHT: f32 = 14.0;
const ARC_GROWTH: f32 = 0.12;
const SPAWN_STEPS: f64 = 3.0;
const EASE_HEXES: f32 = 0.5;
const SAME_ROW: f32 = 0.5;
const SETTLE_HEXES: f32 = 0.5;
// A slide pivots on the corner where the lines through both hex centres, parallel to the
// passed piece's edges, meet: 4/3 of the way from that piece's centre to the step's midpoint.
// The sliding tile then keeps a full hex spacing from the piece and never overlaps it.
const PIVOT_REACH: f32 = 4.0 / 3.0;

#[derive(Clone, Debug, Default, PartialEq)]
pub struct DisplayScope {
    pub game_id: Option<GameId>,
    pub analysis_generation: Option<u64>,
    pub explorer_plays: u64,
}

#[derive(Clone, Debug, PartialEq)]
pub struct DisplayedPosition {
    pub scope: DisplayScope,
    pub game_type: GameType,
    pub moves: Vec<(String, String)>,
    pub board: Board,
    pub to_move: Color,
    pub live_plies: Option<usize>,
    pub explorer_preview: bool,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum FlightKind {
    Walk,
    Jump,
    Throw,
    Spawn,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ReserveEnd {
    Start,
    Finish,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct ReserveSlot {
    pub end: ReserveEnd,
    pub color: Color,
    single_row: Option<(Position, usize)>,
    double_row: Option<(Position, usize)>,
    fixed_row: Option<(Position, usize)>,
}

impl ReserveSlot {
    fn new(end: ReserveEnd, piece: Piece, reserve_board: &Board, game_type: GameType) -> Self {
        let slot = |layout| {
            reserve_slot_position(reserve_board, game_type, piece.color(), piece.bug(), layout)
        };
        Self {
            end,
            color: piece.color(),
            single_row: slot(ReserveLayout::SingleRow),
            double_row: slot(ReserveLayout::DoubleRow),
            fixed_row: slot(ReserveLayout::FixedRow),
        }
    }

    pub fn in_layout(&self, layout: ReserveLayout) -> Option<(Position, usize)> {
        match layout {
            ReserveLayout::SingleRow => self.single_row,
            ReserveLayout::DoubleRow => self.double_row,
            ReserveLayout::FixedRow | ReserveLayout::Overlapped => self.fixed_row,
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Waypoint {
    Hex {
        position: Position,
        level: usize,
    },
    Corner {
        pivot: Position,
        from: Position,
        to: Position,
    },
}

impl Waypoint {
    pub fn point(&self, three_d: bool) -> FlightPoint {
        match *self {
            Self::Hex { position, level } => FlightPoint {
                at: SvgPos::center_for_level(position, level, three_d),
                ground: SvgPos::center_for_level(position, 0, three_d),
                shadow: shadow_at(level),
            },
            Self::Corner { pivot, from, to } => {
                let pivot = SvgPos::center_for_level(pivot, 0, three_d);
                let from = SvgPos::center_for_level(from, 0, three_d);
                let to = SvgPos::center_for_level(to, 0, three_d);
                let middle = ((from.0 + to.0) / 2.0, (from.1 + to.1) / 2.0);
                let at = (
                    pivot.0 + (middle.0 - pivot.0) * PIVOT_REACH,
                    pivot.1 + (middle.1 - pivot.1) * PIVOT_REACH,
                );
                FlightPoint {
                    at,
                    ground: at,
                    shadow: 1.0,
                }
            }
        }
    }
}

// Only a piece on the ground casts a shadow, as on the resting board.
pub fn shadow_at(level: usize) -> f32 {
    if level == 0 {
        1.0
    } else {
        0.0
    }
}

#[derive(Clone, Debug, PartialEq)]
pub struct PlannedFlight {
    pub piece: Piece,
    pub kind: FlightKind,
    pub waypoints: Vec<Waypoint>,
    pub reserve: Option<ReserveSlot>,
    pub hidden: Option<(Piece, Position)>,
}

impl PlannedFlight {
    pub fn motion(&self, timing: &AnimationTiming) -> Motion {
        match self.kind {
            FlightKind::Spawn => Motion::Fixed {
                duration_ms: SPAWN_STEPS * timing.step_ms,
            },
            _ => Motion::Steady {
                speed: f64::from(hex_width()) / timing.step_ms,
                ease: hex_width() * EASE_HEXES,
            },
        }
    }

    pub fn arcs(&self) -> bool {
        self.kind != FlightKind::Walk
    }
}

struct Ply<'a> {
    piece: Piece,
    mover: Color,
    before: &'a Board,
    after: &'a Board,
}

// Passes between two positions don't count as plies; any other gap snaps, except an
// opponent's ply followed by the premove it triggered, which played instantly.
pub fn plan_flight(
    previous: &DisplayedPosition,
    next: &DisplayedPosition,
    premove: Option<(Piece, Position)>,
) -> Option<PlannedFlight> {
    if previous.scope != next.scope || previous.game_type != next.game_type {
        return None;
    }
    if next.moves.len() > previous.moves.len() && next.moves.starts_with(&previous.moves) {
        let added = &next.moves[previous.moves.len()..];
        let added = without_premove(added, premove, &next.board).unwrap_or(added);
        let ply = single_ply(added, previous.to_move, &previous.board, &next.board)?;
        forward_flight(&ply, previous.game_type)
    } else if previous.moves.len() > next.moves.len() && previous.moves.starts_with(&next.moves) {
        let ply = single_ply(
            &previous.moves[next.moves.len()..],
            next.to_move,
            &next.board,
            &previous.board,
        )?;
        backward_flight(&ply, next.game_type)
    } else {
        None
    }
}

fn without_premove<'a>(
    plies: &'a [(String, String)],
    premove: Option<(Piece, Position)>,
    after: &Board,
) -> Option<&'a [(String, String)]> {
    let (piece, target) = premove?;
    let last_played = plies.iter().rposition(|(played, _)| played != PASS)?;
    let (earlier, triggered) = plies.split_at(last_played);
    let (last, _) = triggered.split_first()?;
    let landed = after.position_of_piece(piece) == Some(target);
    let earlier_plays = earlier.iter().any(|(played, _)| played != PASS);
    (Piece::from_str(&last.0).ok() == Some(piece) && landed && earlier_plays).then_some(earlier)
}

fn single_ply<'a>(
    plies: &[(String, String)],
    first_mover: Color,
    before: &'a Board,
    after: &'a Board,
) -> Option<Ply<'a>> {
    let mut played = plies
        .iter()
        .enumerate()
        .filter(|(_, (piece, _))| piece != PASS);
    let (index, (piece, _)) = played.next()?;
    if played.next().is_some() {
        return None;
    }
    let mover = if index % 2 == 0 {
        first_mover
    } else {
        first_mover.opposite_color()
    };
    Some(Ply {
        piece: Piece::from_str(piece).ok()?,
        mover,
        before,
        after,
    })
}

fn forward_flight(ply: &Ply, game_type: GameType) -> Option<PlannedFlight> {
    let to = ply.after.position_of_piece(ply.piece)?;
    let Some(from) = ply.before.position_of_piece(ply.piece) else {
        return Some(PlannedFlight {
            piece: ply.piece,
            kind: FlightKind::Spawn,
            waypoints: vec![Waypoint::Hex {
                position: to,
                level: ply.before.level(to),
            }],
            reserve: Some(ReserveSlot::new(
                ReserveEnd::Start,
                ply.piece,
                ply.before,
                game_type,
            )),
            hidden: Some((ply.piece, to)),
        });
    };
    let (kind, waypoints) = route_waypoints(ply, from, to)?;
    Some(PlannedFlight {
        piece: ply.piece,
        kind,
        waypoints,
        reserve: None,
        hidden: Some((ply.piece, to)),
    })
}

fn backward_flight(ply: &Ply, game_type: GameType) -> Option<PlannedFlight> {
    let to = ply.after.position_of_piece(ply.piece)?;
    let Some(from) = ply.before.position_of_piece(ply.piece) else {
        return Some(PlannedFlight {
            piece: ply.piece,
            kind: FlightKind::Spawn,
            waypoints: vec![Waypoint::Hex {
                position: to,
                level: ply.before.level(to),
            }],
            reserve: Some(ReserveSlot::new(
                ReserveEnd::Finish,
                ply.piece,
                ply.before,
                game_type,
            )),
            hidden: None,
        });
    };
    let (kind, mut waypoints) = route_waypoints(ply, from, to)?;
    waypoints.reverse();
    Some(PlannedFlight {
        piece: ply.piece,
        kind,
        waypoints,
        reserve: None,
        hidden: Some((ply.piece, from)),
    })
}

fn route_waypoints(ply: &Ply, from: Position, to: Position) -> Option<(FlightKind, Vec<Waypoint>)> {
    let route = ply.before.route(ply.mover, ply.piece, from, to)?;
    let kind = match route.kind {
        RouteKind::Walk => FlightKind::Walk,
        RouteKind::Jump => FlightKind::Jump,
        RouteKind::Throw => FlightKind::Throw,
    };
    let occupied_without_mover =
        |position: Position| ply.before.level(position) > usize::from(position == from);
    let mut waypoints = Vec::with_capacity(route.steps.len() * 2);
    for (index, step) in route.steps.iter().enumerate() {
        if let Some(previous) = index.checked_sub(1).map(|index| route.steps[index]) {
            let slides = kind == FlightKind::Walk && previous.level == 0 && step.level == 0;
            let (left, right) = previous.position.common_adjacent_positions(step.position);
            let pivot = [left, right]
                .into_iter()
                .find(|position| occupied_without_mover(*position));
            if let Some(pivot) = pivot.filter(|_| slides) {
                waypoints.push(Waypoint::Corner {
                    pivot,
                    from: previous.position,
                    to: step.position,
                });
            }
        }
        waypoints.push(Waypoint::Hex {
            position: step.position,
            level: step.level,
        });
    }
    Some((kind, waypoints))
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Motion {
    Steady { speed: f64, ease: f32 },
    Fixed { duration_ms: f64 },
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct FlightPoint {
    pub at: (f32, f32),
    pub ground: (f32, f32),
    pub shadow: f32,
}

#[derive(Clone, Debug, PartialEq)]
pub struct FlightPath {
    points: Vec<FlightPoint>,
    reached: Vec<f32>,
    start_scale: f32,
    end_scale: f32,
    arcs: bool,
    motion: Motion,
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct FlightFrame {
    pub at: (f32, f32),
    pub ground: (f32, f32),
    pub scale: f32,
    pub shadow: f32,
    pub under_origin: f32,
    pub under_target: f32,
}

impl FlightFrame {
    pub fn with_reserve(mut self, end: ReserveEnd) -> Self {
        self.ground = (f32::INFINITY, f32::INFINITY);
        match end {
            ReserveEnd::Start => self.under_origin = 0.0,
            ReserveEnd::Finish => self.under_target = 0.0,
        }
        self
    }
}

fn settled(from_rest: f32, reach: f32) -> f32 {
    if reach <= f32::EPSILON {
        return 0.0;
    }
    let left = 1.0 - (from_rest / reach).clamp(0.0, 1.0);
    left * left * (3.0 - 2.0 * left)
}

impl FlightPath {
    pub fn new(
        points: Vec<FlightPoint>,
        (start_scale, end_scale): (f32, f32),
        arcs: bool,
        motion: Motion,
    ) -> Self {
        let mut reached = Vec::with_capacity(points.len());
        let mut total = 0.0;
        for (index, point) in points.iter().enumerate() {
            if let Some(previous) = index.checked_sub(1).map(|index| points[index]) {
                total += (point.at.0 - previous.at.0).hypot(point.at.1 - previous.at.1);
            }
            reached.push(total);
        }
        Self {
            points,
            reached,
            start_scale,
            end_scale,
            arcs,
            motion,
        }
    }

    pub fn motion(&self) -> Motion {
        self.motion
    }

    fn length(&self) -> f32 {
        self.reached.last().copied().unwrap_or_default()
    }

    pub fn duration_ms(&self) -> f64 {
        match self.motion {
            Motion::Fixed { duration_ms } => duration_ms,
            Motion::Steady { speed, ease } => {
                let ease = ease.min(self.length() / 2.0);
                f64::from(self.length() + 2.0 * ease) / speed
            }
        }
    }

    fn travelled(&self, elapsed_ms: f64) -> f32 {
        let length = self.length();
        let duration = self.duration_ms();
        if duration <= 0.0 {
            return length;
        }
        let elapsed = elapsed_ms.clamp(0.0, duration);
        let travelled = match self.motion {
            Motion::Fixed { .. } => f64::from(length) * ease_in_out(elapsed / duration),
            Motion::Steady { speed, ease } => {
                let ease = f64::from(ease.min(length / 2.0));
                let easing_ms = 2.0 * ease / speed;
                if elapsed < easing_ms {
                    speed * elapsed * elapsed / (2.0 * easing_ms)
                } else if elapsed < duration - easing_ms {
                    ease + speed * (elapsed - easing_ms)
                } else {
                    let left = duration - elapsed;
                    f64::from(length) - speed * left * left / (2.0 * easing_ms)
                }
            }
        };
        (travelled as f32).clamp(0.0, length)
    }

    pub fn frame(&self, elapsed_ms: f64) -> FlightFrame {
        let travelled = self.travelled(elapsed_ms);
        let length = self.length();
        let progress = if length > f32::EPSILON {
            travelled / length
        } else {
            1.0
        };
        let point = self.point_at(travelled);
        let bump = if self.arcs {
            (std::f32::consts::PI * progress).sin()
        } else {
            0.0
        };
        let scale = self.start_scale + (self.end_scale - self.start_scale) * progress;
        let reach = (hex_width() * SETTLE_HEXES).min(length / 2.0);
        FlightFrame {
            at: (point.at.0, point.at.1 - ARC_HEIGHT * bump),
            ground: point.ground,
            scale: scale * (1.0 + ARC_GROWTH * bump),
            shadow: point.shadow,
            under_origin: settled(travelled, reach),
            under_target: settled(length - travelled, reach),
        }
    }

    fn point_at(&self, travelled: f32) -> FlightPoint {
        let segment = self
            .reached
            .partition_point(|reached| *reached < travelled)
            .clamp(1, self.points.len().saturating_sub(1).max(1));
        let (Some(start), Some(end)) = (self.points.get(segment - 1), self.points.get(segment))
        else {
            return self.points.first().copied().unwrap_or(FlightPoint {
                at: (0.0, 0.0),
                ground: (0.0, 0.0),
                shadow: 1.0,
            });
        };
        let span = self.reached[segment] - self.reached[segment - 1];
        let ratio = if span > 0.0 {
            ((travelled - self.reached[segment - 1]) / span).clamp(0.0, 1.0)
        } else {
            1.0
        };
        let lerp = |a: f32, b: f32| a + (b - a) * ratio;
        // Off the ground the flyer covers both hexes it travels between, so it is painted
        // with whichever of them is painted later.
        let airborne = self.arcs || start.shadow < 1.0 || end.shadow < 1.0;
        let ground = if !airborne {
            (
                lerp(start.ground.0, end.ground.0),
                lerp(start.ground.1, end.ground.1),
            )
        } else if painted_before(start.ground, end.ground) {
            end.ground
        } else {
            start.ground
        };
        FlightPoint {
            at: (lerp(start.at.0, end.at.0), lerp(start.at.1, end.at.1)),
            ground,
            shadow: lerp(start.shadow, end.shadow),
        }
    }
}

fn ease_in_out(t: f64) -> f64 {
    if t < 0.5 {
        4.0 * t * t * t
    } else {
        1.0 - (-2.0 * t + 2.0).powi(3) / 2.0
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum FlightLayer {
    UnderEveryStack,
    Over(Position),
}

pub fn painted_after(position: Position, other: Position) -> bool {
    (position.r, position.q) > (other.r, other.q)
}

fn painted_before((x, y): (f32, f32), (other_x, other_y): (f32, f32)) -> bool {
    if (y - other_y).abs() < SAME_ROW {
        x < other_x
    } else {
        y < other_y
    }
}

// Stacks are painted top row first, left to right; the flyer slots into that order where
// its ground point falls, so stack tops and 3D sides overlap it exactly as they would at rest.
pub fn flight_layer(ground: (f32, f32), stacks: &[Position]) -> FlightLayer {
    stacks
        .iter()
        .filter(|position| {
            let center = SvgPos::center_for_level(**position, 0, false);
            !painted_before(ground, center)
        })
        .max_by_key(|position| (position.r, position.q))
        .map_or(FlightLayer::UnderEveryStack, |position| {
            FlightLayer::Over(*position)
        })
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::common::tile_width;
    use hive_lib::{Bug, State};

    fn displayed(moves: &str) -> DisplayedPosition {
        let state = State::new_from_str(moves, "Base+MLP").expect("test game replays");
        DisplayedPosition {
            scope: DisplayScope::default(),
            game_type: state.game_type,
            moves: state.history.moves.clone(),
            board: state.board.clone(),
            to_move: state.turn_color,
            live_plies: None,
            explorer_preview: false,
        }
    }

    fn hex(position: Position, level: usize) -> Waypoint {
        Waypoint::Hex { position, level }
    }

    fn piece(name: &str) -> Piece {
        name.parse().expect("piece")
    }

    const OPENING: &str = "wQ;bQ wQ-;wA1 -wQ;bA1 bQ-";
    const TIMING: AnimationTiming = AnimationTiming { step_ms: 100.0 };

    fn path_of(flight: &PlannedFlight) -> FlightPath {
        FlightPath::new(
            flight
                .waypoints
                .iter()
                .map(|waypoint| waypoint.point(false))
                .collect(),
            (1.0, 1.0),
            flight.arcs(),
            flight.motion(&TIMING),
        )
    }

    #[test]
    fn a_new_ply_flies_forward_along_its_route() {
        let before = displayed(OPENING);
        let after = displayed(&format!("{OPENING};wA1 bA1-"));
        let flight = plan_flight(&before, &after, None).expect("one ply apart");
        let ant = piece("wA1");
        let start = before.board.position_of_piece(ant).expect("ant on board");
        let end = after.board.position_of_piece(ant).expect("ant on board");
        assert_eq!(flight.kind, FlightKind::Walk);
        assert_eq!(flight.waypoints.first(), Some(&hex(start, 0)));
        assert_eq!(flight.waypoints.last(), Some(&hex(end, 0)));
        assert_eq!(flight.hidden, Some((ant, end)));
    }

    #[test]
    fn stepping_back_flies_the_same_route_in_reverse() {
        let before = displayed(OPENING);
        let after = displayed(&format!("{OPENING};wA1 bA1-"));
        let forward = plan_flight(&before, &after, None).expect("forward");
        let backward = plan_flight(&after, &before, None).expect("backward");
        let mut reversed = forward.waypoints.clone();
        reversed.reverse();
        assert_eq!(backward.waypoints, reversed);
        let ant = piece("wA1");
        assert_eq!(
            backward.hidden,
            Some((ant, before.board.position_of_piece(ant).expect("ant")))
        );
    }

    #[test]
    fn a_placement_flies_from_the_reserve_and_back() {
        let before = displayed("wA1");
        let after = displayed("wA1;bG1 wA1-");
        let forward = plan_flight(&before, &after, None).expect("placement");
        assert_eq!(forward.kind, FlightKind::Spawn);
        let reserve = forward.reserve.expect("reserve end");
        assert_eq!(
            (reserve.end, reserve.color),
            (ReserveEnd::Start, Color::Black)
        );
        assert_eq!(
            reserve.in_layout(ReserveLayout::SingleRow),
            reserve_slot_position(
                &before.board,
                before.game_type,
                Color::Black,
                Bug::Grasshopper,
                ReserveLayout::SingleRow
            )
        );

        let backward = plan_flight(&after, &before, None).expect("placement undone");
        let reserve = backward.reserve.expect("reserve end");
        assert_eq!(reserve.end, ReserveEnd::Finish);
        assert_eq!(backward.hidden, None);
    }

    #[test]
    fn jumps_of_more_than_one_ply_snap() {
        let start = displayed("wA1");
        let later = displayed("wA1;bG1 wA1-;wQ -wA1");
        assert_eq!(plan_flight(&start, &later, None), None);
        assert_eq!(plan_flight(&later, &start, None), None);
    }

    #[test]
    fn an_opponents_ply_animates_and_the_premove_it_triggered_snaps() {
        let before = displayed(OPENING);
        let after = displayed(&format!("{OPENING};wA1 bA1-;bG1 bQ/"));
        let grasshopper = piece("bG1");
        let target = after
            .board
            .position_of_piece(grasshopper)
            .expect("grasshopper");
        let flight = plan_flight(&before, &after, Some((grasshopper, target)));
        assert_eq!(flight.map(|flight| flight.piece), Some(piece("wA1")));

        let elsewhere = (grasshopper, Position::new(40, 40));
        assert_eq!(plan_flight(&before, &after, Some(elsewhere)), None);
    }

    #[test]
    fn a_premove_followed_by_a_forced_pass_still_snaps() {
        let before = displayed(OPENING);
        let mut after = displayed(&format!("{OPENING};wA1 bA1-;bG1 bQ/"));
        after.moves.push((PASS.to_string(), String::new()));
        let grasshopper = piece("bG1");
        let target = after
            .board
            .position_of_piece(grasshopper)
            .expect("grasshopper");
        let flight = plan_flight(&before, &after, Some((grasshopper, target)));
        assert_eq!(flight.map(|flight| flight.piece), Some(piece("wA1")));
    }

    #[test]
    fn a_climb_or_an_arc_is_painted_over_both_hexes_it_spans() {
        let ground = Position::new(0, 0);
        for other in [Position::new(1, 0), Position::new(0, 1)] {
            for (from, to) in [(ground, other), (other, ground)] {
                for (level, arcs) in [(1, false), (0, true)] {
                    let path = FlightPath::new(
                        vec![hex(from, 0).point(false), hex(to, level).point(false)],
                        (1.0, 1.0),
                        arcs,
                        Motion::Fixed { duration_ms: 100.0 },
                    );
                    for elapsed in [0.0, 25.0, 50.0, 75.0, 100.0] {
                        assert_eq!(
                            flight_layer(path.frame(elapsed).ground, &[ground, other]),
                            FlightLayer::Over(other),
                            "{from} to {to} at {elapsed}, arcs {arcs}"
                        );
                    }
                }
            }
        }
    }

    #[test]
    fn a_reserve_flight_is_painted_over_every_stack() {
        let stacks = [Position::new(0, 0), Position::new(0, 1)];
        let frame = FlightFrame {
            at: (0.0, 0.0),
            ground: (-100.0, -100.0),
            scale: 1.0,
            shadow: 1.0,
            under_origin: 1.0,
            under_target: 1.0,
        };
        assert_eq!(
            flight_layer(frame.with_reserve(ReserveEnd::Start).ground, &stacks),
            FlightLayer::Over(Position::new(0, 1))
        );
    }

    #[test]
    fn a_different_game_or_variation_snaps() {
        let before = displayed("wA1");
        let mut other_game = displayed("wA1;bG1 wA1-");
        other_game.scope.game_id = Some(GameId("other".to_string()));
        assert_eq!(plan_flight(&before, &other_game, None), None);

        let line = displayed("wA1;bG1 wA1-");
        let sibling = displayed("wA1;bA1 wA1-");
        assert_eq!(plan_flight(&line, &sibling, None), None);

        let mut from_explorer = displayed("wA1;bG1 wA1-");
        from_explorer.scope.explorer_plays += 1;
        assert_eq!(plan_flight(&before, &from_explorer, None), None);
    }

    const THROW_SETUP: &str = "wP;bQ wP-;wQ -wP;bA1 bQ-;wA1 \\wQ;bA1 wP\\;wA1 /wQ;bG1 bQ-";

    #[test]
    fn a_throw_by_the_movers_pillbug_lifts_over_it() {
        let before = displayed(THROW_SETUP);
        let after = displayed(&format!("{THROW_SETUP};bA1 /wP"));
        let flight = plan_flight(&before, &after, None).expect("throw");
        assert_eq!(flight.kind, FlightKind::Throw);
        let pillbug_at = before
            .board
            .position_of_piece(piece("wP"))
            .expect("pillbug");
        assert_eq!(flight.waypoints[1], hex(pillbug_at, 1));
    }

    const MIXED_GAME: &str = "wQ;bQ wQ-;wA1 -wQ;bG1 bQ-;wB1 /wQ;bA1 bG1-;wB1 wQ;bA1 \\wA1;\
        wB1 wQ\\;bG1 -wA1;wL /wB1;bP bQ/;wL -bP;bQ bP-;wS1 wB1\\;bS1 bQ-;wA2 wS1/;bA2 bS1-";

    fn overlaps(a: (f32, f32), b: (f32, f32)) -> bool {
        let (dx, dy) = (b.0 - a.0, b.1 - a.1);
        [0.0_f32, 60.0, 120.0]
            .into_iter()
            .map(|degrees| {
                let radians = degrees.to_radians();
                (dx * radians.cos() + dy * radians.sin()).abs()
            })
            .all(|extent| extent < tile_width() - 0.01)
    }

    fn every_legal_flight(mut check: impl FnMut(&State, Piece, Position, PlannedFlight)) {
        let plies = MIXED_GAME.split(';').collect::<Vec<_>>();
        for played in 1..=plies.len() {
            let moves = plies[..played].join(";");
            let state = State::new_from_str(&moves, "Base+MLP").expect("test game replays");
            let before = displayed(&moves);
            for ((piece, from), targets) in state.board.moves(state.turn_color) {
                for to in targets {
                    let mut after_state = state.clone();
                    after_state
                        .play_turn_from_position(piece, to)
                        .expect("a legal move plays");
                    let after = DisplayedPosition {
                        scope: DisplayScope::default(),
                        game_type: after_state.game_type,
                        moves: after_state.history.moves.clone(),
                        board: after_state.board.clone(),
                        to_move: after_state.turn_color,
                        live_plies: None,
                        explorer_preview: false,
                    };
                    let flight = plan_flight(&before, &after, None).expect("one ply apart");
                    check(&state, piece, from, flight);
                }
            }
        }
    }

    #[test]
    fn sliding_pieces_never_overlap_a_piece_on_the_ground() {
        let mut slides = 0;
        every_legal_flight(|state, piece, from, flight| {
            let on_ground = flight
                .waypoints
                .iter()
                .all(|waypoint| !matches!(waypoint, Waypoint::Hex { level, .. } if *level > 0));
            if flight.kind != FlightKind::Walk || !on_ground {
                return;
            }
            slides += 1;
            let path = path_of(&flight);
            let resting = state
                .board
                .all_taken_positions()
                .filter(|position| *position != from || state.board.level(from) > 1)
                .map(|position| SvgPos::center_for_level(position, 0, false))
                .collect::<Vec<_>>();
            let duration = path.duration_ms();
            for sample in 0..=200 {
                let frame = path.frame(duration * f64::from(sample) / 200.0);
                assert!(
                    resting.iter().all(|tile| !overlaps(*tile, frame.at)),
                    "{piece} from {from} overlaps at {frame:?}"
                );
            }
        });
        assert!(slides > 100, "only {slides} slides were checked");
    }

    #[test]
    fn every_bug_travels_at_the_same_speed() {
        let mut cruising = Vec::new();
        every_legal_flight(|_, _, _, flight| {
            if flight.kind == FlightKind::Spawn {
                return;
            }
            let path = path_of(&flight);
            if path.length() > 2.0 * hex_width() {
                let middle = path.duration_ms() / 2.0;
                cruising.push(path.travelled(middle + 1.0) - path.travelled(middle));
            }
        });
        let expected = hex_width() / 100.0;
        assert!(cruising.len() > 20, "only {} long routes", cruising.len());
        for speed in cruising {
            assert!(
                (speed - expected).abs() < 1e-3,
                "{speed} instead of {expected}"
            );
        }
    }

    #[test]
    fn a_longer_route_takes_longer_without_a_cap() {
        let walk = |hexes: i32| {
            let points = (0..=hexes)
                .map(|q| hex(Position::new(q, 0), 0).point(false))
                .collect();
            FlightPath::new(
                points,
                (1.0, 1.0),
                false,
                Motion::Steady {
                    speed: f64::from(hex_width()) / 100.0,
                    ease: hex_width() / 2.0,
                },
            )
            .duration_ms()
        };
        assert!((walk(1) - 200.0).abs() < 1e-2);
        assert!((walk(12) - 1300.0).abs() < 1e-1);
    }

    #[test]
    fn a_path_starts_and_ends_on_its_points() {
        let point = |x: f32, y: f32, shadow: f32| FlightPoint {
            at: (x, y),
            ground: (x, y),
            shadow,
        };
        let path = FlightPath::new(
            vec![
                point(0.0, 0.0, 1.0),
                point(10.0, 0.0, 1.0),
                point(10.0, 10.0, 0.0),
            ],
            (0.5, 1.0),
            true,
            Motion::Fixed { duration_ms: 100.0 },
        );
        let start = path.frame(0.0);
        assert_eq!(
            (start.at, start.scale, start.shadow),
            ((0.0, 0.0), 0.5, 1.0)
        );
        let end = path.frame(100.0);
        assert!((end.at.0 - 10.0).abs() < 1e-3 && (end.at.1 - 10.0).abs() < 1e-3);
        assert!((end.scale - 1.0).abs() < 1e-3 && end.shadow.abs() < 1e-3);
        let middle = path.frame(50.0);
        assert!((middle.at.0 - 10.0).abs() < 1e-3 && middle.at.1 < 0.0);
        assert_eq!(path.frame(25.0).ground, (10.0, 0.0));
    }

    #[test]
    fn the_flyer_is_painted_over_the_stacks_before_its_ground_point() {
        let stacks = [
            Position::new(0, 0),
            Position::new(1, 0),
            Position::new(0, 1),
        ];
        let center = |position| SvgPos::center_for_level(position, 0, false);
        assert_eq!(
            flight_layer((-100.0, -100.0), &stacks),
            FlightLayer::UnderEveryStack
        );
        assert_eq!(
            flight_layer(center(Position::new(1, 0)), &stacks),
            FlightLayer::Over(Position::new(1, 0))
        );
        let above_second_row = (
            center(Position::new(1, 0)).0,
            center(Position::new(0, 1)).1 - 1.0,
        );
        assert_eq!(
            flight_layer(above_second_row, &stacks),
            FlightLayer::Over(Position::new(1, 0))
        );
        assert_eq!(
            flight_layer(center(Position::new(1, 1)), &stacks),
            FlightLayer::Over(Position::new(0, 1))
        );
    }

    #[test]
    fn neighbours_lie_over_the_flyer_only_around_where_it_rests() {
        let point = |x| FlightPoint {
            at: (x, 0.0),
            ground: (x, 0.0),
            shadow: 1.0,
        };
        let motion = Motion::Steady {
            speed: 1.0,
            ease: 1.0,
        };
        let path = FlightPath::new(vec![point(0.0), point(200.0)], (1.0, 1.0), true, motion);
        let rests = |elapsed| {
            let frame = path.frame(elapsed);
            (frame.under_origin, frame.under_target)
        };
        assert_eq!(rests(0.0), (1.0, 0.0));
        assert_eq!(rests(100.0), (0.0, 0.0));
        assert_eq!(rests(path.duration_ms()), (0.0, 1.0));

        let placed = path.frame(0.0).with_reserve(ReserveEnd::Start);
        assert_eq!(placed.under_origin, 0.0);
        let returned = path
            .frame(path.duration_ms())
            .with_reserve(ReserveEnd::Finish);
        assert_eq!(returned.under_target, 0.0);
    }
}
