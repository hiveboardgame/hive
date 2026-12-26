use leptos::prelude::*;

#[derive(Clone, Copy)]
struct HydrationReady(Signal<bool>);

#[cfg(feature = "hydrate")]
pub(crate) fn provide_hydration_ready(ready: ArcRwSignal<bool>) {
    provide_context(HydrationReady(ready.into()));
}

pub(crate) fn hydration_ready() -> Signal<bool> {
    use_context::<HydrationReady>().map_or_else(
        || Signal::derive(|| !cfg!(feature = "ssr")),
        |ready| ready.0,
    )
}

#[cfg(not(feature = "ssr"))]
pub(crate) async fn wait_for_hydration(ready: Signal<bool>) {
    use futures_util::{future, StreamExt};

    if !ready.get_untracked() {
        let completion = ready.to_stream().filter(|&done| future::ready(done));
        futures_util::pin_mut!(completion);
        let _ = completion.next().await;
    }
}

#[cfg(not(feature = "ssr"))]
pub(crate) fn after_hydration(callback: impl FnOnce() + 'static) {
    use leptos::task::spawn_local_scoped_with_cancellation;

    let ready = hydration_ready();
    if ready.get_untracked() {
        callback();
    } else {
        spawn_local_scoped_with_cancellation(async move {
            wait_for_hydration(ready).await;
            callback();
        });
    }
}
