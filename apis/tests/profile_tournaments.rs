#![cfg(feature = "ssr")]

mod common;

use apis::responses::{
    ProfileTournamentResult,
    ProfileTournamentsPage,
    ProfileTournamentsSection,
    TournamentAbstractResponse,
    TournamentAccessState,
    TOURNAMENT_BROWSE_PAGE_SIZE,
};
use chrono::{DateTime, Duration, TimeZone, Utc};
use db_lib::{
    get_conn,
    models::{
        NewTournament,
        NewUser,
        Tournament,
        TournamentInvitation,
        TournamentOrganizer,
        TournamentUser,
        User,
    },
    schema::{tournament_final_outcomes, tournaments, tournaments_organizers, tournaments_users},
    DbConn,
};
use diesel::ExpressionMethods;
use diesel_async::RunQueryDsl;
use shared_types::{
    tournament::{
        round_robin::Config as RoundRobinConfig,
        standings::{Group, Placement, Row, Snapshot, Value},
        BotAdmission,
        Config,
        FormatConfig,
    },
    Clock,
    RealtimeClock,
    TournamentDetails,
};
use std::num::NonZeroU32;
use uuid::Uuid;

fn instant() -> DateTime<Utc> {
    Utc.with_ymd_and_hms(2099, 5, 10, 12, 0, 0)
        .single()
        .unwrap()
}

fn configuration() -> Config {
    Config {
        bot_admission: BotAdmission::HumansOnly,
        format: FormatConfig::RoundRobin(RoundRobinConfig::standard(
            NonZeroU32::new(1).unwrap(),
            Clock::Realtime(RealtimeClock {
                base_seconds: NonZeroU32::new(60).unwrap(),
                increment_seconds: 0,
            }),
        )),
    }
}

async fn insert_tournament(
    name: &str,
    started_at: Option<DateTime<Utc>>,
    finished_at: Option<DateTime<Utc>>,
    conn: &mut DbConn<'_>,
) -> Tournament {
    let mut new = NewTournament::new(TournamentDetails {
        name: name.to_owned(),
        description: None,
        seats: Some(16),
        min_seats: 2,
        invite_only: false,
        band_lower: None,
        band_upper: None,
        starts_at: None,
        configuration: configuration(),
    })
    .expect("validate profile tournament fixture");
    new.created_at = instant();
    new.started_at = match finished_at {
        Some(finished_at) => Some(finished_at - Duration::hours(1)),
        None => started_at,
    };
    new.finished_at = finished_at;
    diesel::insert_into(tournaments::table)
        .values(new)
        .get_result(conn)
        .await
        .expect("insert profile tournament fixture")
}

async fn create_user(name: &str, conn: &mut DbConn<'_>) -> User {
    User::create(
        NewUser::new(name, "password", &format!("{name}@example.test")).unwrap(),
        conn,
    )
    .await
    .unwrap()
}

async fn enter(tournament: &Tournament, user_id: Uuid, withdrawn: bool, conn: &mut DbConn<'_>) {
    let mut entrant = TournamentUser::accepted_at(tournament.id, user_id, instant());
    entrant.withdrawn_at = withdrawn.then(instant);
    diesel::insert_into(tournaments_users::table)
        .values(entrant)
        .execute(conn)
        .await
        .unwrap();
}

async fn organize(tournament: &Tournament, user_id: Uuid, conn: &mut DbConn<'_>) {
    diesel::insert_into(tournaments_organizers::table)
        .values(TournamentOrganizer::new(tournament.id, user_id))
        .execute(conn)
        .await
        .unwrap();
}

fn standings_row(user_id: Uuid) -> Row {
    Row {
        user_id,
        primary_score: Value::Integer(0),
        games_played: 0,
        matches_played: None,
        wins: 0,
        draws: 0,
        losses: 0,
        counts: Vec::new(),
        values: Vec::new(),
    }
}

async fn record_outcome(tournament: &Tournament, groups: &[Vec<Uuid>], conn: &mut DbConn<'_>) {
    let tiers = groups
        .iter()
        .enumerate()
        .map(|(index, members)| {
            (
                Placement::CompetitionRank(index as u32 + 1),
                members.clone(),
            )
        })
        .collect::<Vec<_>>();
    record_placements(tournament, tiers, conn).await;
}

async fn record_placements(
    tournament: &Tournament,
    tiers: Vec<(Placement, Vec<Uuid>)>,
    conn: &mut DbConn<'_>,
) {
    let snapshot = Snapshot {
        groups: tiers
            .into_iter()
            .map(|(placement, members)| Group {
                placement,
                rows: members.into_iter().map(standings_row).collect(),
                separated_by: None,
            })
            .collect(),
    };
    diesel::insert_into(tournament_final_outcomes::table)
        .values((
            tournament_final_outcomes::tournament_id.eq(tournament.id),
            tournament_final_outcomes::standings.eq(serde_json::to_value(&snapshot).unwrap()),
            tournament_final_outcomes::finish_reason.eq("completed"),
        ))
        .execute(conn)
        .await
        .unwrap();
}

#[tokio::test(flavor = "multi_thread")]
async fn profile_page_groups_roles_results_and_owner_only_invitations() {
    let db = common::db::test_db().await;
    let mut conn = get_conn(&db.pool).await.unwrap();
    let alice = create_user("profile_alice", &mut conn).await.id;
    let bob = create_user("profile_bob", &mut conn).await.id;
    let carol = create_user("profile_carol", &mut conn).await.id;

    let upcoming = insert_tournament("Upcoming entrant", None, None, &mut conn).await;
    enter(&upcoming, alice, false, &mut conn).await;
    let running_organized =
        insert_tournament("Running organized", Some(instant()), None, &mut conn).await;
    organize(&running_organized, alice, &mut conn).await;
    let running_both = insert_tournament(
        "Running both",
        Some(instant() + Duration::hours(1)),
        None,
        &mut conn,
    )
    .await;
    enter(&running_both, alice, false, &mut conn).await;
    organize(&running_both, alice, &mut conn).await;

    let ranked = insert_tournament(
        "Finished ranked",
        Some(instant()),
        Some(instant()),
        &mut conn,
    )
    .await;
    for user in [alice, bob, carol] {
        enter(&ranked, user, false, &mut conn).await;
    }
    record_outcome(&ranked, &[vec![bob], vec![alice], vec![carol]], &mut conn).await;
    let withdrawn = insert_tournament(
        "Finished withdrawn",
        Some(instant()),
        Some(instant() - Duration::days(1)),
        &mut conn,
    )
    .await;
    enter(&withdrawn, alice, true, &mut conn).await;
    enter(&withdrawn, bob, false, &mut conn).await;
    record_outcome(&withdrawn, &[vec![bob], vec![alice]], &mut conn).await;
    let organized = insert_tournament(
        "Finished organized",
        Some(instant()),
        Some(instant() - Duration::days(2)),
        &mut conn,
    )
    .await;
    organize(&organized, alice, &mut conn).await;
    enter(&organized, bob, false, &mut conn).await;
    record_outcome(&organized, &[vec![bob]], &mut conn).await;
    let unrecorded = insert_tournament(
        "Finished without outcome",
        Some(instant()),
        Some(instant() - Duration::days(3)),
        &mut conn,
    )
    .await;
    enter(&unrecorded, alice, false, &mut conn).await;

    let unrelated = insert_tournament("Unrelated", None, None, &mut conn).await;
    enter(&unrelated, bob, false, &mut conn).await;
    let invitation = insert_tournament("Invitation pending", None, None, &mut conn).await;
    TournamentInvitation::new(invitation.id, alice)
        .insert(&mut conn)
        .await
        .unwrap();

    let active = ProfileTournamentsPage::load(
        alice,
        Some(bob),
        ProfileTournamentsSection::Active,
        1,
        &mut conn,
    )
    .await
    .unwrap();
    let finished = ProfileTournamentsPage::load(
        alice,
        Some(bob),
        ProfileTournamentsSection::Finished,
        1,
        &mut conn,
    )
    .await
    .unwrap();
    assert_eq!(
        active
            .cards
            .iter()
            .map(|entry| entry.card.name.as_str())
            .collect::<Vec<_>>(),
        ["Running both", "Running organized", "Upcoming entrant"]
    );
    assert!(active.cards[0].role.playing && active.cards[0].role.organizing);
    assert!(!active.cards[1].role.playing && active.cards[1].role.organizing);
    assert!(active.cards[2].role.playing && !active.cards[2].role.organizing);
    assert!(active.cards.iter().all(|entry| entry.result.is_none()));
    assert_eq!((active.active_total, active.finished_total), (3, 4));
    assert_eq!(
        active.cards[2].card.summary.access,
        Some(TournamentAccessState::Open)
    );
    assert_eq!(
        finished
            .cards
            .iter()
            .map(|entry| entry.card.name.as_str())
            .collect::<Vec<_>>(),
        [
            "Finished ranked",
            "Finished withdrawn",
            "Finished organized",
            "Finished without outcome",
        ]
    );
    assert_eq!(
        finished.cards[0].result,
        Some(ProfileTournamentResult::Ranked { rank: 2, total: 3 })
    );
    assert_eq!(
        finished.cards[1].result,
        Some(ProfileTournamentResult::Withdrawn)
    );
    assert_eq!(finished.cards[2].result, None);
    assert!(finished.cards[2].role.organizing && !finished.cards[2].role.playing);
    assert_eq!(finished.cards[3].result, None);
    assert_eq!((finished.active_total, finished.finished_total), (3, 4));
    assert_eq!(finished.page, 1);
    assert_eq!(active.invitations, None);
    assert_eq!(finished.invitations, None);

    let own_page = ProfileTournamentsPage::load(
        alice,
        Some(alice),
        ProfileTournamentsSection::Active,
        1,
        &mut conn,
    )
    .await
    .unwrap();
    assert_eq!(
        own_page.invitations,
        Some(vec![String::from("Invitation pending")])
    );
    assert_eq!(
        own_page.cards[2].card.summary.access,
        Some(TournamentAccessState::Joined)
    );
    let own_finished = ProfileTournamentsPage::load(
        alice,
        Some(alice),
        ProfileTournamentsSection::Finished,
        1,
        &mut conn,
    )
    .await
    .unwrap();
    assert_eq!(
        own_finished.invitations,
        Some(vec![String::from("Invitation pending")])
    );

    let guest_page =
        ProfileTournamentsPage::load(alice, None, ProfileTournamentsSection::Active, 1, &mut conn)
            .await
            .unwrap();
    assert_eq!(guest_page.invitations, None);
    assert_eq!(guest_page.cards.len(), 3);
}

#[tokio::test(flavor = "multi_thread")]
async fn finished_section_pages_and_clamps_while_active_section_ignores_page() {
    let db = common::db::test_db().await;
    let mut conn = get_conn(&db.pool).await.unwrap();
    let alice = create_user("profile_paging", &mut conn).await.id;
    let active = insert_tournament("Still running", Some(instant()), None, &mut conn).await;
    enter(&active, alice, false, &mut conn).await;
    for index in 0..=TOURNAMENT_BROWSE_PAGE_SIZE {
        let tournament = insert_tournament(
            &format!("Finished {index}"),
            Some(instant()),
            Some(instant() - Duration::minutes(index as i64)),
            &mut conn,
        )
        .await;
        enter(&tournament, alice, false, &mut conn).await;
    }

    let first = ProfileTournamentsPage::load(
        alice,
        None,
        ProfileTournamentsSection::Finished,
        1,
        &mut conn,
    )
    .await
    .unwrap();
    assert_eq!(first.cards.len(), TOURNAMENT_BROWSE_PAGE_SIZE);
    assert_eq!(first.cards[0].card.name, "Finished 0");
    assert_eq!(
        first.finished_total as usize,
        TOURNAMENT_BROWSE_PAGE_SIZE + 1
    );
    assert_eq!(first.active_total, 1);

    let clamped = ProfileTournamentsPage::load(
        alice,
        None,
        ProfileTournamentsSection::Finished,
        99,
        &mut conn,
    )
    .await
    .unwrap();
    assert_eq!(clamped.page, 2);
    assert_eq!(clamped.cards.len(), 1);
    assert_eq!(
        clamped.cards[0].card.name,
        format!("Finished {TOURNAMENT_BROWSE_PAGE_SIZE}")
    );
    assert_eq!(clamped.active_total, 1);

    let active = ProfileTournamentsPage::load(
        alice,
        None,
        ProfileTournamentsSection::Active,
        99,
        &mut conn,
    )
    .await
    .unwrap();
    assert_eq!(active.page, 1);
    assert_eq!(active.cards.len(), 1);
    assert_eq!(active.cards[0].card.name, "Still running");
    assert_eq!(
        active.finished_total as usize,
        TOURNAMENT_BROWSE_PAGE_SIZE + 1
    );
}

#[tokio::test(flavor = "multi_thread")]
async fn profile_page_reflects_running_withdrawal_and_elimination_field_size() {
    let db = common::db::test_db().await;
    let mut conn = get_conn(&db.pool).await.unwrap();
    let alice = create_user("withdraw_alice", &mut conn).await.id;
    let bob = create_user("withdraw_bob", &mut conn).await.id;
    let carol = create_user("withdraw_carol", &mut conn).await.id;
    let dave = create_user("withdraw_dave", &mut conn).await.id;

    let running = insert_tournament("Running withdrawn", Some(instant()), None, &mut conn).await;
    enter(&running, alice, true, &mut conn).await;
    organize(&running, alice, &mut conn).await;

    let bracket = insert_tournament(
        "Finished bracket",
        Some(instant()),
        Some(instant()),
        &mut conn,
    )
    .await;
    enter(&bracket, alice, false, &mut conn).await;
    enter(&bracket, bob, false, &mut conn).await;
    enter(&bracket, carol, true, &mut conn).await;
    enter(&bracket, dave, true, &mut conn).await;
    record_placements(
        &bracket,
        vec![
            (Placement::EliminationTier(1), vec![bob]),
            (Placement::EliminationTier(2), vec![dave]),
            (Placement::EliminationTier(3), vec![alice, carol]),
        ],
        &mut conn,
    )
    .await;

    let active =
        ProfileTournamentsPage::load(alice, None, ProfileTournamentsSection::Active, 1, &mut conn)
            .await
            .unwrap();
    let role = active.cards[0].role;
    assert!(role.withdrawn && role.organizing && !role.playing);
    let finished = ProfileTournamentsPage::load(
        alice,
        None,
        ProfileTournamentsSection::Finished,
        1,
        &mut conn,
    )
    .await
    .unwrap();
    assert_eq!(
        finished.cards[0].result,
        Some(ProfileTournamentResult::Ranked { rank: 3, total: 4 })
    );

    let own_active = ProfileTournamentsPage::load(
        alice,
        Some(alice),
        ProfileTournamentsSection::Active,
        1,
        &mut conn,
    )
    .await
    .unwrap();
    assert_eq!(own_active.cards[0].card.summary.access, None);
    let own_finished = ProfileTournamentsPage::load(
        alice,
        Some(alice),
        ProfileTournamentsSection::Finished,
        1,
        &mut conn,
    )
    .await
    .unwrap();
    assert_eq!(
        own_finished.cards[0].card.summary.access,
        Some(TournamentAccessState::Joined)
    );

    let withdrawn_visitor = ProfileTournamentsPage::load(
        alice,
        Some(carol),
        ProfileTournamentsSection::Finished,
        1,
        &mut conn,
    )
    .await
    .unwrap();
    assert_eq!(withdrawn_visitor.cards[0].card.summary.access, None);

    let abstracts =
        TournamentAbstractResponse::from_models(&[running, bracket], Some(alice), &mut conn)
            .await
            .unwrap();
    assert_eq!(
        abstracts
            .iter()
            .map(|tournament| tournament.joined)
            .collect::<Vec<_>>(),
        [false, true]
    );
}
