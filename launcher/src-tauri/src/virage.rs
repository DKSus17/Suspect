// SPDX-License-Identifier: GPL-3.0-or-later
//! The benchmark with VIrage (github.com/VIrage-bench/VIrage, GPL-3.0-or-later): its package, a folder for each run,
//! what the run's documents prove and the copy of them for PortWatch. The run itself is `virage_run.rs`'s.
//!
//! Four things are never mixed: a run is `completed` (the game ended with 0 and every pass has its new document),
//! `validated` (shown as "profile validated": VIrage's own tool passes every pass, they are the track asked for, in
//! its order, at the console's sizes), has VIrage's own seal of its settings (`Pass::seal`, shown as written) and,
//! for PortWatch, is always unconfirmed: nobody but PortWatch says what it takes.

use crate::engine::{self, Progress};
use crate::gpu::Pc;
use crate::home::{self, Config, Home};
use crate::virage_run::{self, Finished, Request};
use crate::{cachesize, native, storage, update};
use serde::{Deserialize, Serialize};
use serde_json::Value;
use std::collections::{BTreeMap, BTreeSet};
use std::path::{Component, Path, PathBuf};
use std::sync::atomic::{AtomicBool, AtomicU64, Ordering};
use std::sync::Mutex;

pub const URL: &str = "https://github.com/VIrage-bench/VIrage/releases/download/v1.1.2/virage-v1.1.2-headless-win-x64.zip";
const NAME: &str = "virage-v1.1.2-headless-win-x64";
const ZIP_SIZE: u64 = 5_167_057;
const ZIP_SHA256: &str = "ad61aef92d75afbdf7e4d49d50f48e9afc232d759b5cf028362a84e3d6b9a0d3";
/// Of `mods\VIrage.asi`, the one module an engine loads for a run.
pub const MODULE_SHA256: &str = "2580427766ef25a444a428f999bb4827416abc5f7e747dc63c3ab61119255116";
const TRACK: &str = "tracks/virage-reference.toml";
const QUICK: &str = "routes/city_60s.flight";

/// The one run of this window at a time, and its folder.
static ONE: Mutex<()> = Mutex::new(());
static CURRENT: Mutex<Option<PathBuf>> = Mutex::new(None);
static FETCHING: AtomicBool = AtomicBool::new(false);

fn root(home: &Home) -> PathBuf {
    home.root.join("virage")
}
fn sessions(home: &Home) -> PathBuf {
    root(home).join("sessions")
}
fn package_dir(home: &Home) -> PathBuf {
    root(home).join("package").join("v1.1.2")
}
fn current() -> Option<PathBuf> {
    CURRENT.lock().unwrap_or_else(|e| e.into_inner()).clone()
}

// ---- the package ----

/// The package as unpacked.
pub struct Package {
    app: PathBuf,
    mods: PathBuf,
    pub module: PathBuf,
}

fn package_at(dir: &Path) -> Package {
    let top = dir.join(NAME);
    let mods = top.join("mods");
    Package { app: top.join("VIrage-App.exe"), module: mods.join("VIrage.asi"), mods }
}

/// Unpacks `zip` into `dir`, every file again, so that what is run is what the checked ZIP has. Nothing is written
/// outside `dir\<NAME>`.
fn unpack(zip: &Path, zip_sha256: &str, module_sha256: &str, dir: &Path) -> Result<Package, String> {
    use std::io::Read;
    if update::sha256_file(zip)? != zip_sha256 {
        return Err("virage:hash".into());
    }
    let broken = |e: zip::result::ZipError| format!("virage:download:{e}");
    let mut archive = zip::ZipArchive::new(std::fs::File::open(zip).map_err(|e| e.to_string())?).map_err(broken)?;
    for i in 0..archive.len() {
        let entry = archive.by_index(i).map_err(broken)?;
        let raw = entry.name().to_string();
        let safe = !entry.is_symlink() && !raw.starts_with(['/', '\\']) && !raw.split(['/', '\\']).any(|p| p == ".." || p.contains(':'));
        let name = entry.enclosed_name().filter(|n| safe && n.starts_with(NAME) && n.components().all(|c| matches!(c, Component::Normal(_)))).ok_or("virage:download:unsafe_zip")?;
        if entry.is_dir() {
            continue;
        }
        let mut bytes = Vec::new();
        entry.take(64 << 20).read_to_end(&mut bytes).map_err(|e| format!("virage:download:{e}"))?;
        home::write_atomic(&dir.join(name), &bytes)?;
    }
    let package = package_at(dir);
    if !package.module.is_file() || !package.app.is_file() {
        return Err("virage:module_missing".into());
    }
    if update::sha256_file(&package.module)? != module_sha256 {
        return Err("virage:hash".into());
    }
    Ok(package)
}

/// The package, downloaded now if it is not here (only a run the player started asks for it), unpacked and checked.
fn ensure(home: &Home, tell: &dyn Fn(u64, u64)) -> Result<Package, String> {
    let dir = package_dir(home);
    let zip = dir.join(format!("{NAME}.zip"));
    if !update::sha256_file(&zip).is_ok_and(|h| h == ZIP_SHA256) {
        // One download at a time, also with the updates: they share their Cancel.
        let _operation = crate::UPDATE_ACTION.try_lock().map_err(|_| "busy")?;
        let release = update::Release { version: "1.1.2".into(), tag: "v1.1.2".into(), url: URL.into(), size: ZIP_SIZE, sha256: ZIP_SHA256.into(), ..Default::default() };
        let done = AtomicU64::new(0);
        FETCHING.store(true, Ordering::SeqCst);
        // What says the progress stays on this thread; the download goes on another.
        let got = std::thread::scope(|s| {
            let fetch = s.spawn(|| tauri::async_runtime::block_on(update::download(home, &release, &|n, _| done.store(n, Ordering::Relaxed))));
            while !fetch.is_finished() {
                tell(done.load(Ordering::Relaxed), ZIP_SIZE);
                std::thread::sleep(std::time::Duration::from_millis(150));
            }
            fetch.join().unwrap_or_else(|_| Err("panic".into()))
        });
        FETCHING.store(false, Ordering::SeqCst);
        let got = got.map_err(|e| match e.as_str() {
            "cancelled" => e,
            "download_wrong" => "virage:hash".into(),
            _ => format!("virage:download:{e}"),
        })?;
        std::fs::create_dir_all(&dir).map_err(|e| e.to_string())?;
        let part = zip.with_extension("part");
        std::fs::copy(&got, &part).and_then(|_| std::fs::rename(&part, &zip)).map_err(|e| e.to_string())?;
        let _ = std::fs::remove_file(got);
    }
    let package = unpack(&zip, ZIP_SHA256, MODULE_SHA256, &dir)?;
    drop_earlier(home);
    Ok(package)
}

/// The packages of the versions before go once this one is here: no run takes them again.
fn drop_earlier(home: &Home) {
    let own = package_dir(home);
    for earlier in std::fs::read_dir(root(home).join("package")).into_iter().flatten().flatten().map(|e| e.path()) {
        if earlier != own && storage::plain_dir(&earlier) {
            let _ = std::fs::remove_dir_all(earlier);
        }
    }
}

/// Cancel: of the download here, and of the game's run through the engine's own.
pub fn cancel() {
    engine::cancel();
    if FETCHING.load(Ordering::SeqCst) {
        update::cancel();
    }
}

// ---- what VIrage's own tool says ----

/// What a route asks of the documents: a track's hash and its passes in order, or one route file's hash.
#[derive(Clone, Default)]
pub struct Expected {
    track: String,
    names: Vec<String>,
    route_sha256: String,
}

pub trait Judge {
    fn expected(&self, route: &str) -> Result<Expected, String>;
    /// `Err`: the first check that failed.
    fn verify(&self, folder: &Path) -> Result<(), String>;
}

impl Package {
    fn ask(&self, args: &[&std::ffi::OsStr]) -> Result<std::process::Output, String> {
        use std::os::windows::process::CommandExt;
        // (CREATE_NO_WINDOW: the tool is a console program.)
        std::process::Command::new(&self.app).args(args).stdin(std::process::Stdio::null()).creation_flags(0x0800_0000).output().map_err(|e| e.to_string())
    }
}

impl Judge for Package {
    fn expected(&self, route: &str) -> Result<Expected, String> {
        let file = self.mods.join(route);
        if route != TRACK {
            let name = file.file_stem().and_then(|s| s.to_str()).unwrap_or_default().to_string();
            return Ok(Expected { names: vec![name], route_sha256: update::sha256_file(&file)?, ..Expected::default() });
        }
        let out = self.ask(&["resolve-track".as_ref(), file.as_os_str(), "--json".as_ref()])?;
        let doc: Value = serde_json::from_slice(&out.stdout).map_err(|_| "resolve-track")?;
        // As the module names a pass's route, and its folder after it.
        let word = |v: &Value| v.as_str().unwrap_or_default().chars().map(|c| if c.is_ascii_alphanumeric() || c == '_' || c == '-' { c } else { '_' }).collect::<String>();
        let names: Vec<String> = doc["passes"].as_array().into_iter().flatten().map(|p| format!("{}-{}", word(&p["part"]), word(&p["pass_name"])).chars().take(64).collect()).collect();
        let track = doc["track_sha256"].as_str().unwrap_or_default().to_string();
        if names.is_empty() || track.is_empty() {
            return Err("resolve-track".into());
        }
        Ok(Expected { track, names, ..Expected::default() })
    }

    fn verify(&self, folder: &Path) -> Result<(), String> {
        let out = self.ask(&["verify".as_ref(), folder.as_os_str(), "--official".as_ref(), MODULE_SHA256.as_ref()])?;
        if out.status.success() {
            return Ok(());
        }
        let text = String::from_utf8_lossy(&out.stdout);
        let line = text.lines().find(|l| l.starts_with("[FAIL]")).map(|l| l.split_whitespace().skip(1).collect::<Vec<_>>().join(" "));
        Err(line.map_or_else(|| format!("exit {}", out.status.code().unwrap_or(-1)), |l| l.chars().take(200).collect()))
    }
}

// ---- a session ----

/// One pass as its verified document gives it.
#[derive(Serialize, Deserialize, Clone, Debug, Default, PartialEq)]
#[serde(default)]
pub struct Pass {
    pub number: u32,
    pub name: String,
    /// Its folder under `series\` ("" for a run of one route).
    pub dir: String,
    pub verified: bool,
    /// Real frames: VIrage counts none that generation adds.
    pub avg_fps: Option<f64>,
    pub low1_fps: Option<f64>,
    pub p99_ms: Option<f64>,
    pub stutters: Option<u64>,
    pub over_50: Option<u64>,
    /// VIrage's own seal of the settings.
    pub seal: String,
    pub report: bool,
}

#[derive(Serialize, Deserialize, Clone, Debug, Default, PartialEq)]
#[serde(default)]
pub struct Check {
    pub completed: bool,
    pub validated: bool,
    /// `<code>:<pass, or 0 for the whole run>[:<detail>]`.
    pub reasons: Vec<String>,
    /// Frame generation: "off" (seen off in every pass), "on" or "unverified".
    pub fg: String,
    pub passes: Vec<Pass>,
}

#[derive(Serialize, Deserialize, Clone, Debug, Default, PartialEq)]
#[serde(default)]
pub struct Session {
    pub id: String,
    /// Seconds since 1970.
    pub created: u64,
    pub engine: String,
    pub console: String,
    pub kind: String,
    pub route: String,
    pub preset: String,
    /// Passes the route has.
    pub passes: u32,
    pub version: String,
    pub exe_sha256: String,
    /// The engine's log: its name alone, no folder.
    pub log: String,
    pub exit_code: Option<u32>,
    /// The launcher saw the run end; a session without it was cut.
    pub ended: bool,
    pub error: String,
    pub check: Option<Check>,
}

fn request(engine: &str, console: &str, kind: &str) -> Result<Request, String> {
    let engine = [native::CLASSIC, native::NATIVE].into_iter().find(|e| *e == engine).ok_or("unknown_engine")?;
    let console = ["series-s", "series-x"].into_iter().find(|c| *c == console).ok_or("unknown")?;
    // `auto` flies no prewarm run with one measured run. The quick test asks for one, and so does the reference:
    // VIrage's own seals need it, PortWatch's two boards among them.
    let (route, preset, warmup) = match kind {
        "quick" => (QUICK, "custom", "1"),
        "reference" => (TRACK, if console == "series-s" { "1080p-standard" } else { "custom" }, "1"),
        "portwatch" => (TRACK, if console == "series-s" { "portwatch-series-s" } else { "portwatch-series-x" }, "1"),
        _ => return Err("unknown".into()),
    };
    Ok(Request { engine, console, route, preset, runs: 1, warmup })
}

/// The render and output sizes each console's profile is.
fn sizes(console: &str) -> ((u32, u32), (u32, u32)) {
    if console == "series-x" { ((2560, 1440), (3840, 2160)) } else { ((1280, 720), (1920, 1080)) }
}

/// `2026-12-27T22:15:00Z`.
fn iso(secs: u64) -> String {
    let (y, mo, d, h, mi, s) = storage::civil(secs as i64);
    format!("{y:04}-{mo:02}-{d:02}T{h:02}:{mi:02}:{s:02}Z")
}

/// A new folder `parent\name`, or `name-2`, `name-3`…: none is ever written into again.
fn claim(parent: &Path, name: &str) -> Result<(String, PathBuf), String> {
    std::fs::create_dir_all(parent).map_err(|e| e.to_string())?;
    for n in 1..1000 {
        let id = if n == 1 { name.to_string() } else { format!("{name}-{n}") };
        let dir = parent.join(&id);
        match std::fs::create_dir(&dir) {
            Ok(()) => return Ok((id, dir)),
            Err(e) if e.kind() == std::io::ErrorKind::AlreadyExists => {}
            Err(e) => return Err(e.to_string()),
        }
    }
    Err("folder_taken".into())
}

fn save(dir: &Path, s: &Session) -> Result<(), String> {
    home::write_atomic(&dir.join("session.json"), serde_json::to_string_pretty(s).map_err(|e| e.to_string())?.as_bytes())
}

fn load(dir: &Path) -> Option<Session> {
    let mut s: Session = serde_json::from_slice(&std::fs::read(dir.join("session.json")).ok()?).ok()?;
    // The folder says which session this is: a file changed by hand cannot name another one.
    s.id = dir.file_name()?.to_string_lossy().into_owned();
    Some(s)
}

/// Whether `dir`, as a session's file gives it, is one folder's name and nothing that leads elsewhere ("": none).
fn one_folder(dir: &str) -> bool {
    let mut parts = Path::new(dir).components();
    dir.is_empty() || matches!((parts.next(), parts.next()), (Some(Component::Normal(name)), None) if name == dir)
}

/// The folder of the session `id`, which is a name alone.
fn session_dir(home: &Home, id: &str) -> Result<PathBuf, String> {
    let plain = !id.is_empty() && id.chars().all(|c| c.is_ascii_alphanumeric() || c == '-');
    let dir = sessions(home).join(id);
    if plain && dir.join("session.json").is_file() { Ok(dir) } else { Err("no_session".into()) }
}

// ---- the engine's cache, the first time ----

/// What stays free on the drive once the player's cache is copied.
const LEFT_FREE_GB: u64 = 10;

/// The files below `dir\below` with their sizes, without links and without locks.
fn cache_files(dir: &Path, below: &Path, out: &mut Vec<(PathBuf, u64)>) -> std::io::Result<()> {
    for e in std::fs::read_dir(dir.join(below))? {
        let e = e?;
        let (kind, name) = (e.file_type()?, below.join(e.file_name()));
        if kind.is_symlink() {
            continue;
        } else if kind.is_dir() {
            cache_files(dir, &name, out)?;
        } else if !name.extension().is_some_and(|x| x.eq_ignore_ascii_case("lock")) {
            out.push((name, e.metadata()?.len()));
        }
    }
    Ok(())
}

/// Copies `files` of `from` into `to`, in blocks; `false` when Cancel came between two of them.
fn copy_blocks(from: &Path, to: &Path, files: &[(PathBuf, u64)], tell: &dyn Fn(u64, u64)) -> std::io::Result<bool> {
    use std::io::{Read, Write};
    let total = files.iter().map(|f| f.1).sum();
    let (mut done, mut block) = (0, vec![0u8; 8 << 20]);
    for (name, size) in files {
        let target = to.join(name);
        std::fs::create_dir_all(target.parent().unwrap_or(to))?;
        let (mut read, mut write) = (std::fs::File::open(from.join(name))?, std::fs::File::create_new(target)?);
        let mut copied = 0;
        loop {
            if engine::cancelled() {
                return Ok(false);
            }
            let n = read.read(&mut block)?;
            if n == 0 {
                break;
            }
            write.write_all(&block[..n])?;
            copied += n as u64;
            done += n as u64;
            tell(done, total);
        }
        if copied != *size {
            return Err(std::io::Error::other("a file changed while it was copied"));
        }
        write.set_modified(read.metadata()?.modified()?)?;
    }
    Ok(true)
}

/// Before an engine's first run its VIrage cache starts as a copy of the player's, which is only read: the engines
/// write into their files, so no links of either kind. It goes into `<to>.part` and is named at the end. Nothing here
/// fails a run, which without the copy starts cold: the only error is "cancelled".
fn seed(from: &Path, to: &Path, free_gb: Option<u64>, tell: &dyn Fn(u64, u64)) -> Result<(), String> {
    let there = |p: &Path| std::fs::symlink_metadata(p).is_ok();
    if storage::measure(to).1 > 0 || (there(to) && !storage::plain_dir(to)) || !storage::plain_dir(from) {
        return Ok(());
    }
    // A copy cut short before is ours, and only that folder goes.
    let part = to.with_extension("part");
    if there(&part) && (!storage::plain_dir(&part) || std::fs::remove_dir_all(&part).is_err()) {
        return Ok(());
    }
    let mut files = Vec::new();
    if cache_files(from, Path::new(""), &mut files).is_err() || files.is_empty() {
        return Ok(());
    }
    let need = files.iter().map(|f| f.1).sum::<u64>().div_ceil(1 << 30) + LEFT_FREE_GB;
    if free_gb.is_some_and(|free| free < need) {
        return Ok(());
    }
    let copied = copy_blocks(from, &part, &files, tell);
    if matches!(copied, Ok(true)) {
        // (at most folders without a file: the engine made them and wrote nothing)
        let _ = std::fs::remove_dir_all(to);
        if crate::tools::shader_cache::name(&part, to).is_ok() {
            return Ok(());
        }
    }
    let _ = std::fs::remove_dir_all(&part);
    if matches!(copied, Ok(false)) { Err("cancelled".into()) } else { Ok(()) }
}

/// [`seed`] for `engine`, with nothing else of ours running: Play cannot start while the player's cache is read.
/// `Busy` is this window's alone; the mods' lock, taken alone, stops a start in another one (a start shares it).
fn first_cache(home: &Home, engine: &str, tell: &dyn Fn(u64, u64)) -> Result<(), String> {
    let _mods = crate::mods::hold(home, true).map_err(|_| "busy")?;
    let _busy = engine::Busy::take()?;
    if !engine::running_game().is_empty() {
        return Err("running".into());
    }
    let from = if engine == native::NATIVE {
        // Its pipelines may still be compiling behind, into the folder that is about to be read.
        native::stop_later(home);
        home.native_cache()
    } else {
        cachesize::toml_cache_in(&home.root)
    };
    let to = storage::virage_cache(&home.root, engine);
    seed(&from, &to, crate::gpu::free_gb(&to), tell)
}

/// The version of the engine a run would start; `None`: that engine is not installed.
fn version_of(home: &Home, cfg: &Config, engine: &str) -> Option<String> {
    if engine == native::NATIVE { native::installed(home).map(|n| n.version) } else { engine::chosen(home, cfg).map(|c| c.version) }
}

/// Whether an engine of `version` is from before the first that loads VIrage's module, 3.1.0 (a beta of it loads it).
/// One from before would have the cache copied and the game started, to end in "not_loaded", which does not say what to
/// do. A version that cannot be read is not taken for an old one.
fn before_virage(version: &str) -> bool {
    let (major, minor, patch, ..) = engine::version_key(version);
    // (a Native of 3.0.0's time was noted by a date: `native::too_old`)
    version.trim_start_matches('v').starts_with(|c: char| c.is_ascii_digit()) && (major >= 2000 || (major, minor, patch) < (3, 1, 0))
}

/// Runs VIrage once, from the package to the checked results. Blocking.
pub fn run(home: &Home, cfg: &Config, pc: &Pc, engine: &str, console: &str, kind: &str, say: &dyn Fn(Progress)) -> Result<(), String> {
    let request = request(engine, console, kind)?;
    let _one = ONE.try_lock().map_err(|_| "busy")?;
    if engine::busy() {
        return Err("busy".into());
    }
    if !engine::running_game().is_empty() {
        return Err("running".into());
    }
    // (A cancel asked of something before this run is not for it.)
    let _ = engine::cancelled();
    // Before anything is fetched, copied or noted.
    if version_of(home, cfg, request.engine).is_some_and(|v| before_virage(&v)) {
        return Err("virage:old_engine".into());
    }
    let tell = |stage: &'static str, done: u64, total: u64| say(Progress { state: "preparing", stage, engine: request.engine, done, total, ..Progress::default() });
    tell("virage_package", 0, 0);
    let package = ensure(home, &|done, total| tell("virage_package", done, total))?;
    if engine::cancelled() {
        return Err("cancelled".into());
    }
    first_cache(home, request.engine, &|done, total| tell("virage_cache", done, total))?;
    // Cancel after the copy and before the game: no session is made for it.
    if engine::cancelled() {
        return Err("cancelled".into());
    }
    recorded(home, &request, kind, version_of(home, cfg, request.engine).unwrap_or_default(), &package, |dir| {
        let end = virage_run::run(home, cfg, pc, &request, &package.module, MODULE_SHA256, dir, say);
        tell("virage_checking", 0, 0);
        end
    })
}

/// A new session folder around `play`, which runs the game into it, and what its end and documents prove.
fn recorded(home: &Home, request: &Request, kind: &str, version: String, judge: &dyn Judge, play: impl FnOnce(&Path) -> Result<Finished, String>) -> Result<(), String> {
    let created = home::now();
    let stamp = iso(created).replace(['-', ':'], "");
    let (id, dir) = claim(&sessions(home), &format!("{stamp}-{}-{}-{kind}", request.engine, request.console))?;
    let mut s = Session {
        id,
        created,
        engine: request.engine.into(),
        console: request.console.into(),
        kind: kind.into(),
        route: request.route.into(),
        preset: request.preset.into(),
        passes: judge.expected(request.route).map_or(0, |e| e.names.len() as u32),
        version,
        ..Session::default()
    };
    save(&dir, &s)?;
    *CURRENT.lock().unwrap_or_else(|e| e.into_inner()) = Some(dir.clone());
    let end = play(&dir);
    s.ended = true;
    match end {
        Err(e) => s.error = e,
        Ok(f) => {
            s.error = ended_why(&dir, &f);
            if !f.version.is_empty() {
                s.version = f.version;
            }
            s.exe_sha256 = f.exe_sha256;
            s.log = f.log.file_name().and_then(|n| n.to_str()).unwrap_or_default().into();
            s.exit_code = f.exit_code.filter(|_| !f.cancelled);
        }
    }
    s.check = Some(check(&dir, &s, judge));
    let kept = save(&dir, &s);
    *CURRENT.lock().unwrap_or_else(|e| e.into_inner()) = None;
    kept?;
    if s.error.is_empty() { Ok(()) } else { Err(s.error) }
}

/// Why the run failed, "" when the game ended with 0 and the module was there.
fn ended_why(dir: &Path, f: &Finished) -> String {
    let Some(code) = f.exit_code.filter(|_| !f.cancelled) else { return "cancelled".into() };
    let state = json(&dir.join("bench-state.json")).unwrap_or_default();
    if let Some(e) = state["error"].as_str().filter(|e| !e.is_empty()) {
        return match e {
            e if e.starts_with("virage:") => e.into(),
            "other_module" => "virage:other_module".into(),
            e => format!("virage:refused:{}", e.chars().take(200).collect::<String>()),
        };
    }
    if state["module_sha256"].as_str().is_some_and(|h| h != MODULE_SHA256) {
        return "virage:hash".into();
    }
    if !dir.join("virage-loaded.txt").is_file() || state["loaded"] == Value::Bool(false) {
        return "virage:not_loaded".into();
    }
    match code {
        0 => String::new(),
        21 => "virage:run_invalid".into(),
        22 => "virage:setup_failed".into(),
        // Windows' own exception codes are read in hexadecimal.
        c if c > 0xFFFF => format!("virage:crash:0x{c:08X}"),
        c => format!("virage:crash:{c}"),
    }
}

fn json(file: &Path) -> Option<Value> {
    let bytes = std::fs::read(file).ok()?;
    // A run document is some hundreds of KiB; nothing of this size is one.
    (bytes.len() <= 32 << 20).then(|| serde_json::from_slice(&bytes).ok())?
}

/// A settings object's values as text: `port.json` has numbers and booleans, a run document has them as text.
fn texts(settings: &Value) -> BTreeMap<String, String> {
    settings.as_object().into_iter().flatten().map(|(k, v)| (k.clone(), v.as_str().map_or_else(|| v.to_string(), str::to_string))).collect()
}

/// What the whole session collects: its reasons without repeats, and the sizes anything has shown.
#[derive(Default)]
struct Seen {
    reasons: Vec<String>,
    render: bool,
    output: bool,
    fg_on: bool,
}

impl Seen {
    fn why(&mut self, code: &str, pass: u32, detail: &str) {
        let reason = if detail.is_empty() { format!("{code}:{pass}") } else { format!("{code}:{pass}:{detail}") };
        if !self.reasons.contains(&reason) {
            self.reasons.push(reason);
        }
    }
    fn size(&mut self, key: &str, pass: u32, console: &str, seen: Option<(u64, u64)>) {
        let Some((w, h)) = seen else { return };
        let (render, output) = sizes(console);
        let want = if key == "render" { self.render = true; render } else { self.output = true; output };
        if (w, h) != (u64::from(want.0), u64::from(want.1)) {
            self.why(key, pass, &format!("{w}x{h}"));
        }
    }
    /// The effective settings a port published, from `port.json` or as a run document recorded them.
    fn port(&mut self, pass: u32, console: &str, settings: &BTreeMap<String, String>) {
        for key in ["render", "output"] {
            let side = |s: &str| settings.get(&format!("{key}_{s}")).and_then(|v| v.parse::<u64>().ok());
            self.size(key, pass, console, side("width").zip(side("height")));
        }
        let is = |key: &str, word: &str| settings.get(key).is_some_and(|v| v == word);
        if is("frame_generation", "true") {
            self.fg_on = true;
            self.why("fg_on", pass, "");
        }
        if is("motion_blur", "true") {
            self.why("blur_on", pass, "");
        }
        if is("ray_tracing", "false") {
            self.why("rt_off", pass, "");
        }
    }
}

/// What the documents in `dir` prove of the session `s`.
pub fn check(dir: &Path, s: &Session, judge: &dyn Judge) -> Check {
    let mut seen = Seen::default();
    let mut passes = Vec::new();
    let series = dir.join("series");
    if !s.ended {
        seen.why("cut", 0, "");
    }
    let expected = judge.expected(&s.route).unwrap_or_else(|e| {
        seen.why("tool", 0, &e);
        Expected::default()
    });
    let port = json(&dir.join("port.json")).unwrap_or_default();
    seen.port(0, &s.console, &texts(&port["settings"]));
    let total = expected.names.len() as u32;
    let oldest = iso(s.created.saturating_sub(5));
    let (mut hashes, mut last_start, mut here, mut fg_seen) = (BTreeSet::new(), String::new(), 0u32, 0u32);
    let folders: Vec<String> = expected.names.iter().enumerate().map(|(i, name)| if expected.track.is_empty() { String::new() } else { format!("pass_{:02}_{name}", i + 1) }).collect();
    if !expected.track.is_empty() {
        for entry in std::fs::read_dir(&series).into_iter().flatten().flatten() {
            let name = entry.file_name().to_string_lossy().into_owned();
            if name.starts_with("pass_") && !folders.contains(&name) {
                seen.why("extra", 0, &name.chars().take(80).collect::<String>());
            }
        }
    }
    for (i, (name, folder)) in expected.names.iter().zip(&folders).enumerate() {
        let n = i as u32 + 1;
        let at = if folder.is_empty() { series.clone() } else { series.join(folder) };
        let mut pass = Pass { number: n, name: name.clone(), dir: folder.clone(), report: at.join("report.html").is_file(), ..Pass::default() };
        // One measured run each: any other `run_NN.json` is not of this session's run.
        let extra = std::fs::read_dir(&at).into_iter().flatten().flatten().any(|e| {
            let f = e.file_name().to_string_lossy().into_owned();
            f != "run_01.json" && f.starts_with("run_") && f.ends_with(".json")
        });
        if extra {
            seen.why("extra", n, "");
        }
        let Some(doc) = json(&at.join("run_01.json")) else {
            seen.why(if at.join("run_01.json").exists() { "unreadable" } else { "missing" }, n, "");
            passes.push(pass);
            continue;
        };
        let started = doc["run"]["started_utc"].as_str().unwrap_or_default().to_string();
        if started.get(..19).is_none_or(|t| t < &oldest[..19]) {
            seen.why("old", n, "");
            passes.push(pass);
            continue;
        }
        here += 1;
        if let Err(e) = judge.verify(&at) {
            seen.why("verify", n, &e);
        } else {
            pass.verified = true;
        }
        if doc["valid"] != Value::Bool(true) {
            seen.why("invalid", n, doc["invalid_reason"].as_str().unwrap_or_default());
        }
        if doc["route"]["name"].as_str() != Some(name) || started < last_start {
            seen.why("order", n, "");
        }
        last_start = started;
        if expected.track.is_empty() {
            if doc["route"]["sha256"].as_str() != Some(&expected.route_sha256) {
                seen.why("route", n, "");
            }
        } else {
            let note = doc["notes"].as_array().into_iter().flatten().filter_map(Value::as_str).find(|t| t.contains("track_sha256 "));
            if !note.is_some_and(|t| t.contains(&format!("(track_sha256 {})", expected.track))) {
                seen.why("track", n, "");
            } else if !note.is_some_and(|t| t.starts_with(&format!("pass {n}/{total} of track "))) {
                seen.why("order", n, "");
            }
        }
        if let Some(hash) = doc["integrity"]["report_sha256"].as_str() {
            if !hashes.insert(hash.to_string()) {
                seen.why("duplicate", n, "");
            }
        }
        seen.port(n, &s.console, &texts(&doc["port_settings"]["settings"]));
        // What the title itself had applied, where VIrage could read it.
        let applied = &doc["settings"]["start"]["applied"];
        for key in ["render", "output"] {
            seen.size(key, n, &s.console, applied[key][0].as_u64().zip(applied[key][1].as_u64()));
        }
        let fg = &doc["frame_generation"];
        match (fg["status"].as_str(), fg["fg_detected"].as_bool()) {
            (Some("ok"), Some(false)) => fg_seen += 1,
            (Some("ok"), Some(true)) => {
                seen.fg_on = true;
                seen.why("fg_on", n, "");
            }
            _ => {}
        }
        // A document the verifier rejects is no result: none of its figures is shown.
        if pass.verified {
            pass.avg_fps = doc["avg_fps"].as_f64();
            pass.low1_fps = doc["low_1pct_avg_fps"].as_f64();
            pass.p99_ms = doc["p99_ms"].as_f64();
            pass.stutters = doc["stutter_frames"].as_u64();
            pass.over_50 = doc["hitches_50ms"].as_u64();
            // (whole: a seal with its reasons runs past 200)
            pass.seal = doc["settings"]["seal"].as_str().unwrap_or_default().chars().take(600).collect();
        }
        passes.push(pass);
    }
    let completed = s.ended && s.exit_code == Some(0) && total > 0 && here == total;
    if completed {
        if !seen.render {
            seen.why("render_unverified", 0, "");
        }
        if !seen.output {
            seen.why("output_unverified", 0, "");
        }
    }
    let fg = if seen.fg_on { "on" } else if total > 0 && fg_seen == total { "off" } else { "unverified" };
    let validated = completed && seen.reasons.is_empty() && passes.iter().all(|p| p.verified);
    Check { completed, validated, reasons: seen.reasons, fg: fg.into(), passes }
}

// ---- what the window shows ----

#[derive(Serialize)]
pub struct View {
    #[serde(flatten)]
    pub session: Session,
    /// "running", "cut" or "ended".
    pub state: &'static str,
    /// The effective settings the engine published in `port.json`, and the names it could not check.
    pub port: BTreeMap<String, String>,
    pub unverified: String,
    /// The pass in flight (folders that are there) while it runs.
    pub pass: u32,
}

fn view(dir: &Path, session: Session, state: &'static str) -> View {
    let port = json(&dir.join("port.json")).unwrap_or_default();
    let pass = std::fs::read_dir(dir.join("series")).into_iter().flatten().flatten().filter(|e| e.file_name().to_string_lossy().starts_with("pass_")).count() as u32;
    View { state, port: texts(&port["settings"]), unverified: port["info"]["unverified"].as_str().unwrap_or_default().into(), pass, session }
}

/// Whether the engine noted in `dir` that it was given the module of another version of VIrage, which is not this one's to judge. (Without its
/// note nothing was flown.)
fn of_another_version(dir: &Path) -> bool {
    json(&dir.join("bench-state.json")).is_some_and(|state| state["module_sha256"].as_str().is_some_and(|h| h != MODULE_SHA256))
}

/// Newest first. A cut session is checked once, here, when its package is there.
pub fn list(home: &Home) -> Vec<View> {
    let now = current();
    let mut out: Vec<View> = std::fs::read_dir(sessions(home))
        .into_iter()
        .flatten()
        .flatten()
        .filter_map(|e| {
            let dir = e.path();
            let mut s = load(&dir)?;
            if now.as_ref() == Some(&dir) {
                return Some(view(&dir, s, "running"));
            }
            if !s.ended && s.check.is_none() && !of_another_version(&dir) {
                let package = package_at(&package_dir(home));
                if update::sha256_file(&package.module).is_ok_and(|h| h == MODULE_SHA256) {
                    s.check = Some(check(&dir, &s, &package));
                    // (Not while a game is open: it may be this one's, of another window.)
                    if engine::running_game().is_empty() {
                        let _ = save(&dir, &s);
                    }
                }
            }
            let state = if s.ended { "ended" } else { "cut" };
            Some(view(&dir, s, state))
        })
        .collect();
    out.sort_by(|a, b| (b.session.created, &b.session.id).cmp(&(a.session.created, &a.session.id)));
    out
}

/// The run of this window, while there is one.
pub fn running(home: &Home) -> Option<View> {
    let dir = current().filter(|d| d.parent() == Some(&sessions(home)))?;
    Some(view(&dir, load(&dir)?, "running"))
}

/// The HTML report VIrage wrote of one pass.
pub fn report(home: &Home, id: &str, pass: u32) -> Result<PathBuf, String> {
    let dir = session_dir(home, id)?;
    let check = load(&dir).and_then(|s| s.check).ok_or("no_session")?;
    let at = check.passes.iter().find(|p| p.number == pass && one_folder(&p.dir)).map(|p| p.dir.clone()).ok_or("virage:no_results")?;
    let file = dir.join("series").join(at).join("report.html");
    if file.is_file() { Ok(file) } else { Err("virage:no_results".into()) }
}

// ---- the export ----

#[derive(Serialize, Debug)]
pub struct Exported {
    pub folder: String,
    /// Relative to the folder, with `/`.
    pub files: Vec<String>,
    /// The run did not complete: said before the player sends it.
    pub incomplete: bool,
}

/// Every `*.json` under `at`, no link followed.
fn documents(at: &Path, under: &str, out: &mut Vec<String>) -> Result<(), String> {
    for entry in std::fs::read_dir(at).map_err(|e| e.to_string())? {
        let entry = entry.map_err(|e| e.to_string())?;
        let kind = entry.file_type().map_err(|e| e.to_string())?;
        let name = entry.file_name().into_string().map_err(|_| "virage:no_results")?;
        if kind.is_dir() {
            documents(&entry.path(), &format!("{under}{name}/"), out)?;
        } else if kind.is_file() && name.to_ascii_lowercase().ends_with(".json") {
            out.push(format!("{under}{name}"));
        }
    }
    Ok(())
}

/// The picture VIrage marks as the one to send with the documents, beside the one of `files` that names it.
fn picture(series: &Path, files: &[String]) -> Option<String> {
    files.iter().filter(|f| f.ends_with("run_01.json")).find_map(|f| {
        let doc = json(&series.join(f))?;
        let first = doc["snapshots"]["items"].as_array()?.iter().find(|i| i["send_first"] == Value::Bool(true))?;
        let name = first["file"].as_str().filter(|n| n.ends_with(".png") && one_folder(n))?;
        let at = format!("{}{name}", f.strip_suffix("run_01.json")?);
        std::fs::symlink_metadata(series.join(&at)).is_ok_and(|m| m.is_file()).then_some(at)
    })
}

/// VIrage's documents of one session and its picture, byte for byte and under their own paths, in a new folder of their own.
pub fn export(home: &Home, id: &str) -> Result<Exported, String> {
    let dir = session_dir(home, id)?;
    if current().as_ref() == Some(&dir) {
        return Err("running".into());
    }
    let series = dir.join("series");
    let mut files = Vec::new();
    if series.is_dir() {
        documents(&series, "", &mut files)?;
    }
    if files.is_empty() {
        return Err("virage:no_results".into());
    }
    files.sort();
    files.extend(picture(&series, &files));
    let (_, to) = claim(&root(home).join("exports"), id)?;
    for file in &files {
        let bytes = std::fs::read(series.join(file)).map_err(|e| e.to_string())?;
        let copy = to.join(file);
        std::fs::create_dir_all(copy.parent().ok_or("no folder")?).map_err(|e| e.to_string())?;
        std::fs::write(&copy, &bytes).map_err(|e| e.to_string())?;
        if std::fs::read(&copy).map_err(|e| e.to_string())? != bytes {
            return Err("virage:copy".into());
        }
    }
    let incomplete = !load(&dir).and_then(|s| s.check).is_some_and(|c| c.completed);
    Ok(Exported { folder: to.display().to_string(), files, incomplete })
}

#[cfg(test)]
mod tests;
