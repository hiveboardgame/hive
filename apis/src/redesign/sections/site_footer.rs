use crate::{
    common::{
        CONTRIBUTING_URL,
        GEN42_URL,
        GITHUB_ISSUES_URL,
        GITHUB_URL,
        HIVEGAME_DISCORD_URL,
        LICENSE_URL,
        WORLD_HIVE_DISCORD_URL,
    },
    i18n::*,
    providers::AuthContext,
    redesign::{
        parts::footer_links::{FooterLink, FooterLinks},
        primitives::button::{ButtonLink, ButtonVariant},
    },
};
use leptos::prelude::*;

#[component]
pub fn SiteFooter(#[prop(optional)] hide_appeal_on_phone: bool) -> impl IntoView {
    let i18n = use_i18n();
    let AuthContext { user, identity, .. } = expect_context::<AuthContext>();
    let is_donor =
        move || user.with(|user| user.as_ref().is_some_and(|account| account.user.patreon));
    let pending = move || identity.with(Option::is_none);
    view! {
        <footer class="pt-8 mt-6 border-t border-border">
            <div
                class="max-w-xl"
                class=("max-sm:hidden", hide_appeal_on_phone)
                class:invisible=pending
            >
                <Show
                    when=is_donor
                    fallback=move || {
                        view! {
                            <h2 class="type-title text-heading">{t!(i18n, footer.appeal.title)}</h2>
                            <p class="mt-2 type-small text-muted-foreground">
                                {t!(i18n, footer.appeal.body)}
                            </p>
                            <ButtonLink href="/donate" variant=ButtonVariant::Outline class="mt-3">
                                {t!(i18n, footer.appeal.button)}
                            </ButtonLink>
                        }
                    }
                >
                    <p class="type-title text-heading">{t!(i18n, footer.thanks)}</p>
                </Show>
            </div>
            <nav id="home-feedback" class="grid grid-cols-2 gap-x-6 gap-y-6 mt-8 sm:grid-cols-4">
                <FooterLinks title=move || t_string!(i18n, footer.community.title)>
                    <FooterLink href=HIVEGAME_DISCORD_URL>
                        {t!(i18n, footer.community.hivegame_discord)}
                    </FooterLink>
                    <FooterLink href=WORLD_HIVE_DISCORD_URL>
                        {t!(i18n, footer.community.world_hive_discord)}
                    </FooterLink>
                    <FooterLink href="/resources">
                        {t!(i18n, footer.community.resources)}
                    </FooterLink>
                    <FooterLink href="/faq">{t!(i18n, footer.community.faq)}</FooterLink>
                </FooterLinks>
                <FooterLinks title=move || t_string!(i18n, footer.open_source.title)>
                    <FooterLink href=GITHUB_URL>
                        {t!(i18n, footer.open_source.source_code)}
                    </FooterLink>
                    <FooterLink href=CONTRIBUTING_URL>
                        {t!(i18n, footer.open_source.contribute)}
                    </FooterLink>
                    <FooterLink href=GITHUB_ISSUES_URL>
                        {t!(i18n, footer.open_source.report_bug)}
                    </FooterLink>
                    <FooterLink href=LICENSE_URL>{t!(i18n, footer.open_source.license)}</FooterLink>
                    <FooterLink href="/assets/fonts/profile-flags-LICENSE.txt">
                        {t!(i18n, profile.flag.credits)}
                    </FooterLink>
                </FooterLinks>
                <FooterLinks title=move || t_string!(i18n, footer.support.title)>
                    <FooterLink href="/donate">{t!(i18n, footer.support.donate)}</FooterLink>
                    <FooterLink href=GEN42_URL>{t!(i18n, footer.support.buy_game)}</FooterLink>
                </FooterLinks>
                <FooterLinks title=move || t_string!(i18n, redesign.footer_legal)>
                    <FooterLink href="/privacy">{t!(i18n, footer.legal.privacy)}</FooterLink>
                    <FooterLink href="/terms">{t!(i18n, footer.legal.terms)}</FooterLink>
                </FooterLinks>
            </nav>
            <p class="pt-4 mt-8 border-t border-border type-caption text-muted-foreground">
                {t!(i18n, footer.legal.trademark)}
            </p>
        </footer>
    }
}
