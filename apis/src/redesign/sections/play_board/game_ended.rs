use crate::{
    common::{display_username, format_game_result, RatingChangeInfo},
    components::{
        atoms::{download_pgn::DownloadPgnAction, realtime_paused_notice::RealtimePausedNotice},
        molecules::arena_game_follow_up::ArenaGameFollowUp,
    },
    hooks::{
        analysis_href::use_analysis_href,
        finished_game::{use_finished_game_actions, FinishedGameActions},
    },
    i18n::*,
    providers::{
        game_state::{GameStateStore, GameStateStoreFields},
        AuthContext,
    },
    redesign::{
        parts::player_label::{PlayerLabel, PlayerLabelSize},
        primitives::{
            button::{Button, ButtonLink, ButtonVariant},
            float_menu::use_dialog_focus,
            mask_icon::MaskIcon,
        },
    },
    responses::GameResponse,
};
use hive_lib::Color;
use leptos::{ev, html, prelude::*};
use leptos_icons::Icon;
use leptos_use::use_event_listener;
use shared_types::{rounded_rating_change, tournament::Format};

#[component]
pub fn GameEnded(open: RwSignal<bool>) -> impl IntoView {
    let game_response = expect_context::<GameStateStore>().game_response();
    let finished = expect_context::<GameStateStore>().is_finished();
    view! {
        <Show when=move || {
            open.get() && finished.get()
        }>
            {move || {
                game_response.with(|game| game.clone()).map(|game| view! { <Panel game open /> })
            }}
        </Show>
    }
}

#[component]
fn Panel(game: GameResponse, open: RwSignal<bool>) -> impl IntoView {
    let i18n = use_i18n();
    let panel = NodeRef::<html::Section>::new();
    let result = format_game_result(i18n, &game);
    let change = RatingChangeInfo::from_game_response(&game);
    let _ = use_event_listener(window(), ev::keydown, move |event| {
        if event.key() == "Escape" {
            open.set(false);
        }
    });
    let rated = game.rated;
    let players = [
        (
            game.white_player.clone(),
            change.white_rating,
            change.white_rating_change,
            false,
        ),
        (
            game.black_player.clone(),
            change.black_rating,
            change.black_rating_change,
            true,
        ),
    ];
    let stored = StoredValue::new(game);
    use_dialog_focus(open.into(), panel);
    view! {
        <section
            node_ref=panel
            tabindex="-1"
            role="dialog"
            aria-label=move || t_string!(i18n, redesign.game_ended.title)
            class="overflow-y-auto absolute inset-x-2 z-40 p-3 rounded-xl glass !bg-popover/95 max-h-[calc(100%-9rem)] bottom-[calc(8.25rem+env(safe-area-inset-bottom))]"
        >
            <div class="flex gap-2 justify-between items-center">
                <h2 class="type-title text-heading">
                    {move || t_string!(i18n, redesign.game_ended.title)}
                </h2>
                <Button
                    variant=ButtonVariant::Outline
                    class="p-0 size-8"
                    attr:aria-label=move || t_string!(i18n, common.close)
                    on:click=move |_| open.set(false)
                >
                    <Icon icon=icondata_lu::LuX attr:class="size-4" />
                </Button>
            </div>
            <p class="type-small text-muted-foreground">{result}</p>
            <div class="flex gap-2 justify-between items-start mt-3">
                {players
                    .into_iter()
                    .map(|(player, rating, change, right)| {
                        let change = rounded_rating_change(change);
                        let note = (rated).then(|| format!("{change:+}"));
                        view! {
                            <PlayerLabel
                                name=display_username(i18n, player.deleted, &player.username)
                                rating=rating
                                bot=player.bot
                                align_end=right
                                size=PlayerLabelSize::Card
                                note=note
                            />
                        }
                    })
                    .collect_view()}
            </div>
            <MoveQuality />
            <FollowUp game=stored />
        </section>
    }
}

/// The counts need engine analysis of every move, which the site does not have yet.
#[component]
fn MoveQuality() -> impl IntoView {
    let i18n = use_i18n();
    let row = move |label: Signal<String>| {
        view! {
            <div class="grid items-center h-8 grid-cols-[3rem_1fr_3rem] type-small">
                <span class="text-sm">"–"</span>
                <span class="text-center">{move || label.get()}</span>
                <span class="text-sm text-right">"–"</span>
            </div>
        }
    };
    view! {
        <div class="flex flex-col my-3">
            {row(Signal::derive(move || t_string!(i18n, redesign.game_ended.good_moves).into()))}
            {row(Signal::derive(move || t_string!(i18n, redesign.game_ended.great_moves).into()))}
            {row(Signal::derive(move || t_string!(i18n, redesign.game_ended.mistakes).into()))}
            {row(Signal::derive(move || t_string!(i18n, redesign.game_ended.blunders).into()))}
            <p class="text-center type-micro text-muted-foreground">
                {move || t_string!(i18n, redesign.game_ended.soon)}
            </p>
        </div>
    }
}

#[component]
fn FollowUp(game: StoredValue<GameResponse>) -> impl IntoView {
    let i18n = use_i18n();
    let game_state = expect_context::<GameStateStore>();
    let identity = expect_context::<AuthContext>().identity;
    let user_color = game_state.user_color_as_signal(identity);
    let tournament = game.with_value(|game| {
        game.tournament
            .as_ref()
            .map(|t| (t.tournament_id.clone(), t.format == Format::Arena))
    });
    let FinishedGameActions {
        rematch,
        rematch_text,
        rematch_sent,
        new_opponent,
        realtime_blocked,
        ..
    } = use_finished_game_actions();
    let analysis_href = use_analysis_href();
    let is_player = move || matches!(user_color.get(), Some(Color::White | Color::Black));
    view! {
        <div class="flex flex-col gap-2 [&_a]:h-9 [&_a]:border-0 [&_button]:h-9 [&_button]:border-0 [&_a]:bg-muted [&_button:not(.bg-primary)]:bg-muted">
            <DownloadPgnAction
                game
                class="w-full"
                save_icon=true
                label=move || t_string!(i18n, redesign.game_ended.save)
            />
            {move || {
                view! {
                    <ButtonLink href=analysis_href() variant=ButtonVariant::Outline>
                        <Icon icon=icondata_lu::LuMicroscope attr:class="size-4" />
                        {move || t_string!(i18n, redesign.game_ended.analyze)}
                    </ButtonLink>
                }
            }}
            <Show when=move || realtime_blocked.get()>
                <RealtimePausedNotice />
            </Show>
            {match tournament {
                Some((tournament_id, true)) => {
                    view! {
                        <Show when=is_player>
                            <ArenaGameFollowUp tournament_id=tournament_id.clone() />
                        </Show>
                    }
                        .into_any()
                }
                Some((tournament_id, false)) => {
                    view! {
                        <ButtonLink href=format!(
                            "/tournament/{tournament_id}",
                        )>
                            {move || t_string!(i18n, redesign.game_ended.view_tournament)}
                        </ButtonLink>
                    }
                        .into_any()
                }
                None => {
                    view! {
                        <Show when=is_player>
                            <Button
                                variant=ButtonVariant::Outline
                                attr:disabled=move || rematch_sent.get() || realtime_blocked.get()
                                on:click=move |_| rematch.run(())
                            >
                                <Icon icon=icondata_lu::LuRefreshCw attr:class="size-4" />
                                {move || rematch_text.get()}
                            </Button>
                            <Button
                                attr:disabled=move || realtime_blocked.get()
                                on:click=move |_| new_opponent.run(())
                            >
                                <MaskIcon src="/assets/redesign/icons/new-game.svg" />
                                {move || t_string!(i18n, tournaments.pairing.new_game)}
                            </Button>
                        </Show>
                    }
                        .into_any()
                }
            }}
        </div>
    }
}
