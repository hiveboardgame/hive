use crate::{hooks::tap_feedback::use_tap_feedback, providers::games::GamesSignal};
use leptos::{ev::MouseEvent, prelude::*};
use leptos_icons::Icon;
use shared_types::{GameId, TimeMode};

#[component]
pub fn NextGameButton(
    time_mode: TimeMode,
    games: GamesSignal,
    current_game_id: Signal<Option<GameId>>,
) -> impl IntoView {
    let time_mode = StoredValue::new(time_mode);
    let waiting_games = Memo::new(move |_| {
        let game_id = current_game_id();
        games
            .own
            .with(|own| own.waiting_games(time_mode.get_value(), game_id.as_ref()))
    });
    let next_games = move || waiting_games.with(|(count, _)| *count);
    let icon = move || match time_mode.get_value() {
        TimeMode::Untimed => icondata_bi::BiInfiniteRegular,
        TimeMode::RealTime => icondata_bi::BiStopwatchRegular,
        TimeMode::Correspondence => icondata_ai::AiMailOutlined,
    };
    let style = move || match next_games() {
        0 => "hidden",
        _ => "ui-next-game-button no-link-style",
    };
    let href_game_id = move || {
        waiting_games.with(|(_, next)| next.as_ref().map(|game_id| format!("/game/{game_id}")))
    };

    let onclick = move |event: MouseEvent| {
        let opens_elsewhere =
            event.ctrl_key() || event.meta_key() || event.shift_key() || event.alt_key();
        if opens_elsewhere {
            return;
        }
        if let Some(game_id) = current_game_id() {
            games.visit(&game_id);
        }
    };
    let mark_pressed = use_tap_feedback(".ui-next-game-button");

    view! {
        <a
            class=style
            href=href_game_id
            on:pointerdown=move |event| mark_pressed.run(event)
            on:click=onclick
        >
            <Icon icon=icon() attr:class="size-4" />
            <span>{next_games}</span>
        </a>
    }
}
