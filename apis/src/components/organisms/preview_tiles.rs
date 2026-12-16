use crate::{
    common::{with_class, MoveInfo},
    components::{
        molecules::{hex_grid::HexGridLayer, hiveground_stacks::HivegroundStacks},
        organisms::reserve::SINGLE_ROW_BADGE_SCALE,
    },
    hiveground::{
        build_reserve_render_model,
        build_static_render_model,
        GridArea,
        GridSurface,
        HivegroundInteraction,
        HivegroundPaint,
        ReserveInteractivity,
        ReserveLayout,
        ReserveRenderOptions,
    },
    providers::Config,
};
use hive_lib::{Color, GameStatus, GameType, State};
use leptos::prelude::*;

const PREVIEW_VIEWBOX: (f32, f32, f32, f32) = (1120.0, 626.0, 280.0, 140.0);

// Fitted to the six kinds the preview position leaves in White's reserve.
const PREVIEW_RESERVE_VIEWBOX: &str = "-43 -52 336 96";

const PREVIEW_MOVES: &str =
    r"wB1; bQ wB1-; wQ \wB1; bB1 bQ-; wB2 \wQ; bB1 bQ; wB2 wQ; bG1 bQ-; wA1 -wQ";

#[component]
pub fn PreviewTiles() -> impl IntoView {
    let game_type = GameType::MLP.to_string();
    let state = State::new_from_str(PREVIEW_MOVES, &game_type).expect("PREVIEW_MOVES is legal");
    let config = expect_context::<Config>().0;
    let tile_opts = Signal::derive(move || config().tile);
    let paint = Memo::new(move |_| tile_opts.with(HivegroundPaint::new));
    let interaction = HivegroundInteraction::static_view();

    let background_style = Signal::derive(move || {
        let is_dark_mode = config().prefers_dark;
        format!(
            "background-color: {}",
            config().tile.get_effective_background_color(is_dark_mode)
        )
    });

    let is_using_custom =
        Signal::derive(move || config.with(|c| !c.tile.is_using_custom_background(c.prefers_dark)));

    let container_classes = Signal::derive(move || {
        let base_classes =
            "flex relative flex-col items-center w-full max-w-72 h-auto rounded-lg border border-black/10 shadow-sm place-self-center sm:max-w-80 dark:border-white/10";
        if is_using_custom() {
            base_classes.to_string()
        } else {
            with_class("ui-card-row", base_classes)
        }
    });

    let reserve_model = build_reserve_render_model(
        &state,
        &state.board,
        &MoveInfo::new(),
        ReserveRenderOptions {
            reserve_color: Color::White,
            alignment: ReserveLayout::SingleRow,
            interactivity: ReserveInteractivity {
                viewing_past_turn: false,
                status: GameStatus::InProgress,
                user_color: None,
                tournament: false,
                analysis: true,
            },
        },
    );
    let reserve_pieces = Memo::new(move |_| reserve_model.clone());
    let grid_ink = expect_context::<Config>().board_grid_ink();
    let grid_area = Signal::stored(GridArea::around_view_box(
        PREVIEW_VIEWBOX.0,
        PREVIEW_VIEWBOX.1,
        PREVIEW_VIEWBOX.2,
        PREVIEW_VIEWBOX.3,
    ));
    let grid_occupied = Signal::stored(state.board.all_taken_positions().collect());
    let thumbnail_pieces = Memo::new(move |_| build_static_render_model(&state.board));
    let show_stack_height = expect_context::<Config>().show_stack_height();
    let show_reserve_counts = expect_context::<Config>().show_reserve_counts();

    view! {
        <div class=container_classes style=background_style>
            <svg
                aria-hidden="true"
                viewBox=format!(
                    "{} {} {} {}",
                    PREVIEW_VIEWBOX.0,
                    PREVIEW_VIEWBOX.1,
                    PREVIEW_VIEWBOX.2,
                    PREVIEW_VIEWBOX.3,
                )
                class="w-full aspect-[2/1]"
                xmlns="http://www.w3.org/2000/svg"
            >
                <g>
                    <HexGridLayer
                        surface=GridSurface::BigBoard
                        occupied=grid_occupied
                        area=grid_area
                        ink=grid_ink
                    />
                    <HivegroundStacks
                        model=thumbnail_pieces
                        paint
                        interaction
                        show_count=show_stack_height
                    />
                </g>
            </svg>
            <Show when=move || show_reserve_counts.get()>
                <svg
                    aria-hidden="true"
                    viewBox=PREVIEW_RESERVE_VIEWBOX
                    class="w-full"
                    xmlns="http://www.w3.org/2000/svg"
                >
                    <HivegroundStacks
                        model=reserve_pieces
                        paint
                        interaction
                        show_count=show_reserve_counts
                        badge_scale=SINGLE_ROW_BADGE_SCALE
                    />
                </svg>
            </Show>
        </div>
    }
}
