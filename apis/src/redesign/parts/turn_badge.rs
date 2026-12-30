use crate::{
    i18n::*,
    redesign::primitives::chip::{Chip, ChipSize, ChipTone},
};
use leptos::prelude::*;
use leptos_i18n::I18nContext;
use leptos_icons::Icon;
use std::time::Duration;

fn format_time_left(i18n: I18nContext<Locale, I18nKeys>, left: Duration) -> String {
    let seconds = left.as_secs();
    let (days, hours, minutes) = (seconds / 86_400, seconds / 3_600 % 24, seconds / 60 % 60);
    if days > 0 {
        t_string!(
            i18n,
            redesign.duration.days_hours,
            days = days,
            hours = hours
        )
        .to_string()
    } else if hours > 0 {
        t_string!(
            i18n,
            redesign.duration.hours_minutes,
            hours = hours,
            minutes = minutes
        )
        .to_string()
    } else {
        t_string!(
            i18n,
            redesign.duration.minutes_seconds,
            minutes = minutes,
            seconds = seconds % 60
        )
        .to_string()
    }
}

#[component]
pub fn TurnBadge(
    my_turn: bool,
    #[prop(optional)] not_started: bool,
    #[prop(into)] time_left: Signal<Option<Duration>>,
) -> impl IntoView {
    let i18n = use_i18n();
    let turn = move || {
        if not_started {
            t_string!(i18n, common.not_started)
        } else if my_turn {
            t_string!(i18n, notifications.events.your_turn)
        } else {
            t_string!(i18n, redesign.waiting)
        }
    };
    let tone = if my_turn {
        ChipTone::Success
    } else {
        ChipTone::Neutral
    };
    view! {
        {move || match time_left.get() {
            Some(left) => {
                view! {
                    <span class="sr-only">{turn}</span>
                    <Chip size=ChipSize::Small tone>
                        <Icon icon=icondata_lu::LuAlarmClock attr:class="size-3.5" />
                        <span class="tabular-nums">{format_time_left(i18n, left)}</span>
                    </Chip>
                }
                    .into_any()
            }
            None => {
                // Without a time the pill says whose turn it is.
                view! {
                    <Chip size=ChipSize::Small tone>
                        {turn}
                    </Chip>
                }
                    .into_any()
            }
        }}
    }
}
