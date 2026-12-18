// SPDX-License-Identifier: GPL-3.0-or-later
//! One answer for a setting chosen both here and in the game's own menu (F10): the later choice.
//!
//! A start sends the options chosen here over the game's file (`VICTORY_F10_START`). When the
//! player then changes one of them in F10, the engine writes the new value and, in the file's
//! `launcher_passed` line, which value of ours it took the place of. This module reads that line,
//! takes the menu's value as the launcher's own and clears it, so that the next start and this
//! window say the same. Every other line of the file is the engine's.
//!
//! The way back after settings the game does not start with is here too: the engine's last stable
//! settings in place of the file, with both former choices kept beside them.

use crate::home::{self, Config, Home};
use crate::options;
use std::path::{Path, PathBuf};

/// `LAUNCHER_PASSED_KEY` of `engine/crates/bogdy-game/src/settings.rs`.
const PASSED: &str = "launcher_passed";

/// A line's key and value (the engine's `settings/file.rs`: comments start with `;` or `#`).
fn entry(line: &str) -> Option<(&str, &str)> {
    let t = line.trim_start_matches('\u{feff}').trim();
    if t.starts_with([';', '#', '[']) {
        return None;
    }
    let (k, v) = t.split_once('=')?;
    Some((k.trim(), v.split([';', '#']).next().unwrap_or("").trim()))
}

fn said<'a>(ini: &'a str, key: &str) -> Option<&'a str> {
    ini.lines().filter_map(entry).filter(|(k, _)| *k == key).map(|(_, v)| v).last()
}

/// Takes into `cfg` what the game menu changed after it; whether the file had anything noted.
fn adopt(cfg: &mut Config, ini: &str) -> bool {
    let note = said(ini, PASSED).unwrap_or_default();
    let mut noted = false;
    for (key, ours) in note.split(',').filter_map(|p| p.split_once('=')).map(|(k, v)| (k.trim(), v.trim())) {
        noted = true;
        // Changed here as well since then: ours is the later one.
        if cfg.options.get(key).is_none_or(|v| v != ours) {
            continue;
        }
        match said(ini, key).filter(|v| options::known(key, v)) {
            Some(v) => cfg.options.insert(key.into(), v.into()),
            // The title's own, or one this window does not list: as in the game menu.
            None => cfg.options.remove(key),
        };
    }
    noted
}

/// The file with nothing noted.
fn cleared(ini: &str) -> String {
    let newline = if ini.contains("\r\n") { "\r\n" } else { "\n" };
    let mut out: Vec<String> = ini.lines().map(str::to_string).collect();
    for line in out.iter_mut().filter(|l| entry(l).is_some_and(|(k, _)| k == PASSED)) {
        *line = format!("{PASSED} = none");
    }
    out.join(newline) + newline
}

/// The launcher's settings, with what the game menu changed since the last start. While a game
/// runs the file is the engine's: read again afterwards.
pub fn settled(home: &Home) -> Config {
    let mut cfg = Config::load(home);
    if crate::engine::busy() || !crate::engine::running_game().is_empty() {
        return cfg;
    }
    let _ = settle(home, &mut cfg);
    cfg
}

fn settle(home: &Home, cfg: &mut Config) -> Result<(), String> {
    let path = crate::engine::ini_path(home);
    let Ok(ini) = std::fs::read_to_string(&path) else { return Ok(()) };
    if !adopt(cfg, &ini) {
        return Ok(());
    }
    // Ours first: without the note the menu's value would be lost.
    cfg.save(home)?;
    home::write_atomic(&path, cleared(&ini).as_bytes())
}

fn stable_path(home: &Home) -> PathBuf {
    crate::engine::ini_path(home).with_file_name("settings.stable.ini")
}

/// When the last stable settings were kept (seconds since 1970), if there are any.
pub fn stable_since(home: &Home) -> Option<u64> {
    let at = std::fs::metadata(stable_path(home)).ok().filter(|m| m.is_file() && m.len() > 0)?.modified().ok()?;
    Some(at.duration_since(std::time::UNIX_EPOCH).ok()?.as_secs())
}

/// Puts the last stable settings in place of the game's file, and the options and experiments of
/// this window back to "as in the game menu" (they were part of what ran, and are in that file).
/// The former ones stay beside them: `settings.before.ini`, `config.before-stable.json`.
pub fn back_to_stable(home: &Home, cfg: &mut Config) -> Result<(), String> {
    let path = crate::engine::ini_path(home);
    let stable = std::fs::read_to_string(stable_path(home)).map_err(|_| "no_stable")?;
    if path.is_file() {
        std::fs::copy(&path, path.with_file_name("settings.before.ini")).map_err(|e| e.to_string())?;
    }
    if home.config_file().is_file() {
        std::fs::copy(home.config_file(), home.launcher().join("config.before-stable.json")).map_err(|e| e.to_string())?;
    }
    home::write_atomic(&path, cleared(&stable).as_bytes())?;
    // The size goes with the screen, not with what the game ran with.
    cfg.options.retain(|k, _| k == options::RESOLUTION);
    cfg.experiments.clear();
    cfg.save(home)
}

/// The newest files of the game menu's benchmark, for the report: their names in it and their paths.
pub fn benchmarks(home: &Home, most: usize) -> Vec<(String, PathBuf)> {
    let folder = crate::engine::ini_path(home).with_file_name("benchmarks");
    let own = |p: &Path| {
        let stem = p.file_stem().and_then(|s| s.to_str()).unwrap_or_default();
        stem.len() >= 15 && stem.bytes().all(|b| b.is_ascii_digit() || b == b'-')
    };
    let mut stems: Vec<PathBuf> = std::fs::read_dir(&folder)
        .into_iter()
        .flatten()
        .flatten()
        .map(|e| e.path())
        .filter(|p| p.extension().is_some_and(|e| e == "json") && own(p))
        .collect();
    stems.sort();
    stems
        .iter()
        .rev()
        .take(most)
        .flat_map(|p| [p.with_extension("txt"), p.clone()])
        .filter_map(|p| Some((format!("benchmarks/{}", p.file_name()?.to_str()?), p)))
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::home::scratch::Scratch;

    fn put(home: &Home, name: &str, text: &str) {
        let path = crate::engine::ini_path(home).with_file_name(name);
        std::fs::create_dir_all(path.parent().unwrap()).unwrap();
        std::fs::write(path, text).unwrap();
    }
    fn file(home: &Home, name: &str) -> String {
        std::fs::read_to_string(crate::engine::ini_path(home).with_file_name(name)).unwrap()
    }
    fn with(pairs: &[(&str, &str)]) -> Config {
        Config { options: pairs.iter().map(|(k, v)| (k.to_string(), v.to_string())).collect(), ..Config::default() }
    }

    /// The other half of the engine's `should_keep_the_menus_later_choice_over_the_launchers_earlier_one`:
    /// the line is the one that test finds in the file.
    #[test]
    fn should_take_the_game_menus_later_choice_as_the_launchers_own() {
        let s = Scratch::new("agree");
        put(&s.0, "settings.ini", "; mine\r\n[picture]\r\nupscaler_mode = performance ; later\r\nlauncher_passed = upscaler_mode=balanced\r\nfuture_key = 7\r\n");
        let mut cfg = with(&[("upscaler_mode", "balanced"), ("motion_blur", "off")]);
        settle(&s.0, &mut cfg).unwrap();
        assert_eq!(cfg.options, with(&[("upscaler_mode", "performance"), ("motion_blur", "off")]).options);
        assert_eq!(Config::load(&s.0).options, cfg.options, "kept");
        assert_eq!(file(&s.0, "settings.ini"), "; mine\r\n[picture]\r\nupscaler_mode = performance ; later\r\nlauncher_passed = none\r\nfuture_key = 7\r\n");
        // Chosen here again: ours is the later one now, and nothing takes it back.
        cfg.options.insert("upscaler_mode".into(), "balanced".into());
        settle(&s.0, &mut cfg).unwrap();
        assert_eq!(cfg.options["upscaler_mode"], "balanced");
    }

    #[test]
    fn should_leave_to_the_menu_what_this_window_does_not_list() {
        let mut cfg = with(&[("upscaler", "dlss"), ("texture_detail", "full"), ("gamma", "15")]);
        let ini = "upscaler = xess\ntexture_detail = default\ngamma = 17\nlauncher_passed = upscaler=dlss, texture_detail=full, gamma=13\n";
        assert!(adopt(&mut cfg, ini));
        assert_eq!(cfg.options, with(&[("gamma", "15")]).options, "gamma changed here after that start");
        assert!(!adopt(&mut cfg, "gamma = 17\nlauncher_passed = none\n") && !adopt(&mut cfg, "gamma = 17\n"));
    }

    #[test]
    fn should_write_the_line_the_engine_reads() {
        let path = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../engine/crates/bogdy-game/src/settings.rs");
        let engine = std::fs::read_to_string(path).unwrap();
        assert!(engine.contains(&format!("LAUNCHER_PASSED_KEY: &str = \"{PASSED}\"")));
    }

    #[test]
    fn should_go_back_to_the_stable_settings_and_keep_the_former_ones() {
        let s = Scratch::new("stable");
        let mut cfg = with(&[("upscaler", "dlss"), ("resolution", "1920x1080")]);
        cfg.experiments.insert("BOGDY_NV_FEED_QUEUES".into(), "1".into());
        cfg.save(&s.0).unwrap();
        put(&s.0, "settings.ini", "ray_tracing = full\n");
        assert_eq!((stable_since(&s.0), back_to_stable(&s.0, &mut cfg)), (None, Err("no_stable".into())));
        assert_eq!((file(&s.0, "settings.ini").as_str(), cfg.options.len()), ("ray_tracing = full\n", 2), "nothing changed");
        put(&s.0, "settings.stable.ini", "ray_tracing = off\nlauncher_passed = upscaler=dlss\n");
        assert!(stable_since(&s.0).is_some());
        back_to_stable(&s.0, &mut cfg).unwrap();
        assert_eq!(file(&s.0, "settings.ini"), "ray_tracing = off\nlauncher_passed = none\n");
        assert_eq!(file(&s.0, "settings.before.ini"), "ray_tracing = full\n");
        assert_eq!((cfg.options.len(), cfg.experiments.len()), (1, 0));
        assert_eq!(Config::load(&s.0), cfg);
        let former = std::fs::read_to_string(s.0.launcher().join("config.before-stable.json")).unwrap();
        assert!(former.contains("BOGDY_NV_FEED_QUEUES") && former.contains("dlss"));
    }

    #[test]
    fn should_give_the_report_only_the_newest_benchmarks() {
        let s = Scratch::new("bench-files");
        for name in ["benchmarks/20261217-180409", "benchmarks/20261218-090000", "benchmarks/20261216-120000", "benchmarks/notes"] {
            for end in ["json", "txt"] {
                put(&s.0, &format!("{name}.{end}"), "{}");
            }
        }
        let names: Vec<String> = benchmarks(&s.0, 2).into_iter().map(|b| b.0).collect();
        assert_eq!(names, ["20261218-090000.txt", "20261218-090000.json", "20261217-180409.txt", "20261217-180409.json"].map(|n| format!("benchmarks/{n}")));
    }
}