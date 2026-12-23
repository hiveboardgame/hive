mod common;

use chrono::{Duration, Utc};
use common::fixtures::{create_game, create_user, new_bullet_game};
use db_lib::{game_command::real_time_flag_grace, get_conn};
use hive_lib::{Color, GameControl};

// A game past its deadline and its flag grace is lost on time and only waits for the sweeper,
// so neither "my games" nor "my turn" may offer it as playable.
#[tokio::test(flavor = "multi_thread")]
async fn games_past_their_deadline_are_not_listed_as_playable() {
    let db = common::db::test_db().await;
    let mut conn = get_conn(&db.pool).await.expect("test database connection");
    let white = create_user("deadline_white", false, &mut conn).await;
    let black = create_user("deadline_black", true, &mut conn).await;

    let live = create_game(new_bullet_game(white.id, black.id), &mut conn).await;
    let mut expired = new_bullet_game(white.id, black.id);
    expired.timeout_at = Some(Utc::now() - real_time_flag_grace() - Duration::seconds(1));
    let expired = create_game(expired, &mut conn).await;

    for games in [
        white
            .get_games_with_notifications(&mut conn)
            .await
            .expect("pending games load"),
        white
            .get_ongoing_games(&mut conn)
            .await
            .expect("ongoing games load"),
        black
            .get_ongoing_games(&mut conn)
            .await
            .expect("ongoing games load"),
    ] {
        let ids: Vec<_> = games.iter().map(|game| game.id).collect();
        assert_eq!(ids, vec![live.id], "only the live game is playable");
        assert!(!ids.contains(&expired.id));
    }
}

#[tokio::test(flavor = "multi_thread")]
async fn unanswered_offers_on_the_opponents_turn_are_urgent_for_the_person_asked() {
    let db = common::db::test_db().await;
    let mut conn = get_conn(&db.pool).await.expect("test database connection");

    for asked_color in [Color::White, Color::Black] {
        for asked_is_bot in [false, true] {
            let name = format!("{asked_color}_{asked_is_bot}");
            let asked = create_user(&format!("asked_{name}"), asked_is_bot, &mut conn).await;
            let opponent = create_user(&format!("opponent_{name}"), false, &mut conn).await;
            let (white, black) = match asked_color {
                Color::White => (asked.id, opponent.id),
                Color::Black => (opponent.id, asked.id),
            };
            let theirs = asked_color.opposite_color();

            let mut unanswered = Vec::new();
            for (controls, is_unanswered) in [
                (vec![], false),
                (vec![GameControl::DrawOffer(theirs)], true),
                (vec![GameControl::TakebackRequest(theirs)], true),
                (vec![GameControl::DrawOffer(asked_color)], false),
                (
                    vec![
                        GameControl::DrawOffer(theirs),
                        GameControl::DrawReject(asked_color),
                    ],
                    false,
                ),
            ] {
                let mut game = new_bullet_game(white, black);
                game.current_player_id = opponent.id;
                game.game_control_history = controls
                    .iter()
                    .map(|control| format!("2. {control};"))
                    .collect();
                let game = create_game(game, &mut conn).await;
                if is_unanswered && !asked_is_bot {
                    unanswered.push(game.id);
                }
            }
            unanswered.sort();

            let mut urgent: Vec<_> = asked
                .get_urgent_games(&mut conn)
                .await
                .expect("urgent games load")
                .iter()
                .map(|game| game.id)
                .collect();
            urgent.sort();
            assert_eq!(urgent, unanswered, "{name}");
            assert!(asked
                .get_games_with_notifications(&mut conn)
                .await
                .expect("games to move load")
                .is_empty());
        }
    }
}
