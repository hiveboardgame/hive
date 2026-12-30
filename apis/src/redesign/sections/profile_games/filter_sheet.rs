use crate::{
    common::game_speed_label,
    i18n::*,
    providers::{
        initial_profile_filters_for_tab,
        load_games,
        searchable_profile_filters_for_tab,
        FilterState,
        GamesSearchContext,
        ResultType,
    },
    redesign::{
        parts::{
            options_sheet::{ChoiceGroup, OptionsSheet},
            speed_icon::SpeedIcon,
        },
        primitives::option_row::{Indicator, OptionRow},
    },
};
use hive_lib::Color;
use leptos::prelude::*;
use shared_types::{GameProgress, GameSpeed};

fn indicator(checked: bool) -> Indicator {
    if checked {
        Indicator::Check
    } else {
        Indicator::Off
    }
}

#[derive(Clone, Copy)]
enum Choice {
    Color,
    Expansion,
    Rating,
}

impl Choice {
    fn get(self, state: &FilterState) -> Option<bool> {
        match self {
            Self::Color => state.color.map(|color| matches!(color, Color::White)),
            Self::Expansion => state.expansions,
            Self::Rating => state.rated,
        }
    }

    fn set(self, state: &mut FilterState, value: Option<bool>) {
        match self {
            Self::Color => {
                state.color = value.map(|white| if white { Color::White } else { Color::Black });
            }
            Self::Expansion => {
                state.expansions = value;
                if value == Some(false) && state.rated == Some(true) {
                    state.rated = Some(false);
                }
            }
            Self::Rating => {
                state.rated = value;
                if value == Some(true) {
                    if state.expansions == Some(false) {
                        state.expansions = Some(true);
                    }
                    state.speeds.retain(|speed| *speed != GameSpeed::Untimed);
                }
            }
        }
    }
}

#[component]
pub fn ProfileFilterSheet(
    open: RwSignal<bool>,
    tab: GameProgress,
    #[prop(into)] username: Signal<String>,
) -> impl IntoView {
    let i18n = use_i18n();
    let ctx = expect_context::<GamesSearchContext>();
    let pending = ctx.pending;
    let no_speeds = Signal::derive(move || pending.with(|state| state.speeds.is_empty()));
    let unchanged = Signal::derive(move || ctx.filters.get() == pending.get());
    let is_default = Signal::derive(move || {
        ctx.filters.get() == initial_profile_filters_for_tab(tab, None)
            && pending.get() == ctx.filters.get()
    });
    let search = move |filters: FilterState| {
        let filters = searchable_profile_filters_for_tab(filters, tab);
        ctx.filters.set(filters.clone());
        ctx.pending.set(filters.clone());
        ctx.has_more.set_value(true);
        ctx.is_first_batch.set_value(true);
        ctx.next_batch_token.set(None);
        load_games(
            filters,
            tab,
            username.get_untracked(),
            None,
            ctx.next_batch,
            ctx.initial_batch_size.get_untracked(),
        );
    };
    let apply = Callback::new(move |()| {
        if !unchanged.get_untracked() {
            search(pending.get_untracked());
        }
    });
    // Closing without Apply forgets what was picked.
    Effect::watch(
        move || open.get(),
        move |open, _, _| {
            if !open {
                pending.set(ctx.filters.get_untracked());
            }
        },
        false,
    );
    let reset = Callback::new(move |()| {
        search(initial_profile_filters_for_tab(tab, None));
        open.set(false);
    });
    let toggle_speed = move |speed: GameSpeed| {
        pending.update(|state| {
            if state.speeds.contains(&speed) {
                state.speeds.retain(|candidate| *candidate != speed);
            } else {
                state.speeds.push(speed);
            }
            if state.rated == Some(true) && state.speeds.contains(&GameSpeed::Untimed) {
                state.rated = if state.speeds.len() == 1 {
                    Some(false)
                } else {
                    None
                };
            }
        });
    };
    let choice_rows =
        move |choice: Choice,
              title: Signal<&'static str>,
              options: [(Option<bool>, Signal<&'static str>); 3]| {
            view! {
                <ChoiceGroup title=move || {
                    title.get()
                }>
                    {options
                        .into_iter()
                        .map(|(value, label)| {
                            view! {
                                <OptionRow
                                    label=move || label.get()
                                    indicator=move || indicator(
                                        pending.with(|state| choice.get(state)) == value,
                                    )
                                    on_select=move |()| {
                                        pending.update(|state| choice.set(state, value));
                                    }
                                />
                            }
                        })
                        .collect_view()}
                </ChoiceGroup>
            }
        };
    let any = Signal::derive(move || t_string!(i18n, common.any));
    view! {
        <OptionsSheet
            open
            title=move || t_string!(i18n, redesign.controls.filter)
            changed=Signal::derive(move || !is_default.get())
            on_reset=reset
            on_apply=apply
            cannot_apply=no_speeds
        >
            {choice_rows(
                Choice::Color,
                Signal::derive(move || t_string!(i18n, profile.player_color)),
                [
                    (Some(true), Signal::derive(move || t_string!(i18n, common.white))),
                    (Some(false), Signal::derive(move || t_string!(i18n, common.black))),
                    (None, any),
                ],
            )}
            <Show when=move || tab == GameProgress::Finished>
                <ChoiceGroup title=move || {
                    t_string!(i18n, profile.game_result).trim_end_matches(':')
                }>
                    {[
                        (
                            Some(ResultType::Win),
                            Signal::derive(move || t_string!(i18n, profile.result_buttons.win)),
                        ),
                        (
                            Some(ResultType::Loss),
                            Signal::derive(move || t_string!(i18n, profile.result_buttons.loss)),
                        ),
                        (
                            Some(ResultType::Draw),
                            Signal::derive(move || t_string!(i18n, profile.result_buttons.draw)),
                        ),
                        (None, any),
                    ]
                        .into_iter()
                        .map(|(value, label)| {
                            view! {
                                <OptionRow
                                    label=move || label.get()
                                    indicator=move || indicator(
                                        pending.with(|state| state.result) == value,
                                    )
                                    on_select=move |()| pending.update(|state| state.result = value)
                                />
                            }
                        })
                        .collect_view()}
                </ChoiceGroup>
            </Show>
            <ChoiceGroup title=move || {
                t_string!(i18n, profile.include_speeds).trim_end_matches(':')
            }>
                {GameSpeed::all_games()
                    .into_iter()
                    .map(|speed| {
                        view! {
                            <OptionRow
                                label=move || game_speed_label(i18n, speed)
                                icon=move || view! { <SpeedIcon speed class="size-4" /> }
                                indicator=move || indicator(
                                    pending.with(|state| state.speeds.contains(&speed)),
                                )
                                on_select=move |()| toggle_speed(speed)
                            />
                        }
                    })
                    .collect_view()}
            </ChoiceGroup>
            {choice_rows(
                Choice::Expansion,
                Signal::derive(move || t_string!(i18n, common.expansions)),
                [
                    (
                        Some(true),
                        Signal::derive(move || t_string!(i18n, profile.expansion_buttons.full)),
                    ),
                    (
                        Some(false),
                        Signal::derive(move || t_string!(i18n, profile.expansion_buttons.basic)),
                    ),
                    (None, any),
                ],
            )}
            {choice_rows(
                Choice::Rating,
                Signal::derive(move || t_string!(i18n, profile.rating)),
                [
                    (Some(true), Signal::derive(move || t_string!(i18n, game.rated))),
                    (Some(false), Signal::derive(move || t_string!(i18n, game.casual))),
                    (None, any),
                ],
            )}
            <ChoiceGroup title=move || t_string!(i18n, archive.bot_games)>
                <OptionRow
                    label=move || t_string!(i18n, archive.include)
                    indicator=move || indicator(!pending.with(|state| state.exclude_bots))
                    on_select=move |()| pending.update(|state| state.exclude_bots = false)
                />
                <OptionRow
                    label=move || t_string!(i18n, archive.exclude)
                    indicator=move || indicator(pending.with(|state| state.exclude_bots))
                    on_select=move |()| pending.update(|state| state.exclude_bots = true)
                />
            </ChoiceGroup>
            <Show when=no_speeds>
                <p role="alert" class="type-small text-muted-foreground">
                    {move || t_string!(i18n, archive.please_select_at_least_one_game_speed)}
                </p>
            </Show>
        </OptionsSheet>
    }
}
