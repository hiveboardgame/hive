use crate::{
    i18n::*,
    providers::{
        websocket::{ConnectionReadyState, WebsocketContext},
        PingContext,
    },
};
use leptos::prelude::*;
use leptos_icons::*;

#[component]
pub fn Ping(#[prop(optional)] redesigned: bool) -> impl IntoView {
    let i18n = use_i18n();
    let websocket = expect_context::<WebsocketContext>();
    let ping = expect_context::<PingContext>();

    let connected =
        move || ping.is_fresh.get() && websocket.ready_state.get() == ConnectionReadyState::Open;
    let status_class = move || {
        if redesigned {
            if connected() {
                "flex gap-2 items-center px-2 h-11 type-body text-muted-foreground"
            } else {
                "flex gap-2 items-center px-2 h-11 type-body text-red-500"
            }
        } else if connected() {
            "ui-dropdown-status ui-dropdown-status-ok"
        } else {
            "ui-dropdown-status ui-dropdown-status-danger"
        }
    };
    let status_label = move || {
        if connected() {
            t_string!(i18n, game.connected)
        } else {
            t_string!(i18n, game.disconnected)
        }
    };
    let status_value = move || {
        if connected() {
            format!("{:.0}ms", ping.ping.get())
        } else {
            t_string!(i18n, game.offline).to_string()
        }
    };
    let status_icon = move || {
        let icon = if connected() {
            icondata_bi::BiSignal5Regular
        } else {
            icondata_bi::BiNoSignalRegular
        };

        view! { <Icon attr:class="size-4" icon /> }
    };

    view! {
        <div class=status_class>
            {status_icon} <span>{status_label}</span>
            <span class="ml-auto font-mono text-xs tabular-nums">{status_value}</span>
        </div>
    }
}
