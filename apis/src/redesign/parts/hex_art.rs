use leptos::prelude::*;

/// Faded pieces in a card's top right corner, behind its text.
#[component]
pub fn HexArt() -> impl IntoView {
    view! {
        <span class="flex absolute top-1 right-1 opacity-20 pointer-events-none" aria-hidden="true">
            <img src="/assets/tiles/flat/Queen.svg" alt="" class="size-14" />
            <img src="/assets/tiles/flat/Ant.svg" alt="" class="mt-7 -ml-3 size-14" />
        </span>
    }
}
