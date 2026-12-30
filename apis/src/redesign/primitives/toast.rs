use crate::redesign::primitives::button::{Button, ButtonSize, ButtonVariant};
use leptos::prelude::*;
use leptos_icons::Icon;

#[component]
pub fn Toast(
    #[prop(into)] title: TextProp,
    #[prop(into)] close_label: TextProp,
    #[prop(into)] on_close: Callback<()>,
    #[prop(optional, into)] action: ViewFn,
    children: Children,
) -> impl IntoView {
    view! {
        <div
            role="status"
            class="flex fixed inset-x-3 z-50 gap-3 items-start p-3 mx-auto max-w-md rounded-lg border shadow-lg toast-in top-[calc(60px+0.5rem+env(safe-area-inset-top))] border-border bg-popover text-foreground"
        >
            <div class="flex-1 min-w-0">
                <p class="type-body text-heading">{move || title.get()}</p>
                <div class="mt-0.5 type-small text-muted-foreground">{children()}</div>
            </div>
            {action.run()}
            <Button
                variant=ButtonVariant::Outline
                size=ButtonSize::Icon
                attr:aria-label=move || close_label.get()
                on:click=move |_| on_close.run(())
            >
                <Icon icon=icondata_lu::LuX attr:class="size-4" />
            </Button>
        </div>
    }
}
