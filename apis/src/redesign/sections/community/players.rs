use crate::{
    common::{game_speed_label, UserStatus},
    components::atoms::{rating::Rating, status_indicator::StatusIndicator},
    functions::users::{get_top_users, search_users},
    i18n::*,
    providers::{online_users::OnlineUsersSignal, AuthContext},
    redesign::{
        parts::{avatar::Avatar, speed_icon::SpeedIcon},
        primitives::{
            button::{Button, ButtonLink, ButtonSize, ButtonVariant},
            segmented::Segment,
        },
    },
    responses::UserResponse,
};
use leptos::{ev, prelude::*};
use leptos_icons::Icon;
use leptos_use::{use_document, use_event_listener};
use shared_types::GameSpeed;

const SPEEDS: [GameSpeed; 5] = [
    GameSpeed::Bullet,
    GameSpeed::Blitz,
    GameSpeed::Rapid,
    GameSpeed::Classic,
    GameSpeed::Correspondence,
];
const LIMIT: i64 = 20;

#[derive(Clone, Copy, PartialEq, Eq)]
enum Filter {
    Online,
    TopRated,
    None,
}

#[derive(Clone, PartialEq)]
struct Listed {
    rank: Option<usize>,
    user: UserResponse,
}

#[component]
pub fn Players() -> impl IntoView {
    let i18n = use_i18n();
    let online = expect_context::<OnlineUsersSignal>();
    let search = RwSignal::new(String::new());
    let filter = RwSignal::new(Filter::TopRated);
    let speed = RwSignal::new(GameSpeed::Bullet);
    let filtering = RwSignal::new(false);
    let _ = use_event_listener(use_document(), ev::keydown, move |event| {
        if event.key() == "Escape" {
            filtering.set(false);
        }
    });
    let found = LocalResource::new(move || {
        let pattern = search.get().trim().to_string();
        async move {
            if pattern.is_empty() {
                return Vec::new();
            }
            search_users(pattern, Vec::new()).await.unwrap_or_default()
        }
    });
    let top = LocalResource::new(move || {
        let speed = speed.get();
        async move { get_top_users(speed, LIMIT).await.unwrap_or_default() }
    });
    let online_users = move || {
        online.signal.with(|state| {
            state
                .username_user
                .iter()
                .filter(|(name, _)| {
                    matches!(state.username_status.get(*name), Some(UserStatus::Online))
                })
                .map(|(_, user)| user.clone())
                .collect::<Vec<_>>()
        })
    };
    let listed = Memo::new(move |_| {
        let plain = |user| Listed { rank: None, user };
        if !search.with(|search| search.trim().is_empty()) {
            return found
                .get()
                .map(|users| users.into_iter().map(plain).collect());
        }
        let ranked = || {
            top.get().map(|top| {
                top.into_iter()
                    .map(|(rank, user)| Listed {
                        rank: Some(rank),
                        user,
                    })
                    .collect::<Vec<_>>()
            })
        };
        match filter.get() {
            Filter::Online => Some(online_users().into_iter().map(plain).collect()),
            Filter::TopRated => ranked(),
            Filter::None => ranked().map(|top| {
                let mut all: Vec<_> = online_users().into_iter().map(plain).collect();
                for listed in top {
                    if all.iter().all(|other| other.user.uid != listed.user.uid) {
                        all.push(plain(listed.user));
                    }
                }
                all
            }),
        }
    });
    let pick = move |choice: Filter| move |()| filter.set(choice);
    view! {
        <section class="flex flex-col gap-3">
            <h2 class="type-title text-heading">
                {move || t_string!(i18n, redesign.community.players)}
            </h2>
            <div class="flex gap-2">
                <label class="flex flex-1 gap-2 items-center px-2 min-w-0 h-8 rounded-md border border-border">
                    <Icon
                        icon=icondata_lu::LuSearch
                        attr:class="size-4 shrink-0 text-muted-foreground"
                    />
                    <input
                        type="search"
                        class="w-full min-w-0 bg-transparent outline-none type-small"
                        aria-label=move || t_string!(i18n, redesign.messages.search)
                        placeholder=move || t_string!(i18n, redesign.messages.search)
                        on:input=move |event| search.set(event_target_value(&event))
                    />
                </label>
                <div class="relative">
                    <Button
                        variant=ButtonVariant::Outline
                        size=ButtonSize::Icon
                        attr:aria-label=move || t_string!(i18n, redesign.controls.filter)
                        attr:aria-expanded=move || filtering.get().to_string()
                        on:click=move |_| filtering.update(|open| *open = !*open)
                    >
                        <Icon icon=icondata_lu::LuFunnel attr:class="size-4" />
                    </Button>
                    <Show when=move || filtering.get()>
                        <div
                            class="fixed inset-0 z-30"
                            on:click=move |_| filtering.set(false)
                        ></div>
                        <div class="flex absolute right-0 top-10 z-40 flex-col p-1 w-56 rounded-md border shadow-lg [&_button]:border-0 border-border bg-popover">
                            <div class="flex justify-between items-center px-2 pb-1 mb-1 border-b border-border">
                                <h3 class="font-semibold type-body">
                                    {move || t_string!(i18n, redesign.controls.filter)}
                                </h3>
                                <Button
                                    variant=ButtonVariant::Outline
                                    size=ButtonSize::Icon
                                    attr:aria-label=move || {
                                        t_string!(i18n, redesign.controls.reset)
                                    }
                                    attr:disabled=move || filter.get() == Filter::TopRated
                                    on:click=move |_| filter.set(Filter::TopRated)
                                >
                                    <Icon icon=icondata_lu::LuRefreshCw attr:class="size-4" />
                                </Button>
                            </div>
                            <PlainRow
                                label=move || t_string!(i18n, redesign.community.online_only)
                                on=move || filter.get() == Filter::Online
                                on_toggle=pick(Filter::Online)
                            />
                            <PlainRow
                                label=move || t_string!(i18n, redesign.community.top_only)
                                on=move || filter.get() == Filter::TopRated
                                on_toggle=pick(Filter::TopRated)
                            />
                            <PlainRow
                                label=move || t_string!(i18n, redesign.community.none)
                                on=move || filter.get() == Filter::None
                                on_toggle=pick(Filter::None)
                            />
                        </div>
                    </Show>
                </div>
            </div>
            <Show when=move || {
                filter.get() == Filter::TopRated && search.with(|search| search.trim().is_empty())
            }>
                <div class="flex overflow-x-auto gap-1 pb-1 border-b border-border [scrollbar-width:none] *:shrink-0">
                    {SPEEDS
                        .into_iter()
                        .map(|option| {
                            view! {
                                <Segment
                                    selected=Signal::derive(move || speed.get() == option)
                                    on_select=move |()| speed.set(option)
                                    label=move || game_speed_label(i18n, option)
                                >
                                    <SpeedIcon speed=option class="mr-1 size-3.5" />
                                    <span class="type-small">
                                        {move || game_speed_label(i18n, option)}
                                    </span>
                                </Segment>
                            }
                        })
                        .collect_view()}
                </div>
            </Show>
            <div class="flex flex-col divide-y divide-border">
                {move || match listed.get() {
                    None => {
                        view! {
                            <p role="status" class="py-3 type-small text-muted-foreground">
                                {move || t_string!(i18n, common.loading)}
                            </p>
                        }
                            .into_any()
                    }
                    Some(users) if users.is_empty() => {
                        view! {
                            <p role="status" class="py-3 type-small text-muted-foreground">
                                {move || t_string!(i18n, redesign.community.nobody)}
                            </p>
                        }
                            .into_any()
                    }
                    Some(users) => {
                        let ranked = filter.get() == Filter::TopRated
                            && search.with(|search| search.trim().is_empty());
                        users
                            .into_iter()
                            .map(|listed| {
                                view! { <PlayerRow listed speed=ranked.then(|| speed.get()) /> }
                            })
                            .collect_view()
                            .into_any()
                    }
                }}
            </div>
        </section>
    }
}

/// With a speed, one rating and the rank; without, every rating in a row that scrolls.
#[component]
fn PlayerRow(listed: Listed, speed: Option<GameSpeed>) -> impl IntoView {
    let i18n = use_i18n();
    let Listed { rank, user } = listed;
    let me = expect_context::<AuthContext>().user;
    let username = StoredValue::new(user.username.clone());
    let other = move || {
        me.with(|me| {
            me.as_ref()
                .is_some_and(|me| username.with_value(|name| *name != me.user.username))
        })
    };
    let ratings = speed
        .map_or_else(|| SPEEDS.to_vec(), |speed| vec![speed])
        .into_iter()
        .filter_map(|speed| Some((speed, user.ratings.get(&speed)?.clone())))
        .map(|(speed, rating)| {
            view! {
                <span class="flex gap-1 items-center px-2 h-7 rounded-md border shrink-0 border-border type-small">
                    <SpeedIcon speed class="size-3.5" />
                    <Rating value=rating.rating certainty=rating.certainty />
                </span>
            }
        })
        .collect_view();
    view! {
        <div class="flex gap-2 items-center h-[46px]">
            <a
                href=format!("/@/{}", user.username)
                // Beside every rating the name has to leave them room to scroll in.
                class="flex gap-2 items-center min-w-0 no-link-style"
                class=(["w-[7.5rem]", "shrink-0"], speed.is_none())
                class=("flex-1", speed.is_some())
            >
                <span class="flex relative shrink-0">
                    <Avatar name=user.username.clone() bot=user.bot class="size-8" />
                    <span class="absolute -right-0.5 -bottom-0.5 empty:hidden">
                        <StatusIndicator
                            username=user.username.clone()
                            deleted=user.deleted
                            show_unknown=false
                        />
                    </span>
                </span>
                <span class="font-medium truncate type-small">{user.username.clone()}</span>
            </a>
            <Show when=other fallback=|| view! { <span class="w-8 shrink-0"></span> }>
                <ButtonLink
                    href=format!("/message/dm/{}", username.get_value())
                    variant=ButtonVariant::Outline
                    size=ButtonSize::Icon
                    class="shrink-0"
                    attr:aria-label=move || t_string!(i18n, redesign.community.message)
                >
                    <Icon icon=icondata_lu::LuMessageCircle attr:class="size-4" />
                </ButtonLink>
            </Show>
            <span
                class="flex overflow-x-auto gap-1 min-w-0 [scrollbar-width:none] *:first:ml-auto"
                class=("flex-1", speed.is_none())
                class=("shrink-0", speed.is_some())
            >
                {ratings}
            </span>
            {rank
                .filter(|_| speed.is_some())
                .map(|rank| {
                    view! {
                        <span class="grid place-items-center w-7 h-7 tabular-nums rounded-md shrink-0 bg-muted type-small">
                            {rank}
                        </span>
                    }
                })}
        </div>
    }
}

#[component]
fn PlainRow(
    #[prop(into)] label: TextProp,
    on: impl Fn() -> bool + Send + Sync + Copy + 'static,
    #[prop(into)] on_toggle: Callback<()>,
) -> impl IntoView {
    view! {
        <button
            type="button"
            role="menuitemradio"
            class="flex justify-between items-center px-2 h-10 text-left rounded-md cursor-pointer outline-none focus-visible:ring-2 type-small hover:bg-background-hover focus-visible:ring-ring"
            aria-checked=move || on().to_string()
            on:click=move |_| on_toggle.run(())
        >
            {move || label.get()}
            <Show when=on>
                <Icon icon=icondata_lu::LuCheck attr:class="size-4" />
            </Show>
        </button>
    }
}
