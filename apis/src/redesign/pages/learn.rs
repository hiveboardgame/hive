use crate::{
    i18n::*,
    redesign::{layouts::app_shell::AppShell, sections::learn::LearnCards},
};
use leptos::prelude::*;

#[component]
pub fn Learn() -> impl IntoView {
    let i18n = use_i18n();
    view! {
        <AppShell no_new_game=true>
            <div class="flex flex-col gap-4 mx-auto max-w-xl">
                <h1 class="type-title text-heading">
                    {move || t_string!(i18n, header.learn.title)}
                </h1>
                <LearnCards />
            </div>
        </AppShell>
    }
}
