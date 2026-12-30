use crate::{
    i18n::*,
    redesign::primitives::button::{Button, ButtonSize, ButtonVariant},
};
use leptos::prelude::*;
use leptos_icons::Icon;

#[component]
pub fn PageControls(
    #[prop(into)] page: Signal<usize>,
    #[prop(into)] last: Signal<usize>,
    on_change: Callback<usize>,
) -> impl IntoView {
    let i18n = use_i18n();
    let at_start = move || page.get() == 0;
    let at_end = move || page.get() >= last.get();
    view! {
        <div class="flex gap-2 justify-end items-center">
            <span role="status" class="sr-only">
                {move || {
                    t_string!(
                        i18n,
                        redesign.page_of_pages,
                        page = page.get() + 1,
                        pages = last.get() + 1
                    )
                }}
            </span>
            <Button
                variant=ButtonVariant::Outline
                size=ButtonSize::IconLarge
                class="aria-disabled:cursor-default aria-disabled:opacity-40"
                attr:aria-label=move || t_string!(i18n, common.previous)
                attr:aria-disabled=move || at_start().to_string()
                on:click=move |_| {
                    if !at_start() {
                        on_change.run(page.get_untracked() - 1);
                    }
                }
            >
                <Icon icon=icondata_lu::LuChevronLeft attr:class="size-4" />
            </Button>
            <Button
                variant=ButtonVariant::Outline
                size=ButtonSize::IconLarge
                class="aria-disabled:cursor-default aria-disabled:opacity-40"
                attr:aria-label=move || t_string!(i18n, common.next)
                attr:aria-disabled=move || at_end().to_string()
                on:click=move |_| {
                    if !at_end() {
                        on_change.run(page.get_untracked() + 1);
                    }
                }
            >
                <Icon icon=icondata_lu::LuChevronRight attr:class="size-4" />
            </Button>
        </div>
    }
}
