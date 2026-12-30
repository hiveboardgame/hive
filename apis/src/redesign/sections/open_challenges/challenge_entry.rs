use crate::{
    common::{
        challenge_displayed_player,
        challenge_is_viewable,
        challenge_viewer_role,
        ChallengeViewerRole,
        UserStatus,
    },
    components::organisms::challenges::GroupedChallenge,
    providers::{challenges::ChallengeState, online_users::OnlineUsersState},
    responses::UserResponse,
};
use shared_types::ChallengeId;
use std::cmp::Reverse;
use uuid::Uuid;

/// One row of the list: identical challenges of a player, as this viewer sees them.
#[derive(Clone)]
pub struct ChallengeEntry {
    pub group: GroupedChallenge,
    pub role: ChallengeViewerRole,
    pub online: bool,
}

impl PartialEq for ChallengeEntry {
    fn eq(&self, other: &Self) -> bool {
        self.key() == other.key()
    }
}

impl ChallengeEntry {
    pub fn key(&self) -> (String, u8, bool) {
        (self.group.reactive_key(), self.rank(), self.online)
    }

    pub fn contains(&self, id: &ChallengeId) -> bool {
        self.group.challenge_ids.contains(id)
    }

    pub fn player(&self) -> (&UserResponse, u64) {
        challenge_displayed_player(&self.group.challenge, self.role)
    }

    pub fn rank_value(&self) -> u8 {
        self.rank()
    }

    fn rank(&self) -> u8 {
        match self.role {
            ChallengeViewerRole::Opponent => 0,
            ChallengeViewerRole::Challenger => 1,
            ChallengeViewerRole::Other => 2,
            ChallengeViewerRole::Anonymous => 3,
        }
    }
}

pub fn challenge_entries(
    challenges: &ChallengeState,
    online_users: &OnlineUsersState,
    viewer: Option<Uuid>,
) -> Vec<ChallengeEntry> {
    let visible = challenges
        .challenges
        .values()
        .filter(|challenge| {
            let role = challenge_viewer_role(challenge, viewer);
            challenge_is_viewable(challenge, role)
                && (role.is_participant() || challenge.opponent.is_none())
        })
        .cloned()
        .collect();
    let mut entries: Vec<ChallengeEntry> = GroupedChallenge::group_challenges(visible)
        .into_iter()
        .map(|group| {
            let role = challenge_viewer_role(&group.challenge, viewer);
            let (player, _) = challenge_displayed_player(&group.challenge, role);
            let online = matches!(
                online_users.username_status.get(&player.username),
                Some(UserStatus::Online)
            );
            ChallengeEntry {
                group,
                role,
                online,
            }
        })
        .collect();
    entries.sort_by_cached_key(|entry| {
        let challenge = &entry.group.challenge;
        let (player, rating) = entry.player();
        (
            entry.rank(),
            player.bot,
            challenge.time_base.unwrap_or(i32::MAX),
            challenge.time_increment.unwrap_or(i32::MAX),
            !entry.online,
            Reverse(rating),
            challenge.challenge_id.0.clone(),
        )
    });
    entries
}
