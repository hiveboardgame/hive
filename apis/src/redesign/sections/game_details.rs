use crate::{
    common::{conclusion_label, display_username, format_game_result},
    i18n::*,
    providers::game_state::{GameStateStore, GameStateStoreFields},
    redesign::{parts::game_meta_chips::GameMetaChips, primitives::chip::ChipSize},
};
use leptos::prelude::*;

/// Time control, rating, tournament and result of the game shown in a board menu.
#[component]
pub fn GameDetails(#[prop(optional)] players: bool) -> impl IntoView {
    let game_response = expect_context::<GameStateStore>().game_response();
    let i18n = use_i18n();
    move || {
        game_response.with(|game| {
            game.as_ref().map(|game| {
                let tournament = game.tournament.as_ref().map(|tournament| {
                    (
                        format!("/tournament/{}", tournament.tournament_id),
                        tournament.name.clone(),
                    )
                });
                let result = format_game_result(i18n, game);
                let conclusion = game
                    .finished
                    .then(|| conclusion_label(i18n, &game.conclusion));
                view! {
                    <div class="flex flex-wrap gap-1 items-center py-1.5 px-3 border-b border-border/60 shrink-0">
                        {players
                            .then(|| {
                                view! {
                                    <span class="w-full truncate type-small">
                                        {format!(
                                            "{} – {}",
                                            display_username(
                                                i18n,
                                                game.white_player.deleted,
                                                &game.white_player.username,
                                            ),
                                            display_username(
                                                i18n,
                                                game.black_player.deleted,
                                                &game.black_player.username,
                                            ),
                                        )}
                                    </span>
                                }
                            })}
                        <GameMetaChips
                            game_type=game.game_type
                            rated=game.rated
                            speed=game.speed
                            clock=game.time_control()
                            size=ChipSize::Small
                        />
                        {tournament
                            .map(|(href, name)| {
                                view! {
                                    <a href=href class="w-full truncate ui-text-link type-small">
                                        {name}
                                    </a>
                                }
                            })}
                        <span class="w-full empty:hidden type-small text-muted-foreground">
                            {match (result, conclusion) {
                                (
                                    Some(result),
                                    Some(conclusion),
                                ) if result.to_lowercase().contains(&conclusion.to_lowercase()) => {
                                    result
                                }
                                (result, conclusion) => {
                                    [result, conclusion.map(String::from)]
                                        .into_iter()
                                        .flatten()
                                        .collect::<Vec<_>>()
                                        .join(" · ")
                                }
                            }}
                        </span>
                    </div>
                }
            })
        })
    }
}
