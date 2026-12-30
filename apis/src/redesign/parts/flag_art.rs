use crate::common::flag_emoji;
use leptos::{either::Either, prelude::*};

#[component]
pub fn FlagArt(code: String) -> impl IntoView {
    match flag_emoji(&code) {
        Some(emoji) => Either::Left(view! { <span class="profile-flag-emoji">{emoji}</span> }),
        None => Either::Right(view! {
            <img
                src=format!("/assets/redesign/flags/{code}.svg")
                alt=""
                class="inline-block h-auto align-middle w-[1.1em]"
            />
        }),
    }
}
