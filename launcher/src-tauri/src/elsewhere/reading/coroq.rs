// SPDX-License-Identifier: GPL-3.0-or-later
//! Coroq, and Kelvaroq, which it was made from. Their folder has `settings` (JSON of the launcher), `graphics.json` and
//! `overlay.toml` (the panel, the keys and the controllers), and the last two once more for each game in `games`.
//!
//! The names, the values and the defaults are of the published source of Coroq 1.5.1 (GPL-3.0-or-later; `NOTICE.md`).
//! That of Kelvaroq is not at hand: it is read as Coroq reads it to bring it over, the same files with another name
//! in `format`. A key that is not in a file says nothing: what it means changed between versions. Neither do the names
//! of the display and of the sound device, the add-ons, or anything of the launcher itself.

use super::*;
use sha2::{Digest, Sha256};

const FORMATS: [&str; 2] = ["coroq-graphics", "kelvaroq-graphics"];

/// Another name for a value there, with the word of the option here. A value that is not in the list keeps its own.
type Words = &'static [(&'static str, &'static str)];
/// An option that is the same here: its name there, its default there and the option.
type Same = (&'static str, &'static str, &'static str, Words);

const PERCENT: Words = &[("20", "20%"), ("30", "30%"), ("40", "40%"), ("50", "50%"), ("60", "60%"), ("70", "70%"), ("75", "75%"), ("80", "80%"), ("90", "90%"), ("25", "25%")];
const SOUND: Words = &[("5.1", "surround"), ("7.1", "surround")];

const GRAPHICS: &[Same] = &[
    ("dlss_preset", "default", "graphics.dlss_preset", &[]),
    ("dlss_rr", "off", "graphics.ray_reconstruction", &[]),
    ("texture_detail", "0", "graphics.texture_detail", &[("0", "full"), ("1", "1 level down"), ("2", "2 levels down")]),
    // Both add to the title's own bias, whose sum there never goes over zero: "off" is the 2 that undoes it all.
    ("texture_sharpness", "sharp", "graphics.texture_bias", &[("soft", "1"), ("off", "2")]),
    ("anisotropic_filtering", "auto", "suspect.anisotropy", &[("2", "2x"), ("4", "4x"), ("8", "8x"), ("16", "16x")]),
    ("crowd_density", "100", "suspect.crowd_density", PERCENT),
    ("traffic_density", "100", "suspect.traffic_density", PERCENT),
    ("vignette", "on", "graphics.vignette", &[]),
    ("aim_vignette", "on", "graphics.aim_vignette", &[]),
    ("depth_of_field", "on", "graphics.depth_of_field", &[]),
    ("heat_haze", "on", "graphics.heatwave", &[]),
    ("dark_edges", "on", "suspect.dark_edges", &[]),
    ("rain_fix", "on", "graphics.rain_fix", &[]),
    ("weather_fix", "on", "graphics.weather_fix", &[]),
    ("water_order", "on", "graphics.water_disturber_order", &[]),
    ("hair_shadows", "on", "graphics.hair_tile_shadows", &[]),
    ("mfg_unlocker", "on", "graphics.mfg_unlocker", &[("on", "auto")]),
    ("first_person", "off", "controls.first_person", &[]),
    // Both across at 16:9.
    ("first_person_fov", "0", "controls.first_person_fov", &[]),
    ("ray_tracing_mode", "dxr", "suspect.host_ray_tracing", &[("console", "hardware"), ("exact", "hardware"), ("dxr", "hardware")]),
    ("rt_tuning", "off", "graphics.rt_ultra", &[]),
    ("gi_ultra", "off", "graphics.rt_gi_ultra", &[]),
    ("dlss_nr", "off", "graphics.dlss_nr", &[]),
    // The same four numbers of the model, in hundredths; those over 100 have no place here.
    ("dlss_nr_intensity", "default", "graphics.dlss_nr_intensity", &[]),
    ("dlss_nr_detail", "default", "graphics.dlss_nr_structure", &[]),
    ("dlss_nr_tone", "default", "graphics.dlss_nr_tone", &[]),
    ("dlss_nr_faces", "default", "graphics.dlss_nr_skin", &[]),
    ("dlss_nr_scale", "100", "suspect.neural_rendering_scale", PERCENT),
    ("dlss_nr_style", "1", "suspect.neural_rendering_style", &[("0", "standard"), ("1", "natural"), ("2", "cinematic")]),
    ("frame_warp_reach", "19", "suspect.frame_warp_reach", &[("10", "1.0"), ("15", "1.5"), ("25", "2.5"), ("30", "3.0"), ("40", "4.0")]),
    ("zlib_cache_mb", "auto", "suspect.inflate_cache_mb", &[("off", "0")]),
    ("vram_limit_mb", "0", "graphics.card_budget", &[]),
    ("skip_intro", "on", "graphics.movies", &[("off", "all"), ("on", "intro")]),
    ("ps5_feel", "off", "controls.ds_ps5_feel", &[]),
    ("display.tearing", "on", "display.no_tearing", &[("off", "on"), ("on", "off")]),
    ("display.hdr_peak", "0", "display.hdr_peak_nits", &[]),
    ("audio.channels", "auto", "suspect.audio_output", SOUND),
];

/// What the player may have chosen there and has no place here, with its default there. The white of the interface in HDR
/// is one of them: here the same number is for the picture too.
const NO_PLACE: &[(&str, &str)] = &[
    ("fsr_version", "auto"), ("fsr_rr", "off"), ("rr_model", "auto"), ("rr_reflections", "title"), ("rr_raw_shadows", "off"), ("rt_off_light", "uniform"), ("rt_probes", "32"), ("rt_experimental", "off"),
    ("full_reflections", "off"), ("tree_distance", "100%"), ("speed_vignette", "on"), ("film_grain", "on"), ("lens_flares", "on"), ("cutscene_bars", "on"), ("storm_rain", "on"), ("window_lights_fix", "on"),
    ("frame_rate_cap_frames", "displayed"), ("frame_rate_vrr", "off"), ("frame_generation_auto", "off"), ("dlss_fg_rtx2030", "on"), ("xefg_mfg", "on"), ("frame_warp_edges", "mirror"), ("anti_lag", "on"), ("vendor_latency", "off"),
    ("dlss_nr_passes", "1"), ("dlss_nr_strength", "100"), ("dlss_nr_preset", "auto"), ("dlss_nr_auto_mask", "on"), ("texture_budget", "game"), ("fov_on_foot", "0"), ("fov_vehicle", "0"),
    ("xbox_light", "on"), ("rumble_glow", "on"), ("player_light", "on"), ("dolby_vision", "auto"), ("display.shape", "screen"), ("display.aspect", "screen"), ("display.lines", ""), ("display.width", ""), ("display.height", ""),
    ("display.wide_ui", ""), ("display.refresh", ""), ("display.hdr_paper_white", "200"), ("display.hdr_black", "0"), ("audio.volume", ""), ("audio.mute_unfocused", "off"), ("audio.latency", "auto"),
];

/// How that engine works inside, with its defaults: only how many were changed is said, in one line.
const INSIDE: &[(&str, &str)] = &[
    ("process_priority", "normal"), ("cpu_placement", "fast"), ("efficient_cores", "pipelines"), ("ccd_placement", "ccd"), ("pipeline_workers", "0"), ("recording_threads", "auto"), ("keep_awake", "on"), ("frame_latency", "off"),
    ("audio_cores", "fast"), ("audio_realtime", "off"), ("barrier_merge", "on"), ("barrier_skip_reads", "on"), ("transition_runs", "on"), ("coalesce_list_barriers", "on"), ("queue_layer_barriers", "on"),
    ("coalesce_mixed_barriers", "on"), ("copy_heap_mib", "auto"), ("file_cache", "on"), ("save_background", "on"), ("xma_lead_wait", "on"), ("indirect_guard", "off"), ("amd_glass_prepass", "auto"), ("amd_wave32", "on"),
    ("pool_loan", "on"), ("lod_yield", "on"), ("trees_after_world", "on"), ("fg_motion_blur", "on"), ("fg_motion_repair", "on"), ("menu_fg_pause", "on"), ("render_grid", "on"), ("async_compute_queue", "off"), ("camera_turn", "all"),
    ("truekeys", "truekeys"), ("mouse_raw_reclaim", "on"), ("vehicle_right_click", "on"), ("hdr_refresh", "on"), ("dolby_vision_hold", "off"), ("resizable_bar", "on"), ("stream_pool_12g", "on"), ("dlss_keep_sr", "auto"),
    ("shared_pressure", "on"), ("world_targets_room", "on"), ("driver_cache_trim", "auto"), ("zlib_decoder", "libdeflate"), ("alias_share", "auto"), ("rt_hold_frames", "auto"), ("rt_compact_prebuilt", "auto"),
];
/// Of the file itself, notes of that launcher, and names of before that it reads no more.
const NOTES: [&str; 20] = [
    "format", "version", "updated_at", "updated_by", "recommended", "preset", "custom", "quality", "frame_generation_unlock", "frame_generation_pause", "frame_generation_multiplier", "lod_bias", "shadows", "ray_tracing",
    "reflections", "volumetrics", "ambient_occlusion", "sharpen_dlss", "sharpen_fsr", "sharpen_xess",
];
/// The fields of the title that engine holds or does not give it, whatever the file says.
const UNREAD: [&str; 9] = ["desired_fps", "graphics_quality_preset", "texture_quality", "sharpen_intensity", "manual_mip_bias", "rt_directional_shadows", "rt_local_shadows", "alpha_transmission", "tree_tessellation_enabled"];
/// What the launcher advises for the card, with what these engines do when nobody chose: that much is no news.
const ADVISED: [(&str, &str); 7] = [("upscaler", "dlss"), ("dlss_mode", "quality"), ("reflex", "on"), ("frame_generation", "off"), ("texture_detail", "0"), ("ray_tracing_mode", "dxr"), ("title_settings.resolution", "")];

/// The texts of the three files; one that is missing is "".
#[derive(Default)]
pub struct Texts {
    pub settings: String,
    pub graphics: String,
    pub overlay: String,
}

/// The three files. Whether one of them is damaged; an error where nothing of them is to be brought.
pub fn all(read: &mut Read, texts: &Texts, vram_mb: u64, at: &dyn Fn(u8) -> u8) -> Result<bool, &'static str> {
    let mut broken = false;
    if !texts.graphics.is_empty() {
        match graphics(read, &texts.graphics) {
            Ok(()) => {}
            Err("import_newer") => return Err("import_newer"),
            Err(_) => broken = true,
        }
    }
    if !texts.settings.is_empty() {
        broken |= !settings(read, &texts.settings, vram_mb);
    }
    if !texts.overlay.is_empty() {
        overlay(read, &texts.overlay, at);
    }
    Ok(broken)
}

// ---- graphics.json ----

/// Every value of the file by its name, those of a block with the name of the block. Never the display's name nor the
/// sound device's.
fn flat(file: &Map<String, Value>) -> BTreeMap<String, String> {
    let mut all = BTreeMap::new();
    for (key, v) in file {
        if let ("display" | "audio" | "title_settings", Value::Object(block)) = (key.as_str(), v) {
            all.extend(block.iter().filter_map(|(k, v)| Some((format!("{key}.{k}"), said(v)?.to_ascii_lowercase()))));
        } else if let Some(word) = said(v) {
            all.insert(key.clone(), word.to_ascii_lowercase());
        }
    }
    all.retain(|key, word| !word.is_empty() && !key.starts_with("display.monitor") && !key.starts_with("audio.device"));
    all
}

/// Whether two values are the same: 1 and 1.0, on and true.
fn alike(a: &str, b: &str) -> bool {
    let number = |t: &str| t.parse::<f64>().ok();
    a.eq_ignore_ascii_case(b) || (number(a).is_some() && number(a) == number(b)) || (switch(a).is_some() && switch(a) == switch(b))
}

fn switch(word: &str) -> Option<bool> {
    match word.to_ascii_lowercase().as_str() {
        "true" | "on" | "1" | "yes" => Some(true),
        "false" | "off" | "0" | "no" => Some(false),
        _ => None,
    }
}

fn named(words: Words, word: &str) -> String {
    words.iter().find(|(there, _)| *there == word).map_or(word, |(_, here)| here).into()
}

/// `graphics.json`.
pub fn graphics(read: &mut Read, text: &str) -> Result<(), &'static str> {
    let file = json(text).ok_or("import_broken")?;
    let format = file.get("format").and_then(Value::as_str).unwrap_or_default();
    if !FORMATS.contains(&format) {
        return Err("import_unknown");
    }
    let kelvaroq = format == FORMATS[1];
    if file.get("version").and_then(Value::as_f64).is_some_and(|v| v > 1.0) {
        return Err("import_newer");
    }
    let mut all = flat(&file);
    let advice = file.get("recommended").and_then(Value::as_object).map(flat).unwrap_or_default();
    let upscaler = all.get("upscaler").cloned().unwrap_or_default();
    // An older file says it in two keys.
    if all.get("frame_generation").is_some_and(|w| w == "on") {
        let times = all.get("frame_generation_multiplier").map_or("2", String::as_str);
        let word = format!("{times}x");
        all.insert("frame_generation".into(), word);
    }
    let generated = all.get("frame_generation").is_some_and(|w| w != "off");
    for (key, ours) in ADVISED {
        if all.get(key).is_some() && all.get(key) == advice.get(key) {
            let word = all.remove(key).unwrap_or_default();
            if word != ours {
                read.leave(key, &word, "unsure");
            }
        }
    }
    // Chosen against the advice, its default is a choice too.
    let against = |key: &str, word: &str| advice.get(key).is_some_and(|a| a != word);
    let mut out = |key: &str| all.remove(key);

    match out("upscaler").as_deref() {
        None | Some("auto") => {}
        Some(word) => read.take("graphics.upscaler", if word == "native" { "off" } else { word }, "upscaler", word),
    }
    let (mode, scale) = (out("dlss_mode"), out("render_scale"));
    match mode.as_deref() {
        None => {}
        Some("quality") if !against("dlss_mode", "quality") => {}
        Some("custom") => {
            let scale = scale.as_deref().unwrap_or("75");
            match scale {
                "100" => read.take("graphics.upscaler_mode", "native", "render_scale", scale),
                "77" => read.take("graphics.upscaler_mode", "ultra-quality", "render_scale", scale),
                "70" => read.take("graphics.upscaler_mode", "70%", "render_scale", scale),
                "67" => read.take("graphics.upscaler_mode", "quality", "render_scale", scale),
                "58" => read.take("graphics.upscaler_mode", "balanced", "render_scale", scale),
                "50" => read.take("graphics.upscaler_mode", "perf", "render_scale", scale),
                "33" => read.take("graphics.upscaler_mode", "ultra-perf", "render_scale", scale),
                _ => read.leave("render_scale", scale, "value"),
            }
        }
        Some(word) => read.take("graphics.upscaler_mode", &named(&[("dlaa", "native"), ("performance", "perf"), ("ultra_performance", "ultra-perf")], word), "dlss_mode", word),
    }

    let (sharpen, dlss, fsr) = (out("sharpen"), out("dlss_sharpener"), out("fsr_sharpener"));
    if let Some(word) = sharpen.filter(|w| !alike(w, "0")) {
        // The file has the strength with the error of a binary number.
        let strength = word.parse::<f64>().map(|v| (v * 1000.0).round() / 1000.0).map_or(word.clone(), |v| v.to_string());
        read.take("graphics.sharpening", &strength, "sharpen", &word);
        // The filter only where the file says it, because the one of nobody's choice is another here. FSR has its own.
        match (upscaler.as_str(), dlss, fsr) {
            ("fsr", _, Some(word)) if word != "rcas" => read.leave("fsr_sharpener", &word, "value"),
            ("" | "auto" | "dlss", Some(word), _) => read.take("graphics.sharpen_mode", &word, "dlss_sharpener", &word),
            _ => {}
        }
    }

    if let Some(word) = out("frame_generation").filter(|w| w != "off" || against("frame_generation", w)) {
        read.take("graphics.fg_multiplier", &word, "frame_generation", &word);
    }
    // "dlss" is what these engines do by themselves on a card that has it.
    if let Some(word) = out("frame_generator").filter(|w| w != "auto") {
        read.take("graphics.fg_backend", if word == "dlss" { "auto" } else { &word }, "frame_generator", &word);
    }
    let (warp, reflex) = (out("frame_warp"), out("reflex"));
    if warp.as_deref() == Some("on") {
        read.take("graphics.latency_mode", "frame_warp", "frame_warp", "on");
    } else if let Some(word) = reflex.filter(|w| w != "on" || against("reflex", w)) {
        read.take("graphics.latency_mode", &named(&[("on", "reflex"), ("boost", "reflex_boost")], &word), "reflex", &word);
    }

    // The limit there is of the frames that are shown, and here of those the game makes.
    let of_shown = generated && all.get("frame_rate_cap_frames").is_none_or(|w| w != "rendered");
    let mut out = |key: &str| all.remove(key);
    let (cap, title) = (out("frame_rate_cap").filter(|w| w != "0"), out("title_settings.frame_rate").filter(|w| !matches!(w.as_str(), "default" | "unlocked")));
    // Its 30 is the console's own mode, and the title says there which one.
    let title = title.filter(|_| cap.as_deref().is_none_or(|w| w == "30")).map(|w| ("title_settings.frame_rate", w));
    match title.or(cap.map(|w| ("frame_rate_cap", w))) {
        None => {}
        Some((key, word)) if of_shown || (key == "frame_rate_cap" && word == "30") => read.leave(key, &word, "value"),
        Some((key, word)) => read.take("display.frame_rate", &word, key, &word),
    }
    match out("background_frame_cap").as_deref() {
        None | Some("0") => {}
        Some(word) if of_shown => read.leave("background_frame_cap", word, "value"),
        Some(word) => read.take("display.background_fps", word, "background_frame_cap", word),
    }

    // The title's own scale of the distances, which it leaves at 1: over that, the two are the same number.
    let of_title = all.get("title_settings.lod_scale").is_some_and(|w| w != "default");
    if let Some(word) = all.remove("draw_distance").filter(|w| w != "100") {
        match word.as_str() {
            "125" if !of_title => read.take("graphics.view_distance", "1.25", "draw_distance", "125%"),
            "150" if !of_title => read.take("graphics.view_distance", "1.5", "draw_distance", "150%"),
            "50" if !of_title => read.take("graphics.lod_scale", "0.5", "draw_distance", "50%"),
            "200" if !of_title => read.take("graphics.lod_scale", "2", "draw_distance", "200%"),
            _ => read.leave("draw_distance", &format!("{word}%"), "value"),
        }
    }

    let mut out = |key: &str| all.remove(key);
    // That launcher writes its own language there.
    if let Some(word) = out("language").filter(|w| !matches!(w.as_str(), "en" | "system")) {
        read.take("ui.language", &named(&[("pt-br", "pt-BR"), ("zh-cn", "zh-CN")], &word), "language", &word);
    }
    match out("display.hdr").as_deref().and_then(|w| switch(w).map(|on| if on { "on" } else { "off" }).or(Some(w))) {
        None | Some("off") => {}
        Some(word) => {
            if let To::Is(options) = carry::to("hdr", word) {
                for (id, here) in options {
                    read.take(id, &here, "display.hdr", word);
                }
            }
        }
    }
    if out("display.mode").as_deref() == Some("windowed") {
        read.take("display.window_mode", "windowed", "display.mode", "windowed");
    }
    // Of this game alone: over the console that the launcher has for it.
    if let Some(word) = out("console_request") {
        read.take("meta.console", &word, "console_request", &word);
    }

    for (key, usual, id, words) in GRAPHICS {
        let usual = usual_of(key, usual, kelvaroq);
        if let Some(word) = out(key).filter(|w| !alike(w, usual) || against(key, w)) {
            // In tenths of a degree there, only those of its list, and in degrees here: a 5 would be ten times that.
            if *key == "frame_warp_reach" && !words.iter().any(|(there, _)| word == *there) {
                read.leave(key, &word, "value");
            } else {
                read.take(id, &named(words, &word), key, &word);
            }
        }
    }
    for (key, usual) in NO_PLACE {
        if let Some(word) = out(key).filter(|w| !alike(w, usual)) {
            read.leave(key, &word, "none");
        }
    }
    let mut inside = 0;
    for (key, usual) in INSIDE {
        inside += usize::from(out(key).is_some_and(|w| !alike(&w, usual)));
    }
    for key in NOTES {
        out(key);
    }
    for (key, word) in all {
        match key.strip_prefix("title_settings.") {
            Some(name) if UNREAD.contains(&name) || word == "default" => {}
            Some(name) => match carry::to(name, &word) {
                To::Nothing => {}
                To::Left(why) => read.leave(&key, &word, why),
                To::Is(options) => {
                    for (id, here) in options {
                        read.take(id, &here, &key, &word);
                    }
                }
            },
            // Of a version this one does not know.
            None => inside += 1,
        }
    }
    if inside > 0 {
        read.leave("graphics.json", &format!("+{inside}"), "none");
    }
    Ok(())
}

/// Kelvaroq had two of them otherwise.
fn usual_of(key: &str, usual: &'static str, kelvaroq: bool) -> &'static str {
    match key {
        "rain_fix" if kelvaroq => "off",
        "dlss_nr_style" if kelvaroq => "0",
        _ => usual,
    }
}

// ---- settings ----

/// The entry of the library that was played last.
fn last_played(file: &Map<String, Value>) -> Option<&Map<String, Value>> {
    let played = |game: &Map<String, Value>| game.get("lastPlayed").and_then(Value::as_f64).unwrap_or_default();
    file.get("library")?.as_array()?.iter().filter_map(Value::as_object).filter(|g| played(g) > 0.0).max_by(|a, b| played(a).total_cmp(&played(b)))
}

/// The folder in `games` with the options of the game that was played last: a sum of the name of its program.
pub fn folder_of_game(settings: &str) -> Option<String> {
    let file = json(settings)?;
    let path = last_played(&file)?.get("path")?.as_str()?;
    let program = path.rsplit(['\\', '/']).next().filter(|n| !n.is_empty())?;
    Some(hex::encode(Sha256::digest(program.to_lowercase()))[..16].to_string())
}

/// `settings`: the game's folder, the console and the memory. The rest is of that launcher and is not looked at.
/// Whether the file reads.
fn settings(read: &mut Read, text: &str, vram_mb: u64) -> bool {
    let Some(file) = json(text) else { return false };
    if file.get("schema_version").and_then(Value::as_f64).is_some_and(|v| v > 2.0) {
        read.note("newer");
        return true;
    }
    let game = last_played(&file).or_else(|| file.get("library")?.as_array()?.iter().find_map(Value::as_object));
    if let Some(path) = game.and_then(|g| g.get("path")).and_then(Value::as_str) {
        read.game = path.trim().into();
    }
    let word = |v: Option<&Value>| v.and_then(Value::as_str).map(|w| w.trim().to_ascii_lowercase()).filter(|w| !w.is_empty());
    let asked = read.options.iter().any(|(id, _)| id == "meta.console");
    let console = word(game.and_then(|g| g.get("console"))).or_else(|| word(file.get("console")));
    if console.as_deref() == Some("series-s") && !asked {
        // It gives Series S by itself, by the memory of the PC it looked at.
        if vram_mb >= ROOMY_MB { read.leave("console", "series-s", "unsure") } else { read.take("meta.console", "series-s", "console", "series-s") }
    }
    let number = |name: &str| file.get(name).and_then(Value::as_u64).filter(|n| *n > 0);
    // Over the limit of graphics.json there too.
    if let Some(mb) = number("cardBudget") {
        read.take("graphics.card_budget", &mb.to_string(), "cardBudget", &mb.to_string());
    }
    if let Some(mb) = number("streamBudget") {
        let picked = file.get("streamPicked").and_then(Value::as_bool) == Some(true) || file.get("streamTuned").and_then(Value::as_u64).is_some_and(|n| n != mb);
        if picked {
            read.take("graphics.stream_budget", &mb.to_string(), "streamBudget", &mb.to_string());
        } else {
            read.leave("streamBudget", &mb.to_string(), "unsure");
        }
    }
    if word(file.get("prepLevel")).is_some_and(|w| w == "essential") {
        read.leave("prepLevel", "essential", "none");
    }
    if file.get("reduceMotion").and_then(Value::as_bool) == Some(true) {
        read.leave("reduceMotion", "on", "none");
    }
    true
}

// ---- overlay.toml ----

const OVERLAY: &[Same] = &[
    ("overlay.cycle_key", "f9", "suspect.monitor_key", &[]),
    ("overlay.corner", "top-left", "suspect.monitor_corner", &[]),
    ("overlay.scale", "100%", "suspect.monitor_scale", &[]),
    ("overlay.opacity", "88%", "suspect.monitor_opacity", &[]),
    ("mouse.sensitivity", "1", "controls.sensitivity", &[]),
    ("mouse.invert_y", "off", "controls.invert_y", &[]),
    ("mouse.wheel_invert", "off", "controls.wheel_invert", &[]),
    // What brings the camera back behind the vehicle: "free" never does.
    ("mouse.vehicle_camera", "auto", "controls.vehicle_auto_center", &[("free", "off"), ("console", "on")]),
    ("sticks.left_sensitivity", "100%", "suspect.left_stick_sensitivity", &[]),
    ("sticks.right_sensitivity", "100%", "suspect.right_stick_sensitivity", &[]),
    ("sticks.left_curve", "linear", "suspect.left_stick_curve", &[]),
    ("sticks.right_curve", "linear", "suspect.right_stick_curve", &[]),
    ("dualsense.adaptive_triggers", "on", "controls.ds_triggers", &[]),
    ("dualsense.trigger_intensity", "100", "controls.ds_trigger_strength", &[]),
    ("dualsense.light_bar", "on", "controls.ds_lightbar", &[]),
    ("dualsense.haptics", "on", "controls.ds_haptics", &[]),
    ("prompts.style", "auto", "controls.prompts", &[("keyboard", "keys")]),
    ("pad.menu_open", "auto", "ui.pad_chord", &[]),
];
const NO_PLACE_OVERLAY: &[(&str, &str)] = &[
    ("overlay.key", "insert"), ("overlay.view", "simple"), ("overlay.simple_background", "on"), ("overlay.simple_close", "off"), ("overlay.simple_top_center", "off"), ("overlay.large_figure", "displayed"), ("overlay.shader_badge", "on"),
    ("overlay.alerts", "auto"), ("overlay.prep_overlay", "badge"),
    // The one here turns the keyboard off with the mouse.
    ("mouse.enabled", "on"), ("mouse.wheel_zoom", "on"), ("mouse.scope_sensitivity", "same"), ("mouse.steady_aim", "30"), ("mouse.vehicle_sensitivity", "1"), ("mouse.vertical_sensitivity", "1"), ("mouse.car_camera", ""), ("mouse.boat_camera", ""),
    ("mouse.bike_camera", ""), ("mouse.plane_camera", ""), ("mouse.helicopter_camera", ""), ("pad.ignore_kbm", "off"), ("pad.bumper_yaw", "off"), ("on_foot.sprint_mode", "tap"), ("on_foot.walk_scale", "0.4"), ("on_foot.aim", "hold"),
    ("steering.vehicle", "key"), ("steering.boat", "key"), ("steering.aircraft", "key"), ("steering.bike_lean", "on"), ("steering.aircraft_yaw", "off"), ("steering.aircraft_invert", "off"), ("steering.key_ramp", "120"), ("steering.gas_ramp", "0"),
    // There a swipe is the d-pad, and here it moves the map.
    ("dualsense.touchpad", "swipes"), ("dualsense.vibration_intensity", "100"), ("keys.native.enabled", ""), ("keys.native.pressure", "lalt"), ("dlc.enabled", "on"),
];
/// The buttons of the controller there and the option here with the same name; a console's own names after them.
const PAD: [(&str, &str, &str); 14] = [
    ("a", "pad_a", "A"), ("b", "pad_b", "B"), ("x", "pad_x", "X"), ("y", "pad_y", "Y"), ("lb", "pad_lb", "LB"), ("rb", "pad_rb", "RB"), ("ls", "pad_ls", "LS"), ("rs", "pad_rs", "RS"), ("view", "pad_view", "View"), ("menu", "pad_menu", "Menu"),
    ("dpadup", "pad_up", "Up"), ("dpaddown", "pad_down", "Down"), ("dpadleft", "pad_left", "Left"), ("dpadright", "pad_right", "Right"),
];
const PAD_NAMES: Words = &[("cross", "a"), ("circle", "b"), ("square", "x"), ("triangle", "y"), ("l1", "lb"), ("r1", "rb"), ("l2", "lt"), ("r2", "rt"), ("l3", "ls"), ("r3", "rs"), ("create", "view"), ("share", "view"), ("touchpad", "view"), ("options", "menu")];

/// The lines of the file by section and name, as that engine reads them: `#` starts a comment, the last one counts.
fn lines(read: &mut Read, text: &str) -> BTreeMap<String, String> {
    let (mut all, mut section) = (BTreeMap::new(), String::new());
    for line in text.trim_start_matches('\u{feff}').lines() {
        let line = line.split('#').next().unwrap_or_default().trim();
        if let Some(name) = line.strip_prefix('[').and_then(|l| l.strip_suffix(']')) {
            section = name.trim().into();
        } else if let Some((key, value)) = line.split_once('=') {
            all.insert(format!("{section}.{}", key.trim()), value.trim().trim_matches('"').trim().into());
        } else if !line.is_empty() {
            read.note("lines");
        }
    }
    all
}

/// Whether a text is of this file: it has one of its sections.
pub fn is_overlay(text: &str) -> bool {
    lines(&mut Read::default(), text).keys().any(|k| ["overlay.", "keys.", "mouse.", "pad.", "dualsense."].iter().any(|s| k.starts_with(s)))
}

/// `overlay.toml`. `at`: the key that is in a place of the keyboard, by its scan code.
pub fn overlay(read: &mut Read, text: &str, at: &dyn Fn(u8) -> u8) {
    let mut all = lines(read, text);
    for key in ["overlay.scale", "overlay.opacity", "sticks.left_sensitivity", "sticks.right_sensitivity"] {
        if let Some(word) = all.get_mut(key) {
            *word = format!("{}%", word.trim_end_matches('%').trim());
        }
    }
    for (key, usual, id, words) in OVERLAY {
        let Some(mut word) = all.remove(*key).map(|w| w.to_ascii_lowercase()).filter(|w| !w.is_empty()) else { continue };
        if let ("on" | "off", Some(on)) = (*usual, switch(&word)) {
            word = if on { "on" } else { "off" }.into();
        }
        if !usual.ends_with('%') {
            word = word.trim_end_matches('%').trim().into();
        }
        if !alike(&word, usual) {
            read.take(id, &named(words, &word), key, &word);
        }
    }
    let hidden = all.remove("overlay.hidden").unwrap_or_default().to_ascii_lowercase();
    for part in hidden.split(',').map(str::trim).filter(|p| !p.is_empty()) {
        match part {
            "gpu" | "cpu" | "memory" | "graph" => read.take(&format!("suspect.monitor_{part}"), "off", &format!("overlay.hidden.{part}"), "on"),
            _ => read.leave(&format!("overlay.hidden.{part}"), "on", "none"),
        }
    }
    for (key, usual) in NO_PLACE_OVERLAY {
        if let Some(word) = all.remove(*key).filter(|w| !w.is_empty() && !alike(w, usual)) {
            read.leave(key, &word, "none");
        }
    }
    for speed in ["vehicle", "boat", "aircraft"] {
        let key = format!("steering.{speed}_speed");
        if let Some(word) = all.remove(&key).filter(|w| !alike(w, STEER_SPEED)) {
            read.leave(&key, &word, "none");
        }
    }
    let mut plays = BTreeMap::new();
    for (key, value) in &all {
        let Some((section, name)) = key.rsplit_once('.') else { continue };
        match section {
            "keys" => {
                plays.insert(name.to_ascii_lowercase(), (name.to_string(), value.clone()));
            }
            "pad" => pad(read, name, value),
            // Those of a vehicle and of an aircraft are of a button there, and of what it does here.
            s if s.starts_with("keys.") && !of_aircraft(name, value, at) => read.leave(key, value, "none"),
            s if s.starts_with("pad.") => read.leave(key, value, "none"),
            _ => {}
        }
    }
    keys(read, &plays, at);
}

/// The speed the mouse steers with there.
const STEER_SPEED: &str = "0.5";

fn pad(read: &mut Read, name: &str, value: &str) {
    let button = |name: &str| named(PAD_NAMES, &name.trim().to_ascii_lowercase());
    let (from, to) = (button(name), button(value));
    if from == to {
        return;
    }
    let old = format!("pad.{name}");
    match PAD.iter().find(|(there, ..)| *there == from) {
        Some((_, id, _)) => {
            let word = PAD.iter().find(|(there, ..)| *there == to).map_or(value, |(.., here)| here);
            read.take(&format!("suspect.{id}"), word, &old, value);
        }
        None => read.leave(&old, value, "none"),
    }
}

// ---- the keys ----

/// A key by its place: its scan code.
const fn place(scan: u16) -> u16 {
    0x100 | scan
}
const NONE: u16 = 0;
/// The buttons that have keys on foot: the name (which is the one of [`old_keys`] too) and the keys of nobody's choice.
const PLAY: [(&str, [u16; 2]); 20] = [
    ("A", [0x0D, 0x20]), ("B", [0x08, 0xA2]), ("X", [place(0x13), NONE]), ("Y", [place(0x21), NONE]), ("LB", [0x09, 0x05]), ("RB", [place(0x10), 0x06]), ("LT", [0x02, NONE]), ("RT", [0x01, NONE]), ("LS", [0xA0, NONE]),
    ("RS", [place(0x2E), 0x04]), ("View", [place(0x2F), NONE]), ("Menu", [0x1B, place(0x19)]), ("DpadUp", [0x26, NONE]), ("DpadDown", [0x28, NONE]), ("DpadLeft", [0x25, WHEEL_UP]), ("DpadRight", [0x27, WHEEL_DOWN]),
    ("MoveUp", [place(0x11), NONE]), ("MoveDown", [place(0x1F), NONE]), ("MoveLeft", [place(0x1E), NONE]), ("MoveRight", [place(0x20), NONE]),
];
const WHEEL_UP: u16 = 0x0E;
const WHEEL_DOWN: u16 = 0x0F;
/// Those that take one key here.
const ONE: [&str; 6] = ["RT", "LT", "MoveUp", "MoveDown", "MoveLeft", "MoveRight"];
/// The names of keys that [`old_keys`] does not have, or has for either side of the keyboard.
const KEY_NAMES: [(&str, u8); 19] = [
    ("Shift", 0xA0), ("Ctrl", 0xA2), ("Control", 0xA2), ("Alt", 0xA4), ("AltGr", 0xA5), ("Clear", 0x0C), ("Pause", 0x13), ("Backquote", 0xC0), ("LeftBracket", 0xDB), ("RightBracket", 0xDD), ("Oem8", 0xDF), ("Oem102", 0xE2),
    ("NumpadMultiply", 0x6A), ("NumpadAdd", 0x6B), ("NumpadSubtract", 0x6D), ("NumpadDecimal", 0x6E), ("NumpadDivide", 0x6F), ("NumLock", 0x90), ("ScrollLock", 0x91),
];
/// The keys these engines give by themselves to what the file does not name.
const OURS: [(&str, u8); 8] = [("focus", 0x14), ("right_stick_mouse", 0xA4), ("confirm", 0x0D), ("cancel", 0x08), ("interact", b'E'), ("pause", b'P'), ("map", b'M'), ("partial_trigger", b'N')];

/// The letter in a place of an English keyboard.
pub fn qwerty(scan: u8) -> u8 {
    const LETTERS: [(u8, u8); 20] = [
        (0x10, b'Q'), (0x11, b'W'), (0x12, b'E'), (0x13, b'R'), (0x15, b'Y'), (0x17, b'I'), (0x19, b'P'), (0x1E, b'A'), (0x1F, b'S'), (0x20, b'D'), (0x21, b'F'), (0x22, b'G'), (0x23, b'H'), (0x24, b'J'), (0x25, b'K'), (0x26, b'L'),
        (0x2C, b'Z'), (0x2D, b'X'), (0x2E, b'C'), (0x2F, b'V'),
    ];
    LETTERS.iter().find(|(s, _)| *s == scan).map_or(0, |(_, vk)| *vk)
}

fn key_named(word: &str) -> Option<u8> {
    let of_f = word.strip_prefix(['F', 'f']).and_then(|n| n.parse::<u8>().ok()).filter(|n| (13..=24).contains(n)).map(|n| 0x6F + n);
    of_f.or_else(|| KEY_NAMES.iter().find(|(n, _)| n.eq_ignore_ascii_case(word)).map(|(_, vk)| *vk)).or_else(|| old_keys::key(word))
}

/// The keys a line gives, two at most, and whether one of them is none that is known.
fn keys_in(value: &str) -> (Vec<u8>, bool) {
    let (mut keys, mut lost) = (Vec::new(), false);
    for word in value.split(',').take(2).map(str::trim).filter(|w| !w.is_empty()) {
        match key_named(word) {
            Some(vk) if keys.contains(&vk) => {}
            Some(vk) => keys.push(vk),
            None => lost = true,
        }
    }
    (keys, lost)
}

/// The two lines that are always in the section of the aircraft, as nobody changed them.
fn of_aircraft(name: &str, value: &str, at: &dyn Fn(u8) -> u8) -> bool {
    let usual = match name.to_ascii_lowercase().as_str() {
        "yawleft" => at(0x1E),
        "yawright" => at(0x20),
        _ => return false,
    };
    keys_in(value).0 == [usual]
}

/// `[keys]` has only what the player changed: the other buttons keep the keys of that engine, and all of them come
/// together, each to the same button. The keys of what these engines have no name for are told as left.
fn keys(read: &mut Read, said: &BTreeMap<String, (String, String)>, at: &dyn Fn(u8) -> u8) {
    let wheel = |vk: &u8| matches!(u16::from(*vk), WHEEL_UP | WHEEL_DOWN);
    let (mut text, mut used, mut changed) = (String::from("AutoPadLayout = 0\nKeyboardDriving = 0\nHorn = none\nHeadlights = none\n"), Vec::new(), false);
    for (name, usual) in PLAY {
        let usual: Vec<u8> = usual.into_iter().filter(|k| *k != NONE).map(|k| if k >= 0x100 { at((k & 0xFF) as u8) } else { k as u8 }).collect();
        let (mut keys, mut lost) = (usual.clone(), false);
        let line = said.get(&name.to_ascii_lowercase());
        if let Some((_, value)) = line {
            (keys, lost) = keys_in(value);
            changed |= keys != usual || lost;
        }
        lost |= keys != usual && keys.iter().any(wheel);
        keys.retain(|vk| !wheel(vk));
        // Beside the mouse button that always shoots or aims there is place for one key.
        let button = match name {
            "RT" => 1,
            "LT" => 2,
            _ => 0,
        };
        lost |= ONE.contains(&name) && keys.iter().filter(|vk| **vk != button).count() > 1;
        if let (true, Some((name, value))) = (lost, line) {
            read.leave(&format!("keys.{name}"), value, "value");
        }
        let words: Vec<String> = keys.iter().map(|vk| format!("0x{vk:02X}")).collect();
        text += &format!("{name} = {}\n", if words.is_empty() { "none".into() } else { words.join(", ") });
        used.extend(keys);
    }
    let mut walk = Vec::new();
    for (low, (name, value)) in said.iter().filter(|(low, _)| !PLAY.iter().any(|(n, _)| n.eq_ignore_ascii_case(low))) {
        let (keys, _) = keys_in(value);
        if low == "walk" && !keys.iter().any(wheel) {
            // A button's key is that button's there too.
            walk = keys.into_iter().filter(|vk| !used.contains(vk)).collect();
            changed |= !walk.is_empty();
        } else if !value.is_empty() {
            read.leave(&format!("keys.{name}"), value, "none");
        }
    }
    if !changed {
        return;
    }
    let taken = |vk: u8| used.contains(&vk) || walk.contains(&vk);
    text += &format!("Focus = {}\nRightStickMouse = {}\n", if taken(0x14) { "none" } else { "CapsLock" }, if [0x12, 0xA4, 0xA5].into_iter().any(taken) { "none" } else { "Alt" });
    let mut doc = UnifiedDoc::new();
    old_keys::put(&mut doc, &text, Pad::Classic);
    let mut keys: Vec<(String, String)> = doc.section(settings::KEYS).filter(|(action, _)| !matches!(*action, "horn" | "headlights")).filter_map(|(action, v)| Some((action.to_string(), v.scalar_text()?))).collect();
    if keys.is_empty() {
        return read.leave("overlay.toml", "", "unread");
    }
    if !walk.is_empty() {
        for (action, vk) in OURS {
            if walk.contains(&vk) && !keys.iter().any(|(a, _)| a == action) {
                keys.push((action.into(), "none".into()));
            }
        }
        keys.push(("walk".into(), walk.iter().filter_map(|vk| old_keys::known(&format!("0x{vk:02X}"))).collect::<Vec<_>>().join(", ")));
    }
    read.keys = Keys::Listed { preset: "custom", keys };
}
