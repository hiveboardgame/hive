use crate::{
    common::{HexGrid, HexGridStyle},
    components::molecules::thumbnail_pieces::{
        THUMBNAIL_VIEWBOX_HEIGHT as CARD_HEIGHT,
        THUMBNAIL_VIEWBOX_WIDTH as CARD_WIDTH,
    },
    hiveground::{
        grid_cell_inset,
        grid_cells_path,
        grid_cells_path_at,
        grid_fade_rings,
        grid_opacity,
        grid_pattern_cell_centers,
        grid_pattern_id,
        grid_pattern_size,
        GridArea,
        GridInk,
        GridSurface,
        GRID_OUTLINE_STROKE_WIDTH,
    },
    providers::Config,
};
use hive_lib::Position;
use leptos::{either::EitherOf3, prelude::*};

const GRID_STYLES: [HexGridStyle; 2] = [HexGridStyle::WholeHexes, HexGridStyle::Outlines];
const GRID_INKS: [GridInk; 2] = [GridInk::White, GridInk::Black];
const CARD_EDGE_FADE: f32 = 70.0;
pub const CARD_EDGE_FADE_X_MASK: &str = "url(#hex-grid-card-edge-x)";
pub const CARD_EDGE_FADE_Y_MASK: &str = "url(#hex-grid-card-edge-y)";

#[derive(Clone, Copy, Debug, PartialEq)]
struct GridPaint {
    fill: &'static str,
    stroke: Option<&'static str>,
    stroke_width: Option<f32>,
}

impl GridPaint {
    fn new(style: HexGridStyle, ink: GridInk) -> Self {
        match style {
            HexGridStyle::WholeHexes => Self {
                fill: ink.color(),
                stroke: None,
                stroke_width: None,
            },
            HexGridStyle::Outlines => Self {
                fill: "none",
                stroke: Some(ink.color()),
                stroke_width: Some(GRID_OUTLINE_STROKE_WIDTH),
            },
        }
    }
}

// Patterns are shared by every board on the page and, like the tile sprites, must not sit under
// a display:none ancestor: WebKit drops paint servers there.
#[component]
pub fn HexGridDefinitions() -> impl IntoView {
    let (width, height) = grid_pattern_size();
    let patterns = GRID_STYLES
        .into_iter()
        .flat_map(|style| GRID_INKS.into_iter().map(move |ink| (style, ink)))
        .map(|(style, ink)| {
            let paint = GridPaint::new(style, ink);
            view! {
                <pattern
                    id=grid_pattern_id(style, ink)
                    patternUnits="userSpaceOnUse"
                    width=width
                    height=height
                >
                    <path
                        d=grid_cells_path_at(&grid_pattern_cell_centers(), grid_cell_inset(style))
                        fill=paint.fill
                        stroke=paint.stroke
                        stroke-width=paint.stroke_width
                    />
                </pattern>
            }
        })
        .collect_view();
    view! {
        <svg
            xmlns="http://www.w3.org/2000/svg"
            width="0"
            height="0"
            aria-hidden="true"
            class="absolute pointer-events-none"
        >
            <defs>
                {patterns}
                <CardEdgeFade id="hex-grid-card-edge-x" x2=CARD_WIDTH y2=0.0 length=CARD_WIDTH />
                <CardEdgeFade id="hex-grid-card-edge-y" x2=0.0 y2=CARD_HEIGHT length=CARD_HEIGHT />
            </defs>
        </svg>
    }
}

// Thumbnails zoom the hive to fill the card, so the fade would be cut at the card's edges;
// these masks fade the grid out before it gets there.
#[component]
fn CardEdgeFade(id: &'static str, x2: f32, y2: f32, length: f32) -> impl IntoView {
    let gradient_id = format!("{id}-gradient");
    let fill = format!("url(#{gradient_id})");
    let inner = CARD_EDGE_FADE / length;
    view! {
        <linearGradient id=gradient_id gradientUnits="userSpaceOnUse" x1="0" y1="0" x2=x2 y2=y2>
            <stop offset="0" stop-color="black" />
            <stop offset=inner stop-color="white" />
            <stop offset=1.0 - inner stop-color="white" />
            <stop offset="1" stop-color="black" />
        </linearGradient>
        <mask id=id maskUnits="userSpaceOnUse" x="0" y="0" width=CARD_WIDTH height=CARD_HEIGHT>
            <rect width=CARD_WIDTH height=CARD_HEIGHT fill=fill />
        </mask>
    }
}

#[component]
pub fn HexGridLayer(
    surface: GridSurface,
    #[prop(into)] occupied: Signal<Vec<Position>>,
    #[prop(into)] area: Signal<GridArea>,
    #[prop(into)] ink: Signal<GridInk>,
) -> impl IntoView {
    let config = expect_context::<Config>();
    let grid = config.hex_grid();
    let chosen_style = config.hex_grid_style();
    let scope = config.hex_grid_scope();
    let shown_grid = Memo::new(move |_| surface.grid_to_draw(grid.get(), scope.get()));
    let style = Memo::new(move |_| chosen_style.get());

    view! {
        <g aria-hidden="true" pointer-events="none">
            {move || match shown_grid.get() {
                HexGrid::None => EitherOf3::A(()),
                HexGrid::Solid => EitherOf3::B(view! { <SolidGrid area style ink /> }),
                HexGrid::FadeOut => EitherOf3::C(view! { <FadingGrid occupied style ink /> }),
            }}
        </g>
    }
}

#[component]
fn SolidGrid(
    area: Signal<GridArea>,
    style: Memo<HexGridStyle>,
    ink: Signal<GridInk>,
) -> impl IntoView {
    view! {
        <rect
            x=move || area.with(|area| area.x)
            y=move || area.with(|area| area.y)
            width=move || area.with(|area| area.width)
            height=move || area.with(|area| area.height)
            fill=move || format!("url(#{})", grid_pattern_id(style.get(), ink.get()))
            opacity=move || grid_opacity(style.get())
        />
    }
}

#[component]
fn FadingGrid(
    occupied: Signal<Vec<Position>>,
    style: Memo<HexGridStyle>,
    ink: Signal<GridInk>,
) -> impl IntoView {
    let rings =
        Memo::new(move |_| occupied.with(|occupied| grid_fade_rings(occupied.iter().copied())));
    let ring_paths = Memo::new(move |_| {
        let inset = grid_cell_inset(style.get());
        rings.with(|rings| {
            rings
                .iter()
                .map(|ring| (ring.strength, grid_cells_path(&ring.cells, inset)))
                .collect::<Vec<_>>()
        })
    });
    let paint = Memo::new(move |_| GridPaint::new(style.get(), ink.get()));

    view! {
        <g
            fill=move || paint.with(|paint| paint.fill)
            stroke=move || paint.with(|paint| paint.stroke)
            stroke-width=move || paint.with(|paint| paint.stroke_width)
        >
            {move || {
                let opacity = grid_opacity(style.get());
                ring_paths
                    .with(|ring_paths| {
                        ring_paths
                            .iter()
                            .map(|(strength, path)| {
                                view! { <path d=path.clone() opacity=strength * opacity /> }
                            })
                            .collect_view()
                    })
            }}
        </g>
    }
}
