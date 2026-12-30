use crate::{
    common::{
        AnimationSpeed,
        HexGrid,
        HexGridScope,
        HexGridStyle,
        MoveConfirm,
        StackNumberStyle,
        TileDesign,
        TileDots,
        TileRotation,
        SECURE_COOKIES,
    },
    hiveground::GridInk,
};
use codee::{binary::MsgpackSerdeCodec, string::Base64};
use leptos::prelude::*;
use leptos_use::{use_cookie_with_options, use_preferred_dark, SameSite, UseCookieOptions};
use serde::{Deserialize, Serialize};
use shared_types::GameSpeed;
use std::collections::HashMap;

const USER_CONFIG_COOKIE: &str = "user_config";

// 1 year in milliseconds
const CONF_MAX_AGE: i64 = 1000 * 60 * 60 * 24 * 365;

// Background color constants
const LIGHT_DEFAULT_BG: &str = "#edebe9"; // board-dawn color (light mode)
const DARK_DEFAULT_BG: &str = "#47545a"; // board-twilight color (dark mode)

#[derive(Serialize, Deserialize, Clone, Debug, Default, PartialEq)]
pub struct TileOptions {
    pub design: TileDesign,
    pub rotation: TileRotation,
    pub dots: TileDots,
    pub background_color: Option<String>,
    #[serde(default)]
    pub hex_grid: HexGrid,
    #[serde(default)]
    pub hex_grid_style: HexGridStyle,
    #[serde(default)]
    pub hex_grid_scope: HexGridScope,
}

impl TileOptions {
    pub fn is_three_d(&self) -> bool {
        self.design == TileDesign::ThreeD
    }

    pub fn is_using_custom_background(&self, is_dark_mode: bool) -> bool {
        match &self.background_color {
            None => false,
            Some(color) => {
                let current_theme_default = if is_dark_mode {
                    DARK_DEFAULT_BG
                } else {
                    LIGHT_DEFAULT_BG
                };
                color != current_theme_default
            }
        }
    }

    pub fn get_effective_background_color(&self, is_dark_mode: bool) -> String {
        self.background_color
            .clone()
            .unwrap_or_else(|| Self::get_theme_default_background_color(is_dark_mode))
    }

    pub fn get_theme_default_background_color(is_dark_mode: bool) -> String {
        if is_dark_mode {
            DARK_DEFAULT_BG.to_string()
        } else {
            LIGHT_DEFAULT_BG.to_string()
        }
    }
}

#[derive(Serialize, Deserialize, Clone, Debug, PartialEq)]
pub struct ConfigOpts {
    pub confirm_mode: HashMap<GameSpeed, MoveConfirm>,
    pub tile: TileOptions,
    pub prefers_sound: bool,
    pub prefers_dark: bool,
    pub allow_preselect: bool,
    #[serde(default)]
    pub video_dismissed: bool,
    #[serde(default)]
    pub allow_premove: bool,
    #[serde(default)]
    pub drag_and_drop: bool,
    #[serde(default)]
    pub show_stack_height: bool,
    #[serde(default)]
    pub show_reserve_counts: bool,
    #[serde(default)]
    pub stack_number_style: StackNumberStyle,
    #[serde(default)]
    pub animation_speed: AnimationSpeed,
    // Appended last: the cookie is positional MessagePack.
    #[serde(default)]
    pub follow_system_theme: bool,
}

impl Default for ConfigOpts {
    fn default() -> Self {
        Self {
            confirm_mode: HashMap::from([
                (GameSpeed::Bullet, MoveConfirm::Single),
                (GameSpeed::Blitz, MoveConfirm::Double),
                (GameSpeed::Rapid, MoveConfirm::Double),
                (GameSpeed::Classic, MoveConfirm::Double),
                (GameSpeed::Correspondence, MoveConfirm::Double),
                (GameSpeed::Untimed, MoveConfirm::Double),
            ]),
            tile: TileOptions::default(),
            prefers_sound: false,
            prefers_dark: false,
            allow_preselect: false,
            video_dismissed: false,
            allow_premove: false,
            drag_and_drop: false,
            show_stack_height: false,
            show_reserve_counts: false,
            stack_number_style: StackNumberStyle::default(),
            animation_speed: AnimationSpeed::default(),
            follow_system_theme: false,
        }
    }
}
#[derive(Clone, Debug)]
pub struct Config(pub Signal<ConfigOpts>, pub WriteSignal<Option<ConfigOpts>>);

impl Config {
    pub fn show_stack_height(&self) -> Signal<bool> {
        let config = self.0;
        Signal::derive(move || config.with(|config| config.show_stack_height))
    }

    pub fn show_reserve_counts(&self) -> Signal<bool> {
        let config = self.0;
        Signal::derive(move || config.with(|config| config.show_reserve_counts))
    }

    pub fn animation_speed(&self) -> Signal<AnimationSpeed> {
        let config = self.0;
        Signal::derive(move || config.with(|config| config.animation_speed))
    }

    pub fn hex_grid(&self) -> Signal<HexGrid> {
        let config = self.0;
        Signal::derive(move || config.with(|config| config.tile.hex_grid))
    }

    pub fn hex_grid_style(&self) -> Signal<HexGridStyle> {
        let config = self.0;
        Signal::derive(move || config.with(|config| config.tile.hex_grid_style))
    }

    pub fn hex_grid_scope(&self) -> Signal<HexGridScope> {
        let config = self.0;
        Signal::derive(move || config.with(|config| config.tile.hex_grid_scope))
    }

    pub fn board_grid_ink(&self) -> Signal<GridInk> {
        let config = self.0;
        Memo::new(move |_| {
            config.with(|config| {
                GridInk::for_board(
                    &config
                        .tile
                        .get_effective_background_color(config.prefers_dark),
                    config.prefers_dark,
                )
            })
        })
        .into()
    }

    pub fn theme_grid_ink(&self) -> Signal<GridInk> {
        let config = self.0;
        Memo::new(move |_| config.with(|config| GridInk::for_theme(config.prefers_dark))).into()
    }
}

// `prefers_dark` stays the single thing the app reads; following the system
// only keeps it up to date, so SSR still gets the right class from the cookie.
fn follow_system_theme(config: Signal<ConfigOpts>, set_cookie: WriteSignal<Option<ConfigOpts>>) {
    let system_dark = use_preferred_dark();
    Effect::new(move |_| {
        let dark = system_dark.get();
        if config.with(|c| c.follow_system_theme && c.prefers_dark != dark) {
            set_cookie.update(|cookie| {
                if let Some(cookie) = cookie {
                    cookie.prefers_dark = dark;
                }
            });
        }
    });
}

pub fn provide_config() {
    let (cookie, set_cookie) = use_cookie_with_options::<ConfigOpts, Base64<MsgpackSerdeCodec>>(
        USER_CONFIG_COOKIE,
        UseCookieOptions::<ConfigOpts, _, _>::default()
            .same_site(SameSite::Lax)
            .secure(SECURE_COOKIES)
            .max_age(CONF_MAX_AGE)
            .default_value(Some(ConfigOpts::default()))
            .path("/"),
    );
    let cookie = Signal::derive(move || cookie().unwrap_or_default());
    follow_system_theme(cookie, set_cookie);
    provide_context(Config(cookie, set_cookie));
}

#[cfg(test)]
mod tests {
    use super::*;
    use codee::{Decoder, Encoder};

    #[derive(Serialize)]
    struct ConfigBeforeStackNumbers {
        confirm_mode: HashMap<GameSpeed, MoveConfirm>,
        tile: TileOptions,
        prefers_sound: bool,
        prefers_dark: bool,
        allow_preselect: bool,
        video_dismissed: bool,
        allow_premove: bool,
        drag_and_drop: bool,
    }

    #[test]
    fn cookie_saved_before_stack_numbers_decodes_with_them_off() {
        let defaults = ConfigOpts::default();
        let old_cookie = MsgpackSerdeCodec::encode(&ConfigBeforeStackNumbers {
            confirm_mode: defaults.confirm_mode.clone(),
            tile: defaults.tile.clone(),
            prefers_sound: true,
            prefers_dark: true,
            allow_preselect: true,
            video_dismissed: true,
            allow_premove: true,
            drag_and_drop: true,
        })
        .expect("old config encodes");

        let decoded: ConfigOpts =
            MsgpackSerdeCodec::decode(&old_cookie).expect("old cookie still decodes");

        assert!(decoded.drag_and_drop);
        assert!(!decoded.show_stack_height);
        assert!(!decoded.show_reserve_counts);
        assert_eq!(decoded.stack_number_style, StackNumberStyle::Circles);
        assert_eq!(decoded.animation_speed, AnimationSpeed::Off);
    }

    #[derive(Serialize)]
    struct ConfigBeforeAnimations {
        confirm_mode: HashMap<GameSpeed, MoveConfirm>,
        tile: TileOptions,
        prefers_sound: bool,
        prefers_dark: bool,
        allow_preselect: bool,
        video_dismissed: bool,
        allow_premove: bool,
        drag_and_drop: bool,
        show_stack_height: bool,
        show_reserve_counts: bool,
        stack_number_style: StackNumberStyle,
    }

    #[test]
    fn cookie_saved_before_animations_decodes_with_them_off() {
        let defaults = ConfigOpts::default();
        let old_cookie = MsgpackSerdeCodec::encode(&ConfigBeforeAnimations {
            confirm_mode: defaults.confirm_mode.clone(),
            tile: defaults.tile.clone(),
            prefers_sound: true,
            prefers_dark: true,
            allow_preselect: true,
            video_dismissed: true,
            allow_premove: true,
            drag_and_drop: true,
            show_stack_height: true,
            show_reserve_counts: true,
            stack_number_style: StackNumberStyle::Hexes,
        })
        .expect("old config encodes");

        let decoded: ConfigOpts =
            MsgpackSerdeCodec::decode(&old_cookie).expect("old cookie still decodes");

        assert!(decoded.show_reserve_counts);
        assert_eq!(decoded.stack_number_style, StackNumberStyle::Hexes);
        assert_eq!(decoded.animation_speed, AnimationSpeed::Off);
    }

    #[derive(Serialize)]
    struct TileOptionsBeforeHexGrid {
        design: TileDesign,
        rotation: TileRotation,
        dots: TileDots,
        background_color: Option<String>,
    }

    #[derive(Serialize)]
    struct ConfigBeforeHexGrid {
        confirm_mode: HashMap<GameSpeed, MoveConfirm>,
        tile: TileOptionsBeforeHexGrid,
        prefers_sound: bool,
        prefers_dark: bool,
        allow_preselect: bool,
        video_dismissed: bool,
        allow_premove: bool,
        drag_and_drop: bool,
        show_stack_height: bool,
        show_reserve_counts: bool,
        stack_number_style: StackNumberStyle,
    }

    #[test]
    fn cookie_saved_before_hex_grid_decodes_with_the_grid_off() {
        let defaults = ConfigOpts::default();
        let old_cookie = MsgpackSerdeCodec::encode(&ConfigBeforeHexGrid {
            confirm_mode: defaults.confirm_mode.clone(),
            tile: TileOptionsBeforeHexGrid {
                design: TileDesign::Carbon3D,
                rotation: TileRotation::Yes,
                dots: TileDots::Angled,
                background_color: Some("#123456".to_string()),
            },
            prefers_sound: true,
            prefers_dark: true,
            allow_preselect: true,
            video_dismissed: true,
            allow_premove: true,
            drag_and_drop: true,
            show_stack_height: true,
            show_reserve_counts: true,
            stack_number_style: StackNumberStyle::Hexes,
        })
        .expect("old config encodes");

        let decoded: ConfigOpts =
            MsgpackSerdeCodec::decode(&old_cookie).expect("old cookie still decodes");

        assert_eq!(
            decoded,
            ConfigOpts {
                confirm_mode: defaults.confirm_mode,
                tile: TileOptions {
                    design: TileDesign::Carbon3D,
                    rotation: TileRotation::Yes,
                    dots: TileDots::Angled,
                    background_color: Some("#123456".to_string()),
                    hex_grid: HexGrid::None,
                    hex_grid_style: HexGridStyle::WholeHexes,
                    hex_grid_scope: HexGridScope::BigBoards,
                },
                prefers_sound: true,
                prefers_dark: true,
                allow_preselect: true,
                video_dismissed: true,
                allow_premove: true,
                drag_and_drop: true,
                show_stack_height: true,
                show_reserve_counts: true,
                stack_number_style: StackNumberStyle::Hexes,
                animation_speed: AnimationSpeed::Off,
                follow_system_theme: false,
            }
        );
    }

    #[test]
    fn hex_grid_settings_survive_a_round_trip() {
        let mut config = ConfigOpts::default();
        config.tile.hex_grid = HexGrid::FadeOut;
        config.tile.hex_grid_style = HexGridStyle::Outlines;
        config.tile.hex_grid_scope = HexGridScope::Everywhere;

        let cookie = MsgpackSerdeCodec::encode(&config).expect("config encodes");
        let decoded: ConfigOpts = MsgpackSerdeCodec::decode(&cookie).expect("config decodes");

        assert_eq!(decoded, config);
    }
}
