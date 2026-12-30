use crate::{
    common::{AnimationSpeed, HexGrid},
    i18n::*,
    providers::{annotations::AnnotationsSignal, config::ConfigOpts, Config},
    redesign::primitives::float_menu::FloatMenuSwitch,
};
use leptos::prelude::*;

/// What a switch turned off, so turning it on again restores the same choice.
#[derive(Clone, Copy)]
pub struct RememberedSettings {
    grid: StoredValue<HexGrid>,
    speed: StoredValue<AnimationSpeed>,
}

impl Default for RememberedSettings {
    fn default() -> Self {
        Self {
            grid: StoredValue::new(HexGrid::Solid),
            speed: StoredValue::new(AnimationSpeed::Normal),
        }
    }
}

#[component]
pub fn BoardSettings(#[prop(optional, into)] before_annotations: ViewFn) -> impl IntoView {
    let i18n = use_i18n();
    let Config(config, set_cookie) = expect_context();
    let annotations = use_context::<AnnotationsSignal>();
    let remembered = expect_context::<RememberedSettings>();
    let change = move |apply: &dyn Fn(&mut ConfigOpts)| {
        set_cookie.update(|cookie| {
            if let Some(cookie) = cookie {
                apply(cookie);
            }
        });
    };
    view! {
        <FloatMenuSwitch
            label=move || t_string!(i18n, redesign.board.grid)
            checked=Signal::derive(move || config.with(|c| c.tile.hex_grid != HexGrid::None))
            on_change=move |on: bool| {
                if !on {
                    remembered.grid.set_value(config.with_untracked(|c| c.tile.hex_grid));
                }
                let grid = if on { remembered.grid.get_value() } else { HexGrid::None };
                change(&|c| c.tile.hex_grid = grid);
            }
        />
        <FloatMenuSwitch
            label=move || t_string!(i18n, redesign.board.sound)
            checked=Signal::derive(move || config.with(|c| c.prefers_sound))
            on_change=move |on| change(&|c| c.prefers_sound = on)
        />
        <FloatMenuSwitch
            label=move || t_string!(i18n, redesign.board.animations)
            checked=Signal::derive(move || {
                config.with(|c| c.animation_speed != AnimationSpeed::Off)
            })
            on_change=move |on: bool| {
                if !on {
                    remembered.speed.set_value(config.with_untracked(|c| c.animation_speed));
                }
                let speed = if on { remembered.speed.get_value() } else { AnimationSpeed::Off };
                change(&|c| c.animation_speed = speed);
            }
        />
        {before_annotations.run()}
        {annotations
            .map(|annotations| {
                view! {
                    <FloatMenuSwitch
                        label=move || t_string!(i18n, redesign.board.annotations)
                        checked=Signal::derive(move || annotations.mode.get())
                        on_change=move |_| annotations.toggle_mode()
                    />
                }
            })}
    }
}
