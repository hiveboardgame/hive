use leptos::prelude::*;
use tw_merge::tw_merge;

#[derive(Clone, Copy, Default, PartialEq, Eq)]
pub enum ButtonVariant {
    #[default]
    Primary,
    Outline,
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
pub enum ButtonSize {
    #[default]
    Default,
    Icon,
    IconLarge,
    Floating,
}

impl ButtonVariant {
    fn class(self) -> &'static str {
        match self {
            Self::Primary => "bg-primary text-primary-foreground hover:bg-primary/90",
            Self::Outline => "border border-border bg-transparent shadow-[0_6px_2px_rgb(0_0_0/0.4)] hover:bg-muted",
        }
    }
}

impl ButtonSize {
    fn class(self) -> &'static str {
        match self {
            Self::Default => "h-10 rounded-md px-4",
            Self::Icon => "size-8 rounded-lg",
            Self::IconLarge => "size-9 rounded-[10px]",
            Self::Floating => "h-10 rounded-xl px-2 shadow-lg",
        }
    }
}

pub fn button_class(variant: ButtonVariant, size: ButtonSize, class: &str) -> String {
    tw_merge!(
        "inline-flex shrink-0 cursor-pointer touch-manipulation items-center justify-center gap-2 whitespace-nowrap transition-colors outline-none select-none type-body focus-visible:ring-2 focus-visible:ring-ring active:scale-[0.98] disabled:pointer-events-none disabled:opacity-50",
        variant.class(),
        size.class(),
        class
    )
}

#[component]
pub fn Button(
    children: Children,
    #[prop(optional)] variant: ButtonVariant,
    #[prop(optional)] size: ButtonSize,
    #[prop(optional, into)] class: String,
) -> impl IntoView {
    let class = button_class(variant, size, &class);
    view! {
        <button type="button" class=class>
            {children()}
        </button>
    }
}

#[component]
pub fn ButtonLink(
    #[prop(into)] href: String,
    children: Children,
    #[prop(optional)] variant: ButtonVariant,
    #[prop(optional)] size: ButtonSize,
    #[prop(optional, into)] class: String,
) -> impl IntoView {
    let class = button_class(variant, size, &format!("no-link-style {class}"));
    view! {
        <a href=href class=class>
            {children()}
        </a>
    }
}
