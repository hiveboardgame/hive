use crate::{
    i18n::*,
    redesign::{
        layouts::sub_page::SubPage,
        sections::settings::{
            account::AccountRows,
            game::GameRows,
            notifications::NotificationRows,
            theme::ThemePicker,
        },
    },
};
use leptos::prelude::*;
use leptos_router::hooks::use_query_map;

#[component]
pub fn AccountSettings() -> impl IntoView {
    view! { <Settings /> }
}

#[component]
pub fn GameSettings() -> impl IntoView {
    let query = use_query_map();
    let theme =
        Memo::new(move |_| query.with(|query| query.get("view").as_deref() == Some("theme")));
    let i18n = use_i18n();
    move || {
        if theme.get() {
            view! {
                <SubPage
                    title=Signal::derive(move || {
                        t_string!(i18n, redesign.settings_page.theme).to_string()
                    })
                    back="/account"
                >
                    <ThemePicker />
                </SubPage>
            }
            .into_any()
        } else {
            view! { <Settings /> }.into_any()
        }
    }
}

#[component]
fn Settings() -> impl IntoView {
    let i18n = use_i18n();
    view! {
        <SubPage title=Signal::derive(move || {
            t_string!(i18n, redesign.settings_page.title).to_string()
        })>
            <div class="flex flex-col gap-5">
                <AccountRows />
                <NotificationRows />
                <GameRows />
            </div>
        </SubPage>
    }
}
