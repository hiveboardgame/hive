mod card;
mod filter_sheet;

use crate::{
    i18n::*,
    providers::{
        initial_profile_filters_for_tab,
        load_games,
        searchable_profile_filters_for_tab,
        FilterState,
        GamesSearchContext,
    },
    redesign::{
        parts::list_controls::ListControls,
        primitives::{button::Button, skeleton::Skeleton},
    },
};
use card::ProfileGameCard;
use filter_sheet::ProfileFilterSheet;
use leptos::{html, prelude::*};
use leptos_router::{hooks::use_params, params::Params};
use leptos_use::{use_intersection_observer_with_options, UseIntersectionObserverOptions};
use shared_types::GameProgress;

#[derive(Params, PartialEq, Eq)]
struct UsernameParams {
    username: String,
}

#[component]
pub fn ProfileGames(tab: GameProgress) -> impl IntoView {
    let i18n = use_i18n();
    let ctx = expect_context::<GamesSearchContext>();
    let params = use_params::<UsernameParams>();
    let username = Signal::derive(move || {
        params.with(|params| {
            params
                .as_ref()
                .map(|params| params.username.clone())
                .unwrap_or_default()
        })
    });
    let version_at_first_load = StoredValue::new(None::<usize>);
    let filter_open = RwSignal::new(false);
    let sentinel = NodeRef::<html::Div>::new();
    let sentinel_visible = RwSignal::new(false);

    Effect::watch(
        move || (),
        move |_, _, _| {
            let filters = initial_profile_filters_for_tab(tab, None);
            ctx.filters.set(filters.clone());
            ctx.pending.set(filters.clone());
            ctx.has_more.set_value(true);
            ctx.is_first_batch.set_value(true);
            ctx.next_batch_token.set(None);
            ctx.games.set(vec![]);
            version_at_first_load.set_value(Some(ctx.next_batch.version().get_untracked()));
            load_games(
                filters,
                tab,
                username.get_untracked(),
                None,
                ctx.next_batch,
                ctx.initial_batch_size.get_untracked(),
            );
        },
        true,
    );

    let _ = use_intersection_observer_with_options(
        sentinel,
        move |entries, _| {
            sentinel_visible.set(entries.iter().any(|entry| entry.is_intersecting()));
        },
        UseIntersectionObserverOptions::default().root_margin("600px"),
    );
    Effect::new(move |_| {
        if !sentinel_visible.get() {
            return;
        }
        ctx.next_batch.version().track();
        ctx.games.track();
        if ctx.next_batch.pending().get()
            || !ctx.has_more.get_value()
            || version_at_first_load.get_value().is_none()
        {
            return;
        }
        let Some(token) = ctx.next_batch_token.get_untracked() else {
            return;
        };
        ctx.is_first_batch.set_value(false);
        load_games(
            ctx.filters.get_untracked(),
            tab,
            username.get_untracked(),
            Some(token),
            ctx.next_batch,
            ctx.infinite_scroll_batch_size.get_untracked(),
        );
    });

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
            && ctx.games.with(Vec::is_empty)
    };
    let load_failed = move || {
        settled()
            && ctx
                .next_batch
                .value()
                .with(|value| matches!(value, Some(Err(_))))
    };
    let loading = move || ctx.games.with(Vec::is_empty) && !nothing_found() && !load_failed();
    let retry = move |_| {
        let token = ctx.next_batch_token.get_untracked();
        ctx.has_more.set_value(true);
        let first = token.is_none();
        ctx.is_first_batch.set_value(first);
        load_games(
            ctx.filters.get_untracked(),
            tab,
            username.get_untracked(),
            token,
            ctx.next_batch,
            if first {
                ctx.initial_batch_size.get_untracked()
            } else {
                ctx.infinite_scroll_batch_size.get_untracked()
            },
        );
    };
    let unfiltered = StoredValue::new(searchable_profile_filters_for_tab(
        FilterState::default(),
        tab,
    ));
    let filtered = Signal::derive(move || {
        unfiltered.with_value(|unfiltered| {
            ctx.filters
                .with(|filters| !filters.same_selection(unfiltered))
        })
    });
    let empty_title = move || {
        if filtered.get() {
            return t_string!(i18n, profile.games.no_filter_match);
        }
        match tab {
            GameProgress::Unstarted => t_string!(i18n, profile.games.no_pending),
            GameProgress::Playing | GameProgress::All => t_string!(i18n, profile.games.no_playing),
            GameProgress::Finished => t_string!(i18n, profile.games.no_finished),
        }
    };
    view! {
        <div class="flex flex-col gap-3">
            <div class="flex justify-end">
                <ListControls on_filter=move |()| filter_open.set(true) filtered />
            </div>
            <div class="grid gap-3 sm:grid-cols-2 lg:grid-cols-3">
                <For
                    each=move || ctx.games.get()
                    key=|game| (game.uuid, game.updated_at)
                    children=move |game| {
                        view! { <ProfileGameCard game profile_username=username.get_untracked() /> }
                    }
                />
                <Show when=loading>
                    <Skeleton class="w-full aspect-square" />
                    <Skeleton class="hidden w-full sm:block aspect-square" />
                </Show>
            </div>
            <Show when=load_failed>
                <div class="flex flex-col gap-2 items-center p-4 rounded-md border border-dashed border-border">
                    <p class="type-small text-muted-foreground">
                        {move || t_string!(i18n, profile.games.error)}
                    </p>
                    <Button on:click=retry>{move || t_string!(i18n, common.retry)}</Button>
                </div>
            </Show>
            <Show when=nothing_found>
                <p class="p-4 text-center rounded-md border border-dashed border-border type-small text-muted-foreground">
                    {empty_title}
                </p>
            </Show>
            <div node_ref=sentinel class="h-px" aria-hidden="true"></div>
        </div>
        <ProfileFilterSheet open=filter_open tab username />
    }
}
