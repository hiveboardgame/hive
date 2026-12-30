use crate::{
    common::display_username,
    i18n::*,
    providers::{chat::Chat, messages_catalog::MessagesCatalog},
    redesign::parts::conversation_card::ConversationCard,
};
use leptos::prelude::*;
use shared_types::{ConversationKey, GameThread};

// The official account announcements are posted as.
const ANNOUNCER: &str = "HiveGame.com";

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum ConversationKind {
    Direct,
    Game,
    Tournament,
    Announcement,
}

impl ConversationKind {
    pub const ALL: [Self; 4] = [
        Self::Direct,
        Self::Game,
        Self::Tournament,
        Self::Announcement,
    ];
}

#[derive(Clone, PartialEq)]
pub struct Conversation {
    pub kind: ConversationKind,
    pub key: ConversationKey,
    pub name: String,
    pub peer_deleted: bool,
    pub finished: bool,
    pub href: String,
    pub preview: String,
    pub last_message_id: i64,
}

impl Conversation {
    pub fn matches_path(&self, path: &str) -> bool {
        let path = path.trim_end_matches('/');
        if path == self.href {
            return true;
        }
        match &self.key {
            ConversationKey::Game { game_id, .. } if self.finished => {
                path == format!(
                    "/message/game/{}/{}",
                    game_id.0,
                    GameThread::Spectators.slug()
                )
            }
            _ => false,
        }
    }
}

/// Every conversation the catalog knows about, newest first.
pub(crate) fn use_conversations(catalog: MessagesCatalog) -> Memo<Vec<Conversation>> {
    let snapshot = catalog.snapshot();
    Memo::new(move |_| {
        let Some(data) = snapshot.get() else {
            return Vec::new();
        };
        let dms = data.dms.iter().map(|dm| Conversation {
            kind: ConversationKind::Direct,
            key: ConversationKey::direct(dm.other_user_id),
            name: dm.username.clone(),
            peer_deleted: dm.peer_deleted,
            finished: false,
            href: format!("/message/dm/{}", dm.username),
            preview: dm.preview.clone(),
            last_message_id: dm.last_message_id,
        });
        let games = data.games.iter().map(|game| Conversation {
            kind: ConversationKind::Game,
            key: ConversationKey::game_players(&game.game_id),
            name: game.label.clone(),
            peer_deleted: false,
            finished: game.finished,
            href: format!(
                "/message/game/{}/{}",
                game.game_id.0,
                GameThread::Players.slug()
            ),
            preview: game.preview.clone(),
            last_message_id: game.last_message_id,
        });
        let tournaments = data.tournaments.iter().map(|tournament| Conversation {
            kind: ConversationKind::Tournament,
            key: ConversationKey::tournament(&tournament.tournament_id),
            name: tournament.name.clone(),
            peer_deleted: false,
            finished: false,
            href: format!("/message/tournament/{}", tournament.tournament_id.0),
            preview: tournament.preview.clone(),
            last_message_id: tournament.last_message_id,
        });
        // Listed even while empty: it is the only way into the announcements.
        let announcement = std::iter::once(Conversation {
            kind: ConversationKind::Announcement,
            key: ConversationKey::Global,
            name: ANNOUNCER.to_string(),
            peer_deleted: false,
            finished: false,
            href: "/message/global".to_string(),
            preview: data
                .announcement
                .as_ref()
                .map(|a| a.preview.clone())
                .unwrap_or_default(),
            last_message_id: data.announcement.as_ref().map_or(0, |a| a.last_message_id),
        });
        let mut all: Vec<_> = dms
            .chain(games)
            .chain(tournaments)
            .chain(announcement)
            .collect();
        all.sort_by_key(|c| std::cmp::Reverse(c.last_message_id));
        all
    })
}

pub fn unread_count(chat: Chat, key: &ConversationKey) -> Signal<i64> {
    if !key.tracks_read_receipts() {
        return Signal::stored(0);
    }
    let unread = chat.unread(key);
    Signal::derive(move || unread.get().count)
}

#[component]
pub fn ConversationRow(
    conversation: Conversation,
    #[prop(into, optional)] current: Signal<bool>,
    #[prop(into, optional)] on_press: Option<Callback<()>>,
    #[prop(optional)] bare: bool,
) -> impl IntoView {
    let i18n = use_i18n();
    let chat = expect_context::<Chat>();
    let unread = unread_count(chat, &conversation.key);
    let kind = conversation.kind;
    let peer_deleted = conversation.peer_deleted;
    let name = StoredValue::new(conversation.name);
    let preview = StoredValue::new(conversation.preview);
    let preview_text = Signal::derive(move || {
        let preview = preview.get_value();
        if preview.is_empty() && kind == ConversationKind::Announcement {
            t_string!(i18n, messages.sections.recent_announcements).to_string()
        } else {
            preview
        }
    });
    let display_name =
        Signal::derive(move || name.with_value(|name| display_username(i18n, peer_deleted, name)));
    let kind_label = Signal::derive(move || {
        match kind {
            ConversationKind::Direct => t_string!(i18n, redesign.messages.kind_dm),
            ConversationKind::Game => t_string!(i18n, redesign.messages.kind_game),
            ConversationKind::Tournament => t_string!(i18n, redesign.messages.kind_tournament),
            ConversationKind::Announcement => t_string!(i18n, redesign.messages.kind_announcement),
        }
        .to_string()
    });
    let unread_label = Signal::derive(move || {
        t_string!(
            i18n,
            messages.chat.unread_badge,
            count = unread.get(),
            conversation = display_name.get()
        )
        .to_string()
    });
    view! {
        <ConversationCard
            href=conversation.href
            name=display_name
            kind=kind_label
            preview=preview_text
            unread
            unread_label
            current
            bare
            on_press=Callback::new(move |()| {
                if let Some(on_press) = on_press {
                    on_press.run(());
                }
            })
        />
    }
}
