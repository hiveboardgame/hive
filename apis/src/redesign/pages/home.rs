use crate::{
    i18n::*,
    providers::games::GamesSignal,
    redesign::{
        layouts::app_shell::AppShell,
        sections::{
            live_games::{is_whc, LiveGames},
            ongoing_games::OngoingGames,
            open_challenges::OpenChallenges,
            support_us::SupportUs,
        },
    },
};
use leptos::prelude::*;

#[component]
pub fn Home() -> impl IntoView {
    let i18n = use_i18n();
    let games = expect_context::<GamesSignal>();
    // Championship games move the live list up on phones.
    let championship = Memo::new(move |_| {
        games.live.with(|live| {
            live.live_games
                .values()
                .any(|game| !game.finished && is_whc(game))
        })
    });
    view! {
        <AppShell own_appeal=true>
            <h1 class="sr-only">{move || t_string!(i18n, header.home)}</h1>
            <div class="grid gap-6 lg:items-start lg:grid-cols-[minmax(0,1fr)_26rem]">
                <OngoingGames class="lg:col-start-1 lg:row-start-1" />
                <div
                    id="tutorial-open-challenges"
                    class="min-w-0 lg:col-start-2 lg:row-span-2 lg:row-start-1"
                    class=("max-lg:order-1", move || championship.get())
                >
                    <OpenChallenges />
                </div>
                <LiveGames class="lg:col-start-1 lg:row-start-2" />
                <SupportUs class="sm:hidden max-lg:order-2" />
            </div>
        </AppShell>
    }
}
