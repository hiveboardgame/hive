use crate::{
    common::{GEN42_URL, KOFI_URL, PATREON_URL},
    i18n::*,
    providers::AuthContext,
    redesign::{
        parts::{hex_art::HexArt, titled_section::TitledSection},
        primitives::{
            button::{ButtonLink, ButtonVariant},
            scroller::Scroller,
        },
    },
};
use leptos::prelude::*;

const CARD_CLASS: &str =
    "relative flex w-[298px] max-w-[calc(100vw-2.5rem)] min-h-[187px] flex-col gap-3 overflow-hidden rounded-md border border-border bg-card p-3";

/// Phone home only; wider screens have the appeal in the footer.
#[component]
pub fn SupportUs(#[prop(optional, into)] class: String) -> impl IntoView {
    let i18n = use_i18n();
    let AuthContext { user, identity, .. } = expect_context::<AuthContext>();
    // Nobody is asked to donate until we know they have not already.
    let may_donate = move || {
        identity.with(Option::is_some)
            && !user.with(|user| user.as_ref().is_some_and(|account| account.user.patreon))
    };
    view! {
        <TitledSection class=class title=move || t_string!(i18n, redesign.support.title)>
            <Scroller
                previous_label=move || t_string!(i18n, common.previous)
                next_label=move || t_string!(i18n, common.next)
            >
                <Show when=may_donate>
                    <article class=CARD_CLASS>
                        <HexArt />
                        <h3 class="relative font-semibold type-body">
                            {move || t_string!(i18n, redesign.support.donate_title)}
                        </h3>
                        <p class="relative grow type-small text-muted-foreground">
                            {move || t_string!(i18n, redesign.support.donate_body)}
                        </p>
                        <div class="flex gap-2 justify-end">
                            <ButtonLink href=PATREON_URL variant=ButtonVariant::Outline>
                                "Patreon"
                            </ButtonLink>
                            <ButtonLink href=KOFI_URL>"Ko-fi"</ButtonLink>
                        </div>
                    </article>
                </Show>
                <article class=CARD_CLASS>
                    <HexArt />
                    <h3 class="relative font-semibold type-body">
                        {move || t_string!(i18n, redesign.support.buy_title)}
                    </h3>
                    <p class="relative grow type-small text-muted-foreground">
                        {move || t_string!(i18n, redesign.support.buy_body)}
                    </p>
                    <div class="flex justify-end">
                        <ButtonLink href=GEN42_URL variant=ButtonVariant::Outline>
                            {move || t_string!(i18n, footer.support.buy_game)}
                        </ButtonLink>
                    </div>
                </article>
            </Scroller>
        </TitledSection>
    }
}
