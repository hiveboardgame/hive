use crate::{components::atoms::rating::RatingValue, redesign::parts::player_label::PlayerLabel};
use leptos::prelude::*;
use tw_merge::tw_merge;

#[component]
pub fn ChallengeRow(
    #[prop(into)] name: String,
    #[prop(into)] rating: RatingValue,
    #[prop(optional)] bot: bool,
    #[prop(into)] aria_label: String,
    #[prop(optional)] own: bool,
    #[prop(into)] note: MaybeProp<String>,
    #[prop(into)] marker: ViewFn,
    #[prop(into)] on_press: Callback<()>,
    children: Children,
) -> impl IntoView {
    let class = tw_merge!(
        "relative flex w-full items-center justify-between gap-2 rounded-md border bg-card p-2",
        if own { "border-ring" } else { "border-border" }
    );
    view! {
        <div class=class>
            <button
                type="button"
                class="absolute inset-0 rounded-md transition-colors cursor-pointer outline-none focus-visible:ring-2 touch-manipulation hover:bg-background-hover focus-visible:ring-ring"
                aria-label=aria_label
                on:click=move |_| on_press.run(())
            ></button>
            <span class="relative min-w-0 pointer-events-none">
                <PlayerLabel name rating bot note marker wrap=true />
            </span>
            <span class="flex relative gap-1 items-center shrink-0">{children()}</span>
        </div>
    }
}
