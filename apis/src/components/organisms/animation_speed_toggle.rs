use crate::{common::AnimationSpeed, i18n::*, providers::Config};
use leptos::prelude::*;

#[component]
pub fn AnimationSpeedToggle() -> impl IntoView {
    view! {
        <div class="ui-choice-group">
            {AnimationSpeed::all()
                .into_iter()
                .map(|speed| view! { <AnimationSpeedButton speed /> })
                .collect_view()}
        </div>
    }
}

#[component]
fn AnimationSpeedButton(speed: AnimationSpeed) -> impl IntoView {
    let i18n = use_i18n();
    let Config(config, set_cookie) = expect_context();
    let is_active = move || config.with(|config| config.animation_speed == speed);

    view! {
        <button
            class="ui-choice ui-choice-md"
            class:ui-choice-active=is_active
            class:ui-choice-inactive=move || !is_active()
            on:click=move |_| {
                set_cookie
                    .update(|cookie| {
                        if let Some(cookie) = cookie {
                            cookie.animation_speed = speed;
                        }
                    });
            }
        >
            {move || match speed {
                AnimationSpeed::Off => t_string!(i18n, user_config.animation_speed_off),
                AnimationSpeed::Slow => t_string!(i18n, user_config.animation_speed_slow),
                AnimationSpeed::Normal => t_string!(i18n, user_config.animation_speed_normal),
                AnimationSpeed::Fast => t_string!(i18n, user_config.animation_speed_fast),
                AnimationSpeed::UltraFast => t_string!(i18n, user_config.animation_speed_ultra_fast),
            }}
        </button>
    }
}
