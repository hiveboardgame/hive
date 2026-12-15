use crate::{common::localized_error_message, components::layouts::page_shell::PageShell, i18n::*};
use leptos::{either::Either, html, prelude::*};
use serde::{Deserialize, Serialize};

#[derive(Clone, Copy, Debug, Deserialize, Serialize)]
pub(super) enum InformationPage {
    Donate,
    Privacy,
    Resources,
    Terms,
}

#[component]
pub(super) fn Information(page: InformationPage) -> impl IntoView {
    let i18n = use_i18n();
    let is_english = matches!(page, InformationPage::Privacy | InformationPage::Terms);
    let content = Resource::new_blocking(
        move || {
            if is_english {
                Locale::en
            } else {
                i18n.get_locale()
            }
        },
        move |locale| render_information(page, locale),
    );

    view! {
        <PageShell attr:lang=is_english.then_some("en")>
            <InformationContent content />
        </PageShell>
    }
}

#[component]
pub(super) fn InformationContent(
    content: Resource<Result<String, ServerFnError>>,
    #[prop(default = "contents")] class: &'static str,
    #[prop(optional)] node_ref: NodeRef<html::Div>,
) -> impl IntoView {
    let i18n = use_i18n();
    view! {
        <Transition fallback=move || {
            view! { <p>{t!(i18n, common.loading)}</p> }
        }>
            {move || {
                content
                    .get()
                    .map(|result| match result {
                        Ok(html) => {
                            Either::Left(
                                view! { <div node_ref=node_ref class=class inner_html=html /> },
                            )
                        }
                        Err(error) => {
                            Either::Right(
                                view! {
                                    <p role="alert">
                                        {localized_error_message(i18n, &error.to_string())}
                                    </p>
                                },
                            )
                        }
                    })
            }}
        </Transition>
    }
}

#[server(input = server_fn::codec::GetUrl)]
async fn render_information(
    page: InformationPage,
    locale: Locale,
) -> Result<String, ServerFnError> {
    Ok(render_in_locale(locale, || match page {
        InformationPage::Donate => super::donate::donate_content().to_html(),
        InformationPage::Privacy => super::privacy::privacy_content().to_html(),
        InformationPage::Resources => super::resources::resources_content().to_html(),
        InformationPage::Terms => super::terms::terms_content().to_html(),
    }))
}

#[cfg(feature = "ssr")]
pub(super) fn render_in_locale(locale: Locale, render: impl FnOnce() -> String) -> String {
    use leptos_i18n::context::{init_i18n_context_with_options, I18nContextOptions};

    Owner::new().with(|| {
        let i18n = init_i18n_context_with_options(I18nContextOptions {
            enable_cookie: false,
            ..Default::default()
        });
        i18n.set_locale_untracked(locale);
        provide_context(i18n);
        render()
    })
}

#[cfg(all(test, feature = "ssr"))]
mod tests {
    use super::*;

    #[actix_web::test]
    async fn renders_page_content_with_the_requested_locale() {
        let _ = leptos_actix::generate_route_list(crate::app::App);
        for (page, locale, expected) in [
            (InformationPage::Resources, Locale::en, "Community Links"),
            (
                InformationPage::Resources,
                Locale::fr,
                "Actualités de la ruche",
            ),
            (InformationPage::Donate, Locale::fr, "Hive® gratuit"),
            (InformationPage::Privacy, Locale::en, "Privacy Policy"),
            (InformationPage::Terms, Locale::en, "Terms of Service"),
        ] {
            let html = render_information(page, locale).await.unwrap();
            assert!(html.contains(expected), "missing {expected} on {page:?}");
        }
    }
}
