use super::options::OngoingSort;
use crate::{
    i18n::*,
    redesign::parts::{options_sheet::OptionsSheet, sort_rows::FlagRow},
};
use leptos::prelude::*;

#[component]
pub fn OngoingSortSheet(open: RwSignal<bool>, sort: RwSignal<OngoingSort>) -> impl IntoView {
    let i18n = use_i18n();
    let changed = Signal::derive(move || sort.get() != OngoingSort::default());
    view! {
        <OptionsSheet
            open
            title=move || t_string!(i18n, redesign.controls.sort)
            changed
            on_reset=move |()| sort.set(OngoingSort::default())
        >
            <FlagRow
                label=move || t_string!(i18n, redesign.sort.my_turn_first)
                on=move || sort.get().my_turn_first
                on_toggle=move |()| sort.update(|s| s.my_turn_first = !s.my_turn_first)
            />
            <FlagRow
                label=move || t_string!(i18n, redesign.sort.least_time_first)
                on=move || sort.get().least_time_first
                on_toggle=move |()| sort.update(|s| s.least_time_first = !s.least_time_first)
            />
            <FlagRow
                label=move || t_string!(i18n, redesign.sort.against_humans_first)
                on=move || sort.get().against_humans_first
                on_toggle=move |()| {
                    sort.update(|s| s.against_humans_first = !s.against_humans_first)
                }
            />
        </OptionsSheet>
    }
}
