use crate::{
    common::login_redirect_url,
    components::{
        layouts::base_layout::BaseLayout,
        organisms::direct_challenge_modal::DirectChallengeModal,
    },
    i18n::{t_string, use_i18n, I18nContextProvider},
    pages::{
        analysis::analysis_view,
        external_link::ExternalLink,
        forgot_password::ForgotPassword,
        login::Login,
        messages::MessagesPage,
        profile_view::{archive_view, profile_tab_view, profile_view, ProfileMe, ProfileTab},
        reset_password::ResetPassword,
        route_views::{
            admin_view,
            content_route,
            game_route,
            member_view,
            message_view,
            AdminPage,
            ContentPage,
            GamePage,
            MemberPage,
        },
        tournament::{tournament_browse_view, tournament_creation_view, TournamentRoutes},
        tournament_create::TournamentCreationKind,
        tournaments::{LegacyTournamentsRedirect, MineTournamentsRedirect, TournamentBrowseView},
        tutorial_site::TutorialSitePage,
    },
    providers::{
        challenges::provide_challenges,
        chat::provide_chat,
        games::provide_games,
        online_users::provide_users,
        provide_active_tournament_state,
        provide_alerts,
        provide_api_requests,
        provide_auth,
        provide_challenge_params,
        provide_config,
        provide_direct_challenge,
        provide_game_state,
        provide_notifications,
        provide_ping,
        provide_realtime_games,
        provide_server_updates,
        provide_sounds,
        refocus::provide_refocus,
        schedules::provide_schedules,
        websocket::provide_websocket,
        AuthContext,
        AuthIdentity,
    },
    redesign::pages::{community::Community, home::Home, learn::Learn},
    responses::TournamentCategory,
};
use leptos::prelude::*;
use leptos_i18n::context::CookieOptions;
use leptos_meta::*;
use leptos_router::{
    components::{
        Outlet,
        ParentRoute,
        ProtectedParentRoute,
        ProtectedRoute,
        Route,
        Router,
        Routes,
    },
    path,
};
use leptos_use::SameSite;
use shared_types::{GameProgress, GameThread};

// 1 year in milliseconds
const LOCALE_MAX_AGE: i64 = 1000 * 60 * 60 * 24 * 365;

#[component]
pub fn App() -> impl IntoView {
    // Provides context that manages stylesheets, titles, meta tags, etc.
    provide_meta_context();

    //These dont expect any other context, can be provided in any order
    provide_ping();
    provide_realtime_games();
    provide_server_updates();
    provide_schedules();
    provide_notifications();
    provide_sounds();
    provide_active_tournament_state();
    provide_refocus();
    provide_alerts();
    provide_challenge_params();
    provide_config();
    provide_users();
    provide_challenges();
    provide_game_state();
    provide_websocket("/ws/");

    //expects websocket
    provide_auth();

    //expects auth
    provide_games();

    //expects auth, challengeStateSignal, websocket
    provide_api_requests();

    //expects auth and websocket
    provide_chat();
    let direct_challenge = provide_direct_challenge();
    let auth = expect_context::<AuthContext>();
    let is_logged_in = move || {
        auth.identity
            .get()
            .map(|identity| matches!(identity, AuthIdentity::User(_)))
    };
    let is_admin = move || auth.admin.get();
    view! {
        <I18nContextProvider cookie_options=CookieOptions::default()
            .max_age(LOCALE_MAX_AGE)
            .same_site(SameSite::Lax)
            .path("/")>
            <Router>
                <Routes fallback=move || {
                    view! { <p>{move || t_string!(use_i18n(), common.not_found)}</p> }
                }>
                    <ParentRoute
                        path=path!("")
                        view=|| {
                            view! {
                                <BaseLayout>
                                    <Outlet />
                                </BaseLayout>
                            }
                        }
                    >

                        <Route path=path!("") view=|| view! { <Home /> } />
                        <Route path=path!("/external-link") view=ExternalLink />
                        <Route path=path!("/@/me") view=|| view! { <ProfileMe /> } />
                        <Route
                            path=path!("/@/me/tournaments")
                            view=|| view! { <ProfileMe tab="/tournaments" /> }
                        />
                        <Route
                            path=path!("/@/me/tournaments/upcoming")
                            view=|| view! { <ProfileMe tab="/tournaments/upcoming" /> }
                        />
                        <Route
                            path=path!("/@/me/tournaments/finished")
                            view=|| view! { <ProfileMe tab="/tournaments/finished" /> }
                        />
                        <ParentRoute path=path!("/@/:username") view=profile_view()>

                            <Route
                                path=path!("")
                                view=profile_tab_view(ProfileTab::Games(GameProgress::Playing))
                            />
                            <Route
                                path=path!("playing")
                                view=profile_tab_view(ProfileTab::Games(GameProgress::Playing))
                            />
                            <Route
                                path=path!("finished")
                                view=profile_tab_view(ProfileTab::Games(GameProgress::Finished))
                            />
                            <Route
                                path=path!("unstarted")
                                view=profile_tab_view(ProfileTab::Games(GameProgress::Unstarted))
                            />
                            <ParentRoute
                                path=path!("tournaments")
                                view=profile_tab_view(ProfileTab::Tournaments)
                            >
                                <Route path=path!("") view=|| () />
                                <Route path=path!("upcoming") view=|| () />
                                <Route path=path!("finished") view=|| () />
                            </ParentRoute>
                        </ParentRoute>
                        <Route
                            path=path!("/register")
                            view=content_route(ContentPage::Registration)
                        />
                        <Route path=path!("/archive") view=archive_view() />
                        <Route
                            path=path!("/top_players")
                            view=content_route(ContentPage::TopPlayers)
                        />
                        <Route path=path!("/top_bots") view=content_route(ContentPage::TopBots) />
                        <Route path=path!("/login") view=|| view! { <Login /> } />
                        <Route
                            path=path!("/forgot-password")
                            view=|| view! { <ForgotPassword /> }
                        />
                        <Route path=path!("/reset-password") view=|| view! { <ResetPassword /> } />
                        <ProtectedParentRoute
                            condition=is_logged_in
                            path=path!("/message")
                            redirect_path=|| untrack(login_redirect_url)
                            view=message_view(MessagesPage::Layout)
                        >
                            <Route path=path!("") view=message_view(MessagesPage::Index) />
                            <Route path=path!("global") view=message_view(MessagesPage::Global) />
                            <Route
                                path=path!("dm/:username")
                                view=message_view(MessagesPage::Direct)
                            />
                            <Route
                                path=path!("tournament/:nanoid")
                                view=message_view(MessagesPage::Tournament)
                            />
                            <Route
                                path=path!("game/:nanoid/players")
                                view=message_view(MessagesPage::Game(GameThread::Players))
                            />
                            <Route
                                path=path!("game/:nanoid/spectators")
                                view=message_view(MessagesPage::Game(GameThread::Spectators))
                            />
                        </ProtectedParentRoute>
                        <ProtectedRoute
                            condition=is_logged_in
                            path=path!("/account")
                            redirect_path=|| untrack(login_redirect_url)
                            view=member_view(MemberPage::Account)
                        />
                        <Route
                            path=path!("/challenge/:nanoid")
                            view=game_route(GamePage::Challenge)
                        />
                        <Route path=path!("/community") view=Community />
                        <Route path=path!("/learn") view=Learn />
                        <Route path=path!("/analysis") view=analysis_view() />
                        <Route path=path!("/analysis/:nanoid") view=analysis_view() />
                        <ProtectedRoute
                            condition=is_logged_in
                            path=path!("/config")
                            redirect_path=|| untrack(login_redirect_url)
                            view=member_view(MemberPage::Preferences)
                        />
                        <ProtectedRoute
                            condition=is_logged_in
                            path=path!("/notifications")
                            redirect_path=|| untrack(login_redirect_url)
                            view=member_view(MemberPage::Notifications)
                        />
                        <TournamentRoutes />
                        <ProtectedRoute
                            condition=is_logged_in
                            path=path!("/tournaments/create")
                            redirect_path=|| untrack(login_redirect_url)
                            view=tournament_creation_view(None)
                        />
                        <ProtectedRoute
                            condition=is_logged_in
                            path=path!("/tournaments/create/arena")
                            redirect_path=|| untrack(login_redirect_url)
                            view=tournament_creation_view(Some(TournamentCreationKind::Arena))
                        />
                        <ProtectedRoute
                            condition=is_logged_in
                            path=path!("/tournaments/create/swiss")
                            redirect_path=|| untrack(login_redirect_url)
                            view=tournament_creation_view(Some(TournamentCreationKind::Swiss))
                        />
                        <ProtectedRoute
                            condition=is_logged_in
                            path=path!("/tournaments/create/round-robin")
                            redirect_path=|| untrack(login_redirect_url)
                            view=tournament_creation_view(Some(TournamentCreationKind::RoundRobin))
                        />
                        <ProtectedRoute
                            condition=is_logged_in
                            path=path!("/tournaments/create/elimination")
                            redirect_path=|| untrack(login_redirect_url)
                            view=tournament_creation_view(Some(TournamentCreationKind::Elimination))
                        />
                        <ParentRoute
                            path=path!("/tournaments")
                            view=tournament_browse_view(TournamentBrowseView::Layout)
                        >
                            <Route
                                path=path!("")
                                view=tournament_browse_view(
                                    TournamentBrowseView::List(TournamentCategory::Upcoming),
                                )
                            />
                            <Route
                                path=path!("in-progress")
                                view=tournament_browse_view(
                                    TournamentBrowseView::List(TournamentCategory::InProgress),
                                )
                            />
                            <Route
                                path=path!("finished")
                                view=tournament_browse_view(
                                    TournamentBrowseView::List(TournamentCategory::Finished),
                                )
                            />
                            <Route
                                path=path!("future")
                                view=|| view! { <LegacyTournamentsRedirect path="/tournaments" /> }
                            />
                            <Route
                                path=path!("inprogress")
                                view=|| {
                                    view! {
                                        <LegacyTournamentsRedirect path="/tournaments/in-progress" />
                                    }
                                }
                            />
                            <Route
                                path=path!("joined")
                                view=|| {
                                    view! { <LegacyTournamentsRedirect path="/@/me/tournaments" /> }
                                }
                            />
                            <Route
                                path=path!("hosting")
                                view=|| {
                                    view! {
                                        <LegacyTournamentsRedirect path="/tournaments/organize" />
                                    }
                                }
                            />
                            <ProtectedParentRoute
                                condition=is_logged_in
                                path=path!("mine")
                                redirect_path=|| untrack(login_redirect_url)
                                view=|| view! { <Outlet /> }
                            >
                                <Route path=path!("") view=MineTournamentsRedirect />
                                <Route path=path!("joined") view=MineTournamentsRedirect />
                                <Route
                                    path=path!("history")
                                    view=|| {
                                        view! {
                                            <LegacyTournamentsRedirect path="/@/me/tournaments/finished" />
                                        }
                                    }
                                />
                                <Route
                                    path=path!("organizing")
                                    view=|| {
                                        view! {
                                            <LegacyTournamentsRedirect path="/tournaments/organize" />
                                        }
                                    }
                                />
                                <Route
                                    path=path!("invitations")
                                    view=|| {
                                        view! {
                                            <LegacyTournamentsRedirect path="/tournaments/invitations" />
                                        }
                                    }
                                />
                            </ProtectedParentRoute>
                            <ProtectedParentRoute
                                condition=is_logged_in
                                path=path!("organize")
                                redirect_path=|| untrack(login_redirect_url)
                                view=|| view! { <Outlet /> }
                            >
                                <Route
                                    path=path!("")
                                    view=tournament_browse_view(
                                        TournamentBrowseView::List(TournamentCategory::Organizing),
                                    )
                                />
                            </ProtectedParentRoute>
                            <ProtectedParentRoute
                                condition=is_logged_in
                                path=path!("invitations")
                                redirect_path=|| untrack(login_redirect_url)
                                view=|| view! { <Outlet /> }
                            >
                                <Route
                                    path=path!("")
                                    view=tournament_browse_view(
                                        TournamentBrowseView::List(TournamentCategory::Invitations),
                                    )
                                />
                            </ProtectedParentRoute>
                        </ParentRoute>
                        <Route path=path!("/donate") view=content_route(ContentPage::Donate) />
                        <Route path=path!("/faq") view=content_route(ContentPage::Faq) />
                        <Route path=path!("/privacy") view=content_route(ContentPage::Privacy) />
                        <Route path=path!("/terms") view=content_route(ContentPage::Terms) />
                        <Route path=path!("/puzzles") view=content_route(ContentPage::Puzzles) />
                        <Route path=path!("/rules") view=content_route(ContentPage::Rules) />
                        <Route path=path!("/strategy") view=content_route(ContentPage::Strategy) />
                        <Route
                            path=path!("/resources")
                            view=content_route(ContentPage::Resources)
                        />
                        <Route path=path!("/tutorial") view=content_route(ContentPage::Tutorial) />
                        <Route
                            path=path!("/tutorial/page-preview")
                            ssr=leptos_router::SsrMode::Async
                            view=|| view! { <TutorialSitePage /> }
                        />
                        <Route
                            path=path!("/rules_summary")
                            view=content_route(ContentPage::RulesSummary)
                        />
                        <Route path=path!("/game/:nanoid") view=game_route(GamePage::Live) />
                        <ProtectedRoute
                            condition=is_admin
                            path=path!("/admin")
                            redirect_path=|| "/"
                            view=admin_view(AdminPage::Dashboard)
                        />
                        <ProtectedRoute
                            condition=is_admin
                            path=path!("/admin/telemetry")
                            redirect_path=|| "/"
                            view=admin_view(AdminPage::Telemetry)
                        />
                        <ProtectedRoute
                            condition=is_admin
                            path=path!("/admin/push-metrics")
                            redirect_path=|| "/"
                            view=admin_view(AdminPage::PushMetrics)
                        />
                    </ParentRoute>
                </Routes>
            </Router>
            <DirectChallengeModal state=direct_challenge />
        </I18nContextProvider>
    }
}
