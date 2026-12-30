use crate::{
    common::{auth_page_url, current_page_path},
    components::{
        atoms::unread_badge::UnreadBadge,
        molecules::ping::Ping,
        organisms::{dropdowns::locale::select_locale, logout::Logout},
    },
    i18n::*,
    providers::{chat::Chat, messages_catalog::MessagesCatalog, AuthContext, Config},
    redesign::{
        parts::{
            avatar::Avatar,
            menu_rows::{MenuLink, MenuRow},
        },
        primitives::{
            button::{Button, ButtonSize, ButtonVariant},
            segmented::{Segment, Segmented},
            sheet::{Sheet, SheetSide},
        },
        sections::conversations::{unread_count, use_conversations, ConversationRow},
    },
};
use leptos::prelude::*;
use leptos_icons::Icon;
use leptos_router::hooks::use_location;

const PREVIEWS: usize = 3;

#[component]
pub fn AccountMenu(username: String, update_available: Signal<bool>) -> impl IntoView {
    let i18n = use_i18n();
    let chat = expect_context::<Chat>();
    let open = RwSignal::new(false);
    let unread_total = Memo::new(move |_| chat.total_unread_count_excluding_game(None));
    let needs_attention = move || update_available.get() || unread_total.get() > 0;
    let pathname = use_location().pathname;
    Effect::watch(
        move || pathname.get(),
        move |_, _, _| open.set(false),
        false,
    );
    let username = StoredValue::new(username);
    view! {
        <span class="relative">
            <Button
                variant=ButtonVariant::Outline
                size=ButtonSize::IconLarge
                attr:aria-haspopup="dialog"
                attr:aria-label=move || t_string!(i18n, redesign.menu.open)
                on:click=move |_| open.set(true)
            >
                <Icon icon=icondata_lu::LuMenu attr:class="size-4" />
            </Button>
            <Show when=needs_attention>
                <span
                    aria-hidden="true"
                    class="absolute -top-0.5 -right-0.5 rounded-full border-2 size-3 bg-primary border-card"
                ></span>
            </Show>
        </span>
        <Sheet
            open
            side=SheetSide::Right
            title=move || t_string!(i18n, redesign.menu.open)
            close_label=move || t_string!(i18n, common.close)
        >
            // Mounted only while open, so the conversations are fetched when looked at.
            <Show when=move || open.get()>
                <MenuBody
                    username=username.get_value()
                    update_available
                    unread_total
                    on_close=Callback::new(move |()| open.set(false))
                />
            </Show>
        </Sheet>
    }
}

#[component]
fn MenuBody(
    username: String,
    update_available: Signal<bool>,
    unread_total: Memo<i64>,
    on_close: Callback<()>,
) -> impl IntoView {
    let i18n = use_i18n();
    let auth = expect_context::<AuthContext>();
    let is_admin = move || auth.user.with(|a| a.as_ref().is_some_and(|v| v.user.admin));
    let profile_href = format!("/@/{username}");
    view! {
        <a
            href=profile_href.clone()
            class="flex gap-2 items-center px-2 pb-3 border-b no-link-style border-border"
            on:click=move |_| on_close.run(())
        >
            <Avatar name=username.clone() class="size-[46px]" />
            <span class="flex flex-col min-w-0">
                <span class="truncate type-body">{username.clone()}</span>
                <span class="truncate type-body text-muted-foreground">
                    {format!("@{username}")}
                </span>
            </span>
        </a>
        <Show when=update_available>
            <UpdateNotice />
        </Show>
        <nav class="flex flex-col">
            <MenuLink
                href=profile_href
                icon=icondata_lu::LuUser
                label=move || t_string!(i18n, common.profile)
                on_navigate=on_close
            />
            <MenuLink
                href="/message"
                icon=icondata_lu::LuMail
                label=move || t_string!(i18n, common.messages)
                on_navigate=on_close
                trailing=move || {
                    view! {
                        <UnreadBadge
                            count=unread_total
                            aria_label=Signal::derive(move || {
                                t_string!(
                                    i18n,
                                    messages.chat.unread_badge,
                                    count = unread_total.get(),
                                    conversation = t_string!(i18n, common.messages).to_string()
                                )
                                    .to_string()
                            })
                        />
                    }
                }
            />
            <UnreadPreviews on_navigate=on_close />
            <MenuLink
                href="/top_players"
                icon=icondata_lu::LuTrophy
                label=move || t_string!(i18n, header.community.top_players)
                on_navigate=on_close
            />
            <MenuLink
                href="/top_bots"
                icon=icondata_lu::LuBot
                label=move || t_string!(i18n, header.community.top_bots)
                on_navigate=on_close
            />
            <MenuLink
                href="/archive"
                icon=icondata_lu::LuArchive
                label=move || t_string!(i18n, header.learn.archive)
                on_navigate=on_close
            />
            <MenuLink
                href="/rules_summary"
                icon=icondata_lu::LuBookOpen
                label=move || t_string!(i18n, header.learn.rules_summary)
                on_navigate=on_close
            />
        </nav>
        <div class="flex flex-col pt-2 mt-auto border-t border-border">
            <div class="[&_.ui-dropdown-status]:w-full">
                <Ping redesigned=true />
            </div>
            <MenuLink
                href="/faq"
                icon=icondata_lu::LuInfo
                label=move || t_string!(i18n, redesign.menu.about)
                on_navigate=on_close
            />
            <div class="flex gap-2 items-center px-2 h-11 opacity-50 type-body">
                <Icon icon=icondata_lu::LuGhost attr:class="size-4 shrink-0" />
                <span class="mr-auto">{move || t_string!(i18n, redesign.menu.incognito)}</span>
                <span class="type-small">{move || t_string!(i18n, redesign.soon)}</span>
            </div>
            <LanguageRow />
            <ThemeRow />
            <MenuLink
                href=Signal::derive(move || auth_page_url("/account", &current_page_path()))
                icon=icondata_lu::LuSettings
                label=move || t_string!(i18n, redesign.menu.settings)
                on_navigate=on_close
            />
            <Show when=is_admin>
                <MenuLink
                    href="/admin"
                    icon=icondata_lu::LuShield
                    label="Admin"
                    on_navigate=on_close
                />
            </Show>
            <Logout
                icon=true
                class="flex gap-2 justify-start items-center px-2 w-full h-11 text-red-600 rounded-md cursor-pointer outline-none dark:text-red-400 focus-visible:ring-2 type-body hover:bg-muted focus-visible:ring-ring"
            />
        </div>
    }
}

#[component]
fn UnreadPreviews(on_navigate: Callback<()>) -> impl IntoView {
    let chat = expect_context::<Chat>();
    let conversations = use_conversations(MessagesCatalog::new(chat));
    let unread = Memo::new(move |_| {
        conversations
            .get()
            .into_iter()
            .filter(|c| unread_count(chat, &c.key).get() > 0)
            .take(PREVIEWS)
            .collect::<Vec<_>>()
    });
    view! {
        <div class="flex flex-col pr-2 pl-8">
            <For
                each=move || unread.get()
                key=|c| (c.href.clone(), c.last_message_id)
                children=move |conversation| {
                    view! { <ConversationRow conversation on_press=on_navigate bare=true /> }
                }
            />
        </div>
    }
}

#[component]
fn UpdateNotice() -> impl IntoView {
    let i18n = use_i18n();
    let pathname = use_location().pathname;
    let in_analysis =
        move || pathname.with(|path| path == "/analysis" || path.starts_with("/analysis/"));
    view! {
        <div class="flex flex-col gap-2 p-3 rounded-md bg-muted">
            <div class="flex gap-2 items-center type-small">
                <Icon icon=icondata_lu::LuRefreshCw attr:class="size-4 shrink-0" />
                <span class="font-semibold">
                    {move || t_string!(i18n, header.user_menu.update_available)}
                </span>
            </div>
            <p class="type-small text-muted-foreground">
                {move || {
                    if in_analysis() {
                        t_string!(i18n, header.user_menu.save_analysis_before_refresh)
                    } else {
                        t_string!(i18n, header.user_menu.refresh_when_ready)
                    }
                }}
            </p>
            <Button
                variant=ButtonVariant::Outline
                on:click=move |_| {
                    let _ = window().location().reload();
                }
            >
                {move || t_string!(i18n, common.refresh)}
            </Button>
        </div>
    }
}

#[component]
fn ThemeRow() -> impl IntoView {
    let i18n = use_i18n();
    let Config(config, set_cookie) = expect_context();
    // `None` follows the system.
    let select = move |dark: Option<bool>| {
        set_cookie.update(|cookie| {
            if let Some(cookie) = cookie {
                cookie.follow_system_theme = dark.is_none();
                if let Some(dark) = dark {
                    cookie.prefers_dark = dark;
                } else if let Ok(Some(query)) = window().match_media("(prefers-color-scheme: dark)")
                {
                    cookie.prefers_dark = query.matches();
                }
            }
        });
    };
    let chosen =
        Signal::derive(move || config.with(|c| (!c.follow_system_theme).then_some(c.prefers_dark)));
    view! {
        <MenuRow icon=icondata_lu::LuPalette label=move || t_string!(i18n, redesign.menu.theme)>
            <Segmented label=move || t_string!(i18n, redesign.menu.theme)>
                <Segment
                    selected=Signal::derive(move || chosen.get() == Some(false))
                    on_select=move |()| select(Some(false))
                    label=move || t_string!(i18n, redesign.menu.theme_light)
                >
                    <Icon icon=icondata_lu::LuSunMedium attr:class="size-4" />
                </Segment>
                <Segment
                    selected=Signal::derive(move || chosen.get() == Some(true))
                    on_select=move |()| select(Some(true))
                    label=move || t_string!(i18n, redesign.menu.theme_dark)
                >
                    <Icon icon=icondata_lu::LuMoon attr:class="size-4" />
                </Segment>
                <Segment
                    selected=Signal::derive(move || chosen.get().is_none())
                    on_select=move |()| select(None)
                    label=move || t_string!(i18n, redesign.menu.theme_system)
                >
                    <Icon icon=icondata_lu::LuMonitor attr:class="size-4" />
                </Segment>
            </Segmented>
        </MenuRow>
    }
}

#[component]
fn LanguageRow() -> impl IntoView {
    let i18n = use_i18n();
    let expanded = RwSignal::new(false);
    view! {
        <button
            type="button"
            class="flex gap-2 items-center px-2 w-full h-11 rounded-md cursor-pointer outline-none focus-visible:ring-2 type-body hover:bg-background-hover focus-visible:ring-ring"
            aria-expanded=move || expanded.get().to_string()
            on:click=move |_| expanded.update(|e| *e = !*e)
        >
            <Icon icon=icondata_lu::LuLanguages attr:class="size-4 shrink-0" />
            <span class="mr-auto">{move || t_string!(i18n, redesign.menu.language)}</span>
            <span class="uppercase text-muted-foreground">
                {move || i18n.get_locale().to_string()}
            </span>
        </button>
        <Show when=expanded>
            <div
                role="group"
                aria-label=move || t_string!(i18n, redesign.menu.language)
                class="grid grid-cols-5 gap-1 px-2 pb-2"
            >
                <For each=Locale::get_all key=move |locale| locale.to_string() let:locale>
                    <button
                        type="button"
                        class="h-9 uppercase rounded-md transition-colors cursor-pointer outline-none focus-visible:ring-2 type-small aria-pressed:bg-muted aria-pressed:font-semibold hover:bg-background-hover focus-visible:ring-ring"
                        aria-pressed=move || (i18n.get_locale() == *locale).to_string()
                        on:click=move |_| select_locale(*locale)
                    >
                        {locale.to_string()}
                    </button>
                </For>
            </div>
        </Show>
    }
}
