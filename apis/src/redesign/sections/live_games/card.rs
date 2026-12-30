use super::options::is_whc;
use crate::{
    common::display_username,
    components::{
        atoms::status_indicator::StatusIndicator,
        molecules::thumbnail_pieces::ThumbnailPieces,
    },
    i18n::*,
    redesign::{
        parts::{
            game_card::GameCard,
            game_meta_chips::GameMetaChips,
            player_label::{ColorDot, PlayerLabel, PlayerLabelSize},
        },
        primitives::chip::{Chip, ChipSize, ChipTone},
    },
    responses::GameResponse,
};
use hive_lib::Color;
use leptos::prelude::*;

#[component]
pub fn LiveGameCard(game: GameResponse) -> impl IntoView {
    let i18n = use_i18n();
    let to_move = if game.turn.is_multiple_of(2) {
        Color::White
    } else {
        Color::Black
    };
    let board = StoredValue::new(game.create_state().board);
    let championship = is_whc(&game);
    let href = format!("/game/{}", game.game_id);
    let (game_type, rated, speed, clock) =
        (game.game_type, game.rated, game.speed, game.time_control());
    let players = StoredValue::new([
        (Color::White, game.white_player),
        (Color::Black, game.black_player),
    ]);
    let color_label = move |color: Color| {
        let name = match color {
            Color::White => t_string!(i18n, common.white),
            Color::Black => t_string!(i18n, common.black),
        };
        if color == to_move {
            t_string!(i18n, redesign.color_to_move, color = name).to_string()
        } else {
            name.to_string()
        }
    };
    let labels = move || {
        players.with_value(|players| {
            players
                .iter()
                .map(|(color, player)| {
                    let color = *color;
                    let online = StoredValue::new((player.username.clone(), player.deleted));
                    view! {
                        <PlayerLabel
                            name=display_username(i18n, player.deleted, &player.username)
                            rating=player.rating_for_speed(&speed)
                            bot=player.bot
                            size=PlayerLabelSize::Compact
                            align_end=color == Color::Black
                            badge=move || {
                                view! {
                                    <StatusIndicator
                                        username=online.get_value().0
                                        deleted=online.get_value().1
                                        show_unknown=false
                                    />
                                }
                            }
                            marker=move || {
                                view! {
                                    <ColorDot
                                        color
                                        to_move=color == to_move
                                        label=move || color_label(color)
                                    />
                                }
                            }
                        />
                    }
                })
                .collect_view()
        })
    };
    view! {
        <GameCard
            href
            class="w-[220px]"
            header=labels
            footer=move || {
                view! {
                    {championship
                        .then(|| {
                            view! {
                                <Chip size=ChipSize::Small tone=ChipTone::Highlight>
                                    {move || t_string!(i18n, redesign.live.whc)}
                                </Chip>
                            }
                        })}
                    <GameMetaChips game_type rated speed clock size=ChipSize::Small />
                }
            }
        >
            <ThumbnailPieces board />
        </GameCard>
    }
}
