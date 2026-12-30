use crate::{
    i18n::*,
    redesign::{
        parts::{hex_art::HexArt, titled_section::TitledSection},
        primitives::{
            button::{Button, ButtonSize, ButtonVariant},
            scroller::Scroller,
        },
    },
};
use leptos::prelude::*;
use leptos_icons::Icon;

const DISCORD_INVITE: &str = "https://discord.gg/7EwNTJnfab";
const CARD_CLASS: &str = "flex flex-col w-[298px] max-w-[calc(100vw-4rem)] min-h-[187px] shrink-0 gap-2 rounded-md border border-border p-3";

/// News has no source yet, so the cards are fixed and say what is still missing.
#[component]
pub fn News() -> impl IntoView {
    let i18n = use_i18n();
    view! {
        <TitledSection
            title=move || t_string!(i18n, redesign.community.news)
            actions=move || {
                view! {
                    <Button
                        variant=ButtonVariant::Outline
                        size=ButtonSize::Icon
                        attr:aria-label=move || t_string!(i18n, redesign.controls.sort)
                        attr:disabled=true
                    >
                        <Icon icon=icondata_lu::LuArrowUpDown attr:class="size-4" />
                    </Button>
                }
            }
        >
            <Scroller
                previous_label=move || t_string!(i18n, redesign.community.previous)
                next_label=move || t_string!(i18n, redesign.community.next)
            >
                <article class=format!("{CARD_CLASS} relative overflow-hidden bg-card")>
                    <HexArt />
                    <h3 class="relative font-semibold type-body">
                        {move || t_string!(i18n, redesign.community.team_cup)}
                    </h3>
                    <p class="relative type-small">
                        {move || t_string!(i18n, redesign.community.team_cup_body)}
                    </p>
                    <div class="flex gap-2 justify-end mt-auto">
                        <span class="self-center mr-auto whitespace-nowrap type-micro text-muted-foreground">
                            {move || t_string!(i18n, redesign.soon)}
                        </span>
                        <Button variant=ButtonVariant::Outline attr:disabled=true>
                            {move || t_string!(i18n, redesign.community.find_team)}
                        </Button>
                        <Button attr:disabled=true>
                            {move || t_string!(i18n, redesign.community.sign_up)}
                        </Button>
                    </div>
                </article>
                <Discord
                    name=move || t_string!(i18n, redesign.community.join_hivegame)
                    href=DISCORD_INVITE
                />
                <Discord name=move || t_string!(i18n, redesign.community.join_world) />
            </Scroller>
        </TitledSection>
    }
}

#[component]
fn Discord(
    #[prop(into)] name: TextProp,
    #[prop(optional)] href: Option<&'static str>,
) -> impl IntoView {
    let i18n = use_i18n();
    let button = "relative inline-flex self-end items-center px-3 mt-auto h-8 bg-black rounded-md text-white type-small";
    view! {
        <article class=format!(
            "{CARD_CLASS} relative overflow-hidden bg-linear-to-br from-primary to-primary/60 text-white",
        )>
            <span
                class="absolute -right-6 -bottom-6 opacity-20 pointer-events-none"
                aria-hidden="true"
            >
                <Icon icon=icondata_bs::BsDiscord attr:class="size-36" />
            </span>
            <p class="flex gap-2 items-center font-semibold type-body">
                <Icon icon=icondata_bs::BsDiscord attr:class="size-6" />
                "Discord"
            </p>
            <h3 class="text-lg font-semibold leading-tight">{move || name.get()}</h3>
            <p class="type-micro">{move || t_string!(i18n, redesign.community.counts_soon)}</p>
            {match href {
                Some(href) => {
                    view! {
                        <a
                            href=href
                            target="_blank"
                            rel="noopener noreferrer"
                            class=format!("no-link-style {button}")
                        >
                            {move || t_string!(i18n, redesign.community.join)}
                        </a>
                    }
                        .into_any()
                }
                None => {
                    view! {
                        <span class=format!(
                            "{button} opacity-60",
                        )>{move || t_string!(i18n, redesign.soon)}</span>
                    }
                        .into_any()
                }
            }}
        </article>
    }
}
