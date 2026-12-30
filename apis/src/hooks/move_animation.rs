use crate::{
    common::{hex_height, MoveInfo, SvgPos},
    components::layouts::base_layout::OrientationSignal,
    hiveground::{
        plan_flight,
        shadow_at,
        DisplayedPosition,
        FlightFrame,
        FlightPath,
        FlightPoint,
        HivegroundInteraction,
        HivegroundPaint,
        MoveAnimation,
        PieceShadow,
        PlannedFlight,
        ReserveEnd,
        ReserveLayout,
        ReserveSlot,
        ReserveView,
        ScreenFrame,
        ShownFlight,
        Waypoint,
    },
    providers::{
        config::TileOptions,
        game_state::{GameStateStore, GameStateStoreFields},
        Config,
    },
};
use hive_lib::{Color, Piece, Position};
use leptos::{ev::resize, prelude::*, svg};
use leptos_use::{
    use_event_listener,
    use_prefers_reduced_motion,
    use_raf_fn_with_options,
    use_window,
    utils::Pausable,
    UseRafFnOptions,
};
use std::sync::Arc;
use wasm_bindgen::JsCast;
use web_sys::{
    js_sys::Date,
    wasm_bindgen::JsValue,
    DomRect,
    Element,
    SvgGraphicsElement,
    SvgMatrix,
};

// Steps closer together than this, once one has cut a flight short, are someone racing
// through the game: they snap so holding an arrow key stays instant.
const RUSH_GAP_MS: f64 = 300.0;

// A piece going back to a reserve that moves mid-flight, like the phone analysis board swapping
// them after a delay, follows it this far each frame instead of being jumped to.
const SLOT_FOLLOW_PER_60HZ_FRAME: f32 = 0.2;
const FRAME_60HZ_MS: f64 = 1000.0 / 60.0;
const SLOT_REACHED: f32 = 1.0;

#[derive(Clone, Copy, Debug)]
struct Affine([f32; 6]);

impl Affine {
    fn new(matrix: &SvgMatrix) -> Self {
        Self([
            matrix.a(),
            matrix.b(),
            matrix.c(),
            matrix.d(),
            matrix.e(),
            matrix.f(),
        ])
    }

    fn apply(&self, (x, y): (f32, f32)) -> (f32, f32) {
        let [a, b, c, d, e, f] = self.0;
        (a * x + c * y + e, b * x + d * y + f)
    }

    fn scale(&self) -> f32 {
        self.0[0].hypot(self.0[1])
    }
}

struct BoardFrame {
    to_screen: Affine,
    from_screen: Affine,
    bounds: (f32, f32, f32, f32),
}

impl BoardFrame {
    fn read(board_g: NodeRef<svg::G>, board_svg: NodeRef<svg::Svg>) -> Option<Self> {
        let to_screen = board_g
            .try_get_untracked()
            .flatten()?
            .unchecked_ref::<SvgGraphicsElement>()
            .get_screen_ctm()?;
        let rect = board_svg
            .try_get_untracked()
            .flatten()?
            .get_bounding_client_rect();
        Some(Self {
            to_screen: Affine::new(&to_screen),
            from_screen: Affine::new(&to_screen.inverse().ok()?),
            bounds: (
                rect.left() as f32,
                rect.top() as f32,
                rect.right() as f32,
                rect.bottom() as f32,
            ),
        })
    }

    // A reserve never laid out on this page has no spot of its own: the piece comes in from
    // just past the board's right edge, where the side panel holds the reserves.
    fn beside(&self) -> NextToBoard {
        let (left, top, right, bottom) = self.bounds;
        let scale = self.to_screen.scale();
        let margin = hex_height() * scale;
        NextToBoard(Affine([
            scale,
            0.0,
            0.0,
            scale,
            right - left + margin,
            (bottom - top) / 2.0,
        ]))
    }

    fn next_to_board(&self, screen: Affine) -> NextToBoard {
        let (left, top, _, _) = self.bounds;
        let [a, b, c, d, e, f] = screen.0;
        NextToBoard(Affine([a, b, c, d, e - left, f - top]))
    }

    fn point_beside(&self, (x, y): (f32, f32)) -> (f32, f32) {
        let (left, top, _, _) = self.bounds;
        self.from_screen.apply((x + left, y + top))
    }

    fn holds(&self, at: (f32, f32), scale: f32) -> bool {
        let at = self.to_screen.apply(at);
        let margin = hex_height() * 0.6 * scale * self.to_screen.scale();
        let (left, top, right, bottom) = self.bounds;
        at.0 - margin >= left
            && at.0 + margin <= right
            && at.1 - margin >= top
            && at.1 + margin <= bottom
    }
}

// A reserve's place on the page measured from the board's corner, so panning or zooming the
// board, or scrolling the page, does not move it.
#[derive(Clone, Copy, Debug)]
struct NextToBoard(Affine);

#[derive(Clone, Copy, Debug)]
struct SeenReserve {
    color: Color,
    layout: ReserveLayout,
    place: NextToBoard,
}

#[derive(Clone, Copy)]
struct ReserveAnchor {
    end: ReserveEnd,
    live: Option<ReserveView>,
    last_seen: NextToBoard,
    local: (f32, f32),
    shadow: f32,
}

impl ReserveAnchor {
    fn place(&self, board: &BoardFrame) -> NextToBoard {
        self.live
            .and_then(reserve_on_screen)
            .map(|screen| board.next_to_board(screen))
            .unwrap_or(self.last_seen)
    }
}

struct ActiveFlight {
    path: FlightPath,
    landing: FlightPoint,
    reserve: Option<ReserveAnchor>,
    arcs: bool,
    started_ms: Option<f64>,
    slot_shown: Option<((f32, f32), f32)>,
    slot_behind: f32,
    framed_ms: f64,
}

impl ActiveFlight {
    fn path_now(&mut self, board: &BoardFrame, elapsed_ms: f64) -> FlightPath {
        let Some(reserve) = self.reserve else {
            return self.path.clone();
        };
        // Followed beside the board, so panning or zooming it does not leave the piece behind.
        let NextToBoard(place) = reserve.place(board);
        let target = (place.apply(reserve.local), place.scale());
        let frames = (elapsed_ms - self.framed_ms) / FRAME_60HZ_MS;
        self.framed_ms = elapsed_ms;
        let follow = 1.0 - (1.0 - SLOT_FOLLOW_PER_60HZ_FRAME).powf(frames as f32);
        let (near, near_scale) = match self.slot_shown {
            Some(((x, y), scale)) => (
                (
                    x + (target.0 .0 - x) * follow,
                    y + (target.0 .1 - y) * follow,
                ),
                scale + (target.1 - scale) * follow,
            ),
            None => target,
        };
        self.slot_shown = Some((near, near_scale));
        self.slot_behind = (target.0 .0 - near.0).hypot(target.0 .1 - near.1);
        let at = board.point_beside(near);
        let scale = near_scale * board.from_screen.scale();
        let slot = FlightPoint {
            at,
            ground: at,
            shadow: reserve.shadow,
        };
        let (points, scales) = match reserve.end {
            ReserveEnd::Start => (vec![slot, self.landing], (scale, 1.0)),
            ReserveEnd::Finish => (vec![self.landing, slot], (1.0, scale)),
        };
        FlightPath::new(points, scales, self.arcs, self.path.motion())
    }

    // The page only trades the reserves' places after the flight is planned, so a placement
    // takes its spot on the first frame and stays there. A piece going back keeps following.
    fn leave_reserve(&mut self, board: &BoardFrame) {
        let Some(reserve) = &mut self.reserve else {
            return;
        };
        if reserve.end == ReserveEnd::Start {
            if let Some(screen) = reserve.live.take().and_then(reserve_on_screen) {
                reserve.last_seen = board.next_to_board(screen);
            }
            self.slot_shown = None;
        }
    }

    // A piece flying to or from a hex panned out of view is cut off like the board's own
    // pieces, not drawn over whatever lies beside the board.
    fn overlay(&self, board: &BoardFrame, frame: &FlightFrame) -> Option<ScreenFrame> {
        // Where the hex is only partly in view, the flyer is cut like it once it is over it.
        let margin = if board.holds(self.landing.at, 1.0) {
            frame.scale
        } else {
            0.0
        };
        let over_the_page = self.reserve.is_some()
            && board.holds(self.landing.at, 0.0)
            && !board.holds(frame.at, margin);
        over_the_page.then_some(ScreenFrame {
            to_screen: board.to_screen.0,
        })
    }

    fn frame(&mut self, board: &BoardFrame, elapsed_ms: f64) -> (FlightFrame, bool) {
        let path = self.path_now(board, elapsed_ms);
        let mut frame = path.frame(elapsed_ms);
        if let Some(reserve) = self.reserve {
            frame = frame.with_reserve(reserve.end);
        }
        // A reserve that moved just before landing is still caught up with.
        let landed = elapsed_ms >= path.duration_ms() && self.slot_behind < SLOT_REACHED;
        (frame, landed)
    }
}

pub fn use_move_animation(
    position: impl Fn() -> DisplayedPosition + Send + Sync + 'static,
    board_g: NodeRef<svg::G>,
    board_svg: NodeRef<svg::Svg>,
    interaction: HivegroundInteraction,
    tile_opts: Signal<TileOptions>,
) {
    let animation = interaction.animation();
    let speed = expect_context::<Config>().animation_speed();
    let reduced_motion = use_prefers_reduced_motion();
    let timing = Memo::new(move |_| speed.get().timing().filter(|_| !reduced_motion.get()));
    let displayed = Memo::new(move |_| timing.with(Option::is_some).then(&position));
    let move_info = expect_context::<GameStateStore>().move_info();
    let queued_premove = Memo::new(move |_| move_info.with(MoveInfo::queued_premove));
    let selection = Memo::new(move |_| {
        move_info.with(|move_info| {
            move_info
                .active
                .map(|(piece, _)| piece)
                .zip(move_info.target_position)
        })
    });
    let held = Memo::new(move |_| move_info.with(|move_info| move_info.active));
    let last_premove = StoredValue::new(None::<(Piece, Position)>);
    let shown_at_target = StoredValue::new(None::<(Piece, Position)>);
    let previous = StoredValue::new(None::<DisplayedPosition>);
    let last_step_ms = StoredValue::new(f64::NEG_INFINITY);
    let rushing = StoredValue::new(false);
    let active = StoredValue::new_local(None::<ActiveFlight>);
    let seen_reserves = StoredValue::new(Vec::<SeenReserve>::new());
    let pause_loop = StoredValue::new(None::<Arc<dyn Fn() + Send + Sync>>);

    let pause_now = move || {
        if let Some(Some(pause)) = pause_loop.try_get_value() {
            pause();
        }
    };
    let land = move || {
        active.set_value(None);
        animation.stop();
        pause_now();
    };
    let pause_if_idle = move || {
        if active.try_with_value(Option::is_none) == Some(true) {
            pause_now();
        }
    };

    let Pausable { pause, resume, .. } = use_raf_fn_with_options(
        move |tick| {
            let step = active
                .try_update_value(|flight| {
                    let flight = flight.as_mut()?;
                    let board = BoardFrame::read(board_g, board_svg)?;
                    if flight.started_ms.is_none() {
                        flight.leave_reserve(&board);
                    }
                    let started = *flight.started_ms.get_or_insert(tick.timestamp);
                    let (frame, landed) = flight.frame(&board, tick.timestamp - started);
                    let overlay = flight.overlay(&board, &frame);
                    Some((frame, overlay, landed))
                })
                .flatten();
            match step {
                Some((frame, overlay, false)) => {
                    animation.advance(frame);
                    if overlay != animation.overlay_untracked() {
                        animation.set_overlay(overlay);
                    }
                }
                // Pausing here would leave the loop's next frame requested; a flight starting
                // before it fires would then run two loops.
                _ => {
                    active.set_value(None);
                    animation.stop();
                    request_animation_frame(pause_if_idle);
                }
            }
        },
        UseRafFnOptions::default().immediate(false),
    );
    pause_loop.set_value(Some(Arc::new(pause)));

    Effect::new(move |_| {
        timing.track();
        land();
    });

    // Taken a frame later, once the reserves have been laid out for the position shown.
    let remember = move || remember_visible_reserves(animation, seen_reserves, board_g, board_svg);
    Effect::new(move |_| {
        animation.track_reserves();
        if timing.with(Option::is_some) {
            request_animation_frame(remember);
        }
    });
    // A new size can move the reserves, leaving a hidden one's saved spot stale; visible ones are
    // read again. In the vertical layout height alone changes with a phone's address bar or
    // keyboard, so the saved spots are kept.
    let vertical = expect_context::<OrientationSignal>().orientation_vertical;
    let window_size = || {
        let side = |side: Result<JsValue, JsValue>| side.ok().and_then(|side| side.as_f64());
        (side(window().inner_width()), side(window().inner_height()))
    };
    let size = StoredValue::new((None, None));
    Effect::new(move |_| size.set_value(window_size()));
    // Checked a frame later: the orientation query changes after the resize event, and the new
    // layout may not have replaced the old reserves yet.
    let resized = move || {
        let (width, height) = window_size();
        let moved = size
            .try_update_value(|size| {
                let previous = std::mem::replace(size, (width, height));
                previous.0 != width || (!vertical.get_untracked() && previous.1 != height)
            })
            .unwrap_or_default();
        if moved {
            seen_reserves.try_update_value(Vec::clear);
        }
        remember();
    };
    let _ = use_event_listener(use_window(), resize, move |_| {
        request_animation_frame(resized);
    });

    let position_unchanged = move || {
        previous.with_value(|previous| {
            previous.as_ref().is_some_and(|previous| {
                displayed.with_untracked(|next| {
                    next.as_ref().is_some_and(|next| {
                        previous.scope == next.scope && previous.moves == next.moves
                    })
                })
            })
        })
    };

    // A premove gone while the position stays was cancelled; one that was played takes the
    // position with it.
    Effect::new(move |_| match queued_premove.get() {
        Some(premove) => last_premove.set_value(Some(premove)),
        None if position_unchanged() => last_premove.set_value(None),
        None => {}
    });

    // A piece the board already shows on its target, dropped there or waiting for a confirming
    // click, does not fly there again. One that did not become a move must not silence a
    // later, identical one.
    Effect::new(move |_| {
        held.track();
        let selected = selection.get();
        if selected.is_some() {
            shown_at_target.set_value(selected);
        }
        let dropped = interaction.last_drop();
        let position_unchanged = position_unchanged();
        if position_unchanged && !same_spot(shown_at_target.get_value(), selected) {
            shown_at_target.set_value(None);
        }
        if dropped.is_some() && !same_spot(dropped, selected) && position_unchanged {
            interaction.take_last_drop();
        }
    });

    Effect::new(move |_| {
        let Some(next) = displayed.get() else {
            previous.set_value(None);
            return;
        };
        // A preview is nothing played: it snaps, and the next step still starts from the real
        // position.
        if next.explorer_preview {
            // The preview wiped the selection these stood for.
            shown_at_target.set_value(None);
            interaction.take_last_drop();
            land();
            return;
        }
        let previous = previous
            .try_update_value(|previous| previous.replace(next.clone()))
            .flatten();
        let dropped = interaction.take_last_drop();
        let shown = shown_at_target.try_update_value(Option::take).flatten();
        // Stepping through history keeps the selection, and its preview with it.
        if let Some(selected) = selection.get_untracked() {
            shown_at_target.set_value(Some(selected));
        }
        let cut_short = active.with_value(Option::is_some);
        land();
        let now = Date::now();
        let quick = now - last_step_ms.get_value() < RUSH_GAP_MS;
        last_step_ms.set_value(now);
        let game_moved_on = previous.as_ref().is_some_and(|previous| {
            previous
                .live_plies
                .zip(next.live_plies)
                .is_some_and(|(before, after)| after > before)
        });
        rushing.set_value(!game_moved_on && quick && (cut_short || rushing.get_value()));
        if rushing.get_value() {
            return;
        }
        let premove = last_premove.get_value();
        // Reviewing an old turn may show the piece on the target before the premove played.
        if game_moved_on
            && premove
                .is_some_and(|(piece, target)| next.board.position_of_piece(piece) == Some(target))
        {
            last_premove.set_value(None);
        }
        // A live game's older turns are drawn without the selection's preview.
        let previewed = next.scope.analysis_generation.is_some() || next.live_plies.is_some();
        let shown = shown.filter(|_| previewed);
        let planned = previous.and_then(|previous| plan_flight(&previous, &next, premove));
        let started = planned
            .filter(|planned| {
                ![dropped, shown]
                    .into_iter()
                    .any(|spot| spot.is_some() && same_spot(spot, planned.hidden))
            })
            .and_then(|planned| {
                let timing = timing.get_untracked()?;
                let three_d = tile_opts.with_untracked(|tiles| {
                    HivegroundPaint::new(tiles)
                        .piece(planned.piece, PieceShadow::Design)
                        .three_d
                });
                let points = planned
                    .waypoints
                    .iter()
                    .map(|waypoint| waypoint.point(three_d))
                    .collect::<Vec<_>>();
                let landing = *points.last()?;
                let path =
                    FlightPath::new(points, (1.0, 1.0), planned.arcs(), planned.motion(&timing));
                let board = BoardFrame::read(board_g, board_svg)?;
                let reserve = match &planned.reserve {
                    Some(slot) => Some(reserve_anchor(
                        slot,
                        animation,
                        seen_reserves,
                        &board,
                        three_d,
                    )?),
                    None => None,
                };
                Some((planned, path, landing, reserve, board))
            });
        if let Some((planned, path, landing, reserve, board)) = started {
            let mut flight = ActiveFlight {
                path,
                landing,
                reserve,
                arcs: planned.arcs(),
                started_ms: None,
                slot_shown: None,
                slot_behind: 0.0,
                framed_ms: 0.0,
            };
            let (first, _) = flight.frame(&board, 0.0);
            animation.show(shown_flight(&planned, reserve), first);
            animation.set_overlay(flight.overlay(&board, &first));
            active.set_value(Some(flight));
            resume();
        }
        request_animation_frame(remember);
    });
}

// A reserve drag holds whichever copy the pointer grabbed, but the move plays the next one.
fn same_spot(a: Option<(Piece, Position)>, b: Option<(Piece, Position)>) -> bool {
    let spot = |spot: Option<(Piece, Position)>| {
        spot.map(|(piece, position)| (piece.color(), piece.bug(), position))
    };
    spot(a) == spot(b)
}

fn shown_flight(planned: &PlannedFlight, reserve: Option<ReserveAnchor>) -> ShownFlight {
    let in_reserve = reserve
        .filter(|anchor| anchor.end == ReserveEnd::Finish)
        .map(|_| planned.piece);
    let from_reserve = reserve.is_some_and(|anchor| anchor.end == ReserveEnd::Start);
    let took_off = match planned.waypoints.first() {
        Some(Waypoint::Hex { position, level }) if !from_reserve => Some((*position, *level)),
        _ => None,
    };
    let landing_level = match planned.waypoints.last() {
        Some(Waypoint::Hex { level, .. }) => *level,
        _ => 0,
    };
    ShownFlight {
        piece: planned.piece,
        took_off,
        landing_level,
        on_board: planned.hidden,
        in_reserve,
    }
}

// The reserve is its own SVG, so its slot is mapped through the screen into the board's space.
// A reserve in a hidden tab, or one that just emptied and collapsed, is drawn from where it
// last sat beside the board.
fn reserve_anchor(
    slot: &ReserveSlot,
    animation: MoveAnimation,
    seen_reserves: StoredValue<Vec<SeenReserve>>,
    board: &BoardFrame,
    three_d: bool,
) -> Option<ReserveAnchor> {
    let live = || {
        animation
            .reserves_of(slot.color)
            .into_iter()
            .find_map(|view| Some((view, board.next_to_board(reserve_on_screen(view)?))))
    };
    let seen = || {
        seen_reserves.with_value(|seen| seen.iter().find(|seen| seen.color == slot.color).copied())
    };
    let current = live()
        .map(|(view, place)| (Some(view), view.layout, place))
        .or_else(|| seen().map(|seen| (None, seen.layout, seen.place)));
    let (live, layout, last_seen) = match current {
        Some(current) => current,
        None => {
            return Some(ReserveAnchor {
                end: slot.end,
                live: None,
                last_seen: board.beside(),
                local: (0.0, 0.0),
                shadow: 1.0,
            });
        }
    };
    let (position, level) = slot.in_layout(layout)?;
    let (x, y) = SvgPos::center_for_level(position, level, three_d);
    Some(ReserveAnchor {
        end: slot.end,
        live,
        last_seen,
        local: (x + layout.shift(position), y),
        shadow: shadow_at(level),
    })
}

fn remember_visible_reserves(
    animation: MoveAnimation,
    seen_reserves: StoredValue<Vec<SeenReserve>>,
    board_g: NodeRef<svg::G>,
    board_svg: NodeRef<svg::Svg>,
) {
    let Some(board) = BoardFrame::read(board_g, board_svg) else {
        return;
    };
    for color in [Color::White, Color::Black] {
        let visible = animation
            .reserves_of(color)
            .into_iter()
            .find_map(|view| Some((view.layout, board.next_to_board(reserve_on_screen(view)?))));
        if let Some((layout, place)) = visible {
            seen_reserves.try_update_value(|seen| {
                seen.retain(|seen| seen.color != color);
                seen.push(SeenReserve {
                    color,
                    layout,
                    place,
                });
            });
        }
    }
}

fn reserve_on_screen(view: ReserveView) -> Option<Affine> {
    let svg = view.svg.try_get_untracked().flatten()?;
    let rect = svg.get_bounding_client_rect();
    if rect.width() <= 0.0 || rect.height() <= 0.0 || scrolled_away(&svg, &rect) {
        return None;
    }
    let to_screen = svg.unchecked_ref::<SvgGraphicsElement>().get_screen_ctm()?;
    Some(Affine::new(&to_screen))
}

// A reserve a panel has scrolled out of sight counts as hidden: the flyer is drawn over the
// whole page, so it would otherwise follow the reserve to wherever it has gone.
fn scrolled_away(element: &Element, rect: &DomRect) -> bool {
    let middle = rect.top() + rect.height() / 2.0;
    std::iter::successors(element.parent_element(), |parent| parent.parent_element())
        .take_while(|parent| parent.tag_name() != "BODY")
        .filter(|parent| parent.scroll_height() > parent.client_height() && clips(parent))
        .any(|parent| {
            let visible = parent.get_bounding_client_rect();
            middle < visible.top() || middle > visible.bottom()
        })
}

fn clips(element: &Element) -> bool {
    window()
        .get_computed_style(element)
        .ok()
        .flatten()
        .and_then(|style| style.get_property_value("overflow-y").ok())
        .is_some_and(|overflow| overflow != "visible")
}
