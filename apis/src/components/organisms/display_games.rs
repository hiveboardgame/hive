use crate::{
    components::molecules::{empty_state::EmptyState, game_row::GameRow},
    i18n::*,
    providers::{
        calculate_initial_batch_size,
        initial_profile_filters_for_tab,
        load_games,
        searchable_profile_filters_for_tab,
        FilterState,
        GamesSearchContext,
    },
};
use leptos::{
    leptos_dom::helpers::{request_animation_frame_with_handle, AnimationFrameRequestHandle},
    prelude::*,
};
use leptos_router::{hooks::use_params, params::Params};
use leptos_use::{
    use_element_bounding,
    use_infinite_scroll_with_options,
    watch_throttled_with_options,
    UseInfiniteScrollOptions,
    WatchThrottledOptions,
};
use shared_types::GameProgress;

#[derive(Params, PartialEq, Eq)]
struct UsernameParams {
    username: String,
}

#[component]
pub fn DisplayGames(tab_view: GameProgress) -> impl IntoView {
    let ctx = expect_context::<GamesSearchContext>();
    let params = use_params::<UsernameParams>();
    let username = Signal::derive(move || {
        params.with(|p| p.as_ref().map(|p| p.username.clone()).unwrap_or_default())
    });
    let el = ctx.games_container_ref;
    let version_at_first_load = StoredValue::new(None);
    let pending_frame = ArcStoredValue::new(None::<AnimationFrameRequestHandle>);
    let cleanup_frame = pending_frame.clone();
    on_cleanup(move || {
        if let Some(handle) = cleanup_frame.get_value() {
            handle.cancel();
        }
    });
    Effect::watch(
        move || (),
        move |_, _, _| {
            let first_frame = pending_frame.clone();
            let handle = request_animation_frame_with_handle(move || {
                let second_frame = first_frame.clone();
                let handle = request_animation_frame_with_handle(move || {
                    second_frame.set_value(None);
                    let effective_filters = initial_profile_filters_for_tab(
                        tab_view,
                        ctx.get_filter_cookie.get_untracked(),
                    );

                    ctx.filters.set(effective_filters.clone());
                    ctx.pending.set(effective_filters.clone());
                    ctx.has_more.set_value(true);
                    ctx.is_first_batch.set_value(true);
                    ctx.next_batch_token.set(None);
                    ctx.games.set(vec![]);

                    version_at_first_load.set_value(Some(ctx.next_batch.version().get_untracked()));
                    load_games(
                        effective_filters,
                        tab_view,
                        username.get_untracked(),
                        None,
                        ctx.next_batch,
                        ctx.initial_batch_size.get_untracked(),
                    );
                });
                first_frame.set_value(handle.ok());
            });
            pending_frame.set_value(handle.ok());
        },
        true,
    );

    let bounding = use_element_bounding(el);
    let _ = watch_throttled_with_options(
        bounding.height,
        move |new_height, old_height, _| {
            let new_height = *new_height;
            let old_height = old_height.copied().unwrap_or(new_height);

            if new_height > old_height + 50.0
                && ctx.has_more.get_value()
                && !ctx.next_batch.pending().get_untracked()
            {
                let current_games_count = ctx.games.with_untracked(|games| games.len());
                let container_width = bounding.width.get_untracked();
                let needed_games = calculate_initial_batch_size(new_height, container_width);

                if current_games_count < needed_games {
                    let filters = ctx.filters.get_untracked();
                    let username = username.get_untracked();
                    let batch_token = ctx.next_batch_token.get_untracked();
                    ctx.is_first_batch.set_value(false);
                    load_games(
                        filters,
                        tab_view,
                        username,
                        batch_token,
                        ctx.next_batch,
                        ctx.infinite_scroll_batch_size.get_untracked(),
                    );
                }
            }
        },
        200.0,
        WatchThrottledOptions::default()
            .immediate(false)
            .trailing(true),
    );

    let _ = use_infinite_scroll_with_options(
        el,
        move |_| {
            let filters = ctx.filters.get();
            let username = username();
            let batch_token = ctx.next_batch_token.get();
            ctx.is_first_batch.set_value(batch_token.is_none());
            async move {
                if !ctx.has_more.get_value() || ctx.next_batch.pending().get() {
                    return;
                }
                load_games(
                    filters,
                    tab_view,
                    username,
                    batch_token,
                    ctx.next_batch,
                    ctx.infinite_scroll_batch_size.get(),
                );
            }
        },
        UseInfiniteScrollOptions::default()
            .distance(10.0)
            .interval(300.0),
    );
    let i18n = use_i18n();
    // Batches the previous tab started can land after this tab mounts.
    let settled = move || {
        let version = ctx.next_batch.version().get();
        version_at_first_load
            .get_value()
            .is_some_and(|loaded_from| version > loaded_from)
            && !ctx.next_batch.pending().get()
    };
    let nothing_found = move || {
        settled()
            && ctx
                .next_batch
                .value()
                .with(|value| matches!(value, Some(Ok(batch)) if batch.games.is_empty()))
            && ctx.games.with(|games| games.is_empty())
    };
    let load_failed = move || {
        settled()
            && ctx
                .next_batch
                .value()
                .with(|value| matches!(value, Some(Err(_))))
    };
    let retry = move |_| {
        let batch_token = ctx.next_batch_token.get_untracked();
        ctx.has_more.set_value(true);
        let is_first_batch = batch_token.is_none();
        let batch_size = if is_first_batch {
            ctx.initial_batch_size.get_untracked()
        } else {
            ctx.infinite_scroll_batch_size.get_untracked()
        };
        ctx.is_first_batch.set_value(is_first_batch);
        load_games(
            ctx.filters.get_untracked(),
            tab_view,
            username.get_untracked(),
            batch_token,
            ctx.next_batch,
            batch_size,
        );
    };
    let unfiltered = StoredValue::new(searchable_profile_filters_for_tab(
        FilterState::default(),
        tab_view,
    ));
    let empty_title = move || {
        if unfiltered.with_value(|unfiltered| {
            ctx.filters
                .with(|filters| !filters.same_selection(unfiltered))
        }) {
            return t_string!(i18n, profile.games.no_filter_match).to_string();
        }
        match tab_view {
            GameProgress::Unstarted => t_string!(i18n, profile.games.no_pending).to_string(),
            GameProgress::Playing | GameProgress::All => {
                t_string!(i18n, profile.games.no_playing).to_string()
            }
            GameProgress::Finished => t_string!(i18n, profile.games.no_finished).to_string(),
        }
    };
    view! {
        <div
            node_ref=el
            class="overflow-y-auto overflow-x-hidden h-full sm:grid sm:grid-cols-2 sm:content-start lg:grid-cols-3"
        >
            <For
                each=move || ctx.games.get()
                // A committed revision replaces its row; pagination preserves existing boards.
                key=|game| (game.uuid, game.updated_at)
                children=|game| view! { <GameRow game /> }
            />
            <Show when=load_failed>
                <div class="flex flex-col gap-2 items-center mx-auto w-full max-w-5xl sm:col-span-2 lg:col-span-3">
                    <EmptyState title=move || t_string!(i18n, profile.games.error) class="w-full" />
                    <button
                        type="button"
                        class="ui-button ui-button-secondary ui-button-sm"
                        on:click=retry
                    >
                        {t!(i18n, common.retry)}
                    </button>
                </div>
            </Show>
            <Show when=nothing_found>
                <EmptyState
                    title=empty_title
                    class="mx-auto w-full max-w-5xl sm:col-span-2 lg:col-span-3"
                />
            </Show>
        </div>
    }
}
