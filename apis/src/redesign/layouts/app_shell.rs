use crate::redesign::sections::{
    app_header::AppHeader,
    bottom_nav::BottomNav,
    new_game::NewGameButton,
    site_footer::SiteFooter,
};
use leptos::prelude::*;

#[component]
pub fn AppShell(
    children: Children,
    /// The page brings its own appeal for support on phones.
    #[prop(optional)]
    own_appeal: bool,
    #[prop(optional)] no_new_game: bool,
) -> impl IntoView {
    view! {
        <div class="min-h-dvh bg-background font-body text-foreground standalone:min-h-[var(--app-height)]">
            <AppHeader />
            <div class="px-3 pt-8 mx-auto w-full max-w-6xl pb-[calc(63px+5rem+env(safe-area-inset-bottom))]">
                {children()} <SiteFooter hide_appeal_on_phone=own_appeal />
            </div>
            {(!no_new_game).then(|| view! { <NewGameButton /> })}
            <BottomNav />
        </div>
    }
}
