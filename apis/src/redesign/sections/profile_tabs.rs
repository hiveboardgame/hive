use crate::{
    i18n::*,
    pages::profile_view::{profile_tab_from_path, ProfileTab},
    providers::GamesSearchContext,
    redesign::primitives::button::{button_class, ButtonSize, ButtonVariant},
};
use leptos::{html, prelude::*, wasm_bindgen::JsCast};
use leptos_router::{
    components::A,
    hooks::{use_location, use_query_map},
};
use shared_types::GameProgress;

#[component]
pub fn ProfileTabs(#[prop(into)] username: String) -> impl IntoView {
    let i18n = use_i18n();
    let location = use_location();
    let current = Signal::derive(move || profile_tab_from_path(&location.pathname.get()));
    let username = StoredValue::new(username);
    let list = NodeRef::<html::Nav>::new();
    // "My Games" lands on the games, below the bio and the ratings.
    let query = use_query_map();
    let ctx = use_context::<GamesSearchContext>();
    let landed = StoredValue::new(false);
    Effect::new(move |_| {
        // Scrolls only once the first games are in and the page is long enough.
        let loaded = ctx.as_ref().is_none_or(|ctx| {
            ctx.next_batch.version().get() > 0 || ctx.games.with(|games| !games.is_empty())
        });
        if query.with(|query| query.get("games").is_none()) {
            // The next press of "My Games" lands on the games again.
            landed.set_value(false);
            return;
        }
        if !loaded || landed.get_value() {
            return;
        }
        request_animation_frame(move || {
            if let Some(list) = list.try_get_untracked().flatten() {
                landed.set_value(true);
                list.scroll_into_view();
            }
        });
    });
    Effect::new(move |_| {
        current.track();
        // The row scrolls, so the selected tab can start out of sight.
        request_animation_frame(move || {
            let Some(list) = list.get_untracked() else {
                return;
            };
            if let Ok(Some(active)) = list.query_selector("[aria-current=page]") {
                let active: web_sys::HtmlElement = active.unchecked_into();
                let centred =
                    active.offset_left() - (list.client_width() - active.offset_width()) / 2;
                list.set_scroll_left(centred);
            }
        });
    });
    let tab = move |tab: ProfileTab, path: &'static str, label: Signal<&'static str>| {
        let active = move || current.get() == tab;
        view! {
            // Switching lists keeps the place on the page.
            <A
                href=format!("/@/{}/{path}", username.get_value())
                scroll=false
                attr:class=move || {
                    button_class(
                        if active() { ButtonVariant::Primary } else { ButtonVariant::Outline },
                        ButtonSize::Default,
                        "no-link-style",
                    )
                }
            >
                {label}
            </A>
        }
    };
    view! {
        <nav
            node_ref=list
            data-profile-tabs
            aria-label=move || t_string!(i18n, redesign.profile.tabs)
            class="flex overflow-x-auto relative gap-1.5 py-1 px-3 -mx-3 scroll-mt-4 [scrollbar-width:none] *:!px-3"
        >
            {tab(
                ProfileTab::Games(GameProgress::Playing),
                "playing",
                Signal::derive(move || t_string!(i18n, common.playing)),
            )}
            {tab(
                ProfileTab::Games(GameProgress::Finished),
                "finished",
                Signal::derive(move || t_string!(i18n, common.finished)),
            )}
            {tab(
                ProfileTab::Games(GameProgress::Unstarted),
                "unstarted",
                Signal::derive(move || t_string!(i18n, common.pending)),
            )}
            {tab(
                ProfileTab::Tournaments,
                "tournaments",
                Signal::derive(move || t_string!(i18n, common.tournaments)),
            )}
        </nav>
    }
}
