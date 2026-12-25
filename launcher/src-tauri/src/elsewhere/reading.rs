// SPDX-License-Identifier: GPL-3.0-or-later
//! What the files of another launcher say, as options of these engines: text in, options out. No file is opened here.
//!
//! Two families. Tequila, VODKA and VIctory Bogdy have the engine's `settings.ini`, the keys in `bindings.ini` and
//! their own options in a JSON file; larp-more-better has one `lmb.toml` with the tables these engines come from, and
//! before 0.7 a set of ini files. Coroq and Kelvaroq are of neither: theirs is in [`coroq`]. The names, the words and
//! the defaults of each are of their published sources (GPL-3.0-or-later; `NOTICE.md`). Those of VODKA are the ones
//! Tequila reads of it.
//!
//! What another launcher left at its own default is no choice of the player's and says nothing. Its paths, its
//! accounts and the values of its environment variables are never given out.

use crate::carry::{self, Left, To};
use crate::old_keys::{self, Pad};
use crate::settings::{self, Def};
use serde_json::{Map, Value};
use std::collections::BTreeMap;
use suspect_settings_core::toml::{migrate_in_place, UnifiedDoc, UnifiedValue};
use suspect_settings_core::{offered, share};

pub mod coroq;

/// The layout of the keys that these engines read as it is (`suspect-hle` `mouse.rs`).
const KEYS_REV: i64 = 2;
/// Of what has no place here, the most that is listed.
const MOST_LEFT: usize = 200;

/// The keys of the other launcher.
#[derive(Clone, Debug, Default, PartialEq)]
pub enum Keys {
    #[default]
    None,
    /// The text of a `bindings.ini` ([`old_keys`]).
    File(String),
    /// Those of `[controls.bindings]`, with the layout they belong to.
    Listed { preset: &'static str, keys: Vec<(String, String)> },
}

/// What was read.
#[derive(Clone, Debug, Default)]
pub struct Read {
    pub version: String,
    /// The options here by id with their words, each checked by [`value_of`]. The last of an option counts.
    pub options: Vec<(String, String)>,
    pub left: Vec<Left>,
    pub keys: Keys,
    /// The game's folder as the file says it: nobody has looked at it yet.
    pub game: String,
    /// "newer", "lines" (some do not read), "options_broken", "data_elsewhere", "keys_elsewhere" or "file_broken".
    pub notes: Vec<&'static str>,
}

/// What an option of these engines holds for `word`: by its table, or one of the few the engine reads beside them.
pub fn value_of(id: &str, word: &str) -> Option<UnifiedValue> {
    if let Some(def) = settings::find(id) {
        return def.value(word).filter(|v| offered::option(def.section(), def.key()) && def.word(v).is_some_and(|w| offered::word(def.section(), def.key(), &w)));
    }
    let switch = || UnifiedValue::from(word).as_bool().map(UnifiedValue::Bool);
    match id {
        "controls.sensitivity" => word.parse::<f64>().ok().filter(|v| (0.05..=10.0).contains(v)).map(UnifiedValue::Float),
        "controls.invert_y" | "controls.wheel_invert" | "controls.native_aim" | "controls.menu_mouse" | "controls.shift_sprint_toggle" => switch(),
        "controls.vehicle_auto_center" if word == "auto" => Some(word.into()),
        "controls.vehicle_auto_center" => UnifiedValue::from(word).as_bool().map(|on| if on { "on" } else { "off" }.into()),
        _ => {
            let (section, key) = id.rsplit_once('.')?;
            let row = share::ROWS.iter().find(|r| section == settings::TITLE && r.is(section, key))?;
            row.words.iter().find(|w| w.eq_ignore_ascii_case(word)).map(|w| UnifiedValue::from(*w))
        }
    }
}

/// A value to show: nothing that may be a path, an address or a page of text.
fn short(value: &str) -> String {
    let value = value.trim();
    let plain = value.chars().count() <= 40 && !value.starts_with('/') && !value.contains(['\\', ':', '@']) && !value.chars().any(char::is_control);
    if plain { value.into() } else { String::new() }
}

fn name_ok(name: &str) -> bool {
    !name.is_empty() && name.len() <= 80 && name.bytes().all(|b| b.is_ascii_alphanumeric() || matches!(b, b'_' | b'.' | b'-'))
}

/// A version as the file writes it, or nothing.
fn version(text: &str) -> String {
    let text = text.trim().trim_start_matches(['v', 'V']);
    let ok = text.len() <= 24 && text.starts_with(|c: char| c.is_ascii_digit()) && name_ok(text);
    if ok { text.into() } else { String::new() }
}

impl Read {
    /// The option takes the word, or both are told as left.
    fn take(&mut self, id: &str, word: &str, old: &str, value: &str) {
        if value_of(id, word).is_none() {
            let known = settings::find(id).is_none_or(|d| offered::option(d.section(), d.key()));
            return self.leave(old, value, if known { "value" } else { "none" });
        }
        // In the option's own way of writing it.
        let word = settings::find(id).and_then(|def| def.word(&def.value(word)?)).unwrap_or_else(|| match value_of(id, word) {
            Some(UnifiedValue::Str(word)) => word,
            _ => word.to_ascii_lowercase(),
        });
        self.options.retain(|(there, _)| there != id);
        self.options.push((id.into(), word));
    }

    fn leave(&mut self, old: &str, value: &str, why: &str) {
        if name_ok(old) && self.left.len() < MOST_LEFT && !self.left.iter().any(|l| l.old == old) {
            self.left.push(Left { old: old.into(), value: short(value), why: why.into() });
        }
    }

    fn note(&mut self, note: &'static str) {
        if !self.notes.contains(&note) {
            self.notes.push(note);
        }
    }

    /// Something of the files read.
    pub fn any(&self) -> bool {
        self.says() || !self.game.is_empty() || !self.version.is_empty()
    }

    /// The player chose something there, whether it has a place here or not.
    pub fn says(&self) -> bool {
        self.brings() || !self.left.is_empty()
    }

    /// Something of it has a place here.
    pub fn brings(&self) -> bool {
        !self.options.is_empty() || self.keys != Keys::None
    }
}

// ---- settings.ini ----

/// Whether the text can be one: some line of it says something, and nothing in it is binary.
pub fn is_ini(text: &str) -> bool {
    !text.contains('\0') && carry::values(text).any(|(k, _)| name_ok(&k))
}

/// The options the engine of these launchers ignores or holds at one value whatever the file says.
const HELD: [&str; 4] = ["directional_screen_space_shadow_quality", "vrs_enabled", "volumetrics_raymarch_resolution_unclamped", "tree_tessellation_enabled"];

/// `settings.ini`, by the names of the engines before the one file.
pub fn ini(read: &mut Read, text: &str) {
    let all: BTreeMap<String, String> = carry::values(text).map(|(k, v)| (k.to_ascii_lowercase(), v)).collect();
    if text.lines().any(|l| !l.trim().is_empty() && !l.trim_start_matches('\u{feff}').trim().starts_with([';', '#', '[']) && !l.contains('=')) {
        read.note("lines");
    }
    options(read, &all);
}

/// The word of a choice that the file gives by its number, as those engines take it too (the tables of Tequila's
/// `settings.rs`). The options left out have the same numbers here.
/// `None`: it is no number, or of no such option; an error: none of its choices has it.
fn by_number(key: &str, word: &str) -> Option<Result<String, ()>> {
    let number = word.parse::<f64>().ok().filter(|n| n.is_finite())?;
    let words: &[&str] = match key {
        "display_mode" => &["windowed", "borderless"],
        "hdr" | "frame_warp" => &["off", "on"],
        "upscaler" => &["off", "dlss", "fsr", "xess"],
        "upscaler_sharpener" => &["rcas", "cas"],
        "frame_generator" => &["", "dlss", "fsr", "xess"],
        "frame_generation" => &["off", "2x", "3x", "4x"],
        "reflex" => &["off", "on", "boost"],
        "texture_detail" => &["full", "1 level down", "2 levels down"],
        "scaling_mode" => &["1/1", "1/2", "2/3", "3/4", "4/5", "5/6", "7/8", "9/10", "11/12", "14/15", "29/30"],
        "neural_rendering_scale" | "draw_scale" | "crowd_density" | "traffic_density" | "panel_scale" | "panel_opacity" => return Some(Ok(format!("{}%", (number * 100.0).round()))),
        _ => return None,
    };
    let word = words.iter().enumerate().find(|(at, w)| *at as f64 == number && !w.is_empty());
    Some(word.map(|(_, w)| (*w).into()).ok_or(()))
}

fn options(read: &mut Read, all: &BTreeMap<String, String>) {
    let word_of = |key: &str, value: &str| by_number(key, value).unwrap_or_else(|| Ok(value.to_ascii_lowercase()));
    let warps = all.get("frame_warp").is_some_and(|v| word_of("frame_warp", v).as_deref() == Ok("on"));
    for (key, value) in all {
        let Ok(word) = word_of(key, value) else {
            read.leave(key, value, "value");
            continue;
        };
        match (key.as_str(), word.as_str()) {
            (_, "" | "default") => {}
            // The engine writes a size of its own there: one the player picked has a mark beside it.
            ("resolution", _) if !all.contains_key("resolution_picked") => {}
            // Frame Warp was over Reflex there too.
            ("reflex", _) if warps => {}
            ("upscaler_mode", _) => {
                let mode = match word.as_str() {
                    "1" | "1.0" => "native",
                    "0.77" => "ultra-quality",
                    "0.7" | "high quality" => "70%",
                    "0.6667" | "0.67" => "quality",
                    "0.58" => "balanced",
                    "0.5" => "perf",
                    "0.3333" | "0.33" => "ultra-perf",
                    other => other,
                };
                read.take("graphics.upscaler_mode", mode, key, value);
            }
            ("rr_preset", _) => read.take("graphics.game.rr_preset", &word, key, value),
            ("beer_rr", _) => read.take("graphics.rr_raw", &word, key, value),
            ("panel_opacity", _) => read.take("suspect.monitor_opacity", &word, key, value),
            ("vram_target", _) => read.take("graphics.vram_limit", &word, key, value),
            ("mouse_invert_y", _) => read.take("controls.invert_y", &word, key, value),
            ("mouse_sensitivity", _) => {
                let times = word.strip_suffix('%').and_then(|n| n.parse::<f64>().ok()).map(|n| n / 100.0).or_else(|| word.parse().ok());
                match times {
                    Some(times) => read.take("controls.sensitivity", &times.to_string(), key, value),
                    None => read.leave(key, value, "value"),
                }
            }
            (held, "0" | "off") if HELD.contains(&held) => {}
            (held, _) if HELD.contains(&held) => read.leave(key, value, "none"),
            _ => match carry::to(key, &word) {
                To::Nothing => {}
                To::Left(why) => read.leave(key, value, why),
                To::Is(options) => {
                    for (id, word) in options {
                        read.take(id, &word, key, value);
                    }
                }
            },
        }
    }
}

// ---- bindings.ini ----

/// Whether the text is of keys and not of settings.
pub fn is_keys(text: &str) -> bool {
    carry::values(text).any(|(k, _)| ["MoveUp", "DpadUp", "AimSensitivity", "SprintMode"].iter().any(|n| n.eq_ignore_ascii_case(&k)))
}

/// Whose file of keys it is, for what it does not say.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum By {
    Tequila,
    Vodka,
    /// Another's of the family, or nobody knows whose.
    Other,
}

pub fn keys(read: &mut Read, text: &str, by: By) {
    // Tequila goes past the line that turned the keyboard off in others.
    let text: String = text.lines().filter(|l| by == By::Other || !l.trim().to_ascii_lowercase().starts_with("enabled")).map(|l| format!("{l}\n")).collect();
    // Its engine has the native actions on for a file from before them. Of the others' nothing is known.
    match old_keys::says(&text, (by == By::Tequila).then_some(true)) {
        Some(said) => {
            for (old, id, word) in said.put {
                read.take(id, &word, old, &word);
            }
            for (old, key) in said.taken {
                read.leave(old, &key, "taken");
            }
            read.keys = Keys::File(text);
        }
        None => read.leave("bindings.ini", "", "unread"),
    }
}

// ---- Tequila and VODKA ----

/// The launch options as those launchers write them when nobody touched them.
const UNTOUCHED: &[(&str, &str)] = &[
    ("resolution", "default"), ("skipIntro", "on"), ("ultimateEdition", "off"), ("viceCityPack", "off"), ("dlssPreset", "default"), ("dlssInt8", "off"),
    ("mipBias", "stable"), ("mipBias", "0"), ("prepareMode", "fast"), ("cpuProfile", "custom"), ("subrenderWorkers", "0"), ("lazyPipelines", "off"),
    ("perfOverlay", "off"), ("ultrawide", "off"), ("allowTearing", "on"), ("vsync", "off"), ("asyncCompute", "on"), ("weatherFix", "on"),
    ("dsTriggers", "on"), ("dsTriggerStrength", "strong"), ("dsLightbar", "dynamic"), ("xboxLed", "auto"), ("dsHaptics", "on"), ("dsSpeaker", "on"),
    ("dsPoliceRadio", "on"), ("dsPs5Feel", "auto"), ("dsHapticsLog", "off"), ("useMfgUnlocker", "on"), ("texturePolicy", "default"), ("rainBarriers", "default"),
];
/// Marks of the file, what that launcher decides by the PC, and what the engine there takes no other value of.
const NO_CHOICE: [&str; 7] = ["prewarmReviewed", "workersReviewed", "weatherFixReviewed", "consoleReviewed", "quadPrewarm", "rt", "mfgUnlocker"];

fn said(v: &Value) -> Option<String> {
    match v {
        Value::Null => Some(String::new()),
        Value::Bool(on) => Some(if *on { "on" } else { "off" }.into()),
        Value::Number(n) => Some(n.to_string()),
        Value::String(text) => Some(text.trim().into()),
        _ => None,
    }
}

/// Whether the options of a file are known to be the player's where it wrote some by itself.
#[derive(Clone, Copy, Debug, PartialEq)]
enum Marks {
    /// Its own marks say it.
    InTheFile,
    /// It is of a version that had looked at them all.
    Reviewed,
}

/// `roomy`: this card has the memory for the textures of Series X, by that launcher's own measure.
fn launch(read: &mut Read, all: &Map<String, Value>, marks: Marks, roomy: bool) {
    let reviewed = |mark: &str| marks == Marks::Reviewed || all.get(mark).and_then(Value::as_bool) == Some(true);
    for (key, v) in all {
        let Some(value) = said(v) else { continue };
        let word = value.to_ascii_lowercase();
        if value.is_empty() || NO_CHOICE.contains(&key.as_str()) || UNTOUCHED.contains(&(key.as_str(), word.as_str())) {
            continue;
        }
        let gain = || v.as_i64().map(|db| db.clamp(-12, 12).to_string()).unwrap_or_default();
        let (id, word) = match (key.as_str(), word.as_str()) {
            // An older file has Series S, and no weather fix, without anybody having asked for them. Tequila takes the
            // first for a choice only where the card has little memory, and the second never (`config.rs`, `review_*`).
            ("console", "series-s") if roomy && !reviewed("consoleReviewed") => {
                read.leave(key, &value, "unsure");
                continue;
            }
            ("weatherFix", _) if !reviewed("weatherFixReviewed") => {
                read.leave(key, &value, "unsure");
                continue;
            }
            ("console", _) => ("meta.console", word),
            ("resolution", _) => ("display.resolution", word),
            ("skipIntro", _) => ("graphics.movies", "all".into()),
            ("streamBudget", _) => ("graphics.stream_budget", word),
            ("cardBudget", _) => ("graphics.card_budget", word),
            ("keptMipsMb", _) => ("suspect.kept_textures_mb", word),
            ("ultimateEdition", _) => ("addons.ultimate_edition", word),
            ("viceCityPack", _) => ("addons.vice_city_pack", word),
            ("dlssPreset", _) => ("graphics.dlss_preset", word),
            ("ultrawide", _) => ("suspect.ultrawide", word),
            // The display of the frame rate, there without levels.
            ("perfOverlay", _) => ("suspect.monitor", "compact".into()),
            ("allowTearing", _) => ("display.no_tearing", "on".into()),
            ("vsync", _) => ("display.vsync", word),
            ("weatherFix", _) => ("graphics.weather_fix", word),
            ("dsTriggers", _) => ("controls.ds_triggers", word),
            ("dsHaptics", _) => ("controls.ds_haptics", word),
            ("dsSpeaker", _) => ("controls.ds_speaker", word),
            ("dsPoliceRadio", _) => ("controls.ds_police_radio", word),
            ("dsPs5Feel", _) => ("controls.ds_ps5_feel", word),
            ("dsHapticsGainDb", _) => ("controls.ds_haptics_gain", gain()),
            ("dsSpeakerGainDb", _) => ("controls.ds_speaker_gain", gain()),
            ("dsTriggerStrength", _) => {
                read.take("suspect.ds_strength_left", &word, key, &value);
                ("suspect.ds_strength_right", word)
            }
            ("dsLightbar", _) => ("suspect.ds_lightbar_color", match word.as_str() { "orange" => "amber".into(), "pink" | "tequila" => "magenta".into(), _ => word }),
            ("useMfgUnlocker", _) => ("graphics.mfg_unlocker", word),
            _ => {
                read.leave(key, &value, "none");
                continue;
            }
        };
        read.take(id, &word, key, &value);
    }
}

fn json(text: &str) -> Option<Map<String, Value>> {
    match serde_json::from_str(text.trim_start_matches('\u{feff}')) {
        Ok(Value::Object(all)) => Some(all),
        _ => None,
    }
}

/// From this memory on (MB) Tequila starts on Series X (`settings.rs`, `series_x_for_vram`).
const ROOMY_MB: u64 = 11 * 1024;

/// `launcher-config.json`. What it says of paths is not followed: the caller tells the player where to look.
pub fn profile(read: &mut Read, text: &str, vram_mb: u64) {
    let Some(all) = json(text) else { return read.note("options_broken") };
    let path = |name: &str| all.get("paths").and_then(|p| p.get(name)).and_then(Value::as_str).unwrap_or_default().trim().to_string();
    read.game = path("gameDir");
    if let Some(Value::Object(options)) = all.get("launch") {
        launch(read, options, Marks::InTheFile, vram_mb >= ROOMY_MB);
    }
}

/// Where `launcher-config.json` says the engine's data and the keys are, to know whether they are where one looks.
pub fn places(text: &str) -> [String; 3] {
    let all = json(text).unwrap_or_default();
    ["dataDir", "bindings", "gameDir"].map(|name| all.get("paths").and_then(|p| p.get(name)).and_then(Value::as_str).unwrap_or_default().trim().to_string())
}

/// The settings a Tequila player gives to another.
pub fn shared(text: &str) -> Result<Read, String> {
    let all = json(text).ok_or("import_broken")?;
    if all.get("format").and_then(Value::as_str) != Some("tequila-settings") {
        return Err("import_unknown".into());
    }
    if all.get("version").and_then(Value::as_u64).is_none_or(|v| v > 1) {
        return Err("import_newer".into());
    }
    let mut read = Read { version: version(all.get("tequila").and_then(Value::as_str).unwrap_or_default()), ..Read::default() };
    if let Some(Value::Object(options)) = all.get("launch") {
        // The marks stay out of what is shared (`share.rs`), which only versions with all of them write.
        launch(&mut read, options, Marks::Reviewed, false);
    }
    if let Some(Value::Object(settings)) = all.get("settings") {
        options(&mut read, &settings.iter().filter_map(|(k, v)| Some((k.to_ascii_lowercase(), said(v)?))).collect());
    }
    Ok(read)
}

// ---- VIctory Bogdy ----

/// What that launcher gives everybody for an AMD card, which says nothing of what this player wants of an NVIDIA one.
const GIVEN: [(&str, &str); 4] = [("upscaler", "fsr"), ("frame_generator", "fsr"), ("upscaler_sharpening", "1"), ("frame_generation", "2x")];

/// Its `config.json` and `settings.ini`; one or both may be missing ("").
pub fn bogdy(config: &str, ini_text: &str) -> Read {
    let mut read = Read::default();
    let all = json(config).unwrap_or_default();
    if !config.is_empty() && all.is_empty() {
        read.note("options_broken");
    }
    let text = |name: &str| all.get(name).and_then(said).unwrap_or_default().to_ascii_lowercase();
    let yes = |name: &str| text(name) == "on";
    let mut chosen: BTreeMap<String, String> = carry::values(ini_text).map(|(k, v)| (k.to_ascii_lowercase(), v)).collect();
    // The options of its window go over the file at each start.
    if let Some(Value::Object(over)) = all.get("f10") {
        chosen.extend(over.iter().filter_map(|(k, v)| Some((k.to_ascii_lowercase(), said(v)?))));
    }
    for (key, given) in GIVEN {
        if chosen.get(key).is_some_and(|v| v.eq_ignore_ascii_case(given)) {
            chosen.remove(key);
        }
    }
    for (name, hdr) in [("hdr_on", "on"), ("hdr_off", "off")] {
        if yes(name) {
            chosen.insert("hdr".into(), hdr.into());
        }
    }
    let of_file = chosen.remove("picture_mode").unwrap_or_default();
    let picture = Some(text("own_picture")).filter(|p| !p.is_empty()).unwrap_or(of_file).to_ascii_lowercase();
    if !matches!(picture.as_str(), "" | "default" | "custom" | "none") {
        read.take("suspect.picture_mode", crate::options::picture_name(&picture), "own_picture", &picture);
    }
    options(&mut read, &chosen);
    if yes("rt_chosen") {
        let word = if text("ray_tracing") == "off" { "off" } else { "hardware" };
        read.take("suspect.host_ray_tracing", word, "ray_tracing", &text("ray_tracing"));
    }
    match text("nv_frame_generation").as_str() {
        "" | "default" | "auto" | "dlss" => {}
        word => read.take("graphics.fg_backend", word, "nv_frame_generation", word),
    }
    if text("mfg_unlocker") == "off" {
        read.take("graphics.mfg_unlocker", "off", "mfg_unlocker", "off");
    }
    if text("skip_intro") == "off" {
        read.take("graphics.movies", "all", "skip_intro", "off");
    }
    for (name, id) in [("ultrawide", "suspect.ultrawide"), ("vehicle_auto_center", "controls.vehicle_auto_center")] {
        let word = text(name);
        if !matches!(word.as_str(), "" | "default") {
            read.take(id, &word, name, &word);
        }
    }
    if yes("vram_manual") {
        let number = |name: &str| all.get(name).and_then(Value::as_u64).filter(|n| *n > 0);
        // The caps here go by five.
        if let Some(room) = number("texture_room") {
            read.take("graphics.vram_limit", &(room / 5 * 5).clamp(50, 95).to_string(), "texture_room", &room.to_string());
        }
        for (name, id) in [("stream_budget_mb", "graphics.stream_budget"), ("kept_mips_mb", "suspect.kept_textures_mb"), ("inflate_cache_mb", "suspect.inflate_cache_mb")] {
            if let Some(mb) = number(name) {
                read.take(id, &mb.to_string(), name, &mb.to_string());
            }
        }
    }
    read.game = all.get("game_dir").and_then(Value::as_str).unwrap_or_default().trim().into();
    read.version = version(all.get("selected").and_then(Value::as_str).unwrap_or_default());
    read
}

// ---- larp-more-better ----

/// What 0.7 and 0.6 wrote for who chose nothing, where 0.8.1 and these engines do otherwise.
const BEFORE_08: &str = "[display]\nhdr_tonemap = \"renodrt\"\nhdr_peak_nits = 1000\nhdr_paper_white = 200\n[graphics]\nupscaler = \"dlss-rr\"\nupscaler_mode = \"balanced\"\nframe_generator = \"dlss\"\nframe_generation = \"off\"\nstreamline = \"auto\"\nxess_fg = \"auto\"\nreflex = \"on\"\nframe_warp = \"off\"\nsharpen_mode = \"nis\"\n[controls]\npad_first_person = \"square_dpad_down\"\n[ui]\nperf_overlay = \"off\"\n";
const OF_080: &str = "[graphics]\nsharpen_mode = \"nis\"\n[controls]\npad_first_person = \"square_dpad_down\"\n";
const OF_081: &str = "[graphics]\nstreamline = \"auto\"\nxess_fg = \"auto\"\n";
/// The sections that hold options, and what of them is of that launcher or of that PC alone.
/// The switches of `[controls]` that the engine has beside its table, as they are when nobody touched them.
const SWITCHES: [(&str, bool); 5] = [("controls.invert_y", false), ("controls.wheel_invert", false), ("controls.shift_sprint_toggle", false), ("controls.native_aim", true), ("controls.menu_mouse", true)];
const OPTIONS: [&str; 8] = ["display", "graphics", "graphics.game", "raw_block", "controls", "addons", "ui", "achievements"];
const ITS_OWN: [&str; 11] = [
    "display.monitor", "display.vsync_before_auto", "controls.preset", "controls.bindings_rev", "ui.perf_overlay_style", "ui.hud_specs", "ui.boot_hint", "ui.check_updates", "ui.shader_toast", "display.frame_pacing", "graphics.ui_half",
];
/// The names the engine knows in `[controls.bindings]`.
const ACTIONS: &[&str] = &[
    "a", "b", "x", "y", "lb", "rb", "ls", "rs", "lt", "rt", "menu", "start", "pause", "view", "back", "select", "map", "sprint", "confirm", "jump", "reload", "cancel", "enter_vehicle", "interact",
    "weapon_wheel", "cover", "walkrunsprint", "walk_run_sprint", "crouch", "look_behind", "dpadup", "dpad_up", "dpaddown", "dpad_down", "dpadleft", "dpad_left", "dpadright", "dpad_right", "melee", "focus",
    "aim_key", "shoot_key", "moveup", "move_up", "movedown", "move_down", "moveleft", "move_left", "moveright", "move_right", "vehicle_throttle", "vehicle_brake", "handbrake", "rightstickmouse",
    "right_stick_mouse", "walk", "horn", "radio_wheel", "headlights", "left_stick_drag", "right_stick_drag", "partial_trigger", "half_trigger", "halftrigger", "flight_throttle_up", "flight_throttle_down",
    "flight_yaw_left", "flight_yaw_right", "flight_pitch_down", "flight_pitch_up", "flight_roll_left", "flight_roll_right", "flight_fire", "flight_gear",
];

/// `lmb.toml` of 0.7 and later.
pub fn lmb(text: &str) -> Result<Read, String> {
    if text.contains('\0') {
        return Err("import_broken".into());
    }
    let (raw, issues) = UnifiedDoc::parse_with_issues(text);
    if raw.section("suspect").next().is_some() {
        return Err("import_own".into());
    }
    if !OPTIONS.iter().chain(&["meta"]).any(|s| raw.section(s).next().is_some()) {
        return Err(if issues.is_empty() { "import_unknown" } else { "import_broken" }.into());
    }
    let word = |key: &str| raw.get("meta", key).and_then(UnifiedValue::scalar_text).unwrap_or_default();
    let mut read = Read { version: version(&word("last_version")), game: word("game_dir").trim().into(), ..Read::default() };
    if !issues.is_empty() {
        read.note("lines");
    }
    if raw.get("meta", "schema_version").and_then(UnifiedValue::scalar_text).and_then(|v| v.parse::<i64>().ok()).is_some_and(|v| v > 1) {
        read.note("newer");
    }
    let base = match read.version.as_str() {
        v if v.starts_with("0.7") => BEFORE_08,
        "0.8.0" => OF_080,
        _ => OF_081,
    };
    from_doc(&mut read, &raw, base);
    if word("console") == "series-s" {
        read.take("meta.console", "series-s", "meta.console", "series-s");
    }
    // The variables of that engine are not these engines'.
    for (name, _) in raw.section(settings::OVERRIDES) {
        read.leave(name, "", "none");
    }
    Ok(read)
}

fn from_doc(read: &mut Read, raw: &UnifiedDoc, base: &str) {
    let (mut doc, base) = (raw.clone(), settings::parse(base));
    migrate_in_place(&mut doc);
    for section in OPTIONS {
        for (key, v) in doc.section(section) {
            let id = format!("{section}.{key}");
            // One of this name is as that version left it.
            if ITS_OWN.contains(&id.as_str()) || base.get(section, key) == Some(v) {
                continue;
            }
            let text = match v {
                UnifiedValue::Array(items) => items.iter().filter_map(UnifiedValue::scalar_text).collect::<Vec<_>>().join(", "),
                v => v.scalar_text().unwrap_or_default(),
            };
            match (id.as_str(), text.as_str()) {
                ("display.window_mode", "fullscreen") => {}
                ("ui.perf_overlay", "mini") if read.version.starts_with("0.7") => read.take("suspect.monitor", "compact", &id, &text),
                ("ui.perf_overlay", "medium" | "full") => read.take("suspect.monitor", "advanced", &id, &text),
                ("ui.perf_overlay", _) => {}
                ("ui.panel_corner", _) => {}
                ("controls.sensitivity", _) if text.parse() == Ok(1.0) => {}
                (switch, _) if SWITCHES.iter().any(|(id, own)| *id == switch && v.as_bool() == Some(*own)) => {}
                _ => match settings::find(&id) {
                    Some(def) => match def.word(v) {
                        Some(word) if !matches!(def, Def::Raw(_)) && word == def.read(&base) => {}
                        Some(word) => read.take(&id, &word, &id, &text),
                        None => read.leave(&id, &text, if offered::option(section, key) { "value" } else { "none" }),
                    },
                    None if section == settings::TITLE && matches!(text.as_str(), "" | "default") => {}
                    None if section == settings::TITLE && !share::ROWS.iter().any(|r| r.is(section, key)) => read.leave(&id, &text, "none"),
                    None if section == settings::TITLE || section == "controls" && value_of(&id, &text).is_some() => read.take(&id, &text, &id, &text),
                    None => read.leave(&id, &text, "none"),
                },
            }
        }
    }
    // Its monitor is at the right when nobody moved it, and the one here at the left.
    let corner = doc.get("ui", "panel_corner").and_then(UnifiedValue::scalar_text).unwrap_or_default().to_ascii_lowercase().replace('_', "-");
    let moved = !matches!(corner.as_str(), "" | "default" | "right" | "top-right");
    if moved || read.options.iter().any(|(id, _)| id == "suspect.monitor") {
        let corner = if moved { corner.as_str() } else { "top-right" };
        read.take("suspect.monitor_corner", corner, "ui.panel_corner", corner);
    }
    let layout = doc.get("controls", "preset").and_then(UnifiedValue::scalar_text).unwrap_or_default().to_ascii_lowercase();
    let preset = ["classic", "vodka", "custom"].into_iter().find(|p| *p == layout).unwrap_or("default");
    let rev = doc.get("controls", "bindings_rev").and_then(UnifiedValue::scalar_text).and_then(|v| v.parse::<i64>().ok()).unwrap_or(0);
    // Before 0.7.1 the file kept keys of a layout after it was changed: only the player's own were used.
    let used = rev >= KEYS_REV || preset == "custom";
    let mut keys = Vec::new();
    for (action, v) in doc.section(settings::KEYS).filter(|_| used) {
        let text = v.scalar_text().unwrap_or_default();
        match binding(action, &text) {
            Some(keys_of) => keys.push((action.to_string(), keys_of)),
            None => read.leave(&format!("{}.{action}", settings::KEYS), &text, "value"),
        }
    }
    if !keys.is_empty() {
        read.keys = Keys::Listed { preset, keys };
    } else if preset != "default" && preset != "custom" {
        read.take(settings::PRESET, preset, settings::PRESET, preset);
    }
}

/// The keys of an action, in the engine's own names. `None`: these engines do not know one of them.
fn binding(action: &str, text: &str) -> Option<String> {
    if !ACTIONS.iter().any(|a| a.eq_ignore_ascii_case(action)) {
        return None;
    }
    let said: Vec<&str> = text.split(',').map(str::trim).filter(|t| !t.is_empty() && !["none", "unbound"].iter().any(|n| n.eq_ignore_ascii_case(t))).collect();
    if said.is_empty() {
        return Some("none".into());
    }
    said.into_iter().map(old_keys::known).collect::<Option<Vec<_>>>().map(|keys| keys.join(", "))
}

/// The ini files of 0.6; one that is missing is "".
#[derive(Default)]
pub struct Before07 {
    pub options: String,
    pub settings: String,
    pub controls: String,
    /// `menu_style.ini`.
    pub menu: String,
    pub bindings: String,
    pub env: String,
    /// The first line of `game-dir.txt`.
    pub game: String,
}

const OF_DISPLAY: [&str; 12] = ["resolution", "window_mode", "vsync", "no_tearing", "hdr", "hdr_auto", "hdr_tonemap", "hdr_peak_nits", "hdr_paper_white", "background_fps", "stretch", "frame_rate"];
const OF_CONTROLS: [&str; 13] = [
    "kbm_enabled", "pad_first_person", "mixed_input", "prompts", "first_person", "keyboard_driving", "sensitivity", "invert_y", "native_aim", "menu_mouse", "wheel_invert", "vehicle_auto_center", "shift_sprint_toggle",
];

/// 0.6 of larp-more-better: its files as the one 0.7 made of them (after `migrate.rs` of that project).
pub fn lmb_06(files: &Before07) -> Read {
    let mut read = Read { version: "0.6".into(), game: files.game.trim_start_matches('\u{feff}').trim().trim_matches('"').into(), ..Read::default() };
    let mut doc = UnifiedDoc::new();
    for (key, value) in lower(&files.options) {
        let word = value.to_ascii_lowercase();
        let on = matches!(word.as_str(), "1" | "on" | "true" | "yes");
        match key.as_str() {
            _ if word.is_empty() || word == "default" => {}
            "console" | "_console" if matches!(word.as_str(), "s" | "series-s") => read.take("meta.console", "series-s", &key, &value),
            "resolution" if word.contains('x') => doc.set("display", "resolution", word.as_str()),
            "display_mode" | "borderless" if matches!(word.as_str(), "windowed" | "off" | "0") => doc.set("display", "window_mode", "windowed"),
            // Of that launcher, of that PC, or already the default.
            "console" | "resolution" | "display_mode" | "borderless" | "monitor" | "rr_rt_blend" | "shader_replace" | "ui_half" => {}
            k if k.starts_with("launcher_") && !matches!(k, "launcher_heatwave" | "launcher_prewarm_tier") || k.starts_with('_') => {}
            "hdr_max_nits" | "hdr_peak_nits" => {
                let nits = if matches!(word.as_str(), "auto" | "display" | "0") { Some(0) } else { word.parse::<i64>().ok().map(|n| n.clamp(400, 4000)) };
                doc.set("display", "hdr_peak_nits", nits.map_or(UnifiedValue::Str(value.clone()), UnifiedValue::Int));
            }
            "hdr_tonemap" => doc.set("display", "hdr_tonemap", if word == "game" { "vanilla" } else { word.as_str() }),
            "background_fps" => doc.set("display", "background_fps", if word == "off" { "0" } else { word.as_str() }),
            "frame_warp" | "reflex2" => doc.set("graphics", "frame_warp", if on || matches!(word.as_str(), "native" | "ngx") { "on" } else { "off" }),
            "launcher_heatwave" => doc.set("graphics", "heatwave", word.as_str()),
            "launcher_prewarm_tier" | "prewarm_tier" => doc.set("graphics", "prewarm_tier", match word.as_str() { "essential" | "fast" => "fast", "off" | "0" => "off", _ => "full" }),
            "dark_edges" if doc.get("graphics", "vignette").is_some() => {}
            "dark_edges" | "vignette" => doc.set("graphics", "vignette", word.as_str()),
            "dlss_nr_intensity" | "dlss_nr_structure" | "dlss_nr_tone" | "dlss_nr_skin" => {
                let part = word.parse::<f64>().ok().filter(|f| (0.0..=1.0).contains(f)).map(|f| (100.0 * f).round() as i64);
                doc.set("graphics", &key, part.map_or(UnifiedValue::Str(value.clone()), UnifiedValue::Int));
            }
            "kbm_controls" => doc.set("controls", "kbm_enabled", word.as_str()),
            "dlc_ultimate_edition" => doc.set("addons", "ultimate_edition", UnifiedValue::Bool(on)),
            "dlc_vice_city_pack" => doc.set("addons", "vice_city_pack", UnifiedValue::Bool(on)),
            "owned_addons" => {
                for (id, addon) in [("9pn4llbr8rch", "ultimate_edition"), ("9plvssh8849x", "vice_city_pack")] {
                    if word.contains(id) {
                        doc.set("addons", addon, UnifiedValue::Bool(true));
                    }
                }
            }
            k if OF_DISPLAY.contains(&k) => doc.set("display", k, word.as_str()),
            k if OF_CONTROLS.contains(&k) || k.starts_with("ds_") => doc.set("controls", k, word.as_str()),
            k if settings::find(&format!("graphics.{k}")).is_some() || matches!(k, "streamline" | "xess_fg") => doc.set("graphics", k, word.as_str()),
            _ => read.leave(&key, &value, "none"),
        }
    }
    for (key, value) in lower(&files.settings) {
        let word = value.to_ascii_lowercase();
        match key.as_str() {
            _ if word.is_empty() || word == "default" => {}
            // Where `options.ini` says none.
            "resolution" if word.contains('x') && doc.get("display", "resolution").is_none() => doc.set("display", "resolution", word.as_str()),
            "resolution" | "sync_interval" | "desired_fps" | "display_mode" => {}
            // 0 was how the vignette was turned off.
            "hdr_vignette" if word.parse() == Ok(0.0) => doc.set("graphics", "vignette", UnifiedValue::Bool(false)),
            "borderless" => doc.set("display", "window_mode", if matches!(word.as_str(), "0" | "off" | "false" | "no") { "windowed" } else { "borderless" }),
            "frame_rate" => doc.set("display", "frame_rate", if word == "unlimited" { "0" } else { word.as_str() }),
            "frame_generator" if word == "skodar" => doc.set("graphics", "frame_generator", "dlss"),
            "upscaler" | "upscaler_mode" | "rr_mode" | "frame_generator" | "frame_generation" | "reflex" | "vram_limit" | "depth_of_field" => doc.set("graphics", &key, word.as_str()),
            "first_person" | "pad_first_person" => doc.set("controls", &key, word.as_str()),
            "tree_tessellation_enabled" | "overlay_style" | "language" => {}
            _ if name_ok(&key) => doc.set(settings::TITLE, &key, value.as_str()),
            _ => {}
        }
    }
    for (key, value) in lower(&files.controls) {
        match key.as_str() {
            "enabled" => doc.set("controls", "kbm_enabled", value.as_str()),
            k if OF_CONTROLS.contains(&k) => doc.set("controls", k, value.as_str()),
            k if ACTIONS.contains(&k) => doc.set(settings::KEYS, k, value.as_str()),
            _ if value.is_empty() => {}
            _ => read.leave(&key, &value, "none"),
        }
    }
    for (key, value) in lower(&files.menu) {
        match key.as_str() {
            _ if value.is_empty() => {}
            // Only where `options.ini` left it to the card.
            "mfg_unlocker" => {
                let chosen = doc.get("graphics", "mfg_unlocker").is_some_and(|v| v.as_str() != Some("auto"));
                if let (false, Some(on)) = (chosen, UnifiedValue::from(value.as_str()).as_bool()) {
                    doc.set("graphics", "mfg_unlocker", if on { "auto" } else { "off" });
                }
            }
            "corner" | "panel_corner" => doc.set("ui", "panel_corner", value.as_str()),
            "overlay_pad_chord" | "pad_chord" => doc.set("ui", "pad_chord", value.as_str()),
            _ => read.leave(&key, &value, "none"),
        }
    }
    for (key, value) in lower(&files.bindings) {
        if ACTIONS.contains(&key.as_str()) {
            // What follows an "@" said when the key counted: these engines have no such condition.
            doc.set(settings::KEYS, &key, value.split('@').next().unwrap_or_default().trim());
        } else if !value.is_empty() {
            read.leave(&key, &value, "none");
        }
    }
    if doc.section(settings::KEYS).next().is_some() {
        doc.set("controls", "preset", "custom");
    }
    from_doc(&mut read, &doc, BEFORE_08);
    for (name, _) in carry::values(&files.env) {
        read.leave(&name, "", "none");
    }
    read
}

fn lower(text: &str) -> BTreeMap<String, String> {
    if text.contains('\0') {
        return BTreeMap::new();
    }
    carry::values(text).map(|(k, v)| (k.to_ascii_lowercase(), v)).collect()
}

// ---- into the settings here ----

/// What the player says of the keys: whether they depend on a setting of the game, and whether all have a place.
pub fn keys_state(keys: &Keys) -> (bool, bool) {
    match keys {
        Keys::File(text) => {
            let state = old_keys::state_of(text);
            (state.follows, state.whole)
        }
        _ => (false, true),
    }
}

/// Puts the keys in the place of those of `doc`.
pub fn put_keys(doc: &mut UnifiedDoc, keys: &Keys, pad: Pad) {
    match keys {
        Keys::None => {}
        Keys::File(text) => old_keys::put(doc, text, pad),
        Keys::Listed { preset, keys } => {
            settings::forget_keys(doc);
            for (action, said) in keys {
                doc.set(settings::KEYS, action, said.as_str());
            }
            doc.set("controls", "preset", *preset);
            doc.set("controls", "bindings_rev", UnifiedValue::Int(KEYS_REV));
        }
    }
}
