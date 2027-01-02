// SPDX-License-Identifier: GPL-3.0-or-later
//! A start of an engine after 2.0.0-beta, as the Windows launcher's `toml_start.rs` makes it. Its settings are its
//! own file, which F10 writes and `--config` hands over; a variable of an ordinary setting would win over that file
//! and undo what the player changed, so the variables are only the folders.
//!
//! There is no preparation: the engine makes its shaders behind its own loading screen and says how far it is in the
//! progress file ([`wait`]).

use crate::engine::{self, Extra, Installed, Progress, Start};
use crate::gpu::{Pc, NVIDIA};
use crate::home::{self, Config, Home, GAME_EXE};
use serde::Deserialize;
use std::collections::BTreeMap;
use std::path::{Path, PathBuf};
use std::process::{Child, ExitStatus};
use std::time::Instant;

/// The settings file of these engines.
pub const TOML: &str = "suspect.toml";
/// The last engine started with variables and `settings.ini`.
const LAST_INI: &str = "2.0.0-beta";

/// Whether the engine `version` takes its settings from `suspect.toml` and makes its shaders itself.
pub fn takes_toml(version: &str) -> bool {
    // `2.0.0-beta-local-283ec7ed`: a folder without a note is named by its tag.
    let version = version.trim_start_matches('v').split("-local-").next().unwrap_or_default();
    if !version.starts_with(|c: char| c.is_ascii_digit()) {
        return false;
    }
    let key = engine::version_key(version);
    // No engine with switches was ever numbered below 1.0; a build of the repository may be.
    key.0 == 0 || key > engine::version_key(LAST_INI)
}

/// The last engine whose automatic frame generator is AMD's FSR (2x) where NVIDIA's cannot run.
const LAST_WITH_FSR: (u64, u64, u64) = (2, 3, 0);

/// Whether the automatic frame generator of the engine `version` is its own, MVFG (2x to 6x), where NVIDIA's cannot run.
pub fn own_generator(version: &str) -> bool {
    let (major, minor, patch, ..) = engine::version_key(version);
    takes_toml(version) && (major == 0 || (major, minor, patch) > LAST_WITH_FSR)
}

pub fn path(home: &Home) -> PathBuf {
    home.data().join(TOML)
}

/// The values of one gentle run after a crash.
const GENTLE: &str = "[graphics]\nfg_multiplier = \"off\"\nupscaler_mode = \"perf\"\nray_reconstruction = false\nrr_raw = false\nrt_ultra = \"off\"\nrt_gi_ultra = false\ndlss_nr = false\nmfg_unlocker = \"off\"\nlatency_mode = \"off\"\ntexture_detail = \"1 level down\"\n\n[suspect]\nray_tracing = \"off\"\n";

/// The player's settings with [`GENTLE`] after them: the engine's reader takes the last value of a key. The sections
/// that go past the options, and so over these values, are left out.
fn gentle(own: &str) -> String {
    let mut out = String::new();
    let mut past = false;
    for line in own.trim_start_matches('\u{feff}').lines() {
        if let Some(name) = line.trim_start().strip_prefix('[') {
            let name = name.split(']').next().unwrap_or_default().trim();
            past = ["overrides", "raw_block"].contains(&name);
        }
        if !past {
            out.push_str(line);
            out.push('\n');
        }
    }
    out + "\n" + GENTLE
}

/// The console the player chose in F10 (`[meta] console`).
fn console(text: &str) -> &'static str {
    let mut meta = false;
    let mut out = "series-x";
    for line in text.lines().map(str::trim) {
        if line.starts_with('[') {
            meta = line == "[meta]";
        } else if let Some((k, v)) = line.split_once('=').filter(|_| meta) {
            if k.trim() == "console" {
                out = if v.split('#').next().unwrap_or_default().trim().trim_matches(['"', '\'']) == "series-s" { "series-s" } else { "series-x" };
            }
        }
    }
    out
}

/// Puts the start together. Nothing is written and nothing started.
pub fn plan(home: &Home, cfg: &Config, pc: &Pc, extra: &Extra, version: Installed) -> Start {
    let root = home.versions().join(&version.tag);
    let own = std::fs::read_to_string(path(home)).unwrap_or_default();
    // A gentle run has a file of its own: nothing of it stays in the player's.
    let config = if extra.safe { home.launcher().join("one-run").join(TOML) } else { path(home) };
    let progress = home.logs().join("first-build.json");
    let cache = extra.cache.clone().unwrap_or_else(|| crate::cachesize::toml_cache_in(&home.root));
    let console = console(&own);
    let mut settings = BTreeMap::new();
    let mut env: BTreeMap<String, String> = [
        ("SUSPECT_CACHE_DIR", cache.clone()),
        ("SUSPECT_DATA_DIR", home.data()),
        // Beside the program they would go with each version.
        ("SUSPECT_SCREENSHOTS", home.root.join("screenshots")),
        ("SUSPECT_BUG_REPORTS", home.reports()),
    ]
    .map(|(k, folder)| (k.to_string(), home::engine_path(&folder)))
    .into();
    // The engine takes the fastest card of its own accord; with two of NVIDIA's, the one this window shows.
    if let Some(card) = pc.card.as_ref().filter(|_| pc.others.iter().any(|o| o.vendor == NVIDIA)) {
        env.insert("SUSPECT_ADAPTER".into(), card.name.clone());
    }
    if extra.safe {
        for k in ["SUSPECT_NO_MODS", "VISE_XINPUT_NO_BOOTSTRAP", "VISE_DISABLE_BOOTSTRAP"] {
            env.insert(k.into(), "1".into());
        }
        settings.insert("safe".into(), "1".into());
    } else {
        env.insert("SUSPECT_MODS_DIR".into(), home::engine_path(&home.mods()));
        if extra.real_frames {
            env.insert("SUSPECT_FRAME_GENERATION".into(), "off".into());
            settings.insert("SUSPECT_FRAME_GENERATION".into(), "off".into());
        }
    }
    for (k, v) in extra.set.iter().filter(|(k, v)| k.starts_with("SUSPECT_") && !v.chars().any(char::is_control)) {
        // An empty value: this run goes without the variable.
        if v.is_empty() {
            env.remove(k);
        } else {
            env.insert(k.clone(), v.clone());
            settings.insert(k.clone(), v.clone());
        }
    }
    let title = home::engine_path(&Path::new(&cfg.game_dir).join(GAME_EXE));
    let args = ["run", &title, "--execute", "--console", console, "--config", &home::engine_path(&config), "--progress-file", &home::engine_path(&progress), "--"].map(String::from).to_vec();
    Start {
        exe: home::engine_exe(&root),
        root,
        tag: version.tag,
        exe_sha256: version.exe_sha256,
        console,
        env,
        args,
        cache,
        settings,
        toml: true,
        config_text: extra.safe.then(|| gentle(&own)),
        config,
        progress,
        ..Start::default()
    }
}

/// The settings file of a run of its own, which goes with this.
pub struct OneRun(Option<PathBuf>);

impl Drop for OneRun {
    fn drop(&mut self) {
        if let Some(dir) = self.0.as_ref().and_then(|f| f.parent()) {
            let _ = std::fs::remove_dir_all(dir);
        }
    }
}

/// What goes in place before the engine starts. A missing `suspect.toml` is nothing to put right: the engine takes it
/// as empty and F10 makes it.
pub fn before(home: &Home, start: &Start) -> Result<OneRun, String> {
    for dir in [&start.cache, &home.data()] {
        std::fs::create_dir_all(dir).map_err(|e| e.to_string())?;
    }
    let run = OneRun(start.config_text.is_some().then(|| start.config.clone()));
    if let Some(text) = &start.config_text {
        home::write_atomic(&start.config, text.as_bytes())?;
    }
    match std::fs::remove_file(&start.progress) {
        Err(e) if e.kind() != std::io::ErrorKind::NotFound => Err(format!("log: {e}")),
        _ => Ok(run),
    }
}

/// The engine's progress file (`suspect-gpu`, `progress.rs`).
#[derive(Deserialize, Clone, Debug, Default, PartialEq)]
#[serde(default)]
struct Build {
    phase: String,
    done: u64,
    total: u64,
    /// The same in work, from an engine that says it: its longest pipelines are made first.
    work_done: u64,
    work_total: u64,
}

fn build(file: &Path) -> Option<Build> {
    serde_json::from_slice(&std::fs::read(file).ok()?).ok()
}

/// What the engine said last, and when what it counts now began.
#[derive(Default)]
struct Follow {
    last: Build,
    origin: Option<(u64, Instant)>,
}

impl Follow {
    /// The game's window is there: from here on closing it is the player's.
    fn window(&self) -> bool {
        self.last.phase == "window_ready"
    }

    /// What to show when the engine says something new.
    fn next(&mut self, now: Build, at: Instant) -> Option<Progress> {
        if self.window() || now == self.last {
            return None;
        }
        if (&now.phase, now.total) != (&self.last.phase, self.last.total) {
            self.origin = None;
        }
        self.last = now;
        if self.window() {
            return Some(Progress { state: "running", ..Progress::default() });
        }
        let Build { phase, done, total, work_done, work_total } = &self.last;
        let (made, of) = (*done, *total);
        let (done, total) = if *work_total > 0 && work_done <= work_total && made < of { (*work_done, *work_total) } else { (made, of) };
        let (first, since) = *self.origin.get_or_insert((done, at));
        let spent = at.duration_since(since).as_secs_f64();
        let eta_s = (total > done && done > first && spent > 5.0).then(|| (spent / (done - first) as f64 * (total - done) as f64) as u64);
        Some(Progress { state: "preparing", stage: if phase == "prewarm" { "making" } else { "" }, done: made, total: of, percent: (total > 0).then(|| 100.0 * done as f64 / total as f64), eta_s, ..Progress::default() })
    }
}

/// Waits for the engine and says how far its shaders are. Until the game's window is there the player may stop it.
pub fn wait(child: &mut Child, start: &Start, say: &dyn Fn(Progress)) -> Result<ExitStatus, String> {
    // Under Proton the engine says nothing while umu fetches Steam's runtime and Proton makes its prefix.
    say(Progress { state: "preparing", stage: if cfg!(target_os = "linux") { "proton" } else { "" }, ..Progress::default() });
    let mut follow = Follow::default();
    loop {
        if !follow.window() {
            if let Some(p) = build(&start.progress).and_then(|now| follow.next(now, Instant::now())) {
                say(p);
            }
            if engine::cancelled() && !follow.window() {
                #[cfg(target_os = "linux")]
                crate::linux::stop_prepare(child);
                let _ = child.kill();
                let _ = child.wait();
                return Err("cancelled".into());
            }
        }
        if let Some(status) = child.try_wait().map_err(|e| e.to_string())? {
            return Ok(status);
        }
        std::thread::sleep(std::time::Duration::from_millis(300));
    }
}

// ---- the engine's last stable settings ----

/// The engine's names for them (`suspect-hle`, `settings/copies.rs`).
fn stable_path(home: &Home) -> PathBuf {
    home.data().join("suspect.stable.toml")
}

/// When the engine last kept settings it played well with (seconds since 1970).
pub fn stable_since(home: &Home) -> Option<u64> {
    let at = std::fs::metadata(stable_path(home)).ok().filter(|m| m.is_file() && m.len() > 0)?.modified().ok()?;
    Some(at.duration_since(std::time::UNIX_EPOCH).ok()?.as_secs())
}

/// Puts them in place of the present ones, which stay in `suspect.before.toml`.
pub fn back_to_stable(home: &Home) -> Result<(), String> {
    let stable = std::fs::read(stable_path(home)).ok().filter(|b| !b.trim_ascii().is_empty()).ok_or("no_stable")?;
    match std::fs::read(path(home)) {
        Ok(now) if now == stable => return Ok(()),
        Ok(now) => home::write_atomic(&home.data().join("suspect.before.toml"), &now)?,
        Err(e) if e.kind() == std::io::ErrorKind::NotFound => {}
        Err(e) => return Err(e.to_string()),
    }
    home::write_atomic(&path(home), &stable)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::gpu::{features, Arch, Card};
    use crate::home::{scratch::Scratch, ENGINE_EXE};
    use std::time::Duration;

    fn pc() -> Pc {
        let card = Card { name: "NVIDIA GeForce".into(), vendor: NVIDIA, arch: Arch::Ada, vram_mb: 8018, feature_level_12: true, mesh_shaders: true, ray_tracing: 11, ..Card::default() };
        Pc { features: features(Some(&card), Some(true)), card: Some(card), height: 1080, ..Pc::default() }
    }

    /// A home whose path has a space and accents, with an engine and a game folder.
    fn ready(name: &str, tag: &str) -> (Scratch, Config) {
        let s = Scratch::new(name);
        let (version, game) = (s.0.versions().join(tag), s.0.root.join("Juegos de José").join("El año"));
        for dir in [&version, &game] {
            std::fs::create_dir_all(dir).unwrap();
        }
        std::fs::write(version.join(ENGINE_EXE), "x").unwrap();
        std::fs::write(game.join(GAME_EXE), "x").unwrap();
        (s, Config { game_dir: game.display().to_string(), ..Config::default() })
    }

    #[test]
    fn should_know_the_engines_with_a_settings_file_of_their_own() {
        for yes in ["2.0.1", "v2.1.0", "2.0.0", "2.0.1-local-283ec7ed", "2.0.0-rc.1", "0.7.0", "10.0.0"] {
            assert!(takes_toml(yes), "{yes}");
        }
        for no in ["2.0.0-beta", "2.0.0-beta-local-283ec7ed", "2.0.0-alpha.3", "1.2.0", "1.0.0-alpha.1", "", "local"] {
            assert!(!takes_toml(no), "{no}");
        }
    }

    #[test]
    fn should_know_the_engines_whose_automatic_frame_generator_is_their_own() {
        for yes in ["2.3.1", "v2.3.1", "2.3.1-beta", "2.3.1-local-283ec7ed", "2.4.0", "0.7.0"] {
            assert!(own_generator(yes), "{yes}");
        }
        for no in ["2.3.0", "2.3.0-local-283ec7ed", "v2.1.0", "2.0.0-beta", "1.2.0", "", "local"] {
            assert!(!own_generator(no), "{no}");
        }
    }

    #[test]
    fn should_start_a_later_engine_with_its_file_and_no_preparation() {
        let (s, cfg) = ready("toml-plan", "v2.1.0");
        let start = engine::plan(&s.0, &cfg, &pc(), &Extra::default()).unwrap();
        let text = |p: PathBuf| home::engine_path(&p);
        let want = ["run".to_string(), text(Path::new(&cfg.game_dir).join(GAME_EXE)), "--execute".into(), "--console".into(), "series-x".into(), "--config".into(), text(path(&s.0)), "--progress-file".into(), text(s.0.logs().join("first-build.json")), "--".into()];
        assert_eq!(start.args, want);
        assert!(start.toml && engine::prepared(&start), "Play, Steam and the menu entry start it at once");
        assert!(start.cache.ends_with("suspect-cache-2") && start.env["SUSPECT_CACHE_DIR"].ends_with("suspect-cache-2"));
        let names: Vec<&str> = start.env.keys().map(String::as_str).collect();
        assert_eq!(names, ["SUSPECT_BUG_REPORTS", "SUSPECT_CACHE_DIR", "SUSPECT_DATA_DIR", "SUSPECT_MODS_DIR", "SUSPECT_SCREENSHOTS"], "a setting as a variable would win over the file");
        // An engine before it has its own way and its own cache still.
        let (s, cfg) = ready("toml-plan-1x", "v1.2.0");
        let start = engine::plan(&s.0, &cfg, &pc(), &Extra::default()).unwrap();
        assert!(!start.toml && !start.args.contains(&"--config".to_string()) && start.cache.ends_with("suspect-cache"));
    }

    #[test]
    fn should_pass_on_what_a_tester_sets_and_play_on_the_console_of_f10() {
        let (s, cfg) = ready("toml-set", "v2.1.0");
        std::fs::create_dir_all(s.0.data()).unwrap();
        std::fs::write(path(&s.0), "[meta]\nconsole = \"series-s\" # mine\n").unwrap();
        let set = [("SUSPECT_RT_KEEP_WHOLE", "0"), ("SUSPECT_MODS_DIR", ""), ("PATH", "x"), ("SUSPECT_X", "a\nb")].map(|(k, v)| (k.to_string(), v.to_string()));
        let start = engine::plan(&s.0, &cfg, &pc(), &Extra { set: set.into(), real_frames: true, ..Extra::default() }).unwrap();
        assert_eq!((start.env["SUSPECT_RT_KEEP_WHOLE"].as_str(), start.settings["SUSPECT_RT_KEEP_WHOLE"].as_str(), start.env["SUSPECT_FRAME_GENERATION"].as_str()), ("0", "0", "off"));
        assert!(["SUSPECT_MODS_DIR", "PATH", "SUSPECT_X"].iter().all(|k| !start.env.contains_key(*k)));
        assert_eq!((start.console, start.args[4].as_str()), ("series-s", "series-s"));
        assert_eq!((console("[graphics]\nconsole = \"series-s\"\n"), console("[meta]\nconsole = 'series-x'\n"), console("")), ("series-x", "series-x", "series-x"));
    }

    #[test]
    fn should_make_one_gentle_run_with_a_file_of_its_own() {
        let (s, cfg) = ready("toml-gentle", "v2.1.0");
        std::fs::create_dir_all(s.0.data()).unwrap();
        let own = "[graphics]\nresolution = \"3840x2160\"\nupscaler_mode = \"native\"\n\n[overrides]\nSUSPECT_RT_ULTRA = \"max\"\n\n[controls]\nkbm_enabled = true\n";
        std::fs::write(path(&s.0), own).unwrap();
        let start = engine::plan(&s.0, &cfg, &pc(), &Extra { safe: true, ..Extra::default() }).unwrap();
        assert!(start.env.contains_key("SUSPECT_NO_MODS") && !start.env.contains_key("SUSPECT_MODS_DIR"));
        assert_eq!(start.settings["safe"], "1");
        assert!(start.args.contains(&home::engine_path(&start.config)) && start.config != path(&s.0));
        let run = before(&s.0, &start).unwrap();
        let text = std::fs::read_to_string(&start.config).unwrap();
        assert!(text.contains("resolution = \"3840x2160\"") && text.contains("kbm_enabled = true"), "the rest stays as the player has it: {text}");
        assert!(!text.contains("overrides") && text.ends_with(GENTLE), "{text}");
        drop(run);
        assert!(!start.config.exists(), "it goes with the run");
        assert_eq!(std::fs::read_to_string(path(&s.0)).unwrap(), own);
    }

    #[test]
    fn should_make_the_folders_and_forget_the_last_runs_progress() {
        let (s, cfg) = ready("toml-before", "v2.1.0");
        let start = engine::plan(&s.0, &cfg, &pc(), &Extra::default()).unwrap();
        std::fs::create_dir_all(s.0.logs()).unwrap();
        std::fs::write(&start.progress, "{\"phase\":\"window_ready\"}").unwrap();
        before(&s.0, &start).unwrap();
        assert!(start.cache.is_dir() && s.0.data().is_dir() && !start.progress.exists() && !start.config.exists());
        before(&s.0, &start).unwrap();
    }

    #[test]
    fn should_follow_the_engine_until_its_window_is_there() {
        let at = Instant::now();
        let read = |text: &str| serde_json::from_str::<Build>(text).unwrap();
        let mut f = Follow::default();
        let first = f.next(read(r#"{"phase":"starting","done":0,"total":0,"message":"","pid":7}"#), at).unwrap();
        assert_eq!((first.state, first.stage, first.total), ("preparing", "", 0));
        let making = |done: u64| read(&format!(r#"{{"phase":"prewarm","done":{done},"total":1000,"message":"x","pid":7}}"#));
        let p = f.next(making(100), at).unwrap();
        assert_eq!((p.stage, p.done, p.total, p.eta_s), ("making", 100, 1000, None));
        assert_eq!(f.next(making(100), at), None, "nothing new");
        assert_eq!(f.next(making(200), at + Duration::from_secs(10)).unwrap().eta_s, Some(80));
        let by_work = |done: u64, work: u64| read(&format!(r#"{{"phase":"prewarm","done":{done},"total":1001,"work_done":{work},"work_total":3800}}"#));
        f.next(by_work(0, 0), at).unwrap();
        let p = f.next(by_work(1, 3000), at + Duration::from_secs(15)).unwrap();
        assert_eq!((p.done, p.total, p.percent.map(|p| p.round()), p.eta_s), (1, 1001, Some(79.0), Some(4)));
        assert!(!f.window());
        assert_eq!(f.next(read(r#"{"phase":"window_ready","done":1,"total":1}"#), at).unwrap().state, "running");
        assert!(f.window() && f.next(making(300), at).is_none(), "it only counts what the game makes while it runs");
    }

    #[test]
    fn should_read_the_progress_file_the_engine_writes() {
        let s = Scratch::new("toml-progress");
        std::fs::create_dir_all(&s.0.root).unwrap();
        let file = s.0.root.join("p.json");
        assert_eq!(build(&file), None);
        std::fs::write(&file, "{\"phase\":\"pre").unwrap();
        assert_eq!(build(&file), None, "half a file is no news");
        // As `format_json` of this checkout's engine writes it.
        std::fs::write(&file, r#"{"phase":"prewarm","done":412,"total":1280,"message":"Warming \"shaders\" (412 / 1280)...","pid":12345}"#).unwrap();
        assert_eq!(build(&file), Some(Build { phase: "prewarm".into(), done: 412, total: 1280, ..Build::default() }));
    }

    /// The words this file and `platform.rs` share with the engine, in this checkout's own source.
    #[test]
    fn should_use_the_words_of_this_checkouts_engine() {
        let engine = |file: &str| std::fs::read_to_string(Path::new(env!("CARGO_MANIFEST_DIR")).join("../../engine").join(file)).unwrap();
        let progress = engine("crates/suspect-gpu/src/progress.rs");
        for word in ["\"window_ready\"", "\"prewarm\"", "\\\"phase\\\":", "\\\"done\\\":", "\\\"total\\\":"] {
            assert!(progress.contains(word), "{word}");
        }
        let main = engine("apps/suspect/src/main.rs");
        for arg in ["progress_file: Option<PathBuf>", "config: Option<PathBuf>"] {
            assert!(main.contains(arg), "{arg}");
        }
        assert!(engine("apps/suspect/src/nvprofile.rs").contains(&format!("\"{}\"", crate::platform::SKIP_HEAP_QUESTION)));
        let copies = engine("crates/suspect-hle/src/settings/copies.rs");
        assert!(copies.contains("\"suspect.stable.toml\"") && copies.contains("\"suspect.before.toml\""));
    }

    #[test]
    fn should_go_back_to_the_engines_stable_settings_and_keep_the_present_ones() {
        let s = Scratch::new("toml-stable");
        assert_eq!((stable_since(&s.0), back_to_stable(&s.0).unwrap_err()), (None, "no_stable".into()));
        std::fs::create_dir_all(s.0.data()).unwrap();
        std::fs::write(stable_path(&s.0), "a = 1\n").unwrap();
        std::fs::write(path(&s.0), "a = 2\n").unwrap();
        assert!(stable_since(&s.0).is_some_and(|at| home::now().abs_diff(at) < 60));
        back_to_stable(&s.0).unwrap();
        let read = |name: &str| std::fs::read_to_string(s.0.data().join(name)).unwrap();
        assert_eq!((read(TOML).as_str(), read("suspect.before.toml").as_str()), ("a = 1\n", "a = 2\n"));
        back_to_stable(&s.0).unwrap();
        assert_eq!(read("suspect.before.toml"), "a = 2\n", "the same again changes nothing");
    }
}
