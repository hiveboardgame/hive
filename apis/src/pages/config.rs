use crate::{
    components::{
        atoms::{rating::icon_for_speed, select_options::SelectOption},
        layouts::page_shell::{PageShell, PageShellVariant},
        molecules::panel::Panel,
        organisms::{
            animation_speed_toggle::AnimationSpeedToggle,
            background_color_toggle::BackgroundColorToggle,
            config_flag_toggle::{ConfigFlag, ConfigFlagToggle},
            confirm_mode_toggle::ConfirmModeToggle,
            darkmode_toggle::{DarkModeToggle, DarkModeToggleVariant},
            hex_grid_toggle::HexGridToggle,
            preview_tiles::PreviewTiles,
            stack_number_style_toggle::StackNumberStyleToggle,
            takeback_conf::TakebackConf,
            tile_design_toggle::TileDesignToggle,
            tile_dots_toggle::TileDotsToggle,
            tile_rotation_toggle::TileRotationToggle,
        },
    },
    i18n::*,
};
use leptos::prelude::*;
use leptos_icons::Icon;
use shared_types::GameSpeed;
use std::str::FromStr;

#[component]
pub fn Config() -> impl IntoView {
    let i18n = use_i18n();
    let game_speed = RwSignal::new(GameSpeed::Blitz);
    let icon = move || {
        view! { <Icon attr:class="size-8 text-pillbug-teal" icon=icon_for_speed(game_speed()) /> }
    };
    let toggle = move || {
        let game_speed = game_speed();
        view! { <ConfirmModeToggle game_speed /> }
    };
    view! {
        <PageShell variant=PageShellVariant::Dashboard>
            <div class="flex flex-col gap-6 mx-auto w-full max-w-7xl">
                <div class="flex flex-col gap-1">
                    <h1 class="ui-page-title">{t!(i18n, user_config.settings.settings)}</h1>
                    <p class="ui-page-subtitle">
                        {t!(
                            i18n, user_config.settings.tune_board_visuals_and_move_input_preferences
                        )}
                    </p>
                </div>

                <div class="grid gap-6 xl:grid-cols-[minmax(0,1fr)_minmax(22rem,24rem)]">
                    <Panel
                        title=move || t_string!(i18n, user_config.settings.board_appearance)
                        class="h-full"
                        body_class="space-y-4"
                    >
                        <div class="ui-setting-group">
                            <TileDesignToggle />
                        </div>
                        <div class="grid gap-4 lg:items-start lg:grid-cols-[minmax(0,1fr)_22rem]">
                            <div class="space-y-4">
                                <div class="ui-setting-group">
                                    <div class="grid gap-4 sm:grid-cols-2 sm:items-start">
                                        <TileRotationToggle />
                                        <TileDotsToggle />
                                    </div>
                                </div>
                                <div class="ui-setting-group">
                                    <div class="grid gap-4 xs:grid-cols-2 xs:items-start">
                                        <div class="flex flex-col gap-2">
                                            <p class="ui-field-label">
                                                {t!(i18n, user_config.color_scheme)}
                                            </p>
                                            <DarkModeToggle variant=DarkModeToggleVariant::Button />
                                        </div>
                                        <BackgroundColorToggle />
                                    </div>
                                </div>
                                <div class="ui-setting-group">
                                    <HexGridToggle />
                                </div>
                            </div>
                            <div class="flex flex-col order-first gap-2 lg:order-none ui-setting-group">
                                <p class="ui-field-label">{t!(i18n, user_config.preview)}</p>
                                <PreviewTiles />
                                <p class="ui-field-label">
                                    {t!(i18n, user_config.stack_number_style)}
                                </p>
                                <p class="ui-field-helper">
                                    {t!(i18n, user_config.stack_number_style_description)}
                                </p>
                                <StackNumberStyleToggle />
                            </div>
                        </div>
                    </Panel>

                    <Panel
                        title=move || t_string!(i18n, user_config.settings.play_preferences)
                        class="h-full"
                        body_class="space-y-4"
                    >
                        <div class="ui-setting-group">
                            <label class="flex flex-col gap-1.5">
                                <span class="ui-field-label">
                                    {t!(i18n, user_config.game_speed)}
                                </span>
                                <div class="flex gap-3 items-center">
                                    {icon}
                                    <select
                                        class="ui-field-select"
                                        name="Game Speed"
                                        on:change=move |ev| {
                                            if let Ok(new_value) = GameSpeed::from_str(
                                                &event_target_value(&ev),
                                            ) {
                                                game_speed.update(|v| *v = new_value);
                                            }
                                        }
                                    >
                                        <SelectOption
                                            value=game_speed
                                            is="Bullet"
                                            text=t!(i18n, game.speeds.bullet)
                                        />
                                        <SelectOption
                                            value=game_speed
                                            is="Blitz"
                                            text=t!(i18n, game.speeds.blitz)
                                        />
                                        <SelectOption
                                            value=game_speed
                                            is="Rapid"
                                            text=t!(i18n, game.speeds.rapid)
                                        />
                                        <SelectOption
                                            value=game_speed
                                            is="Classic"
                                            text=t!(i18n, game.speeds.classic)
                                        />
                                        <SelectOption
                                            value=game_speed
                                            is="Correspondence"
                                            text=t!(i18n, game.speeds.correspondence)
                                        />
                                        <SelectOption
                                            value=game_speed
                                            is="Untimed"
                                            text=t!(i18n, game.speeds.untimed)
                                        />
                                    </select>
                                </div>
                            </label>
                            <div class="mt-4">{toggle}</div>
                        </div>

                        <div class="grid gap-4 lg:grid-cols-2 xl:grid-cols-1">
                            <div class="ui-setting-group">
                                <div class="flex flex-col gap-2">
                                    <p class="ui-field-label">{t!(i18n, user_config.preselect)}</p>
                                    <p class="ui-field-helper">
                                        {t!(i18n, user_config.preselect_description)}
                                    </p>
                                    <ConfigFlagToggle flag=ConfigFlag::Preselect />
                                </div>
                            </div>
                            <div class="ui-setting-group">
                                <div class="flex flex-col gap-2">
                                    <p class="ui-field-label">{t!(i18n, user_config.premove)}</p>
                                    <p class="ui-field-helper">
                                        {t!(i18n, user_config.premove_description)}
                                    </p>
                                    <ConfigFlagToggle flag=ConfigFlag::Premove />
                                </div>
                            </div>
                            <div class="ui-setting-group">
                                <div class="flex flex-col gap-2">
                                    <p class="ui-field-label">
                                        {t!(i18n, user_config.drag_and_drop)}
                                    </p>
                                    <p class="ui-field-helper">
                                        {t!(i18n, user_config.drag_and_drop_description)}
                                    </p>
                                    <ConfigFlagToggle flag=ConfigFlag::DragAndDrop />
                                </div>
                            </div>
                            <div class="ui-setting-group">
                                <div class="flex flex-col gap-2">
                                    <p class="ui-field-label">
                                        {t!(i18n, user_config.animation_speed)}
                                    </p>
                                    <p class="ui-field-helper">
                                        {t!(i18n, user_config.animation_speed_description)}
                                    </p>
                                    <AnimationSpeedToggle />
                                </div>
                            </div>
                            <div class="ui-setting-group">
                                <div class="flex flex-col gap-2">
                                    <p class="ui-field-label">
                                        {t!(i18n, user_config.stack_height)}
                                    </p>
                                    <p class="ui-field-helper">
                                        {t!(i18n, user_config.stack_height_description)}
                                    </p>
                                    <ConfigFlagToggle flag=ConfigFlag::StackHeight />
                                </div>
                            </div>
                            <div class="ui-setting-group">
                                <div class="flex flex-col gap-2">
                                    <p class="ui-field-label">
                                        {t!(i18n, user_config.reserve_counts)}
                                    </p>
                                    <p class="ui-field-helper">
                                        {t!(i18n, user_config.reserve_counts_description)}
                                    </p>
                                    <ConfigFlagToggle flag=ConfigFlag::ReserveCounts />
                                </div>
                            </div>
                            <div class="ui-setting-group">
                                <div class="flex flex-col gap-3">
                                    <TakebackConf />
                                    <p class="ui-field-helper">
                                        {t!(
                                            i18n, user_config.settings.if_either_player_has_takebacks_disabled_game_controls_will
                                        )}
                                    </p>
                                </div>
                            </div>
                        </div>
                    </Panel>
                </div>
            </div>
        </PageShell>
    }
}
