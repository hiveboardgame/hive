use crate::{
    i18n::*,
    redesign::{
        layouts::app_shell::AppShell,
        sections::community::{news::News, players::Players},
    },
};
use leptos::prelude::*;

#[component]
pub fn Community() -> impl IntoView {
    let i18n = use_i18n();
    view! {
        <AppShell no_new_game=true>
            <h1 class="sr-only">{move || t_string!(i18n, header.community.title)}</h1>
            <div class="flex flex-col gap-6 mx-auto max-w-xl">
                <News />
                <Players />
            </div>
        </AppShell>
    }
}
