use crate::{
    common::{game_speed_label, UserAction},
    components::{
        atoms::rating::icon_for_speed,
        molecules::{empty_state::EmptyState, user_row::UserRow},
    },
    functions::users::{get_top_bots, get_top_users},
    i18n::*,
    providers::AuthContext,
};
use leptos::{either::Either, logging::log, prelude::*};
use leptos_icons::Icon;
use shared_types::{GameSpeed, LeaderboardKind};

#[component]
pub fn Leaderboard(speed: GameSpeed, kind: LeaderboardKind) -> impl IntoView {
    let i18n = use_i18n();
    let speed = Signal::derive(move || speed);
    let auth_context = expect_context::<AuthContext>();
    let viewer = Memo::new(move |_| {
        auth_context.user.with(|account| {
            account
                .as_ref()
                .map(|account| (account.id, account.user.bot))
        })
    });
    let top_users = LocalResource::new(move || {
        let _viewer = viewer.get();
        async move {
            if kind.is_bots() {
                get_top_bots(speed(), 10).await
            } else {
                get_top_users(speed(), 10).await
            }
        }
    });
    view! {
        <Transition>
            {move || {
                top_users
                    .get()
                    .map(|data| match data {
                        Err(e) => {
                            log!("Error is: {:?}", e);
                            Either::Left(
                                view! {
                                    <section class="w-full max-w-xs ui-panel">
                                        <EmptyState
                                            title=move || t_string!(i18n, home.couldn_t_fetch_top_users)
                                            class="m-2"
                                        />
                                    </section>
                                },
                            )
                        }
                        Ok(users) => {
                            let is_empty = users.is_empty();
                            let show_unranked_placeholder = viewer
                                .get()
                                .is_some_and(|(id, bot)| {
                                    bot == kind.is_bots()
                                        && !users.iter().any(|(_, user)| user.uid == id)
                                });
                            let users = StoredValue::new(users);
                            Either::Right(
                                view! {
                                    <section class="w-full max-w-xs ui-panel">
                                        <div class="py-2 ui-panel-header">
                                            <div class="flex gap-2 items-center min-w-0">
                                                <Icon
                                                    icon=icon_for_speed(speed())
                                                    attr:class="size-4 flex-shrink-0 text-pillbug-teal"
                                                />
                                                <h2 class="text-sm font-bold text-gray-900 dark:text-gray-100 truncate">
                                                    {move || game_speed_label(i18n, speed())}
                                                </h2>
                                            </div>
                                        </div>
                                        <div class="p-2 ui-panel-body">
                                            <Show
                                                when=move || !is_empty || show_unranked_placeholder
                                                fallback=move || {
                                                    view! {
                                                        <EmptyState
                                                            title=move || t_string!(i18n, home.no_one_yet)
                                                            class="py-4"
                                                        />
                                                    }
                                                }
                                            >
                                                <div class="overflow-hidden rounded-lg border border-black/5 dark:border-white/10">
                                                    <For
                                                        each=move || users.get_value()

                                                        key=|(_, user)| user.uid
                                                        let:((rank, user))
                                                    >
                                                        <div class="flex gap-2 items-center">
                                                            <span class="w-6 text-xs font-semibold text-right text-gray-500 dark:text-gray-400">
                                                                {rank}
                                                            </span>
                                                            <div class="flex-1 min-w-0">
                                                                <UserRow
                                                                    actions=vec![UserAction::Challenge]
                                                                    user
                                                                    game_speed=StoredValue::new(speed())
                                                                />
                                                            </div>
                                                        </div>
                                                    </For>
                                                    <Show when=move || show_unranked_placeholder>
                                                        <div class="flex gap-2 items-center">
                                                            <span class="w-6 text-xs font-semibold text-right text-gray-500 dark:text-gray-400"></span>
                                                            <div class="flex flex-1 items-center py-1 px-3 min-w-0 h-10 text-xs font-semibold text-gray-500 rounded dark:text-gray-400 ui-dense-table-row">
                                                                {move || t_string!(i18n, home.not_ranked_yet)}
                                                            </div>
                                                        </div>
                                                    </Show>
                                                </div>
                                            </Show>
                                        </div>
                                    </section>
                                },
                            )
                        }
                    })
            }}

        </Transition>
    }
}
