use crate::{
    components::{atoms::toggle_controls::ToggleControls, layouts::base_layout::OrientationSignal},
    pages::route_views::{deferred_view, render_game, GamePage},
    providers::game_state::GameStateStore,
};
use leptos::prelude::*;
use leptos_router::hooks::use_location;
use shared_types::GameId;

#[component]
pub fn ChatAndControls(current_game_id: Signal<Option<GameId>>) -> impl IntoView {
    let location = use_location();
    let gamestate = expect_context::<GameStateStore>();
    let orientation_signal = expect_context::<OrientationSignal>();
    let is_finished = gamestate.is_finished();
    let in_mobile_game = move || {
        orientation_signal.orientation_vertical.get()
            && location.pathname.with(|l| l.starts_with("/game/"))
    };
    view! {
        <Show when=in_mobile_game>
            <Show when=move || !is_finished()>
                <ToggleControls />
            </Show>
            {deferred_view!(render_game(GamePage::MobileChat(current_game_id)))}
        </Show>
    }
}
