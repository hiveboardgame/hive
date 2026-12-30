use leptos::{html::Div, prelude::*};
use leptos_icons::Icon;
use leptos_use::{
    use_element_size,
    use_scroll_with_options,
    ScrollBehavior,
    UseElementSizeReturn,
    UseScrollOptions,
    UseScrollReturn,
};

const ARROW_CLASS: &str = "absolute top-1/2 z-10 hidden size-8 -translate-y-1/2 cursor-pointer items-center justify-center rounded-full border border-border bg-card text-foreground outline-none hover:bg-muted focus-visible:ring-2 focus-visible:ring-ring disabled:hidden sm:pointer-fine:flex";

#[component]
pub fn Scroller(
    children: Children,
    #[prop(into)] previous_label: TextProp,
    #[prop(into)] next_label: TextProp,
) -> impl IntoView {
    let track = NodeRef::<Div>::new();
    let UseScrollReturn { x, set_x, .. } = use_scroll_with_options(
        track,
        UseScrollOptions::default().behavior(ScrollBehavior::Smooth),
    );
    let scroll_back = set_x.clone();
    let content = NodeRef::<Div>::new();
    let UseElementSizeReturn { width, .. } = use_element_size(track);
    let UseElementSizeReturn {
        width: content_width,
        ..
    } = use_element_size(content);
    let at_start = move || x.get() <= 1.0;
    let at_end = move || x.get() + width.get() >= content_width.get() - 2.0;
    view! {
        <div class="relative">
            <div
                node_ref=track
                class="overflow-x-auto overscroll-x-contain p-0.5 -m-0.5 snap-x snap-mandatory [scrollbar-width:none] scroll-px-0.5 [&::-webkit-scrollbar]:hidden"
            >
                <div node_ref=content class="flex gap-3 w-max *:shrink-0 *:snap-start">
                    {children()}
                </div>
            </div>
            <button
                type="button"
                class=format!("{ARROW_CLASS} left-2")
                aria-label=move || previous_label.get()
                disabled=at_start
                on:click=move |_| scroll_back(x.get_untracked() - width.get_untracked())
            >
                <Icon icon=icondata_lu::LuChevronLeft attr:class="size-4" />
            </button>
            <button
                type="button"
                class=format!("{ARROW_CLASS} right-2")
                aria-label=move || next_label.get()
                disabled=at_end
                on:click=move |_| set_x(x.get_untracked() + width.get_untracked())
            >
                <Icon icon=icondata_lu::LuChevronRight attr:class="size-4" />
            </button>
        </div>
    }
}
