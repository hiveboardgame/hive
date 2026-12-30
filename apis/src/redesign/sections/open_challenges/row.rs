use super::challenge_entry::ChallengeEntry;
use crate::{
    common::{display_username, ChallengeViewerRole},
    i18n::*,
    redesign::parts::{
        challenge_row::ChallengeRow,
        game_meta_chips::GameMetaChips,
        player_label::OnlineDot,
    },
};
use hive_lib::GameType;
use leptos::prelude::*;
use shared_types::ChallengeId;
use std::str::FromStr;

#[component]
pub fn OpenChallengeRow(
    entry: ChallengeEntry,
    selected: RwSignal<Option<ChallengeId>>,
) -> impl IntoView {
    let i18n = use_i18n();
    let (player, rating) = entry.player();
    let name = display_username(i18n, player.deleted, &player.username);
    let (is_bot, online, role, count) = (player.bot, entry.online, entry.role, entry.group.count);
    let note = Signal::derive(move || {
        let mut notes = Vec::new();
        match role {
            ChallengeViewerRole::Opponent => {
                notes.push(t_string!(i18n, notifications.events.challenges).to_string());
            }
            ChallengeViewerRole::Challenger => {
                notes.push(t_string!(i18n, redesign.challenge.yours).to_string());
            }
            ChallengeViewerRole::Other | ChallengeViewerRole::Anonymous => {}
        }
        if is_bot {
            notes.push(t_string!(i18n, common.bot).to_string());
        }
        if count > 1 {
            notes.push(format!("×{count}"));
        }
        (!notes.is_empty()).then(|| notes.join(" · "))
    });
    let aria_label = format!("{name} {rating}");
    let challenge = entry.group.challenge;
    let game_type = GameType::from_str(&challenge.game_type).unwrap_or_default();
    let id = challenge.challenge_id.clone();
    view! {
        <ChallengeRow
            name
            rating
            bot=is_bot
            aria_label
            note
            own=role == ChallengeViewerRole::Challenger
            marker=move || {
                online
                    .then(|| {
                        view! {
                            <OnlineDot label=move || {
                                t_string!(i18n, tournaments.view.arena.online)
                            } />
                        }
                    })
            }
            on_press=move |()| selected.set(Some(id.clone()))
        >
            <GameMetaChips
                game_type
                rated=challenge.rated
                speed=challenge.speed
                clock=challenge.time_control()
                explain=true
            />
        </ChallengeRow>
    }
}
