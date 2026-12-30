use leptos::prelude::*;

#[component]
pub fn Switch(
    #[prop(into)] checked: Signal<bool>,
    #[prop(into)] on_change: Callback<bool>,
    #[prop(into)] label: TextProp,
    #[prop(optional, into)] disabled: Signal<bool>,
) -> impl IntoView {
    view! {
        <button
            type="button"
            role="switch"
            class="outline-none focus-visible:ring-2 disabled:opacity-40 ui-switch focus-visible:ring-ring"
            disabled=move || disabled.get()
            aria-label=move || label.get()
            aria-checked=move || checked.get().to_string()
            on:click=move |_| on_change.run(!checked.get_untracked())
        >
            <span></span>
        </button>
    }
}
