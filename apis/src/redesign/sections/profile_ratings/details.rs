use crate::{
    components::atoms::{rating::Rating, rating_history::RatingGraph},
    i18n::*,
    responses::RatingResponse,
};
use leptos::prelude::*;

#[component]
pub fn RatingDetails(rating: RatingResponse) -> impl IntoView {
    let i18n = use_i18n();
    let win_rate = if rating.played > 0 {
        rating.win as f64 / rating.played as f64 * 100.0
    } else {
        0.0
    };
    view! {
        <div class="grid grid-cols-2 gap-2">
            <Metric label=move || t_string!(i18n, redesign.profile.rating)>
                <Rating value=rating.rating certainty=rating.certainty.clone() />
            </Metric>
            <Metric label=move || {
                t_string!(i18n, redesign.profile.win_rate)
            }>{format!("{win_rate:.1}%")}</Metric>
        </div>
        <div class="grid grid-cols-4 gap-2">
            <Metric label=move || t_string!(i18n, redesign.profile.total)>{rating.played}</Metric>
            <Metric label=move || t_string!(i18n, redesign.profile.win)>{rating.win}</Metric>
            <Metric label=move || t_string!(i18n, redesign.profile.loss)>{rating.loss}</Metric>
            <Metric label=move || t_string!(i18n, redesign.profile.draw)>{rating.draw}</Metric>
        </div>
        <RatingGraph user_id=rating.user_uid game_speed=rating.speed />
    }
}

#[component]
fn Metric(#[prop(into)] label: TextProp, children: Children) -> impl IntoView {
    view! {
        <div class="p-2 min-w-0 text-center rounded-md bg-muted">
            <div class="truncate type-micro text-muted-foreground">{move || label.get()}</div>
            <div class="tabular-nums type-title text-foreground">{children()}</div>
        </div>
    }
}
