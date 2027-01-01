// SPDX-License-Identifier: GPL-3.0-or-later
//! SUSPECT NATIVE's options in this window. They are the lines of its own two files beside the saves, `settings.ini`
//! and `menu_style.ini` (its F1 menu), so there is one store and the last choice wins. A line is replaced in its place,
//! the rest of the file stays as it is, and nothing is written while a game is open: Native keeps the file in memory.
//! The keys and words are those of its `suspect-game/src/settings.rs` (xess and mvfg are there since 3.2.0, 3840x1200 and 3840x1080 since 3.1.1: the page hides them before) and of
//! `panels/f1/extra.rs`. Left out as they do nothing: volumetrics_quality, water_quality, vrs_enabled, desired_fps and
//! the rows nobody reads. global_illumination_quality stops at "high": "ultra" lacks guards Classic has.

use crate::home::Config;
use crate::gpu::{self, Pc};
use crate::home::{self, Home};
use crate::{engine, native};
use serde::{Deserialize, Serialize};
use std::path::{Path, PathBuf};

mod recommended;

#[derive(Clone, Copy, PartialEq)]
enum At {
    Ini,
    Untested,
    Menu,
}

#[derive(Clone, Copy, PartialEq)]
enum Need {
    Any,
    Nvidia,
    Rtx,
}

struct Def {
    key: &'static str,
    page: &'static str,
    section: &'static str,
    values: &'static [&'static str],
    when: &'static str,
    at: At,
    need: Need,
}

const fn d(key: &'static str, page: &'static str, section: &'static str, values: &'static [&'static str], when: &'static str, at: At, need: Need) -> Def {
    Def { key, page, section, values, when, at, need }
}

const INI: At = At::Ini;
const UNTESTED: At = At::Untested;
const MENU: At = At::Menu;
const ANY: Need = Need::Any;
const NV: Need = Need::Nvidia;
const RTX: Need = Need::Rtx;

#[rustfmt::skip]
const DEFS: &[Def] = &[
    d("resolution", "display", "screen", &["5120x2160", "5120x1440", "3840x2400", "3840x2160", "3840x1600", "3840x1200", "3840x1080", "3440x1440", "2560x1600", "2560x1440", "2560x1080", "1920x1200", "1920x1080", "1680x1050", "1664x936", "1280x800", "1280x720"], "restart", INI, ANY),
    d("display_mode", "display", "screen", &["borderless", "windowed"], "live", INI, ANY),
    d("frame_rate", "display", "limits", &["20", "30", "40", "60", "116", "120", "138", "144", "158", "165", "224", "240", "unlimited"], "live", INI, ANY),
    d("sync_interval", "display", "limits", &["1", "2", "3", "4"], "frame_reset", INI, ANY),
    d("pace", "display", "limits", &["off", "auto", "1", "2", "4"], "live", INI, ANY),
    d("tearing", "display", "limits", &["1", "0"], "restart", MENU, ANY),
    d("hdr", "display", "hdr", &["off", "on"], "restart", INI, ANY),
    d("hdr_paper_white", "display", "hdr", &["80", "100", "150", "200", "250", "300", "400", "500"], "restart", MENU, ANY),
    d("hdr_max_nits", "display", "hdr", &["auto", "400", "600", "800", "1000", "1500", "2000", "4000"], "restart", MENU, ANY),
    d("upscaler", "nvidia", "upscaling", &["off", "dlss", "fsr", "xess"], "frame_reset", INI, ANY),
    d("upscaler_mode", "nvidia", "upscaling", &["native", "ultra quality", "quality", "balanced", "performance", "ultra performance"], "frame_reset", INI, ANY),
    d("upscaler_sharpening", "nvidia", "upscaling", &["off", "0.1", "0.2", "0.3", "0.4", "0.5", "0.6", "0.7", "0.8", "0.9", "1"], "live", INI, ANY),
    d("upscaler_sharpener", "nvidia", "upscaling", &["rcas", "cas", "nis"], "live", INI, NV),
    d("ray_reconstruction", "nvidia", "upscaling", &["off", "on"], "live", INI, RTX),
    d("rr_raw", "nvidia", "upscaling", &["off", "on"], "restart", INI, RTX),
    d("rr_preset", "nvidia", "upscaling", &["d", "e"], "live", INI, RTX),
    d("dlss_preset", "nvidia", "upscaling", &["k", "j", "m", "l"], "live", INI, RTX),
    d("frame_generation", "nvidia", "fg", &["off", "2x", "3x", "4x", "5x", "6x"], "live", INI, ANY),
    d("frame_generator", "nvidia", "fg", &["dlss", "fsr", "xess", "mvfg"], "live", INI, ANY),
    d("stay_under_screen", "nvidia", "fg", &["off", "on"], "live", INI, ANY),
    d("reflex", "nvidia", "latency", &["off", "on", "boost"], "live", INI, NV),
    d("frame_warp", "nvidia", "latency", &["off", "on"], "live", INI, RTX),
    d("frame_warp_reach", "nvidia", "latency", &["1.0°", "1.5°", "1.9°", "2.5°", "3.0°", "4.0°"], "live", INI, RTX),
    d("neural_rendering", "nvidia", "neural", &["off", "on"], "live", INI, RTX),
    d("neural_rendering_scale", "nvidia", "neural", &["100%", "75%", "50%"], "live", INI, RTX),
    d("texture_detail", "graphics", "detail", &["full", "1 level down", "2 levels down"], "live", INI, ANY),
    d("sharper_textures", "graphics", "detail", &["off", "on"], "live", INI, ANY),
    d("mip_bias", "graphics", "detail", &["off", "auto", "auto-soft", "0", "-3", "-2.75", "-2.5", "-2.25", "-2", "-1.75", "-1.5", "-1.25", "-1", "-0.75", "-0.5", "-0.25", "0.25", "0.5", "0.75", "1"], "restart", INI, ANY),
    d("aniso", "graphics", "detail", &["16", "8", "4", "2", "0"], "restart", MENU, ANY),
    d("draw_distance", "graphics", "detail", &["20%", "30%", "40%", "50%", "60%", "70%", "80%", "90%", "100%", "125%", "150%"], "live", INI, ANY),
    d("object_detail_distance", "graphics", "detail", &["0.25", "0.5", "0.75", "1", "1.5", "2", "4"], "live", UNTESTED, ANY),
    d("texture_distance_all", "graphics", "detail", &["0.25", "0.5", "0.75", "1", "1.5", "2", "4"], "live", UNTESTED, ANY),
    d("reflection_quality", "graphics", "detail", &["low", "medium", "high", "ultra"], "restart", UNTESTED, ANY),
    d("mirror_quality", "graphics", "detail", &["low", "medium", "high", "ultra"], "frame_reset", UNTESTED, ANY),
    d("water_lighting_quality", "graphics", "detail", &["low", "medium", "high", "ultra"], "frame_reset", UNTESTED, ANY),
    d("water_simulation_quality", "graphics", "detail", &["low", "medium", "high", "ultra"], "frame_reset", UNTESTED, ANY),
    d("volumetrics_lighting_quality", "graphics", "detail", &["low", "medium", "high", "ultra"], "frame_reset", UNTESTED, ANY),
    d("directional_shadow_quality", "graphics", "shadows", &["low", "medium", "high", "ultra"], "frame_reset", UNTESTED, ANY),
    d("local_shadow_quality", "graphics", "shadows", &["low", "medium", "high", "ultra"], "frame_reset", UNTESTED, ANY),
    d("shadow_soft_shadows", "graphics", "shadows", &["low", "medium", "high", "ultra"], "frame_reset", UNTESTED, ANY),
    d("shadow_grass_shadows", "graphics", "shadows", &["low", "medium", "high", "ultra"], "live", UNTESTED, ANY),
    d("ray_tracing", "graphics", "rt", &["hardware", "software", "off"], "restart", INI, ANY),
    d("rt_local_shadows", "graphics", "rt", &["low", "medium", "high", "ultra"], "restart", UNTESTED, ANY),
    // Above low hair could glow with the sun behind it. Native 3.3.0 mends that (`engine/hair_shadow.rs`); Classic does not, and still holds its own at low.
    d("rt_directional_shadows", "graphics", "rt", &["low", "medium", "high", "ultra"], "restart", UNTESTED, ANY),
    d("rt_lod_light_shadows", "graphics", "rt", &["off", "on"], "live", UNTESTED, ANY),
    d("rt_dynamic_shadows", "graphics", "rt", &["off", "on"], "live", UNTESTED, ANY),
    d("global_illumination_quality", "graphics", "rt", &["low", "medium", "high"], "frame_reset", UNTESTED, ANY),
    d("bvh_quality", "graphics", "rt", &["low", "medium", "high", "ultra"], "live", UNTESTED, ANY),
    d("scaling_mode", "graphics", "picture", &["1/1", "1/2", "2/3", "3/4", "4/5", "5/6", "7/8", "9/10", "11/12", "14/15", "29/30"], "restart", INI, ANY),
    d("taa", "graphics", "picture", &["0", "1", "2"], "frame_reset", INI, ANY),
    d("exposure", "graphics", "picture", &["-2.0", "-1.5", "-1.0", "-0.75", "-0.5", "-0.25", "0.0", "+0.25", "+0.5", "+0.75", "+1.0", "+1.5", "+2.0"], "live", INI, ANY),
    d("gamma", "graphics", "picture", &["0", "1", "2", "3", "4", "5", "6", "7", "8", "9", "10", "11", "12", "13", "14", "15", "16", "17", "18", "19", "20", "21", "22", "23", "24", "25", "26", "27", "28", "29", "30"], "live", INI, ANY),
    d("color_temperature", "graphics", "picture", &["-100%", "-80%", "-60%", "-50%", "-40%", "-30%", "-20%", "-10%", "0%", "+10%", "+20%", "+30%", "+40%", "+50%", "+60%", "+80%", "+100%"], "live", INI, ANY),
    d("hud_placement", "graphics", "picture", &["centered", "screen edges"], "live", INI, ANY),
    d("hud_scale", "graphics", "picture", &["50%", "75%", "100%", "125%", "150%"], "live", INI, ANY),
    d("motion_blur", "graphics", "effects", &["off", "on"], "frame_reset", INI, ANY),
    d("depth_of_field", "graphics", "effects", &["off", "on"], "live", INI, ANY),
    d("vignette", "graphics", "effects", &["off", "on"], "live", INI, ANY),
    d("aim_vignette", "graphics", "effects", &["off", "on"], "restart", INI, ANY),
    d("dark_edges", "graphics", "effects", &["off", "on"], "live", INI, ANY),
    d("heat_haze", "graphics", "effects", &["off", "on"], "live", INI, ANY),
    d("lens_flare", "graphics", "effects", &["off", "on"], "live", INI, ANY),
    d("screen_overlay", "graphics", "effects", &["off", "on"], "live", INI, ANY),
    d("weather", "graphics", "effects", &["game", "rain", "varied"], "restart", INI, ANY),
    d("first_person", "graphics", "camera", &["off", "on"], "live", INI, ANY),
    d("first_person_fov", "graphics", "camera", &["70", "71", "72", "73", "74", "75", "76", "77", "78", "79", "80", "81", "82", "83", "84", "85", "86", "87", "88", "89", "90", "91", "92", "93", "94", "95", "96", "97", "98", "99", "100", "101", "102", "103", "104", "105", "106", "107", "108", "109", "110", "111", "112", "113", "114", "115", "116", "117", "118", "119", "120"], "live", INI, ANY),
    d("lighting_quality", "graphics", "raw", &["low", "medium", "high", "ultra"], "live", UNTESTED, ANY),
    d("particle_quality", "graphics", "raw", &["low", "medium", "high", "ultra"], "live", UNTESTED, ANY),
    d("tessellation", "graphics", "raw", &["low", "medium", "high", "ultra"], "live", UNTESTED, ANY),
    d("subsurface_scatter_quality", "graphics", "raw", &["low", "medium", "high", "ultra"], "frame_reset", UNTESTED, ANY),
    d("decal_quality", "graphics", "raw", &["low", "medium", "high", "ultra"], "live", UNTESTED, ANY),
    d("hair_simulation_quality", "graphics", "raw", &["low", "medium", "high", "ultra"], "live", UNTESTED, ANY),
    d("pom_quality", "graphics", "raw", &["low", "medium", "high", "ultra"], "live", UNTESTED, ANY),
    d("texture_streaming_quality", "graphics", "raw", &["low", "medium", "high", "ultra"], "live", UNTESTED, ANY),
    d("deepsurface_quality", "graphics", "raw", &["low", "medium", "high", "ultra"], "frame_reset", UNTESTED, ANY),
    d("fur_display_quality", "graphics", "raw", &["low", "medium", "high", "ultra"], "live", UNTESTED, ANY),
    d("hair_gpu_memory_budget", "graphics", "raw", &["low", "medium", "high", "ultra"], "live", UNTESTED, ANY),
    d("damage_models_enabled", "graphics", "raw", &["off", "on"], "live", UNTESTED, ANY),
    d("decoration_texture_shift", "graphics", "raw", &["0", "1", "2", "3"], "frame_reset", UNTESTED, ANY),
    d("texture_upgrades_a_frame", "graphics", "raw", &["1", "2", "5", "10", "20", "40"], "live", UNTESTED, ANY),
    d("people_texture_limit", "graphics", "raw", &["low", "medium", "high", "ultra"], "live", UNTESTED, ANY),
    d("people_props_texture_limit", "graphics", "raw", &["low", "medium", "high", "ultra"], "live", UNTESTED, ANY),
    d("vehicle_texture_limit", "graphics", "raw", &["low", "medium", "high", "ultra"], "live", UNTESTED, ANY),
    d("weapon_texture_limit", "graphics", "raw", &["low", "medium", "high", "ultra"], "live", UNTESTED, ANY),
    d("vehicle_hd_count", "graphics", "raw", &["0", "1", "2", "3", "4", "6", "8"], "live", UNTESTED, ANY),
    d("shadow_alpha_shadow_quality", "graphics", "raw", &["low", "medium", "high", "ultra"], "live", UNTESTED, ANY),
    d("shadow_alpha_tinted_shadows", "graphics", "raw", &["off", "on"], "live", UNTESTED, ANY),
    d("shadow_long_shadows", "graphics", "raw", &["off", "on"], "live", UNTESTED, ANY),
    d("shadow_particle_shadows", "graphics", "raw", &["off", "on"], "live", UNTESTED, ANY),
    d("water_surface_wave_sim_quality", "graphics", "raw", &["low", "medium", "high", "ultra"], "live", UNTESTED, ANY),
    d("volumetrics_raymarch_resolution_unclamped", "graphics", "raw", &["off", "on"], "frame_reset", UNTESTED, ANY),
    d("map_msaa", "graphics", "raw", &["off", "on"], "live", UNTESTED, ANY),
    d("timecycle_quality", "graphics", "raw", &["low", "medium", "high", "ultra"], "live", UNTESTED, ANY),
    d("directional_screen_space_shadow_quality", "graphics", "raw", &["0", "1", "2", "3"], "live", UNTESTED, ANY),
    d("async_compute_enabled", "graphics", "raw", &["off", "on"], "live", UNTESTED, ANY),
    d("crowd_density", "performance", "world", &["0%", "10%", "25%", "40%", "50%", "65%", "75%", "85%", "100%", "125%", "150%"], "live", INI, ANY),
    d("traffic_density", "performance", "world", &["0%", "10%", "25%", "40%", "50%", "65%", "75%", "85%", "100%", "125%", "150%"], "live", INI, ANY),
    d("card_budget", "performance", "memory", &["4096", "6144", "8192", "10240", "12288", "16384", "20480"], "restart", MENU, ANY),
    d("stream_budget", "performance", "memory", &["2000", "2200", "2500", "3000", "4000", "5000", "6000"], "restart", MENU, ANY),
    d("nvapi_cvv", "performance", "memory", &["off", "on"], "restart", INI, NV),
    d("skip_intro", "performance", "start", &["off", "on", "all"], "live", INI, ANY),
    d("perf_overlay", "performance", "start", &["0", "mini", "1"], "restart", MENU, ANY),
    // On the Mods page, with 3.2.0 or later: one before it does not read them. "0" leaves the keys alone.
    d("mod_keys", "mods", "keys", &["1", "0"], "restart", MENU, ANY),
    d("f10_key", "mods", "keys", &["1", "0"], "restart", MENU, ANY),
    d("pc_controls", "mods", "keys", &["truekeys", "suspect", "external"], "restart", MENU, ANY),
];

/// The console, which has no row: the cards of [`CONSOLES`] and the recommendation write it.
static CONSOLE: Def = d("console", "", "", &["series-s", "series-x"], "restart", MENU, ANY);

/// Keys Native has renamed: a line with the former one is the option's all the same.
const RENAMED: &[(&str, &str)] = &[
    ("draw_scale", "draw_distance"),
    ("lod_scale", "object_detail_distance"),
    ("tex_lod_scale_global", "texture_distance_all"),
    ("max_tex_upgrades_per_frame", "texture_upgrades_a_frame"),
    ("decoration_resolution_shift", "decoration_texture_shift"),
    ("ped_max_texture_quality", "people_texture_limit"),
    ("ped_prop_max_texture_quality", "people_props_texture_limit"),
    ("vehicle_max_texture_quality", "vehicle_texture_limit"),
    ("weapon_max_texture_quality", "weapon_texture_limit"),
];

/// The "PS5 Pro" preset of Classic (`presets.rs`, `builtin("ps5_pro", ..)`), in Native's words. What Native lacks is
/// left out: RT Ultra and the hair's own shadows. Lamp and bulb shadows go to "high" (Classic's are "medium");
/// sun shadows by rays stay "low". `""`: the option goes back to the game's own, as Classic's preset resets it.
const PS5_PRO: &[(&str, &str)] = &[
    ("upscaler", "dlss"),
    ("upscaler_mode", "balanced"),
    ("upscaler_sharpening", "off"),
    ("ray_reconstruction", "on"),
    ("rr_raw", "on"),
    ("rr_preset", ""),
    ("dlss_preset", ""),
    ("frame_generation", "2x"),
    ("frame_generator", ""),
    ("reflex", "boost"),
    ("texture_detail", ""),
    ("mip_bias", ""),
    ("aniso", ""),
    ("stream_budget", ""),
    ("card_budget", ""),
    ("object_detail_distance", ""),
    ("texture_distance_all", ""),
    ("ray_tracing", "hardware"),
    ("rt_local_shadows", ""),
    ("rt_directional_shadows", "low"),
    ("rt_lod_light_shadows", "on"),
    ("rt_dynamic_shadows", "on"),
    ("bvh_quality", "ultra"),
    ("global_illumination_quality", "high"),
    ("reflection_quality", "high"),
    ("mirror_quality", "high"),
    ("directional_shadow_quality", "high"),
    ("local_shadow_quality", "high"),
    ("shadow_soft_shadows", "high"),
    ("directional_screen_space_shadow_quality", "2"),
    ("shadow_alpha_shadow_quality", "high"),
    ("shadow_alpha_tinted_shadows", "on"),
    ("shadow_grass_shadows", "high"),
    ("shadow_long_shadows", "on"),
    ("shadow_particle_shadows", "on"),
    ("lighting_quality", "high"),
    ("particle_quality", "high"),
    ("subsurface_scatter_quality", "high"),
    ("tessellation", "high"),
    ("decal_quality", "high"),
    ("deepsurface_quality", "high"),
    ("fur_display_quality", "high"),
    ("hair_gpu_memory_budget", "high"),
    ("hair_simulation_quality", "high"),
    ("pom_quality", "high"),
    ("damage_models_enabled", "on"),
    ("decoration_texture_shift", "0"),
    ("texture_upgrades_a_frame", "20"),
    ("texture_streaming_quality", "high"),
    ("people_texture_limit", "ultra"),
    ("people_props_texture_limit", "ultra"),
    ("vehicle_texture_limit", "ultra"),
    ("weapon_texture_limit", "high"),
    ("vehicle_hd_count", "2"),
    ("volumetrics_lighting_quality", "medium"),
    ("volumetrics_raymarch_resolution_unclamped", "on"),
    ("water_lighting_quality", "high"),
    ("water_simulation_quality", "high"),
    ("water_surface_wave_sim_quality", "high"),
    ("map_msaa", "on"),
    ("timecycle_quality", "medium"),
    ("async_compute_enabled", "off"),
    ("frame_rate", "unlimited"),
    ("motion_blur", "on"),
    ("first_person", "off"),
    ("scaling_mode", "1/1"),
];

/// What stays as the player has it on a card without DLSS: how FSR upscales and which frames are made, chosen for that card and its screen.
const PS5_OWN: [&str; 4] = ["upscaler_mode", "upscaler_sharpening", "frame_generation", "frame_generator"];

/// The consoles by themselves, each with the ray tracing that Native's F1 has for it in its presets (`f1/base/rig.rs`: "off" in all of
/// Series S's; "hardware" in Series X's whole one). Those presets set the output size too, which here stays the player's.
const CONSOLES: [(&str, &str); 2] = [("series-s", "off"), ("series-x", "hardware")];

#[derive(Serialize, Debug)]
pub struct Row {
    pub id: &'static str,
    pub page: &'static str,
    pub section: &'static str,
    /// The words it takes, as Native's file has them.
    pub choices: Vec<String>,
    /// "" where the file says nothing or `default`.
    pub value: String,
    /// "live", "frame_reset" or "restart": as in Classic's rows.
    pub when: &'static str,
}

#[derive(Serialize, Debug)]
pub struct View {
    pub path: String,
    /// A game is open: the files are shown, and not written.
    pub running: bool,
    pub rows: Vec<Row>,
    /// The PS5 Pro profile: whether every option is as it sets it, and whether its raw reflections may not fit the card.
    pub ps5_on: bool,
    pub ps5_short: bool,
    /// The window's console is Series S: the profile makes it Series X, which is Classic's picture too.
    pub ps5_x: bool,
    /// Which of [`CONSOLES`] is on by itself; "" for neither, or as a part of the PS5 Pro profile.
    pub console: &'static str,
    /// The window's console is Series X: Series S makes it that, which is Classic's picture too.
    pub s_x: bool,
    /// What Series S brings `resolution` down to; "" where it stays.
    pub s_size: &'static str,
    /// This card has no frame generation of NVIDIA's by itself (all but the RTX 40 and 50): FSR's is used, which takes AMD's files.
    pub fsr_frames: bool,
    /// The player's MFG Unlocker goes to Native (`native::unlocker`), which loads it only where `streamline`.
    pub unlocker: bool,
    pub unlocker_off: bool,
    /// More than 2x is NVIDIA's by way of Streamline, as far as the options say. (Never on an RTX 40, which stays at 2x there.)
    pub streamline: bool,
    /// More than 2x on an RTX 40, since 3.2.0: "on", by the engine's own unlock; "off", it stays at 2x; "vsync", it does for the
    /// sync interval alone. "" where another maker's unlocker is there, whose number nobody knows, and on any other card.
    pub rtx40: &'static str,
    /// Both files as they were before "Reset all", of this window or of F1, are kept: [`undo_reset`] puts them back.
    pub undo: bool,
    /// What is kept is from before [`recommend`] instead.
    pub undo_recommended: bool,
    /// What [`recommend`] would change; none where there is no card to go by.
    pub recommended: Option<Vec<recommended::Pick>>,
}

#[derive(Serialize, Deserialize, Clone, Debug, PartialEq)]
pub struct Change {
    pub key: String,
    /// "": the game's own.
    pub value: String,
}

pub(crate) fn ini(home: &Home) -> PathBuf {
    native::saves(home).saves.with_file_name("settings.ini")
}

/// Native's two files.
fn files(home: &Home) -> [PathBuf; 2] {
    let path = ini(home);
    [path.with_file_name("menu_style.ini"), path]
}

/// Where a file is kept as it was before "Reset all": the names that Native's F1 menu gives them too (its `panels/f1/tools.rs`).
fn before_reset(path: &Path) -> PathBuf {
    path.with_extension("ini.before-reset")
}

/// The first line of the kept menu's file when it is from before [`recommend`], and at its end the window's own console where that changed too: it is
/// in neither of the files. F1's reset writes the file anew, and with it the line is gone.
const MARK: &str = "; before the recommended options ";

/// The window's console and the menu's file itself, of a kept file with [`MARK`].
fn marked(kept: &[u8]) -> Option<(&str, &[u8])> {
    let rest = kept.strip_prefix(MARK.as_bytes())?;
    let end = rest.iter().position(|b| *b == b'\n')?;
    Some((std::str::from_utf8(&rest[..end]).ok()?, &rest[end + 1..]))
}

/// Puts a kept file back. An empty one stands for none.
fn put(path: &Path, is: &[u8]) -> Result<(), String> {
    if !is.is_empty() {
        return home::write_atomic(path, is);
    }
    match std::fs::remove_file(path) {
        Err(e) if e.kind() != std::io::ErrorKind::NotFound => Err(format!("{}: {e}", path.display())),
        _ => Ok(()),
    }
}

/// A file's text; "" where there is none. One that cannot be read as text is an error, so that it is not written over.
fn text(path: &Path) -> Result<String, String> {
    match std::fs::read_to_string(path) {
        Ok(text) => Ok(text),
        Err(e) if e.kind() == std::io::ErrorKind::NotFound => Ok(String::new()),
        Err(e) => Err(format!("{}: {e}", path.display())),
    }
}

/// The key and value of a `key = value` line, the key as it is named now.
fn entry(line: &str) -> Option<(&str, &str)> {
    let t = line.trim_start_matches('\u{feff}').trim();
    if t.starts_with([';', '#', '[']) {
        return None;
    }
    let (key, value) = t.split_once('=')?;
    let key = key.trim();
    let key = RENAMED.iter().find(|(old, _)| *old == key).map_or(key, |r| r.1);
    Some((key, value.split([';', '#']).next().unwrap_or("").trim()))
}

/// What a file says of an option; "" for the game's own.
fn said(text: &str, key: &str) -> String {
    let value = text.lines().filter_map(entry).filter(|(k, v)| *k == key && !v.is_empty()).map(|(_, v)| v).last().unwrap_or("");
    if value.eq_ignore_ascii_case("default") { String::new() } else { value.to_ascii_lowercase() }
}

/// A switch of the menu's file, as Native reads it; none where it is left to Native.
fn yes_or_no(menu: &str, key: &str) -> Option<bool> {
    match said(menu, key).as_str() {
        "1" | "on" | "true" | "yes" => Some(true),
        "0" | "off" | "false" | "no" => Some(false),
        _ => None,
    }
}

/// Whether the player turned the MFG Unlocker off: in Native's own menu, or in Classic's options while that menu says nothing.
pub(crate) fn unlocker_off(home: &Home, cfg: &Config) -> bool {
    let menu = text(&ini(home).with_file_name("menu_style.ini")).unwrap_or_default();
    let classic = || crate::carry::document(home, cfg).is_ok_and(|doc| crate::settings::find("graphics.mfg_unlocker").is_some_and(|d| d.read(&doc) == "off"));
    yes_or_no(&menu, "mfg_unlocker").map_or_else(classic, |on| !on)
}

/// The text with the option at `value`: its last line replaced, or a new one at the end of its section (as Native's own
/// `settings/file.rs` does it). In the menu's file the game's own is no line at all.
fn with(text: &str, def: &Def, value: &str) -> String {
    let bom = if text.starts_with('\u{feff}') { "\u{feff}" } else { "" };
    let newline = if text.contains("\r\n") { "\r\n" } else { "\n" };
    let mut lines: Vec<String> = text.trim_start_matches('\u{feff}').lines().map(str::to_owned).collect();
    let is_it = |l: &String| entry(l).is_some_and(|(k, _)| k == def.key);
    if def.at == At::Menu && value.is_empty() {
        lines.retain(|l| !is_it(l));
    } else {
        let line = format!("{} = {}", def.key, if value.is_empty() { "default" } else { value });
        let header = if def.at == At::Untested { "[untested]" } else { "[picture]" };
        match lines.iter().rposition(is_it) {
            Some(i) => lines[i] = line,
            // The file says nothing of it, which is the game's own already.
            None if value.is_empty() => return text.to_owned(),
            None if def.at == At::Menu => lines.push(line),
            None => match lines.iter().position(|l| l.trim() == header) {
                Some(start) => {
                    let end = lines[start + 1..].iter().position(|l| l.trim().starts_with('[')).map_or(lines.len(), |n| start + 1 + n);
                    let after = (start + 1..end).rev().find(|&i| entry(&lines[i]).is_some()).unwrap_or(start);
                    lines.insert(after + 1, line);
                }
                None => lines.extend([header.to_string(), line]),
            },
        }
    }
    let mut out = format!("{bom}{}", lines.join(newline));
    if !lines.is_empty() {
        out.push_str(newline);
    }
    out
}

/// (Of the card Native draws with: an NVIDIA one that is second to a Radeon or an Arc does none of it.)
fn on_card(need: Need, pc: &Pc) -> bool {
    match need {
        Need::Any => true,
        Need::Nvidia => pc.card_for(true).is_some_and(|c| c.vendor == gpu::NVIDIA),
        Need::Rtx => pc.card_for(true).is_some_and(|c| c.arch.rtx()),
    }
}

/// The profile's words for this card: FSR upscales where there is no DLSS, and what is NVIDIA's alone is left out. There [`PS5_OWN`] goes by the
/// player's `settings` too, unless they name DLSS.
fn ps5_for<'a>(pc: &'a Pc, settings: &'a str) -> impl Iterator<Item = (&'static Def, &'static str)> + 'a {
    let dlss = on_card(Need::Rtx, pc);
    PS5_PRO.iter().filter_map(move |&(key, value)| {
        let def = DEFS.iter().find(|d| d.key == key)?;
        let value = if key == "upscaler" && !dlss { "fsr" } else { value };
        let own = if dlss || !PS5_OWN.contains(&key) { String::new() } else { said(settings, key) };
        (on_card(def.need, pc) && (own.is_empty() || own.starts_with("dlss"))).then_some((def, value))
    })
}

/// What Series S makes of the player's `resolution`: Native has no more there than 1920x1080, or than 2560x1440 with DLSS (above that it
/// stops as it starts: its `f1/base/rig.rs`). "" where it can be.
fn size_on_s(home: &Home, pc: &Pc, settings: &str) -> &'static str {
    let size = said(settings, "resolution");
    let Some((w, h)) = size.split_once('x').and_then(|(w, h)| Some((w.trim().parse::<u32>().ok()?, h.trim().parse::<u32>().ok()?))) else { return "" };
    let dlss = || on_card(Need::Rtx, pc) && matches!(said(settings, "upscaler").as_str(), "" | "dlss" | "dlss-rr") && pc.card_for(true).is_some_and(|c| native::files(home, c.arch).dlss);
    if w <= 1920 && h <= 1080 {
        ""
    } else if !dlss() {
        "1920x1080"
    } else if w <= 2560 && h <= 1440 {
        ""
    } else {
        "2560x1440"
    }
}

pub fn view(home: &Home, pc: &Pc) -> Result<View, String> {
    let path = ini(home);
    let (settings, menu) = (text(&path)?, text(&path.with_file_name("menu_style.ini"))?);
    let value = |d: &Def| said(if d.at == At::Menu { &menu } else { &settings }, d.key);
    let rows = DEFS
        .iter()
        .filter(|d| on_card(d.need, pc))
        .map(|d| {
            let value = value(d);
            let mut choices: Vec<String> = d.values.iter().map(|v| v.to_string()).collect();
            // A word the player wrote by hand is shown as it is.
            if !value.is_empty() && !choices.contains(&value) {
                choices.push(value.clone());
            }
            Row { id: d.key, page: d.page, section: d.section, choices, value, when: d.when }
        })
        .collect();
    let picture = engine::picture_of(&Config::load(home).picture).map_or("", |p| p.0);
    let console = if picture.is_empty() { said(&menu, "console") } else { picture.into() };
    let ps5_on = picture != "series-s" && said(&menu, "console") != "series-s" && ps5_for(pc, &settings).all(|(d, v)| value(d) == v);
    let s_size = size_on_s(home, pc, &settings);
    let arch = pc.card_for(true).map(|c| c.arch);
    let ada = arch == Some(gpu::Arch::Ada);
    // Who paces the frames, as Native has it (its `render/streamline.rs`, `stays_out`): by its name Streamline goes with Frame Warp too.
    let backend = said(&menu, "fg_backend");
    let named = matches!(backend.as_str(), "streamline" | "sl");
    // (Its `render/mfg.rs`, `on` and `begins`; the sync interval's words are 1 to 4.)
    let unlock = yes_or_no(&menu, "mfg_unlocker");
    let unlocked = ada && !named && (unlock == Some(true) || yes_or_no(&menu, "force_mfg_rtx40") == Some(true));
    let rtx40 = if !ada {
        ""
    } else if unlocked {
        "on"
    } else if crate::mods::others_unlocker(home) {
        ""
    } else if named || unlock == Some(false) || !native::since(home, "v3.2.0") {
        // (Before 3.2.0 it is on only by the player's word.)
        "off"
    } else if matches!(said(&settings, "sync_interval").as_str(), "1" | "2" | "3" | "4") {
        "vsync"
    } else {
        "on"
    };
    Ok(View {
        recommended: recommended::changes(pc, &console, &settings),
        undo_recommended: bytes(&before_reset(&files(home)[0])).is_ok_and(|kept| kept.is_some_and(|k| marked(&k).is_some())),
        path: path.display().to_string(),
        running: !engine::running_game().is_empty(),
        rows,
        ps5_on,
        ps5_x: picture == "series-s",
        console: CONSOLES.iter().find(|(c, rays)| !ps5_on && *c == console && said(&settings, "ray_tracing") == *rays && (*c != "series-s" || s_size.is_empty())).map_or("", |c| c.0),
        s_x: picture == "series-x",
        s_size,
        ps5_short: crate::settings::raw_reflections_short(pc),
        fsr_frames: !matches!(arch, Some(gpu::Arch::Ada | gpu::Arch::Blackwell)),
        unlocker: native::unlocker(home, &Config::load(home), pc).is_some(),
        unlocker_off: unlocker_off(home, &Config::load(home)),
        // (An RTX 40 has 2x from it, and more from Native itself: that the page counts, which knows the number.)
        streamline: !unlocked && backend != "suspect" && said(&settings, "upscaler") != "off" && (named || said(&settings, "frame_warp") != "on"),
        rtx40,
        undo: files(home).iter().any(|p| before_reset(p).is_file()),
    })
}

/// Writes the lines, each file once. Nothing is written when one of the words is not the option's. With a `console` it is the profile, which takes
/// the place of all the player chose: what was there is kept beside it first.
fn write(home: &Home, pc: &Pc, sets: &[(&Def, &str)], console: Option<&str>) -> Result<(), String> {
    if let Some((d, v)) = sets.iter().find(|(d, v)| !v.is_empty() && !d.values.iter().any(|w| w == v)) {
        return Err(format!("{}: {v}", d.key));
    }
    let path = ini(home);
    // A new install's own first line (Ray Reconstruction) before there is a file.
    native::first_settings(home, pc);
    for (path, menu) in [(path.clone(), false), (path.with_file_name("menu_style.ini"), true)] {
        let before = text(&path)?;
        let mut after = sets.iter().filter(|(d, _)| (d.at == At::Menu) == menu).fold(before.clone(), |t, (d, v)| with(&t, d, v));
        if let Some(console) = console.filter(|_| menu) {
            after = with(&after, &CONSOLE, console);
        }
        if after != before {
            if console.is_some() && !before.is_empty() {
                // A copy of its own each time: the first one is of the player's options, a later one may be of the profile.
                let kept = (1..)
                    .map(|n| path.with_extension(if n == 1 { "ini.before-ps5".to_string() } else { format!("ini.before-ps5-{n}") }))
                    .find(|p| !p.exists())
                    .unwrap_or_default();
                home::write_atomic(&kept, before.as_bytes()).map_err(|e| format!("{}: {e}", kept.display()))?;
            }
            home::write_atomic(&path, after.as_bytes()).map_err(|e| format!("{}: {e}", path.display()))?;
        }
    }
    Ok(())
}

fn idle() -> Result<(), String> {
    if engine::running_game().is_empty() { Ok(()) } else { Err("busy".into()) }
}

pub fn change(home: &Home, pc: &Pc, changes: &[Change]) -> Result<View, String> {
    idle()?;
    let sets = changes
        .iter()
        .map(|c| DEFS.iter().find(|d| d.key == c.key).map(|d| (d, c.value.as_str())).ok_or_else(|| format!("unknown option: {}", c.key)))
        .collect::<Result<Vec<_>, _>>()?;
    write(home, pc, &sets, None)?;
    view(home, pc)
}

/// A file as it is; `None` where there is none.
fn bytes(path: &Path) -> Result<Option<Vec<u8>>, String> {
    match std::fs::read(path) {
        Ok(bytes) => Ok(Some(bytes)),
        Err(e) if e.kind() == std::io::ErrorKind::NotFound => Ok(None),
        Err(e) => Err(format!("{}: {e}", path.display())),
    }
}

/// Makes the two `copies` what `is` says. They are of one moment, or an undo would mix two resets: both are written in full beside their places
/// before either takes it, and where the second cannot, the first is again what it was (`now`).
fn keep(copies: &[PathBuf; 2], is: &[Option<Vec<u8>>; 2], now: &[Option<Vec<u8>>; 2]) -> Result<(), String> {
    let new = copies.each_ref().map(|copy| copy.with_extension("before-reset-new"));
    let place = |at: usize| match &is[at] {
        Some(_) => std::fs::rename(&new[at], &copies[at]),
        None if copies[at].exists() => std::fs::remove_file(&copies[at]),
        None => Ok(()),
    };
    let written = new.iter().zip(is).try_for_each(|(new, is)| is.as_ref().map_or(Ok(()), |is| home::write_atomic(new, is)));
    let mut first = false;
    let done =
        written.and_then(|()| (0..2).try_for_each(|at| place(at).map(|()| first = true).map_err(|e| format!("{}: {e}", copies[at].display()))));
    if done.is_err() {
        for new in &new {
            let _ = std::fs::remove_file(new);
        }
        if first {
            let _ = match &now[0] {
                Some(now) => home::write_atomic(&copies[0], now),
                None => std::fs::remove_file(&copies[0]).map_err(|e| e.to_string()),
            };
        }
    }
    done
}

/// Every option back to the game's own, those that are not for this card too; the rest of both files stays. Both are kept as they were
/// first, unless nothing is set. `nvapi_cvv` stays as F1's own reset leaves it: without it Native does not start on some PCs. So do the
/// keys left to the player's mods, which are on another page.
pub fn reset(home: &Home, pc: &Pc) -> Result<View, String> {
    idle()?;
    let [menu, settings] = files(home);
    let (menu_text, settings_text) = (text(&menu)?, text(&settings)?);
    let set = |d: &&Def| !said(if d.at == At::Menu { &menu_text } else { &settings_text }, d.key).is_empty();
    let sets: Vec<_> = DEFS.iter().filter(|d| d.key != "nvapi_cvv" && d.page != "mods").filter(set).map(|d| (d, "")).collect();
    if !sets.is_empty() {
        let was = [bytes(&menu)?, bytes(&settings)?];
        write_kept(home, pc, &sets, was)?;
    }
    view(home, pc)
}

/// Writes the lines once both files are kept for [`undo_reset`] as `was` says: all of it or nothing.
fn write_kept(home: &Home, pc: &Pc, sets: &[(&Def, &str)], was: [Option<Vec<u8>>; 2]) -> Result<(), String> {
    let [menu, settings] = files(home);
    let now = [bytes(&menu)?.unwrap_or_default(), bytes(&settings)?.unwrap_or_default()];
    let copies = [before_reset(&menu), before_reset(&settings)];
    let older = [bytes(&copies[0])?, bytes(&copies[1])?];
    keep(&copies, &was, &older)?;
    write(home, pc, sets, None).inspect_err(|_| {
        // Half done: back to what the player had, or the next reset would keep the half as theirs.
        for (path, now) in [(&menu, &now[0]), (&settings, &now[1])] {
            let _ = put(path, now);
        }
        // Nothing was changed, so what an undo brings back is still what the one before this one kept.
        let _ = keep(&copies, &older, &was);
    })
}

/// "Recommended for your PC": the changes [`View::recommended`] shows. Both files are kept first, in the place of those of the last reset, and the
/// window's own console with them.
pub fn recommend(home: &Home, pc: &Pc) -> Result<View, String> {
    idle()?;
    // As `write` has it: what is kept is with it.
    native::first_settings(home, pc);
    let seen = view(home, pc)?;
    let picks = seen.recommended.as_deref().unwrap_or_default();
    let sets: Vec<_> = picks.iter().filter_map(|p| Some((std::iter::once(&CONSOLE).chain(DEFS).find(|d| d.key == p.id)?, p.value))).collect();
    if sets.is_empty() {
        return Ok(seen);
    }
    let mut cfg = Config::load(home);
    // (As in `profile`: a console of this window's goes before the file's.)
    let console = picks.iter().find(|p| p.id == CONSOLE.key && engine::picture_of(&cfg.picture).is_some_and(|c| c.0 != p.value)).map(|p| p.value);
    let [menu, settings] = files(home);
    let mut kept = format!("{MARK}{}\n", console.map_or("", |_| cfg.picture.as_str())).into_bytes();
    kept.extend(bytes(&menu)?.unwrap_or_default());
    let was = [Some(kept), Some(bytes(&settings)?.unwrap_or_default())];
    write_kept(home, pc, &sets, was)?;
    if let Some(console) = console {
        cfg.picture = console.into();
        cfg.save(home)?;
    }
    view(home, pc)
}

/// Both files as they were before the last reset or [`recommend`]. What was changed since is gone, which the window says before it asks for this.
pub fn undo_reset(home: &Home, pc: &Pc) -> Result<View, String> {
    idle()?;
    let kept: Vec<_> = files(home).into_iter().map(|p| (before_reset(&p), p)).filter(|(kept, _)| kept.is_file()).collect();
    if kept.is_empty() {
        return Err("settings_no_undo".into());
    }
    let mut picture = String::new();
    for (kept, path) in &kept {
        let bytes = std::fs::read(kept).map_err(|e| format!("{}: {e}", kept.display()))?;
        let (console, bytes) = marked(&bytes).unwrap_or(("", &bytes[..]));
        picture.push_str(console);
        put(path, bytes)?;
    }
    if !picture.is_empty() {
        let mut cfg = Config::load(home);
        cfg.picture = picture;
        cfg.save(home)?;
    }
    for (kept, _) in &kept {
        let _ = std::fs::remove_file(kept);
    }
    view(home, pc)
}

/// What goes in a file for another player: how the game looks. Not what is of a PC or of its player, as with Classic's codes: the screen, the
/// memory, DLSS 5 and the keys.
fn shared(d: &Def) -> bool {
    !matches!(d.page, "display" | "mods") && !matches!(d.section, "memory" | "neural")
}

/// The options as lines for another player. Only the words of [`DEFS`] are in it: one the player wrote by hand could say anything.
fn share_text(home: &Home, pc: &Pc) -> Result<String, String> {
    let (settings, menu) = (text(&ini(home))?, text(&ini(home).with_file_name("menu_style.ini"))?);
    let mut out = String::from("; Suspect Native settings. In the launcher: Graphics > Share these settings > Open a file.\r\n");
    for d in DEFS.iter().filter(|d| shared(d) && on_card(d.need, pc)) {
        let value = said(if d.at == At::Menu { &menu } else { &settings }, d.key);
        if value.is_empty() || d.values.contains(&value.as_str()) {
            out += &format!("{} = {}\r\n", d.key, if value.is_empty() { "default" } else { value.as_str() });
        }
    }
    Ok(out)
}

/// Writes them where the player says, but not over Native's own files.
pub fn share_save(home: &Home, pc: &Pc, to: &Path) -> Result<(), String> {
    if to.parent().zip(ini(home).parent()).is_some_and(|(a, b)| crate::elsewhere::same(a, b)) {
        return Err("share_file_own".into());
    }
    home::write_atomic(to, share_text(home, pc)?.as_bytes())
}

/// What another player's file would change here. Nothing is written: the window shows it, and `change` does it.
#[derive(Serialize, Debug, PartialEq)]
pub struct Shared {
    pub changes: Vec<Change>,
    /// Options that stay as they are because of this card.
    pub kept: Vec<&'static str>,
    /// Lines that are no option here, have a word it does not take, or are not shared.
    pub left: usize,
}

/// A file of settings is a few pages.
const SHARE_MOST: u64 = 64 << 10;

pub fn share_read(home: &Home, pc: &Pc, from: &Path) -> Result<Shared, String> {
    use std::io::Read;
    if !std::fs::symlink_metadata(from).map_err(|_| "import_gone")?.is_file() {
        return Err("share_file_none".into());
    }
    let mut bytes = Vec::new();
    std::fs::File::open(from).and_then(|f| f.take(SHARE_MOST + 1).read_to_end(&mut bytes)).map_err(|_| "import_read")?;
    if bytes.len() as u64 > SHARE_MOST {
        return Err("import_large".into());
    }
    share_look(home, pc, &String::from_utf8(bytes).map_err(|_| "import_broken")?)
}

/// The file is a stranger's: of it only the options that are shared count, each with a word of its own.
fn share_look(home: &Home, pc: &Pc, theirs: &str) -> Result<Shared, String> {
    let (settings, menu) = (text(&ini(home))?, text(&ini(home).with_file_name("menu_style.ini"))?);
    let keys: std::collections::BTreeSet<&str> = theirs.lines().filter_map(entry).map(|(key, _)| key).collect();
    let mut out = Shared { changes: Vec::new(), kept: Vec::new(), left: 0 };
    let mut any = false;
    for key in keys {
        let value = said(theirs, key);
        let Some(d) = DEFS.iter().find(|d| d.key == key && shared(d) && (value.is_empty() || d.values.contains(&value.as_str()))) else {
            out.left += 1;
            continue;
        };
        any = true;
        if value == said(if d.at == At::Menu { &menu } else { &settings }, d.key) {
            continue;
        }
        if on_card(d.need, pc) && (value != "dlss" || on_card(Need::Rtx, pc)) {
            out.changes.push(Change { key: d.key.into(), value });
        } else {
            out.kept.push(d.key);
        }
    }
    if any { Ok(out) } else { Err("share_file_none".into()) }
}

/// Writes a profile and its console. A console of this window's that says otherwise says the same from now on.
fn profile(home: &Home, pc: &Pc, sets: &[(&Def, &str)], console: &str) -> Result<View, String> {
    write(home, pc, sets, Some(console))?;
    let mut cfg = Config::load(home);
    if engine::picture_of(&cfg.picture).is_some_and(|p| p.0 != console) {
        cfg.picture = console.into();
        cfg.save(home)?;
    }
    view(home, pc)
}

/// The PS5 Pro profile, which is a Series X.
pub fn ps5(home: &Home, pc: &Pc) -> Result<View, String> {
    idle()?;
    let settings = text(&ini(home))?;
    profile(home, pc, &ps5_for(pc, &settings).collect::<Vec<_>>(), "series-x")
}

/// One of [`CONSOLES`]. The player's other options stay, and the output size but where Series S has none that large.
pub fn console(home: &Home, pc: &Pc, which: &str) -> Result<View, String> {
    idle()?;
    let (console, rays) = CONSOLES.into_iter().find(|c| c.0 == which).ok_or_else(|| format!("unknown console: {which}"))?;
    let size = if console == "series-s" { size_on_s(home, pc, &text(&ini(home))?) } else { "" };
    let sets: Vec<_> = DEFS.iter().filter_map(|d| match d.key {
        "ray_tracing" => Some((d, rays)),
        "resolution" if !size.is_empty() => Some((d, size)),
        _ => None,
    }).collect();
    profile(home, pc, &sets, console)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn def(key: &str) -> &'static Def {
        DEFS.iter().find(|d| d.key == key).unwrap()
    }

    #[test]
    fn a_line_is_replaced_in_its_place_and_the_rest_stays() {
        let before = "\u{feff}; mine\r\n[picture]\r\nupscaler = off ; why\r\n\r\n[untested]\r\nlod_scale = 2\r\n";
        let after = with(before, def("upscaler"), "dlss");
        assert_eq!(after, "\u{feff}; mine\r\n[picture]\r\nupscaler = dlss\r\n\r\n[untested]\r\nlod_scale = 2\r\n");
        assert_eq!(said(&after, "object_detail_distance"), "2");
        assert!(with(&after, def("object_detail_distance"), "4").ends_with("[untested]\r\nobject_detail_distance = 4\r\n"));
        // Back to the game's own: said so where there is a line, and nothing is added where there is none.
        assert!(with(&after, def("upscaler"), "").contains("upscaler = default"));
        assert_eq!(with(&after, def("reflex"), ""), after);
        assert!(with(&after, def("reflex"), "on").contains("upscaler = dlss\r\nreflex = on\r\n"));
        // The menu's file has no `default`: the line goes.
        assert_eq!(with("language = es\naniso = 8\n", def("aniso"), ""), "language = es\n");
        assert_eq!(with("", def("aniso"), "8"), "aniso = 8\n");
        // What the Mods page writes, as SUSPECT NATIVE's `begin.rs` reads it.
        let keys = [("mod_keys", "0"), ("f10_key", "0"), ("pc_controls", "external")].iter().fold("aniso = 8\n".to_string(), |t, (k, v)| with(&t, def(k), v));
        assert_eq!(keys, "aniso = 8\nmod_keys = 0\nf10_key = 0\npc_controls = external\n");
        assert_eq!(with(&keys, def("f10_key"), ""), "aniso = 8\nmod_keys = 0\npc_controls = external\n");
    }

    #[test]
    fn xess_frame_generation_does_not_select_an_upscaler() {
        let generator = def("frame_generator");
        assert!(generator.values.contains(&"xess"));
        let file = with("[picture]\nupscaler = fsr\nframe_generation = 2x\n", generator, "xess");
        assert_eq!(said(&file, "frame_generator"), "xess");
        assert_eq!(said(&file, "upscaler"), "fsr");
        assert_eq!(said(&file, "frame_generation"), "2x");
    }

    #[test]
    fn every_value_of_the_profile_is_one_of_its_option() {
        for (key, value) in PS5_PRO {
            assert!(value.is_empty() || def(key).values.contains(value), "{key} = {value}");
        }
        for (i, d) in DEFS.iter().enumerate() {
            assert!(DEFS.iter().skip(i + 1).all(|o| o.key != d.key), "{} twice", d.key);
        }
    }

    #[test]
    fn the_profile_is_written_and_then_seen_and_a_wrong_word_writes_nothing() {
        let home = Home { root: std::env::temp_dir().join(format!("suspect-native-settings-{}", std::process::id())) };
        let _ = std::fs::remove_dir_all(&home.root);
        std::fs::create_dir_all(ini(&home).parent().unwrap()).unwrap();
        let pc = Pc::default();
        let sets: Vec<_> = ps5_for(&pc, "").collect();
        write(&home, &pc, &sets, Some("series-x")).unwrap();
        let seen = view(&home, &pc).unwrap();
        assert!(seen.ps5_on, "{}", text(&ini(&home)).unwrap());
        // Without an NVIDIA card: FSR, and none of NVIDIA's rows.
        assert_eq!(seen.rows.iter().find(|r| r.id == "upscaler").unwrap().value, "fsr");
        assert!(seen.rows.iter().all(|r| r.id != "rr_raw"));
        let before = text(&ini(&home)).unwrap();
        assert!(write(&home, &pc, &[(def("upscaler"), "dlss"), (def("reflex"), "yes")], None).is_err());
        assert_eq!(text(&ini(&home)).unwrap(), before);
        let _ = std::fs::remove_dir_all(&home.root);
    }

    #[test]
    fn without_dlss_the_profile_leaves_the_quality_and_the_frames_the_player_chose() {
        let of = |vendor, arch| Pc { native_card: Some(gpu::Card { vendor, arch, ..Default::default() }), ..Pc::default() };
        let (radeon, rtx) = (of(gpu::AMD, gpu::Arch::default()), of(gpu::NVIDIA, gpu::Arch::Ada));
        let sets = |pc: &Pc, settings: &str| ps5_for(pc, settings).map(|(d, v)| (d.key, v)).filter(|s| PS5_OWN.contains(&s.0)).collect::<Vec<_>>();
        let all = [("upscaler_mode", "balanced"), ("upscaler_sharpening", "off"), ("frame_generation", "2x"), ("frame_generator", "")];
        assert_eq!(sets(&radeon, ""), all);
        let chosen = "[picture]\nupscaler = off\nupscaler_mode = quality\nupscaler_sharpening = default\nframe_generation = off\n";
        assert_eq!(sets(&radeon, chosen), [("upscaler_sharpening", "off"), ("frame_generator", "")]);
        // What an NVIDIA card before this one left.
        assert_eq!(sets(&radeon, "[picture]\nframe_generator = dlss\n"), all);
        assert_eq!(sets(&rtx, chosen), all);
        assert_eq!(ps5_for(&radeon, chosen).count() + 2, ps5_for(&radeon, "").count(), "the rest is the same");
        assert!(ps5_for(&radeon, chosen).any(|(d, v)| (d.key, v) == ("upscaler", "fsr")), "the profile upscales");
    }

    #[test]
    fn a_console_changes_itself_its_ray_tracing_and_a_size_it_cannot_make() {
        let s = crate::home::scratch::Scratch::new("native-consoles");
        let home = &s.0;
        let (file, menu) = (ini(home), ini(home).with_file_name("menu_style.ini"));
        std::fs::create_dir_all(file.parent().unwrap()).unwrap();
        let card = Some(gpu::Card { vendor: gpu::NVIDIA, arch: gpu::Arch::Ampere, ..Default::default() });
        let rtx = Pc { card: card.clone(), native_card: card.clone(), ..Pc::default() };
        // The same card, second to the Radeon that draws.
        let second = Pc { card, native_card: Some(gpu::Card { vendor: gpu::AMD, vram_mb: 16_384, ..Default::default() }), ..Pc::default() };
        let read = |p: &Path| std::fs::read_to_string(p).unwrap();
        let mine = "[picture]\nresolution = 3440x1440\nupscaler = dlss\nmotion_blur = off\n";
        std::fs::write(&file, mine).unwrap();
        std::fs::write(&menu, "language = es\n").unwrap();
        Config { picture: "series-s-upscaled".into(), ..Config::default() }.save(home).unwrap();
        // Series X takes any size.
        assert!(!view(home, &rtx).unwrap().s_x);
        let seen = console(home, &rtx, "series-x").unwrap();
        assert_eq!((seen.console, seen.ps5_x, seen.s_x, Config::load(home).picture.as_str()), ("series-x", false, true, "series-x"));
        assert_eq!(read(&file), format!("{mine}ray_tracing = hardware\n"));
        assert_eq!(read(&menu), "language = es\nconsole = series-x\n");
        assert_eq!(read(&file.with_extension("ini.before-ps5")), mine, "a copy first, as with the PS5 Pro profile");
        // Series S as large as it can: with DLSS, whose file is there, and without.
        assert_eq!(seen.s_size, "1920x1080");
        let dlss = native::dir(home).join("dlss").join("nvngx_dlss.dll");
        std::fs::create_dir_all(dlss.parent().unwrap()).unwrap();
        std::fs::write(&dlss, b"MZ").unwrap();
        for (pc, size, upscaler, then) in [(&rtx, "3440x1440", "dlss", "2560x1440"), (&rtx, "2560x1440", "default", ""), (&rtx, "2560x1440", "fsr", "1920x1080"), (&second, "2560x1440", "default", "1920x1080"), (&Pc::default(), "2560x1440", "default", "1920x1080"), (&Pc::default(), "1664x936", "off", ""), (&rtx, "default", "off", "")] {
            std::fs::write(&file, format!("[picture]\nresolution = {size}\nupscaler = {upscaler}\n")).unwrap();
            assert_eq!(view(home, pc).unwrap().s_size, then, "{size} {upscaler}");
            let seen = console(home, pc, "series-s").unwrap();
            assert_eq!((seen.console, seen.s_size), ("series-s", ""));
            assert_eq!(read(&file), format!("[picture]\nresolution = {}\nupscaler = {upscaler}\nray_tracing = off\n", if then.is_empty() { size } else { then }));
        }
        assert_eq!((read(&menu).as_str(), Config::load(home).picture.as_str()), ("language = es\nconsole = series-s\n", "series-s"));
        assert!(console(home, &rtx, "series-z").is_err());
        // Nor has that PC the rows of NVIDIA's, or its words in the PS5 Pro profile.
        let rows = |pc: &Pc| view(home, pc).unwrap().rows.iter().any(|r| ["reflex", "ray_reconstruction"].contains(&r.id));
        assert!(rows(&rtx) && !rows(&second));
        let seen = ps5(home, &second).unwrap();
        assert!(seen.ps5_on && !seen.ps5_short && said(&read(&file), "upscaler") == "fsr" && said(&read(&file), "reflex").is_empty());
    }

    #[test]
    fn changing_the_upscaler_preserves_generation_and_the_generator() {
        let s = crate::home::scratch::Scratch::new("native-upscaler");
        let home = &s.0;
        std::fs::create_dir_all(ini(home).parent().unwrap()).unwrap();
        let pc = Pc::default();
        for (generation, generator) in [("off", "fsr"), ("2x", "xess")] {
            write(home, &pc, &[(def("frame_generation"), generation), (def("frame_generator"), generator)], None).unwrap();
            for choice in ["fsr", "xess", ""] {
                write(home, &pc, &[(def("upscaler"), choice)], None).unwrap();
                let seen = view(home, &pc).unwrap();
                for (key, value) in [("upscaler", choice), ("frame_generation", generation), ("frame_generator", generator)] {
                    assert_eq!(seen.rows.iter().find(|r| r.id == key).unwrap().value, value, "{key}");
                }
            }
        }
    }

    /// Who generates the frames where the player leaves it open, for what the page says of it; and MVFG by its word in the file.
    #[test]
    fn the_view_says_what_generates_on_this_card() {
        let s = crate::home::scratch::Scratch::new("native-generates");
        let home = &s.0;
        let dll = home.root.join("MFGUnlocker.dll");
        std::fs::create_dir_all(ini(home).parent().unwrap()).unwrap();
        std::fs::write(&dll, b"MZ").unwrap();
        native::install(home, &dll, "v3.2.0").unwrap();
        let card = |arch| Some(gpu::Card { vendor: gpu::NVIDIA, arch, ..Default::default() });
        let look = |arch| view(home, &Pc { card: card(arch), native_card: card(arch), ..Pc::default() }).unwrap();
        let says = |arch| {
            let v = look(arch);
            (v.fsr_frames, v.unlocker, v.rtx40, v.streamline)
        };
        let (ampere, ada, blackwell) = (gpu::Arch::Ampere, gpu::Arch::Ada, gpu::Arch::Blackwell);
        assert_eq!([ampere, ada, blackwell].map(says), [(true, false, "", true), (false, false, "on", true), (false, false, "", true)]);
        Config { mfg_unlocker: dll.display().to_string(), ..Config::default() }.save(home).unwrap();
        assert_eq!([ampere, ada].map(says), [(true, true, "", true), (false, false, "on", true)]);
        // Of two cards, the one Native draws with counts, not Classic's.
        for (classic, native) in [(ampere, ada), (ada, ampere), (ampere, blackwell)] {
            let v = view(home, &Pc { card: card(classic), native_card: card(native), ..Pc::default() }).unwrap();
            assert_eq!((v.fsr_frames, v.unlocker, v.rtx40, v.streamline), says(native), "{native:?} beside {classic:?}");
        }
        // What keeps Streamline out, and the player's word in Native's own menu.
        let menu = ini(home).with_file_name("menu_style.ini");
        for (settings, own, streamline, rtx40, off) in [
            ("frame_warp = on", "", false, "on", false),
            ("frame_warp = on", "fg_backend = streamline", true, "off", false),
            ("upscaler = off", "", false, "on", false),
            ("", "fg_backend = suspect", false, "on", false),
            // (Native takes this word for the automatic one.)
            ("", "fg_backend = ngx", true, "on", false),
            ("", "mfg_unlocker = 0", true, "off", true),
            ("", "mfg_unlocker = 0\nforce_mfg_rtx40 = 1", true, "on", true),
            // With VSync it does not come on by itself; the player's word counts more.
            ("sync_interval = 1", "", true, "vsync", false),
            ("sync_interval = default", "", true, "on", false),
            ("sync_interval = 2", "mfg_unlocker = 1", true, "on", false),
            ("sync_interval = 1", "mfg_unlocker = 0", true, "off", true),
            ("sync_interval = 1", "fg_backend = streamline", true, "off", false),
        ] {
            std::fs::write(ini(home), settings).unwrap();
            std::fs::write(&menu, own).unwrap();
            assert_eq!((look(ampere).streamline, look(ada).rtx40, look(ampere).unlocker_off, look(ampere).unlocker), (streamline, rtx40, off, !off), "{settings} {own}");
            // The same for an RTX 40, but where the player's word has Native make its pictures at 2x too.
            let by_word = own.contains("mfg_unlocker = 1") || own.contains("force_mfg_rtx40 = 1");
            assert_eq!(look(ada).streamline, streamline && !by_word, "{settings} {own}");
        }
        std::fs::remove_file(&menu).unwrap();
        std::fs::write(ini(home), "").unwrap();
        let native = native::dir(home);
        for (file, rtx40) in [
            (native.join("winmm.dll"), ""),
            (home.mods().join("MFG-Unlocker.asi"), ""),
            (home.mods().join("winmm.dll"), ""),
            (native.join("native").join("mods").join("mfg_unlock.dll"), ""),
            (home.mods().join("MFGUnlocker.ini"), "on"),
            (home.mods().join("ViceHook.dll"), "on"),
        ] {
            std::fs::create_dir_all(file.parent().unwrap()).unwrap();
            std::fs::write(&file, b"MZ").unwrap();
            assert_eq!(look(ada).rtx40, rtx40, "another maker's may be at work: {}", file.display());
            std::fs::remove_file(&file).unwrap();
        }
        write(home, &Pc::default(), &[(def("frame_generator"), "mvfg")], None).unwrap();
        assert_eq!(said(&text(&ini(home)).unwrap(), "frame_generator"), "mvfg");
        // One before 3.2.0 unlocks nothing by itself.
        native::install(home, &dll, "v3.1.1").unwrap();
        assert_eq!(look(ada).rtx40, "off");
        std::fs::write(&menu, "mfg_unlocker = 1").unwrap();
        assert_eq!(look(ada).rtx40, "on");
    }

    #[test]
    fn a_shared_file_has_nothing_of_the_pc_and_brings_only_known_words() {
        let s = crate::home::scratch::Scratch::new("native-share");
        let home = &s.0;
        let (file, menu) = (ini(home), ini(home).with_file_name("menu_style.ini"));
        std::fs::create_dir_all(file.parent().unwrap()).unwrap();
        let card = |vendor, arch| Pc { native_card: Some(gpu::Card { vendor, arch, ..Default::default() }), ..Pc::default() };
        let (rtx, radeon) = (card(gpu::NVIDIA, gpu::Arch::Ada), card(gpu::AMD, gpu::Arch::default()));
        std::fs::write(&file, "[picture]\nresolution = 3840x2160\nupscaler = dlss\nreflex = boost\nneural_rendering = on\nmotion_blur = C:\\Users\\Me\nnote = C:\\Users\\Me\n[untested]\nlod_scale = 2\n").unwrap();
        std::fs::write(&menu, "aniso = 8\ncard_budget = 8192\npc_controls = external\n").unwrap();
        let theirs = share_text(home, &rtx).unwrap();
        for line in ["upscaler = dlss", "reflex = boost", "object_detail_distance = 2", "aniso = 8", "vignette = default"] {
            assert!(theirs.lines().any(|l| l == line), "{line}");
        }
        assert!(!theirs.contains("Users"));
        for not in ["motion_blur", "resolution", "neural_rendering", "card_budget", "pc_controls", "note"] {
            assert!(!theirs.lines().any(|l| l.starts_with(&format!("{not} "))), "{not}");
        }
        assert_eq!(share_look(home, &rtx, &theirs).unwrap(), Shared { changes: vec![], kept: vec![], left: 0 });
        assert_eq!(share_save(home, &rtx, &file).unwrap_err(), "share_file_own");
        let to = home.root.join("mine.ini");
        share_save(home, &rtx, &to).unwrap();

        // Another player's PC, with a Radeon and options of its own.
        std::fs::write(&file, "[picture]\nvignette = off\nmotion_blur = off\n").unwrap();
        std::fs::write(&menu, "").unwrap();
        let look = share_read(home, &radeon, &to).unwrap();
        let of = |key: &str, value: &str| Change { key: key.into(), value: value.into() };
        assert_eq!(look, Shared { changes: vec![of("aniso", "8"), of("object_detail_distance", "2"), of("vignette", "")], kept: vec!["reflex", "upscaler"], left: 0 });
        // What is not an option, not one of its words, or not for sharing is left out.
        let look = share_look(home, &radeon, "[picture]\nvignette = on\ngamma = ..\\..\\x\nresolution = 1280x720\nmod_keys = 0\nrun = calc.exe\n").unwrap();
        assert_eq!((look.changes, look.left), (vec![of("vignette", "on")], 4));
        for nothing in ["", "hello", "run = calc.exe", "gamma = 99"] {
            assert_eq!(share_look(home, &radeon, nothing).unwrap_err(), "share_file_none", "{nothing}");
        }
        std::fs::write(&to, vec![b' '; SHARE_MOST as usize + 1]).unwrap();
        assert_eq!(share_read(home, &radeon, &to).unwrap_err(), "import_large");
        std::fs::write(&to, [b'a', b'=', 0xff]).unwrap();
        assert_eq!(share_read(home, &radeon, &to).unwrap_err(), "import_broken");
        assert_eq!(share_read(home, &radeon, &home.root).unwrap_err(), "share_file_none");
    }

    #[test]
    fn a_second_profile_leaves_the_copy_of_the_players_options_alone() {
        let home = Home { root: std::env::temp_dir().join(format!("suspect-native-copies-{}", std::process::id())) };
        let _ = std::fs::remove_dir_all(&home.root);
        let file = ini(&home);
        std::fs::create_dir_all(file.parent().unwrap()).unwrap();
        std::fs::write(&file, "mine=1\n").unwrap();
        let pc = Pc::default();
        let sets: Vec<_> = ps5_for(&pc, "").collect();
        write(&home, &pc, &sets, Some("series-x")).unwrap();
        write(&home, &pc, &[(def("upscaler"), "")], None).unwrap();
        write(&home, &pc, &sets, Some("series-x")).unwrap();
        assert_eq!(std::fs::read_to_string(file.with_extension("ini.before-ps5")).unwrap(), "mine=1\n");
        assert!(file.with_extension("ini.before-ps5-2").exists());
        let _ = std::fs::remove_dir_all(&home.root);
    }

    #[test]
    fn a_reset_leaves_the_games_own_and_its_undo_brings_both_files_back() {
        let home = Home { root: std::env::temp_dir().join(format!("suspect-native-reset-{}", std::process::id())) };
        let _ = std::fs::remove_dir_all(&home.root);
        let [menu, settings] = files(&home);
        std::fs::create_dir_all(settings.parent().unwrap()).unwrap();
        let pc = Pc::default();
        // Nothing is set: nothing is written, and there is nothing to undo.
        assert!(!reset(&home, &pc).unwrap().undo);
        assert!(!settings.exists() && !menu.exists());
        assert_eq!(undo_reset(&home, &pc).unwrap_err(), "settings_no_undo");
        // `rr_raw` has no row here (this PC has no RTX card), and is reset all the same.
        let mine = "\u{feff}; mine\r\n[picture]\r\nhdr = on ; why\r\nrr_raw = on\r\nnvapi_cvv = on\r\ngamma = default ; as it is\r\n[untested]\r\nlod_scale = 2\r\nother = 5\r\n";
        let looks = "language = es\naniso = 8\nconsole = series-x\npc_controls = external\n";
        std::fs::write(&settings, mine).unwrap();
        std::fs::write(&menu, looks).unwrap();
        let seen = reset(&home, &pc).unwrap();
        assert!(seen.undo && seen.rows.iter().all(|r| r.value.is_empty() || r.page == "mods"));
        assert_eq!(
            std::fs::read_to_string(&settings).unwrap(),
            "\u{feff}; mine\r\n[picture]\r\nhdr = default\r\nrr_raw = default\r\nnvapi_cvv = on\r\ngamma = default ; as it is\r\n[untested]\r\nobject_detail_distance = default\r\nother = 5\r\n"
        );
        assert_eq!(std::fs::read_to_string(&menu).unwrap(), "language = es\nconsole = series-x\npc_controls = external\n");
        // A second one finds nothing to reset and leaves what the first one kept.
        assert!(reset(&home, &pc).unwrap().undo);
        assert!(!undo_reset(&home, &pc).unwrap().undo);
        assert_eq!((std::fs::read_to_string(&settings).unwrap().as_str(), std::fs::read_to_string(&menu).unwrap().as_str()), (mine, looks));
        // One that stops halfway, with the second file in another program's hands, changes nothing: its copies stay the player's own.
        #[cfg(windows)]
        {
            use std::os::windows::fs::OpenOptionsExt;
            let held = std::fs::OpenOptions::new().read(true).share_mode(1).open(&menu).unwrap();
            assert!(reset(&home, &pc).is_err());
            assert_eq!(std::fs::read_to_string(&settings).unwrap(), mine);
            drop(held);
            reset(&home, &pc).unwrap();
            assert_eq!(std::fs::read_to_string(before_reset(&settings)).unwrap(), mine);
            undo_reset(&home, &pc).unwrap();
        }
        // A menu's file that was not there at the reset has no copy of an earlier one beside it.
        std::fs::write(before_reset(&menu), "aniso = 2\n").unwrap();
        std::fs::remove_file(&menu).unwrap();
        reset(&home, &pc).unwrap();
        assert!(before_reset(&settings).is_file() && !before_reset(&menu).exists());
        let _ = std::fs::remove_dir_all(&home.root);
    }

    #[test]
    fn a_reset_whose_copies_cannot_be_kept_leaves_the_pair_of_the_one_before() {
        let home = Home { root: std::env::temp_dir().join(format!("suspect-native-pair-{}", std::process::id())) };
        let _ = std::fs::remove_dir_all(&home.root);
        let [menu, settings] = files(&home);
        std::fs::create_dir_all(settings.parent().unwrap()).unwrap();
        let pc = Pc::default();
        let read = |path: &Path| std::fs::read_to_string(path).unwrap();
        let set = |hdr: &str, aniso: &str| {
            std::fs::write(&settings, hdr).unwrap();
            std::fs::write(&menu, aniso).unwrap();
        };
        let (old, new) = (("[picture]\nhdr = on\n", "aniso = 8\n"), ("[picture]\nhdr = off\n", "aniso = 4\n"));
        set(old.0, old.1);
        assert!(reset(&home, &pc).unwrap().undo);
        set(new.0, new.1);
        let nothing_changed = || {
            assert_eq!((read(&before_reset(&settings)).as_str(), read(&before_reset(&menu)).as_str()), old, "the copies are of the first reset");
            assert_eq!((read(&settings).as_str(), read(&menu).as_str()), new, "and nothing is reset");
            let left = std::fs::read_dir(settings.parent().unwrap()).unwrap().flatten().filter(|f| f.path().is_file()).count();
            assert_eq!(left, 4, "nothing else is left beside them");
        };
        // The second copy cannot be written.
        let taken = before_reset(&settings).with_extension("before-reset-new");
        std::fs::create_dir(&taken).unwrap();
        assert!(reset(&home, &pc).is_err());
        nothing_changed();
        std::fs::remove_dir(&taken).unwrap();
        // It is written, and cannot take its place: another program has the older one.
        #[cfg(windows)]
        {
            use std::os::windows::fs::OpenOptionsExt;
            let held = std::fs::OpenOptions::new().read(true).share_mode(1).open(before_reset(&settings)).unwrap();
            assert!(reset(&home, &pc).is_err());
            nothing_changed();
            drop(held);
            // The copies are kept, and a file cannot be reset.
            let held = std::fs::OpenOptions::new().read(true).share_mode(1).open(&menu).unwrap();
            assert!(reset(&home, &pc).is_err());
            nothing_changed();
            drop(held);
            // Nor are the copies mixed when the earlier ones cannot be put back then.
            let copies = [before_reset(&menu), before_reset(&settings)];
            let (older, was) = (copies.each_ref().map(|c| bytes(c).unwrap()), [bytes(&menu).unwrap(), bytes(&settings).unwrap()]);
            keep(&copies, &was, &older).unwrap();
            let held = std::fs::OpenOptions::new().read(true).share_mode(1).open(&copies[1]).unwrap();
            assert!(keep(&copies, &older, &was).is_err());
            drop(held);
            assert_eq!(copies.each_ref().map(|c| bytes(c).unwrap()), was);
            keep(&copies, &older, &was).unwrap();
            nothing_changed();
        }
        undo_reset(&home, &pc).unwrap();
        assert_eq!((read(&settings).as_str(), read(&menu).as_str()), old);
        let _ = std::fs::remove_dir_all(&home.root);
    }
}
