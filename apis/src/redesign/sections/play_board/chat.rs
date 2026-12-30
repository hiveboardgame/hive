use crate::{
    components::{
        molecules::game_thread_toggle::{use_embedded_game_chat_state, GameThreadToggle},
        organisms::chat::GameChatWindow,
    },
    i18n::*,
    providers::{
        chat::Chat,
        game_state::{GameStateStore, GameStateStoreFields},
        AuthContext,
    },
    redesign::{
        parts::avatar::Avatar,
        primitives::{float_button::FloatButton, sheet::Sheet},
    },
};
use leptos::prelude::*;
use leptos_icons::Icon;
use leptos_router::hooks::use_params_map;
use leptos_use::{use_timeout_fn, UseTimeoutFnReturn};
use shared_types::{ConversationKey, GameId, GameThread};

#[component]
pub fn ChatButton(open: RwSignal<bool>) -> impl IntoView {
    let i18n = use_i18n();
    let chat = expect_context::<Chat>();
    let game_id = use_game_id();
    let game_state = expect_context::<GameStateStore>();
    let thread = use_embedded_game_chat_state();
    let access = thread.access;
    let unread = Memo::new(move |_| game_id.with(|id| chat.unread_count_for_game(id)));
    let loaded = game_state.white_id();
    view! {
        <FloatButton
            label=move || {
                if unread.get() != 0 {
                    t_string!(i18n, redesign.board.chat_unread)
                } else {
                    t_string!(i18n, redesign.board.chat)
                }
            }
            on_press=move |()| open.set(true)
        >
            <Icon icon=icondata_lu::LuMessageCircle attr:class="size-6" />
            <Show when=move || unread.get() != 0>
                <span
                    aria-hidden="true"
                    class="absolute right-1.5 bottom-1.5 bg-red-600 rounded-full size-2.5"
                ></span>
            </Show>
        </FloatButton>
        <Sheet
            open
            title=move || t_string!(i18n, common.chat)
            close_label=move || t_string!(i18n, common.close)
        >
            <Show when=move || open.get() && loaded.get().is_some()>
                <div data-keeps-board-selection class="flex flex-col gap-2 hg-skin h-[55dvh]">
                    <GameThreadToggle
                        selected=thread.selected_thread
                        players_enabled=Signal::derive(move || {
                            access.get().can_read(GameThread::Players)
                        })
                        spectators_enabled=Signal::derive(move || {
                            access.get().can_read(GameThread::Spectators)
                        })
                    />
                    <div class="flex overflow-hidden flex-col flex-1 min-h-0">
                        <GameChatWindow selected_thread=thread.selected_thread />
                    </div>
                </div>
            </Show>
        </Sheet>
    }
}

fn use_game_id() -> Memo<GameId> {
    let params = use_params_map();
    Memo::new(move |_| {
        params
            .get()
            .get("nanoid")
            .map(|id| GameId(id.to_owned()))
            .unwrap_or_default()
    })
}

#[component]
pub fn ChatToast(open: RwSignal<bool>) -> impl IntoView {
    let chat = expect_context::<Chat>();
    let identity = expect_context::<AuthContext>().identity;
    let game_response = expect_context::<GameStateStore>().game_response();
    // Only players have the players' chat, so the sender is whoever they are playing.
    let sender = Signal::derive(move || {
        let user = identity.get().and_then(|identity| identity.user_id())?;
        game_response.with(|game| {
            let game = game.as_ref()?;
            let other = if game.white_player.uid == user {
                &game.black_player
            } else {
                &game.white_player
            };
            Some((other.username.clone(), other.bot))
        })
    });
    let game_id = use_game_id();
    let shown = RwSignal::new(None::<String>);
    let UseTimeoutFnReturn { start, stop, .. } =
        use_timeout_fn(move |_: ()| shown.set(None), 5000.0);
    Effect::watch(move || game_id.get(), move |_, _, _| shown.set(None), false);
    Effect::watch(
        move || chat.catalog_activity(),
        move |activity, _, _| {
            let Some(activity) = activity else {
                return;
            };
            let id = game_id.get_untracked();
            // Own messages are read already, so only the opponent's leave a count.
            if activity.key == ConversationKey::game_players(&id)
                && chat.unread_count_for_game(&id) > 0
                && !open.get_untracked()
            {
                stop();
                shown.set(Some(activity.preview.clone()));
                start(());
            }
        },
        false,
    );
    view! {
        // Mounted before the text arrives, so that it gets announced.
        <span class="sr-only" role="status">
            {move || shown.get()}
        </span>
        <Show when=move || shown.with(Option::is_some) && !open.get()>
            <button
                type="button"
                class="flex gap-2 items-center self-start py-1.5 pr-3 pl-1.5 rounded-full cursor-pointer pointer-events-auto max-w-[70%] glass type-small"
                on:click=move |_| {
                    shown.set(None);
                    open.set(true);
                }
            >
                {move || {
                    sender
                        .get()
                        .map(|(name, bot)| view! { <Avatar name bot class="size-7 shrink-0" /> })
                }}
                <span class="truncate">{move || shown.get()}</span>
            </button>
        </Show>
    }
}
