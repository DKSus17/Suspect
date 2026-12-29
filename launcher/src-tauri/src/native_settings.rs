// SPDX-License-Identifier: GPL-3.0-or-later
//! SUSPECT NATIVE's options in this window. They are the lines of its own two files beside the saves, `settings.ini`
//! and `menu_style.ini` (its F1 menu), so there is one store and the last choice wins. A line is replaced in its place,
//! the rest of the file stays as it is, and nothing is written while a game is open: Native keeps the file in memory.
//! The keys and words are those of its `suspect-game/src/settings.rs` (xess is left out: the program has none) and of
//! `panels/f1/extra.rs`. Left out as they do nothing: volumetrics_quality, water_quality, vrs_enabled, desired_fps and
//! the rows nobody reads. global_illumination_quality stops at "high": "ultra" lacks guards Classic has.

use crate::home::Config;
use crate::gpu::{self, Pc};
use crate::home::{self, Home};
use crate::{engine, native};
use serde::{Deserialize, Serialize};
use std::path::{Path, PathBuf};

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
    d("upscaler", "nvidia", "upscaling", &["off", "dlss", "fsr"], "frame_reset", INI, ANY),
    d("upscaler_mode", "nvidia", "upscaling", &["native", "ultra quality", "quality", "balanced", "performance", "ultra performance"], "frame_reset", INI, ANY),
    d("upscaler_sharpening", "nvidia", "upscaling", &["off", "0.1", "0.2", "0.3", "0.4", "0.5", "0.6", "0.7", "0.8", "0.9", "1"], "live", INI, ANY),
    d("upscaler_sharpener", "nvidia", "upscaling", &["rcas", "cas", "nis"], "live", INI, NV),
    d("ray_reconstruction", "nvidia", "upscaling", &["off", "on"], "live", INI, RTX),
    d("rr_raw", "nvidia", "upscaling", &["off", "on"], "restart", INI, RTX),
    d("rr_preset", "nvidia", "upscaling", &["d", "e"], "live", INI, RTX),
    d("dlss_preset", "nvidia", "upscaling", &["k", "j", "m", "l"], "live", INI, RTX),
    d("frame_generation", "nvidia", "fg", &["off", "2x", "3x", "4x", "5x", "6x"], "live", INI, ANY),
    d("frame_generator", "nvidia", "fg", &["dlss", "fsr"], "live", INI, ANY),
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
    // Above low hair glows in sunlight; Classic holds its own there too.
    d("rt_directional_shadows", "graphics", "rt", &["low"], "restart", UNTESTED, ANY),
    d("rt_lod_light_shadows", "graphics", "rt", &["off", "on"], "live", UNTESTED, ANY),
    d("rt_dynamic_shadows", "graphics", "rt", &["off", "on"], "live", UNTESTED, ANY),
    d("global_illumination_quality", "graphics", "rt", &["low", "medium", "high"], "frame_reset", UNTESTED, ANY),
    d("bvh_quality", "graphics", "rt", &["low", "medium", "high", "ultra"], "live", UNTESTED, ANY),
    d("console_preset", "graphics", "picture", &["ps5-pro"], "restart", MENU, ANY),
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
];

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

/// The PS5 Pro profile: the graphics settings the game itself has for that console, which one row has it take in place of the Series X's (Native's
/// `engine/console_preset.rs`). Every other field of the game's settings goes back to the game's own, for a value here would go before that set's. Its
/// rays need ray tracing on. Upscaling, frame generation, latency and what else is not the game's are the player's, and stay.
fn ps5_rows() -> impl Iterator<Item = (&'static Def, &'static str)> {
    DEFS.iter().filter_map(|d| match d.key {
        "console_preset" => Some((d, "ps5-pro")),
        "ray_tracing" => Some((d, "hardware")),
        _ => (d.at == At::Untested).then_some((d, "")),
    })
}

/// Whether the card has so little memory that Native is a Series S on it by itself (its `small_card`): that set needs more than the Series X's.
fn ps5_short(pc: &Pc) -> bool {
    pc.card.as_ref().is_some_and(|c| (1..=8 * 1024 + 512).contains(&c.vram_mb))
}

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
    /// The PS5 Pro profile: whether every option is as it sets it, and whether this card has little memory for it.
    pub ps5_on: bool,
    pub ps5_short: bool,
    /// The window's console is Series S: the profile makes it Series X, which is Classic's picture too.
    pub ps5_x: bool,
    /// This card's frames are generated by FSR, which takes AMD's files (all but the RTX 40 and 50).
    pub fsr_frames: bool,
}

#[derive(Deserialize)]
pub struct Change {
    pub key: String,
    /// "": the game's own.
    pub value: String,
}

fn ini(home: &Home) -> PathBuf {
    native::saves(home).saves.with_file_name("settings.ini")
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

fn on_card(need: Need, pc: &Pc) -> bool {
    match need {
        Need::Any => true,
        Need::Nvidia => pc.card.as_ref().is_some_and(|c| c.vendor == gpu::NVIDIA),
        Need::Rtx => pc.card.as_ref().is_some_and(|c| c.arch.rtx()),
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
    Ok(View {
        path: path.display().to_string(),
        running: !engine::running_game().is_empty(),
        rows,
        ps5_on: !series_s(&Config::load(home)) && said(&menu, "console") != "series-s" && ps5_rows().all(|(d, v)| value(d) == v),
        ps5_x: series_s(&Config::load(home)),
        ps5_short: ps5_short(pc),
        fsr_frames: !pc.card.as_ref().is_some_and(|c| matches!(c.arch, gpu::Arch::Ada | gpu::Arch::Blackwell)),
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
            after = with(&after, &d("console", "", "", &[], "", MENU, ANY), console);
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

fn series_s(cfg: &Config) -> bool {
    engine::picture_of(&cfg.picture).is_some_and(|p| p.0 == "series-s")
}

/// The PS5 Pro profile. It is a Series X: a console of this window's that says otherwise says X from now on.
pub fn ps5(home: &Home, pc: &Pc) -> Result<View, String> {
    idle()?;
    write(home, pc, &ps5_rows().collect::<Vec<_>>(), Some("series-x"))?;
    let mut cfg = Config::load(home);
    if series_s(&cfg) {
        cfg.picture = "series-x".into();
        cfg.save(home)?;
    }
    view(home, pc)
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
    }

    #[test]
    fn every_value_of_the_profile_is_one_of_its_option() {
        for (d, value) in ps5_rows() {
            assert!(value.is_empty() || d.values.contains(&value), "{} = {value}", d.key);
        }
        for (i, d) in DEFS.iter().enumerate() {
            assert!(DEFS.iter().skip(i + 1).all(|o| o.key != d.key), "{} twice", d.key);
        }
    }

    #[test]
    fn nothing_goes_before_what_that_set_has_otherwise_than_the_series_x() {
        // Read in the game's file of its settings, build 1.0.2.1. (The ninth, motion_blur_scale, has no row in this window.)
        for key in [
            "rt_directional_shadows",
            "rt_local_shadows",
            "rt_lod_light_shadows",
            "bvh_quality",
            "global_illumination_quality",
            "shadow_alpha_shadow_quality",
            "directional_shadow_quality",
            "local_shadow_quality",
        ] {
            assert!(ps5_rows().any(|(d, value)| d.key == key && value.is_empty()), "{key}");
        }
    }

    fn empty_home(name: &str) -> Home {
        let home = Home { root: std::env::temp_dir().join(format!("suspect-native-{name}-{}", std::process::id())) };
        let _ = std::fs::remove_dir_all(&home.root);
        std::fs::create_dir_all(ini(&home).parent().unwrap()).unwrap();
        home
    }

    #[test]
    fn the_profile_is_the_games_own_set_and_leaves_what_is_not_the_games_alone() {
        let home = empty_home("profile");
        let (file, menu) = (ini(&home), ini(&home).with_file_name("menu_style.ini"));
        // As the profile before this one left it, with a row the player raised.
        std::fs::write(&file, "[picture]\nupscaler = dlss\nupscaler_mode = quality\nframe_generation = off\nreflex = on\nray_tracing = off\nmotion_blur = off\n\n[untested]\nrt_directional_shadows = low\nlocal_shadow_quality = high\nlighting_quality = ultra\n").unwrap();
        std::fs::write(&menu, "console = series-s\naniso = 8\n").unwrap();
        let pc = Pc::default();
        write(&home, &pc, &ps5_rows().collect::<Vec<_>>(), Some("series-x")).unwrap();
        let (text, menu) = (text(&file).unwrap(), text(&menu).unwrap());
        assert_eq!((said(&menu, "console_preset").as_str(), said(&menu, "console").as_str()), ("ps5-pro", "series-x"));
        assert_eq!(said(&text, "ray_tracing"), "hardware");
        for d in DEFS.iter().filter(|d| d.at == At::Untested) {
            assert_eq!(said(&text, d.key), "", "{}: a row of ours would go before the game's own", d.key);
        }
        for (key, value) in [("upscaler", "dlss"), ("upscaler_mode", "quality"), ("frame_generation", "off"), ("reflex", "on"), ("motion_blur", "off")] {
            assert_eq!(said(&text, key), value, "{key} is the player's");
        }
        assert_eq!(said(&menu, "aniso"), "8");
        let _ = std::fs::remove_dir_all(&home.root);
    }

    #[test]
    fn the_profile_is_on_until_an_option_goes_before_it() {
        let home = empty_home("on");
        let pc = Pc::default();
        assert!(!view(&home, &pc).unwrap().ps5_on);
        write(&home, &pc, &ps5_rows().collect::<Vec<_>>(), Some("series-x")).unwrap();
        assert!(view(&home, &pc).unwrap().ps5_on, "{}", text(&ini(&home)).unwrap());
        // What is not the game's own does not count.
        write(&home, &pc, &[(def("crowd_density"), "50%")], None).unwrap();
        assert!(view(&home, &pc).unwrap().ps5_on);
        write(&home, &pc, &[(def("bvh_quality"), "low")], None).unwrap();
        assert!(!view(&home, &pc).unwrap().ps5_on);
        write(&home, &pc, &[(def("bvh_quality"), ""), (def("console_preset"), "")], None).unwrap();
        assert!(!view(&home, &pc).unwrap().ps5_on);
        assert!(!text(&ini(&home).with_file_name("menu_style.ini")).unwrap().contains("console_preset"));
        let _ = std::fs::remove_dir_all(&home.root);
    }

    #[test]
    fn a_card_that_is_a_series_s_by_itself_is_told() {
        let with = |vram_mb| Pc { card: Some(crate::gpu::Card { vram_mb, ..Default::default() }), ..Pc::default() };
        assert_eq!([0, 6144, 8188, 8192, 10240, 12282].map(|mb| ps5_short(&with(mb))), [false, true, true, true, false, false]);
        assert!(!ps5_short(&Pc::default()));
    }

    #[test]
    fn a_wrong_word_writes_nothing() {
        let home = empty_home("word");
        let pc = Pc::default();
        std::fs::write(ini(&home), "reflex = on\n").unwrap();
        assert!(write(&home, &pc, &[(def("upscaler"), "dlss"), (def("reflex"), "yes")], None).is_err());
        assert_eq!(text(&ini(&home)).unwrap(), "reflex = on\n");
        let _ = std::fs::remove_dir_all(&home.root);
    }

    #[test]
    fn a_second_profile_leaves_the_copy_of_the_players_options_alone() {
        let home = Home { root: std::env::temp_dir().join(format!("suspect-native-copies-{}", std::process::id())) };
        let _ = std::fs::remove_dir_all(&home.root);
        let file = ini(&home);
        std::fs::create_dir_all(file.parent().unwrap()).unwrap();
        std::fs::write(&file, "mine=1\n").unwrap();
        let pc = Pc::default();
        let sets: Vec<_> = ps5_rows().collect();
        write(&home, &pc, &sets, Some("series-x")).unwrap();
        write(&home, &pc, &[(def("bvh_quality"), "low")], None).unwrap();
        write(&home, &pc, &sets, Some("series-x")).unwrap();
        assert_eq!(std::fs::read_to_string(file.with_extension("ini.before-ps5")).unwrap(), "mine=1\n");
        assert!(file.with_extension("ini.before-ps5-2").exists());
        let _ = std::fs::remove_dir_all(&home.root);
    }
}
