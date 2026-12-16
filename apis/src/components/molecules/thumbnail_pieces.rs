use crate::{
    common::{tile_width, SvgPos, TileDesign},
    components::molecules::{
        hex_grid::{HexGridLayer, CARD_EDGE_FADE_X_MASK, CARD_EDGE_FADE_Y_MASK},
        hiveground_stacks::HivegroundStacks,
    },
    hiveground::{
        build_static_render_model,
        GridArea,
        GridSurface,
        HivegroundInteraction,
        HivegroundPaint,
        HivegroundRenderModel,
    },
    providers::Config,
};
use hive_lib::{Board, Position};
use leptos::prelude::*;

pub const THUMBNAIL_VIEWBOX_WIDTH: f32 = 400.0;
pub const THUMBNAIL_VIEWBOX_HEIGHT: f32 = 510.0;
const TILE_HEIGHT: f32 = 104.229 * 0.56;
const VIEWBOX_PADDING: f32 = 20.0;
const MAX_THUMBNAIL_SCALE: f32 = 1.0;

#[component]
pub fn ThumbnailPieces(board: StoredValue<Board>) -> impl IntoView {
    let config = expect_context::<Config>().0;
    let tile_opts = Signal::derive(move || config.with(|c| c.tile.clone()));
    let paint = Memo::new(move |_| tile_opts.with(HivegroundPaint::new));
    let interaction = HivegroundInteraction::static_view();
    let thumbnail_pieces = Memo::new(move |_| board.with_value(build_static_render_model));

    let straight = move || config.with(|c| c.tile.design == TileDesign::ThreeD);

    let fit = Memo::new(move |_| thumbnail_pieces.with(|model| thumbnail_fit(model, straight())));
    let transform = move || fit.with(ThumbnailFit::transform);
    let grid_area = Signal::derive(move || fit.with(ThumbnailFit::visible_area));
    let grid_ink = expect_context::<Config>().theme_grid_ink();
    let grid_occupied =
        Signal::derive(move || board.with_value(|board| board.all_taken_positions().collect()));

    view! {
        <svg
            aria-hidden="true"
            viewBox=format!("0 0 {THUMBNAIL_VIEWBOX_WIDTH} {THUMBNAIL_VIEWBOX_HEIGHT}")
            class="block overflow-hidden size-full touch-none"
            xmlns="http://www.w3.org/2000/svg"
        >
            <g mask=CARD_EDGE_FADE_X_MASK>
                <g mask=CARD_EDGE_FADE_Y_MASK>
                    <g transform=transform>
                        <HexGridLayer
                            surface=GridSurface::Thumbnail
                            occupied=grid_occupied
                            area=grid_area
                            ink=grid_ink
                        />
                    </g>
                </g>
            </g>
            <g transform=transform>
                <HivegroundStacks model=thumbnail_pieces paint interaction />

            </g>
        </svg>
    }
}

#[derive(Clone, Copy, Debug, PartialEq)]
struct ThumbnailFit {
    scale: f32,
    center: (f32, f32),
}

impl ThumbnailFit {
    fn transform(&self) -> String {
        format!(
            "translate({:.2},{:.2}) scale({:.4}) translate({:.2},{:.2})",
            THUMBNAIL_VIEWBOX_WIDTH / 2.0,
            THUMBNAIL_VIEWBOX_HEIGHT / 2.0,
            self.scale,
            -self.center.0,
            -self.center.1,
        )
    }

    fn visible_area(&self) -> GridArea {
        let width = THUMBNAIL_VIEWBOX_WIDTH / self.scale;
        let height = THUMBNAIL_VIEWBOX_HEIGHT / self.scale;
        GridArea::around_view_box(
            self.center.0 - width / 2.0,
            self.center.1 - height / 2.0,
            width,
            height,
        )
    }
}

fn thumbnail_fit(model: &HivegroundRenderModel, straight: bool) -> ThumbnailFit {
    let mut bounds: Option<(f32, f32, f32, f32)> = None;

    for stack in &model.stacks {
        for layer in &stack.layers {
            let (x, y) = SvgPos::center_for_level(stack.position, layer.level, straight);
            bounds = Some(match bounds {
                Some((min_x, min_y, max_x, max_y)) => {
                    (min_x.min(x), min_y.min(y), max_x.max(x), max_y.max(y))
                }
                None => (x, y, x, y),
            });
        }
    }

    // An empty board centres on the hex the first piece goes to, which a grid fades out from.
    let Some((min_x, min_y, max_x, max_y)) = bounds else {
        return ThumbnailFit {
            scale: MAX_THUMBNAIL_SCALE,
            center: SvgPos::center_for_level(Position::initial_spawn_position(), 0, straight),
        };
    };

    let content_width = (max_x - min_x) + tile_width();
    let content_height = (max_y - min_y) + TILE_HEIGHT;
    let scale = ((THUMBNAIL_VIEWBOX_WIDTH - 2.0 * VIEWBOX_PADDING) / content_width)
        .min((THUMBNAIL_VIEWBOX_HEIGHT - 2.0 * VIEWBOX_PADDING) / content_height)
        .min(MAX_THUMBNAIL_SCALE);
    ThumbnailFit {
        scale,
        center: ((min_x + max_x) / 2.0, (min_y + max_y) / 2.0),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn visible_bounds(fit: &ThumbnailFit) -> (f32, f32, f32, f32) {
        let area = fit.visible_area();
        (area.x, area.y, area.x + area.width, area.y + area.height)
    }

    #[test]
    fn an_empty_thumbnail_centres_on_the_first_piece_hex() {
        let fit = thumbnail_fit(&build_static_render_model(&Board::new()), false);
        let spawn = SvgPos::center_for_level(Position::initial_spawn_position(), 0, false);
        assert_eq!(fit.center, spawn);
        let (left, top, right, bottom) = visible_bounds(&fit);
        assert!(left < spawn.0 && spawn.0 < right && top < spawn.1 && spawn.1 < bottom);
    }

    #[test]
    fn the_grid_covers_a_square_thumbnail_card() {
        let fit = ThumbnailFit {
            scale: 0.4,
            center: (900.0, 700.0),
        };
        let side = THUMBNAIL_VIEWBOX_WIDTH.max(THUMBNAIL_VIEWBOX_HEIGHT) / fit.scale;
        assert!(fit
            .visible_area()
            .contains(900.0 - side / 2.0, 700.0 - side / 2.0, side, side));
    }
}
