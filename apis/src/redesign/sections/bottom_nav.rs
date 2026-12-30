use crate::{
    common::login_redirect_url,
    i18n::*,
    providers::AuthContext,
    redesign::parts::nav_tab::{NavIcon, NavTab},
};
use leptos::prelude::*;
use leptos_router::hooks::{use_location, use_navigate};

#[component]
pub fn BottomNav() -> impl IntoView {
    let i18n = use_i18n();
    let auth = expect_context::<AuthContext>();
    let pathname = use_location().pathname;
    let on_home = Signal::derive(move || pathname.with(|path| path == "/"));
    // What follows the own username in the path, on the own profile.
    let own_page = Memo::new(move |_| {
        auth.user.with(|user| {
            let name = &user.as_ref()?.username;
            pathname.with(|path| {
                let rest = path.strip_prefix("/@/")?.strip_prefix(name.as_str())?;
                rest.strip_prefix('/').map(String::from)
            })
        })
    });
    let on_my_games = Signal::derive(move || own_page.with(Option::is_some));
    let on_playing = move || own_page.with(|page| page.as_deref() == Some("playing"));
    let on_community = Signal::derive(move || pathname.with(|path| path == "/community"));
    let on_learn = Signal::derive(move || pathname.with(|path| path == "/learn"));
    let on_tournaments = Signal::derive(move || pathname.with(|path| path == "/tournaments"));
    let my_games_href = Signal::derive(move || {
        auth.user.with(|user| {
            user.as_ref()
                .map(|user| format!("/@/{}/playing?games", user.username))
        })
    });
    view! {
        <nav
            data-bottom-nav
            aria-label=move || t_string!(i18n, redesign.nav.label)
            class="fixed inset-x-0 bottom-0 z-30 bg-card pb-[env(safe-area-inset-bottom)] shadow-[0_-4px_8px_rgb(0_0_0/0.25)]"
        >
            <div class="grid grid-cols-5 px-1 mx-auto max-w-3xl min-[360px]:px-[7px] h-[63px]">
                <NavTab
                    label=move || t_string!(i18n, header.home)
                    icon=NavIcon::Home
                    selected=on_home
                    href="/"
                />
                <NavTab
                    label=move || t_string!(i18n, header.community.title)
                    icon=NavIcon::Community
                    selected=on_community
                    href="/community"
                />
                <NavTab
                    label=move || t_string!(i18n, header.learn.title)
                    icon=NavIcon::Learn
                    selected=on_learn
                    href="/learn"
                />
                <NavTab
                    label=move || t_string!(i18n, common.tournaments)
                    icon=NavIcon::Tournaments
                    selected=on_tournaments
                    href="/tournaments"
                />
                {move || match my_games_href.get() {
                    Some(_) if on_playing() => {
                        view! {
                            <NavTab
                                label=move || t_string!(i18n, redesign.nav.my_games)
                                icon=NavIcon::MyGames
                                selected=true
                                on_press=Callback::new(move |()| scroll_to_games())
                            />
                        }
                            .into_any()
                    }
                    Some(href) => {
                        view! {
                            <NavTab
                                label=move || t_string!(i18n, redesign.nav.my_games)
                                icon=NavIcon::MyGames
                                selected=on_my_games
                                href
                            />
                        }
                            .into_any()
                    }
                    None => {
                        view! {
                            <NavTab
                                label=move || t_string!(i18n, redesign.nav.my_games)
                                icon=NavIcon::MyGames
                                selected=false
                                on_press=Callback::new(move |()| {
                                    use_navigate()(
                                        &untrack(login_redirect_url),
                                        Default::default(),
                                    );
                                })
                            />
                        }
                            .into_any()
                    }
                }}
            </div>
        </nav>
    }
}

/// Pressed again while already there, the tab brings the games back into view.
fn scroll_to_games() {
    let tabs = document().query_selector("[data-profile-tabs]");
    if let Ok(Some(tabs)) = tabs {
        tabs.scroll_into_view();
    }
}
