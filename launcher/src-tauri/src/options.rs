// SPDX-License-Identifier: GPL-3.0-or-later
//! The rows of the game's own menu (F10, `settings.ini`) the launcher can set for a start. Every
//! one starts as "as in the game menu": nothing is sent and the game keeps what its menu says. A
//! chosen one goes to the engine as `VICTORY_F10_START` (`key=value;...`): the start value of that
//! row, which stays the player's to change in the game. The output size goes as `BOGDY_RESOLUTION`.
//!
//! Keys and values are the engine's (`engine/crates/bogdy-game/src/settings.rs`).

use crate::gpu::Features;
use serde::Serialize;
use std::collections::BTreeMap;

/// What a row needs of the card.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Need {
    Any,
    /// DLSS: every RTX card.
    Dlss,
    RayTracing,
    Reflex,
    /// DLSS Frame Generation: RTX 40 and 50.
    FrameGeneration,
}

pub struct Row {
    /// The launcher section it is listed in.
    pub page: &'static str,
    pub group: &'static str,
    pub key: &'static str,
    pub need: Need,
    pub values: &'static [&'static str],
}

const fn row(page: &'static str, group: &'static str, key: &'static str, need: Need, values: &'static [&'static str]) -> Row {
    Row { page, group, key, need, values }
}

const OFF_ON: &[&str] = &["off", "on"];
const DENSITY: &[&str] = &["25%", "50%", "75%", "100%", "125%", "150%"];
const DETAIL: &[&str] = &["0.5", "0.75", "1", "1.5", "2", "4"];
const LEVELS: &[&str] = &["low", "medium", "high", "ultra"];
const STRENGTH: &[&str] = &["strong", "medium", "weak", "off"];

pub const RESOLUTION: &str = "resolution";
pub const PICTURES: &[&str] = &["series-s", "series-s-upscaled", "1080p-to-1440p", "1080p-upscaled", "native-1440p", "series-x"];

/// A picture profile by its name of today: settings saved earlier may have the former one.
pub fn picture_name(saved: &str) -> &str {
    match saved {
        "series-s-fsr" => "series-s-upscaled",
        "1080p-fsr" => "1080p-upscaled",
        name => name,
    }
}

pub const ROWS: &[Row] = &[
    row("graphics", "picture", RESOLUTION, Need::Any, &["1280x720", "1920x1080", "1920x1200", "2560x1080", "2560x1440", "2560x1600", "3440x1440", "3840x1600", "3840x2160", "3840x2400", "5120x1440"]),
    row("graphics", "picture", "display_mode", Need::Any, &["borderless", "windowed"]),
    row("graphics", "picture", "hdr", Need::Any, &["auto", "off", "on"]),
    row("graphics", "picture", "exposure", Need::Any, &["-1.0", "-0.5", "-0.25", "0.0", "+0.25", "+0.5", "+1.0"]),
    row("graphics", "picture", "gamma", Need::Any, &["9", "11", "13", "15", "17", "19", "21"]),
    row("graphics", "detail", "texture_detail", Need::Any, &["full", "1 level down", "2 levels down"]),
    row("graphics", "detail", "anisotropy", Need::Any, &["2x", "4x", "8x", "16x"]),
    row("graphics", "detail", "lod_scale", Need::Any, DETAIL),
    row("graphics", "rt", "ray_tracing", Need::RayTracing, &["off", "lite", "full"]),
    row("graphics", "rt", "rt_directional_shadows", Need::RayTracing, LEVELS),
    row("graphics", "rt", "rt_local_shadows", Need::RayTracing, LEVELS),
    row("graphics", "effects", "motion_blur", Need::Any, OFF_ON),
    row("graphics", "effects", "depth_of_field", Need::Any, OFF_ON),
    row("graphics", "effects", "vignette", Need::Any, OFF_ON),
    row("graphics", "effects", "aim_vignette", Need::Any, OFF_ON),
    row("graphics", "effects", "dark_edges", Need::Any, OFF_ON),
    row("graphics", "effects", "heat_haze", Need::Any, OFF_ON),
    row("nvidia", "upscaling", "upscaler", Need::Any, &["off", "dlss", "fsr"]),
    row("nvidia", "upscaling", "upscaler_mode", Need::Any, &["native", "ultra quality", "quality", "balanced", "performance", "ultra performance"]),
    row("nvidia", "upscaling", "dlss_preset", Need::Dlss, &["J", "K", "L", "M"]),
    row("nvidia", "upscaling", "upscaler_sharpening", Need::Any, &["off", "0.2", "0.4", "0.6", "0.8", "1"]),
    row("nvidia", "upscaling", "ray_reconstruction", Need::Dlss, OFF_ON),
    row("nvidia", "latency", "reflex", Need::Reflex, &["off", "on", "boost"]),
    row("nvidia", "fg", "frame_generation", Need::FrameGeneration, &["off", "2x", "3x", "4x"]),
    row("performance", "limits", "frame_rate", Need::Any, &["20", "30", "40", "60", "120", "unlimited"]),
    row("performance", "limits", "vsync", Need::Any, OFF_ON),
    row("performance", "world", "fps_mode", Need::Any, &["off", "on", "max"]),
    row("performance", "world", "crowd_density", Need::Any, DENSITY),
    row("performance", "world", "traffic_density", Need::Any, DENSITY),
    row("performance", "world", "draw_scale", Need::Any, &["40%", "50%", "60%", "80%", "100%", "125%", "150%"]),
    row("settings", "game", "language", Need::Any, &["en", "es"]),
    row("settings", "game", "first_person", Need::Any, OFF_ON),
    row("settings", "game", "first_person_fov", Need::Any, &["80", "90", "100", "110", "120"]),
    row("settings", "game", "weather_fix", Need::Any, OFF_ON),
    row("settings", "game", "discord_presence", Need::Any, OFF_ON),
    row("settings", "game", "panel_scale", Need::Any, &["75%", "100%", "125%", "150%", "200%"]),
    row("settings", "controller", "ds_triggers", Need::Any, &["on", "off", "auto"]),
    row("settings", "controller", "ds_haptics", Need::Any, &["auto", "on", "off"]),
    row("settings", "controller", "ds_lightbar", Need::Any, &["blue", "red", "amber", "magenta", "white", "off"]),
    row("settings", "controller", "ds_strength_left", Need::Any, STRENGTH),
    row("settings", "controller", "ds_strength_right", Need::Any, STRENGTH),
];

fn has(f: &Features, need: Need) -> bool {
    match need {
        Need::Any => true,
        Need::Dlss => f.dlss,
        Need::RayTracing => f.ray_tracing,
        Need::Reflex => f.reflex,
        Need::FrameGeneration => f.frame_generation >= 2,
    }
}

/// Values only some cards take within a row. DLSS on RTX; FSR is listed only on an NVIDIA card
/// without DLSS (GTX), where it is the upscaler there is.
fn value_works(key: &str, value: &str, f: &Features) -> bool {
    match (key, value) {
        ("upscaler", "dlss") => f.dlss,
        ("upscaler", "fsr") => !f.dlss,
        ("frame_generation", "3x") => f.frame_generation >= 3,
        ("frame_generation", "4x") => f.frame_generation >= 4,
        _ => true,
    }
}

#[derive(Debug, Serialize, PartialEq)]
pub struct Listed {
    pub page: &'static str,
    pub group: &'static str,
    pub key: &'static str,
    pub values: Vec<&'static str>,
}

/// The rows and values that work on this card.
pub fn listed(f: &Features) -> Vec<Listed> {
    ROWS.iter()
        .filter(|r| has(f, r.need))
        .map(|r| Listed { page: r.page, group: r.group, key: r.key, values: r.values.iter().copied().filter(|v| value_works(r.key, v, f)).collect() })
        .collect()
}

pub fn known(key: &str, value: &str) -> bool {
    ROWS.iter().any(|r| r.key == key && r.values.contains(&value))
}

/// What a start sends of the choices, those that work on this card: the output size apart, then
/// the `key=value;...` list (`None`: nothing chosen).
pub fn plan(chosen: &BTreeMap<String, String>, f: &Features) -> (Option<String>, Option<String>) {
    let mut size = None;
    let mut pairs = Vec::new();
    for r in ROWS.iter().filter(|r| has(f, r.need)) {
        let Some(value) = chosen.get(r.key).filter(|v| r.values.contains(&v.as_str()) && value_works(r.key, v, f)) else { continue };
        if r.key == RESOLUTION {
            size = Some(value.clone());
            continue;
        }
        pairs.push(format!("{}={value}", r.key));
        // NVIDIA's generator by name: a settings file may still name another maker's.
        if r.key == "frame_generation" && value != "off" {
            pairs.push("frame_generator=dlss".into());
        }
    }
    (size, (!pairs.is_empty()).then(|| pairs.join(";")))
}

/// The part of a start's options that changes what a preparation makes: the screen effects are
/// translated into the shaders.
pub fn prepared_part(start: &str) -> String {
    const SHADERS: [&str; 4] = ["depth_of_field", "vignette", "dark_edges", "heat_haze"];
    start.split(';').filter(|p| p.split_once('=').is_some_and(|(k, _)| SHADERS.contains(&k))).collect::<Vec<_>>().join(";")
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::gpu::{features, Arch, Card};

    fn card(arch: Arch) -> Features {
        let c = Card { arch, feature_level_12: true, mesh_shaders: true, ray_tracing: if arch.rtx() { 11 } else { 0 }, ..Card::default() };
        features(Some(&c), Some(true))
    }
    fn offers(f: &Features, key: &str, value: &str) -> bool {
        listed(f).iter().any(|r| r.key == key && r.values.contains(&value))
    }
    fn chosen(pairs: &[(&str, &str)]) -> BTreeMap<String, String> {
        pairs.iter().map(|(k, v)| ((*k).into(), (*v).into())).collect()
    }

    #[test]
    fn should_list_only_what_the_card_supports() {
        let (rtx30, rtx40, rtx50, gtx) = (card(Arch::Ampere), card(Arch::Ada), card(Arch::Blackwell), card(Arch::TuringGtx));
        assert!(offers(&rtx30, "upscaler", "dlss") && !offers(&rtx30, "upscaler", "fsr"));
        assert!(!listed(&rtx30).iter().any(|r| r.key == "frame_generation"), "no frame generation on RTX 30");
        assert!(offers(&rtx40, "frame_generation", "2x") && !offers(&rtx40, "frame_generation", "4x"));
        assert!(offers(&rtx50, "frame_generation", "4x"));
        assert!(offers(&gtx, "upscaler", "fsr") && !offers(&gtx, "upscaler", "dlss") && !offers(&gtx, "ray_tracing", "full"));
    }

    #[test]
    fn should_know_the_former_names_of_the_picture_profiles() {
        for old in ["series-s-fsr", "1080p-fsr"] {
            assert!(!PICTURES.contains(&old) && PICTURES.contains(&picture_name(old)), "{old}");
        }
        for now in PICTURES {
            assert_eq!(picture_name(now), *now);
        }
    }

    #[test]
    fn should_have_no_row_of_another_maker() {
        for r in ROWS {
            assert!(!r.key.contains("antilag") && !r.key.contains("fsr") && !r.values.contains(&"xess"), "{}", r.key);
        }
    }

    #[test]
    fn should_send_only_what_was_chosen_and_works_here() {
        let picks = chosen(&[("resolution", "1920x1080"), ("upscaler", "dlss"), ("upscaler_mode", "native"), ("frame_generation", "4x"), ("gamma", "99"), ("nope", "1")]);
        assert_eq!(plan(&picks, &card(Arch::Ampere)), (Some("1920x1080".into()), Some("upscaler=dlss;upscaler_mode=native".into())));
        assert_eq!(plan(&picks, &card(Arch::Blackwell)).1.unwrap(), "upscaler=dlss;upscaler_mode=native;frame_generation=4x;frame_generator=dlss");
        assert_eq!(plan(&picks, &card(Arch::Ada)).1.unwrap(), "upscaler=dlss;upscaler_mode=native", "4x is not an RTX 40's");
        assert_eq!(plan(&chosen(&[]), &card(Arch::Ada)), (None, None));
    }

    /// The engine's own table names every key and value offered here.
    #[test]
    fn should_know_only_rows_the_engine_has() {
        let path = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../../engine/crates/bogdy-game/src/settings.rs");
        let Ok(engine) = std::fs::read_to_string(path) else { return };
        for r in ROWS {
            assert!(engine.contains(&format!("\"{}\"", r.key)), "{} is not an engine row", r.key);
        }
        for p in PICTURES {
            assert!(engine.contains(&format!("key: \"{p}\"")), "{p} is not an engine picture profile");
        }
    }
}
