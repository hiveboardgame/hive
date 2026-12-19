use crate::{
    common::{HexGrid, HexGridScope, HexGridStyle},
    i18n::*,
    providers::{config::TileOptions, Config},
};
use leptos::prelude::*;

#[component]
pub fn HexGridToggle() -> impl IntoView {
    let i18n = use_i18n();
    let grid = expect_context::<Config>().hex_grid();
    let read: fn(&TileOptions) -> HexGrid = |tile| tile.hex_grid;
    let write: fn(&mut TileOptions, HexGrid) = |tile, grid| tile.hex_grid = grid;

    view! {
        <div class="flex flex-col gap-4">
            <div class="flex flex-col gap-2">
                <p class="ui-field-label">{t!(i18n, user_config.hex_grid)}</p>
                <p class="ui-field-helper">{t!(i18n, user_config.hex_grid_description)}</p>
                <div class="ui-choice-group">
                    <TileChoice value=HexGrid::None read write>
                        {t!(i18n, user_config.hex_grid_none)}
                    </TileChoice>
                    <TileChoice value=HexGrid::Solid read write>
                        {t!(i18n, user_config.hex_grid_solid)}
                    </TileChoice>
                    <TileChoice value=HexGrid::FadeOut read write>
                        {t!(i18n, user_config.hex_grid_fade_out)}
                    </TileChoice>
                </div>
            </div>
            <Show when=move || grid.get() != HexGrid::None>
                <HexGridStyleToggle />
                <HexGridScopeToggle />
            </Show>
        </div>
    }
}

#[component]
fn HexGridStyleToggle() -> impl IntoView {
    let i18n = use_i18n();
    let read: fn(&TileOptions) -> HexGridStyle = |tile| tile.hex_grid_style;
    let write: fn(&mut TileOptions, HexGridStyle) = |tile, style| tile.hex_grid_style = style;

    view! {
        <div class="flex flex-col gap-2">
            <p class="ui-field-label">{t!(i18n, user_config.hex_grid_style)}</p>
            <p class="ui-field-helper">{t!(i18n, user_config.hex_grid_style_description)}</p>
            <div class="ui-choice-group">
                <TileChoice value=HexGridStyle::WholeHexes read write>
                    {t!(i18n, user_config.hex_grid_style_whole_hexes)}
                </TileChoice>
                <TileChoice value=HexGridStyle::Outlines read write>
                    {t!(i18n, user_config.hex_grid_style_outlines)}
                </TileChoice>
            </div>
        </div>
    }
}

#[component]
fn HexGridScopeToggle() -> impl IntoView {
    let i18n = use_i18n();
    let read: fn(&TileOptions) -> HexGridScope = |tile| tile.hex_grid_scope;
    let write: fn(&mut TileOptions, HexGridScope) = |tile, scope| tile.hex_grid_scope = scope;

    view! {
        <div class="flex flex-col gap-2">
            <p class="ui-field-label">{t!(i18n, user_config.hex_grid_scope)}</p>
            <p class="ui-field-helper">{t!(i18n, user_config.hex_grid_scope_description)}</p>
            <div class="ui-choice-group">
                <TileChoice value=HexGridScope::Everywhere read write>
                    {t!(i18n, user_config.hex_grid_scope_everywhere)}
                </TileChoice>
                <TileChoice value=HexGridScope::BigBoards read write>
                    {t!(i18n, user_config.hex_grid_scope_big_boards)}
                </TileChoice>
            </div>
        </div>
    }
}

#[component]
fn TileChoice<T>(
    value: T,
    read: fn(&TileOptions) -> T,
    write: fn(&mut TileOptions, T),
    children: Children,
) -> impl IntoView
where
    T: Copy + PartialEq + Send + Sync + 'static,
{
    let Config(config, set_cookie) = expect_context();
    let is_active = move || config.with(|config| read(&config.tile) == value);

    view! {
        <button
            class="px-2 w-full min-w-0 sm:px-4 ui-choice ui-choice-md"
            class:ui-choice-active=is_active
            class:ui-choice-inactive=move || !is_active()
            on:click=move |_| {
                set_cookie
                    .update(|cookie| {
                        if let Some(cookie) = cookie {
                            write(&mut cookie.tile, value);
                        }
                    });
            }
        >
            {children()}
        </button>
    }
}
