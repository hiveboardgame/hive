use super::details::RatingDetails;
use crate::{
    common::game_speed_label,
    components::atoms::rating::Rating,
    functions::games::get::get_rating_history_resource,
    i18n::*,
    redesign::{
        parts::{
            rating_chart::{RatingChart, RatingSeries},
            sparkline::Sparkline,
            speed_icon::SpeedIcon,
        },
        primitives::sheet::Sheet,
    },
    responses::{RatingResponse, UserResponse},
};
use chrono::Utc;
use futures_util::future::join_all;
use leptos::prelude::*;
use leptos_use::use_media_query;
use shared_types::GameSpeed;

#[component]
pub fn ProfileRatings(user: UserResponse) -> impl IntoView {
    let i18n = use_i18n();
    let ratings = StoredValue::new(
        GameSpeed::all_rated_games()
            .iter()
            .filter_map(|speed| {
                user.ratings
                    .get(speed)
                    .filter(|rating| rating.played > 0)
                    .cloned()
            })
            .collect::<Vec<_>>(),
    );
    let wide = use_media_query("(min-width: 640px)");
    let selected = RwSignal::new(None::<RatingResponse>);
    let open = RwSignal::new(false);
    let title = move || {
        selected
            .with(|rating| rating.as_ref().map(|rating| rating.speed))
            .map(|speed| game_speed_label(i18n, speed).to_string())
            .unwrap_or_default()
    };
    view! {
        <Show when=move || ratings.with_value(|ratings| !ratings.is_empty())>
            // Three columns hold the five speeds and the puzzle rating to come.
            <h2 class="mt-2 type-title text-heading">
                {move || t_string!(i18n, redesign.profile.ratings)}
            </h2>
            <Show
                when=move || wide.get()
                fallback=move || {
                    view! {
                        <RatingOverview
                            ratings=ratings.get_value()
                            on_select=Callback::new(move |rating| {
                                selected.set(Some(rating));
                                open.set(true);
                            })
                        />
                    }
                }
            >
                <div class="grid grid-cols-5 gap-2">
                    {ratings
                        .get_value()
                        .into_iter()
                        .map(|rating| {
                            view! {
                                <RatingTile
                                    rating
                                    on_select=Callback::new(move |rating| {
                                        selected.set(Some(rating));
                                        open.set(true);
                                    })
                                />
                            }
                        })
                        .collect_view()}
                </div>
            </Show>
        </Show>
        <Sheet open title=title close_label=move || t_string!(i18n, common.close)>
            {move || { selected.get().map(|rating| view! { <RatingDetails rating /> }) }}
        </Sheet>
    }
}

fn speed_stroke(speed: GameSpeed) -> &'static str {
    match speed {
        GameSpeed::Bullet => "var(--hg-speed-bullet)",
        GameSpeed::Blitz => "var(--hg-speed-blitz)",
        GameSpeed::Rapid => "var(--hg-speed-rapid)",
        GameSpeed::Classic => "var(--hg-speed-classic)",
        _ => "var(--hg-speed-correspondence)",
    }
}

/// Every speed's history on one chart, with the current ratings as its legend.
#[component]
fn RatingOverview(
    ratings: Vec<RatingResponse>,
    on_select: Callback<RatingResponse>,
) -> impl IntoView {
    let i18n = use_i18n();
    let played = StoredValue::new(
        ratings
            .iter()
            .map(|rating| (rating.user_uid, rating.speed))
            .collect::<Vec<_>>(),
    );
    let histories = LocalResource::new(move || {
        join_all(
            played
                .get_value()
                .into_iter()
                .map(|(user, speed)| async move {
                    let history = get_rating_history_resource(user, speed)
                        .await
                        .unwrap_or_default();
                    let mut points = history
                        .into_iter()
                        .map(|entry| (entry.updated_at.timestamp(), entry.rating))
                        .collect::<Vec<_>>();
                    points.sort_by_key(|(time, _)| *time);
                    RatingSeries {
                        stroke: speed_stroke(speed),
                        points,
                    }
                }),
        )
    });
    view! {
        <div class="flex flex-col gap-3 p-3 rounded-md border border-border bg-card">
            <div class="min-h-40">
                {move || {
                    histories
                        .get()
                        .map(|series| {
                            view! { <RatingChart series now=Utc::now().timestamp() /> }
                        })
                }}
            </div>
            <div class="flex gap-1 justify-between">
                {ratings
                    .into_iter()
                    .map(|rating| {
                        let speed = rating.speed;
                        let value = rating.rating;
                        let certainty = rating.certainty.clone();
                        view! {
                            <button
                                type="button"
                                class="flex gap-1 justify-center items-center px-1.5 h-6 text-black rounded-full cursor-pointer outline-none focus-visible:ring-2 type-chip focus-visible:ring-ring"
                                style:background=speed_stroke(speed)
                                on:click=move |_| on_select.run(rating.clone())
                            >
                                <SpeedIcon speed class="size-3.5" />
                                <span class="sr-only">{move || game_speed_label(i18n, speed)}</span>
                                <Rating value=value certainty=certainty.clone() />
                            </button>
                        }
                    })
                    .collect_view()}
            </div>
        </div>
    }
}

#[component]
fn RatingTile(rating: RatingResponse, on_select: Callback<RatingResponse>) -> impl IntoView {
    let i18n = use_i18n();
    let speed = rating.speed;
    let value = rating.rating;
    let certainty = rating.certainty.clone();
    let played = rating.played;
    let user_id = rating.user_uid;
    let history = LocalResource::new(move || get_rating_history_resource(user_id, speed));
    view! {
        <button
            type="button"
            class="flex flex-col gap-1 items-center p-2 min-w-0 rounded-md border transition-colors cursor-pointer outline-none focus-visible:ring-2 border-border bg-card hover:bg-background-hover focus-visible:ring-ring"
            aria-label=move || {
                format!(
                    "{}: {value}, {}",
                    game_speed_label(i18n, speed),
                    t_string!(i18n, profile.games_played, count = played),
                )
            }
            on:click=move |_| on_select.run(rating.clone())
        >
            <span class="flex gap-1.5 items-center type-body">
                <SpeedIcon speed class="size-4" />
                <Rating value=value certainty=certainty.clone() />
            </span>
            // Reserves the line's height while the history loads.
            <span class="w-full h-6">
                {move || {
                    history
                        .get()
                        .and_then(Result::ok)
                        .map(|history| {
                            view! {
                                <Sparkline values=history.iter().map(|h| h.rating).collect() />
                            }
                        })
                }}
            </span>
        </button>
    }
}
