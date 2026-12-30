use crate::{
    common::{CurrentConfirm, GameReaction, PieceType},
    components::{
        layouts::base_layout::{ControlsSignal, OrientationSignal},
        molecules::{
            analysis_and_download::AnalysisAndDownload,
            annotation_toolbar::AnnotationToggle,
            arena_berserk_button::ArenaBerserkButton,
            arena_opening_deadline::ArenaOpeningDeadline,
            control_buttons::ControlButtons,
            game_info::GameInfo,
            play_history_button::{HistoryButton, PlayHistoryNavigation as HistoryNavigation},
            user_with_rating::UserWithRating,
        },
        organisms::{
            board::{Board, BoardRecenter},
            display_timer::{DisplayTimer, Placement},
            reserve::{Alignment, Reserve, MOBILE_RESERVE_VIEWBOX},
            side_board::{move_query_signal, SideboardTabs, TabView},
            unstarted::Unstarted,
        },
    },
    functions::games::get::get_game_from_nanoid,
    hiveground::{live_hiveground_interaction, selected_history_board, HivegroundInteraction},
    hooks::history_nav::{
        scroll_move_into_view,
        sync_play_move_query,
        use_play_history_keyboard_navigation,
    },
    providers::{
        annotations::AnnotationsSignal,
        config::Config,
        game_state::{GameStateStore, GameStateStoreFields},
        timer::TimerSignal,
        websocket::{ConnectionReadyState, WebsocketContext},
        ApiRequestsProvider,
        AuthContext,
        SoundType,
        Sounds,
        UpdateNotifier,
    },
    redesign::sections::play_board::PlayBoard,
};
use futures_util::future::{AbortHandle, Abortable};
use hive_lib::{Board as HiveBoard, Color, GameControl, GameStatus, Turn};
use leptos::{prelude::*, reactive::effect::batch, task::spawn_local};
use leptos_router::hooks::{use_params_map, use_query_map};
use shared_types::{GameId, GameStart};
use uuid::Uuid;

#[component]
pub fn Play() -> impl IntoView {
    let timer = TimerSignal::new();
    provide_context(timer);
    let game_state = expect_context::<GameStateStore>();
    let orientation_signal = expect_context::<OrientationSignal>();
    let vertical = orientation_signal.orientation_vertical;
    let phone = orientation_signal.phone;
    provide_context(BoardRecenter(Trigger::new()));
    let height_lock = orientation_signal.height_lock;
    let auth_context = expect_context::<AuthContext>();
    let config = expect_context::<Config>().0;
    let api = expect_context::<ApiRequestsProvider>();
    let game_updater = expect_context::<UpdateNotifier>();
    let sounds = expect_context::<Sounds>();
    let ws = expect_context::<WebsocketContext>();
    let controls_signal = expect_context::<ControlsSignal>();
    // Keep cancellation on the page without letting the fetch retain its owner.
    let pending_game_request = StoredValue::new(None::<AbortHandle>);
    let cancel_game_request = move || {
        pending_game_request.update_value(|request| {
            if let Some(handle) = request.take() {
                handle.abort();
            }
        });
    };
    let ws_ready = ws.ready_state;
    let params = use_params_map();
    let queries = use_query_map();
    let (_move, set_move) = move_query_signal();
    let move_number = Signal::derive(move || {
        queries
            .get()
            .get("move")
            .and_then(|s| s.parse::<usize>().ok())
            .map(|n| n.saturating_sub(1))
    });
    let game_id = Memo::new(move |_| {
        params()
            .get("nanoid")
            .map(|s| GameId(s.to_owned()))
            .unwrap_or_default()
    });
    let tab = RwSignal::new(TabView::Reserve);
    let game_response = game_state.game_response();
    let current_confirm = Memo::new(move |_| {
        config.with(|cfg| {
            let preferred_confirms = &cfg.confirm_mode;
            game_response
                .with(|game_response| game_response.as_ref().map(|game| game.speed))
                .and_then(|game_speed| preferred_confirms.get(&game_speed).cloned())
                .unwrap_or_default()
        })
    });
    provide_context(CurrentConfirm(current_confirm));
    provide_context(AnnotationsSignal::play(game_state));
    let hiveground_interaction = live_hiveground_interaction();
    let history_board = selected_history_board(game_state);
    let identity = auth_context.identity;
    let white_id = game_state.white_id();
    let black_id = game_state.black_id();
    let white_and_black_ids: Signal<(Option<Uuid>, Option<Uuid>)> =
        Memo::new(move |_| (white_id.get(), black_id.get())).into();
    let user_color = game_state.user_color_as_signal(identity);
    let user_is_player = Signal::derive(move || user_color.get().is_some());
    let player_color = Memo::new(move |_| user_color.get().unwrap_or(Color::White));
    let parent_container_style = move || {
        if vertical.get() {
            "flex flex-col"
        } else {
            "grid grid-cols-board xl:grid-cols-board-xl grid-rows-6 pr-2 overflow-x-clip"
        }
    };
    let page_class = move || {
        let height_class = if vertical.get() && height_lock.get().is_some() {
            "h-[var(--locked-app-height)]"
        } else {
            "h-[100dvh] standalone:h-[var(--app-height)]"
        };
        format!("select-none ui-board-page-surface {height_class}")
    };
    let page_height_style = move || {
        if vertical.get() {
            height_lock
                .get()
                .map(|height| format!("--locked-app-height: {height}px;"))
                .unwrap_or_default()
        } else {
            String::new()
        }
    };

    let show_board: Signal<bool> = Memo::new(move |_| {
        !game_response.with(|game_response| {
            game_response.as_ref().is_some_and(|game| {
                game.game_start == GameStart::Ready
                    && matches!(game.game_status, GameStatus::NotStarted)
            })
        })
    })
    .into();
    // The unstarted screen has no panel of its own, so it keeps the page colour.
    let parent_container_background = move || {
        if vertical.get() || !show_board.get() {
            String::new()
        } else {
            let bg = config.with(|c| c.tile.get_effective_background_color(c.prefers_dark));
            format!("background-color: {bg}")
        }
    };

    //HB handler
    Effect::watch(
        move || game_updater.heartbeat.get(),
        move |hb, _, _| {
            timer.update_from_hb(hb.clone());
        },
        false,
    );

    let board_view = game_state.board_view();
    let timer_display_key = Memo::new(move |_| {
        let board_view = board_view.get();
        let response = game_response.with(|game_response| {
            game_response.as_ref().map(|response| {
                (
                    response.game_id.clone(),
                    response.updated_at,
                    response.conclusion.clone(),
                    response.game_status.clone(),
                    response.time_mode,
                )
            })
        });
        (board_view, response)
    });

    Effect::watch(
        timer_display_key,
        move |_, _, _| {
            let is_finished = game_state.state().with_untracked(|state| {
                matches!(
                    state.game_status,
                    GameStatus::Finished(_) | GameStatus::Adjudicated
                )
            });
            if !is_finished {
                return;
            }
            let view = game_state.board_view().get_untracked();
            game_state.game_response().with_untracked(|response| {
                let Some(response) = response.as_ref() else {
                    return;
                };
                timer.signal.update(|timer| {
                    timer.update_for_view(response, &view);
                });
            });
        },
        true,
    );

    // Unsubscribe this socket from the game when the component unmounts
    // (route change away from the game page). Without this, the socket stays
    // in games_sockets for the lifetime of the WebSocket session.
    on_cleanup(move || {
        cancel_game_request();
        let current_game_id = game_id.get_untracked();
        if !current_game_id.0.is_empty() {
            api.0.get().unwatch(current_game_id);
        }
    });

    Effect::watch(
        move || (ws_ready(), game_id()),
        move |(ready_state, next_game_id), previous, _| {
            let previous_game_id = previous.map(|(_, game_id)| game_id);
            let route_changed = previous_game_id.is_none_or(|previous| previous != next_game_id);

            // Route param can change in place (e.g. /game/A → /game/B reuses
            // the same component), so on_cleanup won't fire. Drop the prior
            // subscription before joining the new game.
            if let Some(prev) = previous_game_id {
                if !prev.0.is_empty() && prev != next_game_id {
                    api.0.get().unwatch(prev.clone());
                }
            }
            // The app-scoped store can retain state across page mounts, while
            // parameter-only navigation can reuse this component.
            if route_changed {
                cancel_game_request();
                batch(|| {
                    game_state.full_reset();
                    timer.signal.set(Default::default());
                    controls_signal.hidden.set(true);
                    tab.set(TabView::Reserve);
                });
            }

            let connection_opened = *ready_state == ConnectionReadyState::Open
                && previous.is_none_or(|(previous_state, _)| {
                    *previous_state != ConnectionReadyState::Open
                });
            if *ready_state != ConnectionReadyState::Open || (!route_changed && !connection_opened)
            {
                return;
            }

            let requested_game_id = next_game_id.clone();
            api.0.get().join(requested_game_id.clone());
            // Reconnection can start a new fetch for the same game. Cancel the
            // previous request so an older response cannot overwrite this one.
            cancel_game_request();
            let (abort_handle, abort_registration) = AbortHandle::new_pair();
            pending_game_request.set_value(Some(abort_handle));
            spawn_local(async move {
                let result = Abortable::new(
                    get_game_from_nanoid(requested_game_id.clone()),
                    abort_registration,
                )
                .await;
                let Ok(Ok(game)) = result else {
                    return;
                };
                if requested_game_id != game_id.get_untracked() {
                    return;
                }
                batch(|| {
                    game_state.apply_authoritative_response(&timer, &game);
                    let url_number = move_number.get_untracked();
                    let state_turn = game_state.state().with_untracked(|state| state.turn);
                    if let Some(url_number) =
                        url_number.filter(|turn| *turn < state_turn.saturating_sub(1))
                    {
                        game_state.show_history_turn(url_number);
                        controls_signal.hidden.set(false);
                        tab.set(TabView::History);
                    }
                });
            });
        },
        true,
    );

    Effect::watch(
        game_updater.game_response,
        move |gar, _, _| {
            if let Some(gar) = gar {
                let game_id = game_id.get_untracked();
                if gar.game_id == game_id {
                    let response = (*gar.game).clone();
                    match gar.game_action.clone() {
                        GameReaction::Turn(turn) => {
                            sounds.play_sound(SoundType::Turn);
                            let (pos, reserve_pos, active) =
                                game_state.move_info().with_untracked(|move_info| {
                                    (
                                        move_info.current_position,
                                        move_info.reserve_position,
                                        move_info.active,
                                    )
                                });
                            let history_changed = game_state.state().with_untracked(|state| {
                                state.history.moves.as_slice() != response.history.as_slice()
                            });
                            let board_view = game_state.board_view().get_untracked();
                            let was_at_history_edge =
                                board_view.is_history() && game_state.is_last_turn_untracked();
                            batch(|| {
                                timer.update_from(&response);
                                if response.finished {
                                    game_state.reset_from_response(&response);
                                    if board_view.is_history() {
                                        if was_at_history_edge && history_changed {
                                            sync_play_move_query(game_state, &set_move);
                                        } else {
                                            game_state.board_view().set(board_view);
                                        }
                                    }
                                    return;
                                }

                                game_state.game_control_pending().set(None);
                                game_state.set_game_response(response.clone());
                                if history_changed {
                                    match turn {
                                        Turn::Move(piece, position) => {
                                            game_state.play_turn(piece, position);
                                        }
                                        Turn::Shutout => unreachable!(),
                                    }
                                    if was_at_history_edge {
                                        game_state.view_game();
                                        sync_play_move_query(game_state, &set_move);
                                    }
                                    if game_state.play_premove(
                                        api.0.get_untracked(),
                                        user_color.get_untracked(),
                                    ) {
                                        return;
                                    }
                                    if let Some((piece, piece_type)) = active {
                                        match piece_type {
                                            PieceType::Board => {
                                                if let Some(position) = pos {
                                                    game_state.show_moves(piece, position);
                                                }
                                            }
                                            PieceType::Reserve | PieceType::Inactive => {
                                                if let Some(position) = reserve_pos {
                                                    game_state.show_spawns(piece, position);
                                                }
                                            }
                                            _ => {}
                                        }
                                    }
                                }
                            });
                        }
                        GameReaction::Control(game_control) => {
                            let board_view = game_state.board_view().get_untracked();
                            batch(|| {
                                if response.finished {
                                    game_state.reset_from_response(&response);
                                    if board_view.is_history() {
                                        game_state.board_view().set(board_view);
                                    }
                                    timer.update_from(&response);
                                } else {
                                    match game_control {
                                        GameControl::TakebackAccept(_) => {
                                            timer.update_from(&response);
                                            game_state.reset_from_response(&response);
                                        }
                                        GameControl::TakebackRequest(_)
                                        | GameControl::DrawOffer(_) => {
                                            game_state
                                                .game_control_pending()
                                                .set(Some(game_control));
                                        }
                                        GameControl::DrawAccept(_)
                                        | GameControl::Resign(_)
                                        | GameControl::DrawReject(_)
                                        | GameControl::TakebackReject(_)
                                        | GameControl::Abort(_) => {
                                            game_state.game_control_pending().set(None);
                                        }
                                    }
                                }
                            });
                        }
                        GameReaction::Adjudicated
                        | GameReaction::Berserk
                        | GameReaction::Reopened
                        | GameReaction::Started
                        | GameReaction::TimedOut
                        | GameReaction::Finished => {
                            game_state.apply_authoritative_response(&timer, &response);
                            sync_play_move_query(game_state, &set_move);
                        }
                        GameReaction::Join => {
                            // TODO: Do we want anything here?
                        }
                        _ => {
                            todo!()
                        }
                    }
                }
            }
        },
        false,
    );

    let on_history_key = Callback::new(move |action: HistoryNavigation| {
        if action == HistoryNavigation::Previous {
            if tab.get_untracked() != TabView::Chat {
                tab.set(TabView::History);
            }
            controls_signal.hidden.set(false);
        }
        scroll_move_into_view();
    });
    use_play_history_keyboard_navigation(game_state, set_move, on_history_key);

    view! {
        <div class=page_class style=page_height_style>
            <div
                class=move || format!("h-full {}", parent_container_style())
                style=parent_container_background
            >
                <Show
                    when=move || phone.get()
                    fallback=move || {
                        view! {
                            <Show
                                when=vertical
                                fallback=move || {
                                    view! {
                                        <HorizontalLayout
                                            show_board
                                            player_color
                                            user_is_player
                                            game_id
                                            white_and_black_ids
                                            interaction=hiveground_interaction
                                            tab
                                            history_board
                                        />
                                    }
                                }
                            >
                                <VerticalLayout
                                    show_board
                                    player_color
                                    user_is_player
                                    game_id
                                    white_and_black_ids
                                    interaction=hiveground_interaction
                                    history_board
                                />

                            </Show>
                        }
                    }
                >
                    <PlayBoard
                        player_color
                        user_is_player
                        interaction=hiveground_interaction
                        history_board
                    >
                        <BoardOrUnstarted
                            show_board
                            user_is_player
                            game_id
                            white_and_black_ids
                            interaction=hiveground_interaction
                            history_board
                            deadline_elsewhere=true
                        />
                    </PlayBoard>
                </Show>
            </div>
        </div>
    }
}

#[component]
fn BoardOrUnstarted(
    show_board: Signal<bool>,
    #[prop(optional)] grid_extends_right: bool,
    #[prop(optional)] deadline_elsewhere: bool,
    user_is_player: Signal<bool>,
    white_and_black_ids: Signal<(Option<Uuid>, Option<Uuid>)>,
    game_id: Memo<GameId>,
    interaction: HivegroundInteraction,
    history_board: Memo<HiveBoard>,
) -> impl IntoView {
    let game_updater = expect_context::<UpdateNotifier>();
    view! {
        <Show
            when=show_board
            fallback=move || {
                view! {
                    <Unstarted
                        user_is_player
                        ready=game_updater.tournament_ready
                        game_id
                        white_and_black_ids
                    />
                }
            }
        >
            <Board interaction history_board grid_extends_right>
                {(!deadline_elsewhere)
                    .then(|| {
                        view! {
                            <ArenaOpeningDeadline class="absolute bottom-2 left-1/2 z-20 w-max rounded-md -translate-x-1/2 max-w-[90%]" />
                        }
                    })}
            </Board>
        </Show>
    }
}

#[component]
fn HorizontalLayout(
    show_board: Signal<bool>,
    player_color: Memo<Color>,
    user_is_player: Signal<bool>,
    white_and_black_ids: Signal<(Option<Uuid>, Option<Uuid>)>,
    game_id: Memo<GameId>,
    interaction: HivegroundInteraction,
    tab: RwSignal<TabView>,
    history_board: Memo<HiveBoard>,
) -> impl IntoView {
    let vertical = false;
    view! {
        <GameInfo extend_tw_classes="relative z-10 col-start-1 row-start-1 col-span-8 self-start overflow-hidden min-w-0 pr-2 pl-4 pt-2 bg-transparent pointer-events-none" />
        <BoardOrUnstarted
            show_board
            grid_extends_right=true
            user_is_player
            game_id
            white_and_black_ids
            interaction
            history_board
        />
        <div class="grid grid-cols-2 col-span-2 col-start-9 row-span-full row-start-1 gap-2 p-1 grid-rows-[minmax(min-content,1fr)_repeat(4,minmax(0,1fr))_minmax(min-content,1fr)]">
            <DisplayTimer placement=Placement::Top vertical />
            <SideboardTabs player_color tab interaction history_board />
            <DisplayTimer placement=Placement::Bottom vertical />
        </div>
    }
}

#[component]
fn VerticalLayout(
    show_board: Signal<bool>,
    player_color: Memo<Color>,
    user_is_player: Signal<bool>,
    white_and_black_ids: Signal<(Option<Uuid>, Option<Uuid>)>,
    game_id: Memo<GameId>,
    interaction: HivegroundInteraction,
    history_board: Memo<HiveBoard>,
) -> impl IntoView {
    let game_state = expect_context::<GameStateStore>();
    let controls_signal = expect_context::<ControlsSignal>();
    let vertical = true;
    let top_color = Signal::derive(move || player_color().opposite_color());
    let is_finished = game_state.is_finished();
    let show_controls = Signal::derive(move || !controls_signal.hidden.get() || is_finished.get());
    let top_reserve_row_class = move || {
        let size_class = if user_is_player() {
            "h-12 max-h-12"
        } else {
            "h-16 max-h-16"
        };
        format!("flex col-start-1 row-start-1 justify-between ml-1 min-w-0 {size_class}")
    };
    let bottom_reserve_row_class = move || {
        let size_class = if user_is_player() {
            "h-20 max-h-20"
        } else {
            "h-16 max-h-16"
        };
        format!("flex col-start-1 row-start-2 justify-between ml-1 min-w-0 {size_class}")
    };
    view! {
        <div class="flex flex-col h-full min-h-0 grow">
            <div class="flex flex-col shrink ui-board-reserve">
                <Show when=show_controls>
                    <div class="flex flex-row-reverse justify-between items-start min-w-0 shrink">
                        <div class="flex flex-row-reverse items-center">
                            <AnalysisAndDownload />
                        </div>
                        <Show when=user_is_player>
                            <ControlButtons />
                        </Show>
                    </div>
                </Show>

                <div class="grid grid-cols-[minmax(0,1fr)_4rem] bg-inherit">
                    <div class=top_reserve_row_class>
                        <Reserve
                            alignment=Alignment::SingleRow
                            color=top_color
                            viewbox_str=MOBILE_RESERVE_VIEWBOX
                            interaction
                            history_board
                        />
                    </div>
                    <div class="flex col-start-2 row-start-1 min-h-0">
                        <DisplayTimer vertical=true placement=Placement::Top />
                    </div>
                </div>
                <div class="grid gap-y-0.5 gap-x-1 items-start px-1 min-w-0 grid-cols-[auto_minmax(0,1fr)] bg-inherit ui-board-separator-bottom">
                    <div class="min-w-0">
                        <UserWithRating side=top_color vertical />
                    </div>
                    <GameInfo compact=true />
                </div>

            </div>
            <BoardOrUnstarted
                show_board
                user_is_player
                game_id
                white_and_black_ids
                interaction
                history_board
            />
            <div class="flex flex-col shrink ui-board-reserve">
                <div class="grid grid-cols-[minmax(0,1fr)_4rem] bg-inherit ui-board-separator-top">
                    <div class="flex col-start-1 row-start-1 gap-1 items-center min-w-0 min-h-6">
                        <UserWithRating side=player_color vertical />
                        <ArenaBerserkButton compact=true />
                    </div>
                    <div class=bottom_reserve_row_class>
                        <Reserve
                            alignment=Alignment::SingleRow
                            color=player_color
                            viewbox_str=MOBILE_RESERVE_VIEWBOX
                            interaction
                            history_board
                        />
                    </div>
                    <div class="flex col-start-2 row-span-2 row-start-1 min-h-0">
                        <DisplayTimer vertical=true placement=Placement::Bottom />
                    </div>
                </div>
                <Show when=show_controls>
                    <div class="grid grid-cols-5 gap-1 px-1 pb-1 *:w-full">
                        <HistoryButton action=HistoryNavigation::First />
                        <HistoryButton action=HistoryNavigation::Previous />
                        <HistoryButton action=HistoryNavigation::Next />
                        <HistoryButton action=HistoryNavigation::Last />
                        <AnnotationToggle
                            class="ui-board-nav-button"
                            active_tw_classes="ui-segmented-active"
                        />
                    </div>
                </Show>

            </div>
        </div>
    }
}
