use crate::{
    i18n::*,
    redesign::{
        parts::list_sort::Direction,
        primitives::option_row::{Indicator, OptionRow},
    },
};
use leptos::prelude::*;

#[component]
pub fn SortRow(
    #[prop(into)] label: TextProp,
    direction: impl Fn() -> Option<Direction> + Send + Sync + Copy + 'static,
    #[prop(into)] on_select: Callback<()>,
) -> impl IntoView {
    let i18n = use_i18n();
    view! {
        <OptionRow
            label
            indicator=move || Direction::indicator(direction())
            hint=Signal::derive(move || Direction::hint(i18n, direction()))
            on_select
        />
    }
}

#[component]
pub fn FlagRow(
    #[prop(into)] label: TextProp,
    on: impl Fn() -> bool + Send + Sync + Copy + 'static,
    #[prop(into)] on_toggle: Callback<()>,
) -> impl IntoView {
    view! {
        <OptionRow
            label
            indicator=move || if on() { Indicator::Check } else { Indicator::Off }
            on_select=on_toggle
        />
    }
}
