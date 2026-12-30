use crate::{i18n::*, providers::tutorial::TutorialProgress};
use icondata_core::Icon as IconRef;
use leptos::prelude::*;
use leptos_icons::Icon;

const CARD: &str = "flex items-center gap-4 rounded-md border border-border bg-card p-4 shadow-md";

#[component]
pub fn LearnCards() -> impl IntoView {
    let i18n = use_i18n();
    let progress = TutorialProgress::synced();
    let done = move || progress.completed_count();
    let width = move || format!("width: {}%", done() * 100 / progress.total().max(1));
    let link = format!("{CARD} no-link-style text-foreground hover:bg-muted");
    view! {
        <a href="/analysis" class=link.clone()>
            {card_icon(icondata_lu::LuMicroscope)}
            <div class="flex flex-col gap-1 min-w-0">
                <h2 class="type-title text-heading">
                    {move || t_string!(i18n, redesign.learn.analysis)}
                </h2>
                <p class="text-xs">{move || t_string!(i18n, redesign.learn.analysis_hint)}</p>
            </div>
        </a>
        <a href="/tutorial" class=link>
            {card_icon(icondata_lu::LuBookOpenText)}
            <div class="flex flex-col gap-1 min-w-0 grow">
                <h2 class="type-title text-heading">
                    {move || t_string!(i18n, redesign.learn.tutorial)}
                </h2>
                <p class="text-xs">{move || t_string!(i18n, redesign.learn.tutorial_hint)}</p>
                <div class="flex gap-2 items-center">
                    <div class="overflow-hidden h-1.5 rounded-full grow bg-muted">
                        <div class="h-full rounded-full bg-primary" style=width></div>
                    </div>
                    <span class="type-caption text-muted-foreground">
                        {move || format!("{}/{}", done(), progress.total())}
                    </span>
                </div>
            </div>
        </a>
        <div class=format!(
            "{CARD} opacity-60",
        )>
            {card_icon(icondata_lu::LuPuzzle)} <div class="flex flex-col gap-1 min-w-0">
                <h2 class="type-title text-heading">
                    {move || t_string!(i18n, redesign.learn.puzzles)}
                </h2>
                <p class="text-xs">{move || t_string!(i18n, redesign.learn.soon)}</p>
            </div>
        </div>
    }
}

fn card_icon(icon: IconRef) -> impl IntoView {
    view! { <Icon icon attr:class="size-8 shrink-0 text-primary" /> }
}
