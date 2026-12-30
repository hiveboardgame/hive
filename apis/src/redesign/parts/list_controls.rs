use crate::{
    i18n::*,
    redesign::primitives::button::{Button, ButtonSize, ButtonVariant},
};
use leptos::prelude::*;
use leptos_icons::Icon;

#[component]
pub fn ListControls(
    #[prop(optional, into)] on_filter: Option<Callback<()>>,
    #[prop(optional, into)] on_sort: Option<Callback<()>>,
    #[prop(into)] filtered: Signal<bool>,
    #[prop(optional, into)] sorted: Signal<bool>,
) -> impl IntoView {
    let i18n = use_i18n();
    view! {
        <div class="flex gap-2 items-center">
            {on_sort
                .map(|on_sort| {
                    view! {
                        <span class="relative">
                            <Button
                                variant=ButtonVariant::Outline
                                size=ButtonSize::Icon
                                attr:aria-label=move || t_string!(i18n, redesign.controls.sort)
                                on:click=move |_| on_sort.run(())
                            >
                                <Icon icon=icondata_lu::LuArrowUpDown attr:class="size-4" />
                            </Button>
                            <Show when=move || sorted.get()>
                                <ActiveDot />
                            </Show>
                        </span>
                    }
                })}
            {on_filter
                .map(|on_filter| {
                    view! {
                        <span class="relative">
                            <Button
                                variant=ButtonVariant::Outline
                                size=ButtonSize::Icon
                                attr:aria-label=move || t_string!(i18n, redesign.controls.filter)
                                on:click=move |_| on_filter.run(())
                            >
                                <Icon icon=icondata_lu::LuFunnel attr:class="size-4" />
                            </Button>
                            <Show when=move || filtered.get()>
                                <ActiveDot />
                            </Show>
                        </span>
                    }
                })}
        </div>
    }
}

#[component]
fn ActiveDot() -> impl IntoView {
    view! {
        <span
            aria-hidden="true"
            class="absolute -top-0.5 -right-0.5 rounded-full border-2 size-2.5 border-background bg-primary"
        ></span>
    }
}
