use crate::{
    common::display_username,
    components::molecules::thumbnail_pieces::ThumbnailPieces,
    i18n::*,
    redesign::{
        parts::{
            game_card::GameCard,
            game_meta_chips::GameMetaChips,
            player_label::{PlayerLabel, PlayerLabelSize},
        },
        primitives::chip::{Chip, ChipSize, ChipTone},
    },
    responses::GameResponse,
};
use chrono::{DateTime, Utc};
use hive_lib::{Color, GameResult, GameStatus};
use leptos::prelude::*;
use leptos_i18n::I18nContext;

fn finished_ago(i18n: I18nContext<Locale, I18nKeys>, since: DateTime<Utc>) -> String {
    let time = Utc::now().signed_duration_since(since);
    if time.num_weeks() >= 1 {
        t_string!(i18n, game.finished_ago.weeks, count = time.num_weeks()).to_string()
    } else if time.num_days() >= 1 {
        t_string!(i18n, game.finished_ago.days, count = time.num_days()).to_string()
    } else if time.num_hours() >= 1 {
        t_string!(i18n, game.finished_ago.hours, count = time.num_hours()).to_string()
    } else if time.num_minutes() >= 1 {
        t_string!(i18n, game.finished_ago.minutes, count = time.num_minutes()).to_string()
    } else {
        t_string!(i18n, game.finished_ago.less_than_minute).to_string()
    }
}

#[component]
pub fn ProfileGameCard(
    game: GameResponse,
    #[prop(into)] profile_username: String,
) -> impl IntoView {
    let i18n = use_i18n();
    let profile_is_white = game
        .white_player
        .username
        .eq_ignore_ascii_case(&profile_username);
    let profile_color = if profile_is_white {
        Color::White
    } else {
        Color::Black
    };
    let opponent = if profile_is_white {
        game.black_player.clone()
    } else {
        game.white_player.clone()
    };
    let name = display_username(i18n, opponent.deleted, &opponent.username);
    let rating = opponent.rating_for_speed(&game.speed);
    let bot = opponent.bot;
    let note = game
        .tournament
        .as_ref()
        .map(|tournament| tournament.name.clone());
    let board = StoredValue::new(game.create_state().board);
    let href = format!("/game/{}", game.game_id);
    let (game_type, rated, speed, clock) =
        (game.game_type, game.rated, game.speed, game.time_control());
    let rating_change = if profile_is_white {
        game.white_rating_change
    } else {
        game.black_rating_change
    }
    .filter(|change| game.rated && game.finished && *change != 0.0)
    .map(|change| format!("{change:+.0}"));
    let status = game.game_status.clone();
    let outcome = move || match &status {
        GameStatus::NotStarted => (
            ChipTone::Neutral,
            t_string!(i18n, common.not_started).to_string(),
        ),
        GameStatus::InProgress => (
            ChipTone::Neutral,
            t_string!(i18n, game.playing_now).to_string(),
        ),
        GameStatus::Adjudicated => (
            ChipTone::Neutral,
            t_string!(i18n, common.unknown).to_string(),
        ),
        GameStatus::Finished(GameResult::Winner(color)) if *color == profile_color => (
            ChipTone::Success,
            t_string!(i18n, profile.result_buttons.win).to_string(),
        ),
        GameStatus::Finished(GameResult::Winner(_)) => (
            ChipTone::Neutral,
            t_string!(i18n, profile.result_buttons.loss).to_string(),
        ),
        GameStatus::Finished(_) => (
            ChipTone::Neutral,
            t_string!(i18n, profile.result_buttons.draw).to_string(),
        ),
    };
    // Words are looked up reactively, so that they follow the language.
    let outcome = Signal::derive(outcome);
    let tone = untrack(move || outcome.get().0);
    let outcome_text = Signal::derive(move || {
        let (_, text) = outcome.get();
        match &rating_change {
            Some(change) => format!("{text} {change}"),
            None => text,
        }
    });
    let (finished, updated_at) = (game.finished, game.updated_at);
    let ago = Signal::derive(move || finished.then(|| finished_ago(i18n, updated_at)));
    view! {
        <GameCard
            href
            header=move || {
                view! {
                    <PlayerLabel
                        name=name.clone()
                        rating
                        bot
                        note=note.clone()
                        size=PlayerLabelSize::Compact
                    />
                    <Chip size=ChipSize::Small tone>
                        {move || outcome_text.get()}
                    </Chip>
                }
            }
            footer=move || {
                view! {
                    <GameMetaChips game_type rated speed clock size=ChipSize::Small />
                    <span class="ml-auto truncate type-micro text-muted-foreground">
                        {move || ago.get()}
                    </span>
                }
            }
        >
            <ThumbnailPieces board />
        </GameCard>
    }
}
