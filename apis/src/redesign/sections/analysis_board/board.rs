use super::{menu::AnalysisMenu, rail::MoveRail};
use crate::{
    components::organisms::{
        analysis::{ExplorerChips, History, OpeningExplorer, SharedExplorerFilters, VariationList},
        board::{Board, BoardRecenter},
        reserve::{Alignment, Reserve},
    },
    hiveground::HivegroundInteraction,
    hooks::history_nav::{
        can_navigate_analysis_history,
        navigate_analysis_history,
        AnalysisHistoryNavigation,
    },
    i18n::*,
    providers::{analysis::AnalysisContext, game_state::GameStateStore},
    redesign::{
        primitives::{
            float_button::{FloatButton, FLOAT_BUTTON_CLASS},
            sheet::Sheet,
        },
        sections::board_settings::RememberedSettings,
    },
};
use hive_lib::{Board as HiveBoard, Color};
use leptos::prelude::*;
use leptos_icons::Icon;
use shared_types::ExplorerFilters;

#[component]
pub fn AnalysisBoard(
    bottom_color: RwSignal<Color>,
    interaction: HivegroundInteraction,
    history_board: Memo<HiveBoard>,
) -> impl IntoView {
    let i18n = use_i18n();
    let recenter = expect_context::<BoardRecenter>().0;
    let analysis = expect_context::<AnalysisContext>();
    provide_context(RememberedSettings::default());
    provide_context(SharedExplorerFilters(RwSignal::new(ExplorerFilters::new(
        analysis.store.game_type_untracked(),
    ))));
    let flipped = RwSignal::new(false);
    let show_nav = RwSignal::new(true);
    let show_rail = RwSignal::new(true);
    let show_lines = RwSignal::new(false);
    let show_explorer = RwSignal::new(false);
    let explorer_table = RwSignal::new(false);
    let show_list = RwSignal::new(false);
    let menu_open = RwSignal::new(false);
    let bottom = Signal::derive(move || {
        if flipped.get() {
            bottom_color.get().opposite_color()
        } else {
            bottom_color.get()
        }
    });
    let top = Signal::derive(move || bottom.get().opposite_color());
    view! {
        <div class="overflow-hidden relative w-full hg-board-screen font-body text-foreground h-[100dvh] standalone:h-[var(--app-height)]">
            <div class="flex absolute inset-0 flex-col">
                <Board interaction history_board />
            </div>

            <div class="flex absolute inset-x-2 z-20 flex-col pointer-events-none top-[calc(0.5rem+env(safe-area-inset-top))]">
                <div class="pointer-events-auto">
                    <Panel color=top interaction history_board />
                </div>
                <Show when=move || show_lines.get()>
                    <VariationList extend_tw_classes="mt-2 ml-auto pointer-events-auto" />
                </Show>
            </div>

            // Ends above the explorer's chips while those are up.
            <div
                class="absolute left-2 z-20 pointer-events-none top-[calc(4.75rem+env(safe-area-inset-top))]"
                style:bottom=move || {
                    let clear = if show_explorer.get() { "17rem" } else { "7.75rem" };
                    format!("calc({clear} + env(safe-area-inset-bottom))")
                }
            >
                <div class="flex flex-col gap-2 h-full">
                    // The screen has no header or bottom bar to leave it by.
                    <a
                        href="/"
                        class=format!("{FLOAT_BUTTON_CLASS} no-link-style pointer-events-auto")
                        aria-label=move || t_string!(i18n, redesign.board.back)
                    >
                        <Icon icon=icondata_lu::LuChevronLeft attr:class="size-6" />
                    </a>
                    <div class="flex-1 min-h-0">
                        <MoveRail open=show_rail />
                    </div>
                </div>
            </div>

            <div class="flex absolute inset-x-2 z-20 flex-col gap-2 pointer-events-none bottom-[calc(0.375rem+env(safe-area-inset-bottom))]">
                <div class="flex justify-between items-end">
                    <div class="flex flex-col gap-1 items-start pl-12">
                        <Show when=move || show_explorer.get()>
                            <ExplorerChips />
                            <button
                                type="button"
                                class="py-1 px-3 rounded-full cursor-pointer pointer-events-auto glass type-micro"
                                on:click=move |_| explorer_table.set(true)
                            >
                                {move || t_string!(i18n, redesign.analysis.all_moves)}
                            </button>
                        </Show>
                    </div>
                    <div class="flex flex-col gap-2 pointer-events-auto">
                        <FloatButton
                            label=move || t_string!(i18n, redesign.board.more)
                            expanded=Signal::derive(move || menu_open.get())
                            on_press=move |()| menu_open.update(|open| *open = !*open)
                        >
                            <Icon icon=icondata_lu::LuEllipsisVertical attr:class="size-6" />
                        </FloatButton>
                        <FloatButton
                            label=move || t_string!(i18n, redesign.board.recenter)
                            on_press=move |()| recenter.notify()
                        >
                            <Icon icon=icondata_lu::LuLocateFixed attr:class="size-6" />
                        </FloatButton>
                    </div>
                </div>
                <Show when=move || show_nav.get()>
                    <div class="flex gap-2 justify-end *:pointer-events-auto">
                        <Step action=AnalysisHistoryNavigation::First />
                        <Step action=AnalysisHistoryNavigation::Previous />
                        <Step action=AnalysisHistoryNavigation::Next />
                        <Step action=AnalysisHistoryNavigation::Last />
                    </div>
                </Show>
                <div class="pointer-events-auto">
                    <Panel color=bottom interaction history_board />
                </div>
            </div>

            <AnalysisMenu open=menu_open flipped show_nav show_lines show_explorer show_list />
            <Sheet
                open=show_list
                title=move || t_string!(i18n, redesign.analysis.move_list)
                close_label=move || t_string!(i18n, common.close)
            >
                <Show when=move || show_list.get()>
                    <div data-keeps-board-selection class="hg-skin h-[60dvh] [&>*]:!bg-transparent">
                        <History interaction history_board mobile=true />
                    </div>
                </Show>
            </Sheet>
            <Sheet
                open=explorer_table
                title=move || t_string!(i18n, redesign.analysis.explorer)
                close_label=move || t_string!(i18n, common.close)
            >
                <Show when=move || explorer_table.get()>
                    <div
                        data-keeps-board-selection
                        class="overflow-y-auto hg-skin max-h-[60dvh] [&>div>div:first-child]:hidden"
                    >
                        <OpeningExplorer />
                    </div>
                </Show>
            </Sheet>
        </div>
    }
}

#[component]
fn Panel(
    color: Signal<Color>,
    interaction: HivegroundInteraction,
    history_board: Memo<HiveBoard>,
) -> impl IntoView {
    view! {
        <div class="flex justify-center p-0.5 rounded-xl h-[4.5rem] glass">
            <Reserve alignment=Alignment::FixedRow color interaction history_board />
        </div>
    }
}

#[component]
fn Step(action: AnalysisHistoryNavigation) -> impl IntoView {
    let i18n = use_i18n();
    let analysis = expect_context::<AnalysisContext>();
    let game_state = expect_context::<GameStateStore>();
    let icon = match action {
        AnalysisHistoryNavigation::First => icondata_lu::LuChevronFirst,
        AnalysisHistoryNavigation::Previous => icondata_lu::LuChevronLeft,
        AnalysisHistoryNavigation::Next => icondata_lu::LuChevronRight,
        AnalysisHistoryNavigation::Last => icondata_lu::LuChevronLast,
    };
    let label = move || match action {
        AnalysisHistoryNavigation::First => t_string!(i18n, game.history_navigation.first),
        AnalysisHistoryNavigation::Previous => t_string!(i18n, game.history_navigation.previous),
        AnalysisHistoryNavigation::Next => t_string!(i18n, game.history_navigation.next),
        AnalysisHistoryNavigation::Last => t_string!(i18n, game.history_navigation.last),
    };
    view! {
        <FloatButton
            label
            class="rounded-[10px]"
            disabled=Signal::derive(move || !can_navigate_analysis_history(analysis.store, action))
            on_pointerdown=analysis.hold_reserve_sync
            on_press=move |()| {
                navigate_analysis_history(action, analysis, game_state);
            }
        >
            <Icon icon attr:class="size-6" />
        </FloatButton>
    }
}
