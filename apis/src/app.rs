use crate::{
    common::login_redirect_url,
    components::{
        layouts::base_layout::BaseLayout,
        organisms::{
            direct_challenge_modal::DirectChallengeModal,
            display_games::DisplayGames,
            profile_tournaments::ProfileTournaments,
        },
    },
    i18n::{t_string, use_i18n, I18nContextProvider},
    pages::{
        account::Account,
        admin::Admin,
        admin_push_metrics::AdminPushMetrics,
        admin_telemetry::AdminTelemetry,
        analysis::Analysis,
        challenge_view::ChallengeView,
        config::Config,
        donate::Donate,
        external_link::ExternalLink,
        faq::Faq,
        forgot_password::ForgotPassword,
        game_search::GameSearch,
        home::Home,
        login::Login,
        messages::{
            MessagesDmThread,
            MessagesGameThread,
            MessagesGlobalThread,
            MessagesIndex,
            MessagesLayout,
            MessagesTournamentThread,
        },
        notifications::Notifications,
        play::Play,
        privacy::Privacy,
        profile_view::{ProfileMe, ProfileView},
        puzzles::Puzzles,
        register::Register,
        reset_password::ResetPassword,
        resources::Resources,
        rules::Rules,
        rules_summary::RulesSummary,
        strategy::Strategy,
        terms::Terms,
        top_players::{TopBots, TopPlayers},
        tournament::TournamentRoutes,
        tournament_create::{TournamentCreate, TournamentCreateChooser, TournamentCreationKind},
        tournaments::{
            LegacyTournamentsRedirect,
            MineTournamentsRedirect,
            TournamentList,
            Tournaments,
        },
        tutorial::Tutorial,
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
                        <ParentRoute
                            path=path!("/@/:username")
                            view=|| {
                                view! {
                                    <ProfileView>
                                        <Outlet />
                                    </ProfileView>
                                }
                            }
                        >

                            <Route
                                path=path!("")
                                view=|| view! { <DisplayGames tab_view=GameProgress::Playing /> }
                            />
                            <Route
                                path=path!("playing")
                                view=|| view! { <DisplayGames tab_view=GameProgress::Playing /> }
                            />
                            <Route
                                path=path!("finished")
                                view=|| view! { <DisplayGames tab_view=GameProgress::Finished /> }
                            />
                            <Route
                                path=path!("unstarted")
                                view=|| view! { <DisplayGames tab_view=GameProgress::Unstarted /> }
                            />
                            <ParentRoute
                                path=path!("tournaments")
                                view=|| view! { <ProfileTournaments /> }
                            >
                                <Route path=path!("") view=|| () />
                                <Route path=path!("upcoming") view=|| () />
                                <Route path=path!("finished") view=|| () />
                            </ParentRoute>
                        </ParentRoute>
                        <Route path=path!("/register") view=|| view! { <Register /> } />
                        <Route path=path!("/archive") view=|| view! { <GameSearch /> } />
                        <Route path=path!("/top_players") view=|| view! { <TopPlayers /> } />
                        <Route path=path!("/top_bots") view=|| view! { <TopBots /> } />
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
                            view=MessagesLayout
                        >
                            <Route path=path!("") view=MessagesIndex />
                            <Route path=path!("global") view=MessagesGlobalThread />
                            <Route path=path!("dm/:username") view=MessagesDmThread />
                            <Route path=path!("tournament/:nanoid") view=MessagesTournamentThread />
                            <Route
                                path=path!("game/:nanoid/players")
                                view=|| view! { <MessagesGameThread thread=GameThread::Players /> }
                            />
                            <Route
                                path=path!("game/:nanoid/spectators")
                                view=|| {
                                    view! { <MessagesGameThread thread=GameThread::Spectators /> }
                                }
                            />
                        </ProtectedParentRoute>
                        <ProtectedRoute
                            condition=is_logged_in
                            path=path!("/account")
                            redirect_path=|| untrack(login_redirect_url)
                            view=|| view! { <Account /> }
                        />
                        <Route
                            path=path!("/challenge/:nanoid")
                            view=|| view! { <ChallengeView /> }
                        />
                        <Route path=path!("/analysis") view=|| view! { <Analysis /> } />
                        <Route path=path!("/analysis/:nanoid") view=|| view! { <Analysis /> } />
                        <ProtectedRoute
                            condition=is_logged_in
                            path=path!("/config")
                            redirect_path=|| untrack(login_redirect_url)
                            view=|| view! { <Config /> }
                        />
                        <ProtectedRoute
                            condition=is_logged_in
                            path=path!("/notifications")
                            redirect_path=|| untrack(login_redirect_url)
                            view=|| view! { <Notifications /> }
                        />
                        <TournamentRoutes />
                        <ProtectedRoute
                            condition=is_logged_in
                            path=path!("/tournaments/create")
                            redirect_path=|| untrack(login_redirect_url)
                            view=|| view! { <TournamentCreateChooser /> }
                        />
                        <ProtectedRoute
                            condition=is_logged_in
                            path=path!("/tournaments/create/arena")
                            redirect_path=|| untrack(login_redirect_url)
                            view=|| {
                                view! { <TournamentCreate kind=TournamentCreationKind::Arena /> }
                            }
                        />
                        <ProtectedRoute
                            condition=is_logged_in
                            path=path!("/tournaments/create/swiss")
                            redirect_path=|| untrack(login_redirect_url)
                            view=|| {
                                view! { <TournamentCreate kind=TournamentCreationKind::Swiss /> }
                            }
                        />
                        <ProtectedRoute
                            condition=is_logged_in
                            path=path!("/tournaments/create/round-robin")
                            redirect_path=|| untrack(login_redirect_url)
                            view=|| {
                                view! {
                                    <TournamentCreate kind=TournamentCreationKind::RoundRobin />
                                }
                            }
                        />
                        <ProtectedRoute
                            condition=is_logged_in
                            path=path!("/tournaments/create/elimination")
                            redirect_path=|| untrack(login_redirect_url)
                            view=|| {
                                view! {
                                    <TournamentCreate kind=TournamentCreationKind::Elimination />
                                }
                            }
                        />
                        <ParentRoute
                            path=path!("/tournaments")
                            view=|| {
                                view! {
                                    <Tournaments>
                                        <Outlet />
                                    </Tournaments>
                                }
                            }
                        >
                            <Route
                                path=path!("")
                                view=|| {
                                    view! {
                                        <TournamentList category=TournamentCategory::Upcoming />
                                    }
                                }
                            />
                            <Route
                                path=path!("in-progress")
                                view=|| {
                                    view! {
                                        <TournamentList category=TournamentCategory::InProgress />
                                    }
                                }
                            />
                            <Route
                                path=path!("finished")
                                view=|| {
                                    view! {
                                        <TournamentList category=TournamentCategory::Finished />
                                    }
                                }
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
                                    view=|| {
                                        view! {
                                            <TournamentList category=TournamentCategory::Organizing />
                                        }
                                    }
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
                                    view=|| {
                                        view! {
                                            <TournamentList category=TournamentCategory::Invitations />
                                        }
                                    }
                                />
                            </ProtectedParentRoute>
                        </ParentRoute>
                        <Route path=path!("/donate") view=|| view! { <Donate /> } />
                        <Route path=path!("/faq") view=|| view! { <Faq /> } />
                        <Route path=path!("/privacy") view=|| view! { <Privacy /> } />
                        <Route path=path!("/terms") view=|| view! { <Terms /> } />
                        <Route path=path!("/puzzles") view=|| view! { <Puzzles /> } />
                        <Route path=path!("/rules") view=|| view! { <Rules /> } />
                        <Route path=path!("/strategy") view=|| view! { <Strategy /> } />
                        <Route path=path!("/resources") view=|| view! { <Resources /> } />
                        <Route path=path!("/tutorial") view=|| view! { <Tutorial /> } />
                        <Route path=path!("/rules_summary") view=|| view! { <RulesSummary /> } />
                        <Route path=path!("/game/:nanoid") view=|| view! { <Play /> } />
                        <ProtectedRoute
                            condition=is_admin
                            path=path!("/admin")
                            redirect_path=|| "/"
                            view=|| view! { <Admin /> }
                        />
                        <ProtectedRoute
                            condition=is_admin
                            path=path!("/admin/telemetry")
                            redirect_path=|| "/"
                            view=|| view! { <AdminTelemetry /> }
                        />
                        <ProtectedRoute
                            condition=is_admin
                            path=path!("/admin/push-metrics")
                            redirect_path=|| "/"
                            view=|| view! { <AdminPushMetrics /> }
                        />
                    </ParentRoute>
                </Routes>
            </Router>
            <DirectChallengeModal state=direct_challenge />
        </I18nContextProvider>
    }
}
