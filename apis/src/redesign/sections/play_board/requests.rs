use crate::{
    i18n::*,
    providers::{
        game_state::{GameStateStore, GameStateStoreFields},
        AuthContext,
        AuthIdentity,
    },
    redesign::primitives::button::{Button, ButtonVariant},
};
use hive_lib::GameControl;
use leptos::prelude::*;

/// A draw offer or takeback request from the opponent, answered in place.
#[component]
pub fn PendingRequest() -> impl IntoView {
    let i18n = use_i18n();
    let game_state = expect_context::<GameStateStore>();
    let identity = expect_context::<AuthContext>().identity;
    let user_color = game_state.user_color_as_signal(identity);
    let pending = game_state.game_control_pending();
    let finished = game_state.is_finished();
    let request = Memo::new(move |_| {
        let color = user_color.get()?;
        if finished.get() {
            return None;
        }
        match pending.get() {
            Some(GameControl::DrawOffer(from)) if from != color => Some((
                true,
                GameControl::DrawAccept(color),
                GameControl::DrawReject(color),
            )),
            Some(GameControl::TakebackRequest(from)) if from != color => Some((
                false,
                GameControl::TakebackAccept(color),
                GameControl::TakebackReject(color),
            )),
            _ => None,
        }
    });
    let answer = move |control: GameControl| {
        if let Some(user_id) = identity.get_untracked().and_then(AuthIdentity::user_id) {
            game_state.send_game_control(control, user_id);
        }
    };
    view! {
        {move || {
            request
                .get()
                .map(|(draw, accept, reject)| {
                    view! {
                        <div
                            role="alert"
                            class="flex flex-col gap-2 p-3 rounded-xl pointer-events-auto glass"
                        >
                            <p class="text-center type-body">
                                {move || {
                                    if draw {
                                        t_string!(i18n, game.opponent_offers_a_draw)
                                    } else {
                                        t_string!(i18n, game.opponent_wants_a_takeback)
                                    }
                                }}
                            </p>
                            <div class="flex gap-2">
                                <Button
                                    variant=ButtonVariant::Outline
                                    class="flex-1"
                                    on:click=move |_| answer(reject)
                                >
                                    {move || t_string!(i18n, common.decline)}
                                </Button>
                                <Button class="flex-1" on:click=move |_| answer(accept)>
                                    {move || t_string!(i18n, common.accept)}
                                </Button>
                            </div>
                        </div>
                    }
                })
        }}
    }
}
