use crate::redesign::primitives::button::{Button, ButtonSize, ButtonVariant};
use leptos::{ev, html::Dialog, prelude::*};
use leptos_icons::Icon;

const SHEET_CLASS: &str = "fixed inset-x-0 bottom-0 top-auto m-0 max-h-[90dvh] w-full max-w-none overflow-y-auto overscroll-contain rounded-t-lg border border-border bg-popover p-0 text-foreground shadow-[0_-4px_4px_rgb(0_0_0/0.25)] backdrop:bg-black/60 backdrop:backdrop-blur-sm lg:inset-0 lg:m-auto lg:h-fit lg:max-w-md lg:rounded-lg";

const DRAWER_CLASS: &str = "fixed inset-y-0 right-0 left-auto m-0 h-dvh max-h-none w-[19.5rem] max-w-[85vw] overflow-y-auto overscroll-contain border-l border-border bg-background p-0 text-foreground shadow-[-4px_0_8px_rgb(0_0_0/0.4)] backdrop:bg-black/60 backdrop:backdrop-blur-sm";

#[derive(Clone, Copy, Default, PartialEq, Eq)]
pub enum SheetSide {
    #[default]
    Bottom,
    Right,
}

fn is_backdrop(event: &ev::MouseEvent) -> bool {
    event.target() == event.current_target()
}

#[component]
pub fn Sheet(
    open: RwSignal<bool>,
    #[prop(into)] title: TextProp,
    #[prop(into)] close_label: TextProp,
    #[prop(optional)] side: SheetSide,
    /// Shown beside the title.
    #[prop(optional, into)]
    title_extra: ViewFn,
    children: Children,
) -> impl IntoView {
    let dialog = NodeRef::<Dialog>::new();
    let pressed_backdrop = StoredValue::new(false);
    let title = StoredValue::new(title);
    let title_text = move || title.with_value(TextProp::get);
    Effect::new(move |_| {
        let Some(dialog) = dialog.get() else {
            return;
        };
        if open.get() {
            if !dialog.open() {
                let _ = dialog.show_modal();
            }
        } else if dialog.open() {
            dialog.close();
        }
    });
    view! {
        <dialog
            node_ref=dialog
            data-sheet
            class=match side {
                SheetSide::Bottom => SHEET_CLASS,
                SheetSide::Right => DRAWER_CLASS,
            }
            aria-label=title_text
            on:close=move |_| open.set(false)
            on:mousedown=move |event| pressed_backdrop.set_value(is_backdrop(&event))
            on:click=move |event| {
                if pressed_backdrop.get_value() && is_backdrop(&event) {
                    open.set(false);
                }
            }
        >
            // Takes the focus on opening, so that no button starts out ringed.
            <div
                tabindex="-1"
                autofocus
                class=match side {
                    SheetSide::Bottom => {
                        "flex flex-col gap-6 px-3 pt-6 outline-none pb-[calc(1.5rem+env(safe-area-inset-bottom))]"
                    }
                    SheetSide::Right => {
                        "flex flex-col gap-3 px-3 outline-none min-h-full pt-[calc(1rem+env(safe-area-inset-top))] pb-[calc(1rem+env(safe-area-inset-bottom))]"
                    }
                }
            >
                <div class=match side {
                    SheetSide::Bottom => "flex gap-2 justify-between items-start",
                    SheetSide::Right => "sr-only focus-within:not-sr-only",
                }>
                    <h2 class=match side {
                        SheetSide::Bottom => "type-title text-heading",
                        SheetSide::Right => "sr-only",
                    }>{title_text}</h2>
                    {title_extra.run()}
                    <span class="ml-auto"></span>
                    <Button
                        variant=ButtonVariant::Outline
                        size=ButtonSize::Icon
                        attr:aria-label=move || close_label.get()
                        on:click=move |_| open.set(false)
                    >
                        <Icon icon=icondata_lu::LuX attr:class="size-4" />
                    </Button>
                </div>
                {children()}
            </div>
        </dialog>
    }
}
