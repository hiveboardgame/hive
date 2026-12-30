use crate::{
    common::localized_error_message,
    functions::{
        devices::{list_devices, unregister_device},
        notification_preferences::{get_notification_preferences, set_notification_preferences},
        oauth::{get_discord_handle, DiscordHandleStatus, StartDiscordLink},
    },
    i18n::*,
    pwa,
    redesign::{
        parts::settings_list::{SettingsGroup, SettingsRow},
        primitives::{
            button::{button_class, Button, ButtonSize, ButtonVariant},
            chip::{Chip, ChipSize, ChipTone},
            sheet::Sheet,
            switch::Switch,
        },
    },
    responses::{NotificationPreferencesResponse, PushDeviceResponse},
    security::csrf::ActionForm,
};
use leptos::{prelude::*, task::spawn_local};
use leptos_i18n::I18nContext;
use leptos_router::{
    hooks::{use_location, use_navigate, use_query_map},
    NavigateOptions,
};
use shared_types::{NotificationCategory, CHANNEL_DISCORD, CHANNEL_PUSH};

const EVENTS: [NotificationCategory; 5] = [
    NotificationCategory::YourTurn,
    NotificationCategory::Challenges,
    NotificationCategory::GameEnded,
    NotificationCategory::Tournament,
    NotificationCategory::Schedules,
];
const DISCORD_INVITE: &str = "https://discord.gg/7EwNTJnfab";

#[derive(Clone, Default)]
struct Push {
    supported: bool,
    subscribed: bool,
    ios_hint: bool,
    devices: Vec<PushDeviceResponse>,
}

#[derive(Clone, Copy)]
struct Preferences {
    value: RwSignal<NotificationPreferencesResponse>,
    save: Callback<()>,
    failed: Signal<bool>,
}

/// Saves are queued, so that quick presses cannot land out of order.
fn use_preferences() -> Preferences {
    let value = RwSignal::new(NotificationPreferencesResponse::default());
    let resource = OnceResource::new(get_notification_preferences());
    Effect::new(move |_| {
        if let Some(Ok(preferences)) = resource.get() {
            value.set(preferences);
        }
    });
    let save = Action::new(move |_: &()| {
        let payload = value.get_untracked();
        async move { set_notification_preferences(payload).await }
    });
    let again = RwSignal::new(false);
    Effect::new(move |was_pending: Option<bool>| {
        let pending = save.pending().get();
        if was_pending == Some(true) && !pending && again.get_untracked() {
            again.set(false);
            save.dispatch(());
        }
        pending
    });
    Preferences {
        value,
        save: Callback::new(move |()| {
            if save.pending().get_untracked() {
                again.set(true);
            } else {
                save.dispatch(());
            }
        }),
        failed: Signal::derive(move || save.value().with(|result| matches!(result, Some(Err(_))))),
    }
}

#[component]
pub fn NotificationRows() -> impl IntoView {
    let i18n = use_i18n();
    let preferences = use_preferences();
    let refresh = RwSignal::new(0_u32);
    let push = LocalResource::new(move || {
        refresh.track();
        async move {
            if !pwa::supported() {
                return Push {
                    ios_hint: pwa::ios_needs_install(),
                    ..Default::default()
                };
            }
            if !pwa::push_available().await {
                return Push::default();
            }
            let endpoint = pwa::current_endpoint().await;
            let devices = list_devices(endpoint).await.unwrap_or_default();
            Push {
                supported: true,
                subscribed: devices.iter().any(|device| device.is_current),
                ios_hint: false,
                devices,
            }
        }
    });
    let discord = Action::new(move |_: &()| async { get_discord_handle().await });
    Effect::new(move |_| {
        discord.dispatch(());
    });
    let push_on = Signal::derive(move || push.get().is_some_and(|push| !push.devices.is_empty()));
    let discord_on = Signal::derive(move || {
        matches!(
            discord.value().get(),
            Some(Ok(DiscordHandleStatus::Linked(_)))
        )
    });
    let push_open = RwSignal::new(false);
    let discord_open = RwSignal::new(false);
    let query = use_query_map();
    let navigate = use_navigate();
    let pathname = use_location().pathname;
    Effect::new(move |_| {
        let sheet = match query.with(|query| query.get("sheet")).as_deref() {
            Some("push") => push_open,
            Some("discord") => discord_open,
            _ => return,
        };
        sheet.set(true);
        // Asked for once: a reload or a second press of the same link starts over.
        let options = NavigateOptions {
            replace: true,
            scroll: false,
            ..Default::default()
        };
        navigate(&pathname.get_untracked(), options);
    });
    view! {
        <SettingsGroup title=move || t_string!(i18n, redesign.settings_page.notifications)>
            <SettingsRow
                label=move || t_string!(i18n, redesign.settings_page.push)
                on_press=move |()| push_open.set(true)
                status=move || view! { <Enabled on=push_on /> }
            />
            <SettingsRow
                label=move || t_string!(i18n, redesign.settings_page.discord)
                on_press=move |()| discord_open.set(true)
                status=move || view! { <Enabled on=discord_on /> }
            />
        </SettingsGroup>
        <Sheet
            open=push_open
            title=move || t_string!(i18n, redesign.settings_page.push)
            close_label=move || t_string!(i18n, common.close)
            title_extra=move || view! { <Enabled on=push_on /> }
        >
            <PushSettings push refresh preferences />
        </Sheet>
        <Sheet
            open=discord_open
            title=move || t_string!(i18n, redesign.settings_page.discord)
            close_label=move || t_string!(i18n, common.close)
            title_extra=move || view! { <Enabled on=discord_on /> }
        >
            <DiscordSettings discord discord_on preferences />
        </Sheet>
    }
}

#[component]
fn Enabled(on: Signal<bool>) -> impl IntoView {
    let i18n = use_i18n();
    view! {
        <Show when=move || on.get()>
            <Chip size=ChipSize::Small tone=ChipTone::Success>
                {move || t_string!(i18n, redesign.settings_page.enabled)}
            </Chip>
        </Show>
    }
}

#[component]
fn PushSettings(
    push: LocalResource<Push>,
    refresh: RwSignal<u32>,
    preferences: Preferences,
) -> impl IntoView {
    let i18n = use_i18n();
    let busy = RwSignal::new(false);
    let error = RwSignal::new(None::<pwa::PushError>);
    let tested = RwSignal::new(None::<Result<(), pwa::PushError>>);
    let status = move || push.get().unwrap_or_default();
    let toggle = move |_| {
        if busy.get_untracked() {
            return;
        }
        busy.set(true);
        error.set(None);
        let enable = !push.get_untracked().is_some_and(|push| push.subscribed);
        spawn_local(async move {
            let result = if enable {
                pwa::subscribe().await
            } else {
                pwa::unsubscribe().await
            };
            match result {
                Ok(()) => refresh.update(|n| *n += 1),
                Err(e) => error.set(Some(e)),
            }
            busy.set(false);
        });
    };
    let remove = move |id: String, is_current: bool| {
        spawn_local(async move {
            let _ = if is_current {
                pwa::unsubscribe().await
            } else {
                unregister_device(id)
                    .await
                    .map_err(|_| pwa::PushError::RegistrationFailed)
            };
            refresh.update(|n| *n += 1);
        });
    };
    let test = move |_| {
        tested.set(None);
        spawn_local(async move {
            tested.set(Some(pwa::send_test().await));
        });
    };
    view! {
        <p class="type-small text-muted-foreground">
            {move || {
                if status().ios_hint {
                    t_string!(i18n, notifications.ios.body)
                } else if push.get().is_some() && !status().supported {
                    t_string!(
                        i18n, notifications.page.browser_notifications_are_not_available_in_this_browser
                    )
                } else {
                    t_string!(i18n, redesign.settings_page.push_body)
                }
            }}
        </p>
        <Show when=move || !status().devices.is_empty()>
            <h3 class="font-semibold type-body">
                {move || t_string!(i18n, redesign.settings_page.devices)}
            </h3>
            <div class="flex flex-col px-2 rounded-md border divide-y border-border divide-border">
                {move || {
                    status()
                        .devices
                        .into_iter()
                        .map(|device| {
                            let id = StoredValue::new(device.id);
                            let is_current = device.is_current;
                            let platform = if device.platform == "web" {
                                t_string!(i18n, notifications.devices.platform_web).to_string()
                            } else {
                                device.platform
                            };
                            view! {
                                <div class="flex gap-2 items-center py-2">
                                    <div class="flex flex-col mr-auto min-w-0">
                                        <span class="type-small">
                                            {platform}
                                            {is_current
                                                .then(|| {
                                                    view! {
                                                        <Chip
                                                            size=ChipSize::Small
                                                            tone=ChipTone::Success
                                                            class="ml-1"
                                                        >
                                                            {move || t_string!(i18n, redesign.settings_page.current)}
                                                        </Chip>
                                                    }
                                                })}
                                        </span>
                                        <span class="truncate type-micro text-muted-foreground">
                                            {move || t_string!(i18n, notifications.devices.last_active)}
                                            " " {device.last_seen.clone()}
                                        </span>
                                    </div>
                                    {is_current
                                        .then(|| {
                                            view! {
                                                <Button variant=ButtonVariant::Outline on:click=test>
                                                    {move || t_string!(i18n, redesign.settings_page.test)}
                                                </Button>
                                            }
                                        })}
                                    <Button
                                        variant=ButtonVariant::Outline
                                        on:click=move |_| remove(id.get_value(), is_current)
                                    >
                                        {move || t_string!(i18n, common.remove)}
                                    </Button>
                                </div>
                            }
                        })
                        .collect_view()
                }}
            </div>
        </Show>
        {move || {
            tested
                .get()
                .map(|result| match result {
                    Ok(()) => t_string!(i18n, notifications.browser.test_sent).to_string(),
                    Err(e) => {
                        format!(
                            "{} {}",
                            t_string!(i18n, notifications.browser.test_failed),
                            e.message(i18n),
                        )
                    }
                })
                .map(|message| {
                    view! {
                        <p role="status" class="type-small">
                            {message}
                        </p>
                    }
                })
        }}
        <EventSwitches
            preferences
            channel=CHANNEL_PUSH
            disabled=Signal::derive(move || status().devices.is_empty())
        />
        {move || {
            error
                .get()
                .map(|error| {
                    view! {
                        <p role="alert" class="type-small">
                            {error.message(i18n)}
                        </p>
                    }
                })
        }}
        <Show when=move || status().supported>
            <Button attr:disabled=move || busy.get() on:click=toggle>
                {move || {
                    if busy.get() {
                        t_string!(i18n, notifications.browser.working)
                    } else if status().subscribed {
                        t_string!(i18n, notifications.browser.disable)
                    } else {
                        t_string!(i18n, notifications.browser.enable)
                    }
                }}
            </Button>
        </Show>
    }
}

#[component]
fn DiscordSettings(
    discord: Action<(), Result<DiscordHandleStatus, ServerFnError>>,
    discord_on: Signal<bool>,
    preferences: Preferences,
) -> impl IntoView {
    let i18n = use_i18n();
    let link = ServerAction::<StartDiscordLink>::new();
    let status = move || match discord.value().get() {
        Some(Ok(DiscordHandleStatus::Linked(name))) => name,
        Some(Ok(DiscordHandleStatus::NotLoggedIn)) => {
            t_string!(i18n, notifications.page.sign_in_to_link_discord).to_string()
        }
        Some(Ok(DiscordHandleStatus::Unavailable)) => t_string!(
            i18n,
            notifications.page.discord_status_temporarily_unavailable
        )
        .to_string(),
        Some(Err(_)) => t_string!(i18n, notifications.page.error_loading_discord_name).to_string(),
        _ => t_string!(i18n, notifications.page.no_discord_account_linked).to_string(),
    };
    view! {
        <p class="type-small text-muted-foreground">
            {move || t_string!(i18n, redesign.settings_page.discord_body)}
        </p>
        <p class="type-small">{status}</p>
        <EventSwitches
            preferences
            channel=CHANNEL_DISCORD
            disabled=Signal::derive(move || !discord_on.get())
        />
        <Show
            when=move || discord_on.get()
            fallback=move || {
                view! {
                    <a
                        href=DISCORD_INVITE
                        target="_blank"
                        rel="noopener noreferrer"
                        class=button_class(
                            ButtonVariant::Outline,
                            ButtonSize::Default,
                            "w-full no-link-style",
                        )
                    >
                        {move || t_string!(i18n, notifications.page.join_discord)}
                    </a>
                    <ActionForm action=link attr:class="flex flex-col">
                        <button
                            type="submit"
                            disabled=move || link.pending().get()
                            class=button_class(
                                ButtonVariant::Primary,
                                ButtonSize::Default,
                                "w-full",
                            )
                        >
                            {move || t_string!(i18n, notifications.page.link_discord_account)}
                        </button>
                    </ActionForm>
                    {move || {
                        link.value()
                            .get()
                            .and_then(Result::err)
                            .map(|error| {
                                view! {
                                    <p role="alert" class="type-small">
                                        {localized_error_message(i18n, &error.to_string())}
                                    </p>
                                }
                            })
                    }}
                }
            }
        >
            <p class="type-small text-muted-foreground">
                {move || t_string!(i18n, redesign.settings_page.discord_off)}
            </p>
        </Show>
    }
}

#[component]
fn EventSwitches(
    preferences: Preferences,
    channel: &'static str,
    disabled: Signal<bool>,
) -> impl IntoView {
    let i18n = use_i18n();
    let Preferences {
        value,
        save,
        failed,
    } = preferences;
    view! {
        <h3 class="font-semibold type-body">
            {move || t_string!(i18n, redesign.settings_page.preferences)}
        </h3>
        <div class="flex flex-col px-2 rounded-md border divide-y border-border divide-border">
            {EVENTS
                .into_iter()
                .enumerate()
                .map(|(index, category)| {
                    let label = move || event_label(i18n, category);
                    let checked = Signal::derive(move || {
                        !disabled.get()
                            && value.with(|p| p.channels(category).iter().any(|c| c == channel))
                    });
                    view! {
                        // Listed third in the design, though nothing sends it yet.
                        {(index == 2).then(|| view! { <MoveConfirmationSoon /> })}
                        <div class="flex gap-2 justify-between items-center h-[45px] type-small">
                            <span>{label}</span>
                            <Switch
                                checked
                                disabled
                                label
                                on_change=move |on: bool| {
                                    value
                                        .update(|p| {
                                            let channels = p.channels_mut(category);
                                            channels.retain(|c| c != channel);
                                            if on {
                                                channels.push(channel.to_string());
                                            }
                                        });
                                    save.run(());
                                }
                            />
                        </div>
                    }
                })
                .collect_view()}
        </div>
        <Show when=move || failed.get()>
            <p role="alert" class="type-small">
                {move || t_string!(i18n, notifications.page.save_failed)}
            </p>
        </Show>
    }
}

#[component]
fn MoveConfirmationSoon() -> impl IntoView {
    let i18n = use_i18n();
    view! {
        <div class="flex gap-2 justify-between items-center h-[45px] type-small">
            <span>{move || t_string!(i18n, redesign.settings_page.move_confirm)}</span>
            <span class="type-micro text-muted-foreground">
                {move || t_string!(i18n, redesign.soon)}
            </span>
        </div>
    }
}

fn event_label(i18n: I18nContext<Locale, I18nKeys>, category: NotificationCategory) -> String {
    match category {
        NotificationCategory::YourTurn => t_string!(i18n, notifications.events.your_turn),
        NotificationCategory::Challenges => t_string!(i18n, notifications.events.challenges),
        NotificationCategory::GameEnded => t_string!(i18n, common.game_ended),
        NotificationCategory::Tournament => t_string!(i18n, notifications.events.tournament),
        NotificationCategory::Schedules => t_string!(i18n, notifications.events.schedules),
        NotificationCategory::Dms => t_string!(i18n, notifications.events.dms),
    }
    .to_string()
}
