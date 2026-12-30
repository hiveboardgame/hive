use leptos::prelude::*;
use leptos_icons::Icon;

#[derive(Clone, Copy, Default, PartialEq, Eq)]
pub enum Indicator {
    #[default]
    Off,
    Check,
    Descending,
    Ascending,
}

#[component]
pub fn OptionRow(
    #[prop(into)] label: TextProp,
    indicator: impl Fn() -> Indicator + Send + Sync + Copy + 'static,
    #[prop(into)] on_select: Callback<()>,
    #[prop(optional)] disabled: bool,
    #[prop(optional, into)] hint: Signal<Option<String>>,
    #[prop(optional, into)] icon: ViewFn,
) -> impl IntoView {
    view! {
        <button
            type="button"
            role="checkbox"
            aria-checked=move || (indicator() != Indicator::Off).to_string()
            disabled=disabled
            class="flex relative gap-2 justify-center items-center px-8 w-full h-8 rounded-md border transition-colors cursor-pointer outline-none focus-visible:ring-2 disabled:opacity-40 disabled:cursor-default shrink-0 border-border touch-manipulation type-small aria-checked:bg-muted hover:bg-background-hover focus-visible:ring-ring disabled:hover:bg-transparent"
            on:click=move |_| on_select.run(())
        >
            {icon.run()}
            <span>{move || label.get()}</span>
            <span class="sr-only">{move || hint.get()}</span>
            <span class="grid absolute right-2 place-items-center size-4">
                {move || match indicator() {
                    Indicator::Off => ().into_any(),
                    Indicator::Check => {
                        view! { <Icon icon=icondata_lu::LuCheck attr:class="size-4" /> }.into_any()
                    }
                    Indicator::Descending => {
                        view! { <Icon icon=icondata_lu::LuArrowDown attr:class="size-4" /> }
                            .into_any()
                    }
                    Indicator::Ascending => {
                        view! { <Icon icon=icondata_lu::LuArrowUp attr:class="size-4" /> }
                            .into_any()
                    }
                }}
            </span>
        </button>
    }
}
