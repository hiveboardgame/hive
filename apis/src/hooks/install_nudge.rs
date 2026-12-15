use crate::{hydration::hydration_ready, pwa};
use leptos::{ev::Custom, prelude::*};
use leptos_use::{use_event_listener, use_window};

pub fn use_install_nudge_active() -> RwSignal<bool> {
    let active = RwSignal::new(false);
    let hydrated = hydration_ready();

    Effect::new(move |_| {
        if hydrated.get() {
            active.set(pwa::install_nudge_should_show());
        }
    });
    let _ = use_event_listener(
        use_window(),
        Custom::<web_sys::Event>::new("hive-installable"),
        move |_| {
            if hydrated.get_untracked() {
                active.set(pwa::install_nudge_should_show());
            }
        },
    );

    active
}
