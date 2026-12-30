mod animation;
mod app_interaction;
mod build;
mod config;
mod drag;
mod flight;
mod grid;
mod hex_grid;
mod history;
mod interaction;
mod model;
mod paint;
mod render;

pub use animation::{
    flight_layer,
    painted_after,
    plan_flight,
    shadow_at,
    DisplayScope,
    DisplayedPosition,
    FlightFrame,
    FlightLayer,
    FlightPath,
    FlightPoint,
    PlannedFlight,
    ReserveEnd,
    ReserveSlot,
    Waypoint,
};
pub use app_interaction::{
    analysis_hiveground_interaction,
    live_hiveground_interaction,
    tutorial_hiveground_interaction,
};
pub use build::{
    build_board_render_model,
    build_reserve_render_model,
    build_static_render_model,
    ReserveInteractivity,
    ReserveRenderOptions,
};
pub use config::ReserveLayout;
pub use drag::PieceDrag;
pub use flight::{MoveAnimation, ReserveView, ScreenFrame, ShownFlight};
pub use grid::grid_positions;
pub use hex_grid::{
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
};
pub use history::selected_history_board;
pub use interaction::{HivegroundAction, HivegroundActions, HivegroundInteraction};
pub use model::{
    ActiveMarkerState,
    ExpandedStackLevel,
    HivegroundRenderModel,
    LastMoveDirection,
    PieceShadow,
    RenderLayer,
    RenderLayerKind,
    RenderStack,
};
pub use paint::HivegroundPaint;
#[cfg(feature = "ssr")]
pub use render::{board_to_png, board_to_svg, PreviewOpts};
pub use render::{layers_by_position, layers_for_position, stack_positions, LayersByPosition};
