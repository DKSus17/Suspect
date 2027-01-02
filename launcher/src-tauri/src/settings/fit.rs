// SPDX-License-Identifier: GPL-3.0-or-later
//! What an option can do on this PC and beside the other options: the window says it at the option, which stays
//! there to be chosen. What the upscaling and frame generation choices give is the engine's own answer
//! (`settings::effective`), not repeated here.

use super::{find, override_of};
use crate::gpu::{Arch, Card, Pc, NVIDIA};
use serde::Serialize;
use suspect_settings_core::pipeline::raw_reflections_may_not_fit;
use suspect_settings_core::toml::{parse_tolerant_bool, UnifiedDoc};

/// NVIDIA's options that need an RTX card. A name that ends in `*` stands for every option that begins so.
const RTX: &[&str] = &[
    "graphics.dlss_preset",
    "graphics.ray_reconstruction",
    "graphics.rr_*",
    "graphics.dlss_nr*",
    "graphics.fg_camera",
    "suspect.neural_rendering_*",
];
const RAY_TRACING: &[&str] = &["graphics.rt_*", "suspect.ray_tracing", "suspect.host_ray_tracing", "raw_block.rt_*", "raw_block.bvh_quality"];

type While = (&'static str, &'static [&'static str]);

const NO_HDR: &[While] = &[("display.hdr", &["off"]), ("suspect.hdr_with_windows", &["off"])];
const NOT_VANILLA: &[While] = &[("display.hdr_tonemap", &["off", "renodrt", "renodx", "psychov", "aces", "dice", "reinhard"])];
const NO_WARP: &[While] = &[("graphics.latency_mode", &["off", "reflex", "reflex_boost"])];

/// Options that do nothing while others have one of these words (all of those named together).
const IDLE: &[(&str, &[While])] = &[
    ("graphics.upscaler_mode", &[("graphics.upscaler", &["off"])]),
    ("graphics.dlss_preset", &[("graphics.upscaler", &["off", "fsr", "dittosr", "xess"])]),
    ("graphics.ray_reconstruction", &[("graphics.upscaler", &["off", "fsr", "dittosr", "xess"])]),
    ("graphics.rr_mode", &[("graphics.ray_reconstruction", &["off"])]),
    // FSR sharpens with its own filter, and without an upscaler nothing sharpens.
    ("graphics.sharpen_mode", &[("graphics.upscaler", &["off", "fsr"])]),
    ("graphics.sharpen_mode", &[("graphics.sharpening", &["0"])]),
    ("graphics.sharpening", &[("graphics.upscaler", &["off"])]),
    ("graphics.scaling_mode", &[("graphics.upscaler", &["dlss", "fsr", "dittosr", "xess"])]),
    // The two write the same distance; the one the title has a field for goes first.
    ("graphics.view_distance", &[("graphics.lod_scale", &["0.25", "0.5", "0.75", "1", "1.5", "2", "4"])]),
    ("graphics.fg_backend", &[("graphics.fg_multiplier", &["off"])]),
    ("graphics.fg_camera", &[("graphics.fg_multiplier", &["off"])]),
    ("graphics.fg_multiplier", &[("graphics.fg_backend", &["off"])]),
    ("graphics.frame_warp_with_fg", NO_WARP),
    ("suspect.frame_warp_reach", NO_WARP),
    ("graphics.motion_blur_*", &[("graphics.motion_blur", &["off"])]),
    ("graphics.dlss_nr_*", &[("graphics.dlss_nr", &["off"])]),
    ("suspect.neural_rendering_*", &[("graphics.dlss_nr", &["off"])]),
    ("graphics.aniso_16", &[("suspect.anisotropy", &["2x", "4x", "8x", "16x"])]),
    ("graphics.rt_*", &[("suspect.host_ray_tracing", &["off"])]),
    ("raw_block.rt_*", &[("suspect.host_ray_tracing", &["off"])]),
    ("raw_block.bvh_quality", &[("suspect.host_ray_tracing", &["off"])]),
    ("suspect.ray_tracing", &[("suspect.host_ray_tracing", &["off"])]),
    ("display.hdr_tonemap", NO_HDR),
    ("display.hdr_peak_nits", NO_HDR),
    ("display.hdr_paper_white", NO_HDR),
    ("display.hdr_brightness", NO_HDR),
    ("suspect.game_hdr_*", NO_HDR),
    ("suspect.game_hdr_*", NOT_VANILLA),
    ("controls.keyboard_driving", &[("controls.kbm_enabled", &["off"])]),
    ("controls.preset", &[("controls.kbm_enabled", &["off"])]),
    ("controls.ds_haptics_gain", &[("controls.ds_haptics", &["off"])]),
    // The title's own colours come with the triggers' effects; one chosen for the bar does not.
    ("controls.ds_lightbar", &[("controls.ds_triggers", &["off"]), ("suspect.ds_lightbar_color", &["game"])]),
    ("controls.ds_trigger_*", &[("controls.ds_triggers", &["off"])]),
    ("suspect.ds_strength_*", &[("controls.ds_triggers", &["off"])]),
    ("controls.ds_speaker_gain", &[("controls.ds_speaker", &["off"])]),
    ("controls.ds_police_radio", &[("controls.ds_speaker", &["off"])]),
    ("suspect.ds_lightbar_color", &[("controls.ds_lightbar", &["off"])]),
    ("suspect.native_*_key", &[("suspect.native_actions", &["off"])]),
    ("suspect.native_wheel", &[("suspect.native_actions", &["off"])]),
    ("achievements.toasts", &[("achievements.enabled", &["off"])]),
    ("achievements.progress_toasts", &[("achievements.enabled", &["off"])]),
    ("achievements.sound", &[("achievements.enabled", &["off"])]),
    ("achievements.position", &[("achievements.toasts", &["off"])]),
    ("achievements.volume", &[("achievements.sound", &["off"])]),
];

fn is(pattern: &str, id: &str) -> bool {
    match pattern.split_once('*') {
        Some((head, tail)) => id.len() >= head.len() + tail.len() && id.starts_with(head) && id.ends_with(tail),
        None => pattern == id,
    }
}

/// Why the option does nothing on this card: "rtx" (it needs an RTX card), "ray_tracing" (one with ray tracing),
/// "nvidia" (one of NVIDIA's), "native" (this card does it by itself) or "" (it works, or the card is not known).
pub fn on_card(id: &str, pc: &Pc) -> &'static str {
    let Some(card) = &pc.card else { return "" };
    let any = |all: &[&str]| all.iter().any(|p| is(p, id));
    if any(RTX) && !pc.features.dlss {
        "rtx"
    } else if any(RAY_TRACING) && !pc.features.ray_tracing {
        "ray_tracing"
    } else if id == "graphics.nvapi_cvv" && card.vendor != NVIDIA {
        "nvidia"
    } else if id == "graphics.mfg_unlocker" && card.arch == Arch::Blackwell {
        "native"
    } else if id == "graphics.mfg_unlocker" && !pc.features.dlss {
        "rtx"
    } else {
        ""
    }
}

/// The part of the card's memory the engine goes by with these options, in MiB (`suspect-gpu` `cardmem`): the least of
/// what Windows gives a program and the player's own limits; 0 where nothing is known of it.
pub(super) fn budget(card: &Card, doc: &UnifiedDoc) -> u64 {
    let figure = |id: &str| find(id).and_then(|d| d.read(doc).parse::<u64>().ok()).unwrap_or(0);
    // Without Windows' own figure: a program gets some nine tenths of the card's.
    let given = if card.budget_mb > 0 { card.budget_mb } else { card.vram_mb * 9 / 10 };
    let limit = card.vram_mb * figure("graphics.vram_limit") / 100;
    [given, limit, figure("graphics.card_budget")].into_iter().filter(|mib| *mib > 0).min().unwrap_or(0)
}

/// Whether the engine may leave the option off for want of the card's memory, while the rest works: the raw reflections
/// ([`raw_reflections_may_not_fit`] says when). `false` where the card is not known, or does not do them anyway.
pub fn short_of_memory(id: &str, pc: &Pc, doc: &UnifiedDoc) -> bool {
    if id != "graphics.rr_raw" || !on_card(id, pc).is_empty() {
        return false;
    }
    let [shares, beside] =
        ["SUSPECT_ALIAS_SHARE", "SUSPECT_RR_RAW_SHARED_POOL"].map(|var| override_of(doc, var).and_then(|word| parse_tolerant_bool(&word)));
    pc.card.as_ref().is_some_and(|card| raw_reflections_may_not_fit(budget(card, doc), shares, beside, false))
}

/// The option, with its word now, that keeps this one from doing anything.
pub fn idle(id: &str, doc: &UnifiedDoc) -> Option<(String, String)> {
    let word = |other: &str| find(other).map(|d| d.read(doc)).unwrap_or_default();
    let stopped = |all: &[While]| all.iter().all(|(other, words)| words.contains(&word(other).as_str()));
    let (_, all) = IDLE.iter().find(|(p, all)| is(p, id) && stopped(all))?;
    let (other, _) = all.first()?;
    Some((other.to_string(), word(other)))
}

/// A screen of this PC, by the name `display.monitor` takes.
#[derive(Serialize, Clone, Debug, PartialEq)]
pub struct Monitor {
    pub device: String,
    pub width: u32,
    pub height: u32,
    pub primary: bool,
}

pub fn monitors() -> Vec<Monitor> {
    use windows::core::{BOOL, PCWSTR};
    use windows::Win32::Foundation::{LPARAM, RECT};
    use windows::Win32::Graphics::Gdi::{EnumDisplayMonitors, EnumDisplaySettingsW, GetMonitorInfoW, DEVMODEW, ENUM_CURRENT_SETTINGS, HDC, HMONITOR, MONITORINFOEXW};
    const PRIMARY: u32 = 1;
    unsafe extern "system" fn each(monitor: HMONITOR, _: HDC, _: *mut RECT, list: LPARAM) -> BOOL {
        // SAFETY: `list` is the vector of the caller below, alive through the enumeration; both structures say their size.
        unsafe {
            let list = &mut *(list.0 as *mut Vec<Monitor>);
            let mut info = MONITORINFOEXW::default();
            info.monitorInfo.cbSize = size_of::<MONITORINFOEXW>() as u32;
            if GetMonitorInfoW(monitor, (&raw mut info).cast()).as_bool() {
                let name = &info.szDevice;
                let len = name.iter().position(|&c| c == 0).unwrap_or(name.len());
                let mut mode = DEVMODEW { dmSize: size_of::<DEVMODEW>() as u16, ..Default::default() };
                let _ = EnumDisplaySettingsW(PCWSTR(name.as_ptr()), ENUM_CURRENT_SETTINGS, &mut mode);
                list.push(Monitor { device: String::from_utf16_lossy(&name[..len]), width: mode.dmPelsWidth, height: mode.dmPelsHeight, primary: info.monitorInfo.dwFlags & PRIMARY != 0 });
            }
        }
        true.into()
    }
    let mut list: Vec<Monitor> = Vec::new();
    // SAFETY: the callback only writes to `list`, which outlives the call.
    unsafe {
        let _ = EnumDisplayMonitors(None, None, Some(each), LPARAM(&raw mut list as isize));
    }
    list.sort_by(|a, b| b.primary.cmp(&a.primary).then_with(|| a.device.cmp(&b.device)));
    list
}

#[cfg(test)]
mod tests {
    use super::super::{all, parse};
    use super::*;
    use suspect_settings_core::pipeline::RAW_BESIDE_SHARED_ON;
    use crate::gpu::features;

    fn pc(arch: Arch) -> Pc {
        let card = Card { vendor: NVIDIA, arch, feature_level_12: true, mesh_shaders: true, ray_tracing: if arch.rtx() { 11 } else { 0 }, ..Card::default() };
        Pc { features: features(Some(&card), Some(true)), card: Some(card), ..Pc::default() }
    }

    /// A card with this memory, and what Windows gives a program of it (0: not known).
    fn with(arch: Arch, vram_mb: u64, budget_mb: u64) -> Pc {
        let mut pc = pc(arch);
        (pc.card.as_mut().unwrap().vram_mb, pc.card.as_mut().unwrap().budget_mb) = (vram_mb, budget_mb);
        pc
    }

    /// The engine goes by the least of what Windows gives and the player's own limits, and by the variable before all.
    #[test]
    fn what_the_player_set_of_the_memory_goes_before_the_card() {
        const RTX_3050: (u64, u64) = (6018, 5300);
        const RTX_3070: (u64, u64) = (8018, 7250);
        const RTX_5080: (u64, u64) = (16_303, 15_200);
        for ((vram_mb, budget_mb), text, want) in [
            (RTX_3050, "[overrides]\nSUSPECT_ALIAS_SHARE = \"0\"\n", false),
            (RTX_3050, "[overrides]\nsuspect_alias_share = false\n", false),
            (RTX_3050, "[overrides]\nSUSPECT_ALIAS_SHARE = \"Off \"\n", false),
            (RTX_3050, "[overrides]\nSUSPECT_ALIAS_SHARE = \"\"\n", true),
            (RTX_3050, "[overrides]\nSUSPECT_ALIAS_SHARE = \"maybe\"\n", true),
            (RTX_5080, "[overrides]\nSUSPECT_ALIAS_SHARE = \"1\"\n", !RAW_BESIDE_SHARED_ON),
            (RTX_3070, "[overrides]\nSUSPECT_RR_RAW_SHARED_POOL = \"0\"\n", true),
            (RTX_3070, "[overrides]\nSUSPECT_RR_RAW_SHARED_POOL = \"1\"\n", false),
            (RTX_3050, "[overrides]\nSUSPECT_RR_RAW_SHARED_POOL = \"1\"\n", true),
            (RTX_5080, "[overrides]\nSUSPECT_RR_RAW_SHARED_POOL = \"0\"\n", false),
            (RTX_3050, "[graphics]\ncard_budget = 16000\n", true),
            (RTX_5080, "[graphics]\ncard_budget = 5000\n", true),
            (RTX_5080, "[graphics]\ncard_budget = 0\n", false),
            (RTX_5080, "[graphics]\ncard_budget = 14000\n", false),
            ((0, 0), "[graphics]\ncard_budget = 5000\n", true),
            ((12_052, 11_230), "[graphics]\nvram_limit = \"50\"\n", true),
            (RTX_5080, "[graphics]\nvram_limit = \"85\"\n", false),
            ((0, 0), "[graphics]\nvram_limit = \"50\"\n", false),
        ] {
            assert_eq!(short_of_memory("graphics.rr_raw", &with(Arch::Ampere, vram_mb, budget_mb), &parse(text)), want, "{vram_mb} MB with {text}");
        }
    }

    #[test]
    fn the_raw_reflections_say_when_the_cards_memory_may_not_do() {
        let none = UnifiedDoc::new();
        let short = |pc: &Pc| short_of_memory("graphics.rr_raw", pc, &none);
        for (vram_mb, budget_mb, want) in [
            (6018, 5300, true),
            (6018, 0, true),
            (8018, 7250, !RAW_BESIDE_SHARED_ON),
            (8018, 0, !RAW_BESIDE_SHARED_ON),
            (10_053, 9_285, !RAW_BESIDE_SHARED_ON),
            (10_053, 0, !RAW_BESIDE_SHARED_ON),
            (12_052, 11_230, false),
            (12_052, 0, false),
            (16_303, 15_200, false),
            (0, 0, false),
        ] {
            assert_eq!(short(&with(Arch::Ampere, vram_mb, budget_mb)), want, "{vram_mb} MB, {budget_mb} of them");
        }
        assert!(!short_of_memory("graphics.ray_reconstruction", &with(Arch::Ampere, 6018, 5300), &none), "Ray Reconstruction itself runs");
        assert!(!short(&with(Arch::TuringGtx, 6018, 5300)), "without an RTX card the option says that instead");
        assert!(!short(&Pc::default()), "a card that is not known");
        assert!(find("graphics.rr_raw").is_some());
    }

    /// Every name in the lists is an option of the engine, and every word one it takes.
    #[test]
    fn the_lists_name_options_and_words_that_exist() {
        let ids: Vec<String> = all().map(|d| d.id()).collect();
        for pattern in RTX.iter().chain(RAY_TRACING).copied().chain(IDLE.iter().map(|(p, _)| *p)) {
            assert!(ids.iter().any(|id| is(pattern, id)), "{pattern}");
        }
        for (pattern, others) in IDLE {
            for (other, words) in *others {
                let def = find(other).unwrap_or_else(|| panic!("{other}"));
                for w in *words {
                    let v = def.value(w).unwrap_or_else(|| panic!("{other}={w}"));
                    assert_eq!(def.word(&v).as_deref(), Some(*w), "{other}={w}");
                }
                assert!(!is(pattern, other), "{other} would stop itself");
            }
        }
    }

    #[test]
    fn an_option_says_what_it_waits_for() {
        let of = |id: &str, text: &str| idle(id, &parse(text));
        let said = |id: &str, word: &str| Some((id.to_string(), word.to_string()));
        assert_eq!(of("graphics.upscaler_mode", ""), None);
        assert_eq!(of("graphics.upscaler_mode", "[graphics]\nupscaler = \"off\"\n"), said("graphics.upscaler", "off"));
        assert_eq!(of("graphics.rr_mode", ""), said("graphics.ray_reconstruction", "off"));
        // HDR by either way is enough; then the game's own sliders need its own tone mapping.
        assert_eq!(of("display.hdr_peak_nits", ""), said("display.hdr", "off"));
        assert_eq!(of("display.hdr_peak_nits", "[suspect]\nhdr_with_windows = \"on\"\n"), None);
        assert_eq!(of("suspect.game_hdr_peak", "[display]\nhdr = true\nhdr_tonemap = \"aces\"\n"), said("display.hdr_tonemap", "aces"));
        assert_eq!(of("suspect.game_hdr_peak", "[display]\nhdr = true\n"), None);
        assert_eq!(of("graphics.dlss_nr", ""), None, "the switch itself is not stopped by being off");
        assert_eq!(of("suspect.native_actions", ""), None);
        let upscaler = |word: &str| format!("[graphics]\nupscaler = \"{word}\"\nsharpening = 0.5\n");
        for (id, waits) in [("graphics.sharpen_mode", &["off", "fsr"][..]), ("graphics.sharpening", &["off"]), ("graphics.scaling_mode", &["dlss", "fsr", "xess"])] {
            for word in ["off", "dlss", "fsr", "xess"] {
                let want = waits.contains(&word).then(|| said("graphics.upscaler", word)).flatten();
                assert_eq!(of(id, &upscaler(word)), want, "{id} with {word}");
            }
        }
        assert_eq!(of("graphics.sharpen_mode", ""), said("graphics.sharpening", "0"));
        assert_eq!(of("graphics.view_distance", ""), None);
        assert_eq!(of("graphics.view_distance", "[graphics]\nlod_scale = \"2\"\n"), said("graphics.lod_scale", "2"));
        assert_eq!(of("controls.ds_lightbar", "[controls]\nds_triggers = false\n"), said("controls.ds_triggers", "off"));
        assert_eq!(of("controls.ds_lightbar", "[controls]\nds_triggers = false\n[suspect]\nds_lightbar_color = \"red\"\n"), None, "a colour of the player's shows all the same");
        assert_eq!(of("controls.ds_lightbar", ""), None);
    }

    /// The words that stop an option are all of the other's but its default.
    #[test]
    fn a_new_word_of_the_object_distance_is_not_forgotten() {
        let (_, others) = IDLE.iter().find(|(id, _)| *id == "graphics.view_distance").unwrap();
        let def = suspect_settings_core::registry::REGISTRY.iter().find(|d| (d.section, d.key) == ("graphics", "lod_scale")).unwrap();
        let suspect_settings_core::registry::Kind::Enum(words) = def.kind else { panic!("no list") };
        let every: Vec<&str> = words.iter().map(|c| c.text).filter(|w| *w != def.default).collect();
        assert_eq!(others[0].1, every);
    }

    #[test]
    fn an_option_says_what_the_card_lacks() {
        for (arch, id, want) in [
            (Arch::TuringGtx, "graphics.dlss_preset", "rtx"),
            (Arch::TuringGtx, "graphics.dlss_nr_tone", "rtx"),
            (Arch::TuringGtx, "graphics.rt_ultra", "ray_tracing"),
            (Arch::TuringGtx, "graphics.sharpening", ""),
            (Arch::Ampere, "graphics.dlss_preset", ""),
            (Arch::Ampere, "graphics.mfg_unlocker", ""),
            (Arch::Blackwell, "graphics.mfg_unlocker", "native"),
            (Arch::TuringGtx, "graphics.nvapi_cvv", ""),
        ] {
            assert_eq!(on_card(id, &pc(arch)), want, "{arch:?} {id}");
        }
        let amd = Card { vendor: 0x1002, feature_level_12: true, mesh_shaders: true, ray_tracing: 11, ..Card::default() };
        assert_eq!(on_card("graphics.nvapi_cvv", &Pc { features: features(Some(&amd), Some(true)), card: Some(amd), ..Pc::default() }), "nvidia");
        assert_eq!(on_card("graphics.dlss_preset", &Pc::default()), "", "a card that is not known");
    }
}
