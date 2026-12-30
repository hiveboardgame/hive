use crate::components::atoms::unread_badge::UnreadBadge;
use leptos::prelude::*;
use leptos_router::components::A;
use tw_merge::tw_merge;

const CARD_CLASS: &str = "no-link-style flex flex-col gap-2 flex-1 min-w-0 min-h-[89px] py-3 outline-none transition-colors hover:bg-background-hover focus-visible:ring-2 focus-visible:ring-ring aria-[current=page]:bg-background-hover";

const BARE_CLASS: &str = "no-link-style flex flex-col gap-1 rounded-md py-1.5 outline-none transition-colors hover:bg-background-hover focus-visible:ring-2 focus-visible:ring-ring";

#[component]
pub fn ConversationCard(
    #[prop(into)] href: String,
    #[prop(into)] name: Signal<String>,
    #[prop(into)] kind: Signal<String>,
    #[prop(into)] preview: Signal<String>,
    unread: Signal<i64>,
    #[prop(into)] unread_label: Signal<String>,
    #[prop(into, optional)] current: Signal<bool>,
    #[prop(into, optional)] on_press: Option<Callback<()>>,
    #[prop(optional)] bare: bool,
) -> impl IntoView {
    let class = if bare { BARE_CLASS } else { CARD_CLASS };
    let name_class = "type-small";
    view! {
        <A
            href=href
            scroll=false
            attr:class=class
            attr:aria-current=move || current.get().then_some("page")
            on:click=move |_| {
                if let Some(on_press) = on_press {
                    on_press.run(());
                }
            }
        >
            <span class="flex gap-2 justify-between items-center min-h-6">
                <span class=tw_merge!("truncate min-w-0", name_class)>{move || name.get()}</span>
                <span class="flex gap-2 items-center shrink-0">
                    <span class="py-1 px-2.5 rounded-full bg-muted type-chip">
                        {move || kind.get()}
                    </span>
                    <UnreadBadge count=unread aria_label=unread_label />
                </span>
            </span>
            <span class="break-words line-clamp-2 type-small text-muted-foreground">
                {move || preview.get()}
            </span>
        </A>
    }
}
