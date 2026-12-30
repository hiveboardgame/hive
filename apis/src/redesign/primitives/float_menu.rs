use crate::redesign::primitives::{mask_icon::MaskIcon, switch::Switch};
use leptos::{ev, html, prelude::*};
use leptos_icons::Icon;
use leptos_use::{use_event_listener, use_timeout_fn, UseTimeoutFnReturn};
use tw_merge::tw_merge;
use wasm_bindgen::JsCast;

const ROW_CLASS: &str =
    "flex min-h-10 w-full items-center gap-2 px-3 py-1 border-b border-border/60 type-body shrink-0";

/// A panel floating above the content. A press outside of it closes it.
#[component]
pub fn FloatMenu(
    open: RwSignal<bool>,
    #[prop(into)] label: TextProp,
    #[prop(into)] class: String,
    children: ChildrenFn,
) -> impl IntoView {
    let _ = use_event_listener(window(), ev::keydown, move |event| {
        if event.key() == "Escape" {
            open.set(false);
        }
    });
    let panel = NodeRef::<html::Div>::new();
    use_dialog_focus(open.into(), panel);
    let label = StoredValue::new(label);
    let children = StoredValue::new(children);
    let class = StoredValue::new(tw_merge!(
        "glass absolute z-40 flex w-[267px] max-w-[calc(100vw-4.5rem)] flex-col overflow-y-auto overscroll-contain rounded-xl",
        class
    ));
    view! {
        <Show when=move || open.get()>
            <div
                class="absolute inset-0 z-30"
                aria-hidden="true"
                on:click=move |_| open.set(false)
            ></div>
            <div
                node_ref=panel
                tabindex="-1"
                role="dialog"
                aria-label=move || label.with_value(TextProp::get)
                class=class.get_value()
            >
                {children.with_value(|children| children())}
            </div>
        </Show>
    }
}

/// Moves focus into a floating panel while it is open and back again afterwards.
pub fn use_dialog_focus<E>(open: Signal<bool>, panel: NodeRef<E>)
where
    E: html::ElementType + 'static,
    E::Output: JsCast + Clone + 'static,
{
    let opener = StoredValue::new_local(None::<web_sys::HtmlElement>);
    Effect::new(move |_| {
        if let Some(panel) = panel.get() {
            opener.set_value(
                document()
                    .active_element()
                    .and_then(|element| element.dyn_into().ok()),
            );
            if let Some(panel) = panel.dyn_ref::<web_sys::HtmlElement>() {
                let _ = panel.focus();
            }
        }
    });
    Effect::watch(
        move || open.get(),
        move |open, _, _| {
            if !open {
                if let Some(Some(opener)) = opener.try_get_value() {
                    let _ = opener.focus();
                }
            }
        },
        false,
    );
}

#[component]
pub fn FloatMenuHeading(#[prop(into)] title: TextProp) -> impl IntoView {
    view! {
        <p class="grid place-items-center uppercase shrink-0 h-[22px] bg-(--hg-menu-bar) text-[9px] text-foreground/35">
            {move || title.get()}
        </p>
    }
}

#[component]
pub fn FloatMenuSwitch(
    #[prop(into)] label: TextProp,
    #[prop(into)] checked: Signal<bool>,
    #[prop(into)] on_change: Callback<bool>,
) -> impl IntoView {
    let label = StoredValue::new(label);
    let text = move || label.with_value(TextProp::get);
    view! {
        <div class=ROW_CLASS>
            <span class="mr-auto">{text}</span>
            <Switch checked on_change label=text />
        </div>
    }
}

/// With `confirm`, the first press only arms the row.
#[component]
pub fn FloatMenuAction(
    #[prop(into)] label: TextProp,
    icon: icondata_core::Icon,
    #[prop(into)] on_press: Callback<()>,
    #[prop(optional, into)] disabled: Signal<bool>,
    #[prop(optional, into)] confirm: MaybeProp<String>,
    #[prop(optional)] danger: bool,
    /// An icon from the design that the icon set lacks; drawn instead of `icon`.
    #[prop(optional)]
    mask: Option<&'static str>,
) -> impl IntoView {
    let armed = RwSignal::new(false);
    let UseTimeoutFnReturn { start, stop, .. } =
        use_timeout_fn(move |_: ()| armed.set(false), 5000.0);
    let press = move |_| {
        if confirm.get_untracked().is_some() && !armed.get_untracked() {
            armed.set(true);
            start(());
        } else {
            stop();
            armed.set(false);
            on_press.run(());
        }
    };
    let class = tw_merge!(
        ROW_CLASS,
        "cursor-pointer text-left outline-none hover:bg-muted focus-visible:ring-2 focus-visible:ring-ring disabled:pointer-events-none disabled:opacity-40",
        if danger {
            "text-red-600 dark:text-red-500"
        } else {
            ""
        }
    );
    view! {
        <button
            type="button"
            class=class
            class=("bg-muted", move || armed.get())
            disabled=move || disabled.get()
            on:click=press
        >
            {match mask {
                Some(src) => view! { <MaskIcon src /> }.into_any(),
                None => view! { <Icon icon attr:class="size-4 shrink-0" /> }.into_any(),
            }}
            <span aria-live="polite">
                {move || {
                    if armed.get() {
                        confirm.get().unwrap_or_default()
                    } else {
                        label.get().to_string()
                    }
                }}
            </span>
        </button>
    }
}
