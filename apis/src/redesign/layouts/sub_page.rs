use crate::{
    i18n::*,
    redesign::{
        primitives::button::{ButtonLink, ButtonSize, ButtonVariant},
        sections::app_header::AppHeader,
    },
};
use leptos::prelude::*;
use leptos_icons::Icon;

/// A page reached from the menu: on phones a back button replaces the header
/// and there is no bottom bar.
#[component]
pub fn SubPage(
    children: Children,
    #[prop(optional, into)] title: MaybeProp<String>,
    /// Where the back button leads; given, it also shows on wide screens.
    #[prop(optional)]
    back: Option<&'static str>,
) -> impl IntoView {
    let i18n = use_i18n();
    view! {
        <div class="min-h-dvh bg-background font-body text-foreground standalone:min-h-[var(--app-height)]">
            <div class="hidden lg:block">
                <AppHeader />
            </div>
            <div class="px-3 mx-auto w-full max-w-xl lg:pt-8 pt-[calc(0.75rem+env(safe-area-inset-top))] pb-[calc(2rem+env(safe-area-inset-bottom))]">
                <div class="flex gap-3 items-center mb-6" class=("lg:hidden", back.is_none())>
                    <ButtonLink
                        href=back.unwrap_or("/")
                        variant=ButtonVariant::Outline
                        size=ButtonSize::IconLarge
                        attr:aria-label=move || t_string!(i18n, redesign.messages.back)
                    >
                        <Icon icon=icondata_lu::LuChevronLeft attr:class="size-4" />
                    </ButtonLink>
                    {move || {
                        title
                            .get()
                            .map(|title| view! { <h1 class="type-title text-heading">{title}</h1> })
                    }}
                </div>
                {children()}
            </div>
        </div>
    }
}
