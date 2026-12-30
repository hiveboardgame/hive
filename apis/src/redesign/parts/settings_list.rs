use crate::redesign::primitives::switch::Switch;
use leptos::prelude::*;
use leptos_icons::Icon;

const ROW_CLASS: &str =
    "flex gap-2 items-center px-2 w-full h-[45px] text-left type-small shrink-0";
const PRESS_CLASS: &str = "no-link-style cursor-pointer outline-none transition-colors touch-manipulation hover:bg-background-hover focus-visible:ring-2 focus-visible:ring-inset focus-visible:ring-ring";

#[component]
pub fn SettingsGroup(#[prop(into)] title: TextProp, children: Children) -> impl IntoView {
    view! {
        <section class="flex flex-col gap-2">
            <h2 class="type-title text-heading">{move || title.get()}</h2>
            <div class="flex overflow-hidden flex-col rounded-md border divide-y border-border bg-card divide-border">
                {children()}
            </div>
        </section>
    }
}

/// A row that opens more of a setting.
#[component]
pub fn SettingsRow(
    #[prop(into)] label: TextProp,
    #[prop(optional, into)] icon: Option<icondata_core::Icon>,
    #[prop(into)] on_press: Callback<()>,
    #[prop(optional, into)] status: ViewFn,
) -> impl IntoView {
    view! {
        <button
            type="button"
            class=format!("{ROW_CLASS} {PRESS_CLASS}")
            on:click=move |_| on_press.run(())
        >
            {icon.map(|icon| view! { <Icon icon attr:class="size-4 shrink-0" /> })}
            <span class="mr-auto truncate">{move || label.get()}</span>
            {status.run()}
            <Icon icon=icondata_lu::LuChevronRight attr:class="size-4 shrink-0" />
        </button>
    }
}

#[component]
pub fn SettingsLink(
    #[prop(into)] label: TextProp,
    #[prop(optional, into)] icon: Option<icondata_core::Icon>,
    href: &'static str,
) -> impl IntoView {
    view! {
        <a href=href class=format!("{ROW_CLASS} {PRESS_CLASS}")>
            {icon.map(|icon| view! { <Icon icon attr:class="size-4 shrink-0" /> })}
            <span class="mr-auto truncate">{move || label.get()}</span>
            <Icon icon=icondata_lu::LuChevronRight attr:class="size-4 shrink-0" />
        </a>
    }
}

#[component]
pub fn SettingsSwitch(
    #[prop(into)] label: TextProp,
    #[prop(into)] checked: Signal<bool>,
    #[prop(into)] on_change: Callback<bool>,
    #[prop(optional, into)] disabled: Signal<bool>,
    #[prop(optional, into)] note: MaybeProp<String>,
) -> impl IntoView {
    let label = StoredValue::new(label);
    let text = move || label.with_value(TextProp::get);
    view! {
        <div class=ROW_CLASS>
            <span class="flex flex-col mr-auto min-w-0">
                <span class="truncate">{text}</span>
                {move || {
                    note.get()
                        .map(|note| {
                            view! { <span class="type-micro text-muted-foreground">{note}</span> }
                        })
                }}
            </span>
            <Switch checked on_change disabled label=text />
        </div>
    }
}
