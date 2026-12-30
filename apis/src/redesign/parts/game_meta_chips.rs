use crate::{
    common::{compact_realtime_clock, format_game_rating, format_time_control},
    i18n::*,
    redesign::{
        parts::speed_icon::SpeedIcon,
        primitives::{
            chip::{chip_class, Chip, ChipSize, ChipTone},
            popover::Popover,
        },
    },
};
use hive_lib::GameType;
use leptos::prelude::*;
use shared_types::{Clock, GameSpeed};

#[component]
pub fn GameMetaChips(
    game_type: GameType,
    rated: bool,
    speed: GameSpeed,
    clock: Option<Clock>,
    #[prop(optional)] size: ChipSize,
    #[prop(optional)] explain: bool,
) -> impl IntoView {
    let i18n = use_i18n();
    let is_full = game_type != GameType::Base;
    let variant = move || match game_type {
        GameType::Base => t_string!(i18n, profile.expansion_buttons.basic).to_string(),
        GameType::MLP => t_string!(i18n, profile.expansion_buttons.full).to_string(),
        other => other.to_string(),
    };
    let variant_info = move || {
        if is_full {
            t_string!(i18n, redesign.chip_info.full)
        } else {
            t_string!(i18n, redesign.chip_info.basic)
        }
    };
    let rated_info = move || {
        if rated {
            t_string!(i18n, redesign.chip_info.rated)
        } else {
            t_string!(i18n, redesign.chip_info.casual)
        }
    };
    let time_info = move || format_time_control(i18n, clock);
    let time_control = move || match clock {
        Some(Clock::Realtime(clock)) => compact_realtime_clock(clock),
        clock => format_time_control(i18n, clock),
    };
    let speed_class = if size == ChipSize::Small {
        "size-3.5"
    } else {
        "size-4"
    };
    let class = chip_class(ChipTone::Neutral, size, "");
    let rated_chip = move || format_game_rating(i18n, rated);
    let time_chip = move || {
        view! {
            <SpeedIcon speed class=speed_class />
            {time_control()}
        }
    };
    if explain {
        view! {
            <Popover class=class.clone() text=variant_info>
                {variant}
            </Popover>
            <Popover class=class.clone() text=rated_info>
                {rated_chip}
            </Popover>
            <Popover class=class text=time_info>
                {time_chip}
            </Popover>
        }
        .into_any()
    } else {
        view! {
            <Chip size>{variant}</Chip>
            <Chip size>{rated_chip}</Chip>
            <Chip size>{time_chip}</Chip>
        }
        .into_any()
    }
}
