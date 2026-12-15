#[cfg(feature = "ssr")]
use crate::security::csrf::ensure_document_token;
#[cfg(all(feature = "ssr", feature = "split-routes"))]
use crate::{common::request_locale, i18n::*};
use leptos::prelude::*;
use leptos_meta::{HashedStylesheet, MetaTags};

#[component]
pub fn DocumentShell(
    leptos_options: LeptosOptions,
    apple_touch_icon_href: String,
    pwa_script_src: String,
    children: ChildrenFn,
) -> impl IntoView {
    #[cfg(feature = "ssr")]
    ensure_document_token();

    // Keep recovery outside the app so it is usable even if hydration panics.
    #[cfg(all(feature = "ssr", feature = "split-routes"))]
    let recovery = {
        let locale = use_context::<leptos_actix::Request>()
            .as_ref()
            .map(|request| request_locale(request))
            .unwrap_or_default();
        view! {
            <dialog
                id="hive-route-load-error"
                aria-labelledby="hive-route-load-error-title"
                class="p-5 m-auto ui-panel ui-app-background max-w-[min(90vw,24rem)] backdrop:bg-black/50"
            >
                <p id="hive-route-load-error-title" class="mb-4 font-semibold">
                    {td_string!(locale, common.route_load_failed)}
                </p>
                <button
                    type="button"
                    class="py-2 px-3 font-semibold rounded bg-even-light dark:bg-app-dark"
                >
                    {td_string!(locale, common.refresh)}
                </button>
            </dialog>
        }
    };
    #[cfg(not(all(feature = "ssr", feature = "split-routes")))]
    let recovery = ();

    view! {
        <!DOCTYPE html>
        <html>
            <head>
                <meta charset="utf-8" />
                <meta
                    name="viewport"
                    content="width=device-width, initial-scale=1, interactive-widget=resizes-content, user-scalable=no"
                />
                <link rel="apple-touch-icon" href=apple_touch_icon_href />
                <meta name="theme-color" media="(prefers-color-scheme: light)" content="#d1d5db" />
                <meta name="theme-color" media="(prefers-color-scheme: dark)" content="#2e3e48" />
                <meta name="mobile-web-app-capable" content="yes" />
                <meta name="apple-mobile-web-app-capable" content="yes" />
                <meta name="apple-mobile-web-app-title" content="HiveGame" />
                <meta name="apple-mobile-web-app-status-bar-style" content="black" />
                <script src=pwa_script_src></script>
                <AutoReload options=leptos_options.clone() />
                <HydrationScripts options=leptos_options.clone() />
                <MetaTags />
                <HashedStylesheet options=leptos_options id="leptos" />
            </head>
            <body>{children()}{recovery}</body>
        </html>
    }
}
