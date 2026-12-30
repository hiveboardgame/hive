use leptos::prelude::*;

#[component]
pub fn Segmented(children: Children, #[prop(into)] label: TextProp) -> impl IntoView {
    view! {
        <div
            role="group"
            aria-label=move || label.get()
            class="inline-flex gap-1 p-0.5 rounded-md border border-border"
        >
            {children()}
        </div>
    }
}

pub const SEGMENT_CLASS: &str = "inline-flex h-7 min-w-8 cursor-pointer items-center justify-center rounded-[5px] px-2.5 outline-none transition-colors type-body hover:bg-muted focus-visible:ring-2 focus-visible:ring-ring aria-pressed:bg-primary aria-pressed:text-primary-foreground aria-[current=page]:bg-primary aria-[current=page]:text-primary-foreground";

#[component]
pub fn Segment(
    #[prop(into)] selected: Signal<bool>,
    #[prop(into)] on_select: Callback<()>,
    #[prop(into)] label: TextProp,
    children: Children,
) -> impl IntoView {
    let label = StoredValue::new(label);
    view! {
        <button
            type="button"
            class=SEGMENT_CLASS
            aria-pressed=move || selected.get().to_string()
            aria-label=move || label.with_value(TextProp::get)
            title=move || label.with_value(TextProp::get)
            on:click=move |_| on_select.run(())
        >
            {children()}
        </button>
    }
}
