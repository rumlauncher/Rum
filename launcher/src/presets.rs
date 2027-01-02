//! The presets built into the launcher: each one is the console the game sees and the quality settings that differ from
//! the defaults. Applying one sets every setting some preset names ([`OPTIONS`], [`GAME`]), to its value or back to the
//! default, and nothing else: the resolution, HDR, frame generation, the controls and the folders stay.

pub struct Preset {
    pub name: &'static str,
    pub about: &'static str,
    /// The console the game sees; none: the one chosen stays.
    pub series_s: Option<bool>,
    /// options.ini's.
    pub options: &'static [(&'static str, &'static str)],
    /// The game's settings.ini's.
    pub game: &'static [(&'static str, &'static str)],
    /// Of [`SCREEN`], for those made for one screen; empty: the player's stay.
    pub screen: &'static [(&'static str, &'static str)],
}

/// The tiles on GRAPHICS, left to right, by their places in [`PRESETS`]; the ones after [`PRO`] have rows on LAUNCHER.
pub const TILES: [usize; 5] = [1, 2, 0, 3, 4];

/// The PS5 Pro's settings: the third console on GRAPHICS.
pub const PRO: usize = 5;

/// Those for strong PCs, apart from the others on PRESETS: none of them is ever chosen for a card by itself.
pub const STRONG: std::ops::Range<usize> = PRO + 1..PRO + 6;

pub const PRESETS: &[Preset] = &[
    Preset {
        name: "Balanced",
        about: "The best mix. Every quality setting as it is by itself.",
        series_s: None,
        options: &[],
        game: &[],
        screen: &[],
    },
    Preset {
        name: "Max FPS",
        about: "Softer picture. The lightest light and shadows, DLSS at Ultra performance.",
        series_s: None,
        options: &[],
        game: &[
            ("upscaler_mode", "ultra performance"),
            ("texture_detail", "1 level down"),
            ("draw_scale", "80%"),
            ("global_illumination_quality", "low"),
            ("reflection_quality", "low"),
            ("bvh_quality", "low"),
            ("ambient_lighting_quality", "low"),
            ("local_shadow_quality", "low"),
            ("volumetrics_raymarch_quality", "low"),
            ("volumetrics_lighting_quality", "low"),
        ],
        screen: &[],
    },
    Preset {
        name: "Performance",
        about: "Smooth and clean. Lighter light, shadows and fog, DLSS at Performance.",
        series_s: None,
        options: &[],
        game: &[
            ("upscaler_mode", "performance"),
            ("global_illumination_quality", "low"),
            ("reflection_quality", "low"),
            ("ambient_lighting_quality", "low"),
            ("local_shadow_quality", "low"),
            ("volumetrics_raymarch_quality", "low"),
            ("volumetrics_lighting_quality", "low"),
        ],
        screen: &[],
    },
    Preset {
        name: "Quality",
        about: "Sharper. Ray Reconstruction, finer reflections and ray-traced shapes.",
        series_s: None,
        options: &[],
        game: &[("ray_reconstruction", "on"), ("reflection_quality", "full"), ("bvh_quality", "ultra")],
        screen: &[],
    },
    Preset {
        name: "Stream",
        about: "Takes the least memory. Room for OBS on the same card.",
        series_s: None,
        options: &[("stream_budget", "1200")],
        game: &[
            ("ray_reconstruction", "on"),
            ("upscaler_mode", "balanced"),
            ("texture_detail", "1 level down"),
            ("draw_scale", "80%"),
            ("bvh_quality", "low"),
            ("rt_directional_shadows", "low"),
            ("rt_local_shadows", "low"),
            ("volumetrics_lighting_quality", "low"),
        ],
        screen: &[],
    },
    // After Tequila's "PS5 Pro" with its ray-traced shadows (GPL-3.0-or-later). Its GI is High: Ultra makes white fog outdoors. (The limit for people's textures
    // is left out: the game reads it nowhere.)
    Preset {
        name: "PS5 Pro",
        about: "Series X with higher detail and ray-traced shadows. For 16 GB cards.",
        series_s: Some(false),
        options: &[],
        game: &[
            ("ray_reconstruction", "on"),
            ("global_illumination_quality", "high"),
            ("reflection_quality", "full"),
            ("mirror_quality", "high"),
            ("bvh_quality", "ultra"),
            ("rt_directional_shadows", "full"),
            ("rt_local_shadows", "full"),
            ("rt_lod_light_shadows", "on"),
            ("rt_dynamic_shadows", "on"),
            ("directional_shadow_quality", "1536"),
            ("directional_screen_space_shadow_quality", "0"),
            ("local_shadow_quality", "low"),
            ("vehicle_texture_limit", "ultra"),
            ("texture_streaming_quality", "high"),
        ],
        screen: &[],
    },
    Preset {
        name: "Ray tracing High",
        about: "GI Higher, Ultra ray-tracing detail, ray-traced sun and lamp shadows. 16 GB.",
        series_s: Some(false),
        options: &[],
        game: &[
            ("global_illumination_quality", "higher"),
            ("reflection_quality", "full"),
            ("bvh_quality", "ultra"),
            ("rt_directional_shadows", "full"),
            ("rt_local_shadows", "full"),
            ("directional_shadow_quality", "1536"),
            ("directional_screen_space_shadow_quality", "0"),
            ("local_shadow_quality", "low"),
        ],
        screen: &[],
    },
    Preset {
        name: "Ray tracing Ultra",
        about: "GI Ultra, Ultra+ ray-tracing detail, ray-traced sun and lamp shadows. 16 GB or more.",
        series_s: Some(false),
        options: &[],
        game: &ULTRA,
        screen: &[],
    },
    Preset {
        name: "Ultra + Ray Reconstruction",
        about: "Ray tracing Ultra with DLSS Ray Reconstruction. NVIDIA RTX, 16 GB or more.",
        series_s: Some(false),
        options: &[],
        game: &ULTRA_RR,
        screen: &[],
    },
    // (4K, DLSS Quality, real frames only, a limit of 60: what Get Droid Tips plays and measures with on an RTX 4090, youtu.be/lihJueKxm9s.)
    Preset {
        name: "4K, real frames",
        about: "4K with DLSS Quality, no generated frames, 60 fps limit. For strong PCs: 12 GB or more.",
        series_s: Some(false),
        options: &[],
        game: &[("texture_streaming_quality", "high")],
        screen: &FOUR_K,
    },
    Preset {
        name: "4K, PS5 Pro detail",
        about: "The same with ray-traced shadows and Ultra ray-tracing detail. For the strongest PCs: 16 GB or more.",
        series_s: Some(false),
        options: &[],
        game: &[
            ("reflection_quality", "full"),
            ("bvh_quality", "ultra"),
            ("rt_directional_shadows", "full"),
            ("directional_shadow_quality", "1536"),
            ("directional_screen_space_shadow_quality", "0"),
            ("texture_streaming_quality", "high"),
        ],
        screen: &FOUR_K,
    },
    Preset {
        name: "12 GB card",
        about: "Series X, 3000 MB for textures.",
        series_s: Some(false),
        options: &[("stream_budget", "3000")],
        game: &[],
        screen: &[],
    },
    Preset {
        name: "8 GB card",
        about: "Series S, 2500 MB for textures, Ray Reconstruction.",
        series_s: Some(true),
        options: &[("stream_budget", "2500")],
        game: &[("ray_reconstruction", "on")],
        screen: &[],
    },
    Preset {
        name: "6 GB card (low-end)",
        about: "Series S, 1500 MB for textures, coarser ones, DLSS at Performance.",
        series_s: Some(true),
        options: &[("stream_budget", "1500")],
        game: &[("texture_detail", "2 levels down"), ("upscaler_mode", "performance")],
        screen: &[],
    },
];

const ULTRA: [(&str, &str); 8] = [
    ("global_illumination_quality", "ultra"),
    ("reflection_quality", "full"),
    ("bvh_quality", "ultra+"),
    ("rt_directional_shadows", "full"),
    ("rt_local_shadows", "full"),
    ("directional_shadow_quality", "1536"),
    ("directional_screen_space_shadow_quality", "0"),
    ("local_shadow_quality", "low"),
];

const ULTRA_RR: [(&str, &str); 9] = {
    let mut all = [("ray_reconstruction", "on"); 9];
    let mut i = 0;
    while i < ULTRA.len() {
        all[i] = ULTRA[i];
        i += 1;
    }
    all
};

const FOUR_K: [(&str, &str); 3] = [("resolution", "3840x2160"), ("frame_rate", "60"), ("frame_generation", "off")];

/// The keys of the game's settings.ini that only a preset for one screen sets. The next preset without them gives back what the player had.
pub const SCREEN: &[&str] = &["resolution", "frame_rate", "frame_generation"];

/// options.ini's keys a preset sets.
pub const OPTIONS: &[&str] = &["stream_budget"];

/// settings.ini's keys a preset sets.
pub const GAME: &[&str] = &[
    "ray_reconstruction", "global_illumination_quality", "reflection_quality", "bvh_quality", "ambient_lighting_quality",
    "rt_directional_shadows", "rt_local_shadows", "directional_shadow_quality", "local_shadow_quality",
    "directional_screen_space_shadow_quality", "volumetrics_raymarch_quality", "volumetrics_lighting_quality",
    "texture_detail", "upscaler_mode", "draw_scale", "mirror_quality", "rt_lod_light_shadows", "rt_dynamic_shadows",
    "vehicle_texture_limit", "texture_streaming_quality",
];

/// The preset for a card with `vram_mb` of its own memory; none when it is not known.
pub fn for_card(vram_mb: u64) -> Option<usize> {
    // (a 16 GB card says a little under 16 GiB)
    let name = match vram_mb {
        0 => return None,
        15_000.. => "Balanced",
        11_000.. => "12 GB card",
        7_500.. => "8 GB card",
        _ => "6 GB card (low-end)",
    };
    PRESETS.iter().position(|p| p.name == name)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn presets_set_only_what_they_manage_to_values_that_are_taken() {
        for p in PRESETS {
            for (k, v) in p.options {
                assert!(OPTIONS.contains(k), "{}: {k} is not managed", p.name);
                assert!(crate::ini::check(k, v).is_none(), "{}: {k} = {v}", p.name);
            }
            for (k, v) in p.game {
                assert!(GAME.contains(k), "{}: {k} is not managed", p.name);
                assert_eq!(crate::game::words(k, v).as_deref(), Some(*v), "{}: {k} = {v}", p.name);
                // (What a preset names is not what the setting is anyway: another preset would look the same.)
                assert_ne!(crate::game::usual(k), Some(*v), "{}: {k} = {v}", p.name);
            }
            assert!(p.screen.is_empty() || p.screen.iter().map(|s| s.0).eq(SCREEN.iter().copied()), "{}", p.name);
            for (k, v) in p.screen {
                assert_eq!(crate::game::words(k, v).as_deref(), Some(*v), "{}: {k} = {v}", p.name);
            }
        }
        assert!(OPTIONS.iter().all(|k| crate::ini::extra(k).is_some()));
        for k in GAME {
            assert!(crate::game::setting(k).is_some(), "{k} is no setting");
            assert!(PRESETS.iter().any(|p| p.game.iter().any(|g| g.0 == *k)), "{k}: no preset names it");
        }
        assert_eq!(PRESETS[STRONG].iter().filter(|p| !p.screen.is_empty()).count(), 2);
        assert!(PRESETS[STRONG].iter().all(|p| p.about.contains(" GB")) && PRESETS[STRONG.end].name == "12 GB card");
        assert_eq!(for_card(24_564).map(|i| PRESETS[i].name), Some("Balanced"));
        assert_eq!(for_card(16_303).map(|i| PRESETS[i].name), Some("Balanced"));
        assert_eq!(for_card(12_282).map(|i| PRESETS[i].name), Some("12 GB card"));
        assert_eq!(for_card(10_240).map(|i| PRESETS[i].name), Some("8 GB card"));
        assert_eq!(for_card(8_188).map(|i| PRESETS[i].name), Some("8 GB card"));
        assert_eq!(for_card(6_144).map(|i| PRESETS[i].name), Some("6 GB card (low-end)"));
        assert_eq!(for_card(0), None);
    }
}
