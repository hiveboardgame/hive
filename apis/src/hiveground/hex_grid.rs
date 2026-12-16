use crate::common::{
    hex_height,
    hex_width,
    tile_width,
    HexGrid,
    HexGridScope,
    HexGridStyle,
    SvgPos,
};
use hive_lib::Position;
use std::{
    collections::{hash_map::Entry, HashMap, HashSet, VecDeque},
    fmt::Write,
};

pub const GRID_OUTLINE_STROKE_WIDTH: f32 = 1.0;

const FULL_STRENGTH_DISTANCE: usize = 1;
const FADE_OUT_DISTANCE: usize = 5;
const WHOLE_HEX_OPACITY: f32 = 0.07;
const OUTLINE_OPACITY: f32 = 0.14;
// The official tile sprite rounds its corners with a 6.9 arc, drawn at 1.6505 and then at 0.56.
const TILE_CORNER_RADIUS: f32 = 6.9 * 1.6505 * 0.56;
// The WCAG midpoint: at this luminance black and white contrast equally.
const LIGHT_BACKGROUND_LUMINANCE: f32 = 0.179;
const COS_30: f32 = 0.866_025_4;
const TAN_30: f32 = 0.577_350_3;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum GridSurface {
    BigBoard,
    Thumbnail,
}

impl GridSurface {
    // A solid grid cut off at a thumbnail card's edges looks broken, so thumbnails fade instead.
    pub fn grid_to_draw(self, grid: HexGrid, scope: HexGridScope) -> HexGrid {
        match self {
            Self::BigBoard => grid,
            Self::Thumbnail if scope == HexGridScope::BigBoards => HexGrid::None,
            Self::Thumbnail => match grid {
                HexGrid::None => HexGrid::None,
                HexGrid::Solid | HexGrid::FadeOut => HexGrid::FadeOut,
            },
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum GridInk {
    White,
    Black,
}

impl GridInk {
    pub fn for_board(background: &str, prefers_dark: bool) -> Self {
        match relative_luminance(background) {
            Some(luminance) if luminance < LIGHT_BACKGROUND_LUMINANCE => Self::White,
            Some(_) => Self::Black,
            None => Self::for_theme(prefers_dark),
        }
    }

    pub fn for_theme(prefers_dark: bool) -> Self {
        if prefers_dark {
            Self::White
        } else {
            Self::Black
        }
    }

    pub fn color(self) -> &'static str {
        match self {
            Self::White => "#ffffff",
            Self::Black => "#000000",
        }
    }
}

pub fn grid_opacity(style: HexGridStyle) -> f32 {
    match style {
        HexGridStyle::WholeHexes => WHOLE_HEX_OPACITY,
        HexGridStyle::Outlines => OUTLINE_OPACITY,
    }
}

pub fn grid_pattern_id(style: HexGridStyle, ink: GridInk) -> &'static str {
    match (style, ink) {
        (HexGridStyle::WholeHexes, GridInk::White) => "hex-grid-whole-white",
        (HexGridStyle::WholeHexes, GridInk::Black) => "hex-grid-whole-black",
        (HexGridStyle::Outlines, GridInk::White) => "hex-grid-outline-white",
        (HexGridStyle::Outlines, GridInk::Black) => "hex-grid-outline-black",
    }
}

fn relative_luminance(color: &str) -> Option<f32> {
    let hex = color
        .trim()
        .strip_prefix('#')
        .filter(|hex| hex.is_ascii())?;
    let channels = match hex.len() {
        6 => [&hex[0..2], &hex[2..4], &hex[4..6]].map(|c| u8::from_str_radix(c, 16).ok()),
        3 => [&hex[0..1], &hex[1..2], &hex[2..3]]
            .map(|c| u8::from_str_radix(c, 16).ok().map(|value| value * 17)),
        _ => return None,
    };
    let [red, green, blue] = channels.map(|channel| channel.map(linear_channel));
    Some(0.2126 * red? + 0.7152 * green? + 0.0722 * blue?)
}

fn linear_channel(value: u8) -> f32 {
    let srgb = f32::from(value) / 255.0;
    if srgb <= 0.040_45 {
        srgb / 12.92
    } else {
        ((srgb + 0.055) / 1.055).powf(2.4)
    }
}

fn fade_strength(distance: usize) -> f32 {
    if distance <= FULL_STRENGTH_DISTANCE {
        1.0
    } else if distance >= FADE_OUT_DISTANCE {
        0.0
    } else {
        (FADE_OUT_DISTANCE - distance) as f32 / (FADE_OUT_DISTANCE - FULL_STRENGTH_DISTANCE) as f32
    }
}

#[derive(Clone, Debug, PartialEq)]
pub struct GridRing {
    distance: usize,
    pub strength: f32,
    pub cells: Vec<Position>,
}

pub fn grid_fade_rings(occupied: impl IntoIterator<Item = Position>) -> Vec<GridRing> {
    let occupied = occupied.into_iter().collect::<HashSet<_>>();
    let mut sources = occupied.iter().copied().collect::<Vec<_>>();
    if sources.is_empty() {
        sources.push(Position::initial_spawn_position());
    }
    let mut distances = sources
        .iter()
        .map(|&position| (position, 0))
        .collect::<HashMap<_, _>>();
    let mut queue = sources.into_iter().collect::<VecDeque<_>>();
    while let Some(position) = queue.pop_front() {
        let next = distances[&position] + 1;
        if next >= FADE_OUT_DISTANCE {
            continue;
        }
        for around in position.positions_around() {
            if let Entry::Vacant(entry) = distances.entry(around) {
                entry.insert(next);
                queue.push_back(around);
            }
        }
    }
    let mut rings = (0..FADE_OUT_DISTANCE)
        .map(|distance| GridRing {
            distance,
            strength: fade_strength(distance),
            cells: Vec::new(),
        })
        .collect::<Vec<_>>();
    for (position, distance) in distances {
        if !occupied.contains(&position) {
            rings[distance].cells.push(position);
        }
    }
    rings.retain(|ring| !ring.cells.is_empty());
    for ring in &mut rings {
        ring.cells.sort_by_key(|position| (position.r, position.q));
    }
    rings
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct GridArea {
    pub x: f32,
    pub y: f32,
    pub width: f32,
    pub height: f32,
}

impl GridArea {
    // An svg letterboxes its viewBox into a box of another shape (before the board measures
    // itself, or in a thumbnail's card), so cover a viewBox-sized band on every side.
    pub fn around_view_box(x: f32, y: f32, width: f32, height: f32) -> Self {
        Self {
            x: x - width,
            y: y - height,
            width: 3.0 * width,
            height: 3.0 * height,
        }
    }

    pub fn contains(&self, x: f32, y: f32, width: f32, height: f32) -> bool {
        self.x <= x
            && self.y <= y
            && self.x + self.width >= x + width
            && self.y + self.height >= y + height
    }
}

pub fn grid_pattern_size() -> (f32, f32) {
    (hex_width(), 1.5 * hex_height())
}

pub fn grid_pattern_cell_centers() -> [(f32, f32); 5] {
    let (width, height) = grid_pattern_size();
    [
        (0.0, 0.0),
        (width, 0.0),
        (0.0, height),
        (width, height),
        (width / 2.0, height / 2.0),
    ]
}

// The inset keeps an outline's stroke inside the footprint of the tile that covers the cell.
pub fn grid_cell_inset(style: HexGridStyle) -> f32 {
    match style {
        HexGridStyle::WholeHexes => 0.0,
        HexGridStyle::Outlines => GRID_OUTLINE_STROKE_WIDTH / 2.0,
    }
}

pub fn grid_cells_path(cells: &[Position], inset: f32) -> String {
    let mut path = String::new();
    for &cell in cells {
        push_cell_path(&mut path, SvgPos::center_for_level(cell, 0, false), inset);
    }
    path
}

pub fn grid_cells_path_at(centers: &[(f32, f32)], inset: f32) -> String {
    let mut path = String::new();
    for &center in centers {
        push_cell_path(&mut path, center, inset);
    }
    path
}

fn push_cell_path(path: &mut String, (cx, cy): (f32, f32), inset: f32) {
    let radius = tile_width() / (2.0 * COS_30) - inset / COS_30;
    let cut = TILE_CORNER_RADIUS * TAN_30 / radius;
    let vertices: [(f32, f32); 6] = std::array::from_fn(|index| {
        let angle = (60.0 * index as f32 - 90.0).to_radians();
        (cx + radius * angle.cos(), cy + radius * angle.sin())
    });
    let toward = |from: (f32, f32), to: (f32, f32)| {
        (
            from.0 + (to.0 - from.0) * cut,
            from.1 + (to.1 - from.1) * cut,
        )
    };
    for index in 0..6 {
        let vertex = vertices[index];
        let before = toward(vertex, vertices[(index + 5) % 6]);
        let after = toward(vertex, vertices[(index + 1) % 6]);
        let command = if index == 0 { 'M' } else { 'L' };
        let _ = write!(
            path,
            "{command}{:.2} {:.2}Q{:.2} {:.2} {:.2} {:.2}",
            before.0, before.1, vertex.0, vertex.1, after.0, after.1
        );
    }
    path.push('Z');
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::common::position_from_svg;

    fn origin() -> Position {
        Position::initial_spawn_position()
    }

    fn ring_of(rings: &[GridRing], position: Position) -> Option<usize> {
        rings
            .iter()
            .find(|ring| ring.cells.contains(&position))
            .map(|ring| ring.distance)
    }

    // Board positions are axial coordinates.
    fn hex_distance(a: Position, b: Position) -> usize {
        let (dq, dr) = (a.q - b.q, a.r - b.r);
        (dq.abs() + dr.abs() + (dq + dr).abs()) as usize / 2
    }

    #[test]
    fn strength_is_full_next_to_the_hive_and_gone_at_the_fade_distance() {
        assert_eq!(fade_strength(0), 1.0);
        assert_eq!(fade_strength(FULL_STRENGTH_DISTANCE), 1.0);
        assert_eq!(fade_strength(FADE_OUT_DISTANCE), 0.0);
        assert_eq!(fade_strength(FADE_OUT_DISTANCE + 3), 0.0);
        let mut previous = 1.0;
        for distance in FULL_STRENGTH_DISTANCE + 1..FADE_OUT_DISTANCE {
            let strength = fade_strength(distance);
            assert!(
                strength > 0.0 && strength < previous,
                "{distance}: {strength}"
            );
            previous = strength;
        }
        assert_eq!(fade_strength(3), 0.5);
    }

    #[test]
    fn an_empty_board_fades_out_from_the_origin_hex() {
        let rings = grid_fade_rings([]);
        assert_eq!(ring_of(&rings, origin()), Some(0));
        assert_eq!(rings[0].cells, vec![origin()]);
        for ring in &rings {
            for &cell in &ring.cells {
                assert_eq!(hex_distance(cell, origin()), ring.distance);
            }
        }
        assert_eq!(
            rings.last().map(|ring| ring.distance),
            Some(FADE_OUT_DISTANCE - 1)
        );
    }

    #[test]
    fn a_single_piece_lights_whole_rings_around_it() {
        let rings = grid_fade_rings([origin()]);
        assert_eq!(ring_of(&rings, origin()), None, "the piece's own cell");
        for ring in &rings {
            assert_eq!(
                ring.cells.len(),
                6 * ring.distance,
                "ring {}",
                ring.distance
            );
            assert_eq!(ring.strength, fade_strength(ring.distance));
        }
        assert_eq!(rings.len(), FADE_OUT_DISTANCE - 1);
    }

    #[test]
    fn a_snake_lights_cells_by_their_nearest_piece_not_a_circle() {
        let snake = (0..12).map(|q| Position::new(q, 16)).collect::<Vec<_>>();
        let rings = grid_fade_rings(snake.iter().copied());
        assert_eq!(
            ring_of(&rings, Position::new(13, 16)),
            Some(2),
            "lit, though {} hexes from the snake's middle",
            hex_distance(Position::new(13, 16), Position::new(6, 16))
        );
        assert_eq!(ring_of(&rings, Position::new(-2, 16)), Some(2));
        assert_eq!(ring_of(&rings, Position::new(5, 17)), Some(1));
        assert_eq!(ring_of(&rings, Position::new(5, 12)), Some(4));
        assert_eq!(
            ring_of(&rings, Position::new(5, 11)),
            None,
            "beyond the fade"
        );
        for ring in &rings {
            for &cell in &ring.cells {
                let nearest = snake
                    .iter()
                    .map(|&piece| hex_distance(cell, piece))
                    .min()
                    .expect("snake has pieces");
                assert_eq!(nearest, ring.distance, "{cell}");
            }
        }
    }

    #[test]
    fn a_stack_counts_once_and_its_cell_stays_empty() {
        let with_duplicate = grid_fade_rings([origin(), origin(), Position::new(17, 16)]);
        let without = grid_fade_rings([origin(), Position::new(17, 16)]);
        assert_eq!(with_duplicate, without);
        assert_eq!(ring_of(&without, origin()), None);
        assert_eq!(ring_of(&without, Position::new(17, 16)), None);
    }

    #[test]
    fn negative_rows_use_the_same_hex_distances() {
        let piece = Position::new(-3, -5);
        let rings = grid_fade_rings([piece]);
        for ring in &rings {
            for &cell in &ring.cells {
                assert_eq!(hex_distance(cell, piece), ring.distance, "{cell}");
            }
        }
    }

    #[test]
    fn dark_backgrounds_get_white_ink_and_light_ones_black() {
        assert_eq!(GridInk::for_board("#47545a", false), GridInk::White);
        assert_eq!(GridInk::for_board("#edebe9", true), GridInk::Black);
        assert_eq!(GridInk::for_board("#000000", false), GridInk::White);
        assert_eq!(GridInk::for_board("#ffffff", true), GridInk::Black);
        assert_eq!(GridInk::for_board("#fff", true), GridInk::Black);
        assert_eq!(GridInk::for_board("#0000ff", false), GridInk::White);
        assert_eq!(GridInk::for_board("#ffff00", true), GridInk::Black);
    }

    #[test]
    fn an_unreadable_background_falls_back_to_the_theme() {
        assert_eq!(GridInk::for_board("tomato", true), GridInk::White);
        assert_eq!(GridInk::for_board("#12345", false), GridInk::Black);
        assert_eq!(GridInk::for_board("", false), GridInk::Black);
        assert_eq!(GridInk::for_board("#gggggg", true), GridInk::White);
        assert_eq!(GridInk::for_board("#ééé", false), GridInk::Black);
    }

    #[test]
    fn big_boards_draw_the_chosen_grid_whatever_the_scope() {
        for scope in [HexGridScope::BigBoards, HexGridScope::Everywhere] {
            for grid in [HexGrid::None, HexGrid::Solid, HexGrid::FadeOut] {
                assert_eq!(GridSurface::BigBoard.grid_to_draw(grid, scope), grid);
            }
        }
    }

    #[test]
    fn thumbnails_fade_the_grid_and_only_when_shown_everywhere() {
        let thumbnail = |grid, scope| GridSurface::Thumbnail.grid_to_draw(grid, scope);
        assert_eq!(
            thumbnail(HexGrid::Solid, HexGridScope::BigBoards),
            HexGrid::None
        );
        assert_eq!(
            thumbnail(HexGrid::FadeOut, HexGridScope::BigBoards),
            HexGrid::None
        );
        assert_eq!(
            thumbnail(HexGrid::None, HexGridScope::Everywhere),
            HexGrid::None
        );
        assert_eq!(
            thumbnail(HexGrid::Solid, HexGridScope::Everywhere),
            HexGrid::FadeOut
        );
        assert_eq!(
            thumbnail(HexGrid::FadeOut, HexGridScope::Everywhere),
            HexGrid::FadeOut
        );
    }

    #[test]
    fn the_pattern_period_repeats_the_board_layout() {
        let (width, height) = grid_pattern_size();
        assert!((width - hex_width()).abs() < 0.001);
        for &(x, y) in &grid_pattern_cell_centers() {
            let cell = position_from_svg(x, y);
            let (cx, cy) = SvgPos::center_for_level(cell, 0, false);
            assert!((cx - x).abs() < 0.01 && (cy - y).abs() < 0.01, "({x},{y})");
        }
        let origin_cell = position_from_svg(0.0, 0.0);
        let below = position_from_svg(0.0, height);
        assert_eq!((below.r - origin_cell.r), 2, "one period is two rows");
    }

    #[test]
    fn a_cell_is_as_wide_as_a_tile_and_centered_on_its_hex() {
        let path = grid_cells_path_at(&[(100.0, 50.0)], 0.0);
        let numbers = path
            .split(|c: char| c.is_ascii_alphabetic() || c == ' ')
            .filter(|part| !part.is_empty())
            .map(|part| part.parse::<f32>().expect("number"))
            .collect::<Vec<_>>();
        let xs = numbers.iter().step_by(2).copied();
        let (min_x, max_x) = xs.fold((f32::MAX, f32::MIN), |(lo, hi), x| (lo.min(x), hi.max(x)));
        assert!(
            (max_x - min_x - tile_width()).abs() < 0.05,
            "{}",
            max_x - min_x
        );
        assert!(((max_x + min_x) / 2.0 - 100.0).abs() < 0.05);
        assert!(path.starts_with('M') && path.ends_with('Z'));
        assert_eq!(path.matches('Q').count(), 6);
    }

    #[test]
    fn outlines_stay_inside_the_tile() {
        let whole = grid_cells_path_at(&[(0.0, 0.0)], grid_cell_inset(HexGridStyle::WholeHexes));
        let outline = grid_cells_path_at(&[(0.0, 0.0)], grid_cell_inset(HexGridStyle::Outlines));
        let max_x = |path: &str| {
            path.split(|c: char| c.is_ascii_alphabetic() || c == ' ')
                .filter(|part| !part.is_empty())
                .map(|part| part.parse::<f32>().expect("number"))
                .step_by(2)
                .fold(f32::MIN, f32::max)
        };
        let half_stroke = GRID_OUTLINE_STROKE_WIDTH / 2.0;
        assert!((max_x(&outline) + half_stroke - max_x(&whole)).abs() < 0.02);
    }

    #[test]
    fn cells_path_draws_one_closed_hex_per_cell() {
        let cells = [origin(), Position::new(17, 16), Position::new(16, 17)];
        let path = grid_cells_path(&cells, 0.0);
        assert_eq!(path.matches('M').count(), 3);
        assert_eq!(path.matches('Z').count(), 3);
        assert!(grid_cells_path(&[], 0.0).is_empty());
    }

    #[test]
    fn the_grid_area_covers_a_letterboxed_view_box() {
        let area = GridArea::around_view_box(100.0, 50.0, 550.0, 550.0);
        assert!(area.contains(100.0, 50.0, 550.0, 550.0));
        let shown_width = 550.0 * 1000.0 / 600.0;
        let left = 100.0 + 275.0 - shown_width / 2.0;
        assert!(
            area.contains(left, 50.0, shown_width, 550.0),
            "a 1000x600 board"
        );
        let shown_height = 550.0 * 2.0;
        let top = 50.0 + 275.0 - shown_height / 2.0;
        assert!(area.contains(100.0, top, 550.0, shown_height), "a 1:2 box");
    }
}
