#[cfg(feature = "ssr")]
pub mod active_instance;
pub mod api;
pub mod app;
#[cfg(feature = "ssr")]
pub mod chat;
pub mod common;
pub mod components;
#[cfg(feature = "ssr")]
pub mod email;
pub mod functions;
pub mod hiveground;
pub mod hooks;
mod hydration;
#[cfg(feature = "ssr")]
pub mod jobs;
#[cfg(feature = "ssr")]
pub mod notifications;
pub mod pages;
pub mod providers;
pub mod pwa;
pub mod redesign;
pub mod responses;
pub mod security;
pub mod tutorial;
pub mod websocket;
// leptos_i18n::load_locales!();
include!(concat!(env!("OUT_DIR"), "/i18n/mod.rs"));

#[cfg(feature = "hydrate")]
#[wasm_bindgen::prelude::wasm_bindgen]
pub fn hydrate() {
    use leptos::prelude::*;

    #[cfg(feature = "split-routes")]
    std::panic::set_hook(Box::new(|info| {
        // Leptos's generated lazy-route loader panics when a split download fails.
        if info
            .payload_as_str()
            .is_some_and(|message| message.starts_with("load callback should succeed:"))
        {
            if let Ok(event) = web_sys::Event::new("hive-route-load-failed") {
                let _ = window().dispatch_event(&event);
            }
        }
        console_error_panic_hook::hook(info);
    }));
    #[cfg(not(feature = "split-routes"))]
    console_error_panic_hook::set_once();

    let ready = ArcRwSignal::new(false);
    let mount = {
        let ready = ready.clone();
        move || {
            hydration::provide_hydration_ready(ready);
            app::App()
        }
    };

    #[cfg(feature = "split-routes")]
    wasm_bindgen_futures::spawn_local(async move {
        let body = document().body().expect("the app has a document body");
        leptos::mount::hydrate_from_async(body, mount)
            .await
            .forget();
        ready.set(true);
        if let Ok(event) = web_sys::Event::new("hive-hydrated") {
            let _ = window().dispatch_event(&event);
        }
    });
    #[cfg(not(feature = "split-routes"))]
    {
        leptos::mount::hydrate_body(mount);
        ready.set(true);
    }
}

#[cfg(test)]
mod locale_tests {
    use std::collections::BTreeSet;

    /// The locales compiled into the binary, per `apis/build.rs`. `cs`, `ja`, `nl` and `sv` have
    /// directories but are commented out there as too incomplete, so they are not checked.
    const ACTIVE_LOCALES: [&str; 9] = ["ca", "de", "es", "fr", "hu", "it", "pt", "ro", "ru"];

    const NAMESPACES: [&str; 13] = [
        "header",
        "home",
        "faq",
        "resources",
        "profile",
        "user_config",
        "game",
        "tournaments",
        "donate",
        "footer",
        "archive",
        "notifications",
        "messages",
    ];

    fn keys(locale: &str, namespace: &str) -> BTreeSet<String> {
        let path = format!(
            "{}/locales/{locale}/{namespace}.json",
            env!("CARGO_MANIFEST_DIR")
        );
        let text = std::fs::read_to_string(&path).unwrap_or_else(|e| panic!("{path}: {e}"));
        let value: serde_json::Value = serde_json::from_str(&text).expect("valid JSON");
        let mut keys = BTreeSet::new();
        collect_key_paths(&value, "", &mut keys);
        keys
    }

    fn collect_key_paths(value: &serde_json::Value, path: &str, keys: &mut BTreeSet<String>) {
        match value.as_object() {
            Some(object) => {
                for (key, child) in object {
                    let child_path = match path {
                        "" => key.clone(),
                        _ => format!("{path}.{key}"),
                    };
                    collect_key_paths(child, &child_path, keys);
                }
            }
            None => {
                keys.insert(path.to_string());
            }
        }
    }

    /// `suppress_key_warnings(true)` makes a missing key silently fall back to English - this
    /// test is the only thing that notices an untranslated `archive` key.
    #[test]
    fn archive_namespace_is_translated_everywhere() {
        let english = keys("en", "archive");
        let mut gaps = Vec::new();
        for locale in ACTIVE_LOCALES {
            let missing: Vec<String> = english
                .difference(&keys(locale, "archive"))
                .cloned()
                .collect();
            if !missing.is_empty() {
                gaps.push(format!("{locale}: {}", missing.join(", ")));
            }
        }
        assert!(
            gaps.is_empty(),
            "untranslated archive keys:\n{}",
            gaps.join("\n")
        );
    }

    /// The other namespaces are not complete and this does not pretend otherwise - it reports the
    /// backlog so it stays visible rather than being rediscovered by a user seeing English.
    #[test]
    fn report_translation_backlog() {
        let mut backlog: Vec<(usize, &str)> = NAMESPACES
            .iter()
            .map(|namespace| {
                let english = keys("en", namespace);
                let missing = ACTIVE_LOCALES
                    .iter()
                    .map(|locale| english.difference(&keys(locale, namespace)).count())
                    .sum();
                (missing, *namespace)
            })
            .filter(|(missing, _)| *missing > 0)
            .collect();
        backlog.sort_by_key(|&(missing, _)| std::cmp::Reverse(missing));
        println!("missing keys across the 9 active locales: {backlog:?}");
    }
}
