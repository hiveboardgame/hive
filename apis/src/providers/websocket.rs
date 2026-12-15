use crate::common::{ClientRequest, ServerResult, TvInterest};
use leptos::prelude::*;
use leptos_use::use_window;
use std::sync::Arc;

type SendFn = Arc<dyn Fn(&ClientRequest) -> bool + Send + Sync>;
type ControlFn = Arc<dyn Fn() + Send + Sync>;

struct WebsocketParts {
    send: SendFn,
    open: ControlFn,
    close: ControlFn,
    reconnect_now: ControlFn,
}

#[derive(Debug, PartialEq, Eq, Clone, Hash, Copy)]
pub enum ConnectionReadyState {
    Connecting,
    Open,
    Closing,
    Closed,
}

#[cfg(any(not(feature = "ssr"), test))]
#[derive(Debug, Default, PartialEq, Eq)]
struct LobbySnapshotState {
    pending_generation: Option<u64>,
}

#[cfg(any(not(feature = "ssr"), test))]
impl LobbySnapshotState {
    fn begin(&mut self, generation: u64) {
        self.pending_generation = Some(generation);
    }

    fn is_pending(&self, generation: u64) -> bool {
        self.pending_generation == Some(generation)
    }

    fn clear(&mut self, generation: u64) -> bool {
        if self.is_pending(generation) {
            self.pending_generation = None;
            true
        } else {
            false
        }
    }
}

#[derive(Clone)]
pub struct WebsocketContext {
    pub message: Signal<Option<ServerResult>>,
    send: SendFn,
    pub ready_state: Signal<ConnectionReadyState>,
    open: ControlFn,
    close: ControlFn,
    reconnect_now: ControlFn,
    pub wake_resync_epoch: Signal<u64>,
}

impl WebsocketContext {
    pub fn new(
        message: Signal<Option<ServerResult>>,
        send: SendFn,
        ready_state: Signal<ConnectionReadyState>,
        open: ControlFn,
        close: ControlFn,
        reconnect_now: ControlFn,
    ) -> Self {
        Self::new_with_wake_resync(
            message,
            send,
            ready_state,
            open,
            close,
            reconnect_now,
            Signal::derive(|| 0),
        )
    }

    fn new_with_wake_resync(
        message: Signal<Option<ServerResult>>,
        send: SendFn,
        ready_state: Signal<ConnectionReadyState>,
        open: ControlFn,
        close: ControlFn,
        reconnect_now: ControlFn,
        wake_resync_epoch: Signal<u64>,
    ) -> Self {
        Self {
            message,
            send,
            ready_state,
            open,
            close,
            reconnect_now,
            wake_resync_epoch,
        }
    }

    #[inline(always)]
    pub fn send(&self, message: &ClientRequest) -> bool {
        (self.send)(message)
    }

    #[inline(always)]
    pub fn open(&self) {
        //log!("Opening connection");
        (self.open)()
    }

    #[inline(always)]
    pub fn close(&self) {
        //log!("Closing connection");
        (self.close)()
    }

    /// Cancel any pending backoff and reconnect immediately if the socket
    /// isn't already `Open`. No-op when the socket is healthy, so it's
    /// safe to call from focus/visibility handlers without churning the
    /// connection.
    #[inline(always)]
    pub fn reconnect_now(&self) {
        (self.reconnect_now)()
    }
}

/// Watches lobby TV or a featured game while its component is mounted.
/// The component owner releases its interest on navigation, and a new socket
/// re-establishes the same interest. Waking the tab refreshes its snapshot.
#[cfg(not(feature = "ssr"))]
pub fn use_tv_subscription(interest: impl Into<Signal<TvInterest>>) {
    let interest = interest.into();
    let websocket = expect_context::<WebsocketContext>();
    let previous = ArcStoredValue::new(TvInterest::None);
    let effect_websocket = websocket.clone();
    let effect_previous = previous.clone();
    Effect::new(move |_| {
        let interest = interest.get();
        let ready = effect_websocket.ready_state.get();
        effect_websocket.wake_resync_epoch.track();
        let previous_interest = effect_previous.get_value();
        if ready != ConnectionReadyState::Open {
            effect_previous.set_value(TvInterest::None);
            return;
        }
        if previous_interest != interest && previous_interest != TvInterest::None {
            effect_websocket.send(&ClientRequest::TvUnsubscribe(previous_interest));
        }
        if interest != TvInterest::None {
            effect_websocket.send(&ClientRequest::TvSubscribe(interest.clone()));
        }
        effect_previous.set_value(interest);
    });
    on_cleanup(move || {
        let previous = previous.get_value();
        if previous != TvInterest::None {
            websocket.send(&ClientRequest::TvUnsubscribe(previous));
        }
    });
}

#[cfg(feature = "ssr")]
pub fn use_tv_subscription(_interest: impl Into<Signal<TvInterest>>) {}

#[cfg(not(feature = "ssr"))]
mod platform {
    use super::{
        ClientRequest,
        ConnectionReadyState,
        ControlFn,
        LobbySnapshotState,
        SendFn,
        ServerResult,
        WebsocketParts,
    };
    use crate::{
        common::ServerMessage,
        hydration::after_hydration,
        websocket::client_handlers::response_handler::handle_response,
    };
    use codee::{binary::MsgpackSerdeCodec, Decoder, Encoder};
    use leptos::{
        ev::{online, pageshow, visibilitychange},
        leptos_dom::helpers::{set_timeout_with_handle, TimeoutHandle},
        logging::log,
        prelude::*,
    };
    use leptos_use::{use_document, use_event_listener, use_window};
    use std::{sync::Arc, time::Duration};
    use wasm_bindgen::JsCast;
    use web_sys::{
        js_sys::{ArrayBuffer, Uint8Array},
        BinaryType,
        WebSocket,
    };

    const INITIAL_RECONNECT_DELAY_MS: u64 = 2_000;
    const MAX_RECONNECT_DELAY_MS: u64 = 30_000;
    const LOBBY_SNAPSHOT_TIMEOUT_MS: u64 = 10_000;
    /// Window in which a second wake event (visibilitychange + pageshow on
    /// the same focus) is suppressed. Matches the server-side `RESYNC_COOLDOWN`
    /// in `ws_hub.rs` so a duplicate that slips through is still cheap.
    const RESYNC_DEBOUNCE_MS: u64 = 500;

    pub(super) fn connect(
        url: String,
        ready_state: RwSignal<ConnectionReadyState>,
        message: RwSignal<Option<ServerResult>>,
        wake_resync_epoch: RwSignal<u64>,
    ) -> WebsocketParts {
        let controls = SocketControls::new(
            url,
            ready_state,
            message,
            wake_resync_epoch,
            Owner::current().unwrap(),
        );

        let send: SendFn = Arc::new({
            let controls = controls.clone();
            move |message: &ClientRequest| controls.send(message)
        });

        let open: ControlFn = Arc::new({
            let controls = controls.clone();
            move || controls.open()
        });

        let close: ControlFn = Arc::new({
            let controls = controls.clone();
            move || controls.close()
        });

        let reconnect_now: ControlFn = Arc::new({
            let controls = controls.clone();
            move || controls.reconnect_now()
        });

        after_hydration({
            let controls = controls.clone();
            move || {
                install_wake_listeners(&controls);
                controls.open();
            }
        });

        on_cleanup(move || controls.close());

        WebsocketParts {
            send,
            open,
            close,
            reconnect_now,
        }
    }

    fn on_message_callback(m: &ServerResult) {
        handle_response(m.clone());
    }

    /// Clear each REPLACE-style signal's `resync_dirty` window. Must run
    /// before sending `ClientRequest::Resync` so any incremental update that
    /// arrives while the server is building the snapshot is correctly
    /// flagged as "happened during resync" and preserved by `snapshot_apply`.
    /// Caller must be inside the websocket owner scope.
    fn begin_resync_all() {
        use crate::providers::{
            challenges::ChallengeStateSignal,
            games::GamesSignal,
            online_users::OnlineUsersSignal,
            NotificationContext,
            SchedulesContext,
        };
        if let Some(c) = use_context::<ChallengeStateSignal>() {
            c.begin_resync();
        }
        if let Some(g) = use_context::<GamesSignal>() {
            g.begin_resync();
        }
        if let Some(u) = use_context::<OnlineUsersSignal>() {
            u.begin_resync();
        }
        if let Some(n) = use_context::<NotificationContext>() {
            n.begin_resync();
        }
        if let Some(s) = use_context::<SchedulesContext>() {
            s.begin_resync();
        }
    }

    fn install_wake_listeners(controls: &SocketControls) {
        let _ = use_event_listener(use_document(), visibilitychange, {
            let controls = controls.clone();
            move |_| {
                if !document().hidden() {
                    controls.refresh_on_wake();
                }
            }
        });
        let _ = use_event_listener(use_window(), pageshow, {
            let controls = controls.clone();
            move |_| controls.refresh_on_wake()
        });
        // `online` (network came back) almost always implies the WS is dead,
        // so go straight to reconnect rather than issuing a Resync that would
        // never reach the server.
        let _ = use_event_listener(use_window(), online, {
            let controls = controls.clone();
            move |_| controls.reconnect_now()
        });
    }

    struct SocketState {
        socket: WebSocket,
        generation: u64,
        _on_open: wasm_bindgen::closure::Closure<dyn FnMut(web_sys::Event)>,
        _on_message: wasm_bindgen::closure::Closure<dyn FnMut(web_sys::MessageEvent)>,
        _on_error: wasm_bindgen::closure::Closure<dyn FnMut(web_sys::Event)>,
        _on_close: wasm_bindgen::closure::Closure<dyn FnMut(web_sys::CloseEvent)>,
    }

    impl SocketState {
        fn disconnect(&self) {
            // Detach handlers before close so retired sockets cannot mutate app state.
            self.socket.set_onopen(None);
            self.socket.set_onmessage(None);
            self.socket.set_onerror(None);
            self.socket.set_onclose(None);
            let _ = self.socket.close();
        }
    }

    #[derive(Clone)]
    struct SocketControls {
        url: String,
        socket: StoredValue<Option<SocketState>, LocalStorage>,
        generation: StoredValue<u64>,
        reconnect_attempts: StoredValue<u64>,
        reconnect_timer: StoredValue<Option<TimeoutHandle>>,
        lobby_snapshot_timeout: StoredValue<Option<TimeoutHandle>>,
        manually_closed: StoredValue<bool>,
        lobby_snapshot: StoredValue<LobbySnapshotState>,
        /// `Some(handle)` while a recently-sent Resync still suppresses
        /// follow-ups. Set on send, cleared after `RESYNC_DEBOUNCE_MS`. Also
        /// dropped on close. Suppresses `visibilitychange`+`pageshow`
        /// double-fire on wake; the server also enforces a matching cooldown.
        resync_debounce_timer: StoredValue<Option<TimeoutHandle>>,
        ready_state: RwSignal<ConnectionReadyState>,
        message: RwSignal<Option<ServerResult>>,
        wake_resync_epoch: RwSignal<u64>,
        owner: Owner,
    }

    impl SocketControls {
        fn new(
            url: String,
            ready_state: RwSignal<ConnectionReadyState>,
            message: RwSignal<Option<ServerResult>>,
            wake_resync_epoch: RwSignal<u64>,
            owner: Owner,
        ) -> Self {
            Self {
                url,
                socket: StoredValue::new_local(None),
                generation: StoredValue::new(0),
                reconnect_attempts: StoredValue::new(0),
                reconnect_timer: StoredValue::new(None),
                lobby_snapshot_timeout: StoredValue::new(None),
                manually_closed: StoredValue::new(false),
                lobby_snapshot: StoredValue::new(LobbySnapshotState::default()),
                resync_debounce_timer: StoredValue::new(None),
                ready_state,
                message,
                wake_resync_epoch,
                owner,
            }
        }

        fn open(&self) {
            self.reconnect_attempts.set_value(0);
            self.connect();
        }

        fn connect(&self) {
            self.manually_closed.set_value(false);
            self.clear_reconnect_timer();
            self.clear_lobby_snapshot_timeout();
            self.disconnect_current_socket();
            self.generation.update_value(|generation| *generation += 1);
            let generation = self.generation.get_value();
            self.lobby_snapshot
                .update_value(|snapshot| snapshot.begin(generation));
            // Every new socket gets a connect-time lobby snapshot from the
            // server, so clear each REPLACE-style signal's dirty window here.
            // Without this, an `add`/`remove` from the previous session would
            // leak into the new session's `snapshot_apply` and preserve a
            // stale ID forever. This covers every reconnect path: explicit
            // `reconnect_now`, the `online` listener, `schedule_reconnect`'s
            // backoff timer, and the snapshot-timeout retry — all funnel
            // through this method.
            self.owner.with(|| {
                begin_resync_all();
            });

            let socket = match WebSocket::new(&self.url) {
                Ok(socket) => socket,
                Err(err) => {
                    log!("Could not open websocket: {err:?}");
                    self.clear_lobby_snapshot(generation);
                    self.ready_state.set(ConnectionReadyState::Closed);
                    self.schedule_reconnect();
                    return;
                }
            };

            socket.set_binary_type(BinaryType::Arraybuffer);
            self.ready_state.set(ConnectionReadyState::Connecting);

            let on_open = {
                let controls = self.clone();
                wasm_bindgen::closure::Closure::wrap(Box::new(move |_| {
                    if controls.is_current(generation) {
                        controls.clear_reconnect_timer();
                        controls.reconnect_attempts.set_value(0);
                        controls.ready_state.set(ConnectionReadyState::Open);
                    }
                })
                    as Box<dyn FnMut(web_sys::Event)>)
            };

            let on_message = {
                let controls = self.clone();
                wasm_bindgen::closure::Closure::wrap(Box::new(
                    move |event: web_sys::MessageEvent| {
                        if !controls.is_current(generation) {
                            return;
                        }

                        let Ok(array_buffer) = event.data().dyn_into::<ArrayBuffer>() else {
                            log!("Ignoring non-binary websocket message");
                            return;
                        };

                        let bytes = Uint8Array::new(&array_buffer).to_vec();
                        let result: Result<ServerResult, _> = MsgpackSerdeCodec::decode(&bytes);
                        match result {
                            Ok(message) => {
                                if let ServerResult::Ok(reply) = &message {
                                    if let ServerMessage::ResyncRetry { retry_after_ms } =
                                        reply.as_ref()
                                    {
                                        controls.retry_lobby_snapshot(generation, *retry_after_ms);
                                    }
                                }
                                let is_lobby_snapshot = matches!(
                                    &message,
                                    ServerResult::Ok(message)
                                        if matches!(
                                            message.as_ref(),
                                            ServerMessage::LobbySnapshot(_)
                                        )
                                );
                                controls.owner.with(|| {
                                    #[cfg(debug_assertions)]
                                    let zone =
                                        leptos::reactive::diagnostics::SpecialNonReactiveZone::enter();

                                    on_message_callback(&message);

                                    #[cfg(debug_assertions)]
                                    drop(zone);
                                });
                                if is_lobby_snapshot {
                                    controls.finish_lobby_snapshot(generation);
                                }
                                controls.message.set(Some(message));
                            }
                            Err(err) => {
                                log!("Could not decode websocket message: {err:?}");
                            }
                        }
                    },
                )
                    as Box<dyn FnMut(web_sys::MessageEvent)>)
            };

            let on_error = {
                let controls = self.clone();
                wasm_bindgen::closure::Closure::wrap(Box::new(move |_| {
                    controls.handle_unexpected_disconnect(generation);
                })
                    as Box<dyn FnMut(web_sys::Event)>)
            };

            let on_close = {
                let controls = self.clone();
                wasm_bindgen::closure::Closure::wrap(Box::new(move |_| {
                    controls.handle_unexpected_disconnect(generation);
                })
                    as Box<dyn FnMut(web_sys::CloseEvent)>)
            };

            socket.set_onopen(Some(on_open.as_ref().unchecked_ref()));
            socket.set_onmessage(Some(on_message.as_ref().unchecked_ref()));
            socket.set_onerror(Some(on_error.as_ref().unchecked_ref()));
            socket.set_onclose(Some(on_close.as_ref().unchecked_ref()));

            self.socket.set_value(Some(SocketState {
                socket,
                generation,
                _on_open: on_open,
                _on_message: on_message,
                _on_error: on_error,
                _on_close: on_close,
            }));
            self.arm_lobby_snapshot_timeout(generation);
        }

        fn close(&self) {
            self.manually_closed.set_value(true);
            self.clear_reconnect_timer();
            self.clear_lobby_snapshot_timeout();
            self.clear_resync_debounce();
            self.reconnect_attempts.set_value(0);
            self.disconnect_current_socket();
            self.clear_lobby_snapshot(self.generation.get_value());
            self.ready_state.set(ConnectionReadyState::Closed);
        }

        fn clear_resync_debounce(&self) {
            self.resync_debounce_timer.update_value(|timer| {
                if let Some(timer) = timer.take() {
                    timer.clear();
                }
            });
        }

        fn reconnect_now(&self) {
            // Don't override an explicit close (e.g. logout).
            if self.manually_closed.get_value() {
                return;
            }
            // Cancel any pending backoff and reset attempts so we don't
            // come back from a hidden tab still inside a 30s timeout.
            self.clear_reconnect_timer();
            self.reconnect_attempts.set_value(0);
            // Healthy socket: app state and the browser socket agree.
            if self.socket_is_open() {
                return;
            }
            self.connect();
        }

        /// On tab focus: Resync if the socket is open, otherwise hard
        /// reconnect (whose connect path sends the same snapshot).
        ///
        /// `visibilitychange` and `pageshow` often fire in quick succession on
        /// wake (especially BFCache restores on iOS). The `resync_debounce_timer`
        /// suppresses the second one so we don't pay for two full lobby
        /// snapshots per focus.
        fn refresh_on_wake(&self) {
            if self.manually_closed.get_value() {
                return;
            }
            if self.resync_debounce_timer.with_value(|t| t.is_some()) {
                return;
            }
            if self.socket_is_open() {
                if self.lobby_snapshot_pending() {
                    return;
                }
                self.owner.with(|| {
                    begin_resync_all();
                });
                if self.send(&ClientRequest::Resync) {
                    let generation = self.generation.get_value();
                    self.lobby_snapshot
                        .update_value(|snapshot| snapshot.begin(generation));
                    self.arm_lobby_snapshot_timeout(generation);
                    self.wake_resync_epoch
                        .update(|epoch| *epoch = epoch.saturating_add(1));
                } else {
                    self.connect();
                    return;
                }
            } else {
                // Closed: `reconnect_now` → `connect()` will call
                // `begin_resync_all` itself, so don't double-call here.
                self.reconnect_now();
            }
            self.arm_resync_debounce();
        }

        fn arm_resync_debounce(&self) {
            let controls = self.clone();
            if let Ok(handle) = set_timeout_with_handle(
                move || {
                    controls.resync_debounce_timer.set_value(None);
                },
                Duration::from_millis(RESYNC_DEBOUNCE_MS),
            ) {
                self.resync_debounce_timer.set_value(Some(handle));
            }
        }

        fn disconnect_current_socket(&self) {
            self.socket.update_value(|socket| {
                if let Some(socket) = socket.take() {
                    self.clear_lobby_snapshot(socket.generation);
                    socket.disconnect();
                }
            });
        }

        fn lobby_snapshot_pending(&self) -> bool {
            self.socket.with_value(|socket| {
                socket.as_ref().is_some_and(|socket| {
                    self.lobby_snapshot
                        .with_value(|snapshot| snapshot.is_pending(socket.generation))
                })
            })
        }

        fn clear_lobby_snapshot(&self, generation: u64) -> bool {
            self.lobby_snapshot
                .try_update_value(|snapshot| snapshot.clear(generation))
                .unwrap_or(false)
        }

        fn finish_lobby_snapshot(&self, generation: u64) {
            if self.clear_lobby_snapshot(generation) {
                self.clear_lobby_snapshot_timeout();
            }
        }

        fn send(&self, message: &ClientRequest) -> bool {
            let data = match MsgpackSerdeCodec::encode(message) {
                Ok(data) => data,
                Err(err) => {
                    log!("Could not encode websocket message: {err:?}");
                    return false;
                }
            };

            self.socket.with_value(|socket| {
                if let Some(socket) = socket.as_ref() {
                    if socket.socket.ready_state() == WebSocket::OPEN {
                        return socket.socket.send_with_u8_array(&data).is_ok();
                    }
                }
                false
            })
        }

        fn is_current(&self, generation: u64) -> bool {
            self.socket.with_value(|socket| {
                socket
                    .as_ref()
                    .is_some_and(|socket| socket.generation == generation)
            })
        }

        fn socket_is_open(&self) -> bool {
            self.ready_state.get_untracked() == ConnectionReadyState::Open
                && self.socket.with_value(|socket| {
                    socket
                        .as_ref()
                        .is_some_and(|socket| socket.socket.ready_state() == WebSocket::OPEN)
                })
        }

        fn handle_unexpected_disconnect(&self, generation: u64) {
            if self.is_current(generation) {
                self.clear_lobby_snapshot_timeout();
                self.clear_lobby_snapshot(generation);
                self.ready_state.set(ConnectionReadyState::Closed);
                self.schedule_reconnect();
            }
        }

        fn retry_lobby_snapshot(&self, generation: u64, retry_after_ms: u32) {
            if !self.lobby_snapshot_pending() {
                return;
            }
            self.clear_lobby_snapshot_timeout();
            let controls = self.clone();
            match set_timeout_with_handle(
                move || {
                    controls.lobby_snapshot_timeout.set_value(None);
                    if controls.manually_closed.get_value()
                        || !controls.is_current(generation)
                        || !controls.lobby_snapshot_pending()
                    {
                        return;
                    }
                    // Keep the current dirty window: incremental updates may have
                    // arrived while the server was unable to supply the snapshot.
                    if controls.send(&ClientRequest::Resync) {
                        controls.arm_lobby_snapshot_timeout(generation);
                    } else {
                        controls.connect();
                    }
                },
                Duration::from_millis(u64::from(retry_after_ms).max(1)),
            ) {
                Ok(timer) => self.lobby_snapshot_timeout.set_value(Some(timer)),
                Err(err) => {
                    log!("Could not schedule lobby snapshot retry: {err:?}");
                    self.arm_lobby_snapshot_timeout(generation);
                }
            }
        }

        fn arm_lobby_snapshot_timeout(&self, generation: u64) {
            self.clear_lobby_snapshot_timeout();
            let controls = self.clone();
            match set_timeout_with_handle(
                move || {
                    controls.lobby_snapshot_timeout.set_value(None);
                    if controls.manually_closed.get_value() || !controls.is_current(generation) {
                        return;
                    }
                    if controls.lobby_snapshot_pending() {
                        log!("Websocket lobby snapshot timed out; scheduling reconnect");
                        controls.disconnect_current_socket();
                        controls.ready_state.set(ConnectionReadyState::Closed);
                        controls.schedule_reconnect();
                    }
                },
                Duration::from_millis(LOBBY_SNAPSHOT_TIMEOUT_MS),
            ) {
                Ok(timer) => self.lobby_snapshot_timeout.set_value(Some(timer)),
                Err(err) => log!("Could not schedule websocket lobby snapshot timeout: {err:?}"),
            }
        }

        fn schedule_reconnect(&self) {
            if self.manually_closed.get_value() || self.reconnect_timer.get_value().is_some() {
                return;
            }

            let delay = self.reconnect_delay();
            let controls = self.clone();
            match set_timeout_with_handle(
                move || {
                    controls.reconnect_timer.set_value(None);
                    if controls.manually_closed.get_value() {
                        return;
                    }
                    controls
                        .reconnect_attempts
                        .update_value(|attempts| *attempts = attempts.saturating_add(1));
                    controls.connect();
                },
                Duration::from_millis(delay),
            ) {
                Ok(timer) => self.reconnect_timer.set_value(Some(timer)),
                Err(err) => log!("Could not schedule websocket reconnect: {err:?}"),
            }
        }

        fn reconnect_delay(&self) -> u64 {
            let attempts = self.reconnect_attempts.get_value().min(8);
            let multiplier = 1_u64.checked_shl(attempts as u32).unwrap_or(u64::MAX);
            INITIAL_RECONNECT_DELAY_MS
                .saturating_mul(multiplier)
                .min(MAX_RECONNECT_DELAY_MS)
        }

        fn clear_reconnect_timer(&self) {
            self.reconnect_timer.update_value(|timer| {
                if let Some(timer) = timer.take() {
                    timer.clear();
                }
            });
        }

        fn clear_lobby_snapshot_timeout(&self) {
            self.lobby_snapshot_timeout.update_value(|timer| {
                if let Some(timer) = timer.take() {
                    timer.clear();
                }
            });
        }
    }
}

#[cfg(feature = "ssr")]
mod platform {
    use super::{ClientRequest, ConnectionReadyState, ServerResult, WebsocketParts};
    use leptos::prelude::*;
    use std::sync::Arc;

    pub(super) fn connect(
        url: String,
        _ready_state: RwSignal<ConnectionReadyState>,
        _message: RwSignal<Option<ServerResult>>,
        _wake_resync_epoch: RwSignal<u64>,
    ) -> WebsocketParts {
        let _ = url;
        WebsocketParts {
            send: Arc::new(|_: &ClientRequest| false),
            open: Arc::new(|| {}),
            close: Arc::new(|| {}),
            reconnect_now: Arc::new(|| {}),
        }
    }
}

fn fix_wss(url: &str) -> String {
    let window = use_window();
    let Some(window) = window.as_ref() else {
        return url.to_string();
    };
    let location = window.location();
    let protocol = match location.protocol().ok().as_deref() {
        Some("https:") => "wss:",
        _ => "ws:",
    };
    let host = location.host().unwrap_or_default();

    format!("{protocol}//{host}{url}")
}

pub fn provide_websocket(url: &str) {
    let url = fix_wss(url);
    let ready_state = RwSignal::new(ConnectionReadyState::Closed);
    let message = RwSignal::new(None::<ServerResult>);
    let wake_resync_epoch = RwSignal::new(0_u64);
    let WebsocketParts {
        send,
        open,
        close,
        reconnect_now,
    } = platform::connect(url, ready_state, message, wake_resync_epoch);

    provide_context(WebsocketContext::new_with_wake_resync(
        message.into(),
        send,
        ready_state.into(),
        open,
        close,
        reconnect_now,
        wake_resync_epoch.into(),
    ));
}

#[cfg(test)]
mod tests {
    use super::LobbySnapshotState;

    #[test]
    fn outstanding_snapshot_suppresses_duplicate_wake_until_it_applies() {
        let mut snapshot = LobbySnapshotState::default();
        snapshot.begin(7);

        assert!(snapshot.is_pending(7));
        snapshot.clear(6);
        assert!(
            snapshot.is_pending(7),
            "a stale-generation snapshot must not close the current window"
        );

        snapshot.clear(7);
        assert!(
            !snapshot.is_pending(7),
            "a later wake may start a new snapshot after apply"
        );
    }

    #[test]
    fn reconnect_replaces_the_pending_snapshot_generation() {
        let mut snapshot = LobbySnapshotState::default();
        snapshot.begin(3);
        snapshot.begin(4);

        snapshot.clear(3);
        assert!(
            snapshot.is_pending(4),
            "the retired connection must not clear the new connection's window"
        );

        snapshot.clear(4);
        assert!(!snapshot.is_pending(4));
    }
}
