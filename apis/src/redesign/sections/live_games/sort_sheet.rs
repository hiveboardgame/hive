use super::options::LiveSort;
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
pub fn LiveSortSheet(open: RwSignal<bool>, sort: RwSignal<LiveSort>) -> impl IntoView {
    let i18n = use_i18n();
    let changed = Signal::derive(move || sort.get() != LiveSort::default());
    view! {
        <OptionsSheet
            open
            title=move || t_string!(i18n, redesign.controls.sort)
            changed
            on_reset=move |()| sort.set(LiveSort::default())
        >
            <SortRow
                label=move || t_string!(i18n, redesign.sort.time)
                direction=move || sort.get().time
                on_select=move |()| sort.update(|s| Direction::cycle(&mut s.time))
            />
            <SortRow
                label=move || t_string!(i18n, redesign.sort.players_rating)
                direction=move || sort.get().players_rating
                on_select=move |()| sort.update(|s| Direction::cycle(&mut s.players_rating))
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
            <FlagRow
                label=move || t_string!(i18n, redesign.sort.humans_first)
                on=move || sort.get().humans_first
                on_toggle=move |()| sort.update(|s| s.humans_first = !s.humans_first)
            />
        </OptionsSheet>
    }
}
