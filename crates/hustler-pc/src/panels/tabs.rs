//! Which of the menu's pages an option is on, after Fidelity's menu: ours by name, the engine's own by what they are about. A page without any is not there.
use larp_game::settings::{Page, Setting};

/// Each page: the key of its name, its name, and the options that are on it by name, in this order. The names and their order are the launcher's.
/// (Controls, Mods and Achievements are made elsewhere, and come before the last one.)
pub(super) const TABS: [(&str, &str, &[&str]); 8] = [
    (
        "look.tab.display",
        "Display",
        &[
            "resolution",
            "display_mode",
            "hdr",
            "hdr_interface_white",
            "hdr_brightest",
            "exposure",
            "gamma",
            "vignette",
            "dark_edges",
            "aim_vignette",
            "heat_haze",
            "depth_of_field",
            "motion_blur",
            "motion_blur_limit",
            "motion_blur_scale",
        ],
    ),
    (
        "look.tab.graphics",
        "Graphics",
        &[
            "upscaler",
            "upscaler_mode",
            "dlss_preset",
            "ray_reconstruction",
            "upscaler_sharpening",
            "upscaler_sharpener",
            "neural_rendering",
            "neural_rendering_scale",
            "neural_rendering_skin",
            "scaling_mode",
            "taa",
            "haze_blur",
            "output_textures",
        ],
    ),
    (
        "look.tab.frames",
        "Frames",
        &[
            "frame_rate",
            "vsync",
            "sync_interval",
            "frame_generation",
            "frame_generator",
            "mfg_unlocker",
            "reflex",
            "frame_warp",
            "async_compute",
            "parallel_compute",
        ],
    ),
    (
        "look.tab.textures",
        "Textures",
        &[
            "texture_detail",
            "texture_sharpness",
            "texture_detail_fix",
            "speed_textures",
            "draw_scale",
            "car_detail_distance",
        ],
    ),
    (
        "look.tab.lighting",
        "Lighting",
        &[
            "night_lights",
        ],
    ),
    (
        "look.tab.hud",
        "HUD",
        &[
            "hud_placement",
            "hud_scale",
            "achievements",
            "perf_overlay",
            "panel_corner",
            "panel_scale",
            "panel_opacity",
            "panel_color",
            "panel_small_detail",
            "menu_text",
            "menu_see",
        ],
    ),
    (
        "look.tab.controller",
        "Controller",
        &[
            "ds_triggers",
            "ds_trigger_strength",
            "ds_haptics",
            "haptics_gain",
            "ds_speaker",
            "ds_lightbar",
            "ds_touchpad",
        ],
    ),
    (
        "look.tab.game",
        "Game",
        &[
            "first_person",
            "first_person_fov",
            "crowd_density",
            "traffic_density",
            "language",
        ],
    ),
];
const GRAPHICS: usize = 1;
const TEXTURES: usize = 3;
const LIGHTING: usize = 4;
const DISPLAY: usize = 0;

/// The page an option is on, and its place there.
pub(super) fn place(of: &Setting) -> (usize, usize) {
    let by_name = TABS.iter().enumerate().find_map(|(tab, (.., keys))| Some((tab, keys.iter().position(|&key| key == of.key)?)));
    let key = of.key;
    let about = |words: &[&str]| words.iter().any(|&word| key.contains(word));
    by_name.unwrap_or(match of.page {
        // (One that is not in the lists yet is at the end of its page.)
        Page::Picture => (DISPLAY, usize::MAX),
        _ if key.starts_with("rt_") || about(&["shadow", "water", "volumetrics", "illumination", "reflection", "light", "mirror", "bvh"]) => (LIGHTING, usize::MAX),
        _ if about(&["tex_", "lod", "texture", "mip", "cull", "decoration", "detail_distance"]) => (TEXTURES, usize::MAX),
        _ => (GRAPHICS, usize::MAX),
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    use larp_game::settings::SETTINGS;

    #[test]
    fn every_option_has_a_page() {
        assert_eq!([DISPLAY, GRAPHICS, TEXTURES, LIGHTING].map(|tab| TABS[tab].1), ["Display", "Graphics", "Textures", "Lighting"]);
        let on = |key: &str| TABS[place(SETTINGS.iter().find(|s| s.key == key).unwrap()).0].1;
        for (key, tab) in [
            ("language", "Game"),
            ("menu_text", "HUD"),
            ("achievements", "HUD"),
            ("reflex", "Frames"),
            ("upscaler_mode", "Graphics"),
            ("global_illumination_quality", "Lighting"),
            ("draw_scale", "Textures"),
            ("night_lights", "Lighting"),
            ("rt_directional_shadows", "Lighting"),
            ("world_height_shadow_quality", "Lighting"),
            ("object_detail_distance", "Textures"),
            ("small_cull_threshold", "Textures"),
            ("vehicle_lod_bias", "Textures"),
            ("water_lighting_quality", "Lighting"),
            ("volumetrics_raymarch_quality", "Lighting"),
        ] {
            assert_eq!(on(key), tab, "{key}");
        }
        // No name is there twice, for it would be on the first of two pages.
        let mut names: Vec<_> = TABS.iter().flat_map(|(.., keys)| *keys).collect();
        let all = names.len();
        names.sort();
        names.dedup();
        assert_eq!(names.len(), all);
    }
}
