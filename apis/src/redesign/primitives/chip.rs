use leptos::prelude::*;
use tw_merge::tw_merge;

#[derive(Clone, Copy, Default, PartialEq, Eq)]
pub enum ChipTone {
    #[default]
    Neutral,
    Success,
    Highlight,
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
pub enum ChipSize {
    Small,
    #[default]
    Regular,
}

pub fn chip_class(tone: ChipTone, size: ChipSize, class: &str) -> String {
    tw_merge!(
        "inline-flex shrink-0 items-center gap-1 whitespace-nowrap rounded-full",
        tone.class(),
        size.class(),
        class
    )
}

impl ChipTone {
    fn class(self) -> &'static str {
        match self {
            Self::Neutral => "bg-muted text-foreground",
            Self::Success => "bg-success text-success-foreground",
            Self::Highlight => "bg-amber-400 text-black",
        }
    }
}

impl ChipSize {
    fn class(self) -> &'static str {
        match self {
            Self::Small => "h-6 px-2 type-chip",
            Self::Regular => "h-8 px-2.5 type-chip",
        }
    }
}

#[component]
pub fn Chip(
    children: Children,
    #[prop(optional)] tone: ChipTone,
    #[prop(optional)] size: ChipSize,
    #[prop(optional, into)] class: String,
) -> impl IntoView {
    let class = chip_class(tone, size, &class);
    view! { <span class=class>{children()}</span> }
}
