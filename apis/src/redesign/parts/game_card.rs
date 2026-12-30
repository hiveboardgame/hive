use leptos::prelude::*;
use tw_merge::tw_merge;

#[component]
pub fn GameCard(
    href: String,
    #[prop(optional, into)] class: String,
    #[prop(into)] header: ViewFn,
    #[prop(into)] footer: ViewFn,
    children: Children,
) -> impl IntoView {
    let class = tw_merge!(
        "no-link-style relative block aspect-square overflow-hidden rounded-md border border-border bg-board outline-none focus-visible:ring-2 focus-visible:ring-ring",
        class
    );
    view! {
        <a href=href class=class>
            <div class="absolute inset-0 pointer-events-none">{children()}</div>
            <div class="flex absolute inset-x-2 top-2 gap-2 justify-between items-start">
                {header.run()}
            </div>
            <div class="flex absolute inset-x-2 bottom-2 gap-1 items-center">{footer.run()}</div>
        </a>
    }
}
