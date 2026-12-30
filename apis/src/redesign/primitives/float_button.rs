use leptos::prelude::*;
use tw_merge::tw_merge;

pub const FLOAT_BUTTON_CLASS: &str = "glass relative grid size-11 shrink-0 cursor-pointer touch-manipulation place-items-center rounded-full text-foreground outline-none select-none focus-visible:ring-2 focus-visible:ring-ring active:scale-95 disabled:opacity-40";

#[component]
pub fn FloatButton(
    #[prop(into)] label: TextProp,
    #[prop(into)] on_press: Callback<()>,
    #[prop(optional, into)] class: MaybeProp<String>,
    #[prop(optional, into)] disabled: Signal<bool>,
    #[prop(optional, into)] expanded: MaybeProp<bool>,
    #[prop(optional)] on_pointerdown: Option<Callback<()>>,
    children: Children,
) -> impl IntoView {
    let label = StoredValue::new(label);
    let text = move || label.with_value(TextProp::get);
    view! {
        <button
            type="button"
            class=move || tw_merge!(FLOAT_BUTTON_CLASS, class.get().unwrap_or_default())
            aria-label=text
            title=text
            aria-expanded=move || expanded.get().map(|expanded| expanded.to_string())
            disabled=move || disabled.get()
            on:pointerdown=move |_| {
                if let Some(on_pointerdown) = on_pointerdown {
                    on_pointerdown.run(());
                }
            }
            on:click=move |_| on_press.run(())
        >
            {children()}
        </button>
    }
}
