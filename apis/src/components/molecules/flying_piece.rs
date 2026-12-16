use crate::{
    common::PIECE_SCALE,
    components::atoms::piece::PieceArt,
    hiveground::{HivegroundPaint, MoveAnimation, PieceShadow, ScreenFrame},
};
use hive_lib::Piece;
use leptos::{portal::Portal, prelude::*};
use std::sync::atomic::{AtomicUsize, Ordering};

// Wide enough for the flying tile with its shadow and side, so the mask stays small.
const MASK_REACH: f32 = 100.0;

#[derive(Clone, Copy)]
pub struct FlightCover {
    pub origin_rest: Memo<Option<(f32, f32)>>,
    pub target_rest: Memo<Option<(f32, f32)>>,
    pub above_target: Memo<Vec<(Piece, (f32, f32))>>,
    pub around_origin: Memo<Vec<(Piece, (f32, f32))>>,
    pub around_target: Memo<Vec<(Piece, (f32, f32))>>,
}

#[component]
pub fn FlyingPiece(
    animation: MoveAnimation,
    paint: Memo<HivegroundPaint>,
    cover: FlightCover,
) -> impl IntoView {
    let piece = Memo::new(move |_| animation.piece());
    move || {
        piece
            .get()
            .map(|piece| view! { <Flyer piece animation paint cover /> })
    }
}

// The board's SVG clips what lies outside it, so a piece flying to or from a reserve beside
// the board is drawn over the page until it is inside the board.
#[component]
pub fn FlyingOverlay(
    animation: MoveAnimation,
    paint: Memo<HivegroundPaint>,
    cover: FlightCover,
) -> impl IntoView {
    let piece = Memo::new(move |_| animation.is_overlaid().then(|| animation.piece()).flatten());
    let transform = move || {
        animation
            .overlay()
            .map(|ScreenFrame { to_screen }| {
                let [a, b, c, d, e, f] = to_screen;
                format!("matrix({a},{b},{c},{d},{e},{f})")
            })
            .unwrap_or_default()
    };
    move || {
        piece.get().map(|piece| {
            view! {
                <Portal>
                    <svg
                        class=move || {
                            format!(
                                "fixed inset-0 z-50 w-screen h-screen pointer-events-none {}",
                                animation.tint(),
                            )
                        }
                        aria-hidden="true"
                        xmlns="http://www.w3.org/2000/svg"
                    >
                        <g transform=transform>
                            <Flyer piece animation paint cover />
                        </g>
                    </svg>
                </Portal>
            }
        })
    }
}

// The pieces lying over the flyer are cut out of it rather than drawn again, so whatever
// overlaps them on the resting board still does.
#[component]
fn Flyer(
    piece: Piece,
    animation: MoveAnimation,
    paint: Memo<HivegroundPaint>,
    cover: FlightCover,
) -> impl IntoView {
    static NEXT_ID: AtomicUsize = AtomicUsize::new(0);
    let id = NEXT_ID.fetch_add(1, Ordering::Relaxed);
    let mask_id = format!("hive_flight_mask_{id}");
    let silhouette_id = format!("hive_flight_silhouette_{id}");
    let silhouette = format!("url(#{silhouette_id})");
    let white_id = format!("hive_flight_white_{id}");
    let white = format!("url(#{white_id})");
    let origin_id = format!("hive_flight_origin_{id}");
    let origin_footprint = format!("url(#{origin_id})");
    let target_id = format!("hive_flight_target_{id}");
    let target_footprint = format!("url(#{target_id})");
    let mask = format!("url(#{mask_id})");
    let frame = Memo::new(move |_| animation.frame());
    let transform = move || {
        frame
            .get()
            .map(|frame| {
                format!(
                    "translate({},{}) scale({})",
                    frame.at.0, frame.at.1, frame.scale
                )
            })
            .unwrap_or_default()
    };
    // A piece coming from a reserve is scaled up when the board is zoomed out.
    let region = Memo::new(move |_| {
        frame.get().map_or((0.0, 0.0, 0.0), |frame| {
            let reach = MASK_REACH * frame.scale.max(1.0);
            (frame.at.0 - reach, frame.at.1 - reach, 2.0 * reach)
        })
    });
    let x = move || region.get().0;
    let y = move || region.get().1;
    let side = move || region.get().2;
    let cut = move || {
        [cover.above_target, cover.around_origin, cover.around_target]
            .iter()
            .any(|tiles| tiles.with(|tiles| !tiles.is_empty()))
    };
    let shadow_opacity = Signal::derive(move || frame.get().map_or(1.0, |frame| frame.shadow));
    let under_origin = move || {
        frame
            .get()
            .map_or(0.0, |frame| frame.under_origin)
            .to_string()
    };
    let under_target = move || {
        frame
            .get()
            .map_or(0.0, |frame| frame.under_target)
            .to_string()
    };
    let piece_paint =
        Memo::new(move |_| paint.with(|paint| paint.piece(piece, PieceShadow::Design)));
    // A neighbour lies over the flyer only where it would if the flyer rested at that spot.
    let footprint = move |id: String, rest: Memo<Option<(f32, f32)>>| {
        let white = white.clone();
        view! {
            <mask id=id maskUnits="userSpaceOnUse" x=x y=y width=side height=side>
                <g filter=white>
                    {move || {
                        rest.get().map(|center| view! { <Silhouette piece center paint /> })
                    }}
                </g>
            </mask>
        }
    };
    let silhouettes = move |tiles: Memo<Vec<(Piece, (f32, f32))>>| {
        view! {
            <For
                each=move || tiles.get()
                key=|(piece, (x, y))| (*piece, x.to_bits(), y.to_bits())
                let((piece, center))
            >
                <Silhouette piece center paint />
            </For>
        }
    };

    view! {
        <g pointer-events="none" aria-hidden="true">
            <filter id=silhouette_id color-interpolation-filters="sRGB">
                <feColorMatrix type="matrix" values="0 0 0 0 0  0 0 0 0 0  0 0 0 0 0  0 0 0 1 0" />
            </filter>
            <filter id=white_id color-interpolation-filters="sRGB">
                <feColorMatrix type="matrix" values="0 0 0 0 1  0 0 0 0 1  0 0 0 0 1  0 0 0 1 0" />
            </filter>
            {footprint(origin_id, cover.origin_rest)}
            {footprint(target_id, cover.target_rest)}
            <mask id=mask_id maskUnits="userSpaceOnUse" x=x y=y width=side height=side>
                <rect x=x y=y width=side height=side fill="white" />
                <g filter=silhouette>
                    <g>{silhouettes(cover.above_target)}</g>
                    <g opacity=under_origin>
                        <g mask=origin_footprint>{silhouettes(cover.around_origin)}</g>
                    </g>
                    <g opacity=under_target>
                        <g mask=target_footprint>{silhouettes(cover.around_target)}</g>
                    </g>
                </g>
            </mask>
            <g mask=move || cut().then(|| mask.clone())>
                <g transform=transform>
                    <PieceArt center=Signal::stored((0.0, 0.0)) paint=piece_paint shadow_opacity />
                </g>
            </g>
        </g>
    }
}

#[component]
fn Silhouette(piece: Piece, center: (f32, f32), paint: Memo<HivegroundPaint>) -> impl IntoView {
    let tile = move || paint.with(|paint| paint.piece(piece, PieceShadow::None).tile_href.0);
    view! {
        <g transform=format!(
            "translate({},{}) scale({PIECE_SCALE}) translate(-45, -50)",
            center.0,
            center.1,
        )>
            <use_ href=tile></use_>
        </g>
    }
}
