use crate::{
    common::TileDesign,
    components::organisms::{
        background_color_toggle::BackgroundColorToggle,
        config_flag_toggle::{ConfigFlag, ConfigFlagToggle},
        darkmode_toggle::{DarkModeToggle, DarkModeToggleVariant},
        hex_grid_toggle::HexGridToggle,
        preview_tiles::PreviewTiles,
        stack_number_style_toggle::StackNumberStyleToggle,
        tile_design_toggle::TilePreview,
        tile_dots_toggle::TileDotsToggle,
        tile_rotation_toggle::TileRotationToggle,
    },
    i18n::*,
    providers::Config,
    redesign::primitives::{
        button::{ButtonLink, ButtonVariant},
        segmented::{Segment, Segmented},
    },
};
use leptos::prelude::*;
use leptos_icons::Icon;

#[derive(Clone, Copy, PartialEq, Eq)]
enum Tab {
    Tiles,
    Background,
    Miscellaneous,
}

#[component]
pub fn ThemePicker() -> impl IntoView {
    let i18n = use_i18n();
    let tab = RwSignal::new(Tab::Tiles);
    let segment = move |value: Tab| {
        let label = move || match value {
            Tab::Tiles => t_string!(i18n, redesign.settings_page.tiles),
            Tab::Background => t_string!(i18n, redesign.settings_page.background),
            Tab::Miscellaneous => t_string!(i18n, redesign.settings_page.miscellaneous),
        };
        view! {
            <Segment
                selected=Signal::derive(move || tab.get() == value)
                on_select=move |()| tab.set(value)
                label
            >
                <Icon
                    icon=match value {
                        Tab::Tiles => icondata_lu::LuHexagon,
                        Tab::Background => icondata_lu::LuPalette,
                        Tab::Miscellaneous => icondata_lu::LuHash,
                    }
                    attr:class="mr-1 size-3.5"
                />
                <span class="type-small">{label}</span>
            </Segment>
        }
    };
    view! {
        <div class="flex flex-col gap-3 items-center hg-skin min-h-[calc(100dvh-7rem)]">
            <div class="self-stretch -mx-3 border-t border-border [&>div]:!max-w-full [&>div]:!rounded-none [&>div]:!border-0 [&>div]:justify-center [&>div]:h-[min(45dvh,24rem)]">
                <PreviewTiles />
            </div>
            <div class="relative z-10 -mt-8 rounded-lg shadow-lg bg-card">
                <Segmented label=move || {
                    t_string!(i18n, redesign.settings_page.theme)
                }>
                    {segment(Tab::Tiles)} {segment(Tab::Background)} {segment(Tab::Miscellaneous)}
                </Segmented>
            </div>
            <div class="flex flex-col gap-4 w-full">
                {move || match tab.get() {
                    Tab::Tiles => view! { <TileGrid /> }.into_any(),
                    Tab::Background => {
                        view! {
                            <div class="flex flex-col gap-2">
                                <p class="ui-field-label">
                                    {move || t_string!(i18n, redesign.settings_page.color_scheme)}
                                </p>
                                <DarkModeToggle variant=DarkModeToggleVariant::Button />
                            </div>
                            <BackgroundColorToggle />
                            <HexGridToggle />
                        }
                            .into_any()
                    }
                    Tab::Miscellaneous => {
                        view! {
                            <TileRotationToggle />
                            <TileDotsToggle />
                            <p class="ui-field-label">
                                {move || t_string!(i18n, user_config.stack_number_style)}
                            </p>
                            <StackNumberStyleToggle />
                            <p class="ui-field-label">
                                {move || t_string!(i18n, user_config.stack_height)}
                            </p>
                            <ConfigFlagToggle flag=ConfigFlag::StackHeight />
                            <p class="ui-field-label">
                                {move || t_string!(i18n, user_config.reserve_counts)}
                            </p>
                            <ConfigFlagToggle flag=ConfigFlag::ReserveCounts />
                            <p class="sm:hidden type-micro text-muted-foreground">
                                {move || {
                                    t_string!(i18n, redesign.settings_page.counts_on_phone)
                                }}
                            </p>
                        }
                            .into_any()
                    }
                }}
            </div>
            <ButtonLink href="/account" variant=ButtonVariant::Primary class="mt-auto w-full">
                <Icon icon=icondata_lu::LuSave attr:class="size-4" />
                {move || t_string!(i18n, redesign.settings_page.apply)}
            </ButtonLink>
        </div>
    }
}

const DESIGNS: [TileDesign; 9] = [
    TileDesign::Official,
    TileDesign::Flat,
    TileDesign::HighContrast,
    TileDesign::ThreeD,
    TileDesign::Community,
    TileDesign::Pride,
    TileDesign::Carbon,
    TileDesign::Carbon3D,
    TileDesign::Fantasy,
];

#[component]
fn TileGrid() -> impl IntoView {
    let i18n = use_i18n();
    let Config(config, set_cookie) = expect_context();
    view! {
        <div class="grid grid-cols-6 gap-y-1 justify-items-center w-full [&_button>div]:size-13">
            {DESIGNS
                .into_iter()
                .map(|design| {
                    let design = StoredValue::new(design);
                    view! {
                        <button
                            type="button"
                            class="rounded-md border border-transparent cursor-pointer outline-none focus-visible:ring-2 aria-pressed:border-primary aria-pressed:bg-primary/20 focus-visible:ring-ring"
                            aria-pressed=move || {
                                config.with(|c| c.tile.design == design.get_value()).to_string()
                            }
                            on:click=move |_| {
                                set_cookie
                                    .update(|cookie| {
                                        if let Some(cookie) = cookie {
                                            cookie.tile.design = design.get_value();
                                        }
                                    });
                            }
                        >
                            <TilePreview tile_design=design.get_value() />
                        </button>
                    }
                })
                .collect_view()}
        </div>
        <p class="type-micro text-muted-foreground">
            {move || t_string!(i18n, user_config.tile_design_browser_notice)}
        </p>
        <p class="type-micro text-muted-foreground">
            {t!(
                i18n, user_config.fantasy_icon_credits,
                <credits_link> = <a class="ui-text-link" href="/assets/tiles/fantasy/CREDITS.txt" target="_blank" rel="noopener"/>,
                <license_link> = <a class="ui-text-link" href="https://creativecommons.org/licenses/by/3.0/" target="_blank" rel="external noopener"/>
            )}
        </p>
    }
}
