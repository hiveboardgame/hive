use crate::redesign::primitives::switch::Switch;
use leptos::prelude::*;
use leptos_icons::Icon;

const ROW_CLASS: &str = "no-link-style flex gap-2 items-center px-2 w-full h-11 text-left rounded-md transition-colors cursor-pointer outline-none focus-visible:ring-2 touch-manipulation type-body hover:bg-background-hover focus-visible:ring-ring";

#[component]
pub fn MenuLink(
    #[prop(into)] href: Signal<String>,
    #[prop(into)] label: TextProp,
    #[prop(into)] on_navigate: Callback<()>,
    icon: icondata_core::Icon,
    #[prop(optional, into)] trailing: ViewFn,
) -> impl IntoView {
    view! {
        <a href=move || href.get() class=ROW_CLASS on:click=move |_| on_navigate.run(())>
            <Icon icon attr:class="size-4 shrink-0" />
            <span>{move || label.get()}</span>
            <span class="ml-auto">{trailing.run()}</span>
        </a>
    }
}

#[component]
pub fn MenuRow(
    #[prop(into)] label: TextProp,
    icon: icondata_core::Icon,
    children: Children,
) -> impl IntoView {
    view! {
        <div class="flex gap-2 justify-between items-center px-2 min-h-11 type-body">
            <Icon icon attr:class="size-4 shrink-0" />
            <span class="mr-auto">{move || label.get()}</span>
            {children()}
        </div>
    }
}

#[component]
pub fn MenuToggle(
    #[prop(into)] label: TextProp,
    icon: icondata_core::Icon,
    #[prop(into)] checked: Signal<bool>,
    #[prop(into)] on_change: Callback<bool>,
) -> impl IntoView {
    let label = StoredValue::new(label);
    let label_text = move || label.with_value(TextProp::get);
    view! {
        <div class="flex gap-2 justify-between items-center px-2 h-11 type-body">
            <Icon icon attr:class="size-4 shrink-0" />
            <span class="mr-auto">{label_text}</span>
            <Switch checked on_change label=label_text />
        </div>
    }
}
