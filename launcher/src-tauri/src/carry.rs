// SPDX-License-Identifier: GPL-3.0-or-later
//! Once, when the first engine after 2.0.0-beta is played or its settings are opened: what the player chose for
//! the earlier engines goes into `suspect.toml`. The choices are those a start of an earlier engine would use: the
//! game's `settings.ini`, the console profile, and over them the options of this window (`config.json`).
//!
//! Both files stay as they are, because the earlier engines go on using them, and a copy of each is kept beside
//! the note of what was brought and what has no equivalent (`launcher\settings-brought.json`).

use crate::gpu::Arch;
use crate::home::{self, Config, Home};
use crate::old_keys;
use crate::settings::{self, Def};
use serde::{Deserialize, Serialize};
use std::collections::BTreeMap;
use std::path::{Path, PathBuf};
use suspect_settings_core::own;
use suspect_settings_core::presets;
use suspect_settings_core::toml::{UnifiedDoc, UnifiedValue};

#[derive(Serialize, Deserialize, Clone, Debug, Default, PartialEq)]
#[serde(default)]
pub struct Brought {
    /// The earlier name and value, and the option it is now with its word.
    pub old: String,
    pub value: String,
    pub id: String,
    pub word: String,
}

#[derive(Serialize, Deserialize, Clone, Debug, Default, PartialEq)]
#[serde(default)]
pub struct Left {
    pub old: String,
    pub value: String,
    /// "none" (these engines have no such option), "value" (they have it without that value) or "keys" (the
    /// keyboard and mouse keys, which the player brings or chooses again on the Controls page).
    pub why: String,
}

#[derive(Serialize, Deserialize, Clone, Debug, Default, PartialEq)]
#[serde(default)]
pub struct Report {
    pub at: u64,
    pub brought: Vec<Brought>,
    pub left: Vec<Left>,
    /// The folder with the copies of the earlier files ("": there was nothing to copy).
    pub copies: String,
    /// The keys of 1.x were looked at too. Not by the launchers before 2.1.0, which only listed them as left.
    pub keys: bool,
    /// The DLSS 5 model of this card was chosen here once, or by the player before: from then on it is the player's.
    pub route: bool,
    /// The keys of a PC were given here with a new install: they are not offered again to who changes them.
    pub pc_keys: bool,
}

fn note(home: &Home) -> PathBuf {
    home.launcher().join("settings-brought.json")
}

pub fn report(home: &Home) -> Option<Report> {
    serde_json::from_slice(&std::fs::read(note(home)).ok()?).ok()
}

/// What an earlier option is in the new file.
pub(crate) enum To {
    /// Options by id with their words.
    Is(Vec<(&'static str, String)>),
    /// It asks for what these engines do anyway, or it was no choice.
    Nothing,
    Left(&'static str),
}

fn is(id: &'static str, word: impl Into<String>) -> To {
    To::Is(vec![(id, word.into())])
}

/// The option here of one of the engines before the one file, whichever launcher it had (`elsewhere.rs`).
pub(crate) fn to(key: &str, value: &str) -> To {
    let on = value == "on";
    match (key, value) {
        (_, "default" | "") => To::Nothing,
        ("resolution", _) => is("display.resolution", value),
        // Written by the first settings file of those engines, which did not take it.
        ("display_mode", "fullscreen") => To::Nothing,
        ("display_mode", _) => is("display.window_mode", value),
        // Only with Windows' own HDR on.
        ("hdr", "auto") => is("suspect.hdr_with_windows", "on"),
        ("hdr", _) => To::Is(vec![("display.hdr", if on { "on" } else { "off" }.into()), ("display.hdr_auto", if value == "off" { "off" } else { "on" }.into())]),
        // The title's own sliders; the engine's HDR options go by other units.
        ("hdr_peak_brightness", _) => is("suspect.game_hdr_peak", value),
        ("hdr_brightness", _) => is("suspect.game_hdr_brightness", value),
        ("hdr_black_level", _) => is("suspect.game_hdr_black_level", value),
        // Only the interface's there, and the picture went by a white of its own. Here one is for both.
        ("hdr_paper_white", _) => To::Left("none"),
        ("frame_rate", _) => is("display.frame_rate", if value == "unlimited" { "0" } else { value }),
        ("texture_bias", "off") => is("graphics.texture_bias", "0"),
        ("heat_haze", _) => is("graphics.heatwave", value),
        ("shadow_soft_shadows", _) => is("graphics.soft_shadows", value),
        ("tree_tessellation_enabled", _) => is("graphics.tree_tessellation", value),
        ("upscaler_sharpening", _) => is("graphics.sharpening", if value == "off" { "0" } else { value }),
        ("upscaler_sharpener", _) => is("graphics.sharpen_mode", value),
        ("neural_rendering", _) => is("graphics.dlss_nr", value),
        ("reflex", _) => is("graphics.latency_mode", match value { "on" => "reflex", "boost" => "reflex_boost", other => other }),
        ("frame_warp", "on") => is("graphics.latency_mode", "frame_warp"),
        ("frame_warp", _) => To::Nothing,
        // What each card can do: DLSS there chose its own way of generating, as "auto" does here.
        ("frame_generator", "dlss") => is("graphics.fg_backend", "auto"),
        ("frame_generator", _) => is("graphics.fg_backend", value),
        ("frame_generation", _) => is("graphics.fg_multiplier", value),
        ("skip_intro", _) => is("graphics.movies", if value == "off" { "all" } else { "intro" }),
        // On while a DualSense is there.
        ("ds_triggers" | "ds_haptics", "auto") => is("suspect.ds_effects", "auto"),
        ("ds_triggers" | "ds_haptics", _) => is(if key == "ds_triggers" { "controls.ds_triggers" } else { "controls.ds_haptics" }, if value == "off" { "off" } else { "on" }),
        ("ds_lightbar", _) => is("suspect.ds_lightbar_color", value),
        ("panel_scale", _) => is("suspect.monitor_scale", value),
        ("monitor_corner", _) => is("suspect.monitor_corner", value.replace("centre", "center").replace(' ', "-")),
        // The launcher's own choices shown there, and notes of the file.
        ("vram_target" | "kept_mips" | "inflate_cache" | "launcher_passed" | "resolution_picked" | "picture_mode", _) => To::Nothing,
        _ => same_name(key, value),
    }
}

/// Every other option kept its name: VIctory Suspect's own, the engine's and the title's fields.
fn same_name(key: &str, value: &str) -> To {
    let named = settings::all().filter(|d| d.key() == key);
    // F9's `monitor` is VIctory Suspect's own; the engine's `display.monitor` is the screen.
    let Some(def) = named.max_by_key(|d| matches!(d, Def::Own(_))) else { return To::Left("none") };
    match def.value(value) {
        Some(_) => To::Is(vec![(ids().iter().find(|i| **i == def.id()).map(String::as_str).unwrap_or_default(), value.into())]),
        None => To::Left("value"),
    }
}

/// The ids of the options, once.
fn ids() -> &'static [String] {
    static IDS: std::sync::OnceLock<Vec<String>> = std::sync::OnceLock::new();
    IDS.get_or_init(|| settings::all().map(Def::id).collect())
}

pub(crate) fn values(ini: &str) -> impl Iterator<Item = (String, String)> + '_ {
    ini.lines().filter_map(|line| {
        let line = line.trim_start_matches('\u{feff}').trim();
        if line.starts_with([';', '#', '[']) {
            return None;
        }
        let (k, v) = line.split_once('=')?;
        Some((k.trim().to_string(), v.split([';', '#']).next().unwrap_or("").trim().to_string()))
    })
}

/// What the player chose for the earlier engines, by the names of then.
fn chosen(cfg: &Config, ini: &str) -> BTreeMap<String, String> {
    let mut all: BTreeMap<String, String> = values(ini).collect();
    // A size that only the first settings file put there is no choice; one picked, or that of the profile picked, is.
    all.remove(crate::options::RESOLUTION);
    let of_profile = crate::engine::picture_of(&crate::engine::shown_picture(cfg, ini)).is_some_and(|p| p.1.is_some());
    if let Some((size, _)) = crate::engine::start_size_of(cfg, ini).filter(|(_, picked)| *picked || of_profile) {
        all.insert(crate::options::RESOLUTION.into(), size);
    }
    // A console profile the file has not seen yet sets its rows at the next start.
    for (key, value) in crate::options::profile_rows(crate::agree::fresh_profile(cfg, ini)) {
        if *key != crate::options::RESOLUTION {
            all.insert((*key).into(), (*value).into());
        }
    }
    for (key, value) in cfg.options.iter().filter(|(k, v)| crate::options::known(k, v)) {
        all.insert(key.clone(), value.clone());
    }
    all.insert("skip_intro".into(), if cfg.skip_intro { "on" } else { "off" }.into());
    all
}

/// Puts the earlier choices into `doc`, over nothing it already says.
fn bring_into(doc: &mut UnifiedDoc, cfg: &Config, ini: &str) -> Report {
    let mut r = Report::default();
    let there = doc.clone();
    let put = |doc: &mut UnifiedDoc, r: &mut Report, old: &str, value: &str, id: &str, word: &str| {
        let (section, key) = id.rsplit_once('.').unwrap_or_default();
        if there.get(section, key).is_some() {
            return;
        }
        let Some((def, v)) = settings::find(id).and_then(|def| Some((def, def.value(word)?))) else {
            r.left.push(Left { old: old.into(), value: value.into(), why: "value".into() });
            return;
        };
        let word = def.word(&v).unwrap_or_else(|| word.into());
        // What the engine does anyway stays unsaid.
        if word == def.default() {
            return;
        }
        doc.set(section, key, v);
        r.brought.push(Brought { old: old.into(), value: value.into(), id: id.into(), word });
    };
    let all = chosen(cfg, ini);
    for (old, value) in &all {
        match to(old, value) {
            To::Nothing => {}
            To::Left(why) => r.left.push(Left { old: old.clone(), value: value.clone(), why: why.into() }),
            To::Is(options) => {
                for (id, word) in options {
                    // Frame Warp was over Reflex there too.
                    if old == "reflex" && all.get("frame_warp").is_some_and(|v| v == "on") {
                        continue;
                    }
                    put(doc, &mut r, old, value, id, &word);
                }
            }
        }
    }
    let picture = crate::engine::shown_picture(cfg, ini);
    if let Some((console, _)) = crate::engine::picture_of(&picture) {
        put(doc, &mut r, "picture_mode", &picture, "meta.console", console);
    }
    // The rest of a profile that the earlier file has not seen yet, and its name while its whole set holds.
    if let Some(mode) = presets::picture_mode(crate::options::picture_name(&picture)) {
        if !crate::agree::fresh_profile(cfg, ini).is_empty() {
            for (section, key, word) in mode.sets {
                let of_the_profile = matches!(*section, "raw_block" | own::SECTION) || *key == "scaling_mode";
                if of_the_profile && !all.contains_key(*key) {
                    put(doc, &mut r, "picture_mode", &picture, &format!("{section}.{key}"), word);
                }
            }
        }
        if there.get(own::SECTION, own::PICTURE_MODE).is_none() {
            doc.set(own::SECTION, own::PICTURE_MODE, mode.key);
            if presets::picture_mode_in(doc) == mode.key {
                let id = format!("{}.{}", own::SECTION, own::PICTURE_MODE);
                r.brought.push(Brought { old: "picture_mode".into(), value: picture.clone(), id, word: mode.key.into() });
            } else {
                doc.remove(own::SECTION, own::PICTURE_MODE);
            }
        }
    }
    if cfg.vram.profile == "custom" {
        let v = &cfg.vram;
        let mb = |n: u32| (n > 0).then(|| n.to_string());
        let listed = |id: &str, n: u32| mb(n).filter(|n| settings::find(id).is_some_and(|d| d.value(n).is_some()));
        // The caps here go by five.
        let share = (v.target_pct > 0).then(|| (v.target_pct / 5 * 5).clamp(50, 95).to_string());
        for (old, word, id) in [("target_pct", share, "graphics.vram_limit"), ("stream_budget_mb", mb(v.stream_budget_mb), "graphics.stream_budget"), ("card_budget_mb", mb(v.card_budget_mb), "graphics.card_budget"),
            ("kept_mips_mb", listed("suspect.kept_textures_mb", v.kept_mips_mb), "suspect.kept_textures_mb"), ("inflate_cache_mb", listed("suspect.inflate_cache_mb", v.inflate_cache_mb), "suspect.inflate_cache_mb")] {
            if let Some(word) = word {
                put(doc, &mut r, old, &word, id, &word);
            }
        }
    }
    // Without an option here, or with a size between those of the option, but read by these engines as they were:
    // exceptions, not settings.
    let tuned = [("SUSPECT_KEPT_MIPS_MB", "kept_textures_mb", cfg.vram.kept_mips_mb), ("SUSPECT_INFLATE_CACHE_MB", "inflate_cache_mb", cfg.vram.inflate_cache_mb)];
    let between = |key: &str, mb: u32| own::find(key).is_some_and(|d| d.word(&mb.to_string()).is_none());
    let tuned = tuned.into_iter().filter(|(_, key, mb)| cfg.vram.profile == "custom" && *mb > 0 && between(key, *mb)).map(|(k, _, mb)| (k.to_string(), mb.to_string()));
    for (name, value) in tuned.chain(cfg.experiments.clone()) {
        if !matches!(name.as_str(), "SUSPECT_KEPT_MIPS_MB" | "SUSPECT_INFLATE_CACHE_MB" | "SUSPECT_DSTORAGE_WORKERS") {
            r.left.push(Left { old: name, value, why: "none".into() });
        } else if settings::override_of(&there, &name).is_none() {
            doc.set(settings::OVERRIDES, &name, value.as_str());
            r.brought.push(Brought { old: name.clone(), value: value.clone(), id: format!("{}.{name}", settings::OVERRIDES), word: value });
        }
    }
    r
}

fn earlier_ini(home: &Home) -> String {
    std::fs::read_to_string(crate::engine::ini_path(home)).unwrap_or_default()
}

/// The settings a start uses now: the file's, with the earlier choices still to be brought. Writes nothing.
pub fn document(home: &Home, cfg: &Config) -> Result<UnifiedDoc, String> {
    let mut doc = settings::load(&settings::path(home))?;
    let done = report(home);
    if done.is_none() {
        bring_into(&mut doc, cfg, &earlier_ini(home));
    }
    if done.is_none_or(|r| !r.keys) {
        old_keys::at_first(home, &mut doc);
    }
    own_addons(&mut doc, cfg);
    Ok(doc)
}

/// What `[addons]` calls one of `addons::KNOWN`.
pub fn addon_key(known: &str) -> Option<&'static str> {
    match known {
        "ultimate" => Some("ultimate_edition"),
        "vice_city" => Some("vice_city_pack"),
        _ => None,
    }
}

/// The add-ons whose package is in the player's game files (`addons.rs`) are on until the player says otherwise.
fn own_addons(doc: &mut UnifiedDoc, cfg: &Config) {
    for found in crate::addons::look(Path::new(&cfg.game_dir)).iter().filter(|f| f.state == "installed") {
        let Some(key) = addon_key(found.key) else { continue };
        if doc.get("addons", key).is_none() {
            doc.set("addons", key, UnifiedValue::Bool(true));
        }
    }
}

/// `[addons]` as [`document`] has it, for Native: it starts also when that file cannot be read.
pub fn addons_said(home: &Home, cfg: &Config) -> UnifiedDoc {
    document(home, cfg).unwrap_or_else(|_| {
        let mut doc = UnifiedDoc::new();
        own_addons(&mut doc, cfg);
        doc
    })
}

const ROUTE: &str = "neural_rendering_route";

/// Before the settings are shown or a start: the file is there, with the earlier choices in it. While an engine
/// runs with the file nothing is written. A new install has the keys of a PC and, on an RTX card (`arch`), Ray
/// Reconstruction on; a card that needs the openNR build for DLSS 5 has it chosen, once, when it is there.
pub fn settle(home: &Home, cfg: &Config, arch: Arch) -> Result<(), String> {
    let path = settings::path(home);
    if settings::in_use(&path) {
        return Ok(());
    }
    let before = settings::load(&path)?;
    let mut doc = before.clone();
    let mut brought = None;
    if report(home).is_none() {
        let ini = earlier_ini(home);
        let mut r = bring_into(&mut doc, cfg, &ini);
        r.at = home::now();
        r.copies = copies(home)?;
        // New: neither engine's settings file is there, nor a word of the player's on it in this window.
        if arch.rtx() && !path.is_file() && ini.is_empty() && !chosen(cfg, &ini).contains_key("ray_reconstruction") {
            doc.set("graphics", "ray_reconstruction", UnifiedValue::Bool(true));
        }
        r.pc_keys = new_here(home);
        if r.pc_keys {
            settings::set_pc_keys(&mut doc);
        }
        brought = Some(r);
    }
    own_addons(&mut doc, cfg);
    // Once: going back to NVIDIA's model takes the key out, and looks the same as never having chosen.
    if let Some(mut r) = brought.clone().or_else(|| report(home)).filter(|r| !r.route) {
        let said = doc.get(own::SECTION, ROUTE).is_some();
        let version = || crate::engine::chosen(home, cfg).map(|v| home.versions().join(v.tag));
        if said || (crate::nvfiles::needs_open(arch) && version().is_some_and(|v| crate::nvfiles::open_model(&v))) {
            if !said {
                doc.set(own::SECTION, ROUTE, "opennr");
            }
            r.route = true;
            brought = Some(r);
        }
    }
    if doc != before || !path.is_file() {
        settings::save(&path, &doc)?;
        settings::seen(home)?;
    }
    if let Some(r) = brought {
        // After the file: a start cut between the two brings the same again.
        home::write_atomic(&note(home), serde_json::to_string_pretty(&r).map_err(|e| e.to_string())?.as_bytes())?;
    }
    // Keys that cannot be written stop no start: they wait for the next time.
    let _ = bring_keys(home);
    Ok(())
}

/// Neither engine's settings are there yet, nor the file of keys of 1.x.
fn new_here(home: &Home) -> bool {
    !settings::path(home).is_file() && earlier_ini(home).is_empty() && !home.data().join("bindings.ini").is_file()
}

/// Classic's controls as the first page has them.
#[derive(Serialize, Debug, PartialEq)]
pub struct Controls {
    /// "auto" (keyboard, mouse and controller), "keys" (the same, and the game shows keys) or "pad" (without the keyboard and
    /// the mouse): what the options of the Controls page come to, never a choice of its own.
    pub mode: &'static str,
    /// The icons chosen, which may be others than those of the mode.
    pub prompts: String,
    /// The keys of a PC are to be offered: once, to who had settings before and never chose keys.
    pub offer: bool,
}

/// Writes nothing.
pub fn controls(home: &Home, cfg: &Config) -> Result<Controls, String> {
    let doc = document(home, cfg)?;
    let word = |id: &str| settings::find(id).map(|def| def.read(&doc)).unwrap_or_default();
    let prompts = word("controls.prompts");
    let mode = if word("controls.kbm_enabled") == "off" { "pad" } else if prompts == "keys" { "keys" } else { "auto" };
    let new = report(home).map_or_else(|| new_here(home), |r| r.pc_keys);
    Ok(Controls { mode, prompts, offer: mode != "pad" && !cfg.keys_told && !new && settings::keys_untouched(home, &doc) })
}

/// The keys and the mouse options of 1.x, once and apart from the rest: the player can undo them, and those who
/// updated before 2.1.0 get them too.
fn bring_keys(home: &Home) -> Result<(), String> {
    let Some(mut r) = report(home).filter(|r| !r.keys) else { return Ok(()) };
    let (mut put, mut whole) = (Vec::new(), false);
    settings::edit(home, "keys", |doc| {
        (put, whole) = old_keys::at_first(home, doc);
        Ok(())
    })?;
    // The mouse's have no row in this window.
    let shown = put.into_iter().filter(|(_, id, _)| settings::find(id).is_some());
    r.brought.extend(shown.map(|(old, id, word)| Brought { old: old.into(), value: String::new(), id: id.into(), word }));
    let file = "bindings.ini";
    r.left.retain(|l| l.old != file);
    if whole {
        r.brought.push(Brought { old: file.into(), value: String::new(), id: settings::PRESET.into(), word: "custom".into() });
    } else if home.data().join(file).is_file() {
        r.left.push(Left { old: file.into(), value: String::new(), why: "keys".into() });
    }
    r.keys = true;
    home::write_atomic(&note(home), serde_json::to_string_pretty(&r).map_err(|e| e.to_string())?.as_bytes())
}

/// Copies of the files the choices are read from (and of a `suspect.toml` that was there), in a folder of their own.
fn copies(home: &Home) -> Result<String, String> {
    let dir = home.launcher().join("before-suspect-toml");
    let mut any = false;
    for from in [home.config_file(), crate::engine::ini_path(home), home.data().join("bindings.ini"), settings::path(home)] {
        let (true, Some(name)) = (from.is_file(), from.file_name()) else { continue };
        std::fs::create_dir_all(&dir).map_err(|e| e.to_string())?;
        std::fs::copy(&from, dir.join(name)).map_err(|e| e.to_string())?;
        any = true;
    }
    Ok(if any { dir.display().to_string() } else { String::new() })
}

/// What an empty file gets from these choices.
#[cfg(test)]
pub fn brought_from(cfg: &Config, ini: &str) -> (UnifiedDoc, Report) {
    let mut doc = UnifiedDoc::new();
    let report = bring_into(&mut doc, cfg, ini);
    (doc, report)
}
#[cfg(test)]
mod tests {
    use super::*;
    use crate::home::scratch::Scratch;

    fn with(pairs: &[(&str, &str)]) -> Config {
        Config { options: pairs.iter().map(|(k, v)| (k.to_string(), v.to_string())).collect(), ..Config::default() }
    }
    fn word(doc: &UnifiedDoc, id: &str) -> String {
        settings::find(id).unwrap_or_else(|| panic!("{id}")).read(doc)
    }

    fn settle(home: &Home, cfg: &Config) -> Result<(), String> {
        super::settle(home, cfg, Arch::Unknown)
    }

    const INI: &str = "; mine\n[picture]\nlanguage = es\nresolution = 1920x1080 ; seed\ndisplay_mode = fullscreen\nupscaler = xess\nupscaler_mode = ultra quality\nmotion_blur = off\nexposure = +0.5\nframe_rate = unlimited\nhdr = off\nreflex = boost\nanisotropy = 16x\nultrawide = on\nmonitor = advanced\nmonitor_corner = top centre\npanel_scale = 125%\ncrowd_density = 50%\npad_a = B\ntree_quality = ultra\nshadow_soft_shadows = high\nds_strength_left = weak\nds_lightbar = red\nvsync = default\nlauncher_passed = none\n";

    #[test]
    fn the_choices_of_the_earlier_engines_come_along() {
        let mut cfg = with(&[("upscaler", "fsr"), ("frame_generation", "4x"), ("frame_generator", "dlss"), ("ray_tracing", "lite"), ("fps_mode", "on"), ("rt_local_shadows", "high")]);
        cfg.picture = "series-s".into();
        cfg.skip_intro = false;
        cfg.vram = crate::home::VramChoice { profile: "custom".into(), target_pct: 83, stream_budget_mb: 2500, kept_mips_mb: 512, inflate_cache_mb: 300, ..Default::default() };
        cfg.experiments = [("SUSPECT_DSTORAGE_WORKERS", "4"), ("SUSPECT_NV_FEED_QUEUES", "1")].map(|(k, v)| (k.to_string(), v.to_string())).into();
        let ini = format!("{INI}picture_mode = series-s\n");
        let (doc, report) = brought_from(&cfg, &ini);
        for (id, want) in [
            ("graphics.upscaler", "fsr"), // this window's over the file's
            ("graphics.upscaler_mode", "ultra-quality"),
            ("graphics.fg_multiplier", "4x"),
            ("graphics.fg_backend", "auto"),
            ("graphics.motion_blur", "off"),
            ("graphics.latency_mode", "reflex_boost"),
            ("graphics.movies", "all"),
            ("graphics.vram_limit", "80"),
            ("graphics.stream_budget", "2500"),
            ("graphics.soft_shadows", "high"),
            ("display.resolution", "match_monitor"), // put there by the first settings file, not picked
            ("display.window_mode", "borderless"),
            ("display.hdr_auto", "off"),
            ("meta.console", "series-s"),
            ("raw_block.tree_quality", "ultra"),
            ("raw_block.rt_local_shadows", "high"),
            ("suspect.ray_tracing", "lite"),
            ("suspect.fps_mode", "on"),
            ("suspect.monitor", "advanced"),
            ("suspect.monitor_corner", "top-center"),
            ("suspect.monitor_scale", "125%"),
            ("suspect.crowd_density", "50%"),
            ("suspect.pad_a", "B"),
            ("suspect.ds_strength_left", "weak"),
            ("suspect.ds_lightbar_color", "red"),
            ("suspect.ultrawide", "on"),
            ("suspect.anisotropy", "16x"),
            ("suspect.kept_textures_mb", "512"),
            ("display.exposure", "+0.5"),
            ("ui.language", "es"),
        ] {
            assert_eq!(word(&doc, id), want, "{id}");
        }
        let text = |section: &str, key: &str| doc.get(section, key).and_then(UnifiedValue::scalar_text);
        assert!(doc.section(settings::TITLE).next().is_none());
        assert_eq!(text(settings::OVERRIDES, "SUSPECT_DSTORAGE_WORKERS").as_deref(), Some("4"));
        assert_eq!(text(settings::OVERRIDES, "SUSPECT_KEPT_MIPS_MB"), None);
        assert_eq!(text(settings::OVERRIDES, "SUSPECT_INFLATE_CACHE_MB").as_deref(), Some("300"), "a size between those of the option");
        // What the engine does anyway is not written.
        for key in ["frame_rate", "resolution", "window_mode"] {
            assert_eq!(text("display", key), None, "{key}");
        }
        assert_eq!(text("graphics", "aniso_16"), None);
        let left: Vec<(&str, &str)> = report.left.iter().map(|l| (l.old.as_str(), l.why.as_str())).collect();
        assert_eq!(left, [("SUSPECT_NV_FEED_QUEUES", "none")]);
        assert!(report.brought.iter().any(|b| (b.old.as_str(), b.value.as_str(), b.id.as_str(), b.word.as_str()) == ("reflex", "boost", "graphics.latency_mode", "reflex_boost")));
    }

    /// A size picked in the old menu is a choice, and that of the profile picked; one the first file put there is not.
    #[test]
    fn only_a_size_the_player_picked_comes_along() {
        let size = |cfg: &Config, ini: &str| word(&brought_from(cfg, ini).0, "display.resolution");
        assert_eq!(size(&Config::default(), "resolution = 2560x1440\n"), "match_monitor");
        assert_eq!(size(&Config::default(), "resolution = 2560x1440\nresolution_picked = f10\n"), "2560x1440");
        assert_eq!(size(&with(&[("resolution", "3440x1440")]), ""), "3440x1440");
        let picks = Config { picture: "native-1440p".into(), ..Config::default() };
        assert_eq!(size(&picks, ""), "2560x1440", "the profile's own size");
        assert_eq!(word(&brought_from(&picks, "").0, "graphics.upscaler"), "off", "and its rows");
        assert_eq!(size(&Config { picture: "series-x".into(), ..Config::default() }, "resolution = 1920x1080\n"), "match_monitor");
    }

    /// A picture profile comes with its whole set and its name, unless the player changed something of it.
    #[test]
    fn a_picture_profile_comes_along_whole() {
        let of = |cfg: &Config, ini: &str| {
            let doc = brought_from(cfg, ini).0;
            ["suspect.picture_mode", "graphics.scaling_mode", "display.resolution", "meta.console"].map(|id| word(&doc, id))
        };
        let picks = |picture: &str| Config { picture: picture.into(), ..Config::default() };
        assert_eq!(of(&picks("1080p-to-1440p"), ""), ["1080p-to-1440p", "3/4", "2560x1440", "series-x"]);
        assert_eq!(of(&picks("series-s"), "")[0], "series-s");
        assert_eq!(word(&brought_from(&picks("ps5-pro"), "").0, "raw_block.bvh_quality"), "ultra");
        let own = Config { options: with(&[("upscaler", "dlss")]).options, ..picks("series-x") };
        assert_eq!(of(&own, "")[0], "custom");
    }

    #[test]
    fn hdr_and_the_dualsense_come_along_as_they_worked() {
        let of = |ini: &str, id: &str| word(&brought_from(&Config::default(), ini).0, id);
        assert_eq!((of("hdr = auto\n", "suspect.hdr_with_windows"), of("hdr = auto\n", "display.hdr")), ("on".into(), "off".into()));
        assert_eq!((of("hdr = on\n", "display.hdr"), of("hdr_peak_brightness = 1200\n", "suspect.game_hdr_peak")), ("on".into(), "1200".into()));
        assert_eq!((of("ds_triggers = auto\n", "suspect.ds_effects"), of("ds_triggers = off\n", "controls.ds_triggers")), ("auto".into(), "off".into()));
        assert_eq!((of("texture_bias = crisp\n", "graphics.texture_bias"), of("upscaler_mode = 70%\n", "graphics.upscaler_mode")), ("crisp".into(), "70%".into()));
    }

    #[test]
    fn it_happens_once_keeps_copies_and_changes_nothing_of_the_earlier_files() {
        let s = Scratch::new("carry");
        let home = &s.0;
        let ini = crate::engine::ini_path(home);
        std::fs::create_dir_all(ini.parent().unwrap()).unwrap();
        std::fs::write(&ini, INI).unwrap();
        std::fs::write(home.data().join("bindings.ini"), "Jump = Space\n").unwrap();
        let mut cfg = with(&[("vignette", "off")]);
        cfg.save(home).unwrap();
        // What a start would use is known before anything is written.
        assert_eq!(word(&document(home, &cfg).unwrap(), "graphics.vignette"), "off");
        assert!(!settings::path(home).exists() && report(home).is_none());
        settle(home, &cfg).unwrap();
        let r = report(home).unwrap();
        assert!(r.at > 0 && r.keys && r.left.iter().any(|l| l.old == "bindings.ini" && l.why == "keys"));
        // Driving with the keyboard was on there without a word, and it is off here.
        assert_eq!(word(&settings::load(&settings::path(home)).unwrap(), "controls.keyboard_driving"), "on");
        assert!(r.brought.iter().any(|b| b.id == "controls.keyboard_driving"));
        for name in ["config.json", "settings.ini", "bindings.ini"] {
            assert!(Path::new(&r.copies).join(name).is_file(), "{name}");
        }
        assert_eq!(std::fs::read_to_string(&ini).unwrap(), INI);
        assert_eq!(word(&settings::load(&settings::path(home)).unwrap(), "suspect.monitor"), "advanced");
        // Later choices for an earlier engine stay with it, and an option put back here stays back.
        settings::reset(home, &["suspect.monitor".to_string()], false).unwrap();
        cfg.options.insert("vignette".into(), "on".into());
        settle(home, &cfg).unwrap();
        let doc = settings::load(&settings::path(home)).unwrap();
        assert_eq!((word(&doc, "suspect.monitor"), word(&doc, "graphics.vignette")), ("off".into(), "off".into()));
    }

    /// The keys of 1.x that did not depend on the game: in 2.0 they were only listed as left.
    #[test]
    fn who_updated_before_gets_the_keys_once_and_can_undo_them() {
        let keys = "AutoPadLayout = 0\nInvertY = 1\nMoveUp = W\nMoveDown = S\nMoveLeft = A\nMoveRight = D\nRT = Mouse1\nLT = Mouse2\nA = LAlt\nB = R\nX = Space\nY = F\nLB = Tab\nRB = Q\nLS = Ctrl\nRS = C\nMenu = Esc\nView = V\nDpadUp = Up\nDpadDown = Down\nDpadLeft = Left\nDpadRight = Right\n";
        let updated = |name: &str, toml: &str| {
            let s = Scratch::new(name);
            std::fs::create_dir_all(s.0.data()).unwrap();
            std::fs::create_dir_all(s.0.launcher()).unwrap();
            std::fs::write(s.0.data().join("bindings.ini"), keys).unwrap();
            std::fs::write(settings::path(&s.0), toml).unwrap();
            std::fs::write(note(&s.0), r#"{"at":5,"brought":[],"left":[{"old":"bindings.ini","value":"","why":"keys"}],"copies":""}"#).unwrap();
            s
        };
        let now = |home: &Home| settings::load(&settings::path(home)).unwrap();
        let key = |doc: &UnifiedDoc| doc.get(settings::KEYS, "sprint").and_then(UnifiedValue::scalar_text);
        let s = updated("carry-keys", "[meta]\nschema_version = 1\n[graphics]\nvignette = false\n");
        assert_eq!(key(&document(&s.0, &Config::default()).unwrap()).as_deref(), Some("LAlt"), "a start knows them before");
        // Beside a running engine nothing is written, and they wait.
        let running = settings::using(&settings::path(&s.0));
        settle(&s.0, &Config::default()).unwrap();
        assert!(key(&now(&s.0)).is_none() && !report(&s.0).unwrap().keys);
        drop(running);
        settle(&s.0, &Config::default()).unwrap();
        assert_eq!((key(&now(&s.0)).as_deref(), word(&now(&s.0), "controls.preset"), word(&now(&s.0), "graphics.vignette")), (Some("LAlt"), "custom".into(), "off".into()));
        let r = report(&s.0).unwrap();
        assert!(r.at == 5 && r.keys && r.left.is_empty() && r.brought.iter().any(|b| b.id == "controls.preset"));
        settings::undo(&s.0).unwrap();
        settle(&s.0, &Config::default()).unwrap();
        assert!(key(&now(&s.0)).is_none() && now(&s.0).get("controls", "invert_y").is_none(), "undone, they do not come again");

        // Who chose keys or options here keeps them.
        let s = updated("carry-keys-chosen", "[controls]\npreset = \"default\"\nbindings_rev = 2\nkeyboard_driving = false\ninvert_y = false\n[controls.bindings]\nsprint = \"T\"\n");
        let before = now(&s.0);
        settle(&s.0, &Config::default()).unwrap();
        assert_eq!(now(&s.0), before);
        assert!(report(&s.0).unwrap().keys && document(&s.0, &Config::default()).unwrap() == before);
    }

    /// Whatever is in the file of keys, the settings open and a start goes on.
    #[test]
    fn a_bad_file_of_keys_stops_nothing() {
        for (at, bytes) in [&b""[..], b"\xFF\xFE\x00", b"A = \nB\n", b"A = Shift\nWhat = 1\n"].into_iter().enumerate() {
            let s = Scratch::new(&format!("carry-bad-{at}"));
            std::fs::create_dir_all(s.0.data()).unwrap();
            std::fs::write(s.0.data().join("bindings.ini"), bytes).unwrap();
            settle(&s.0, &Config::default()).unwrap();
            let doc = settings::load(&settings::path(&s.0)).unwrap();
            assert!(doc.section(settings::KEYS).next().is_none() && doc.get("controls", "preset").is_none(), "{at}");
            assert_eq!(report(&s.0).unwrap().left.len(), 1, "{at}: the page says so");
        }
    }

    #[test]
    fn a_file_that_is_there_is_not_written_over() {
        let s = Scratch::new("carry-there");
        let path = settings::path(&s.0);
        std::fs::create_dir_all(path.parent().unwrap()).unwrap();
        std::fs::write(&path, "[graphics]\nupscaler = \"off\"\n[later]\nkept = 7\n").unwrap();
        settle(&s.0, &with(&[("upscaler", "fsr"), ("vignette", "off")])).unwrap();
        let doc = settings::load(&path).unwrap();
        assert_eq!((word(&doc, "graphics.upscaler"), word(&doc, "graphics.vignette")), ("off".into(), "off".into()));
        assert_eq!(doc.get("later", "kept"), Some(&UnifiedValue::Int(7)));
        assert!(Path::new(&report(&s.0).unwrap().copies).join("suspect.toml").is_file());
    }

    /// The engine fills in its defaults only from a file that is there.
    #[test]
    fn a_new_player_gets_a_file_with_the_keys_of_a_pc_alone() {
        let s = Scratch::new("carry-new");
        settle(&s.0, &Config::default()).unwrap();
        let doc = settings::load(&settings::path(&s.0)).unwrap();
        assert_eq!(doc.get("meta", "schema_version"), Some(&UnifiedValue::Int(1)));
        let said: Vec<(String, String)> = settings::all().filter(|d| doc.get(d.section(), d.key()).is_some()).map(|d| (d.id(), d.read(&doc))).collect();
        assert!(said.len() == 2 && settings::PC_KEYS.iter().all(|(id, word)| said.contains(&(id.to_string(), word.to_string()))), "{said:?}");
        let r = report(&s.0).unwrap();
        assert!(r.brought.is_empty() && r.left.is_empty() && r.copies.is_empty());
        // A file deleted by hand is made again, and nothing is brought a second time.
        std::fs::remove_file(settings::path(&s.0)).unwrap();
        settle(&s.0, &with(&[("vignette", "off")])).unwrap();
        assert_eq!(word(&settings::load(&settings::path(&s.0)).unwrap(), "graphics.vignette"), "on");
    }

    #[test]
    fn a_new_install_on_an_rtx_card_has_ray_reconstruction_on_and_who_turns_it_off_keeps_it_off() {
        let rr = |s: &Scratch| word(&settings::load(&settings::path(&s.0)).unwrap(), "graphics.ray_reconstruction");
        for (arch, want) in [(Arch::Turing, "on"), (Arch::Blackwell, "on"), (Arch::TuringGtx, "off"), (Arch::Unknown, "off")] {
            let s = Scratch::new(&format!("carry-rr-{arch:?}"));
            super::settle(&s.0, &Config::default(), arch).unwrap();
            assert_eq!(rr(&s), want, "{arch:?}");
            settings::change(&s.0, &[settings::Change { id: "graphics.ray_reconstruction".into(), value: None }]).unwrap();
            super::settle(&s.0, &Config::default(), arch).unwrap();
            assert_eq!(rr(&s), "off", "{arch:?}");
        }
        // Not new: a file of either kind of engine, or a choice made in this window.
        let s = Scratch::new("carry-rr-chosen");
        super::settle(&s.0, &with(&[("ray_reconstruction", "off")]), Arch::Ampere).unwrap();
        assert_eq!(rr(&s), "off");
        for (name, ini) in [("carry-rr-toml", false), ("carry-rr-ini", true)] {
            let s = Scratch::new(name);
            let path = if ini { crate::engine::ini_path(&s.0) } else { settings::path(&s.0) };
            std::fs::create_dir_all(path.parent().unwrap()).unwrap();
            std::fs::write(&path, if ini { "upscaler = dlss\n" } else { "[graphics]\nupscaler = \"dlss\"\n" }).unwrap();
            super::settle(&s.0, &Config::default(), Arch::Ampere).unwrap();
            assert_eq!(rr(&s), "off", "{name}");
        }
    }

    #[test]
    fn the_keys_of_a_pc_are_given_to_a_new_install_and_only_offered_to_who_never_chose_any() {
        let file = |s: &Scratch, path: PathBuf, text: &str| {
            std::fs::create_dir_all(s.0.data()).unwrap();
            std::fs::write(path, text).unwrap();
        };
        let keys = |s: &Scratch| {
            let doc = settings::load(&settings::path(&s.0)).unwrap();
            (word(&doc, "controls.preset"), word(&doc, "controls.keyboard_driving"))
        };
        let offer = |s: &Scratch, cfg: &Config| controls(&s.0, cfg).unwrap().offer;
        let cfg = Config::default();
        let pick = |s: &Scratch, id: &str, word: Option<&str>| settings::change(&s.0, &[settings::Change { id: id.into(), value: word.map(str::to_string) }]).unwrap();

        // New: given once, never offered, and who goes back to the engine's keeps them.
        let s = Scratch::new("carry-pc-keys");
        assert!(!offer(&s, &cfg) && !settings::path(&s.0).exists(), "looking writes nothing");
        settle(&s.0, &cfg).unwrap();
        assert_eq!((keys(&s), offer(&s, &cfg)), (("classic".into(), "on".into()), false));
        pick(&s, "controls.preset", None);
        settle(&s.0, &cfg).unwrap();
        assert_eq!((keys(&s), offer(&s, &cfg)), (("default".into(), "on".into()), false));

        // Any file of before: nothing changes by itself, and they are offered until the answer.
        let toml = "[controls]\npreset = \"default\"\nbindings_rev = 2\nkeyboard_driving = false\nsensitivity = 1.5\n[controls.bindings]\nstick_drag_range = \"300\"\n";
        for (name, text) in [("suspect.toml", toml), ("suspect.toml", "[graphics]\nvignette = false\n"), ("settings.ini", "")] {
            let s = Scratch::new(&format!("carry-pc-keys-{}-{}", name.len(), text.len()));
            let path = if text.is_empty() { crate::engine::ini_path(&s.0) } else { settings::path(&s.0) };
            std::fs::create_dir_all(path.parent().unwrap()).unwrap();
            file(&s, path, if text.is_empty() { "vignette = off\n" } else { text });
            for _ in 0..2 {
                assert!(offer(&s, &cfg), "{name}");
                settle(&s.0, &cfg).unwrap();
                assert_eq!(keys(&s), ("default".into(), "off".into()), "{name}");
            }
            assert!(!offer(&s, &Config { keys_told: true, ..Config::default() }), "answered");
            pick(&s, "controls.preset", Some("vodka"));
            assert!(!offer(&s, &cfg), "chosen here");
        }

        // Who has keys of their own, now or kept, or plays without the keyboard, is not asked.
        for (at, text) in ["preset = \"classic\"\n", "preset = \"vodka\"\n", "preset = \"custom\"\n", "kbm_enabled = false\n", "bindings_rev = 2\n[controls.bindings]\njump = \"J\"\n"].into_iter().enumerate() {
            let s = Scratch::new(&format!("carry-pc-keys-own-{at}"));
            file(&s, settings::path(&s.0), &format!("[controls]\n{text}"));
            settle(&s.0, &cfg).unwrap();
            assert!(!offer(&s, &cfg), "{text}");
            if text.contains("jump") {
                pick(&s, "controls.preset", None);
                assert!(!offer(&s, &cfg), "theirs are kept beside");
            }
        }
        // A file of keys of 1.x alone: not new.
        let s = Scratch::new("carry-pc-keys-1x");
        file(&s, s.0.data().join("bindings.ini"), "Jump = Space\n");
        settle(&s.0, &cfg).unwrap();
        assert_eq!(keys(&s).0, "default");
    }

    #[test]
    fn the_controls_of_the_first_page_are_what_the_options_say() {
        let s = Scratch::new("carry-controls");
        let cfg = Config::default();
        settle(&s.0, &cfg).unwrap();
        let mode = || controls(&s.0, &cfg).unwrap().mode;
        assert_eq!(mode(), "auto");
        for (id, word, want) in [("controls.prompts", "keys", "keys"), ("controls.kbm_enabled", "off", "pad"), ("controls.prompts", "xbox", "pad"), ("controls.kbm_enabled", "on", "auto")] {
            settings::change(&s.0, &[settings::Change { id: id.into(), value: Some(word.into()) }]).unwrap();
            assert_eq!(mode(), want, "{id} {word}");
        }
    }

    #[test]
    fn the_opennr_build_is_chosen_once_on_the_cards_that_need_it() {
        let route = |s: &Scratch| word(&settings::load(&settings::path(&s.0)).unwrap(), "suspect.neural_rendering_route");
        let engine = |s: &Scratch, model: bool| {
            let root = s.0.versions().join("v3.0.0");
            std::fs::create_dir_all(root.join(crate::nvfiles::OPENNR_FOLDER)).unwrap();
            std::fs::write(root.join(crate::home::ENGINE_EXE), "x").unwrap();
            if model {
                std::fs::File::create(root.join(crate::nvfiles::OPENNR.name)).unwrap().set_len(crate::nvfiles::OPENNR.size).unwrap();
            }
        };
        let cfg = Config::default();
        let pick = |s: &Scratch, word: Option<&str>| settings::change(&s.0, &[settings::Change { id: "suspect.neural_rendering_route".into(), value: word.map(str::to_string) }]).unwrap();
        let s = Scratch::new("carry-route");
        engine(&s, false);
        super::settle(&s.0, &cfg, Arch::Ampere).unwrap();
        assert_eq!(route(&s), "nvidia", "without the build");
        engine(&s, true);
        super::settle(&s.0, &cfg, Arch::Blackwell).unwrap();
        assert_eq!(route(&s), "nvidia", "RTX 50 has NVIDIA's own");
        super::settle(&s.0, &cfg, Arch::Ampere).unwrap();
        assert_eq!(route(&s), "opennr");
        pick(&s, None);
        super::settle(&s.0, &cfg, Arch::Ampere).unwrap();
        assert_eq!(route(&s), "nvidia", "the player's choice stays");
        // Chosen by the player before there was anything to choose for them.
        let s = Scratch::new("carry-route-own");
        engine(&s, false);
        super::settle(&s.0, &cfg, Arch::Ada).unwrap();
        pick(&s, Some("opennr"));
        super::settle(&s.0, &cfg, Arch::Ada).unwrap();
        pick(&s, Some("nvidia"));
        engine(&s, true);
        super::settle(&s.0, &cfg, Arch::Ada).unwrap();
        assert_eq!(route(&s), "nvidia");
    }

    #[test]
    fn an_add_on_in_the_game_files_is_on_until_the_player_says_otherwise() {
        let s = Scratch::new("carry-addons");
        let game = s.0.root.join("game");
        std::fs::create_dir_all(game.join("DLC")).unwrap();
        std::fs::write(game.join(crate::home::GAME_EXE), "x").unwrap();
        std::fs::write(game.join("DLC").join("MicrosoftGame.config"), "<Game><StoreId>9PLVSSH8849X</StoreId></Game>").unwrap();
        let cfg = Config { game_dir: game.display().to_string(), ..Config::default() };
        settle(&s.0, &cfg).unwrap();
        let now = || settings::load(&settings::path(&s.0)).unwrap();
        assert_eq!((word(&now(), "addons.vice_city_pack"), word(&now(), "addons.ultimate_edition")), ("on".into(), "off".into()));
        settings::change(&s.0, &[settings::Change { id: "addons.vice_city_pack".into(), value: Some("off".into()) }]).unwrap();
        settle(&s.0, &cfg).unwrap();
        assert_eq!(word(&now(), "addons.vice_city_pack"), "off");
    }
}