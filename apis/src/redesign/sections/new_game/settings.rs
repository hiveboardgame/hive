use crate::{
    i18n::*,
    providers::{ChallengeParams, ChallengeParamsStoreFields},
    redesign::primitives::{
        button::{Button, ButtonVariant},
        slider::RangeSlider,
        switch::Switch,
    },
};
use leptos::prelude::*;
use reactive_stores::Store;

const BAND_MIN: i32 = -550;
const BAND_MAX: i32 = 550;
const BAND_STEP: i32 = 50;
const BAND_OPEN_LIMIT: i32 = 500;

#[derive(Clone, Copy, PartialEq, Eq)]
pub struct QuickSettings {
    pub rated: bool,
    pub full: bool,
    pub lower: i32,
    pub upper: i32,
}

impl QuickSettings {
    pub fn read(params: Store<ChallengeParams>) -> Self {
        Self {
            rated: params.rated().get_untracked(),
            full: params.with_expansions().get_untracked(),
            lower: params.lower_slider().get_untracked(),
            upper: params.upper_slider().get_untracked(),
        }
    }

    pub fn write(self, params: Store<ChallengeParams>) {
        params.rated().set(self.rated);
        params.with_expansions().set(self.full);
        params.lower_slider().set(self.lower);
        params.upper_slider().set(self.upper);
    }

    pub fn band_below(self, rating: i32) -> Option<i32> {
        (self.lower >= -BAND_OPEN_LIMIT).then(|| rating.saturating_add(self.lower))
    }

    pub fn band_above(self, rating: i32) -> Option<i32> {
        (self.upper <= BAND_OPEN_LIMIT).then(|| rating.saturating_add(self.upper))
    }

    fn range_label(self) -> String {
        let lower = if self.lower < -BAND_OPEN_LIMIT {
            "-∞".to_owned()
        } else {
            self.lower.to_string()
        };
        let upper = if self.upper > BAND_OPEN_LIMIT {
            "∞".to_owned()
        } else {
            self.upper.to_string()
        };
        format!("{lower} / +{upper}")
    }
}

#[component]
pub fn GameSettings(
    draft: RwSignal<QuickSettings>,
    /// The viewer's rating at the chosen time control.
    #[prop(into)]
    rating: Signal<Option<i32>>,
    #[prop(into)] on_cancel: Callback<()>,
    #[prop(into)] on_save: Callback<()>,
) -> impl IntoView {
    let i18n = use_i18n();
    let rated = Signal::derive(move || draft.get().rated);
    let full = Signal::derive(move || draft.get().full);
    let lower = Signal::derive(move || draft.get().lower);
    let upper = Signal::derive(move || draft.get().upper);
    let set_rated = Callback::new(move |rated: bool| {
        draft.update(|draft| {
            draft.rated = rated;
            if rated {
                draft.full = true;
            }
        });
    });
    let set_full = Callback::new(move |full: bool| {
        draft.update(|draft| {
            draft.full = full;
            if !full {
                draft.rated = false;
            }
        });
    });
    view! {
        <div class="grid gap-5">
            <div class="grid gap-2">
                <h3 class="font-semibold type-body">
                    {move || t_string!(i18n, redesign.settings.opponent_rating)}
                </h3>
                <p class="type-micro text-muted-foreground">
                    {move || t_string!(i18n, redesign.settings.opponent_hint)}
                </p>
                <RangeSlider
                    lower
                    upper
                    on_lower=move |lower: i32| { draft.update(|draft| draft.lower = lower.min(0)) }
                    on_upper=move |upper: i32| { draft.update(|draft| draft.upper = upper.max(0)) }
                    min=BAND_MIN
                    max=BAND_MAX
                    step=BAND_STEP
                    lower_label=move || t_string!(i18n, game.rating_range)
                    upper_label=move || t_string!(i18n, game.rating_range)
                />
                <p class="flex justify-between tabular-nums type-micro text-muted-foreground">
                    {move || match rating.get() {
                        Some(rating) => {
                            let draft = draft.get();
                            let bound = |bound: Option<i32>, open: &str| {
                                bound.map_or_else(|| open.to_string(), |bound| bound.to_string())
                            };
                            view! {
                                <span>{bound(draft.band_below(rating), "-∞")}</span>
                                <span class="text-foreground">{rating}</span>
                                <span>{bound(draft.band_above(rating), "∞")}</span>
                            }
                                .into_any()
                        }
                        None => {
                            view! { <span class="mx-auto">{draft.get().range_label()}</span> }
                                .into_any()
                        }
                    }}
                </p>
            </div>
            <div class="flex gap-3 justify-between items-start">
                <div class="min-w-0">
                    <h3 class="type-body">{move || t_string!(i18n, redesign.settings.variant)}</h3>
                    <p class="mt-1 type-micro text-muted-foreground">
                        {move || t_string!(i18n, redesign.settings.variant_hint)}
                    </p>
                </div>
                <div class="flex gap-2 items-center shrink-0">
                    <span class="type-body">
                        {move || {
                            if full.get() {
                                t_string!(i18n, profile.expansion_buttons.full)
                            } else {
                                t_string!(i18n, profile.expansion_buttons.basic)
                            }
                        }}
                    </span>
                    <Switch
                        checked=full
                        on_change=set_full
                        label=move || t_string!(i18n, redesign.settings.variant)
                    />
                </div>
            </div>
            <div class="flex gap-3 justify-between items-start">
                <div class="min-w-0">
                    <h3 class="type-body">{move || t_string!(i18n, redesign.settings.mode)}</h3>
                    <p class="mt-1 type-micro text-muted-foreground">
                        {move || t_string!(i18n, redesign.settings.mode_hint)}
                    </p>
                </div>
                <div class="flex gap-2 items-center shrink-0">
                    <span class="type-body">
                        {move || {
                            if rated.get() {
                                t_string!(i18n, game.rated)
                            } else {
                                t_string!(i18n, game.casual)
                            }
                        }}
                    </span>
                    <Switch
                        checked=rated
                        on_change=set_rated
                        label=move || t_string!(i18n, redesign.settings.mode)
                    />
                </div>
            </div>
        </div>
        <div class="grid gap-2">
            <Button variant=ButtonVariant::Outline class="h-9" on:click=move |_| on_cancel.run(())>
                {move || t_string!(i18n, common.cancel)}
            </Button>
            <Button on:click=move |_| {
                on_save.run(())
            }>{move || t_string!(i18n, common.save)}</Button>
        </div>
    }
}
