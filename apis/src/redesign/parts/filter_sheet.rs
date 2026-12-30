use crate::{
    i18n::*,
    redesign::{
        parts::{
            list_filter::{
                preset_speed,
                ListFilter,
                CUSTOM_TIME,
                PAIRINGS,
                RATING_BANDS,
                TIME_PRESETS,
            },
            options_sheet::{ChoiceGroup, OptionsSheet},
            speed_icon::SpeedIcon,
        },
        primitives::option_row::{Indicator, OptionRow},
    },
};
use leptos::prelude::*;

fn indicator(checked: bool) -> Indicator {
    if checked {
        Indicator::Check
    } else {
        Indicator::Off
    }
}

#[component]
pub fn FilterSheet(
    open: RwSignal<bool>,
    filter: RwSignal<ListFilter>,
    #[prop(optional)] with_pairing: bool,
) -> impl IntoView {
    let i18n = use_i18n();
    let changed = Signal::derive(move || filter.get() != ListFilter::default());
    let pairing_label = move |index: usize| match index {
        0 => t_string!(i18n, redesign.filter.human_vs_human),
        1 => t_string!(i18n, redesign.filter.human_vs_bot),
        _ => t_string!(i18n, redesign.filter.bot_vs_bot),
    };
    view! {
        <OptionsSheet
            open
            title=move || t_string!(i18n, redesign.controls.filter)
            changed
            on_reset=move |()| filter.set(ListFilter::default())
        >
            {with_pairing
                .then(|| {
                    view! {
                        <ChoiceGroup title=move || {
                            t_string!(i18n, redesign.filter.players)
                        }>
                            {(0..PAIRINGS)
                                .map(|index| {
                                    view! {
                                        <OptionRow
                                            label=move || pairing_label(index)
                                            indicator=move || indicator(filter.get().pairing[index])
                                            on_select=move |()| {
                                                filter.update(|f| f.pairing[index] = !f.pairing[index])
                                            }
                                        />
                                    }
                                })
                                .collect_view()}
                        </ChoiceGroup>
                    }
                })}
            <ChoiceGroup title=move || t_string!(i18n, redesign.filter.variant)>
                <OptionRow
                    label=move || t_string!(i18n, profile.expansion_buttons.basic)
                    indicator=move || indicator(filter.get().variant[0])
                    on_select=move |()| filter.update(|f| f.variant[0] = !f.variant[0])
                />
                <OptionRow
                    label=move || t_string!(i18n, profile.expansion_buttons.full)
                    indicator=move || indicator(filter.get().variant[1])
                    on_select=move |()| filter.update(|f| f.variant[1] = !f.variant[1])
                />
            </ChoiceGroup>
            <ChoiceGroup title=move || t_string!(i18n, redesign.filter.mode)>
                <OptionRow
                    label=move || t_string!(i18n, game.rated)
                    indicator=move || indicator(filter.get().mode[0])
                    on_select=move |()| filter.update(|f| f.mode[0] = !f.mode[0])
                />
                <OptionRow
                    label=move || t_string!(i18n, game.casual)
                    indicator=move || indicator(filter.get().mode[1])
                    on_select=move |()| filter.update(|f| f.mode[1] = !f.mode[1])
                />
            </ChoiceGroup>
            <ChoiceGroup title=move || {
                t_string!(i18n, redesign.filter.time)
            }>
                {TIME_PRESETS
                    .iter()
                    .enumerate()
                    .map(|(index, (base, increment))| {
                        view! {
                            <OptionRow
                                label=format!("{}+{}", base / 60, increment)
                                indicator=move || indicator(filter.get().time[index])
                                on_select=move |()| {
                                    filter.update(|f| f.time[index] = !f.time[index])
                                }
                                icon=move || {
                                    view! { <SpeedIcon speed=preset_speed(index) class="size-4" /> }
                                }
                            />
                        }
                    })
                    .collect_view()}
                <OptionRow
                    label=move || t_string!(i18n, redesign.filter.custom)
                    indicator=move || indicator(filter.get().time[CUSTOM_TIME])
                    on_select=move |()| {
                        filter.update(|f| f.time[CUSTOM_TIME] = !f.time[CUSTOM_TIME])
                    }
                />
            </ChoiceGroup>
            <ChoiceGroup title=move || {
                if with_pairing {
                    t_string!(i18n, redesign.filter.players_rating)
                } else {
                    t_string!(i18n, redesign.filter.opponent_rating)
                }
            }>
                {RATING_BANDS
                    .iter()
                    .enumerate()
                    .map(|(index, band)| {
                        view! {
                            <OptionRow
                                label=*band
                                indicator=move || indicator(filter.get().rating[index])
                                on_select=move |()| {
                                    filter.update(|f| f.rating[index] = !f.rating[index])
                                }
                            />
                        }
                    })
                    .collect_view()}
            </ChoiceGroup>
        </OptionsSheet>
    }
}
