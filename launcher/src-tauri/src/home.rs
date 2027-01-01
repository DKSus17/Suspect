// SPDX-License-Identifier: GPL-3.0-or-later
//! Suspect's own folders (`%LOCALAPPDATA%\Suspect`) and the launcher's settings file.
//!
//! Nothing of another edition is written. The settings of other launchers are only read: when the player asks, and to
//! offer them on the first page while nothing has been chosen here (`elsewhere.rs`).
//!
//! `SUSPECT_HOME=<absolute folder>` moves everything (tests and benchmark runs with separate data), as
//! `VICTORY_SUSPECT_HOME`, its name before 3.0.0, still does. The folder itself was `VIctorySuspect` until then:
//! `place.rs` finds it under either name and gives it the new one.

use serde::{Deserialize, Serialize};
use std::collections::BTreeMap;
use std::path::{Path, PathBuf};

mod place;
#[cfg(test)]
pub(crate) use place::elsewhere_of;
pub use place::{before, choose, elsewhere, fresh, has_radio, is_launcher_name, note, start};

pub const FOLDER: &str = "Suspect";
/// What the folder was called up to 2.4.0.
pub const FOLDER_BEFORE: &str = "VIctorySuspect";
/// Classic's program: its name from 3.0.0 on, and the one the versions before have, which stay installed as they are.
pub const ENGINE_NAMES: [&str; 2] = ["suspect-classic.exe", "victory-suspect.exe"];
/// The same engine built for AMD's Zen 5 alone, beside the other in the packages that have it.
pub const ENGINE_ZEN5_NAMES: [&str; 2] = ["suspect-classic-znver5.exe", "victory-suspect-znver5.exe"];
/// This program's own file: as a new install has it, and as one that updated itself from before 3.0.0 keeps it.
pub const LAUNCHER_NAMES: [&str; 2] = ["Suspect-Launcher.exe", "VIctory-Suspect-Launcher.exe"];
/// The engine in the tests' made-up versions.
#[cfg(test)]
pub const ENGINE_EXE: &str = ENGINE_NAMES[0];
#[cfg(test)]
pub const ENGINE_ZEN5: &str = ENGINE_ZEN5_NAMES[0];
pub const GAME_EXE: &str = "game_scarlett_master.exe";

/// The engine's program in a version's folder, under the name that version has; the new name where there is none.
pub fn engine_exe(dir: &Path) -> PathBuf {
    ENGINE_NAMES.iter().map(|name| dir.join(name)).find(|exe| exe.is_file()).unwrap_or_else(|| dir.join(ENGINE_NAMES[0]))
}

/// Its build for Zen 5, where the version has one.
pub fn engine_zen5(dir: &Path) -> Option<PathBuf> {
    ENGINE_ZEN5_NAMES.iter().map(|name| dir.join(name)).find(|exe| exe.is_file())
}

/// Whether a program's file name is the engine's, under any of its four names and whatever the case of the letters.
pub fn is_engine_name(name: &str) -> bool {
    ENGINE_NAMES.iter().chain(&ENGINE_ZEN5_NAMES).any(|known| known.eq_ignore_ascii_case(name))
}

pub const CACHE_FOLDER: &str = "suspect-cache";
/// The engines after 2.0.0-beta (`cachesize.rs`).
pub const TOML_CACHE_FOLDER: &str = "suspect-cache-2";
/// SUSPECT NATIVE's, in a folder the player chose (`cachesize.rs`).
pub const NATIVE_CACHE_FOLDER: &str = "suspect-cache-native";

#[derive(Clone, Debug)]
pub struct Home {
    pub root: PathBuf,
}

impl Home {
    /// The folder this run of the program found at its start ([`start`]).
    pub fn find() -> Result<Home, String> {
        place::found().map(|found| Home { root: found.root })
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
    /// The player's own mods (`mods.rs`).
    pub fn mods(&self) -> PathBuf {
        self.root.join("mods")
    }
    /// The engine's cache: the folder the player chose, else our own.
    pub fn cache(&self) -> PathBuf {
        crate::cachesize::engine_cache_in(&self.root)
    }
    /// SUSPECT NATIVE's cache: in the folder the player chose, else in its own.
    pub fn native_cache(&self) -> PathBuf {
        crate::cachesize::native_cache_in(&self.root)
    }
    /// The cache of the engine a start takes: SUSPECT NATIVE's, or that of the version chosen ([`crate::engine::chosen`]).
    pub fn chosen_cache(&self, cfg: &Config) -> PathBuf {
        // (The card is asked only where Native is installed: without it there is nothing to choose.)
        if crate::native::installed(self).is_some() && crate::native::active(self, cfg, &crate::pc(false)) == crate::native::NATIVE {
            return self.native_cache();
        }
        let toml = crate::engine::chosen(self, cfg).is_some_and(|i| crate::dialect::of(&i) == crate::dialect::Dialect::Toml);
        if toml { crate::cachesize::toml_cache_in(&self.root) } else { self.cache() }
    }
    /// Where the pictures of the engine chosen are: those up to 2.0.0-beta keep the photo mode's in their data
    /// folder and are told of no other (`toml_start.rs` names this one to the rest).
    pub fn screenshots(&self, cfg: &Config) -> PathBuf {
        let former = crate::engine::chosen(self, cfg).is_some_and(|i| crate::dialect::of(&i) != crate::dialect::Dialect::Toml);
        if former { self.data().join("screenshots") } else { self.root.join("screenshots") }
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
    /// "native" or "classic": the engine last chosen (`native.rs`); empty: never chosen.
    pub engine: String,
    /// "stable" or "experimental": which signed channel the update check reads.
    pub channel: String,
    /// The console picture profile; empty: the in-game menu's.
    pub picture: String,
    /// The game menu options chosen for a start (`options.rs`); a missing key is "as in the game menu".
    pub options: BTreeMap<String, String>,
    pub vram: VramChoice,
    /// Experimental engine switches the player turned on (`engine.rs` EXPERIMENTS).
    pub experiments: BTreeMap<String, String>,
    /// The player's own MFG Unlocker DLL (`unlocker.rs`), set only through `tools::mfg`;
    /// empty: none.
    pub mfg_unlocker: String,
    /// User opt-in only. Never inferred from the GPU, a preset or a previous engine.
    pub fsr4xyz_enabled: bool,
    pub skip_intro: bool,
    /// The last round of new defaults this file was given ([`DEFAULTS_ROUND`]). Missing from a
    /// saved file means 0, not the new file's round.
    #[serde(default)]
    pub defaults_round: u32,
    /// Every time between presents to a file of its own: percentiles and lows.
    pub measure: bool,
    /// DRED on every start (normally only after a GPU hang).
    pub dred: bool,
    pub backups_dir: String,
    pub check_updates: bool,
    pub close_to_game: bool,
    /// The launcher's own logo before its window (`startup.rs`); `skip_intro` is the game's.
    pub intro: bool,
    /// Less movement in the window, also where Windows itself asks for none.
    pub reduced_motion: bool,
    /// How much the window draws: "auto" (by this PC, `Boot::ui_light`), "full" or "light".
    pub ui_quality: String,
    /// The versions whose saved games were copied before their first start, and news already seen.
    pub news_seen: String,
    /// The settings of another launcher found on this PC were offered (`elsewhere.rs`): once is enough.
    pub import_seen: bool,
    /// That Suspect brings no mods any more was read, by who had those of an earlier launcher: once is enough.
    pub mods_told: bool,
    /// That Spotify Radio is to be uninstalled before the data folder gets its new name was read (`home/place.rs`).
    pub radio_told: bool,
    /// The keys of a PC were offered for Classic and answered (`carry.rs`): once is enough.
    pub keys_told: bool,
    /// What Native plays with (`native.rs`): "" (keyboard, mouse and controller), "keys" or "pad". Classic's is in its own options.
    pub native_controls: String,
    /// The add-ons (`addons.rs`) turned on or off for Native; one that is not here is as Classic has it, or on when its package is there.
    pub native_addons: BTreeMap<String, bool>,
    /// Whether Discord shows Native; as Classic has it while nothing is said here.
    pub native_discord: Option<bool>,
    pub native_rx6000_rays: bool,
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
            engine: String::new(),
            channel: "stable".into(),
            picture: String::new(),
            options: BTreeMap::new(),
            vram: VramChoice::default(),
            experiments: BTreeMap::new(),
            mfg_unlocker: String::new(),
            fsr4xyz_enabled: false,
            skip_intro: true,
            defaults_round: DEFAULTS_ROUND,
            measure: true,
            dred: false,
            backups_dir: String::new(),
            check_updates: true,
            close_to_game: false,
            intro: true,
            reduced_motion: false,
            ui_quality: "auto".into(),
            news_seen: String::new(),
            import_seen: false,
            mods_told: false,
            radio_told: false,
            keys_told: false,
            native_controls: String::new(),
            native_addons: BTreeMap::new(),
            native_discord: None,
            native_rx6000_rays: false,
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
                let round = c.defaults_round;
                new_defaults(&mut c);
                // A file of an earlier launcher is written back at once, renamed switches included
                // (round 2), so it says what this launcher starts with.
                if c.defaults_round != round {
                    let _ = c.save(home);
                }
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

/// Rounds of new defaults given once to a saved file of an earlier launcher:
/// 2 (v1.1): the engine switches the player chose, under their new names (`SUSPECT_*`), with
/// the values chosen.
/// (1 and 3 were about a mod menu that launchers up to 2.4.0 brought.)
pub const DEFAULTS_ROUND: u32 = 3;

/// The new defaults a saved file has not had yet, each round once.
fn new_defaults(c: &mut Config) {
    if c.defaults_round < 2 {
        c.experiments = std::mem::take(&mut c.experiments)
            .into_iter()
            .map(|(k, v)| (crate::engine::current_name(&k), v))
            .collect();
    }
    c.defaults_round = c.defaults_round.max(DEFAULTS_ROUND);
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
        // (A file from before 3.0.0 has none of the window's own settings: the logo shows, and nothing is turned down.)
        assert_eq!((later.intro, later.reduced_motion, later.ui_quality.as_str()), (true, false, "auto"));
        std::fs::write(s.0.config_file(), "{ not json").unwrap();
        assert_eq!(Config::load(&s.0), Config::default());
        let kept = std::fs::read_dir(s.0.launcher()).unwrap().flatten().any(|e| e.file_name().to_string_lossy().contains("broken"));
        assert!(kept, "the unreadable file is kept aside");
    }

    /// Its switch for the menu it brought is nobody's here, and is still there for that launcher should it come back.
    #[test]
    fn should_read_the_file_of_a_launcher_that_brought_mods() {
        let s = scratch::Scratch::new("defaults");
        std::fs::create_dir_all(s.0.launcher()).unwrap();
        std::fs::write(s.0.config_file(), r#"{"selected": "v2.4.0", "mod_menu": false}"#).unwrap();
        let c = Config::load(&s.0);
        assert_eq!((c.defaults_round, c.selected.as_str()), (DEFAULTS_ROUND, "v2.4.0"));
        assert!(std::fs::read_to_string(s.0.config_file()).unwrap().contains(r#""mod_menu": false"#));
        std::fs::write(s.0.config_file(), r#"{"defaults_round": 7}"#).unwrap();
        assert_eq!(Config::load(&s.0).defaults_round, 7, "a later launcher's round is kept");
    }

    #[test]
    fn should_rename_the_saved_switches_once_and_keep_their_values() {
        let s = scratch::Scratch::new("renamed");
        std::fs::create_dir_all(s.0.launcher()).unwrap();
        // A v1.0.1 file (round 1) with the switches its owner chose.
        let file = r#"{"defaults_round": 1, "experiments": {"OLDER_DSTORAGE_WORKERS": "4", "OLDER_NV_HOLD_FREED_VIEWS": "1"}}"#;
        std::fs::write(s.0.config_file(), file).unwrap();
        let c = Config::load(&s.0);
        let want: BTreeMap<String, String> = [("SUSPECT_DSTORAGE_WORKERS", "4"), ("SUSPECT_NV_HOLD_FREED_VIEWS", "1")]
            .into_iter()
            .map(|(k, v)| (k.to_string(), v.to_string()))
            .collect();
        assert_eq!((c.experiments.clone(), c.defaults_round), (want.clone(), DEFAULTS_ROUND));
        let saved: Config = serde_json::from_str(&std::fs::read_to_string(s.0.config_file()).unwrap()).unwrap();
        assert_eq!((saved.experiments, saved.defaults_round), (want.clone(), DEFAULTS_ROUND), "written back at once");
        c.save(&s.0).unwrap();
        assert_eq!(Config::load(&s.0).experiments, want, "saved under the new names, renamed once");
    }

    #[test]
    fn should_open_the_pictures_where_the_chosen_engine_puts_them() {
        let s = scratch::Scratch::new("screenshots");
        let at = |selected: &str| s.0.screenshots(&Config { selected: selected.into(), ..Config::default() });
        assert_eq!(at(""), s.0.root.join("screenshots"), "no engine yet");
        for tag in ["v2.0.0-beta", "v2.0.0"] {
            let version = s.0.versions().join(tag);
            std::fs::create_dir_all(&version).unwrap();
            std::fs::write(version.join(ENGINE_EXE), "x").unwrap();
        }
        assert_eq!(at("v2.0.0-beta"), s.0.data().join("screenshots"));
        assert_eq!(at("v2.0.0"), s.0.root.join("screenshots"));
    }

    /// A version from before 3.0.0 stays installed with its engine under the name of then: each is found by the name
    /// it has, the one of now first.
    #[test]
    fn the_engine_of_a_version_is_found_under_the_name_it_has() {
        let s = scratch::Scratch::new("engine-names");
        let dir = |name: &str| s.0.versions().join(name);
        let put = |dir: &Path, names: &[&str]| {
            std::fs::create_dir_all(dir).unwrap();
            names.iter().for_each(|name| std::fs::write(dir.join(name), "x").unwrap());
        };
        let [new, before] = ENGINE_NAMES;
        let [zen5_new, zen5_before] = ENGINE_ZEN5_NAMES;
        put(&dir("none"), &["other.exe", "suspect-classic.txt"]);
        put(&dir("before"), &[before, zen5_before]);
        put(&dir("now"), &[new, zen5_new]);
        put(&dir("both"), &[before, new, zen5_before]);
        put(&dir("plain"), &[new]);
        assert_eq!((engine_exe(&dir("none")), engine_zen5(&dir("none"))), (dir("none").join(new), None), "the name of now, and no file");
        assert!(!engine_exe(&dir("none")).exists() && !engine_exe(&dir("missing")).exists());
        assert_eq!((engine_exe(&dir("before")), engine_zen5(&dir("before"))), (dir("before").join(before), Some(dir("before").join(zen5_before))));
        assert_eq!((engine_exe(&dir("now")), engine_zen5(&dir("now"))), (dir("now").join(new), Some(dir("now").join(zen5_new))));
        assert_eq!((engine_exe(&dir("both")), engine_zen5(&dir("both"))), (dir("both").join(new), Some(dir("both").join(zen5_before))), "the one of now wins");
        assert_eq!(engine_zen5(&dir("plain")), None);
        // A folder of that name is no program.
        std::fs::create_dir_all(dir("folder").join(new)).unwrap();
        put(&dir("folder"), &[before]);
        assert_eq!(engine_exe(&dir("folder")), dir("folder").join(before));
        // By name alone, among the running programs: the four names in any case, and no other.
        for engine in ["suspect-classic.exe", "SUSPECT-CLASSIC-ZNVER5.EXE", "Victory-Suspect.exe", "victory-suspect-znver5.exe"] {
            assert!(is_engine_name(engine), "{engine}");
        }
        for other in ["suspect-launcher.exe", "victory-suspect-launcher.exe", "suspect-native.exe", "suspect-classic", "victory-suspect-test.exe", ""] {
            assert!(!is_engine_name(other), "{other}");
        }
        assert!(LAUNCHER_NAMES.iter().all(|name| !is_engine_name(name) && is_launcher_name(&name.to_lowercase(), "play.exe")));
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
