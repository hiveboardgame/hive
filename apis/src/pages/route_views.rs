use super::{
    account::Account,
    admin::Admin,
    admin_push_metrics::AdminPushMetrics,
    admin_telemetry::AdminTelemetry,
    analysis::AnalysisRoute,
    challenge_view::ChallengeView,
    config::Config,
    faq::Faq,
    information::{Information, InformationPage},
    messages::{render_messages, MessagesPage},
    notifications::Notifications,
    play::Play,
    puzzles::Puzzles,
    register::Register,
    rules::Rules,
    rules_summary::RulesSummary,
    strategy::Strategy,
    top_players::{TopBots, TopPlayers},
    tutorial::Tutorial,
};
use crate::components::organisms::dropdowns::chat::ChatDropdown;
use leptos::prelude::*;
use shared_types::GameId;
#[cfg(feature = "split-routes")]
use std::future::Future;

#[cfg(feature = "split-routes")]
#[derive(Clone)]
pub(crate) struct SplitView<Render, Preload> {
    pub(crate) render: Render,
    pub(crate) preload: Preload,
}

#[cfg(feature = "split-routes")]
impl<Render, Preload, ViewFuture, PreloadFuture> leptos_router::ChooseView
    for SplitView<Render, Preload>
where
    Render: FnOnce() -> ViewFuture + Clone + Send + 'static,
    Preload: Fn() -> PreloadFuture + Clone + Send + 'static,
    ViewFuture: Future<Output = AnyView>,
    PreloadFuture: Future<Output = ()>,
{
    async fn choose(self) -> AnyView {
        (self.render)().await
    }

    async fn preload(&self) {
        (self.preload)().await;
    }
}

// A guarded route calls this inside its existing Transition after access is granted.
macro_rules! deferred_view {
    ($render:expr) => {{
        #[cfg(feature = "split-routes")]
        {
            Suspend::new($render).into_any()
        }
        #[cfg(not(feature = "split-routes"))]
        {
            $render
        }
    }};
}

// The router awaits a route module before hydrating its server-rendered nodes.
macro_rules! grouped_route {
    ($render:path, $preload:path, $page:expr) => {{
        let page = $page;
        #[cfg(feature = "split-routes")]
        {
            $crate::pages::route_views::SplitView {
                render: move || $render(page),
                preload: || async {
                    #[cfg(target_arch = "wasm32")]
                    $preload().await;
                },
            }
        }
        #[cfg(not(feature = "split-routes"))]
        {
            move || $render(page)
        }
    }};
}

// A route with data can use the router's preload step with the same renderer
// that other pages in its group use.
macro_rules! deferred_route {
    ($vis:vis $route:ident for $data:ty, $render:path, $preload:path, $page:path) => {
        #[cfg(feature = "split-routes")]
        impl leptos_router::LazyRoute for $data {
            fn data() -> Self {
                Self::new()
            }

            async fn view(this: Self) -> AnyView {
                $render($page(this)).await
            }

            async fn preload() {
                #[cfg(target_arch = "wasm32")]
                $preload().await;
            }
        }

        $vis fn $route() -> impl leptos_router::ChooseView {
            #[cfg(feature = "split-routes")]
            {
                leptos_router::Lazy::<$data>::new()
            }
            #[cfg(not(feature = "split-routes"))]
            {
                || $render($page(<$data>::new()))
            }
        }
    };
}

pub(crate) use deferred_route;
pub(crate) use deferred_view;
pub(crate) use grouped_route;

#[derive(Clone, Copy)]
pub(crate) enum GamePage {
    Live,
    Analysis(AnalysisRoute),
    Challenge,
    MobileChat(Signal<Option<GameId>>),
}

#[cfg_attr(feature = "split-routes", leptos::lazy)]
pub(crate) fn render_game(page: GamePage) -> AnyView {
    match page {
        GamePage::Live => view! { <Play /> }.into_any(),
        GamePage::Analysis(route) => route.render(),
        GamePage::Challenge => view! { <ChallengeView /> }.into_any(),
        GamePage::MobileChat(current_game_id) => {
            view! { <ChatDropdown current_game_id /> }.into_any()
        }
    }
}

pub(crate) fn game_route(page: GamePage) -> impl leptos_router::ChooseView {
    grouped_route!(render_game, __preload_render_game, page)
}

#[derive(Clone, Copy)]
pub(crate) enum ContentPage {
    Donate,
    Faq,
    Privacy,
    Puzzles,
    Registration,
    Resources,
    Rules,
    RulesSummary,
    Strategy,
    Terms,
    TopBots,
    TopPlayers,
    Tutorial,
}

#[cfg_attr(feature = "split-routes", leptos::lazy)]
fn render_content(page: ContentPage) -> AnyView {
    match page {
        ContentPage::Donate => view! { <Information page=InformationPage::Donate /> }.into_any(),
        ContentPage::Faq => view! { <Faq /> }.into_any(),
        ContentPage::Privacy => view! { <Information page=InformationPage::Privacy /> }.into_any(),
        ContentPage::Puzzles => view! { <Puzzles /> }.into_any(),
        ContentPage::Registration => view! { <Register /> }.into_any(),
        ContentPage::Resources => {
            view! { <Information page=InformationPage::Resources /> }.into_any()
        }
        ContentPage::Rules => view! { <Rules /> }.into_any(),
        ContentPage::RulesSummary => view! { <RulesSummary /> }.into_any(),
        ContentPage::Strategy => view! { <Strategy /> }.into_any(),
        ContentPage::Terms => view! { <Information page=InformationPage::Terms /> }.into_any(),
        ContentPage::TopBots => view! { <TopBots /> }.into_any(),
        ContentPage::TopPlayers => view! { <TopPlayers /> }.into_any(),
        ContentPage::Tutorial => view! { <Tutorial /> }.into_any(),
    }
}

pub(crate) fn content_route(page: ContentPage) -> impl leptos_router::ChooseView {
    grouped_route!(render_content, __preload_render_content, page)
}

#[derive(Clone, Copy)]
pub(crate) enum MemberPage {
    Account,
    Preferences,
    Notifications,
    Messages(MessagesPage),
}

#[cfg_attr(feature = "split-routes", leptos::lazy)]
fn render_member(page: MemberPage) -> AnyView {
    match page {
        MemberPage::Account => view! { <Account /> }.into_any(),
        MemberPage::Preferences => view! { <Config /> }.into_any(),
        MemberPage::Notifications => view! { <Notifications /> }.into_any(),
        MemberPage::Messages(page) => render_messages(page),
    }
}

pub(crate) fn member_view(page: MemberPage) -> impl Fn() -> AnyView + Clone {
    move || deferred_view!(render_member(page))
}

pub(crate) fn message_view(page: MessagesPage) -> impl Fn() -> AnyView + Clone {
    member_view(MemberPage::Messages(page))
}

#[derive(Clone, Copy)]
pub(crate) enum AdminPage {
    Dashboard,
    Telemetry,
    PushMetrics,
}

#[cfg_attr(feature = "split-routes", leptos::lazy)]
fn render_admin(page: AdminPage) -> AnyView {
    match page {
        AdminPage::Dashboard => view! { <Admin /> }.into_any(),
        AdminPage::Telemetry => view! { <AdminTelemetry /> }.into_any(),
        AdminPage::PushMetrics => view! { <AdminPushMetrics /> }.into_any(),
    }
}

pub(crate) fn admin_view(page: AdminPage) -> impl Fn() -> AnyView + Clone {
    move || deferred_view!(render_admin(page))
}
