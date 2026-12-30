use super::{
    game_search::GameSearch,
    route_views::{deferred_route, grouped_route},
};
use crate::{
    common::{login_redirect_url, with_query},
    functions::users::get_profile,
    i18n::*,
    providers::{AuthContext, AuthIdentity},
    redesign::{
        pages::profile::Profile,
        sections::{profile_games::ProfileGames, profile_tournaments::ProfileTournaments},
    },
    responses::UserResponse,
};
use leptos::prelude::*;
use leptos_router::{
    components::Outlet,
    hooks::{use_location, use_navigate, use_params},
    params::Params,
    NavigateOptions,
};
use shared_types::GameProgress;

#[cfg(not(feature = "ssr"))]
use crate::hydration::{hydration_ready, wait_for_hydration};

fn segments_after_username(path: &str) -> &str {
    path.strip_prefix("/@/")
        .and_then(|rest| rest.split_once('/'))
        .map_or("", |(_, tail)| tail.trim_end_matches('/'))
}

pub fn tab_from_path(path: &str) -> GameProgress {
    match segments_after_username(path) {
        "unstarted" => GameProgress::Unstarted,
        "finished" => GameProgress::Finished,
        _ => GameProgress::Playing,
    }
}

#[derive(Clone, Copy, PartialEq, Eq)]
pub enum ProfileTab {
    Games(GameProgress),
    Tournaments,
}

#[derive(Clone, Copy, PartialEq, Eq)]
pub enum TournamentView {
    Upcoming,
    Current,
    Finished,
}

pub fn tournament_view_from_path(path: &str) -> TournamentView {
    match segments_after_username(path) {
        "tournaments/upcoming" => TournamentView::Upcoming,
        "tournaments/finished" => TournamentView::Finished,
        _ => TournamentView::Current,
    }
}

pub fn profile_tab_from_path(path: &str) -> ProfileTab {
    match segments_after_username(path) {
        "tournaments" | "tournaments/upcoming" | "tournaments/finished" => ProfileTab::Tournaments,
        _ => ProfileTab::Games(tab_from_path(path)),
    }
}

#[component]
pub fn ProfileMe(#[prop(optional)] tab: &'static str) -> impl IntoView {
    let i18n = use_i18n();
    let auth = expect_context::<AuthContext>();
    let navigate = use_navigate();
    let location = use_location();
    Effect::new(move |_| {
        let query = location.search.get_untracked();
        let opts = NavigateOptions {
            replace: true,
            ..Default::default()
        };
        match (auth.identity.get(), auth.user.get()) {
            (Some(AuthIdentity::User(_)), Some(account)) => navigate(
                &with_query(format!("/@/{}{tab}", account.username), &query),
                opts,
            ),
            (Some(AuthIdentity::Anonymous), _) => navigate(&untrack(login_redirect_url), opts),
            _ => {}
        }
    });
    view! { <p class="p-4 dark:text-white">{t!(i18n, profile.page.redirecting)}</p> }
}

#[derive(Params, PartialEq, Eq)]
struct UsernameParams {
    username: String,
}

#[derive(Clone, Copy)]
struct ProfileRoute(LocalResource<Result<UserResponse, ServerFnError>>);

impl ProfileRoute {
    fn new() -> Self {
        let params = use_params::<UsernameParams>();
        let username =
            move || params.with(|p| p.as_ref().map(|p| p.username.clone()).unwrap_or_default());
        #[cfg(not(feature = "ssr"))]
        let ready = hydration_ready();
        Self(LocalResource::new(move || {
            let username = username();
            async move {
                let profile = get_profile(username).await;
                #[cfg(not(feature = "ssr"))]
                wait_for_hydration(ready).await;
                profile
            }
        }))
    }
}

#[derive(Clone, Copy)]
enum ProfilePage {
    Archive,
    Layout(ProfileRoute),
    Tab(ProfileTab),
}

#[cfg_attr(feature = "split-routes", leptos::lazy)]
fn render_profile(page: ProfilePage) -> AnyView {
    match page {
        ProfilePage::Archive => view! { <GameSearch /> }.into_any(),
        ProfilePage::Layout(ProfileRoute(user)) => view! {
            <Profile user>
                <Outlet />
            </Profile>
        }
        .into_any(),
        ProfilePage::Tab(ProfileTab::Games(progress)) => {
            view! { <ProfileGames tab=progress /> }.into_any()
        }
        ProfilePage::Tab(ProfileTab::Tournaments) => view! { <ProfileTournaments /> }.into_any(),
    }
}

deferred_route!(
    pub(crate) profile_view for ProfileRoute,
    render_profile,
    __preload_render_profile,
    ProfilePage::Layout
);

fn profile_route(page: ProfilePage) -> impl leptos_router::ChooseView {
    grouped_route!(render_profile, __preload_render_profile, page)
}

pub(crate) fn profile_tab_view(tab: ProfileTab) -> impl leptos_router::ChooseView {
    profile_route(ProfilePage::Tab(tab))
}

pub(crate) fn archive_view() -> impl leptos_router::ChooseView {
    profile_route(ProfilePage::Archive)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn username_tournaments_does_not_select_the_tournaments_tab() {
        assert!(
            profile_tab_from_path("/@/tournaments") == ProfileTab::Games(GameProgress::Playing)
        );
        assert!(
            profile_tab_from_path("/@/tournaments/finished")
                == ProfileTab::Games(GameProgress::Finished)
        );
        assert!(tournament_view_from_path("/@/tournaments/finished") == TournamentView::Current);
        assert!(
            profile_tab_from_path("/@/tournaments/tournaments/finished") == ProfileTab::Tournaments
        );
        assert!(
            tournament_view_from_path("/@/tournaments/tournaments/finished")
                == TournamentView::Finished
        );
    }

    #[test]
    fn trailing_slash_and_bare_profile_resolve() {
        assert!(
            tournament_view_from_path("/@/leex/tournaments/upcoming/") == TournamentView::Upcoming
        );
        assert!(profile_tab_from_path("/@/leex") == ProfileTab::Games(GameProgress::Playing));
        assert!(tab_from_path("/@/leex/unstarted") == GameProgress::Unstarted);
    }
}
