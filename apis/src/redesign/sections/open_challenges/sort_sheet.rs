use super::options::ChallengeSort;
use crate::{
    i18n::*,
    redesign::parts::{
        list_sort::Direction,
        options_sheet::OptionsSheet,
        sort_rows::{FlagRow, SortRow},
    },
};
use leptos::prelude::*;

#[component]
pub fn ChallengeSortSheet(open: RwSignal<bool>, sort: RwSignal<ChallengeSort>) -> impl IntoView {
    let i18n = use_i18n();
    let changed = Signal::derive(move || sort.get() != ChallengeSort::default());
    view! {
        <OptionsSheet
            open
            title=move || t_string!(i18n, redesign.controls.sort)
            changed
            on_reset=move |()| sort.set(ChallengeSort::default())
        >
            <SortRow
                label=move || t_string!(i18n, redesign.sort.created)
                direction=move || sort.get().created
                on_select=move |()| sort.update(|s| Direction::cycle(&mut s.created))
            />
            <SortRow
                label=move || t_string!(i18n, redesign.sort.time)
                direction=move || sort.get().time
                on_select=move |()| sort.update(|s| Direction::cycle(&mut s.time))
            />
            <SortRow
                label=move || t_string!(i18n, redesign.sort.opponent_rating)
                direction=move || sort.get().rating
                on_select=move |()| sort.update(|s| Direction::cycle(&mut s.rating))
            />
            <FlagRow
                label=move || t_string!(i18n, redesign.sort.rated_first)
                on=move || sort.get().rated_first
                on_toggle=move |()| sort.update(|s| s.rated_first = !s.rated_first)
            />
            <FlagRow
                label=move || t_string!(i18n, redesign.sort.full_first)
                on=move || sort.get().full_first
                on_toggle=move |()| sort.update(|s| s.full_first = !s.full_first)
            />
        </OptionsSheet>
    }
}
