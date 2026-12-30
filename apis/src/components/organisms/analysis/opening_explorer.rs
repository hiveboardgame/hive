use crate::{
    common::{
        display_username,
        format_time_control,
        game_result_label,
        game_speed_label,
        PieceType,
    },
    components::atoms::{
        bug_tile::{piece_rim, BugTile},
        rating::{icon_for_speed, Rating},
    },
    functions::opening_explorer::opening_explorer,
    i18n::*,
    providers::{
        analysis::{AnalysisContext, AnalysisPreviewSnapshot},
        game_state::{GameStateStore, GameStateStoreFields},
        ApiRequestsProvider,
    },
    responses::ExplorerResponse,
};
use hive_lib::{hop, Color, GameStatus, GameType, Piece, Position, State};
use leptos::{prelude::*, reactive::effect::batch};
use leptos_icons::*;
use shared_types::{
    Conclusion,
    ExplorerFilters,
    ExplorerMove,
    GameProgress,
    GameSpeed,
    GamesQueryOptions,
};
use std::{collections::HashMap, str::FromStr};

/// Map every legal move from `state` to the canonical hash of the resulting position, together
/// with the move's notation regenerated fresh against the current (correctly-oriented) board.
/// This lets the client translate a server suggestion (keyed by the resulting hash) back into a
/// concrete local move and label, independent of the rotational frame the suggestion's notation
/// was authored in — the server's `piece`/`position` strings are only a display label from
/// whichever orientation the underlying game happened to be recorded in, and are not
/// transformed to match the current board.
fn local_moves(state: &State) -> HashMap<u64, (Piece, Position, String)> {
    let mut map = HashMap::new();
    // A played move appends its position hash and notation at this same index, even when an
    // automatic pass appends another entry afterwards.
    let base_len = state.hashes.len();
    let color = state.turn_color;
    for ((piece, _from), targets) in state.board.moves(color) {
        for target in targets {
            let mut s = state.clone();
            if s.play_turn_from_position(piece, target).is_ok() {
                // Use the move hash, not the auto-pass hash that may follow it.
                if let (Some(&h), Some(label)) =
                    (s.hashes.get(base_len), recorded_move_label(&s, base_len))
                {
                    // Keep the pre-move target for playing on `state`; only the cloned board's
                    // coordinates may have changed when the engine recentered it.
                    map.entry(h).or_insert((piece, target, label));
                }
            }
        }
    }
    let reserve = state.board.reserve(color, state.game_type);
    let spawns: Vec<Position> = state.board.spawnable_positions(color).collect();
    for pieces in reserve.values() {
        if let Some(piece) = pieces.first().and_then(|p| Piece::from_str(p).ok()) {
            for &target in &spawns {
                let mut s = state.clone();
                if s.play_turn_from_position(piece, target).is_ok() {
                    if let (Some(&h), Some(label)) =
                        (s.hashes.get(base_len), recorded_move_label(&s, base_len))
                    {
                        map.entry(h).or_insert((piece, target, label));
                    }
                }
            }
        }
    }
    map
}

/// Render the notation recorded while the move was played. The engine may recenter the board
/// afterwards, so recomputing it from the move's original raw coordinates is not safe.
fn recorded_move_label(state_after_move: &State, move_index: usize) -> Option<String> {
    let (piece_str, pos_str) = state_after_move.history.moves.get(move_index)?;
    if pos_str.is_empty() {
        Some(piece_str.clone())
    } else {
        Some(format!("{piece_str} {pos_str}"))
    }
}

fn pct(part: i64, total: i64) -> f64 {
    if total <= 0 {
        0.0
    } else {
        (part as f64 / total as f64 * 100.0).round()
    }
}

/// The play / preview / reset handlers shared by every suggestion row, plus the (fixed for this
/// position) side-to-move used to compute the mover's score. All `Copy`, so rows capture freely.
#[derive(Clone, Copy)]
struct RowHandlers {
    play: Callback<(Piece, Position)>,
    preview: Callback<(Piece, Position)>,
    reset: Callback<()>,
    white_to_move: bool,
}

/// White/draw/black result bar for an aggregated position.
#[component]
fn ResultBar(white: i64, draws: i64, black: i64, total: i64) -> impl IntoView {
    let w = pct(white, total);
    let d = pct(draws, total);
    let b = pct(black, total);
    view! {
        <div class="flex overflow-hidden w-full h-4 leading-4 text-center bg-white rounded border shadow-inner select-none border-black/20 text-[10px] dark:border-white/20 dark:bg-surface-raised">
            <div
                class="text-black bg-white border-r border-black/15 dark:border-white/15"
                style:width=move || format!("{w}%")
            >
                {move || if w >= 12.0 { format!("{w:.0}%") } else { String::new() }}
            </div>
            <div
                class="text-white border-r border-black/15 bg-stone-500 dark:border-white/15"
                style:width=move || format!("{d}%")
            >
                {move || if d >= 12.0 { format!("{d:.0}%") } else { String::new() }}
            </div>
            <div class="text-white bg-(--hg-share-black)" style:width=move || format!("{b}%")>
                {move || if b >= 12.0 { format!("{b:.0}%") } else { String::new() }}
            </div>
        </div>
    }
}

#[component]
pub fn OpeningExplorer() -> impl IntoView {
    let i18n = use_i18n();
    let analysis = expect_context::<AnalysisContext>();
    let game_state = expect_context::<GameStateStore>();
    let preview_snapshot = analysis.preview;

    let game_type = analysis.store.game_type_untracked();
    let filters = use_context::<SharedExplorerFilters>().map_or_else(
        || RwSignal::new(ExplorerFilters::new(game_type)),
        |shared| shared.0,
    );

    let selected_hash = Signal::derive(move || analysis.store.selected_hash());
    let local_position = Memo::new(move |_| {
        // Filter changes can reuse this map; only a real analysis selection should rebuild it.
        let _selected_node = analysis.store.selected_node_id();
        game_state
            .state()
            .with_untracked(|state| (local_moves(state), state.turn_color == Color::White))
    });

    // `game_hashes` only holds positions a move led to, so the pre-game position can never match.
    let at_pre_game = Memo::new(move |_| {
        let _document = analysis.store.document_generation();
        analysis.store.is_at_start()
            && analysis
                .store
                .start_hop_untracked()
                .is_none_or(|hop| hop::parse(&hop).is_ok_and(|p| p.board.played == 0))
    });
    let resource = Resource::new(
        move || {
            (
                explorer_position_key(selected_hash.get(), at_pre_game.get()),
                filters.get(),
            )
        },
        |(hash, filters)| async move { opening_explorer(hash, filters).await },
    );

    let reset_preview = Callback::new(move |_: ()| {
        analysis.reset_preview(game_state);
    });

    // Preview a suggested move: apply it to the real position and show it on the board/reserve.
    let preview_move = Callback::new(move |(piece, position): (Piece, Position)| {
        let generation = analysis.store.document_generation_untracked();
        let live = preview_snapshot.get_untracked().filter(|snapshot| {
            snapshot.generation == generation
                && snapshot.node_id == analysis.store.selected_node_id_untracked()
        });
        let (snapshot, unsaved) = match live {
            Some(snapshot) => (snapshot, false),
            None => (
                AnalysisPreviewSnapshot {
                    node_id: analysis.store.selected_node_id_untracked(),
                    state: game_state.state().get_untracked(),
                    generation,
                },
                true,
            ),
        };
        let mut previewed = snapshot.state.clone();
        // A row left over from the previous position may not be playable: nothing to preview.
        if previewed.play_turn_from_position(piece, position).is_ok() {
            if unsaved {
                preview_snapshot.set(Some(snapshot));
            }
            batch(move || {
                game_state.state().set(previewed);
                game_state.move_info().update(|move_info| move_info.reset());
            });
        }
    });

    let play_move = use_play_suggestion();

    // "Search this position" URL; hashed from the position, not the tree, so it also works at
    // a HOP root where no move has been played.
    let search_href = move || {
        let hash: u64 = selected_hash.get_untracked()?;
        let expansions = match filters.with_untracked(|f| f.game_type) {
            GameType::Base => Some(false),
            GameType::MLP => Some(true),
            _ => None,
        };
        let opts = GamesQueryOptions {
            position_hash: Some(hash as i64),
            expansions,
            game_progress: GameProgress::Finished,
            ..GamesQueryOptions::default()
        };
        Some(format!("/archive{opts}"))
    };

    let suggestions = move || {
        resource.get().map(|result| match result {
            Err(_) => view! { <div class="p-2">{move || t_string!(i18n, analysis.failed_to_load_opening_data)}</div> }.into_any(),
            Ok(response) => local_position.with(|(local, white_to_move)| {
                let handlers = RowHandlers {
                    play: play_move,
                    preview: preview_move,
                    reset: reset_preview,
                    white_to_move: *white_to_move,
                };
                render_response(response, handlers, local, search_href()).into_any()
            }),
        })
    };

    view! {
        <div class="flex flex-col gap-3 min-h-0 text-sm select-none">
            <div class="text-xs font-semibold text-gray-600 uppercase dark:text-gray-300">
                {move || t_string!(i18n, analysis.opening_explorer)}
            </div>
            <FilterControls filters />
            // Transition (not Suspense) keeps the prior results on screen while a new query loads,
            // so toggling filters doesn't collapse the panel to "Loading…" and jump.
            <div class="min-h-64">
                <Transition fallback=move || {
                    view! { <div class="p-2">{t!(i18n, common.loading)}</div> }
                }>{suggestions}</Transition>
            </div>
        </div>
    }
}

fn use_play_suggestion() -> Callback<(Piece, Position)> {
    let analysis = expect_context::<AnalysisContext>();
    let game_state = expect_context::<GameStateStore>();
    let api = expect_context::<ApiRequestsProvider>().0;
    // Play a suggested move. First undo any active preview so we commit from the real position
    // (the board is showing the previewed state while hovered), then play it the normal way.
    Callback::new(move |(piece, position): (Piece, Position)| {
        analysis.reset_preview(game_state);
        let playable = game_state.state().with_untracked(|state| {
            state
                .clone()
                .play_turn_from_position(piece, position)
                .is_ok()
        });
        if !playable {
            return;
        }
        analysis.explorer_plays.update(|plays| *plays += 1);
        game_state.move_info().update(|move_info| {
            move_info.active = Some((piece, PieceType::Move));
            move_info.target_position = Some(position);
        });
        game_state.move_active(Some(analysis), api.get_untracked());
    })
}

/// The most played continuations as small floating chips, for screens without room for the
/// whole table.
#[component]
pub fn ExplorerChips() -> impl IntoView {
    let analysis = expect_context::<AnalysisContext>();
    let game_state = expect_context::<GameStateStore>();
    let play_move = use_play_suggestion();
    let filters = use_context::<SharedExplorerFilters>().map_or_else(
        || RwSignal::new(ExplorerFilters::new(analysis.store.game_type_untracked())),
        |shared| shared.0,
    );
    let selected_hash = Signal::derive(move || analysis.store.selected_hash());
    let local_position = Memo::new(move |_| {
        let _selected_node = analysis.store.selected_node_id();
        game_state.state().with_untracked(local_moves)
    });
    let at_pre_game = Memo::new(move |_| {
        let _document = analysis.store.document_generation();
        analysis.store.is_at_start()
    });
    // Client only, so the server never renders a board it cannot act on.
    let resource = LocalResource::new(move || {
        let key = explorer_position_key(selected_hash.get(), at_pre_game.get());
        let filters = filters.get();
        async move { opening_explorer(key, filters).await }
    });
    let chips = move || {
        let response = resource.get()?.ok()?;
        Some(local_position.with(|local| {
            response
                .moves
                .iter()
                .filter(|m| m.total > 0)
                .filter_map(|m| {
                    let (piece, position, label) = local.get(&(m.next_hash as u64))?.clone();
                    Some((piece, position, label, m.clone()))
                })
                .take(3)
                .map(|(piece, position, label, m)| {
                    let share = move |count| format!("{:.0}%", pct(count, m.total));
                    view! {
                        <button
                            type="button"
                            class="flex gap-2 items-center py-1 pr-3 pl-2 tabular-nums rounded-full cursor-pointer pointer-events-auto glass type-small"
                            on:click=move |_| play_move.run((piece, position))
                        >
                            <span class=piece_rim(piece)>
                                <BugTile piece />
                            </span>
                            <span class="sr-only">{label}</span>
                            <span class="flex overflow-hidden w-32 text-center rounded-md">
                                <span
                                    class="text-black min-w-8 bg-(--hg-share-white)"
                                    style:flex-grow=m.white_wins.to_string()
                                >
                                    {share(m.white_wins)}
                                </span>
                                <span
                                    class="text-black min-w-8 bg-(--hg-share-draw)"
                                    style:flex-grow=m.draws.to_string()
                                >
                                    {share(m.draws)}
                                </span>
                                <span
                                    class="text-white bg-black min-w-8"
                                    style:flex-grow=m.black_wins.to_string()
                                >
                                    {share(m.black_wins)}
                                </span>
                            </span>
                        </button>
                    }
                })
                .collect_view()
        }))
    };
    // Its own boundary: a reload must not blank the whole page behind the outer Suspense.
    view! { <Transition>{chips}</Transition> }
}

/// Lets several explorer views on one screen follow the same filters.
#[derive(Clone, Copy)]
pub struct SharedExplorerFilters(pub RwSignal<ExplorerFilters>);

fn render_response(
    response: ExplorerResponse,
    handlers: RowHandlers,
    local: &HashMap<u64, (Piece, Position, String)>,
    search_href: Option<String>,
) -> impl IntoView {
    let i18n = use_i18n();
    let header = response.position_total;
    let total = header.total;
    let games_label = move || t_string!(i18n, profile.games_played, count = total).to_string();
    let has_top = !response.top_games.is_empty();
    let has_recent = !response.recent_games.is_empty();
    let rows = response
        .moves
        .into_iter()
        .filter(|m| m.total > 0)
        .map(|m| {
            let local_move = local.get(&(m.next_hash as u64)).cloned();
            move_row(m, local_move, handlers)
        })
        .collect_view();
    let top_games = response
        .top_games
        .into_iter()
        .map(top_game_row)
        .collect_view();
    let recent_games = response
        .recent_games
        .into_iter()
        .map(top_game_row)
        .collect_view();

    let table = if total > 0 {
        view! {
            <table class="w-full text-xs border-collapse table-fixed">
                <thead>
                    <tr class="text-left text-gray-500 dark:text-gray-400">
                        <th class="py-1 px-1 w-1/3 font-normal">
                            {move || t_string!(i18n, analysis.move_label)}
                        </th>
                        <th class="py-1 px-1 w-1/5 font-normal text-right">
                            {move || t_string!(i18n, common.games)}
                        </th>
                        <th class="py-1 px-1 w-1/5 font-normal text-right">
                            {move || t_string!(i18n, common.score)}
                        </th>
                        <th class="py-1 px-1 font-normal">
                            {move || t_string!(i18n, analysis.w_d_b)}
                        </th>
                    </tr>
                </thead>
                <tbody>{rows}</tbody>
            </table>
        }
        .into_any()
    } else {
        view! {
            <div class="py-2 px-2 italic">
                {move || t_string!(i18n, analysis.no_games_for_this_position)}
            </div>
        }
        .into_any()
    };
    let search_link = search_href.map(|href| {
        view! {
            <div class="flex justify-center mt-2">
                <a
                    href=href
                    target="_blank"
                    rel="noopener"
                    class="w-full ui-button ui-button-primary ui-button-sm no-link-style"
                >
                    {move || t_string!(i18n, analysis.search_this_position)}
                </a>
            </div>
        }
    });
    let top_header =
        has_top.then(|| view! {
            <div class="mt-3 mb-1 text-xs font-semibold tracking-wide text-gray-500 uppercase dark:text-gray-400">
                {move || t_string!(i18n, analysis.top_games)}
            </div>
        });
    let recent_header =
        has_recent.then(|| view! {
            <div class="mt-3 mb-1 text-xs font-semibold tracking-wide text-gray-500 uppercase dark:text-gray-400">
                {move || t_string!(i18n, analysis.recent_games)}
            </div>
        });

    view! {
        <div class="flex flex-col gap-1">
            <div class="flex gap-2 items-center py-1 px-2">
                // Fixed width so the bar's remaining space stays constant across game counts.
                <span class="w-24 tabular-nums whitespace-nowrap shrink-0">{games_label}</span>
                <ResultBar
                    white=header.white_wins
                    draws=header.draws
                    black=header.black_wins
                    total=header.total
                />
            </div>
            {table}
            {search_link}
            {top_header}
            <div class="flex flex-col">{top_games}</div>
            {recent_header}
            <div class="flex flex-col">{recent_games}</div>
        </div>
    }
}

/// One entry in the "Top games" list: players + ratings, result and time control, opens the game
/// in a new tab.
fn top_game_row(g: crate::responses::GameResponse) -> impl IntoView {
    let i18n = use_i18n();
    let href = format!("/game/{}", g.game_id.0);
    let white_name = display_username(i18n, g.white_player.deleted, &g.white_player.username);
    let black_name = display_username(i18n, g.black_player.deleted, &g.black_player.username);
    let white_rating = g.white_rating;
    let black_rating = g.black_rating;
    let game_status = g.game_status.clone();
    let result = move || match &game_status {
        GameStatus::Finished(res) => game_result_label(i18n, res),
        _ => String::new(),
    };
    let (conclusion_icon, is_rep) = match g.conclusion {
        Conclusion::Timeout => (Some(icondata_bs::BsHourglassSplit), false),
        Conclusion::Resigned => (Some(icondata_ai::AiFlagOutlined), false),
        Conclusion::Board => (Some(icondata_mdi::MdiHexagonMultiple), false),
        Conclusion::Draw => (Some(icondata_fa::FaHandshakeSimpleSolid), false),
        Conclusion::Repetition => (None, true),
        _ => (None, false),
    };
    let speed_icon = icon_for_speed(g.speed);
    let time_control = g.time_control();
    let time_text = move || format_time_control(i18n, time_control);
    view! {
        <a
            href=href
            target="_blank"
            rel="noopener"
            class="block py-1 px-2 rounded transition-colors no-link-style dark:hover:bg-pillbug-teal/15 hover:bg-blue-light/70"
        >
            <div class="grid gap-y-0.5 gap-x-2 items-center grid-cols-[minmax(0,1fr)_5rem]">
                <span class="min-w-0 truncate">
                    {white_name}
                    {white_rating
                        .map(|rating| {
                            view! {
                                " ("
                                <Rating value=rating />
                                ")"
                            }
                        })} " – " {black_name}
                    {black_rating
                        .map(|rating| {
                            view! {
                                " ("
                                <Rating value=rating />
                                ")"
                            }
                        })}
                </span>
                <span class="flex gap-1 justify-end items-center self-center font-mono shrink-0">
                    {conclusion_icon
                        .map(|icon| view! { <Icon icon attr:class="size-4 shrink-0" /> })}
                    {is_rep.then_some("↺")} {result}
                </span>
                <span class="flex flex-wrap col-span-2 gap-1 items-center min-w-0 text-xs leading-tight text-gray-500 dark:text-gray-400">
                    <Icon icon=speed_icon attr:class="size-4 shrink-0" />
                    <span class="whitespace-nowrap">{time_text}</span>
                    <span class="shrink-0">" · "</span>
                    <span class="shrink-0">{g.created_at.format("%Y-%m-%d").to_string()}</span>
                </span>
            </div>
        </a>
    }
}

fn move_row(
    m: ExplorerMove,
    local_move: Option<(Piece, Position, String)>,
    handlers: RowHandlers,
) -> impl IntoView {
    // Prefer the label regenerated from the local, correctly-oriented board (matches the move
    // that gets played); fall back to the server's representative label — which may have been
    // authored in a different board orientation — only when we can't map the suggestion onto a
    // local move at all.
    let label = local_move
        .as_ref()
        .map(|(_, _, label)| label.clone())
        .unwrap_or_else(|| {
            if m.position.is_empty() {
                m.piece.clone()
            } else {
                format!("{} {}", m.piece, m.position)
            }
        });
    let total = m.total;
    let (white, draws, black) = (m.white_wins, m.draws, m.black_wins);
    let mover_wins = if handlers.white_to_move { white } else { black };
    let score = pct(mover_wins, total); // win share; draws shown separately in the bar
    let icon_piece = local_move
        .as_ref()
        .map(|(piece, _, _)| *piece)
        .or_else(|| Piece::from_str(&m.piece).ok());
    let play_move = local_move.as_ref().map(|(piece, pos, _)| (*piece, *pos));
    view! {
        <tr
            class="border-t transition-colors cursor-pointer border-black/10 dark:border-white/10 dark:hover:bg-pillbug-teal/15 hover:bg-blue-light/70"
            on:click=move |_| {
                if let Some(mv) = play_move {
                    handlers.play.run(mv);
                }
            }
            on:mouseenter=move |_| {
                if let Some(mv) = play_move {
                    handlers.preview.run(mv);
                }
            }
            on:mouseleave=move |_| handlers.reset.run(())
        >
            <td class="overflow-hidden py-1.5 px-1 whitespace-nowrap">
                <div class="flex gap-1 items-center min-w-0">
                    {icon_piece.map(|piece| view! { <BugTile piece /> })}
                    <span class="font-mono truncate">{label}</span>
                </div>
            </td>
            <td class="py-1.5 px-1 tabular-nums text-right">{total.to_string()}</td>
            <td class="py-1.5 px-1 tabular-nums text-right">{format!("{score:.0}%")}</td>
            <td class="py-1.5 px-1">
                <ResultBar white=white draws=draws black=black total=total />
            </td>
        </tr>
    }
}

#[component]
fn FilterControls(filters: RwSignal<ExplorerFilters>) -> impl IntoView {
    let i18n = use_i18n();
    // Speed pill: highlighted when its speed is in the selected set.
    let speed_pill_class = move |speed: GameSpeed| {
        move || {
            if filters.with(|f| f.speeds.contains(&speed)) {
                "ui-choice ui-choice-square ui-choice-active cursor-pointer"
            } else {
                "ui-choice ui-choice-square ui-choice-inactive cursor-pointer"
            }
        }
    };
    // Multi-select toggle: add/remove the speed, keeping at least one selected.
    let toggle_speed = move |speed: GameSpeed| {
        filters.update(|f| {
            if let Some(pos) = f.speeds.iter().position(|v| v == &speed) {
                if f.speeds.len() > 1 {
                    f.speeds.remove(pos);
                }
            } else {
                f.speeds.push(speed);
                f.speeds.sort();
                f.speeds.dedup();
            }
        });
    };
    // Show Untimed only when not restricted to rated games (rated games can't be untimed).
    let show_untimed = Signal::derive(move || filters.with(|f| f.rated != Some(true)));
    let untimed_pill_class = speed_pill_class(GameSpeed::Untimed);

    view! {
        <div class="py-1 space-y-2">
            <div class="grid grid-cols-2 gap-2">
                <div class="space-y-1">
                    <label class="ui-field-label">
                        {move || t_string!(i18n, common.type_label)}
                    </label>
                    <select
                        class="ui-field-select"
                        prop:value=Signal::derive(move || filters.with(|f| f.game_type.to_string()))
                        on:change=move |ev| {
                            let v = event_target_value(&ev);
                            if let Ok(gt) = GameType::from_str(&v) {
                                filters.update(|f| f.game_type = gt);
                            }
                        }
                    >
                        <option value="Base">{move || t_string!(i18n, common.base)}</option>
                        <option value="Base+MLP">
                            {move || t_string!(i18n, analysis.base_mlp)}
                        </option>
                    </select>
                </div>
                <div class="space-y-1">
                    <label class="ui-field-label">{t!(i18n, game.rated)}</label>
                    <select
                        class="ui-field-select"
                        prop:value=Signal::derive(move || match filters.with(|f| f.rated) {
                            Some(true) => "rated".to_string(),
                            Some(false) => "casual".to_string(),
                            None => "any".to_string(),
                        })
                        on:change=move |ev| {
                            let v = event_target_value(&ev);
                            filters
                                .update(|f| {
                                    f.rated = match v.as_str() {
                                        "rated" => Some(true),
                                        "casual" => Some(false),
                                        _ => None,
                                    };
                                    if f.rated == Some(true) {
                                        f.speeds.retain(|s| *s != GameSpeed::Untimed);
                                        if f.speeds.is_empty() {
                                            f.speeds = GameSpeed::all_rated_games();
                                        }
                                    }
                                });
                        }
                    >
                        <option value="rated">{t!(i18n, game.rated)}</option>
                        <option value="any">{t!(i18n, common.any)}</option>
                        <option value="casual">{t!(i18n, game.casual)}</option>
                    </select>
                </div>
            </div>
            <div class="flex flex-wrap gap-2">
                {[
                    GameSpeed::Bullet,
                    GameSpeed::Blitz,
                    GameSpeed::Rapid,
                    GameSpeed::Classic,
                    GameSpeed::Correspondence,
                ]
                    .into_iter()
                    .map(|speed| {
                        let icon = icon_for_speed(speed);
                        view! {
                            <label
                                class=speed_pill_class(speed)
                                title=move || game_speed_label(i18n, speed)
                            >
                                <input
                                    type="checkbox"
                                    class="sr-only"
                                    prop:checked=move || filters.with(|f| f.speeds.contains(&speed))
                                    on:change=move |_| toggle_speed(speed)
                                />
                                <Icon icon attr:class="size-5" />
                                <span class="sr-only">{move || game_speed_label(i18n, speed)}</span>
                            </label>
                        }
                    })
                    .collect_view()} // Always rendered (slot kept) and hidden via Tailwind when
                // rated-only, so the pill grid doesn't reflow when the Rated filter changes.
                <label
                    class=move || {
                        let base = untimed_pill_class();
                        if show_untimed.get() {
                            base.to_string()
                        } else {
                            format!("{base} invisible pointer-events-none")
                        }
                    }
                    title=move || t_string!(i18n, game.speeds.untimed)
                >
                    <input
                        type="checkbox"
                        class="sr-only"
                        prop:checked=move || {
                            filters.with(|f| f.speeds.contains(&GameSpeed::Untimed))
                        }
                        on:change=move |_| toggle_speed(GameSpeed::Untimed)
                    />
                    <Icon icon=icon_for_speed(GameSpeed::Untimed) attr:class="size-5" />
                    <span class="sr-only">{t!(i18n, game.speeds.untimed)}</span>
                </label>
            </div>
        </div>
    }
}

/// `None` asks for the opening roots. An explicit `Option`, not a 0 sentinel: the empty board
/// with Black to move canonically hashes to literally 0.
fn explorer_position_key(selected: Option<u64>, at_pre_game: bool) -> Option<i64> {
    if at_pre_game {
        return None;
    }
    selected.map(|hash| hash as i64)
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Move labels use recorded notation, independent of the board's later state.
    #[test]
    fn the_label_is_the_notation_history_recorded() {
        let mut board = hive_lib::Board::new();
        for (q, piece) in [(14, "wQ"), (15, "wA1"), (16, "bQ"), (17, "bA1")] {
            board.insert(
                Position::new(q, 16),
                piece.parse().expect("test piece"),
                true,
            );
        }
        let mut state =
            State::new_from_position(board, GameType::MLP, Color::White).expect("test position");
        let move_index = state.history.moves.len();
        let piece = "wG1".parse().expect("test piece");

        state
            .play_turn_from_position(piece, Position::new(14, 15))
            .expect("a plain spawn beside White's own queen");

        let (recorded_piece, recorded_position) = state
            .history
            .moves
            .get(move_index)
            .expect("the move was recorded");
        assert_eq!(
            recorded_move_label(&state, move_index),
            Some(format!("{recorded_piece} {recorded_position}"))
        );
    }

    #[test]
    fn black_to_move_empty_root_is_not_the_opening_sentinel() {
        let empty_black = hive_lib::hop::to_hash(",b").expect("hashable") as u64;
        assert_eq!(empty_black, 0, "precondition: the collision is real");
        assert_ne!(
            explorer_position_key(Some(empty_black), false),
            explorer_position_key(None, false),
            "a real position hash must be distinguishable from the sentinel",
        );
    }

    #[test]
    fn a_pasted_empty_board_asks_for_the_opening_roots() {
        let pasted = hive_lib::hop::to_hash(",w").expect("hashable") as u64;
        assert_eq!(explorer_position_key(Some(pasted), true), None);
        assert_eq!(
            explorer_position_key(Some(pasted), false),
            Some(pasted as i64)
        );
    }
}
