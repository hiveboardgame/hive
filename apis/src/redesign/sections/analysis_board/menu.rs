use crate::{
    components::{atoms::download_pgn::DownloadPgnAction, organisms::analysis::download_analysis},
    hooks::finished_game::{use_finished_game_actions, FinishedGameActions},
    i18n::*,
    providers::{
        analysis::AnalysisContext,
        game_state::{GameStateStore, GameStateStoreFields},
        AuthContext,
    },
    redesign::{
        primitives::{
            float_menu::{FloatMenu, FloatMenuAction, FloatMenuHeading, FloatMenuSwitch},
            switch::Switch,
        },
        sections::{board_settings::BoardSettings, game_details::GameDetails},
    },
};
use leptos::prelude::*;
use leptos_router::hooks::{use_navigate, use_query_map};

#[component]
pub fn AnalysisMenu(
    open: RwSignal<bool>,
    flipped: RwSignal<bool>,
    show_nav: RwSignal<bool>,
    show_lines: RwSignal<bool>,
    show_explorer: RwSignal<bool>,
    show_list: RwSignal<bool>,
) -> impl IntoView {
    let i18n = use_i18n();
    let analysis = expect_context::<AnalysisContext>();
    let game_state = expect_context::<GameStateStore>();
    let game_response = game_state.game_response();
    let navigate = use_navigate();
    let queries = use_query_map();
    let has_game = Memo::new(move |_| game_response.with(Option::is_some));
    let to_play = Callback::new(move |_: bool| {
        let ply = queries.with_untracked(|queries| queries.get("move"));
        if let Some(mut href) = game_response.with_untracked(|game| {
            game.as_ref()
                .map(|game| format!("/game/{}", game.game_id.0))
        }) {
            if let Some(ply) = ply {
                href = format!("{href}?move={ply}");
            }
            navigate(&href, Default::default());
        }
    });
    view! {
        <FloatMenu
            open
            label=move || t_string!(i18n, redesign.board.more)
            class="right-16 bottom-36 max-h-[calc(100%-14.5rem)] [&>button]:!min-h-9 [&>div]:!min-h-9"
        >
            <div class="flex gap-2 items-center py-1.5 px-3 border-b min-h-11 border-border/60 shrink-0">
                <span class="mr-auto type-body">
                    {move || t_string!(i18n, redesign.board.mode)}
                </span>
                <span class="type-small">
                    {move || t_string!(i18n, redesign.board.mode_analysis)}
                </span>
                <Switch
                    checked=false
                    disabled=Signal::derive(move || !has_game.get())
                    label=move || t_string!(i18n, redesign.board.mode_play)
                    on_change=to_play
                />
            </div>
            <GameDetails players=true />
            <FloatMenuHeading title=move || t_string!(i18n, redesign.board.section_board) />
            <BoardSettings before_annotations=move || {
                view! {
                    <FloatMenuSwitch
                        label=move || t_string!(i18n, redesign.board.move_navigation)
                        checked=show_nav
                        on_change=move |on| show_nav.set(on)
                    />
                }
            } />
            <FloatMenuSwitch
                label=move || t_string!(i18n, redesign.analysis.branches)
                checked=show_lines
                on_change=move |on| show_lines.set(on)
            />
            <FloatMenuSwitch
                label=move || t_string!(i18n, redesign.analysis.explorer)
                checked=show_explorer
                on_change=move |on| show_explorer.set(on)
            />
            <div class="flex border-b divide-x border-border/60 shrink-0 *:flex-1 *:min-w-0 *:border-b-0 divide-border/60">
                <FloatMenuAction
                    label=move || t_string!(i18n, redesign.analysis.move_list)
                    icon=icondata_lu::LuList
                    on_press=move |()| {
                        open.set(false);
                        show_list.set(true);
                    }
                />
                <FloatMenuAction
                    label=move || t_string!(i18n, redesign.board.flip)
                    icon=icondata_lu::LuRefreshCw
                    on_press=move |()| flipped.update(|flipped| *flipped = !*flipped)
                />
            </div>
            <FloatMenuHeading title=move || t_string!(i18n, redesign.board.section_actions) />
            <div class="flex border-b divide-x border-border/60 shrink-0 *:flex-1 *:min-w-0 *:border-b-0 divide-border/60">
                <FloatMenuAction
                    label=move || t_string!(i18n, redesign.analysis.save)
                    icon=icondata_lu::LuSave
                    on_press=move |()| download_analysis(analysis.store)
                />
                <DownloadLoaded />
            </div>
            <div class="flex border-b divide-x empty:hidden border-border/60 shrink-0 *:flex-1 *:min-w-0 *:border-b-0 divide-border/60">
                <LoadedGameActions />
                <FloatMenuAction
                    label=move || t_string!(i18n, redesign.analysis.new_game)
                    icon=icondata_lu::LuPlay
                    mask="/assets/redesign/icons/new-game.svg"
                    on_press={
                        let navigate = use_navigate();
                        move |()| navigate("/?new", Default::default())
                    }
                />
            </div>
        </FloatMenu>
    }
}

#[component]
fn DownloadLoaded() -> impl IntoView {
    let i18n = use_i18n();
    let game_response = expect_context::<GameStateStore>().game_response();
    move || {
        game_response.with(|game| {
            let game = game.as_ref().filter(|game| game.finished)?.clone();
            Some(view! {
                <DownloadPgnAction
                    game=StoredValue::new(game)
                    class="justify-start px-3 h-10 rounded-none border-0 shadow-none"
                    label=move || t_string!(i18n, redesign.analysis.download)
                />
            })
        })
    }
}

#[component]
fn LoadedGameActions() -> impl IntoView {
    let game_response = expect_context::<GameStateStore>().game_response();
    let identity = expect_context::<AuthContext>().identity;
    move || {
        game_response.with(|game| {
            let game = game.clone()?;
            let user = identity.get().and_then(|identity| identity.user_id());
            let rematchable = game.finished
                && game.tournament.is_none()
                && user.is_some_and(|user| {
                    user == game.white_player.uid || user == game.black_player.uid
                });
            Some(view! { {rematchable.then(|| view! { <Rematch /> })} })
        })
    }
}

#[component]
fn Rematch() -> impl IntoView {
    let FinishedGameActions {
        rematch,
        rematch_text,
        rematch_sent,
        realtime_blocked,
        ..
    } = use_finished_game_actions();
    view! {
        <FloatMenuAction
            label=move || rematch_text.get()
            icon=icondata_lu::LuRefreshCw
            disabled=Signal::derive(move || rematch_sent.get() || realtime_blocked.get())
            on_press=move |()| rematch.run(())
        />
    }
}
