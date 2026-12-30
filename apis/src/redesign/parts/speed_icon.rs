use crate::{components::atoms::rating::icon_for_speed, redesign::primitives::mask_icon::MaskIcon};
use leptos::prelude::*;
use leptos_icons::Icon;
use shared_types::GameSpeed;

fn asset(speed: GameSpeed) -> Option<&'static str> {
    match speed {
        GameSpeed::Bullet => Some("/assets/redesign/icons/speed/bullet.svg"),
        GameSpeed::Blitz => Some("/assets/redesign/icons/speed/blitz.svg"),
        GameSpeed::Rapid => Some("/assets/redesign/icons/speed/rapid.svg"),
        GameSpeed::Classic => Some("/assets/redesign/icons/speed/classic.svg"),
        GameSpeed::Correspondence => Some("/assets/redesign/icons/speed/correspondence.svg"),
        GameSpeed::Untimed | GameSpeed::Puzzle => None,
    }
}

#[component]
pub fn SpeedIcon(speed: GameSpeed, #[prop(optional, into)] class: String) -> impl IntoView {
    match asset(speed) {
        Some(src) => view! { <MaskIcon src class /> }.into_any(),
        None => {
            let class = tw_merge::tw_merge!("size-4 shrink-0", class);
            view! { <Icon icon=icon_for_speed(speed) attr:class=class /> }.into_any()
        }
    }
}
