mod blocks_mutes;
mod chat;
mod games_query_builder;
mod transaction;

pub use blocks_mutes::{
    block_user,
    blocked_user_ids,
    is_tournament_chat_muted,
    is_user_blocked,
    muted_tournament_ids_for_user,
    set_tournament_chat_muted,
    unblock_user,
};
pub use chat::{
    chat_inbox_unread_states,
    get_dm_conversations_for_user,
    get_game_channels_for_user,
    get_latest_announcement,
    get_tournament_channels_for_user,
    get_tournament_thread_data,
    insert_chat_message,
    insert_chat_message_and_mark_sender_read,
    latest_message_id_for_target,
    load_chat_history,
    load_game_chat_route_data,
    mark_chat_read,
    resolve_chat_target,
    unread_chat_count_for_channel,
    DbChatTarget,
};
pub use games_query_builder::GameQueryBuilder;
pub use transaction::{run_read_only_repeatable_read, run_serializable};

pub(crate) fn stable_unique_uuids(ids: &[uuid::Uuid]) -> Vec<uuid::Uuid> {
    let mut ids = ids.to_vec();
    ids.sort_unstable();
    ids.dedup();
    ids
}
