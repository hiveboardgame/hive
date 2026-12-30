use leptos::prelude::*;
use tw_merge::tw_merge;

#[component]
pub fn Skeleton(#[prop(optional, into)] class: String) -> impl IntoView {
    let class = tw_merge!(
        "rounded-md bg-muted animate-pulse motion-reduce:animate-none",
        class
    );
    view! { <div aria-hidden="true" class=class></div> }
}
