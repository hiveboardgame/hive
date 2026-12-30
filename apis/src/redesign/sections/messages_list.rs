use crate::{
    i18n::*,
    providers::{chat::Chat, messages_catalog::MessagesCatalog},
    redesign::{
        parts::{list_controls::ListControls, options_sheet::OptionsSheet, sort_rows::FlagRow},
        primitives::{
            button::{Button, ButtonSize, ButtonVariant},
            sheet::Sheet,
            skeleton::Skeleton,
        },
        sections::conversations::{
            unread_count,
            use_conversations,
            Conversation,
            ConversationKind,
            ConversationRow,
        },
    },
};
use leptos::prelude::*;
use leptos_icons::Icon;
use shared_types::ConversationKey;

#[derive(Clone, Copy, PartialEq, Eq)]
struct Sort {
    unread_first: bool,
    newest_first: bool,
    kind_first: Option<ConversationKind>,
}

impl Default for Sort {
    fn default() -> Self {
        Self {
            unread_first: true,
            newest_first: true,
            kind_first: None,
        }
    }
}

impl Sort {
    fn apply(self, list: &mut [Conversation], is_unread: impl Fn(&Conversation) -> bool) {
        list.sort_by_cached_key(|c| {
            let age = if self.newest_first {
                -c.last_message_id
            } else {
                c.last_message_id
            };
            (
                self.unread_first && !is_unread(c),
                self.kind_first.is_some_and(|kind| c.kind != kind),
                age,
            )
        });
    }
}

#[component]
pub fn MessagesList(current_path: Signal<String>) -> impl IntoView {
    let i18n = use_i18n();
    let chat = expect_context::<Chat>();
    let catalog = MessagesCatalog::new(chat);
    let loaded = catalog.snapshot();
    let conversations = use_conversations(catalog);
    let sort = RwSignal::new(Sort::default());
    // Indexed like `ConversationKind::ALL`.
    let shown = RwSignal::new([true; 4]);
    let sort_open = RwSignal::new(false);
    let filter_open = RwSignal::new(false);
    let more_open = RwSignal::new(false);
    let search = RwSignal::new(String::new());
    let selected = RwSignal::new(Vec::<ConversationKey>::new());
    let visible = Memo::new(move |_| {
        let shown = shown.get();
        let mut list = conversations.get();
        list.retain(|c| shown[c.kind as usize]);
        let query = search.get().trim().to_lowercase();
        if !query.is_empty() {
            list.retain(|c| {
                c.name.to_lowercase().contains(&query) || c.preview.to_lowercase().contains(&query)
            });
        }
        sort.get()
            .apply(&mut list, |c| unread_count(chat, &c.key).get() > 0);
        list
    });
    // A hidden row must not be acted on.
    Effect::new(move |_| {
        visible.with(|visible| {
            selected.maybe_update(|selected| {
                let before = selected.len();
                selected.retain(|key| visible.iter().any(|c| c.key == *key));
                selected.len() != before
            });
        });
    });
    let kind_name = move |kind: ConversationKind| match kind {
        ConversationKind::Direct => t_string!(i18n, redesign.messages.kind_dm),
        ConversationKind::Game => t_string!(i18n, redesign.messages.kind_game),
        ConversationKind::Tournament => t_string!(i18n, redesign.messages.kind_tournament),
        ConversationKind::Announcement => t_string!(i18n, redesign.messages.kind_announcement),
    };
    let kind_first_name = move |kind: ConversationKind| match kind {
        ConversationKind::Direct => t_string!(i18n, redesign.messages.dms_first),
        ConversationKind::Game => t_string!(i18n, redesign.messages.games_first),
        ConversationKind::Tournament => t_string!(i18n, redesign.messages.tournaments_first),
        ConversationKind::Announcement => t_string!(i18n, redesign.messages.announcements_first),
    };
    let mark_read = move |_| {
        let keys = selected.get_untracked();
        for conversation in conversations.get_untracked() {
            if keys.contains(&conversation.key) && conversation.key.tracks_read_receipts() {
                chat.mark_thread_caught_up(&conversation.key, conversation.last_message_id);
            }
        }
        selected.set(Vec::new());
        more_open.set(false);
    };
    view! {
        <div class="flex gap-2 items-center pb-3 border-b border-border">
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
                    prop:value=move || search.get()
                    on:input=move |event| search.set(event_target_value(&event))
                />
            </label>
            <ListControls
                on_sort=move |()| sort_open.set(true)
                on_filter=move |()| filter_open.set(true)
                sorted=Signal::derive(move || sort.get() != Sort::default())
                filtered=Signal::derive(move || shown.get() != [true; 4])
            />
            <Button
                variant=ButtonVariant::Outline
                size=ButtonSize::Icon
                attr:aria-label=move || t_string!(i18n, redesign.messages.more)
                attr:disabled=move || selected.with(Vec::is_empty)
                on:click=move |_| more_open.set(true)
            >
                <Icon icon=icondata_lu::LuEllipsisVertical attr:class="size-4" />
            </Button>
        </div>
        <Show
            when=move || loaded.with(Option::is_some)
            fallback=move || {
                view! {
                    <Show
                        when=move || catalog.loading().get()
                        fallback=move || {
                            view! {
                                <p role="alert" class="type-small text-muted-foreground">
                                    {move || t_string!(i18n, messages.page.failed_conversations)}
                                </p>
                                <Button
                                    variant=ButtonVariant::Outline
                                    on:click=move |_| catalog.retry(chat)
                                >
                                    {move || t_string!(i18n, common.retry)}
                                </Button>
                            }
                        }
                    >
                        <Skeleton class="w-full h-20" />
                        <Skeleton class="w-full h-20" />
                        <Skeleton class="w-full h-20" />
                    </Show>
                }
            }
        >
            <nav
                class="flex flex-col -mt-3 divide-y divide-border"
                aria-label=move || t_string!(i18n, common.messages)
            >
                <For
                    each=move || visible.get()
                    key=|c| (c.href.clone(), c.last_message_id, c.preview.clone())
                    children=move |conversation| {
                        let matcher = StoredValue::new(conversation.clone());
                        let current = Signal::derive(move || {
                            current_path.with(|path| matcher.with_value(|c| c.matches_path(path)))
                        });
                        let key = StoredValue::new(conversation.key.clone());
                        let checked = move || {
                            key.with_value(|key| selected.with(|selected| selected.contains(key)))
                        };
                        view! {
                            <div class="flex gap-2 items-start">
                                <button
                                    type="button"
                                    role="checkbox"
                                    class="grid place-items-center mt-3 w-6 h-6 rounded-md border cursor-pointer outline-none focus-visible:ring-2 shrink-0 border-border aria-checked:bg-primary aria-checked:text-primary-foreground focus-visible:ring-ring"
                                    aria-label=format!(
                                        "{}: {}",
                                        t_string!(i18n, redesign.messages.select),
                                        conversation.name,
                                    )
                                    aria-checked=move || checked().to_string()
                                    on:click=move |_| {
                                        let key = key.get_value();
                                        selected
                                            .update(|selected| {
                                                match selected.iter().position(|k| *k == key) {
                                                    Some(index) => {
                                                        selected.remove(index);
                                                    }
                                                    None => selected.push(key),
                                                }
                                            });
                                    }
                                >
                                    <Show when=checked>
                                        <Icon icon=icondata_lu::LuCheck attr:class="size-4" />
                                    </Show>
                                </button>
                                <ConversationRow conversation current />
                            </div>
                        }
                    }
                />
            </nav>
            <Show when=move || visible.with(Vec::is_empty)>
                <p class="p-4 text-center rounded-md border border-dashed border-border type-small text-muted-foreground">
                    {move || t_string!(i18n, redesign.messages.empty)}
                </p>
            </Show>
        </Show>
        <Sheet
            open=more_open
            title=move || t_string!(i18n, redesign.messages.more)
            close_label=move || t_string!(i18n, common.close)
        >
            <div class="grid gap-2">
                <Button variant=ButtonVariant::Outline on:click=mark_read>
                    <Icon icon=icondata_lu::LuEye attr:class="size-4" />
                    {move || t_string!(i18n, redesign.messages.mark_read)}
                </Button>
                <Button variant=ButtonVariant::Outline attr:disabled=true>
                    <Icon icon=icondata_lu::LuTrash2 attr:class="size-4" />
                    {move || t_string!(i18n, redesign.messages.delete_soon)}
                </Button>
            </div>
        </Sheet>
        <OptionsSheet
            open=sort_open
            title=move || t_string!(i18n, redesign.controls.sort)
            changed=Signal::derive(move || sort.get() != Sort::default())
            on_reset=move |()| sort.set(Sort::default())
        >
            <FlagRow
                label=move || t_string!(i18n, redesign.messages.unread_first)
                on=move || sort.get().unread_first
                on_toggle=move |()| sort.update(|s| s.unread_first = !s.unread_first)
            />
            <FlagRow
                label=move || t_string!(i18n, redesign.messages.newest_first)
                on=move || sort.get().newest_first
                on_toggle=move |()| sort.update(|s| s.newest_first = !s.newest_first)
            />
            {ConversationKind::ALL
                .map(|kind| {
                    view! {
                        <FlagRow
                            label=move || kind_first_name(kind)
                            on=move || sort.get().kind_first == Some(kind)
                            on_toggle=move |()| {
                                sort.update(|s| {
                                    s.kind_first = (s.kind_first != Some(kind)).then_some(kind);
                                });
                            }
                        />
                    }
                })
                .collect_view()}
        </OptionsSheet>
        <OptionsSheet
            open=filter_open
            title=move || t_string!(i18n, redesign.controls.filter)
            changed=Signal::derive(move || shown.get() != [true; 4])
            on_reset=move |()| shown.set([true; 4])
        >
            {ConversationKind::ALL
                .map(|kind| {
                    view! {
                        <FlagRow
                            label=move || kind_name(kind)
                            on=move || shown.get()[kind as usize]
                            on_toggle=move |()| {
                                shown.update(|s| s[kind as usize] = !s[kind as usize]);
                            }
                        />
                    }
                })
                .collect_view()}
        </OptionsSheet>
    }
}
