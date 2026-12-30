use crate::{
    components::{
        atoms::bug_tile::{piece_rim, BugTile},
        organisms::analysis::DeleteBranchButton,
    },
    i18n::*,
    providers::{
        analysis::{AnalysisContext, AnalysisStore, NodeId, VisibleRow},
        game_state::GameStateStore,
    },
    redesign::primitives::{
        float_button::{FloatButton, FLOAT_BUTTON_CLASS},
        toast::Toast,
    },
};
use hive_lib::Piece;
use leptos::{
    html,
    leptos_dom::helpers::{request_animation_frame, set_timeout_with_handle, TimeoutHandle},
    prelude::*,
};
use leptos_icons::Icon;
use std::{
    collections::{HashMap, HashSet},
    str::FromStr,
    time::Duration,
};

/// A move's width and the gap to the next column, in pixels.
const COLUMN_PITCH: usize = 40;

const NOTICE_TIME: Duration = Duration::from_secs(3);

/// Where a move sits in the rail: a row per move, a column per line of play.
#[derive(Clone, PartialEq)]
struct Placed {
    row: VisibleRow,
    line: usize,
    column: usize,
    /// How many columns left of this one the move it follows sits.
    from: Option<usize>,
}

fn place(rows: Vec<VisibleRow>, store: AnalysisStore) -> Vec<Placed> {
    let turn = |id| store.node_value_untracked(id).map_or(0, |value| value.turn);
    let first = rows.iter().map(|row| turn(row.node_id)).min().unwrap_or(0);
    let line = |id| turn(id) - first + 1;
    let shown: HashSet<NodeId> = rows.iter().map(|row| row.node_id).collect();
    let mut branches: HashMap<NodeId, Vec<NodeId>> = HashMap::new();
    let mut starts = Vec::new();
    for row in &rows {
        let id = row.node_id;
        match store.links_untracked(id).0.filter(|id| shown.contains(id)) {
            Some(parent) if store.links_untracked(parent).1 != Some(id) => {
                branches.entry(parent).or_default().push(id);
            }
            Some(_) => {}
            None => starts.push(id),
        }
    }
    starts.reverse();
    let mut columns = HashMap::new();
    let mut taken = HashSet::new();
    // A line takes its column, then its branches do, from the latest back to the earliest, so
    // that no connector has to cross a line that leaves later.
    while let Some(start) = starts.pop() {
        let run: Vec<NodeId> = std::iter::successors(Some(start), |id| {
            store
                .links_untracked(*id)
                .1
                .filter(|next| shown.contains(next))
        })
        .collect();
        let mut column = store
            .links_untracked(start)
            .0
            .and_then(|parent| columns.get(&parent))
            .map_or(1, |column| column + 1);
        while run.iter().any(|id| taken.contains(&(line(*id), column))) {
            column += 1;
        }
        for id in run {
            taken.insert((line(id), column));
            columns.insert(id, column);
            // Pushed earliest first, so that the latest is placed first.
            if let Some(leaving) = branches.get(&id) {
                starts.extend(leaving.iter().rev());
            }
        }
    }
    rows.into_iter()
        .map(|row| {
            let id = row.node_id;
            let column: usize = columns.get(&id).copied().unwrap_or(1);
            let from = store
                .links_untracked(id)
                .0
                .and_then(|parent| columns.get(&parent))
                .map(|parent| column.saturating_sub(*parent));
            Placed {
                line: line(id),
                row,
                column,
                from,
            }
        })
        .collect()
}

#[component]
pub fn MoveRail(open: RwSignal<bool>) -> impl IntoView {
    let i18n = use_i18n();
    let analysis = expect_context::<AnalysisContext>();
    let game_state = expect_context::<GameStateStore>();
    let store = analysis.store;
    let all_rows = Memo::new(move |_| store.all_rows());
    let current_line = Memo::new(move |_| store.current_line());
    // Closed, only the main line and the branch in view stay.
    let rows = Memo::new(move |_| {
        let mut rows = all_rows.get();
        if !open.get() {
            current_line.with(|line| {
                rows.retain(|row| row.indent == 0 || line.contains(&row.node_id));
            });
        }
        rows
    });
    let placed = Memo::new(move |_| place(rows.get(), store));
    let list = NodeRef::<html::Div>::new();
    Effect::new(move |_| {
        store.selected_node_id();
        open.track();
        request_animation_frame(move || {
            let Some(list) = list.try_get_untracked().flatten() else {
                return;
            };
            if let Ok(Some(selected)) = list.query_selector("[aria-current=true]") {
                let view = list.get_bounding_client_rect();
                let row = selected.get_bounding_client_rect();
                let overshoot = if row.top() < view.top() {
                    row.top() - view.top()
                } else {
                    (row.bottom() - view.bottom()).max(0.0)
                };
                list.set_scroll_top(list.scroll_top() + overshoot.round() as i32);
                let sideways = if row.left() < view.left() {
                    row.left() - view.left()
                } else {
                    (row.right() - view.right()).max(0.0)
                };
                list.set_scroll_left(list.scroll_left() + sideways.round() as i32);
            }
        });
    });
    view! {
        <div class="flex flex-col gap-2 items-start h-full">
            <Show when=move || {
                all_rows
                    .with(|rows| {
                        current_line
                            .with(|line| {
                                rows.iter()
                                    .any(|row| row.indent != 0 && !line.contains(&row.node_id))
                            })
                    })
            }>
                <div class="pointer-events-auto">
                    <FloatButton
                        label=move || {
                            if open.get() {
                                t_string!(i18n, redesign.analysis.collapse)
                            } else {
                                t_string!(i18n, redesign.analysis.expand)
                            }
                        }
                        on_press=move |()| open.update(|open| *open = !*open)
                    >
                        {move || {
                            let icon = if open.get() {
                                icondata_lu::LuChevronsLeft
                            } else {
                                icondata_lu::LuChevronsRight
                            };
                            view! { <Icon icon attr:class="size-5" /> }
                        }}
                    </FloatButton>
                </div>
            </Show>
            <Show when=move || rows.with(|rows| !rows.is_empty())>
                <div
                    node_ref=list
                    class="grid overflow-auto flex-1 gap-x-1 gap-y-3 content-start p-1 min-h-0 rounded-3xl pointer-events-auto auto-rows-[36px] glass max-w-[60vw] [scrollbar-width:none]"
                >
                    <For
                        each=move || placed.get()
                        key=|placed| (placed.row.node_id, placed.line, placed.column, placed.from)
                        children=move |Placed { row, line, column, from }| {
                            let value = store.node_value_untracked(row.node_id);
                            let piece = value
                                .as_ref()
                                .and_then(|value| Piece::from_str(&value.piece).ok());
                            let title = value
                                .as_ref()
                                .map(|value| {
                                    let prefix = if store.is_hop_rooted_untracked() {
                                        "+"
                                    } else {
                                        ""
                                    };
                                    format!(
                                        "{prefix}{}. {} {}",
                                        value.turn,
                                        value.piece,
                                        value.position,
                                    )
                                });
                            view! {
                                <div
                                    class="flex relative items-center shrink-0"
                                    class=(
                                        "opacity-40",
                                        move || {
                                            current_line.with(|line| !line.contains(&row.node_id))
                                        },
                                    )
                                    style:grid-row=line.to_string()
                                    style:grid-column=column.to_string()
                                >
                                    {from
                                        .map(|across| {
                                            let width = across * COLUMN_PITCH;
                                            // Straight down, or out from the parent's column and down.
                                            view! {
                                                <span
                                                    class="absolute -top-3 h-3 border-dashed border-muted-foreground"
                                                    class=("border-l", across == 0)
                                                    class=(
                                                        ["border-t", "border-r", "rounded-tr-md"],
                                                        across > 0,
                                                    )
                                                    style:left=format!("{}px", 18_isize - width as isize)
                                                    style:width=format!("{width}px")
                                                ></span>
                                            }
                                        })}
                                    <button
                                        type="button"
                                        class="grid place-items-center rounded-full cursor-pointer size-9 shrink-0 aria-[current=true]:bg-primary/40 [&>svg]:size-7"
                                        aria-current=move || {
                                            (store.selected_node_id() == row.node_id).then_some("true")
                                        }
                                        aria-label=title.clone()
                                        title=title
                                        on:click=move |_| {
                                            analysis.select_node(row.node_id, game_state);
                                            analysis.sync_reserve_from_game_state(game_state);
                                        }
                                    >
                                        {match piece {
                                            Some(piece) => {
                                                view! {
                                                    <span class=format!("{} [&>svg]:size-7", piece_rim(piece))>
                                                        <BugTile piece />
                                                    </span>
                                                }
                                                    .into_any()
                                            }
                                            None => {
                                                view! {
                                                    <span class="rounded-full size-2 bg-muted-foreground"></span>
                                                }
                                                    .into_any()
                                            }
                                        }}
                                    </button>
                                </div>
                            }
                        }
                    />
                </div>
            </Show>
            <div class="mt-auto pointer-events-auto">
                <DeleteBranchButton class=FLOAT_BUTTON_CLASS />
            </div>
            <div class="pointer-events-auto">
                <AddButton />
            </div>
        </div>
    }
}

/// Drawn in the design, but what it adds is still undecided.
#[component]
fn AddButton() -> impl IntoView {
    let i18n = use_i18n();
    let told = RwSignal::new(false);
    let timer = StoredValue::new(None::<TimeoutHandle>);
    let clear = move || {
        timer.update_value(|timer| {
            if let Some(timer) = timer.take() {
                timer.clear();
            }
        });
    };
    on_cleanup(clear);
    view! {
        <FloatButton
            label=move || t_string!(i18n, redesign.analysis.add)
            on_press=move |()| {
                clear();
                told.set(true);
                timer.set_value(set_timeout_with_handle(move || told.set(false), NOTICE_TIME).ok());
            }
        >
            <Icon icon=icondata_lu::LuPlus attr:class="size-5" />
        </FloatButton>
        <Show when=move || told.get()>
            <Toast
                title=move || t_string!(i18n, redesign.analysis.add)
                close_label=move || t_string!(i18n, common.close)
                on_close=move |()| told.set(false)
            >
                {move || t_string!(i18n, redesign.analysis.add_soon)}
            </Toast>
        </Show>
    }
}
