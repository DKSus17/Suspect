// SPDX-License-Identifier: GPL-3.0-or-later
//! The player may bring the game folder, the game menu's settings, the saved games and NVIDIA's
//! files from a VIctory Bogdy installation on the same PC. Only when asked, each part by choice,
//! and that installation is only read: nothing there is changed, moved or deleted.

use crate::home::{self, Config, Home};
use crate::{nvfiles, saves, storage};
use serde::Serialize;
use std::path::{Path, PathBuf};

const THEIRS: &str = "VIctoryBogdy";

/// Settings of other makers' cards: brought over as "default".
const NOT_OURS: [&str; 5] = ["fsr_version", "antilag2", "frame_generator", "neural_rendering", "resolution_picked"];

#[derive(Serialize, Debug, Default, PartialEq)]
pub struct Found {
    pub there: bool,
    pub game_dir: String,
    pub settings: bool,
    pub saves: bool,
    pub nvidia_files: bool,
    /// This edition has saved games already: an import keeps a copy of them first.
    pub own_saves: bool,
}

fn theirs() -> Result<PathBuf, String> {
    Ok(home::local_app_data()?.join(THEIRS))
}

fn versions(root: &Path) -> Vec<PathBuf> {
    std::fs::read_dir(root.join("launcher").join("versions")).into_iter().flatten().flatten().map(|e| e.path()).filter(|p| p.is_dir()).collect()
}

fn game_dir(root: &Path) -> String {
    std::fs::read_to_string(root.join("launcher").join("config.json"))
        .ok()
        .and_then(|t| serde_json::from_str::<serde_json::Value>(t.trim_start_matches('\u{feff}')).ok())
        .and_then(|v| v.get("game_dir")?.as_str().map(str::to_string))
        .filter(|d| home::game_folder_ok(Path::new(d)))
        .unwrap_or_default()
}

fn has_saves(root: &Path) -> bool {
    let mut found = Vec::new();
    saves::find_containers(&storage::title_dir(root).join("saves"), 0, &mut found);
    !found.is_empty()
}

pub fn look() -> Result<Found, String> {
    let home = Home::find()?;
    Ok(look_in(&theirs()?, &home))
}

fn look_in(root: &Path, home: &Home) -> Found {
    Found {
        there: root.is_dir(),
        game_dir: game_dir(root),
        settings: storage::title_dir(root).join("settings.ini").is_file(),
        saves: has_saves(root),
        nvidia_files: versions(root).iter().any(|v| crate::nvfiles::state(v).present > 0),
        own_saves: has_saves(&home.root),
    }
}

/// The settings text with other makers' rows back at their default.
pub fn ours(ini: &str) -> String {
    let mut out = String::with_capacity(ini.len());
    for line in ini.lines() {
        let key = line.split_once('=').map(|(k, _)| k.trim()).unwrap_or("");
        let value = line.split_once('=').map(|(_, v)| v.trim()).unwrap_or("");
        if NOT_OURS.contains(&key) || (key == "upscaler" && matches!(value, "fsr" | "xess")) {
            out.push_str(&format!("{key} = default"));
        } else {
            out.push_str(line);
        }
        out.push('\n');
    }
    out
}

/// Brings the chosen parts ("game", "settings", "saves", "nvidia"); what was brought.
pub fn bring(home: &Home, cfg: &mut Config, parts: &[String]) -> Result<Vec<String>, String> {
    bring_from(&theirs()?, home, cfg, parts)
}

fn bring_from(root: &Path, home: &Home, cfg: &mut Config, parts: &[String]) -> Result<Vec<String>, String> {
    let wants = |p: &str| parts.iter().any(|x| x == p);
    let mut done = Vec::new();
    if wants("game") {
        let dir = game_dir(root);
        if !dir.is_empty() {
            cfg.game_dir = dir;
            done.push("game".to_string());
        }
    }
    if wants("settings") {
        let from = storage::title_dir(root).join("settings.ini");
        if from.is_file() {
            let text = std::fs::read_to_string(&from).map_err(|e| e.to_string())?;
            let to = storage::title_dir(&home.root).join("settings.ini");
            if to.is_file() {
                std::fs::copy(&to, to.with_extension(format!("ini.before-import-{}", home::now()))).map_err(|e| e.to_string())?;
            }
            home::write_atomic(&to, ours(&text).as_bytes())?;
            done.push("settings".to_string());
        }
    }
    if wants("saves") && has_saves(root) {
        // Into the library of copies; played at once only when there is nothing of our own to replace.
        let (places, none) = (saves::places(&home.root), !has_saves(&home.root));
        let copy = saves::import(&places, &storage::title_dir(root).join("saves"))?;
        if none {
            saves::restore(&places, &copy)?;
        }
        done.push("saves".to_string());
    }
    if wants("nvidia") {
        if let Some(v) = crate::engine::chosen(home, cfg) {
            if nvfiles::put(&home.versions().join(v.tag), &nvfiles::From::Folders(versions(root))).is_ok() {
                done.push("nvidia".to_string());
            }
        }
    }
    Ok(done)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::home::scratch::Scratch;

    fn tree(root: &Path) -> Vec<(PathBuf, Vec<u8>)> {
        let mut out = Vec::new();
        let mut todo = vec![root.to_path_buf()];
        while let Some(d) = todo.pop() {
            for e in std::fs::read_dir(d).unwrap().flatten() {
                if e.path().is_dir() {
                    todo.push(e.path());
                } else {
                    out.push((e.path(), std::fs::read(e.path()).unwrap()));
                }
            }
        }
        out.sort();
        out
    }

    #[test]
    fn should_bring_only_what_was_asked_and_leave_the_other_edition_as_it_is() {
        let s = Scratch::new("import");
        let (root, game, own) = (s.0.root.join("theirs"), s.0.root.join("game"), Home { root: s.0.root.join("ours") });
        std::fs::create_dir_all(&game).unwrap();
        std::fs::write(game.join(home::GAME_EXE), "x").unwrap();
        let put = |p: PathBuf, text: &str| {
            std::fs::create_dir_all(p.parent().unwrap()).unwrap();
            std::fs::write(p, text).unwrap();
        };
        put(root.join("launcher").join("config.json"), &serde_json::json!({ "game_dir": game.display().to_string() }).to_string());
        put(storage::title_dir(&root).join("settings.ini"), "upscaler = fsr\nantilag2 = on\nmotion_blur = off\n");
        let saved = storage::title_dir(&root).join("saves").join("0009000000000001").join("00000000-0000-0000-0000-00007952987a").join("SARC0001~abcd");
        put(saved.join("data"), "story");
        let before = tree(&root);
        let found = look_in(&root, &own);
        assert!(found.there && found.settings && found.saves && !found.nvidia_files && !found.own_saves);
        let mut cfg = Config::default();
        assert_eq!(bring_from(&root, &own, &mut cfg, &["settings".into()]).unwrap(), ["settings"]);
        assert!(cfg.game_dir.is_empty() && !has_saves(&own.root));
        assert_eq!(std::fs::read_to_string(storage::title_dir(&own.root).join("settings.ini")).unwrap(), "upscaler = default\nantilag2 = default\nmotion_blur = off\n");
        let all = ["game", "settings", "saves", "nvidia"].map(String::from);
        assert_eq!(bring_from(&root, &own, &mut cfg, &all).unwrap(), ["game", "settings", "saves"]);
        assert!(has_saves(&own.root) && !cfg.game_dir.is_empty());
        assert_eq!(tree(&root), before, "the other installation is only read");
    }
}
