use crate::{
    i18n::*,
    providers::{provide_games_search_context, GamesSearchContext},
    redesign::{
        layouts::{app_shell::AppShell, sub_page::SubPage},
        primitives::skeleton::Skeleton,
        sections::{profile_header::ProfileHeader, profile_tabs::ProfileTabs},
    },
    responses::UserResponse,
};
use leptos::{either::Either, html, prelude::*};
use leptos_router::hooks::use_location;
use shared_types::GameProgress;

fn viewport_columns() -> usize {
    let width = web_sys::window()
        .and_then(|window| window.inner_width().ok())
        .and_then(|width| width.as_f64())
        .unwrap_or(390.0);
    if width < 640.0 {
        1
    } else if width < 1024.0 {
        2
    } else {
        3
    }
}

fn apply_batches(ctx: GamesSearchContext) {
    Effect::watch(
        ctx.next_batch.version(),
        move |_, _, _| {
            let Some(result) = ctx.next_batch.value().get_untracked() else {
                return;
            };
            let Ok(batch) = result else {
                ctx.has_more.set_value(false);
                return;
            };
            ctx.next_batch_token.set(batch.next_batch.clone());
            ctx.has_more.set_value(batch.next_batch.is_some());
            ctx.games.update(|games| {
                if ctx.is_first_batch.get_value() {
                    *games = batch.games;
                } else {
                    games.extend(batch.games);
                }
            });
        },
        true,
    );
}

#[component]
pub fn Profile(
    children: ChildrenFn,
    user: LocalResource<Result<UserResponse, ServerFnError>>,
) -> impl IntoView {
    let i18n = use_i18n();
    let ctx = provide_games_search_context(
        Signal::derive(|| viewport_columns() * 3),
        Signal::derive(|| viewport_columns() * 2),
        NodeRef::<html::Div>::new(),
        GameProgress::Playing,
    );
    apply_batches(ctx);
    // Decided once: the tabs below change the path without leaving this layout.
    let games_tab = use_location()
        .pathname
        .get_untracked()
        .ends_with("/playing");
    let content = view! {
        <Transition fallback=move || {
            view! { <Skeleton class="w-full h-56" /> }
        }>
            {move || {
                user.get()
                    .map(|user| match user {
                        Ok(user) => {
                            let username = user.username.clone();
                            Either::Left(
                                view! {
                                    <div class="flex flex-col gap-4">
                                        <ProfileHeader user />
                                        <ProfileTabs username />
                                        {children()}
                                    </div>
                                },
                            )
                        }
                        Err(_) => {
                            Either::Right(
                                view! {
                                    <p class="p-4 text-center rounded-md border border-dashed border-border type-small text-muted-foreground">
                                        {move || t_string!(i18n, profile.page.user_not_found)}
                                    </p>
                                },
                            )
                        }
                    })
            }}
        </Transition>
    };
    if games_tab {
        view! { <AppShell>{content}</AppShell> }.into_any()
    } else {
        view! {
            <SubPage title=Signal::derive(move || {
                t_string!(i18n, common.profile).to_string()
            })>{content}</SubPage>
        }
        .into_any()
    }
}
