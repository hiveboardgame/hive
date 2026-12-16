use crate::{
    components::organisms::{
        analysis::{AnalysisHistoryControls, History, OpeningExplorer},
        reserve::{Alignment, Reserve, COMPACT_DOUBLE_ROW_RESERVE_VIEWBOX},
    },
    hiveground::HivegroundInteraction,
    i18n::*,
};
use hive_lib::{Board, Color};
use leptos::prelude::*;

#[derive(Clone, Copy, PartialEq)]
enum AnalysisTab {
    History,
    Explorer,
}

#[component]
fn AnalysisTabList(tab: RwSignal<AnalysisTab>) -> impl IntoView {
    let i18n = use_i18n();
    let trigger_class = move |name: AnalysisTab| {
        move || {
            format!(
                "ui-board-tab-trigger cursor-pointer {}",
                if tab() == name {
                    "ui-segmented-active hover:bg-button-dawn dark:hover:bg-button-twilight"
                } else {
                    "hover:bg-blue-light/70 dark:hover:bg-pillbug-teal/15"
                },
            )
        }
    };

    view! {
        <div class="sticky top-0 z-10 ui-board-tab-list">
            <button
                type="button"
                class=trigger_class(AnalysisTab::History)
                aria-pressed=move || (tab() == AnalysisTab::History).to_string()
                on:click=move |_| tab.set(AnalysisTab::History)
            >
                {move || t_string!(i18n, common.history)}
            </button>
            <button
                type="button"
                class=trigger_class(AnalysisTab::Explorer)
                aria-pressed=move || (tab() == AnalysisTab::Explorer).to_string()
                on:click=move |_| tab.set(AnalysisTab::Explorer)
            >
                {move || t_string!(i18n, analysis.explorer)}
            </button>
        </div>
    }
}

#[component]
pub fn AnalysisSidebar(
    interaction: HivegroundInteraction,
    history_board: Memo<Board>,
) -> impl IntoView {
    let tab = RwSignal::new(AnalysisTab::History);
    let reserve_class =
        "flex flex-col py-1 px-2 rounded border border-black/5 bg-odd-light/70 dark:border-white/10 dark:bg-surface-muted";
    view! {
        <div class="flex relative flex-col flex-1 min-h-0 select-none ui-board-side-panel">
            <AnalysisTabList tab />
            <div class="overflow-y-auto flex-grow p-3 min-h-0">
                <Show when=move || tab() == AnalysisTab::History>
                    <History interaction history_board />
                </Show>
                <Show when=move || tab() == AnalysisTab::Explorer>
                    <div class="flex flex-col gap-3 min-h-0">
                        <AnalysisHistoryControls />
                        <div class=reserve_class>
                            <Reserve
                                alignment=Alignment::DoubleRow
                                color=Color::Black
                                viewbox_str=COMPACT_DOUBLE_ROW_RESERVE_VIEWBOX
                                interaction
                                history_board
                            />
                            <Reserve
                                alignment=Alignment::DoubleRow
                                color=Color::White
                                viewbox_str=COMPACT_DOUBLE_ROW_RESERVE_VIEWBOX
                                interaction
                                history_board
                            />
                        </div>
                        <OpeningExplorer />
                    </div>
                </Show>
            </div>
        </div>
    }
}

#[component]
pub fn AnalysisMobileHistoryControls() -> impl IntoView {
    view! { <AnalysisHistoryControls compact=true /> }
}

#[component]
pub fn AnalysisMobileTabs(
    interaction: HivegroundInteraction,
    history_board: Memo<Board>,
) -> impl IntoView {
    let tab = RwSignal::new(AnalysisTab::History);

    view! {
        <div class="flex flex-col min-h-0 select-none h-[calc(100svh-2.5rem)] shrink-0 ui-board-side-panel">
            <AnalysisTabList tab />
            <div class="flex overflow-y-auto flex-col flex-grow p-3 min-h-0">
                <Show when=move || tab() == AnalysisTab::History>
                    <History mobile=true interaction history_board />
                </Show>
                <Show when=move || tab() == AnalysisTab::Explorer>
                    <OpeningExplorer />
                </Show>
            </div>
        </div>
    }
}
