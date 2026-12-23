use super::{
    snapshot::{retain_snapshot_hash_map, snapshot_keeps},
    AuthContext,
};
use crate::responses::{AccountResponse, GameResponse};
use chrono::{DateTime, Utc};
use hive_lib::{Color, GameControl, GameStatus};
use leptos::prelude::*;
use shared_types::{tournament::Format, GameId, TimeMode};
use std::collections::{HashMap, HashSet};
use uuid::Uuid;

#[derive(Clone, Debug, Copy)]
pub struct GamesSignal {
    pub own: RwSignal<OwnGames>,
    pub live: RwSignal<LiveGames>,
    user: Signal<Option<AccountResponse>>,
    /// Own/urgent game IDs touched since `begin_resync`, preserved when
    /// `urgent_snapshot_apply` merges the lobby snapshot.
    own_resync_dirty: StoredValue<HashSet<GameId>>,
}

impl GamesSignal {
    pub fn new(user: Signal<Option<AccountResponse>>) -> Self {
        Self {
            own: RwSignal::new(OwnGames::new()),
            live: RwSignal::new(LiveGames::new()),
            user,
            own_resync_dirty: StoredValue::new(HashSet::new()),
        }
    }

    pub fn begin_resync(&self) {
        self.own_resync_dirty.update_value(|d| d.clear());
    }

    pub fn visit(&self, game_id: &GameId) {
        self.own.maybe_update(|own| own.move_to_back(game_id));
    }

    pub fn own_games_add(&mut self, game: GameResponse) {
        self.own_games_insert(game, true, false);
    }

    fn own_games_insert(&mut self, game: GameResponse, mark_dirty: bool, force_next: bool) {
        if mark_dirty {
            self.own_resync_dirty.update_value(|d| {
                d.insert(game.game_id.clone());
            });
        }
        let user_id = self
            .user
            .with_untracked(|user| user.as_ref().map(|user| user.id));
        let next_required =
            force_next || user_id.is_some_and(|user_id| awaits_user(&game, user_id));
        let only_needs_answer = user_id != Some(game.current_player_id);
        self.own.update(|own| {
            let (games, queue) = own.games_and_queue_mut(game.time_mode);
            let unchanged = games
                .get(&game.game_id)
                .is_some_and(|present| present.updated_at == game.updated_at);
            if unchanged {
                return;
            }
            queue.retain(|gp| gp.game_id != game.game_id);
            if next_required && !game.finished {
                queue.push(GamePriority {
                    only_needs_answer,
                    queue_time: queue_time(&game),
                    skipped: 0,
                    game_id: game.game_id.clone(),
                });
            }
            games.insert(game.game_id.clone(), game);
        });
    }

    pub fn own_games_remove(&mut self, game_id: &GameId) {
        self.own_resync_dirty.update_value(|d| {
            d.insert(game_id.clone());
        });
        self.own.update(|s| {
            s.realtime.remove(game_id);
            s.next_realtime.retain(|gp| gp.game_id != *game_id);
            s.correspondence.remove(game_id);
            s.next_correspondence.retain(|gp| gp.game_id != *game_id);
            s.untimed.remove(game_id);
            s.next_untimed.retain(|gp| gp.game_id != *game_id);
        });
    }

    fn should_show_on_live_tv(&self, game: &GameResponse) -> bool {
        let viewer = self.user.with_untracked(|a| a.as_ref().map(|u| u.id));
        tv_visible_to(
            game.finished,
            game.white_player.uid,
            game.black_player.uid,
            viewer,
        )
    }

    pub fn live_games_add(&mut self, game: GameResponse) {
        if game.finished {
            self.live.update(|s| {
                s.live_games.remove(&game.game_id);
            });
            return;
        }
        if self.should_show_on_live_tv(&game) {
            self.live.update(|s| {
                s.live_games.insert(game.game_id.to_owned(), game);
            });
        }
    }

    pub fn live_games_remove(&mut self, game_id: &GameId) {
        self.live.update(|s| {
            s.live_games.remove(game_id);
        });
    }

    /// TV previews tolerate stale responses; navigation, reconnect and wake
    /// refresh them without coordinating snapshots with incremental updates.
    pub fn live_snapshot_apply(&mut self, games: Vec<GameResponse>) {
        let live_games = games
            .into_iter()
            .filter(|game| self.should_show_on_live_tv(game))
            .map(|game| (game.game_id.clone(), game))
            .collect();
        self.live.update(|live| live.live_games = live_games);
    }

    /// Preserve incremental urgent-game updates across the three time-mode
    /// buckets and their waiting queues when applying a lobby snapshot.
    pub fn urgent_snapshot_apply(&mut self, games: Vec<GameResponse>) {
        let dirty: HashSet<GameId> = self.own_resync_dirty.with_value(|d| d.clone());
        let snapshot_ids: HashSet<GameId> = games.iter().map(|g| g.game_id.clone()).collect();
        self.own.update(|s| {
            retain_snapshot_hash_map(&mut s.realtime, &snapshot_ids, &dirty);
            retain_snapshot_hash_map(&mut s.untimed, &snapshot_ids, &dirty);
            retain_snapshot_hash_map(&mut s.correspondence, &snapshot_ids, &dirty);
            s.next_realtime
                .retain(|gp| snapshot_keeps(&gp.game_id, &snapshot_ids, &dirty));
            s.next_untimed
                .retain(|gp| snapshot_keeps(&gp.game_id, &snapshot_ids, &dirty));
            s.next_correspondence
                .retain(|gp| snapshot_keeps(&gp.game_id, &snapshot_ids, &dirty));
        });
        for game in games {
            if dirty.contains(&game.game_id) {
                continue;
            }
            self.own_games_insert(game, false, true);
        }
        // End this resync window after the authoritative snapshot has been
        // merged with locally dirty updates.
        self.own_resync_dirty.update_value(|d| d.clear());
    }
}

#[derive(Clone, Eq, PartialEq, Debug)]
pub struct GamePriority {
    pub only_needs_answer: bool,
    pub queue_time: Option<DateTime<Utc>>,
    pub skipped: usize,
    pub game_id: GameId,
}

impl GamePriority {
    fn most_urgent_first(&self) -> impl Ord + '_ {
        (
            self.skipped,
            self.only_needs_answer,
            self.queue_time.is_none(),
            self.queue_time,
            &self.game_id.0,
        )
    }
}

fn awaits_user(game: &GameResponse, user_id: Uuid) -> bool {
    let color = if user_id == game.white_player.uid {
        Color::White
    } else if user_id == game.black_player.uid {
        Color::Black
    } else {
        return false;
    };
    let waits_for_tournament_start = game.game_status == GameStatus::NotStarted
        && game
            .tournament
            .as_ref()
            .is_some_and(|tournament| tournament.format != Format::Arena);
    if waits_for_tournament_start {
        return false;
    }
    let offered_by_opponent = game
        .game_control_history
        .last()
        .is_some_and(|(_, control)| {
            matches!(
                control,
                GameControl::DrawOffer(offerer) | GameControl::TakebackRequest(offerer)
                    if *offerer != color
            )
        });
    game.current_player_id == user_id || offered_by_opponent
}

fn queue_time(game: &GameResponse) -> Option<DateTime<Utc>> {
    if game.arena_move_due_at.is_some() {
        return game.arena_move_due_at;
    }
    if game.time_mode == TimeMode::Untimed && !game.clock_is_held() {
        return Some(game.updated_at);
    }
    game.clock_deadline().ok().flatten()
}

#[derive(Clone, Debug)]
pub struct OwnGames {
    pub realtime: HashMap<GameId, GameResponse>,
    pub untimed: HashMap<GameId, GameResponse>,
    pub correspondence: HashMap<GameId, GameResponse>,
    pub next_realtime: Vec<GamePriority>,
    pub next_untimed: Vec<GamePriority>,
    pub next_correspondence: Vec<GamePriority>,
}

impl OwnGames {
    pub fn new() -> Self {
        Self {
            realtime: HashMap::new(),
            untimed: HashMap::new(),
            correspondence: HashMap::new(),
            next_realtime: Vec::new(),
            next_untimed: Vec::new(),
            next_correspondence: Vec::new(),
        }
    }

    pub fn waiting_games(
        &self,
        time_mode: TimeMode,
        open_game: Option<&GameId>,
    ) -> (usize, Option<GameId>) {
        let queue = match time_mode {
            TimeMode::Untimed => &self.next_untimed,
            TimeMode::RealTime => &self.next_realtime,
            TimeMode::Correspondence => &self.next_correspondence,
        };
        let waiting = || queue.iter().filter(|gp| Some(&gp.game_id) != open_game);
        (
            waiting().count(),
            waiting()
                .min_by(|a, b| a.most_urgent_first().cmp(&b.most_urgent_first()))
                .map(|gp| gp.game_id.clone()),
        )
    }

    fn games_and_queue_mut(
        &mut self,
        time_mode: TimeMode,
    ) -> (&mut HashMap<GameId, GameResponse>, &mut Vec<GamePriority>) {
        match time_mode {
            TimeMode::Untimed => (&mut self.untimed, &mut self.next_untimed),
            TimeMode::RealTime => (&mut self.realtime, &mut self.next_realtime),
            TimeMode::Correspondence => (&mut self.correspondence, &mut self.next_correspondence),
        }
    }

    fn move_to_back(&mut self, game_id: &GameId) -> bool {
        for queue in [
            &mut self.next_realtime,
            &mut self.next_untimed,
            &mut self.next_correspondence,
        ] {
            let most_skipped = queue.iter().map(|gp| gp.skipped).max().unwrap_or_default();
            if let Some(gp) = queue.iter_mut().find(|gp| gp.game_id == *game_id) {
                gp.skipped = most_skipped + 1;
                return true;
            }
        }
        false
    }
}

impl Default for OwnGames {
    fn default() -> Self {
        Self::new()
    }
}

#[derive(Clone, Debug)]
pub struct LiveGames {
    pub live_games: HashMap<GameId, GameResponse>,
}

impl LiveGames {
    pub fn new() -> Self {
        Self {
            live_games: HashMap::new(),
        }
    }
}

impl Default for LiveGames {
    fn default() -> Self {
        Self::new()
    }
}

pub fn provide_games() {
    let auth_context = expect_context::<AuthContext>();
    let games_signal = GamesSignal::new(auth_context.user);
    provide_context(games_signal);

    let user = auth_context.user;
    Effect::watch(
        move || user.get().map(|u| u.id),
        move |current, _, _| {
            let mut signal = games_signal;
            let kept: Vec<GameResponse> = match current {
                Some(uid) => signal.own.with_untracked(|s| {
                    s.realtime
                        .values()
                        .chain(s.untimed.values())
                        .chain(s.correspondence.values())
                        .filter(|g| g.black_player.uid == *uid || g.white_player.uid == *uid)
                        .cloned()
                        .collect()
                }),
                None => Vec::new(),
            };
            signal.own.update(|s| {
                s.realtime.clear();
                s.untimed.clear();
                s.correspondence.clear();
                s.next_realtime.clear();
                s.next_untimed.clear();
                s.next_correspondence.clear();
            });
            for game in kept {
                signal.own_games_add(game);
            }
        },
        false,
    );
}

/// A game is shown on TV unless it's finished or the viewer is one of the
/// players (their own game is rendered elsewhere). Pulled out as a free
/// function so the predicate can be unit-tested without a Leptos runtime.
fn tv_visible_to(
    finished: bool,
    white_uid: Uuid,
    black_uid: Uuid,
    viewer_uid: Option<Uuid>,
) -> bool {
    if finished {
        return false;
    }
    match viewer_uid {
        Some(uid) => white_uid != uid && black_uid != uid,
        None => true,
    }
}

#[cfg(test)]
mod tests {
    use super::{awaits_user, queue_time, tv_visible_to, GamePriority, OwnGames};
    use crate::{providers::test_fixtures::game_response, responses::GameTournamentSummary};
    use chrono::{DateTime, Duration as ChronoDuration};
    use hive_lib::{Color, GameControl, GameStatus};
    use shared_types::{tournament::Format, GameId, GameStart, TimeMode, TournamentId};
    use std::time::Duration;
    use uuid::Uuid;

    #[test]
    fn anonymous_viewer_sees_any_ongoing_game() {
        let white = Uuid::new_v4();
        let black = Uuid::new_v4();
        assert!(tv_visible_to(false, white, black, None));
    }

    #[test]
    fn finished_games_are_hidden_even_from_strangers() {
        let white = Uuid::new_v4();
        let black = Uuid::new_v4();
        let stranger = Uuid::new_v4();
        assert!(!tv_visible_to(true, white, black, None));
        assert!(!tv_visible_to(true, white, black, Some(stranger)));
    }

    #[test]
    fn players_dont_see_their_own_game_on_tv() {
        let white = Uuid::new_v4();
        let black = Uuid::new_v4();
        assert!(!tv_visible_to(false, white, black, Some(white)));
        assert!(!tv_visible_to(false, white, black, Some(black)));
    }

    #[test]
    fn third_party_sees_the_game() {
        let white = Uuid::new_v4();
        let black = Uuid::new_v4();
        let stranger = Uuid::new_v4();
        assert!(tv_visible_to(false, white, black, Some(stranger)));
    }

    fn waiting(id: &str, due_at: Option<i64>) -> GamePriority {
        GamePriority {
            only_needs_answer: false,
            queue_time: due_at.map(|seconds| DateTime::from_timestamp(seconds, 0).unwrap()),
            skipped: 0,
            game_id: GameId(id.into()),
        }
    }

    fn own_games_waiting(ids_and_due: &[(&str, i64)]) -> OwnGames {
        let mut own = OwnGames::new();
        for (id, due_at) in ids_and_due {
            own.next_correspondence.push(waiting(id, Some(*due_at)));
        }
        own
    }

    fn click_through(own: &mut OwnGames, open: &mut GameId, clicks: usize) -> Vec<String> {
        (0..clicks)
            .map(|_| {
                own.move_to_back(open);
                *open = own
                    .waiting_games(TimeMode::Correspondence, Some(open))
                    .1
                    .unwrap();
                open.0.clone()
            })
            .collect()
    }

    #[test]
    fn waiting_games_counts_everything_when_no_board_is_open() {
        let own = own_games_waiting(&[("slow", 20), ("urgent", 10)]);
        assert_eq!(
            own.waiting_games(TimeMode::Correspondence, None),
            (2, Some(GameId("urgent".into())))
        );
        assert_eq!(own.waiting_games(TimeMode::RealTime, None), (0, None));
    }

    #[test]
    fn waiting_games_never_points_at_the_open_board() {
        let open = GameId("urgent".into());
        let own = own_games_waiting(&[("slow", 20), ("urgent", 10)]);
        assert_eq!(
            own.waiting_games(TimeMode::Correspondence, Some(&open)),
            (1, Some(GameId("slow".into())))
        );
        let own = own_games_waiting(&[("urgent", 10)]);
        assert_eq!(
            own.waiting_games(TimeMode::Correspondence, Some(&open)),
            (0, None)
        );
    }

    #[test]
    fn clicking_through_reaches_every_waiting_game() {
        let mut own = own_games_waiting(&[("a", 10), ("b", 20), ("c", 30)]);
        let mut open = GameId("a".into());
        assert_eq!(
            click_through(&mut own, &mut open, 6),
            ["b", "c", "a", "b", "c", "a"]
        );
    }

    #[test]
    fn a_new_game_comes_up_once_then_waits_its_turn() {
        let mut own = own_games_waiting(&[("a", 10), ("b", 20)]);
        let mut open = GameId("a".into());
        click_through(&mut own, &mut open, 6);
        own.next_correspondence.push(waiting("new", Some(30)));
        assert_eq!(
            click_through(&mut own, &mut open, 6),
            ["new", "b", "a", "new", "b", "a"]
        );
    }

    #[test]
    fn games_to_move_in_come_before_offers_to_answer() {
        let mut own = own_games_waiting(&[("move", 20)]);
        own.next_correspondence.push(GamePriority {
            only_needs_answer: true,
            ..waiting("answer", Some(10))
        });
        assert_eq!(
            own.waiting_games(TimeMode::Correspondence, None),
            (2, Some(GameId("move".into())))
        );
    }

    #[test]
    fn games_without_a_running_clock_come_last_and_ties_are_stable() {
        let mut own = OwnGames::new();
        for game in [
            waiting("y", None),
            waiting("x", None),
            waiting("timed", Some(10)),
        ] {
            own.next_correspondence.push(game);
        }
        let mut open = GameId("timed".into());
        assert_eq!(
            own.waiting_games(TimeMode::Correspondence, None).1,
            Some(open.clone())
        );
        assert_eq!(click_through(&mut own, &mut open, 3), ["x", "y", "timed"]);
    }

    #[test]
    fn moving_to_the_back_only_touches_the_queue_holding_the_game() {
        let mut own = own_games_waiting(&[("a", 10), ("b", 20)]);
        own.next_realtime.push(waiting("live", Some(5)));
        let (correspondence, realtime) =
            (own.next_correspondence.clone(), own.next_realtime.clone());

        assert!(!own.move_to_back(&GameId("not waiting".into())));
        assert_eq!(own.next_correspondence, correspondence);

        assert!(own.move_to_back(&GameId("a".into())));
        assert_ne!(own.next_correspondence, correspondence);
        assert_eq!(own.next_realtime, realtime);
    }

    #[test]
    fn a_game_awaits_the_player_to_move_and_the_player_asked_by_the_opponent() {
        let mut game = game_response();
        let (white, black) = (game.white_player.uid, game.black_player.uid);
        let spectator = Uuid::new_v4();
        game.current_player_id = black;
        let awaited = |game: &_| [white, black, spectator].map(|id| awaits_user(game, id));
        assert_eq!(awaited(&game), [false, true, false]);

        for (offer, reject) in [
            (
                GameControl::DrawOffer(Color::Black),
                GameControl::DrawReject(Color::White),
            ),
            (
                GameControl::TakebackRequest(Color::Black),
                GameControl::TakebackReject(Color::White),
            ),
        ] {
            game.game_control_history.push((9, offer));
            assert_eq!(awaited(&game), [true, true, false]);
            game.game_control_history.push((9, reject));
            assert_eq!(awaited(&game), [false, true, false]);
        }
    }

    #[test]
    fn an_unstarted_tournament_game_awaits_nobody_unless_it_is_an_arena_game() {
        let mut game = game_response();
        let white = game.white_player.uid;
        game.current_player_id = white;
        for (format, status, awaited) in [
            (Format::Swiss, GameStatus::NotStarted, false),
            (Format::Swiss, GameStatus::InProgress, true),
            (Format::Arena, GameStatus::NotStarted, true),
        ] {
            game.tournament = Some(GameTournamentSummary {
                tournament_id: TournamentId("cup".into()),
                name: "Cup".into(),
                format,
                arena_berserk_enabled: false,
            });
            game.game_status = status;
            assert_eq!(awaits_user(&game, white), awaited);
        }
        game.tournament = None;
        game.game_status = GameStatus::NotStarted;
        assert!(awaits_user(&game, white));
    }

    #[test]
    fn untimed_games_queue_by_last_update() {
        let mut game = game_response();
        game.time_mode = TimeMode::Untimed;
        assert_eq!(queue_time(&game), Some(game.updated_at));
        game.game_status = GameStatus::NotStarted;
        assert_eq!(queue_time(&game), None);
    }

    #[test]
    fn timed_games_queue_by_the_deadline_of_the_side_to_move() {
        let mut game = game_response();
        let moved_at = game.updated_at;
        game.time_mode = TimeMode::Correspondence;
        game.last_interaction = Some(moved_at);
        game.white_time_left = Some(Duration::from_secs(60));
        game.black_time_left = Some(Duration::from_secs(90));
        for (turn, seconds) in [(4, 60), (5, 90)] {
            game.turn = turn;
            assert_eq!(
                queue_time(&game),
                Some(moved_at + ChronoDuration::seconds(seconds))
            );
        }
    }

    #[test]
    fn arena_openings_queue_by_the_first_move_deadline() {
        let mut game = game_response();
        game.time_mode = TimeMode::RealTime;
        game.game_start = GameStart::Arena;
        game.turn = 0;
        let due_at = game.updated_at + ChronoDuration::seconds(30);
        game.arena_move_due_at = Some(due_at);
        assert_eq!(queue_time(&game), Some(due_at));
    }
}
