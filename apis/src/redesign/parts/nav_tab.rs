use crate::redesign::primitives::mask_icon::MaskIcon;
use leptos::prelude::*;

#[derive(Clone, Copy, PartialEq, Eq)]
pub enum NavIcon {
    Home,
    Community,
    Learn,
    Tournaments,
    MyGames,
}

impl NavIcon {
    fn name(self) -> &'static str {
        match self {
            Self::Home => "home",
            Self::Community => "community",
            Self::Learn => "learn",
            Self::Tournaments => "tournaments",
            Self::MyGames => "swords",
        }
    }
}

#[component]
pub fn NavTab(
    #[prop(into)] label: TextProp,
    icon: NavIcon,
    #[prop(into)] selected: Signal<bool>,
    #[prop(optional, into)] href: Option<String>,
    #[prop(optional, into)] on_press: Option<Callback<()>>,
) -> impl IntoView {
    let class = "flex min-w-0 flex-col items-center justify-center rounded-lg type-tab text-foreground no-link-style outline-none hover:bg-background-hover focus-visible:ring-2 focus-visible:ring-ring active:scale-[0.97]";
    let icon_src = move || {
        let style = if selected.get() { "filled" } else { "outlined" };
        format!("/assets/redesign/icons/nav/{}-{style}.svg", icon.name())
    };
    let content = move || {
        view! {
            <MaskIcon src=icon_src() class="size-6" />
            <span class="max-w-full truncate">{label.get()}</span>
        }
    };
    match href {
        Some(href) => view! {
            <a href=href class=class aria-current=move || selected.get().then_some("page")>
                {content}
            </a>
        }
        .into_any(),
        None => view! {
            <button
                type="button"
                class=class
                aria-current=move || selected.get().then_some("page")
                on:click=move |_| {
                    if let Some(on_press) = on_press {
                        on_press.run(());
                    }
                }
            >
                {content}
            </button>
        }
        .into_any(),
    }
}
