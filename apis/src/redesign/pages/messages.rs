use crate::{
    i18n::*,
    redesign::{
        primitives::button::{ButtonLink, ButtonSize, ButtonVariant},
        sections::{app_header::AppHeader, messages_list::MessagesList},
    },
};
use leptos::prelude::*;
use leptos_icons::Icon;
use leptos_router::{components::Outlet, hooks::use_location};

#[component]
pub fn Messages() -> impl IntoView {
    let i18n = use_i18n();
    let pathname = use_location().pathname;
    let current_path = Signal::derive(move || pathname.get());
    let at_root =
        Signal::derive(move || current_path.with(|path| path.trim_end_matches('/') == "/message"));
    view! {
        <div class="flex overflow-hidden fixed inset-0 z-10 flex-col bg-background font-body text-foreground pt-[env(safe-area-inset-top)]">
            <div class="hidden lg:block">
                <AppHeader />
            </div>
            <div class="flex flex-1 mx-auto w-full max-w-6xl min-h-0">
                <aside
                    class="overflow-y-auto flex-col gap-3 p-3 w-full min-h-0 sm:flex sm:w-80 sm:border-r shrink-0 pb-[calc(1.5rem+env(safe-area-inset-bottom))] sm:border-border"
                    class=("flex", move || at_root.get())
                    class=("hidden", move || !at_root.get())
                >
                    <div class="flex gap-3 items-center mb-3">
                        <ButtonLink
                            href="/"
                            variant=ButtonVariant::Outline
                            size=ButtonSize::IconLarge
                            class="lg:hidden"
                            attr:aria-label=move || t_string!(i18n, redesign.messages.back)
                        >
                            <Icon icon=icondata_lu::LuChevronLeft attr:class="size-4" />
                        </ButtonLink>
                        <h1 class="type-title text-heading">
                            {move || t_string!(i18n, common.messages)}
                        </h1>
                    </div>
                    <MessagesList current_path />
                </aside>
                <div
                    class="flex-col flex-1 min-w-0 min-h-0 sm:flex"
                    class=("flex", move || !at_root.get())
                    class=("hidden", move || at_root.get())
                >
                    <Outlet />
                </div>
            </div>
        </div>
    }
}
