use super::{
    routes::{MessagesDmThread, MessagesGameThread, MessagesTournamentThread},
    thread::{MessagesGlobalThread, MessagesIndex},
};
use crate::redesign::pages::messages::Messages;
use leptos::prelude::*;
use shared_types::GameThread;

#[derive(Clone, Copy)]
pub(crate) enum MessagesPage {
    Layout,
    Index,
    Global,
    Direct,
    Tournament,
    Game(GameThread),
}

pub(in crate::pages) fn render_messages(page: MessagesPage) -> AnyView {
    match page {
        MessagesPage::Layout => view! { <Messages /> }.into_any(),
        MessagesPage::Index => view! { <MessagesIndex /> }.into_any(),
        MessagesPage::Global => view! { <MessagesGlobalThread /> }.into_any(),
        MessagesPage::Direct => view! { <MessagesDmThread /> }.into_any(),
        MessagesPage::Tournament => view! { <MessagesTournamentThread /> }.into_any(),
        MessagesPage::Game(thread) => view! { <MessagesGameThread thread /> }.into_any(),
    }
}
