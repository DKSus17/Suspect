// SPDX-License-Identifier: GPL-3.0-or-later
//! Starts the engine: the installed versions, the environment and arguments of a start (the same
//! for a preparation, because the switches are part of what a prepared pipeline is known by), the
//! preparation with its progress, the run itself and what is noted when it ends.
//!
//! The engine keeps its `BOGDY_*` names (it is a modified VIctory Bogdy and follows its source);
//! none is taken from the PC's own environment, where another edition may have left some.

use crate::gpu::Pc;
use crate::home::{self, Config, Home, ENGINE_EXE, GAME_EXE};
use serde::{Deserialize, Serialize};
use std::collections::BTreeMap;
use std::path::{Path, PathBuf};
use std::process::{Child, Command, Stdio};
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::Mutex;

pub const TITLE: &str = crate::storage::TITLE;
const NOTE: &str = "suspect-install.json";
const CREATE_NO_WINDOW: u32 = 0x0800_0000;

// ---- installed versions ----

/// What the launcher wrote in a version's folder when it installed it.
#[derive(Serialize, Deserialize, Clone, Debug, Default, PartialEq)]
#[serde(default)]
pub struct Installed {
    pub tag: String,
    pub version: String,
    /// "signed" (from a signed manifest) or "local" (a build the player added).
    pub source: String,
    pub exe_sha256: String,
    pub installed: u64,
    /// Files the version needs and does not have.
    #[serde(skip_deserializing)]
    pub missing: Vec<String>,
}

const NEEDED: [&str; 3] = ["SDL3.dll", "D3D12\\D3D12Core.dll", "shader-replace"];
const VISUAL_C: [&str; 3] = ["msvcp140.dll", "vcruntime140.dll", "vcruntime140_1.dll"];

pub fn missing(dir: &Path) -> Vec<String> {
    let system = std::env::var_os("SystemRoot").map(|r| PathBuf::from(r).join("System32"));
    let here = |n: &str| dir.join(n).exists();
    NEEDED
        .iter()
        .filter(|n| !here(n))
        .chain(VISUAL_C.iter().filter(|n| !here(n) && !system.as_ref().is_some_and(|s| s.join(n).is_file())))
        .map(|n| (*n).to_string())
        .collect()
}

/// A version folder's name is its tag: letters, digits, dots and dashes only.
pub fn tag_ok(tag: &str) -> bool {
    (1..=64).contains(&tag.len()) && tag.starts_with('v') && !tag.contains("..") && tag.bytes().all(|b| b.is_ascii_alphanumeric() || b == b'.' || b == b'-')
}

/// `(1, 0, 0, "alpha.2")`-like order: a pre-release comes before its release.
pub fn version_key(v: &str) -> (u64, u64, u64, bool, Vec<(u64, String)>) {
    let v = v.trim_start_matches('v');
    let (core, pre) = v.split_once('-').unwrap_or((v, ""));
    let mut n = core.split('.').map(|p| p.parse::<u64>().unwrap_or(0));
    let parts = pre.split('.').filter(|p| !p.is_empty()).map(|p| p.parse::<u64>().map_or_else(|_| (u64::MAX, p.to_string()), |n| (n, String::new()))).collect();
    (n.next().unwrap_or(0), n.next().unwrap_or(0), n.next().unwrap_or(0), pre.is_empty(), parts)
}

pub fn installed(home: &Home) -> Vec<Installed> {
    let mut out: Vec<Installed> = std::fs::read_dir(home.versions())
        .into_iter()
        .flatten()
        .flatten()
        .filter_map(|e| {
            let (dir, tag) = (e.path(), e.file_name().into_string().ok()?);
            if !tag_ok(&tag) || !dir.join(ENGINE_EXE).is_file() {
                return None;
            }
            let mut i: Installed = std::fs::read(dir.join(NOTE)).ok().and_then(|b| serde_json::from_slice(&b).ok()).unwrap_or_default();
            if i.version.is_empty() {
                i.version = tag.trim_start_matches('v').to_string();
            }
            i.tag = tag;
            i.missing = missing(&dir);
            Some(i)
        })
        .collect();
    out.sort_by(|a, b| version_key(&b.version).cmp(&version_key(&a.version)).then(b.installed.cmp(&a.installed)));
    out
}

/// The version to play: the chosen one, else the newest installed.
pub fn chosen(home: &Home, cfg: &Config) -> Option<Installed> {
    let mut all = installed(home);
    let at = all.iter().position(|i| i.tag == cfg.selected).unwrap_or(0);
    (at < all.len()).then(|| all.swap_remove(at))
}

pub fn note_installed(dir: &Path, i: &Installed) -> Result<(), String> {
    home::write_atomic(&dir.join(NOTE), serde_json::to_string_pretty(i).map_err(|e| e.to_string())?.as_bytes())
}

// ---- the experimental switches ----

pub struct Experiment {
    pub key: &'static str,
    pub values: &'static [&'static str],
    /// What it is for: "fps", "stutter", "vram" or "stability".
    pub aim: &'static str,
}

const fn x(key: &'static str, values: &'static [&'static str], aim: &'static str) -> Experiment {
    Experiment { key, values, aim }
}

/// Every one off unless the player turns it on; each documented in `engine/docs/environment-variables.md`
/// and measured on its own (`TEST_RESULTS.md`).
pub const EXPERIMENTS: &[Experiment] = &[
    x("BOGDY_NV_SKIP_EMPTY_DRAWS", &["1"], "fps"),
    x("BOGDY_NV_FEED_QUEUES", &["1"], "fps"),
    x("BOGDY_NV_CORE_THREADS", &["main", "busiest"], "fps"),
    x("BOGDY_THIN_BOOST", &["highest"], "fps"),
    x("BOGDY_THIN_REWRITE_BOOST", &["1"], "fps"),
    x("BOGDY_NV_UPLOAD_PREFILL", &["1"], "stutter"),
    x("BOGDY_DSTORAGE_WORKERS", &["4", "6"], "stutter"),
    x("BOGDY_NV_DSTORAGE_PRIORITY", &["above", "normal", "below"], "stutter"),
    x("BOGDY_NV_DSTORAGE_YIELD_MS", &["1", "2", "4", "8"], "stutter"),
    x("BOGDY_NV_PRELOAD_L3", &["1"], "stutter"),
    x("BOGDY_HEAP_KIND_LOCKS", &["1"], "stutter"),
    x("BOGDY_VSYNC_HOLD", &["1"], "stutter"),
    x("BOGDY_NV_ALIAS_SHARE_BY_NEED", &["1"], "vram"),
    x("BOGDY_NV_DLSSG_RELEASE_WHEN_OFF", &["1"], "vram"),
    x("BOGDY_NV_RESIDENCY_PRIORITY", &["1"], "vram"),
    x("BOGDY_DLSS_KEEP_SR", &["auto"], "vram"),
    x("BOGDY_NV_HOLD_FREED_VIEWS", &["1"], "stability"),
    x("BOGDY_NV_WINDOW_WAIT", &["1"], "stability"),
    x("BOGDY_ASYNC_COMPUTE", &["0"], "stability"),
];

pub fn experiment_ok(key: &str, value: &str) -> bool {
    EXPERIMENTS.iter().any(|e| e.key == key && e.values.contains(&value))
}

// ---- the start's environment ----

/// What a start differs in from the player's settings.
#[derive(Clone, Debug, Default)]
pub struct Extra {
    /// Gentler values for this run only, after a crash.
    pub safe: bool,
    /// Switches of a benchmark or the command line, over everything else.
    pub set: BTreeMap<String, String>,
    /// Another cache folder (a cold-cache measurement).
    pub cache: Option<PathBuf>,
    /// Frame generation held off: what is measured is the game's own frames.
    pub real_frames: bool,
    /// What the session is noted under ("" for a normal one).
    pub label: String,
}

#[derive(Clone, Debug, Default)]
pub struct Start {
    pub root: PathBuf,
    pub exe: PathBuf,
    pub tag: String,
    pub exe_sha256: String,
    pub console: &'static str,
    pub picture: String,
    pub env: BTreeMap<String, String>,
    pub args: Vec<String>,
    pub cache: PathBuf,
    /// The choices a session is noted with (no folders).
    pub settings: BTreeMap<String, String>,
}

pub fn ini_path(home: &Home) -> PathBuf {
    home.data().join(TITLE).join("settings.ini")
}

/// A value of the game menu's settings file.
pub fn saved_setting(ini: &str, key: &str) -> Option<String> {
    ini.lines()
        .filter_map(|l| l.split_once('='))
        .filter(|(k, _)| k.trim() == key)
        .filter_map(|(_, v)| v.trim().split([';', '#']).next().map(|v| v.split_whitespace().next().unwrap_or("").to_string()))
        .filter(|v| !v.is_empty())
        .next_back()
}

/// The console and output size a picture profile plays at (`None` size: the title's own).
pub fn picture_of(name: &str) -> Option<(&'static str, Option<&'static str>)> {
    match crate::options::picture_name(name) {
        "series-s-upscaled" | "series-s" => Some(("series-s", None)),
        "1080p-to-1440p" | "1080p-upscaled" | "native-1440p" => Some(("series-x", Some("2560x1440"))),
        "series-x" => Some(("series-x", None)),
        _ => None,
    }
}

fn size_ok(v: &str) -> bool {
    v.split_once('x').is_some_and(|(w, h)| [w, h].iter().all(|n| (3..=4).contains(&n.len()) && n.bytes().all(|b| b.is_ascii_digit())))
}

/// The output size of a start, and whether it is the player's own pick: the launcher's choice, a
/// size picked in the game menu, the picture profile's, the settings file's.
pub fn output_size(chosen: Option<&str>, picture: &str, ini: &str) -> Option<(String, bool)> {
    if let Some(v) = chosen {
        return Some((v.into(), true));
    }
    let mode = picture_of(picture);
    let saved = saved_setting(ini, "resolution").filter(|v| size_ok(v));
    let picked = match (&saved, saved_setting(ini, "resolution_picked")) {
        (Some(_), Some(note)) => crate::options::picture_name(&note) == if mode.is_some() { crate::options::picture_name(picture) } else { "f10" },
        _ => false,
    };
    let size = if picked { saved } else { mode.map_or(saved, |m| m.1.map(str::to_string)) };
    size.map(|s| (s, picked))
}

/// The values of one gentle run: nothing of them is written to the player's settings.
const SAFE_ROWS: [(&str, &str); 6] =
    [("frame_generation", "off"), ("upscaler_mode", "performance"), ("ray_tracing", "off"), ("ray_reconstruction", "off"), ("texture_detail", "1 level down"), ("reflex", "off")];

/// Puts this start together. Nothing is written and nothing started.
pub fn plan(home: &Home, cfg: &Config, pc: &Pc, extra: &Extra) -> Result<Start, String> {
    let version = chosen(home, cfg).ok_or("no_engine")?;
    if !cfg.game_ok() {
        return Err("no_game".into());
    }
    let root = home.versions().join(&version.tag);
    let cache = extra.cache.clone().unwrap_or_else(|| home.cache());
    let ini = std::fs::read_to_string(ini_path(home)).unwrap_or_default();
    let mut env = BTreeMap::new();
    let mut settings = BTreeMap::new();
    let mut set = |k: &str, v: String| {
        env.insert(k.to_string(), v);
    };
    set("BOGDY_CACHE_DIR", cache.display().to_string());
    set("BOGDY_DATA_DIR", home.data().display().to_string());
    set("BOGDY_GAME_DIR", cfg.game_dir.trim_end_matches('\\').to_string());
    set("BOGDY_FSR_PATH", root.join("fsr").display().to_string());
    set("BOGDY_STREAMLINE_DIR", root.join("streamline").display().to_string());
    set("BOGDY_DLSS_PATH", root.join("dlss").display().to_string());
    // With the player's data: beside the program it would go with each version.
    set("BOGDY_MNK_BINDINGS", home.data().join("bindings.ini").display().to_string());
    set("BOGDY_PROMPTS", "auto".into());
    set("BOGDY_PRELOAD_THREADS", "max".into());
    // The engine takes the NVIDIA card of its own accord; with two of them, the one picked here.
    if let Some(card) = pc.card.as_ref().filter(|_| pc.others.iter().any(|o| o.vendor == crate::gpu::NVIDIA)) {
        set("BOGDY_ADAPTER", card.name.clone());
    }

    let picture = if crate::options::PICTURES.contains(&cfg.picture.as_str()) { cfg.picture.clone() } else { String::new() };
    if !picture.is_empty() {
        set("VICTORY_PICTURE_MODE", picture.clone());
        settings.insert("picture".into(), picture.clone());
    }
    let shown = if picture.is_empty() { saved_setting(&ini, "picture_mode").unwrap_or_default() } else { picture.clone() };
    let console = picture_of(&shown).map_or("series-s", |p| p.0);

    let (size, rows) = crate::options::plan(&cfg.options, &pc.features);
    for (k, v) in &cfg.options {
        if crate::options::known(k, v) {
            settings.insert(k.clone(), v.clone());
        }
    }
    if let Some((v, picked)) = output_size(size.as_deref(), &shown, &ini) {
        settings.insert("output".into(), v.clone());
        set("BOGDY_RESOLUTION", v);
        set("VICTORY_RESOLUTION_SOURCE", if picked { "picked" } else { "default" }.into());
    }
    let wide = saved_setting(&ini, "ultrawide").filter(|v| matches!(v.as_str(), "on" | "off"));
    set("VICTORY_ULTRAWIDE", wide.unwrap_or_else(|| "auto".into()));

    let mut rows: Vec<String> = rows.map(|r| r.split(';').map(str::to_string).collect()).unwrap_or_default();
    // After the player's own choice of the row, which still goes: the engine takes the last one, and
    // notes against the other what the player changes in the game menu meanwhile (`agree.rs`).
    let mut fix = |k: &str, v: &str, settings: &mut BTreeMap<String, String>| {
        rows.push(format!("!{k}={v}"));
        settings.insert(k.into(), v.into());
    };
    if extra.safe {
        for (k, v) in SAFE_ROWS {
            fix(k, v, &mut settings);
        }
    } else if extra.real_frames {
        fix("frame_generation", "off", &mut settings);
    }
    if !rows.is_empty() {
        set("VICTORY_F10_START", rows.join(";"));
    }
    set("VICTORY_SKIP_INTRO", if cfg.skip_intro { "1" } else { "0" }.into());
    if extra.safe {
        set("BOGDY_NO_MODS", "1".into());
    } else {
        // Always, with or without mods: the engine's list of ready pipelines is named after its variables, so one
        // that came and went would make it go through all of them again.
        set("BOGDY_MODS_DIR", home.mods().display().to_string());
        if let Some(mods) = crate::mods::noted(home) {
            settings.insert("mods".into(), mods);
        }
    }

    let memory = crate::vram::plan(&cfg.vram);
    settings.insert("vram_profile".into(), cfg.vram.profile.clone());
    for (k, v) in memory.env {
        set(&k, v);
    }
    for (k, v) in cfg.experiments.iter().filter(|(k, v)| !extra.safe && experiment_ok(k, v)) {
        settings.insert(k.clone(), v.clone());
        set(k, v.clone());
    }
    if extra.safe {
        // One thing less that differs from the plainest path of the driver.
        set("BOGDY_ASYNC_COMPUTE", "0".into());
        set("BOGDY_NV_VRAM_GUARD", "1".into());
        settings.insert("safe".into(), "1".into());
    }
    for (k, v) in &extra.set {
        if (k.starts_with("BOGDY_") || k.starts_with("VICTORY_")) && !v.chars().any(char::is_control) {
            settings.insert(k.clone(), v.clone());
            set(k, v.clone());
        }
    }

    let mut args = vec!["run".into(), Path::new(&cfg.game_dir).join(GAME_EXE).display().to_string(), "--execute".into(), "--console".into(), console.into()];
    args.extend(memory.args);
    args.push("--".into());
    if cfg.skip_intro {
        args.push("-skipToIIS".into());
    }
    Ok(Start { exe: root.join(ENGINE_EXE), root, tag: version.tag, exe_sha256: version.exe_sha256, console, picture: shown, env, args, cache, settings })
}

/// The first start's game settings (the version's `default-settings.ini`), never over a file that is there.
fn first_settings(home: &Home, root: &Path, pc: &Pc) -> Result<(), String> {
    let ini = ini_path(home);
    let from = root.join("default-settings.ini");
    if ini.exists() || !from.is_file() {
        return Ok(());
    }
    let mut text = std::fs::read_to_string(from).map_err(|e| e.to_string())?;
    if pc.height > 1080 {
        text = text.replace("\nresolution = 1920x1080", "\nresolution = 2560x1440");
    }
    home::write_atomic(&ini, text.as_bytes())
}

// ---- running ----

#[derive(Serialize, Clone, Debug, Default, PartialEq)]
pub struct Progress {
    /// "preparing", "running", "ended", "failed" or "cancelled".
    pub state: &'static str,
    /// "scanning", "translating" or "making" while preparing.
    pub stage: &'static str,
    pub done: u64,
    pub total: u64,
    pub eta_s: Option<u64>,
    pub message: String,
}

static CHILD: Mutex<Option<u32>> = Mutex::new(None);
static BUSY: AtomicBool = AtomicBool::new(false);
static CANCEL: AtomicBool = AtomicBool::new(false);

/// Held while something of ours runs; one at a time.
struct Busy;
impl Busy {
    fn take() -> Result<Busy, String> {
        (!BUSY.swap(true, Ordering::SeqCst)).then_some(Busy).ok_or_else(|| "busy".into())
    }
}
impl Drop for Busy {
    fn drop(&mut self) {
        BUSY.store(false, Ordering::SeqCst);
        *CHILD.lock().unwrap_or_else(|e| e.into_inner()) = None;
    }
}

pub fn busy() -> bool {
    BUSY.load(Ordering::SeqCst)
}

/// Ends a preparation (never the game).
pub fn cancel() {
    CANCEL.store(true, Ordering::SeqCst);
}

/// The names of the running programs, lower case.
fn processes() -> Vec<String> {
    use windows::Win32::Foundation::CloseHandle;
    use windows::Win32::System::Diagnostics::ToolHelp::*;
    let mut out = Vec::new();
    // SAFETY: a snapshot handle of ours, closed at the end, and our own entry with its size set.
    unsafe {
        let Ok(snap) = CreateToolhelp32Snapshot(TH32CS_SNAPPROCESS, 0) else { return out };
        let mut e = PROCESSENTRY32W { dwSize: std::mem::size_of::<PROCESSENTRY32W>() as u32, ..Default::default() };
        let mut more = Process32FirstW(snap, &mut e).is_ok();
        while more {
            let end = e.szExeFile.iter().position(|&c| c == 0).unwrap_or(e.szExeFile.len());
            out.push(String::from_utf16_lossy(&e.szExeFile[..end]).to_ascii_lowercase());
            more = Process32NextW(snap, &mut e).is_ok();
        }
        let _ = CloseHandle(snap);
    }
    out
}

/// "" when nothing runs, "suspect" for this engine, "other" for another edition's game.
pub fn running_game() -> &'static str {
    let all = processes();
    if all.iter().any(|p| p == ENGINE_EXE) {
        "suspect"
    } else if all.iter().any(|p| p == "victory-amd.exe" || p == GAME_EXE) {
        "other"
    } else {
        ""
    }
}

fn spawn(start: &Start, args: &[String], log: &Path, more: &[(&str, String)]) -> Result<Child, String> {
    use std::os::windows::process::CommandExt;
    let file = |p: PathBuf| std::fs::File::create(p).map_err(|e| format!("log: {e}"));
    let mut c = Command::new(&start.exe);
    for (k, _) in std::env::vars_os() {
        let name = k.to_string_lossy().to_ascii_uppercase();
        if name.starts_with("BOGDY_") || name.starts_with("VICTORY_") {
            c.env_remove(&k);
        }
    }
    c.args(args)
        .current_dir(&start.root)
        .envs(&start.env)
        .envs(more.iter().map(|(k, v)| (*k, v.as_str())))
        .stdin(Stdio::null())
        .stdout(file(with_end(log, ".stdout.log"))?)
        .stderr(file(log.to_path_buf())?)
        .creation_flags(CREATE_NO_WINDOW);
    let child = c.spawn().map_err(|e| format!("{ENGINE_EXE}: {e}"))?;
    *CHILD.lock().unwrap_or_else(|e| e.into_inner()) = Some(child.id());
    Ok(child)
}

/// Whether NVIDIA's driver profile has the engine's value, asked of the engine itself, which only
/// reads it. None when it cannot say: no NVIDIA driver settings, or an engine without `--check`.
pub fn driver_profile_set(exe: &Path) -> Option<bool> {
    use std::os::windows::process::CommandExt;
    let mut c = Command::new(exe);
    c.args(["nvprofile", "--check"]).stdin(Stdio::null()).stdout(Stdio::null()).stderr(Stdio::null()).creation_flags(CREATE_NO_WINDOW);
    let mut child = c.spawn().ok()?;
    for _ in 0..100 {
        if let Some(end) = child.try_wait().ok()? {
            return profile_answer(end.code());
        }
        std::thread::sleep(std::time::Duration::from_millis(50));
    }
    let _ = child.kill();
    let _ = child.wait();
    None
}

fn profile_answer(code: Option<i32>) -> Option<bool> {
    match code {
        Some(0) => Some(true),
        Some(4) => Some(false),
        _ => None,
    }
}

/// `<log><end>`: the files beside a run's log.
pub fn with_end(log: &Path, end: &str) -> PathBuf {
    let mut name = log.as_os_str().to_os_string();
    name.push(end);
    name.into()
}

fn log_name(end: &str) -> String {
    use std::sync::atomic::AtomicU32;
    static N: AtomicU32 = AtomicU32::new(0);
    let now = std::time::SystemTime::now();
    let ms = now.duration_since(std::time::UNIX_EPOCH).map_or(0, |d| d.subsec_millis());
    let id = (std::process::id() << 8) ^ N.fetch_add(1, Ordering::Relaxed) ^ ms.rotate_left(20);
    format!("{}-{ms:03}-{id:08x}-{end}", crate::storage::stamp(now))
}

/// The preparation's progress in one line of its output.
pub fn progress_of(line: &str) -> Option<(&'static str, u64, u64)> {
    let line = line.trim();
    if let Some(scan) = line.strip_prefix("containers   scanning for shaders (files scanned: ") {
        return Some(("scanning", scan.split_once(',')?.0.trim().parse().ok()?, 0));
    }
    let (stage, done, total) = if let Some(count) = line.strip_prefix("PROGRESS ") {
        let (d, t) = count.trim().split_once('/')?;
        ("translating", d.trim().parse().ok()?, t.trim().parse().ok()?)
    } else {
        let (d, t) = line.strip_prefix("prepare")?.trim_start().split_once(" / ")?;
        ("making", d.trim().parse::<u64>().ok()?, t.trim().strip_suffix("made")?.trim().parse::<u64>().ok()?)
    };
    (total > 0 && done <= total).then_some((stage, done, total))
}

const MARKS: &str = "suspect-prepared.json";

/// What a preparation is for: the program and the switches that change what it makes.
pub fn prepare_key(start: &Start) -> String {
    use sha2::Digest;
    let mut h = sha2::Sha256::new();
    h.update(start.exe_sha256.as_bytes());
    h.update(start.console.as_bytes());
    for (k, v) in &start.env {
        let v = match k.as_str() {
            "VICTORY_F10_START" => crate::options::prepared_part(v),
            "BOGDY_GAME_DIR" | "BOGDY_RESOLUTION" | "BOGDY_ASYNC_COMPUTE" => v.clone(),
            _ => continue,
        };
        if v.is_empty() {
            continue;
        }
        h.update(format!("\n{k}={v}").as_bytes());
    }
    hex::encode(h.finalize())[..32].to_string()
}

fn marks(cache: &Path) -> BTreeMap<String, u64> {
    std::fs::read(cache.join(MARKS)).ok().and_then(|b| serde_json::from_slice(&b).ok()).unwrap_or_default()
}

pub fn prepared(start: &Start) -> bool {
    marks(&start.cache).contains_key(&prepare_key(start))
}

/// Makes the shaders and pipelines before the game. Blocking; `say` gets the progress.
pub fn prepare(home: &Home, start: &Start, say: &dyn Fn(Progress)) -> Result<(), String> {
    let _busy = Busy::take()?;
    prepare_inner(home, start, say)
}

fn prepare_inner(home: &Home, start: &Start, say: &dyn Fn(Progress)) -> Result<(), String> {
    CANCEL.store(false, Ordering::SeqCst);
    for dir in [home.logs(), home.data(), start.cache.clone()] {
        std::fs::create_dir_all(dir).map_err(|e| e.to_string())?;
    }
    let log = home.logs().join(log_name("prepare.log"));
    say(Progress { state: "preparing", stage: "scanning", ..Progress::default() });
    let mut child = spawn(start, &["prepare".to_string()], &log, &[])?;
    let out = with_end(&log, ".stdout.log");
    let (mut read, mut origin, mut last) = (0u64, None::<(&str, u64, std::time::Instant)>, ("", 0, 0));
    let status = loop {
        std::thread::sleep(std::time::Duration::from_millis(400));
        for line in new_lines(&out, &mut read) {
            let Some(now) = progress_of(&line) else { continue };
            if now == last {
                continue;
            }
            last = now;
            let (stage, done, total) = now;
            let (_, first, since) = *origin.get_or_insert((stage, done, std::time::Instant::now()));
            if origin.is_some_and(|o| o.0 != stage) {
                origin = Some((stage, done, std::time::Instant::now()));
            }
            let spent = since.elapsed().as_secs_f64();
            let eta_s = (total > done && done > first && spent > 5.0).then(|| (spent / (done - first) as f64 * (total - done) as f64) as u64);
            say(Progress { state: "preparing", stage, done, total, eta_s, message: String::new() });
        }
        if CANCEL.swap(false, Ordering::SeqCst) {
            let _ = child.kill();
            let _ = child.wait();
            return Err("cancelled".into());
        }
        if let Some(s) = child.try_wait().map_err(|e| e.to_string())? {
            break s;
        }
    };
    if !status.success() {
        return Err(format!("prepare_failed:{:#010x}", status.code().unwrap_or(-1)));
    }
    let mut m = marks(&start.cache);
    m.insert(prepare_key(start), home::now());
    home::write_atomic(&start.cache.join(MARKS), serde_json::to_string(&m).map_err(|e| e.to_string())?.as_bytes())
}

/// The whole lines a growing file gained since `read`.
fn new_lines(path: &Path, read: &mut u64) -> Vec<String> {
    use std::io::{Read, Seek, SeekFrom};
    let Ok(mut f) = std::fs::File::open(path) else { return Vec::new() };
    let mut bytes = Vec::new();
    if f.seek(SeekFrom::Start(*read)).is_err() || f.take(4 << 20).read_to_end(&mut bytes).is_err() {
        return Vec::new();
    }
    let Some(end) = bytes.iter().rposition(|&b| b == b'\n' || b == b'\r') else { return Vec::new() };
    *read += end as u64 + 1;
    String::from_utf8_lossy(&bytes[..end]).split(['\n', '\r']).filter(|l| !l.trim().is_empty()).map(str::to_string).collect()
}

const DRED_NEXT: &str = "gpu-hang-dred-next.txt";
const HANG_MARKS: [&str; 3] = ["host GPU device removed", "DXGI_ERROR_DEVICE_HUNG", "stall: no frame begun"];
/// Ctrl+C or the console closed: the player ended it.
const CLOSED: u32 = 0xC000_013A;

/// A finished run: its log, its exit code and the frame times file (when measured).
#[derive(Debug, Clone)]
pub struct Ended {
    pub log: PathBuf,
    pub code: u32,
    pub frames: Option<PathBuf>,
    pub dred: bool,
}

/// Prepares when needed, then plays until the game closes. Blocking.
pub fn play(home: &Home, cfg: &Config, pc: &Pc, start: &Start, say: &dyn Fn(Progress)) -> Result<Ended, String> {
    let _busy = Busy::take()?;
    if running_game() == "suspect" {
        return Err("running".into());
    }
    let saves = crate::saves::places(&home.root);
    crate::saves::backup_before_version(&saves, &start.tag, home::now())?;
    first_settings(home, &start.root, pc)?;
    if !prepared(start) {
        match prepare_inner(home, start, say) {
            Ok(()) => {}
            // The game makes what is missing itself, only slower: a failed preparation does not stop it.
            Err(e) if e.starts_with("prepare_failed") => {}
            Err(e) => return Err(e),
        }
    }
    let log = home.logs().join(log_name("runtime.log"));
    std::fs::create_dir_all(home.logs()).map_err(|e| e.to_string())?;
    let mut more = Vec::new();
    let marker = home.logs().join(DRED_NEXT);
    let dred = cfg.dred || marker.is_file();
    if dred {
        more.push(("BOGDY_D3D12_DRED", "1".to_string()));
        let _ = std::fs::remove_file(&marker);
    }
    let frames = cfg.measure.then(|| with_end(&log, ".frames.txt"));
    if let Some(f) = &frames {
        more.push(("BOGDY_FRAME_TIMES", f.display().to_string()));
    }
    let launch = serde_json::json!({ "Engine": "suspect", "Version": start.tag, "Console": start.console, "Picture": start.picture, "Settings": start.settings });
    home::write_atomic(&with_end(&log, ".launch.json"), launch.to_string().as_bytes())?;
    let mut child = spawn(start, &start.args, &log, &more)?;
    say(Progress { state: "running", ..Progress::default() });
    let status = child.wait().map_err(|e| e.to_string())?;
    let code = status.code().unwrap_or(-1) as u32;
    let note = serde_json::json!({ "ExitCode": code as i32, "ExitCodeHex": format!("0x{code:08X}"), "Ended": home::now() });
    let _ = home::write_atomic(&with_end(&log, ".exit.json"), note.to_string().as_bytes());
    if code != 0 && code != CLOSED && hung(&log) {
        let _ = std::fs::write(&marker, log.file_name().unwrap_or_default().to_string_lossy().as_bytes());
    }
    Ok(Ended { log, code, frames: frames.filter(|f| f.is_file()), dred })
}

pub fn hung(log: &Path) -> bool {
    crate::report::end_of(log).is_some_and(|t| HANG_MARKS.iter().any(|m| t.contains(m)))
}

/// "clean", "closed" (the player's own), "gpu" (the device was lost), "crash" or "error".
pub fn outcome(code: u32, device_lost: bool) -> &'static str {
    match code {
        0 => "clean",
        CLOSED => "closed",
        _ if device_lost => "gpu",
        0x8000_0000.. | 101 => "crash",
        _ => "error",
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::gpu::{features, Arch, Card, NVIDIA};
    use crate::home::scratch::Scratch;

    fn pc(arch: Arch) -> Pc {
        let card = Card { name: "NVIDIA GeForce".into(), vendor: NVIDIA, arch, vram_mb: 8018, feature_level_12: true, mesh_shaders: true, ray_tracing: 11, ..Card::default() };
        Pc { features: features(Some(&card), Some(true)), card: Some(card), height: 1080, ..Pc::default() }
    }

    #[test]
    fn should_not_guess_the_driver_profile_of_an_engine_that_cannot_say() {
        // 0 set, 4 not set; 1 not read, 2 an engine without `--check`, 3 no driver settings.
        let said: Vec<_> = (0..5).map(|c| profile_answer(Some(c))).collect();
        assert_eq!(said, [Some(true), None, None, None, Some(false)]);
        assert_eq!(profile_answer(None), None);
        assert_eq!(driver_profile_set(Path::new("no-such-engine.exe")), None);
    }

    fn ready(name: &str) -> (Scratch, Config) {
        let s = Scratch::new(name);
        let (version, game) = (s.0.versions().join("v1.0.0-alpha.1"), s.0.root.join("game"));
        for d in [&version, &game] {
            std::fs::create_dir_all(d).unwrap();
        }
        std::fs::write(version.join(ENGINE_EXE), "x").unwrap();
        std::fs::write(game.join(GAME_EXE), "x").unwrap();
        let cfg = Config { game_dir: game.display().to_string(), ..Config::default() };
        (s, cfg)
    }

    #[test]
    fn should_need_an_engine_and_a_game() {
        let s = Scratch::new("plan-empty");
        assert_eq!(plan(&s.0, &Config::default(), &pc(Arch::Ampere), &Extra::default()).unwrap_err(), "no_engine");
        let (s, mut cfg) = ready("plan-nogame");
        cfg.game_dir.clear();
        assert_eq!(plan(&s.0, &cfg, &pc(Arch::Ampere), &Extra::default()).unwrap_err(), "no_game");
    }

    #[test]
    fn should_start_the_nvidia_card_with_only_what_was_chosen() {
        let (s, mut cfg) = ready("plan");
        let start = plan(&s.0, &cfg, &pc(Arch::Ampere), &Extra::default()).unwrap();
        assert_eq!(start.env["BOGDY_NV_VRAM_GUARD"], "1", "the automatic memory profile");
        assert!(!start.env.contains_key("VICTORY_F10_START") && !start.env.contains_key("BOGDY_ADAPTER"));
        assert!(start.env["BOGDY_CACHE_DIR"].ends_with("suspect-cache"));
        // Named before NVIDIA's files are there: a first start once ran without DLSS for this.
        assert!(!start.root.join("dlss").exists() && start.env["BOGDY_DLSS_PATH"].ends_with("dlss"));
        assert_eq!(start.args[2..], ["--execute", "--console", "series-s", "--", "-skipToIIS"].map(String::from));
        cfg.options.insert("upscaler".into(), "dlss".into());
        cfg.options.insert("frame_generation".into(), "2x".into());
        cfg.experiments.insert("BOGDY_NV_FEED_QUEUES".into(), "1".into());
        cfg.experiments.insert("BOGDY_NV_CORE_THREADS".into(), "nonsense".into());
        cfg.picture = "native-1440p".into();
        let start = plan(&s.0, &cfg, &pc(Arch::Ampere), &Extra::default()).unwrap();
        assert_eq!(start.env["VICTORY_F10_START"], "upscaler=dlss", "no frame generation on an RTX 30");
        assert_eq!((start.env["BOGDY_RESOLUTION"].as_str(), start.console), ("2560x1440", "series-x"));
        assert!(start.env.contains_key("BOGDY_NV_FEED_QUEUES") && !start.env.contains_key("BOGDY_NV_CORE_THREADS"));
    }

    #[test]
    fn should_hold_generation_off_when_measuring_and_be_gentle_after_a_crash() {
        let (s, mut cfg) = ready("plan-extra");
        cfg.options.insert("frame_generation".into(), "2x".into());
        cfg.options.insert("motion_blur".into(), "off".into());
        cfg.experiments.insert("BOGDY_NV_FEED_QUEUES".into(), "1".into());
        let measured = plan(&s.0, &cfg, &pc(Arch::Ada), &Extra { real_frames: true, ..Extra::default() }).unwrap();
        let rows = &measured.env["VICTORY_F10_START"];
        assert!(rows.contains("motion_blur=off") && rows.ends_with(";!frame_generation=off"), "the last one counts: {rows}");
        let safe = plan(&s.0, &cfg, &pc(Arch::Ada), &Extra { safe: true, ..Extra::default() }).unwrap();
        assert_eq!(safe.env["BOGDY_ASYNC_COMPUTE"], "0");
        assert!(!safe.env.contains_key("BOGDY_NV_FEED_QUEUES") && safe.env["VICTORY_F10_START"].contains("!ray_tracing=off"));
        assert!(measured.env.contains_key("BOGDY_MODS_DIR") && !measured.settings.contains_key("mods"), "the same variables with and without mods");
        std::fs::create_dir_all(s.0.mods()).unwrap();
        std::fs::write(s.0.mods().join("own.asi"), "x").unwrap();
        let with = |safe| plan(&s.0, &cfg, &pc(Arch::Ada), &Extra { safe, ..Extra::default() }).unwrap();
        assert_eq!((with(false).env["BOGDY_MODS_DIR"].clone(), with(false).settings["mods"].as_str()), (s.0.mods().display().to_string(), "1"));
        assert!(with(true).env["BOGDY_NO_MODS"] == "1" && !with(true).env.contains_key("BOGDY_MODS_DIR"), "a gentle start has no mods");
        for (k, v) in SAFE_ROWS {
            assert!(crate::options::known(k, v), "{k}={v}");
        }
    }

    #[test]
    fn should_take_the_output_size_the_player_picked_first() {
        let ini = "; x\nresolution = 1920x1080 ; note\nresolution_picked = series-x\n";
        assert_eq!(output_size(Some("1280x720"), "series-x", ini), Some(("1280x720".into(), true)));
        assert_eq!(output_size(None, "series-x", ini), Some(("1920x1080".into(), true)));
        assert_eq!(output_size(None, "1080p-upscaled", "resolution = 1920x1080\nresolution_picked = 1080p-fsr\n"), Some(("1920x1080".into(), true)));
        assert_eq!(output_size(None, "native-1440p", ini), Some(("2560x1440".into(), false)));
        assert_eq!(output_size(None, "", "resolution = default\n"), None);
    }

    #[test]
    fn should_prepare_again_only_for_what_changes_the_pipelines() {
        let (s, mut cfg) = ready("prepare-key");
        let key = |cfg: &Config| prepare_key(&plan(&s.0, cfg, &pc(Arch::Ampere), &Extra::default()).unwrap());
        let base = key(&cfg);
        cfg.options.insert("motion_blur".into(), "off".into());
        cfg.experiments.insert("BOGDY_NV_FEED_QUEUES".into(), "1".into());
        assert_eq!(key(&cfg), base);
        cfg.options.insert("vignette".into(), "off".into());
        assert_ne!(key(&cfg), base);
    }

    #[test]
    fn should_read_the_preparation_progress() {
        assert_eq!(progress_of("containers   scanning for shaders (files scanned: 12, found 3)"), Some(("scanning", 12, 0)));
        assert_eq!(progress_of("PROGRESS 10/400"), Some(("translating", 10, 400)));
        assert_eq!(progress_of("prepare      7 / 90 made"), Some(("making", 7, 90)));
        assert_eq!(progress_of("prepare 9 / 3 made"), None);
        assert_eq!(progress_of("something else"), None);
    }

    #[test]
    fn should_order_versions_and_refuse_odd_tags() {
        let mut v = ["1.0.0", "1.0.0-alpha.2", "1.0.0-alpha.10", "1.0.1-beta.1", "1.0.0-beta.1"];
        v.sort_by_key(|v| version_key(v));
        assert_eq!(v, ["1.0.0-alpha.2", "1.0.0-alpha.10", "1.0.0-beta.1", "1.0.0", "1.0.1-beta.1"]);
        for bad in ["", "1.0", "v1/..", "v1..2", "v1 0", r"v1\x"] {
            assert!(!tag_ok(bad), "{bad}");
        }
        assert!(tag_ok("v1.0.0-alpha.1"));
    }

    #[test]
    fn should_tell_how_a_run_ended() {
        assert_eq!(outcome(0, false), "clean");
        assert_eq!(outcome(CLOSED, false), "closed");
        assert_eq!(outcome(1, true), "gpu");
        assert_eq!(outcome(0xC000_0005, false), "crash");
        assert_eq!(outcome(1, false), "error");
    }

    /// Every switch offered is one the engine reads.
    #[test]
    fn should_offer_only_switches_the_engine_has() {
        let list = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../engine/scripts/engine-switches.txt");
        let Ok(list) = std::fs::read_to_string(list) else { return };
        for k in EXPERIMENTS.iter().map(|e| e.key).chain(["BOGDY_NV_VRAM_GUARD", "BOGDY_FRAME_TIMES", "BOGDY_VRAM_TARGET_PCT", "BOGDY_KEPT_MIPS_MB", "BOGDY_INFLATE_CACHE_MB", "BOGDY_ADAPTER"]) {
            assert!(list.lines().any(|l| l.trim() == k), "{k}");
        }
    }
}
