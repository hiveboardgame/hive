use super::TournamentCardResponse;
use serde::{Deserialize, Serialize};

#[derive(Clone, Copy, Serialize, Deserialize, Debug, Eq, PartialEq)]
pub struct ProfileTournamentRole {
    pub playing: bool,
    pub withdrawn: bool,
    pub organizing: bool,
}

impl ProfileTournamentRole {
    pub fn participated(&self) -> bool {
        self.playing || self.withdrawn
    }
}

#[derive(Clone, Copy, Serialize, Deserialize, Debug, Eq, PartialEq)]
pub enum ProfileTournamentResult {
    Ranked { rank: u32, total: u32 },
    Withdrawn,
}

#[derive(Clone, Serialize, Deserialize, Debug, PartialEq)]
pub struct ProfileTournamentCard {
    pub card: TournamentCardResponse,
    pub role: ProfileTournamentRole,
    pub result: Option<ProfileTournamentResult>,
}

#[derive(Clone, Copy, Serialize, Deserialize, Debug, Eq, PartialEq)]
pub enum ProfileTournamentsSection {
    Active,
    Finished,
}

#[derive(Clone, Serialize, Deserialize, Debug, PartialEq)]
pub struct ProfileTournamentsPage {
    pub section: ProfileTournamentsSection,
    pub cards: Vec<ProfileTournamentCard>,
    pub active_total: u32,
    pub finished_total: u32,
    pub page: usize,
    pub invitations: Option<Vec<String>>,
}

cfg_if::cfg_if! { if #[cfg(feature = "ssr")] {
use super::{
    tournament::{tournament_list_query, tournament_relations, TournamentRelations},
    TournamentCategory,
    TournamentTimeFilter,
    TOURNAMENT_BROWSE_PAGE_SIZE,
};
use crate::common::display_standing_rows;
use anyhow::Result;
use db_lib::{
    models::{Tournament, TournamentFinalOutcome},
    schema::{tournaments, tournaments_organizers, tournaments_users},
    DbConn,
};
use diesel::{
    dsl::exists,
    BoolExpressionMethods,
    ExpressionMethods,
    PgSortExpressionMethods,
    QueryDsl,
};
use diesel_async::RunQueryDsl;
use shared_types::tournament::standings::Placement;
use std::collections::{HashMap, HashSet};
use uuid::Uuid;

fn member_tournaments(user_id: Uuid) -> tournaments::BoxedQuery<'static, diesel::pg::Pg> {
    tournaments::table
        .filter(
            exists(
                tournaments_users::table
                    .filter(tournaments_users::user_id.eq(user_id))
                    .filter(tournaments_users::tournament_id.eq(tournaments::id)),
            )
            .or(exists(
                tournaments_organizers::table
                    .filter(tournaments_organizers::organizer_id.eq(user_id))
                    .filter(tournaments_organizers::tournament_id.eq(tournaments::id)),
            )),
        )
        .into_boxed()
}

async fn withdrawn_by_tournament(
    tournament_ids: &[Uuid],
    conn: &mut DbConn<'_>,
) -> Result<HashMap<Uuid, HashSet<Uuid>>> {
    let mut withdrawn: HashMap<Uuid, HashSet<Uuid>> = HashMap::new();
    for (tournament_id, user_id) in tournaments_users::table
        .filter(tournaments_users::tournament_id.eq_any(tournament_ids))
        .filter(tournaments_users::withdrawn_at.is_not_null())
        .select((tournaments_users::tournament_id, tournaments_users::user_id))
        .load::<(Uuid, Uuid)>(conn)
        .await?
    {
        withdrawn.entry(tournament_id).or_default().insert(user_id);
    }
    Ok(withdrawn)
}

fn profile_result(
    outcome: &TournamentFinalOutcome,
    withdrawn: &HashSet<Uuid>,
    user_id: Uuid,
) -> Option<ProfileTournamentResult> {
    let rows = display_standing_rows(&outcome.standings, withdrawn);
    let standing = rows.iter().find(|row| row.row.user_id == user_id)?;
    if standing.withdrawn {
        return Some(ProfileTournamentResult::Withdrawn);
    }
    let is_elimination = outcome
        .standings
        .groups
        .iter()
        .any(|group| matches!(group.placement, Placement::EliminationTier(_)));
    let counted = if is_elimination {
        rows.len()
    } else {
        rows.iter().filter(|row| !row.withdrawn).count()
    };
    let total = u32::try_from(counted).ok()?;
    standing
        .rank
        .map(|rank| ProfileTournamentResult::Ranked { rank, total })
}

impl ProfileTournamentsPage {
    pub async fn load(
        user_id: Uuid,
        viewer_id: Option<Uuid>,
        section: ProfileTournamentsSection,
        requested_page: usize,
        conn: &mut DbConn<'_>,
    ) -> Result<Self> {
        let active = || member_tournaments(user_id).filter(tournaments::finished_at.is_null());
        let finished = || {
            member_tournaments(user_id).filter(tournaments::finished_at.is_not_null())
        };
        let total = |count: i64| u32::try_from(count);
        let (models, active_total, finished_total, page) = match section {
            ProfileTournamentsSection::Active => {
                let models = active()
                    .order((
                        tournaments::started_at.desc().nulls_last(),
                        tournaments::starts_at.asc().nulls_last(),
                        tournaments::created_at.desc(),
                        tournaments::id.asc(),
                    ))
                    .load::<Tournament>(conn)
                    .await?;
                let finished_total = total(finished().count().get_result(conn).await?)?;
                let active_total = u32::try_from(models.len())?;
                (models, active_total, finished_total, 1)
            }
            ProfileTournamentsSection::Finished => {
                let active_total = total(active().count().get_result(conn).await?)?;
                let finished_total = total(finished().count().get_result(conn).await?)?;
                let total_pages =
                    (finished_total as usize).max(1).div_ceil(TOURNAMENT_BROWSE_PAGE_SIZE);
                let page = requested_page.max(1).min(total_pages);
                let models = finished()
                    .order((
                        tournaments::finished_at.desc(),
                        tournaments::created_at.desc(),
                        tournaments::id.asc(),
                    ))
                    .limit(i64::try_from(TOURNAMENT_BROWSE_PAGE_SIZE)?)
                    .offset(i64::try_from((page - 1) * TOURNAMENT_BROWSE_PAGE_SIZE)?)
                    .load::<Tournament>(conn)
                    .await?;
                (models, active_total, finished_total, page)
            }
        };

        let model_ids = models.iter().map(|tournament| tournament.id).collect::<Vec<_>>();
        let cards = TournamentCardResponse::from_models(&models, viewer_id, conn).await?;
        let TournamentRelations {
            joined_tournaments,
            organized_tournaments,
            ..
        } = tournament_relations(&model_ids, Some(user_id), conn).await?;
        let outcomes = match section {
            ProfileTournamentsSection::Active => HashMap::new(),
            ProfileTournamentsSection::Finished => {
                TournamentFinalOutcome::load_many(&model_ids, conn)
                    .await?
                    .into_iter()
                    .map(|outcome| (outcome.tournament_id, outcome))
                    .collect::<HashMap<_, _>>()
            }
        };
        let withdrawn = withdrawn_by_tournament(&model_ids, conn).await?;
        let nobody_withdrawn = HashSet::new();

        let cards = models
            .iter()
            .zip(cards)
            .map(|(tournament, card)| {
                let withdrawn_here = withdrawn.get(&tournament.id).unwrap_or(&nobody_withdrawn);
                let withdrew = withdrawn_here.contains(&user_id);
                let role = ProfileTournamentRole {
                    playing: joined_tournaments.contains(&tournament.id),
                    withdrawn: withdrew,
                    organizing: organized_tournaments.contains(&tournament.id),
                };
                let result = role
                    .participated()
                    .then(|| outcomes.get(&tournament.id))
                    .flatten()
                    .and_then(|outcome| profile_result(outcome, withdrawn_here, user_id));
                ProfileTournamentCard { card, role, result }
            })
            .collect::<Vec<_>>();

        let invitations = match viewer_id {
            Some(viewer_id) if viewer_id == user_id => Some(
                tournament_list_query(
                    TournamentCategory::Invitations,
                    Some(viewer_id),
                    None,
                    None,
                    TournamentTimeFilter::Both,
                )
                .order(tournaments::created_at.desc())
                .select(tournaments::name)
                .load::<String>(conn)
                .await?,
            ),
            _ => None,
        };

        Ok(Self {
            section,
            cards,
            active_total,
            finished_total,
            page,
            invitations,
        })
    }
}

}}
