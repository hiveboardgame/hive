use crate::{
    common::{hex_width, PieceType, SvgPos},
    components::{
        atoms::render_layer_view::display_level,
        molecules::{
            flying_piece::{FlightCover, FlyingOverlay, FlyingPiece},
            hiveground_stack::{HivegroundStack, StackCountBadge, StackCountHitArea},
        },
    },
    hiveground::{
        flight_layer,
        layers_by_position,
        layers_for_position,
        painted_after,
        stack_positions,
        FlightLayer,
        HivegroundInteraction,
        HivegroundPaint,
        HivegroundRenderModel,
        LayersByPosition,
        PieceShadow,
        RenderLayer,
        RenderLayerKind,
        ReserveLayout,
    },
};
use hive_lib::{Piece, Position};
use leptos::prelude::*;

// Far enough to take in the tall stacks that reach over a spot from further off.
const NEIGHBOUR_HEXES: f32 = 3.0;

#[component]
pub fn HivegroundStacks(
    model: Memo<HivegroundRenderModel>,
    paint: Memo<HivegroundPaint>,
    interaction: HivegroundInteraction,
    #[prop(optional)] show_count: Signal<bool>,
    #[prop(default = 1.0)] badge_scale: f32,
    #[prop(optional)] carries_flight: bool,
    /// Set for a reserve, whose layout may pack the stacks.
    #[prop(optional, into)]
    layout: Option<ReserveLayout>,
) -> impl IntoView {
    let positions = stack_positions(model);
    // A packed row is painted right to left, so that each piece lies over the next.
    let painted = Signal::derive(move || {
        let mut painted = positions.get();
        if layout == Some(ReserveLayout::Overlapped) {
            painted.reverse();
        }
        painted
    });
    let layers_by_position = layers_by_position(model);
    let animation = interaction.animation();
    let layer = Memo::new(move |_| {
        if !carries_flight || animation.is_overlaid() {
            return None;
        }
        let ground = animation.frame()?.ground;
        Some(positions.with(|positions| flight_layer(ground, positions)))
    });
    let landing = Memo::new(move |_| carries_flight.then(|| animation.landing()).flatten());
    let took_off = Memo::new(move |_| carries_flight.then(|| animation.took_off()).flatten());
    let flying = Memo::new(move |_| carries_flight.then(|| animation.piece()).flatten());
    let tiles_in = move |flyer: Piece, cuts: &dyn Fn(Position, &[RenderLayer]) -> Vec<Piece>| {
        let three_d = paint.with(|paint| paint.piece(flyer, PieceShadow::None).three_d);
        layers_by_position.with(|all| {
            let mut tiles = Vec::new();
            for (position, layers) in all {
                let pieces = cuts(*position, layers);
                for layer in layers {
                    let Some(piece) = resting_piece(layer).filter(|piece| pieces.contains(piece))
                    else {
                        continue;
                    };
                    let level = display_level(
                        layer.base_level(),
                        layer.expanded_stack_level(),
                        interaction.stack_level_multiplier(*position),
                    );
                    let center = SvgPos::center_for_level(*position, level, three_d);
                    tiles.push((piece, center));
                }
            }
            tiles
        })
    };
    let painted_over = move |spot: Option<Position>| {
        flying
            .get()
            .zip(spot)
            .map(|(flyer, spot)| {
                tiles_in(flyer, &|position, layers| {
                    neighbours_over(spot, position, layers, flyer)
                })
            })
            .unwrap_or_default()
    };
    let resting_center = move |(spot, level): (Position, usize)| {
        flying.get().map(|flyer| {
            let three_d = paint.with(|paint| paint.piece(flyer, PieceShadow::None).three_d);
            SvgPos::center_for_level(spot, level, three_d)
        })
    };
    let cover = FlightCover {
        origin_rest: Memo::new(move |_| took_off.get().and_then(resting_center)),
        target_rest: Memo::new(move |_| {
            landing
                .get()
                .and_then(|(_, spot)| resting_center((spot, animation.landing_level())))
        }),
        // A premove can put a piece on top of the hex the flyer is still heading for.
        above_target: Memo::new(move |_| {
            landing
                .get()
                .map(|(flyer, spot)| {
                    tiles_in(flyer, &|position, layers| {
                        if position != spot {
                            return Vec::new();
                        }
                        covering(layers, flyer)
                            .iter()
                            .filter_map(resting_piece)
                            .collect()
                    })
                })
                .unwrap_or_default()
        }),
        around_origin: Memo::new(move |_| painted_over(took_off.get().map(|(spot, _)| spot))),
        around_target: Memo::new(move |_| painted_over(landing.get().map(|(_, spot)| spot))),
    };
    let flyer_at = move |at: FlightLayer| {
        move || (layer.get() == Some(at)).then(|| view! { <FlyingPiece animation paint cover /> })
    };

    view! {
        {carries_flight.then(|| view! { <FlyingOverlay animation paint cover /> })}
        <Show when=move || show_count.get()>
            <StackCountHitAreas positions layers_by_position paint interaction badge_scale layout />
        </Show>
        {flyer_at(FlightLayer::UnderEveryStack)}
        <For each=painted key=|position| *position let(position)>
            {
                let layers = layers_for_position(layers_by_position, position);
                let shift = layout.map_or(0.0, |layout| layout.shift(position));
                view! {
                    <g transform=(shift != 0.0).then(|| format!("translate({shift},0)"))>
                        <HivegroundStack position layers paint interaction />
                    </g>
                    {flyer_at(FlightLayer::Over(position))}
                }
            }
        </For>
        <Show when=move || show_count.get()>
            <StackCountBadges positions layers_by_position paint interaction badge_scale layout />
        </Show>
    }
}

// The board already holds the flyer where it lands, hidden, so it must not cut into itself.
fn neighbours_over(
    spot: Position,
    position: Position,
    layers: &[RenderLayer],
    flying: Piece,
) -> Vec<Piece> {
    let center = |position| SvgPos::center_for_level(position, 0, false);
    let ((x, y), (spot_x, spot_y)) = (center(position), center(spot));
    let near = (x - spot_x).hypot(y - spot_y) <= hex_width() * NEIGHBOUR_HEXES;
    if !near || !painted_after(position, spot) {
        return Vec::new();
    }
    layers
        .iter()
        .filter_map(resting_piece)
        .filter(|piece| *piece != flying)
        .collect()
}

fn covering(layers: &[RenderLayer], flying: Piece) -> &[RenderLayer] {
    let arriving = layers
        .iter()
        .position(|layer| resting_piece(layer) == Some(flying));
    arriving.map_or(&[][..], |arriving| &layers[arriving + 1..])
}

// A premove ghost is see-through, so it cuts nothing out of the flyer.
fn resting_piece(layer: &RenderLayer) -> Option<Piece> {
    match layer.kind {
        RenderLayerKind::Piece {
            piece, piece_type, ..
        } if piece_type != PieceType::Premove => Some(piece),
        _ => None,
    }
}

#[component]
fn StackCountHitAreas(
    positions: Signal<Vec<Position>>,
    layers_by_position: Memo<LayersByPosition>,
    paint: Memo<HivegroundPaint>,
    interaction: HivegroundInteraction,
    badge_scale: f32,
    layout: Option<ReserveLayout>,
) -> impl IntoView {
    view! {
        <For each=positions key=|position| *position let(position)>
            {
                let layers = layers_for_position(layers_by_position, position);
                view! { <StackCountHitArea position layers paint interaction badge_scale layout /> }
            }
        </For>
    }
}

#[component]
fn StackCountBadges(
    positions: Signal<Vec<Position>>,
    layers_by_position: Memo<LayersByPosition>,
    paint: Memo<HivegroundPaint>,
    interaction: HivegroundInteraction,
    badge_scale: f32,
    layout: Option<ReserveLayout>,
) -> impl IntoView {
    view! {
        <For each=positions key=|position| *position let(position)>
            {
                let layers = layers_for_position(layers_by_position, position);
                view! {
                    <StackCountBadge
                        position
                        layers
                        paint
                        interaction
                        badge_scale
                        layers_by_position
                        layout
                    />
                }
            }
        </For>
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::hiveground::LastMoveDirection;

    fn layer(name: &str, piece_type: PieceType, level: usize) -> RenderLayer {
        RenderLayer {
            level,
            kind: RenderLayerKind::Piece {
                piece: name.parse().expect("piece"),
                piece_type,
                shadow: PieceShadow::for_piece_type(piece_type),
            },
        }
    }

    #[test]
    fn only_pieces_resting_on_the_arriving_one_cut_into_it() {
        let marker = RenderLayer {
            level: 2,
            kind: RenderLayerKind::LastMove {
                direction: LastMoveDirection::To,
            },
        };
        let layers = [
            layer("wQ", PieceType::Covered, 0),
            layer("bB1", PieceType::Covered, 1),
            marker,
            layer("wB1", PieceType::Board, 2),
        ];
        let over = |name: &str| {
            covering(&layers, name.parse().expect("piece"))
                .iter()
                .filter_map(resting_piece)
                .collect::<Vec<_>>()
        };
        assert_eq!(over("bB1"), vec!["wB1".parse::<Piece>().expect("piece")]);
        assert_eq!(over("wB1"), Vec::new());
        assert_eq!(over("wA1"), Vec::new());
    }

    #[test]
    fn only_near_later_stacks_cut_into_the_flyer_and_never_the_flyer_itself() {
        let flying: Piece = "wA1".parse().expect("piece");
        let layers = [
            layer("wA1", PieceType::Board, 0),
            layer("wB1", PieceType::Board, 1),
        ];
        let spot = Position::new(1, 1);
        let over = |position| neighbours_over(spot, position, &layers, flying);
        let beetle = vec!["wB1".parse::<Piece>().expect("piece")];
        assert_eq!(over(Position::new(2, 1)), beetle);
        assert_eq!(over(Position::new(1, 2)), beetle);
        assert_eq!(over(Position::new(0, 1)), Vec::new());
        assert_eq!(over(spot), Vec::new());
        assert_eq!(over(Position::new(9, 1)), Vec::new());
    }

    #[test]
    fn only_the_see_through_premove_ghost_cuts_nothing() {
        assert_eq!(resting_piece(&layer("bS1", PieceType::Premove, 1)), None);
        assert!(resting_piece(&layer("bS1", PieceType::Spawn, 1)).is_some());
    }
}
