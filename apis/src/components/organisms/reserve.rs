use crate::{
    components::molecules::{
        analysis_and_download::AnalysisAndDownload,
        annotation_toolbar::AnnotationToggle,
        arena_berserk_button::ArenaBerserkButton,
        control_buttons::ControlButtons,
        hiveground_stacks::HivegroundStacks,
    },
    hiveground::{
        build_reserve_render_model,
        HivegroundInteraction,
        HivegroundPaint,
        ReserveInteractivity,
        ReserveRenderOptions,
        ReserveView,
    },
    providers::{
        analysis::AnalysisContext,
        game_state::{GameStateStore, GameStateStoreFields},
        AuthContext,
        Config,
    },
};
use hive_lib::{Board, Color, GameStatus};
use leptos::{prelude::*, svg};

pub use crate::hiveground::ReserveLayout as Alignment;

pub const MOBILE_RESERVE_VIEWBOX: &str = "-42 -52 438 96";
pub const FIXED_ROW_RESERVE_VIEWBOX: &str = "-40 -49 434 80";
const OVERLAPPED_RESERVE_VIEWBOX: &str = "-30 -49 334 80";
const SINGLE_ROW_RESERVE_VIEWBOX: &str = "-43 -55 453 100";
const DOUBLE_ROW_RESERVE_VIEWBOX: &str = "-38 -55 256 180";
pub const COMPACT_DOUBLE_ROW_RESERVE_VIEWBOX: &str = "-38 -44 256 124";

pub const SINGLE_ROW_BADGE_SCALE: f32 = 1.6;

#[component]
pub fn Reserve(
    // Analysis/history pass fixed colors; live play passes player-color signals.
    #[prop(into)] color: Signal<Color>,
    alignment: Alignment,
    interaction: HivegroundInteraction,
    history_board: Memo<Board>,
    #[prop(optional)] viewbox_str: Option<&'static str>,
    #[prop(optional)] collapse_empty: bool,
) -> impl IntoView {
    let interaction = interaction.disable_stack_inspection();
    let analysis = use_context::<AnalysisContext>().is_some();
    let game_state = expect_context::<GameStateStore>();
    let auth_context = expect_context::<AuthContext>();
    let config = expect_context::<Config>().0;
    let tile_opts = Signal::derive(move || config().tile);
    // The one-row reserves of the phone screens always count their pieces.
    let show_count = if matches!(alignment, Alignment::FixedRow | Alignment::Overlapped) {
        Signal::stored(true)
    } else {
        expect_context::<Config>().show_reserve_counts()
    };
    let paint = Memo::new(move |_| tile_opts.with(HivegroundPaint::new));
    let (default_viewbox_str, viewbox_styles) = match alignment {
        Alignment::SingleRow => (
            SINGLE_ROW_RESERVE_VIEWBOX,
            "inline h-full max-h-[inherit] w-fit max-w-full",
        ),
        Alignment::FixedRow => (FIXED_ROW_RESERVE_VIEWBOX, "w-full h-full"),
        Alignment::Overlapped => (OVERLAPPED_RESERVE_VIEWBOX, "w-full h-full"),
        Alignment::DoubleRow => {
            if let Some(viewbox_str) = viewbox_str {
                (viewbox_str, "")
            } else {
                (DOUBLE_ROW_RESERVE_VIEWBOX, "p-1")
            }
        }
    };
    let viewbox_str = viewbox_str.unwrap_or(default_viewbox_str);
    let svg_ref = NodeRef::<svg::Svg>::new();
    interaction.animation().register_reserve(ReserveView {
        color,
        layout: alignment,
        svg: svg_ref,
    });
    let badge_scale = match alignment {
        Alignment::SingleRow | Alignment::FixedRow | Alignment::Overlapped => {
            SINGLE_ROW_BADGE_SCALE
        }
        Alignment::DoubleRow => 1.0,
    };
    let board_view = game_state.board_view();
    let move_info = game_state.move_info();
    let state = game_state.state();
    let last_turn = game_state.is_last_turn_as_signal();
    let game_response = game_state.game_response();
    let status = Memo::new(move |_| {
        game_response.with(|game_response| {
            game_response
                .as_ref()
                .map_or(GameStatus::NotStarted, |game| game.game_status.clone())
        })
    });
    let user_color = game_state.user_color_as_signal(auth_context.identity);
    let tournament = Memo::new(move |_| {
        game_response.with(|game_response| {
            game_response
                .as_ref()
                .is_some_and(|game| game.tournament.is_some())
        })
    });
    let reserve_sepia_class = move || {
        if !analysis {
            return "";
        }
        if color() != state.with(|s| s.turn_color) {
            return "sepia-[.75]";
        }
        ""
    };
    let stacked_pieces = Memo::new(move |_| {
        let reserve_color = color();
        let tournament = tournament.get();
        let board_view = board_view.get();
        let status = status.get();
        let viewing_past_turn = board_view.is_history() && !last_turn();
        let options = ReserveRenderOptions {
            reserve_color,
            alignment,
            interactivity: ReserveInteractivity {
                viewing_past_turn,
                status,
                user_color: user_color(),
                tournament,
                analysis,
            },
        };
        if viewing_past_turn && !analysis {
            history_board.with(|history_board| {
                state.with(|state| {
                    move_info.with(|move_info| {
                        build_reserve_render_model(state, history_board, move_info, options.clone())
                    })
                })
            })
        } else {
            state.with(|state| {
                move_info.with(|move_info| {
                    build_reserve_render_model(state, &state.board, move_info, options.clone())
                })
            })
        }
    });

    view! {
        <Show when=move || !collapse_empty || stacked_pieces.with(|model| !model.stacks.is_empty())>
            <svg
                node_ref=svg_ref
                width="100%"
                height="100%"
                class=move || {
                    format!("transition-none {viewbox_styles} {}", reserve_sepia_class())
                }
                class:touch-none=move || interaction.can_drag_any()
                viewBox=viewbox_str
                xmlns="http://www.w3.org/2000/svg"
            >
                <HivegroundStacks
                    model=stacked_pieces
                    paint
                    interaction
                    show_count
                    badge_scale
                    layout=alignment
                />
            </svg>
        </Show>
    }
}

#[component]
pub fn ReserveContent(
    player_color: Memo<Color>,
    show_buttons: Signal<bool>,
    interaction: HivegroundInteraction,
    history_board: Memo<Board>,
) -> impl IntoView {
    let top_color = Signal::derive(move || player_color().opposite_color());
    let bottom_color = Signal::derive(player_color);

    view! {
        <Reserve color=top_color alignment=Alignment::DoubleRow interaction history_board />
        <div class="flex justify-center items-start">
            <Show when=show_buttons>
                <div class="flex items-start w-full">
                    <ArenaBerserkButton />
                    <ControlButtons />
                </div>
            </Show>
            <AnalysisAndDownload />
            <AnnotationToggle />
        </div>
        <Reserve color=bottom_color alignment=Alignment::DoubleRow interaction history_board />
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{
        common::{MoveInfo, SvgPos},
        components::molecules::hiveground_stack::{
            badge_offset,
            BADGE_HALF_EXTENT,
            BADGE_OFFSET_Y,
        },
        hiveground::{ReserveInteractivity, ReserveRenderOptions},
    };
    use hive_lib::{GameType, State};

    #[test]
    fn full_reserve_badges_fit_every_reserve_window() {
        let windows = [
            (Alignment::SingleRow, SINGLE_ROW_RESERVE_VIEWBOX),
            (Alignment::SingleRow, MOBILE_RESERVE_VIEWBOX),
            (Alignment::FixedRow, FIXED_ROW_RESERVE_VIEWBOX),
            (Alignment::DoubleRow, DOUBLE_ROW_RESERVE_VIEWBOX),
            (Alignment::DoubleRow, COMPACT_DOUBLE_ROW_RESERVE_VIEWBOX),
            (Alignment::Overlapped, OVERLAPPED_RESERVE_VIEWBOX),
        ];
        let state = State::new(GameType::MLP, false);
        for (alignment, viewbox) in windows {
            let bounds = viewbox
                .split(' ')
                .map(|part| part.parse::<f32>().expect("viewbox number"))
                .collect::<Vec<_>>();
            let (left, top, right) = (bounds[0], bounds[1], bounds[0] + bounds[2]);
            let half_extent = BADGE_HALF_EXTENT
                * match alignment {
                    Alignment::SingleRow | Alignment::FixedRow | Alignment::Overlapped => {
                        SINGLE_ROW_BADGE_SCALE
                    }
                    Alignment::DoubleRow => 1.0,
                };
            let model = build_reserve_render_model(
                &state,
                &state.board,
                &MoveInfo::new(),
                ReserveRenderOptions {
                    reserve_color: Color::White,
                    alignment,
                    interactivity: ReserveInteractivity {
                        viewing_past_turn: false,
                        status: GameStatus::InProgress,
                        user_color: None,
                        tournament: false,
                        analysis: true,
                    },
                },
            );
            for stack in &model.stacks {
                let level = stack
                    .layers
                    .iter()
                    .map(|layer| layer.level)
                    .max()
                    .unwrap_or(0);
                for three_d in [false, true] {
                    let (x, y) = SvgPos::center_for_level(stack.position, level, three_d);
                    let (offset_x, _) = badge_offset(alignment);
                    let badge_x = x + alignment.shift(stack.position) + offset_x;
                    let badge_left = badge_x - half_extent;
                    let badge_top = y + BADGE_OFFSET_Y - half_extent;
                    assert!(badge_left >= left, "{viewbox}: left {badge_left}");
                    assert!(badge_x + half_extent <= right, "{viewbox}: right {badge_x}");
                    assert!(badge_top >= top, "{viewbox}: top {badge_top}");
                }
            }
        }
    }
}
