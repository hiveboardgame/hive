use crate::{common::TileDesign, i18n::*};
use leptos::prelude::*;
use leptos_i18n::I18nContext;

#[component]
pub fn TilePreview(tile_design: TileDesign) -> impl IntoView {
    let i18n = use_i18n();
    let design_folder = match tile_design {
        TileDesign::Official => "official",
        TileDesign::Flat => "flat",
        TileDesign::ThreeD => "3d",
        TileDesign::HighContrast => "high-contrast",
        TileDesign::Community => "community",
        TileDesign::Pride => "lgbtq",
        TileDesign::Carbon3D => "carbon-3d",
        TileDesign::Carbon => "carbon",
        TileDesign::Fantasy => "fantasy",
    };

    let background_folder = match tile_design {
        TileDesign::Fantasy => "high-contrast",
        _ => design_folder,
    };

    let (light_piece_name, dark_piece_name) = match tile_design {
        TileDesign::ThreeD | TileDesign::Pride | TileDesign::Carbon3D | TileDesign::Carbon => {
            ("whiteAnt.svg", "blackAnt.svg")
        }
        _ => ("Ant.svg", "Ant.svg"),
    };

    let tile_design = StoredValue::new(tile_design);
    view! {
        <div class="relative size-12">
            <img
                src=format!("/assets/tiles/{}/white.svg", background_folder)
                alt=move || t_string!(i18n, user_config.white_background)
                class="object-contain absolute inset-0 dark:hidden size-full"
            />
            <img
                src=format!("/assets/tiles/{}/black.svg", background_folder)
                alt=move || t_string!(i18n, user_config.black_background)
                class="hidden object-contain absolute inset-0 dark:block size-full"
            />

            <img
                src=format!("/assets/tiles/{}/{}", design_folder, light_piece_name)
                alt=move || {
                    t_string!(
                        i18n, user_config.ant_light_preview, design = tile_design.with_value(|design| tile_design_label(i18n, design))
                    )
                        .to_string()
                }
                class="object-contain absolute inset-0 dark:hidden size-full"
            />
            <img
                src=format!("/assets/tiles/{}/{}", design_folder, dark_piece_name)
                alt=move || {
                    t_string!(
                        i18n, user_config.ant_dark_preview, design = tile_design.with_value(|design| tile_design_label(i18n, design))
                    )
                        .to_string()
                }
                class="hidden object-contain absolute inset-0 dark:block size-full"
            />
        </div>
    }
}

fn tile_design_label(i18n: I18nContext<Locale, I18nKeys>, design: &TileDesign) -> &'static str {
    match design {
        TileDesign::Official => t_string!(i18n, user_config.tile_design.official),
        TileDesign::Flat => t_string!(i18n, user_config.tile_design.flat),
        TileDesign::ThreeD => t_string!(i18n, user_config.tile_design.three_d),
        TileDesign::HighContrast => t_string!(i18n, user_config.tile_design.high_contrast),
        TileDesign::Community => t_string!(i18n, user_config.tile_design.community),
        TileDesign::Pride => t_string!(i18n, user_config.tile_design.pride),
        TileDesign::Carbon3D => t_string!(i18n, user_config.tile_design.carbon_three_d),
        TileDesign::Carbon => t_string!(i18n, user_config.tile_design.carbon),
        TileDesign::Fantasy => t_string!(i18n, user_config.tile_design.fantasy),
    }
}
