use super::urgency::time_left;
use crate::{
    common::display_username,
    components::molecules::thumbnail_pieces::ThumbnailPieces,
    i18n::*,
    redesign::{
        parts::{
            game_card::GameCard,
            game_meta_chips::GameMetaChips,
            player_label::{PlayerLabel, PlayerLabelSize},
            turn_badge::TurnBadge,
        },
        primitives::chip::ChipSize,
    },
    responses::GameResponse,
};
use hive_lib::GameStatus;
use leptos::prelude::*;
use uuid::Uuid;

#[component]
pub fn OngoingGameCard(
    game: GameResponse,
    user_id: Option<Uuid>,
    tick: Signal<u64>,
) -> impl IntoView {
    let i18n = use_i18n();
    let my_turn = Some(game.current_player_id) == user_id;
    let not_started = game.game_status == GameStatus::NotStarted;
    let opponent = if Some(game.white_player.uid) == user_id {
        game.black_player.clone()
    } else {
        game.white_player.clone()
    };
    let name = display_username(i18n, opponent.deleted, &opponent.username);
    let rating = opponent.rating_for_speed(&game.speed);
    let bot = opponent.bot;
    let board = StoredValue::new(game.create_state().board);
    let href = format!("/game/{}", game.game_id);
    let (game_type, rated, speed, clock) =
        (game.game_type, game.rated, game.speed, game.time_control());
    let game = StoredValue::new(game);
    let time_left = Signal::derive(move || {
        tick.track();
        game.with_value(time_left)
    });
    view! {
        <GameCard
            href
            class="w-[300px]"
            header=move || {
                view! {
                    <PlayerLabel name=name.clone() rating bot size=PlayerLabelSize::Compact />
                    <TurnBadge my_turn not_started time_left />
                }
            }
            footer=move || {
                view! { <GameMetaChips game_type rated speed clock size=ChipSize::Small /> }
            }
        >
            <ThumbnailPieces board />
        </GameCard>
    }
}
