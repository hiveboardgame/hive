use leptos::{ev, html::Span, prelude::*};
use leptos_use::{use_event_listener, use_window};
use wasm_bindgen::JsCast;

#[component]
pub fn Popover(
    #[prop(into)] text: TextProp,
    #[prop(into)] class: String,
    children: Children,
) -> impl IntoView {
    let text = StoredValue::new(text);
    let open = RwSignal::new(false);
    let root = NodeRef::<Span>::new();
    let _ = use_event_listener(use_window(), ev::pointerdown, move |event| {
        let inside = root.get_untracked().is_some_and(|root| {
            event
                .target()
                .and_then(|target| target.dyn_into::<web_sys::Node>().ok())
                .is_some_and(|target| root.contains(Some(&target)))
        });
        if !inside {
            open.set(false);
        }
    });
    view! {
        <span node_ref=root class="inline-flex relative">
            <button
                type="button"
                class=class
                aria-expanded=move || open.get().to_string()
                on:click=move |event| {
                    event.stop_propagation();
                    open.update(|open| *open = !*open);
                }
                on:keydown=move |event| {
                    if event.key() == "Escape" {
                        open.set(false);
                    }
                }
            >
                {children()}
            </button>
            <Show when=move || open.get()>
                <span
                    role="status"
                    class="absolute right-0 top-full z-20 p-2 mt-1 w-max text-left whitespace-normal rounded-md border shadow-lg max-w-[220px] border-border bg-popover type-small text-foreground"
                >
                    {move || text.with_value(TextProp::get)}
                </span>
            </Show>
        </span>
    }
}
