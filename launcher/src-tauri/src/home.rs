// SPDX-License-Identifier: GPL-3.0-or-later
//! VIctory Suspect's own folders (`%LOCALAPPDATA%\VIctorySuspect`) and the launcher's settings file.
//!
//! Nothing of another edition is read or written here: the import (`import.rs`) is the only place
//! that looks at a VIctory Bogdy installation, read-only and when the player asks.
//!
//! `VICTORY_SUSPECT_HOME=<absolute folder>` moves everything (tests and benchmark runs with
//! separate data).

use serde::{Deserialize, Serialize};
use std::collections::BTreeMap;
use std::path::{Path, PathBuf};

pub const FOLDER: &str = "VIctorySuspect";
pub const ENGINE_EXE: &str = "victory-suspect.exe";
pub const GAME_EXE: &str = "game_scarlett_master.exe";
pub const CACHE_FOLDER: &str = "suspect-cache";

#[derive(Clone, Debug)]
pub struct Home {
    pub root: PathBuf,
}

impl Home {
    pub fn find() -> Result<Home, String> {
        if let Some(asked) = std::env::var_os("VICTORY_SUSPECT_HOME").filter(|v| !v.is_empty()) {
            let root = PathBuf::from(asked);
            if !root.is_absolute() {
                return Err("VICTORY_SUSPECT_HOME must be an absolute folder".into());
            }
            return Ok(Home { root });
        }
        Ok(Home { root: local_app_data()?.join(FOLDER) })
    }

    pub fn launcher(&self) -> PathBuf {
        self.root.join("launcher")
    }
    pub fn versions(&self) -> PathBuf {
        self.root.join("versions")
    }
    pub fn data(&self) -> PathBuf {
        self.root.join("data")
    }
    pub fn logs(&self) -> PathBuf {
        self.root.join("logs")
    }
    pub fn downloads(&self) -> PathBuf {
        self.root.join("downloads")
    }
    pub fn bench(&self) -> PathBuf {
        self.root.join("bench")
    }
    pub fn reports(&self) -> PathBuf {
        self.root.join("reports")
    }
    /// The mod menu and the player's own mods (`mods.rs`).
    pub fn mods(&self) -> PathBuf {
        self.root.join("mods")
    }
    /// The engine's cache: the folder the player chose, else our own.
    pub fn cache(&self) -> PathBuf {
        crate::cachesize::engine_cache_in(&self.root)
    }
    pub fn config_file(&self) -> PathBuf {
        self.launcher().join("config.json")
    }
}

pub fn local_app_data() -> Result<PathBuf, String> {
    std::env::var_os("LOCALAPPDATA").map(PathBuf::from).filter(|p| p.is_absolute()).ok_or_else(|| "LOCALAPPDATA is not set".into())
}

pub fn now() -> u64 {
    std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).map_or(0, |d| d.as_secs())
}

/// Writes a whole file or leaves the old one: a temporary file beside it, then a rename.
pub fn write_atomic(path: &Path, bytes: &[u8]) -> Result<(), String> {
    use std::io::Write;
    use std::sync::atomic::{AtomicU64, Ordering};
    static NEXT: AtomicU64 = AtomicU64::new(0);
    let dir = path.parent().ok_or("no folder")?;
    std::fs::create_dir_all(dir).map_err(|e| e.to_string())?;
    let part = path.with_extension(format!("{}-{}.part", std::process::id(), NEXT.fetch_add(1, Ordering::Relaxed)));
    let done = std::fs::File::create(&part)
        .and_then(|mut f| f.write_all(bytes).and_then(|()| f.sync_all()))
        .and_then(|()| std::fs::rename(&part, path));
    if let Err(e) = done {
        let _ = std::fs::remove_file(&part);
        return Err(format!("{}: {e}", path.file_name().unwrap_or_default().to_string_lossy()));
    }
    Ok(())
}

/// How the card's memory is managed (see `vram.rs`).
#[derive(Serialize, Deserialize, Clone, Debug, PartialEq)]
#[serde(default)]
pub struct VramChoice {
    /// "auto" (by this card's budget), "engine" (nothing is sent) or "custom".
    pub profile: String,
    pub guard: bool,
    /// Share of the budget the layer stays under; 0: the engine's own.
    pub target_pct: u32,
    pub kept_mips_mb: u32,
    pub stream_budget_mb: u32,
    pub card_budget_mb: u32,
    pub inflate_cache_mb: u32,
}

impl Default for VramChoice {
    fn default() -> Self {
        Self { profile: "auto".into(), guard: true, target_pct: 0, kept_mips_mb: 0, stream_budget_mb: 0, card_budget_mb: 0, inflate_cache_mb: 0 }
    }
}

#[derive(Serialize, Deserialize, Clone, Debug, PartialEq)]
#[serde(default)]
pub struct Config {
    /// "", "en" or "es" (empty: Windows' language).
    pub lang: String,
    pub game_dir: String,
    /// The engine version to play.
    pub selected: String,
    /// "stable" or "experimental": which signed channel the update check reads.
    pub channel: String,
    /// The console picture profile; empty: the in-game menu's.
    pub picture: String,
    /// The game menu options chosen for a start (`options.rs`); a missing key is "as in the game menu".
    pub options: BTreeMap<String, String>,
    pub vram: VramChoice,
    /// Experimental engine switches the player turned on (`engine.rs` EXPERIMENTS).
    pub experiments: BTreeMap<String, String>,
    pub skip_intro: bool,
    /// Bogdy Menu in the game (`mods.rs`).
    pub mod_menu: bool,
    /// Every time between presents to a file of its own: percentiles and lows.
    pub measure: bool,
    /// DRED on every start (normally only after a GPU hang).
    pub dred: bool,
    pub backups_dir: String,
    pub check_updates: bool,
    pub close_to_game: bool,
    /// The versions whose saved games were copied before their first start, and news already seen.
    pub news_seen: String,
    /// What a later version keeps here and this one does not know: handed back as it was.
    #[serde(flatten)]
    pub later: BTreeMap<String, serde_json::Value>,
}

impl Default for Config {
    fn default() -> Self {
        Self {
            lang: String::new(),
            game_dir: String::new(),
            selected: String::new(),
            channel: "stable".into(),
            picture: String::new(),
            options: BTreeMap::new(),
            vram: VramChoice::default(),
            experiments: BTreeMap::new(),
            skip_intro: true,
            mod_menu: false,
            measure: true,
            dred: false,
            backups_dir: String::new(),
            check_updates: true,
            close_to_game: false,
            news_seen: String::new(),
            later: BTreeMap::new(),
        }
    }
}

impl Config {
    /// The saved settings; a file that cannot be read is set aside, never overwritten.
    pub fn load(home: &Home) -> Config {
        let file = home.config_file();
        let Ok(text) = std::fs::read_to_string(&file) else { return Config::default() };
        match serde_json::from_str::<Config>(text.trim_start_matches('\u{feff}')) {
            Ok(mut c) => {
                c.picture = crate::options::picture_name(&c.picture).to_string();
                c
            }
            Err(_) => {
                let _ = std::fs::rename(&file, file.with_extension(format!("broken-{}.json", now())));
                Config::default()
            }
        }
    }

    pub fn save(&self, home: &Home) -> Result<(), String> {
        write_atomic(&home.config_file(), serde_json::to_string_pretty(self).map_err(|e| e.to_string())?.as_bytes())
    }

    pub fn game_ok(&self) -> bool {
        game_folder_ok(Path::new(&self.game_dir))
    }
}

pub fn game_folder_ok(dir: &Path) -> bool {
    dir.is_absolute() && dir.join(GAME_EXE).is_file()
}

/// The folder with the game's program: the one picked or one directly inside it.
pub fn game_folder_in(picked: &Path) -> Option<PathBuf> {
    if game_folder_ok(picked) {
        return Some(picked.to_path_buf());
    }
    std::fs::read_dir(picked).ok()?.flatten().map(|e| e.path()).find(|p| game_folder_ok(p))
}

#[cfg(test)]
pub(crate) mod scratch {
    use super::*;

    /// A home of its own for a test, deleted at the end.
    pub struct Scratch(pub Home);
    impl Scratch {
        pub fn new(name: &str) -> Scratch {
            let root = std::env::temp_dir().join(format!("victory-suspect-{name}-{}", std::process::id()));
            let _ = std::fs::remove_dir_all(&root);
            std::fs::create_dir_all(&root).unwrap();
            Scratch(Home { root })
        }
    }
    impl Drop for Scratch {
        fn drop(&mut self) {
            let _ = std::fs::remove_dir_all(&self.0.root);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn should_keep_settings_and_set_a_broken_file_aside() {
        let s = scratch::Scratch::new("config");
        let mut c = Config::load(&s.0);
        assert_eq!(c, Config::default());
        c.options.insert("upscaler".into(), "dlss".into());
        c.vram.profile = "custom".into();
        c.save(&s.0).unwrap();
        assert_eq!(Config::load(&s.0), c);
        std::fs::write(s.0.config_file(), r#"{"lang": "es", "of_a_later_version": {"a": 1}}"#).unwrap();
        let later = Config::load(&s.0);
        later.save(&s.0).unwrap();
        assert!(later.lang == "es" && std::fs::read_to_string(s.0.config_file()).unwrap().contains("of_a_later_version"));
        std::fs::write(s.0.config_file(), "{ not json").unwrap();
        assert_eq!(Config::load(&s.0), Config::default());
        let kept = std::fs::read_dir(s.0.launcher()).unwrap().flatten().any(|e| e.file_name().to_string_lossy().contains("broken"));
        assert!(kept, "the unreadable file is kept aside");
    }

    #[test]
    fn should_find_the_game_in_the_picked_folder_or_one_inside() {
        let s = scratch::Scratch::new("game");
        let inside = s.0.root.join("pick").join("build");
        std::fs::create_dir_all(&inside).unwrap();
        assert_eq!(game_folder_in(&s.0.root.join("pick")), None);
        std::fs::write(inside.join(GAME_EXE), "x").unwrap();
        assert_eq!(game_folder_in(&s.0.root.join("pick")), Some(inside.clone()));
        assert_eq!(game_folder_in(&inside), Some(inside));
    }
}
