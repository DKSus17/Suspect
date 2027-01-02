// SPDX-License-Identifier: GPL-3.0-or-later
//! The settings file of the engines after 2.0.0-beta: `data\suspect.toml`, one file for the engine, its F10
//! menu and this window. The options, their words and their defaults are the engine's own tables
//! (`suspect_settings_core`), so nothing is listed here twice.
//!
//! While an engine runs with the file it alone writes it (its `.running` marker): this window refuses then.
//! What F10 changed is noticed afterwards by comparing the file with the last one this window knew
//! ([`seen_file`]). Each change made here can be undone once ([`undo`]).

use crate::gpu::Pc;
use crate::home::{self, Home};
use crate::tools::snapshots::Difference;
use serde::{Deserialize, Serialize};
use std::path::{Path, PathBuf};
use std::sync::Mutex;
use suspect_settings_core::lock::{classify_marker, lock_path, LockProbe};
use suspect_settings_core::offered;
use suspect_settings_core::own::{self, OwnDef, OWN};
use suspect_settings_core::pipeline::{self, EffectivePipeline, FeatureStatus, NvidiaArch, RawHardwareProbe, SystemCaps};
use suspect_settings_core::presets::{self, Preset};
use suspect_settings_core::registry::{Backend, BlockKind, Choice, Kind, PresetScope, RawBlockDef, SettingDef, SettingId, Surface, Tab, Tier, When, RAW_BLOCK_REGISTRY, REGISTRY};
use suspect_settings_core::toml::{migrate_in_place, save_atomic, UnifiedDoc, UnifiedValue};

pub mod fit;
pub mod picture;
pub mod share;

const RAW: &str = "raw_block";
/// The key that says which layout the file has: no option, and there in every file ([`save`]).
const LAYOUT: (&str, &str) = ("meta", "schema_version");
pub const OVERRIDES: &str = "overrides";
/// Where the engine's menu keeps what it changes of the title and its tables do not list.
pub const TITLE: &str = "graphics.game";
/// The keys as F10 saves them, one by one: they win over the layout ([`PRESET`]).
pub const KEYS: &str = "controls.bindings";
pub const PRESET: &str = "controls.preset";
const PRESET_MOST: u64 = 1 << 20;
/// The keys of a PC (Space jumps, Shift runs, Ctrl crouches, R reloads; W and S accelerate and brake), for the game's own
/// controls on Default: what a new install has, and what these options go back to. The engine's own defaults are for Classic.
pub const PC_KEYS: [(&str, &str); 2] = [(PRESET, "classic"), ("controls.keyboard_driving", "on")];

pub fn set_pc_keys(doc: &mut UnifiedDoc) {
    for (def, word) in PC_KEYS.iter().filter_map(|(id, word)| Some((find(id)?, word))) {
        let _ = def.set(doc, word);
    }
}

pub fn path(home: &Home) -> PathBuf {
    home.data().join(crate::dialect::TOML)
}
/// The settings that held five minutes of play, which the engine keeps beside its file (`suspect-hle` `settings/copies.rs`).
pub fn stable_beside(file: &Path) -> PathBuf {
    file.with_file_name("suspect.stable.toml")
}
pub fn stable_path(home: &Home) -> PathBuf {
    stable_beside(&path(home))
}
fn seen_file(home: &Home) -> PathBuf {
    home.launcher().join("settings-seen.toml")
}
fn undo_file(home: &Home) -> PathBuf {
    home.launcher().join("settings-undo.json")
}
/// The keys the player made, from when a layout or the keys of 1.x took their place ([`own_keys_back`]).
fn own_keys_file(home: &Home) -> PathBuf {
    home.launcher().join("own-keys.toml")
}
fn preset_dir(home: &Home) -> PathBuf {
    home.launcher().join("presets")
}

fn held<T>(m: &Mutex<T>) -> std::sync::MutexGuard<'_, T> {
    m.lock().unwrap_or_else(|e| e.into_inner())
}

// ---- the options ----

/// One option of the file, whichever of the engine's three tables it is in, or of [`MORE`].
#[derive(Clone, Copy)]
pub enum Def {
    Main(&'static SettingDef),
    Raw(&'static RawBlockDef),
    Own(&'static OwnDef),
    More(&'static MoreDef),
}

/// An option that the engine reads from the file and that none of its tables lists.
pub struct MoreDef {
    pub section: &'static str,
    pub key: &'static str,
    pub label: &'static str,
    pub about: &'static str,
    pub kind: Kind,
    pub default: &'static str,
}

const fn notice(key: &'static str, label: &'static str, about: &'static str, kind: Kind, default: &'static str) -> MoreDef {
    MoreDef { section: "achievements", key, label, about, kind, default }
}
const fn word(text: &'static str) -> Choice {
    Choice { text, value: 0.0 }
}

/// What the engine shows when an achievement is unlocked (`suspect-hle` `read_achievements_config`).
pub const MORE: &[MoreDef] = &[
    notice("toasts", "Achievement notices", "Auto: on, unless a mod that shows its own is there.", Kind::Enum(&[word("auto"), word("on"), word("off")]), "auto"),
    notice("progress_toasts", "Progress notices", "Also a notice when an achievement moves on, not only when it is unlocked.", Kind::Bool, "off"),
    notice("position", "Notice position", "Where on the screen the notices come out.", Kind::Enum(&[word("top_center"), word("top_right"), word("bottom_center"), word("bottom_right")]), "top_center"),
    notice("sound", "Notice sound", "A short sound with each notice.", Kind::Bool, "on"),
    notice("volume", "Notice volume", "How loud the sound is.", Kind::IntRange { min: 0, max: 100, step: 5, unit: "%" }, "50"),
    notice("hide_secrets", "Hide secret achievements", "Story achievements keep their name to themselves until they are unlocked.", Kind::Bool, "on"),
];

pub fn all() -> impl Iterator<Item = Def> {
    REGISTRY.iter().map(Def::Main).chain(OWN.iter().map(Def::Own)).chain(MORE.iter().map(Def::More)).chain(RAW_BLOCK_REGISTRY.iter().map(Def::Raw))
}

/// Options of the tables that this window does not offer: those of the engine's first performance display,
/// which is not drawn any more (F9's monitor has its own), and the updates, which are the launcher's.
const LEFT_OUT: [&str; 7] = ["ui.perf_overlay", "ui.perf_overlay_style", "ui.panel_corner", "ui.hud_specs", "ui.boot_hint", "updates.check_on_startup", "updates.channel"];

/// The options this window offers: not those above, and not what changes nothing in the engine
/// (`suspect_settings_core::offered`), which a file that has it keeps.
pub fn shown() -> impl Iterator<Item = Def> {
    all().filter(|d| !LEFT_OUT.contains(&d.id().as_str()) && offered::option(d.section(), d.key()))
}

/// The option of an id (`graphics.upscaler`, `suspect.fps_mode`, `raw_block.tree_quality`).
pub fn find(id: &str) -> Option<Def> {
    let (section, key) = id.rsplit_once('.')?;
    at(section, key)
}

fn at(section: &str, key: &str) -> Option<Def> {
    all().find(|d| d.section() == section && d.key() == key)
}

fn on_off(on: bool) -> &'static str {
    if on { "on" } else { "off" }
}

impl Def {
    pub fn section(self) -> &'static str {
        match self {
            Def::Main(d) => d.section,
            Def::Raw(_) => RAW,
            Def::Own(_) => own::SECTION,
            Def::More(d) => d.section,
        }
    }
    pub fn key(self) -> &'static str {
        match self {
            Def::Main(d) => d.key,
            Def::Raw(d) => d.key,
            Def::Own(d) => d.key,
            Def::More(d) => d.key,
        }
    }
    pub fn id(self) -> String {
        format!("{}.{}", self.section(), self.key())
    }
    fn label(self) -> &'static str {
        match self {
            Def::Main(d) => d.label,
            Def::Raw(d) => d.label,
            Def::Own(d) => d.label,
            Def::More(d) => d.label,
        }
    }
    /// The word of an option the file says nothing of; "" for a field of the title's own block: the title's.
    pub fn default(self) -> &'static str {
        match self {
            Def::Main(d) => d.default,
            Def::Raw(_) => "",
            Def::Own(d) => d.default,
            Def::More(d) => d.default,
        }
    }
    fn when(self) -> When {
        match self {
            Def::Main(d) => d.when,
            Def::Raw(d) => d.when,
            Def::Own(d) => d.when,
            Def::More(_) => When::Live,
        }
    }
    /// Whether its words are sets of other options, written with it ([`presets::apply_picture_mode`]).
    fn is_picture_mode(self) -> bool {
        matches!(self, Def::Own(d) if d.key == own::PICTURE_MODE)
    }
    /// Whether a graphics preset sets or resets it.
    fn quality(self) -> bool {
        match self {
            Def::Main(d) => d.preset_scope == PresetScope::Quality,
            Def::Raw(_) => true,
            Def::Own(d) => matches!(d.group, own::Group::Performance | own::Group::RayTracing) || matches!(d.key, own::PICTURE_MODE | "anisotropy" | "neural_rendering_scale"),
            Def::More(_) => false,
        }
    }

    /// What the file holds for `text`, or `None` when the option does not take it.
    pub fn value(self, text: &str) -> Option<UnifiedValue> {
        let text = text.trim();
        match self {
            Def::Own(d) => d.word(text).map(UnifiedValue::from),
            Def::More(d) => match d.kind {
                Kind::Bool => UnifiedValue::from(text).as_bool().map(UnifiedValue::Bool),
                Kind::IntRange { .. } => text.parse::<i64>().ok().filter(|_| d.kind.accepts(text)).map(UnifiedValue::Int),
                Kind::Enum(choices) => choices.iter().find(|c| c.text.eq_ignore_ascii_case(text)).map(|c| UnifiedValue::from(c.text)),
                _ => None,
            },
            Def::Raw(d) if d.kind == BlockKind::Bool => UnifiedValue::from(text).as_bool().map(UnifiedValue::Bool),
            Def::Raw(d) => {
                let number = text.parse::<f64>().ok();
                let same = |c: &&suspect_settings_core::registry::Choice| c.text.eq_ignore_ascii_case(text) || number.is_some() && c.text.parse::<f64>().ok() == number;
                d.choices.iter().find(same).map(|c| UnifiedValue::from(c.text))
            }
            Def::Main(d) if d.kind == Kind::Text => {
                if text.len() > 512 || text.chars().any(char::is_control) {
                    return None;
                }
                if d.id != SettingId::ExtraIds {
                    return Some(UnifiedValue::from(text));
                }
                let ids: Vec<&str> = text.split([',', ' ', ';']).filter(|i| !i.is_empty()).collect();
                let fits = |i: &&str| i.len() <= 32 && i.bytes().all(|b| b.is_ascii_alphanumeric());
                ids.iter().all(fits).then(|| UnifiedValue::Array(ids.iter().map(|i| UnifiedValue::from(*i)).collect()))
            }
            Def::Main(d) => {
                // The engine's own reading of a word, with the names earlier files gave it.
                let mut one = UnifiedDoc::new();
                one.set(d.section, d.key, text);
                migrate_in_place(&mut one);
                match one.get(d.section, d.key) {
                    Some(v) if d.accepts(&v.scalar_text()?) => Some(v.clone()),
                    // The file does not keep a sync interval of 0.
                    None if d.accepts(text) => Some(UnifiedValue::from(d.default)),
                    _ => None,
                }
            }
        }
    }

    /// The option's word for what the file holds.
    pub fn word(self, v: &UnifiedValue) -> Option<String> {
        if let (Def::Main(d), UnifiedValue::Array(items)) = (self, v) {
            let ids: Option<Vec<&str>> = items.iter().map(UnifiedValue::as_str).collect();
            return ids.filter(|_| d.kind == Kind::Text).map(|i| i.join(", "));
        }
        match self.value(&v.scalar_text()?)? {
            UnifiedValue::Bool(on) => Some(on_off(on).into()),
            v => v.scalar_text(),
        }
    }

    /// The word in force: the file's, or the default.
    pub fn read(self, doc: &UnifiedDoc) -> String {
        if let Def::Own(d) = self {
            return d.read(doc).into();
        }
        doc.get(self.section(), self.key()).and_then(|v| self.word(v)).unwrap_or_else(|| self.default().into())
    }

    fn set(self, doc: &mut UnifiedDoc, text: &str) -> Result<(), String> {
        let v = self.value(text).ok_or_else(|| format!("settings_value:{}", self.id()))?;
        if self.is_picture_mode() {
            presets::apply_picture_mode(doc, v.as_str().unwrap_or_default());
            return Ok(());
        }
        // The fields a preset or a picture mode left would win over the option that governs them.
        if let Def::Own(d) = self {
            presets::clear_governed(doc, d.key, v.as_str().unwrap_or_default());
        }
        // As the engine's menu writes its own options: only what is not the default.
        if matches!(self, Def::Own(_)) && v.as_str() == Some(self.default()) {
            doc.remove(self.section(), self.key());
        } else {
            doc.set(self.section(), self.key(), v);
        }
        Ok(())
    }
}

/// The variables that win over an option, as `[overrides]` names them.
fn variables(def: Def) -> Vec<&'static str> {
    use SettingId::*;
    let d = match def {
        Def::Own(d) => return d.env.into_iter().collect(),
        Def::Raw(_) | Def::More(_) => return Vec::new(),
        Def::Main(d) => d,
    };
    let more: &[&'static str] = match d.id {
        RayReconstruction => &["SUSPECT_DLSS_RR"],
        FgBackend => &["SUSPECT_FRAME_GENERATOR", "SUSPECT_XESS_FG"],
        FgMultiplier => &["SUSPECT_XESS_FG"],
        LatencyMode => &["SUSPECT_FRAME_WARP"],
        FrameRate => &["SUSPECT_FRAME_RATE"],
        SyncInterval => &["SUSPECT_SYNC_INTERVAL"],
        Resolution => &["SUSPECT_RESOLUTION"],
        Monitor => &["SUSPECT_MONITOR"],
        Movies => &["SUSPECT_SKIP_INTRO", "SUSPECT_SKIP_BINK"],
        UltimateEdition | ViceCityPack | ExtraIds => &["SUSPECT_OWNED"],
        LowMemory => &["SUSPECT_LOW_MEMORY"],
        PrewarmTier => &["SUSPECT_PREWARM_TIER"],
        ShaderReplace => &["SUSPECT_SHADER_REPLACE"],
        UiHalf => &["SUSPECT_UI_HALF"],
        _ => &[],
    };
    let own = match d.backend {
        Backend::Engine(name) if name.starts_with("SUSPECT_") => Some(name),
        _ => None,
    };
    own.into_iter().chain(more.iter().copied()).collect()
}

/// A variable of `[overrides]`, whatever the case of its name.
pub fn override_of(doc: &UnifiedDoc, name: &str) -> Option<String> {
    doc.section(OVERRIDES).find(|(k, _)| k.trim().eq_ignore_ascii_case(name)).and_then(|(_, v)| v.scalar_text())
}

// ---- the file ----

pub fn parse(text: &str) -> UnifiedDoc {
    let mut doc = UnifiedDoc::parse(text);
    migrate_in_place(&mut doc);
    doc
}

/// The file as the engine reads it; an empty one when it is not there.
pub fn load(path: &Path) -> Result<UnifiedDoc, String> {
    match std::fs::read(path) {
        Ok(bytes) => Ok(parse(&String::from_utf8_lossy(&bytes))),
        Err(e) if e.kind() == std::io::ErrorKind::NotFound => Ok(UnifiedDoc::new()),
        Err(e) => Err(format!("{}: {e}", crate::dialect::TOML)),
    }
}

/// Writes the file whole or leaves the old one. The engine fills in its defaults only from a file that is
/// there, so there is always at least the key that says which layout it has.
pub fn save(path: &Path, doc: &UnifiedDoc) -> Result<(), String> {
    let mut doc = doc.clone();
    if doc.get(LAYOUT.0, LAYOUT.1).is_none() {
        doc.set(LAYOUT.0, LAYOUT.1, UnifiedValue::Int(1));
    }
    std::fs::create_dir_all(path.parent().ok_or("no folder")?).map_err(|e| e.to_string())?;
    save_atomic(path, &doc).map_err(|e| format!("{}: {e}", crate::dialect::TOML))
}

static WRITE: Mutex<()> = Mutex::new(());
static STARTING: Mutex<Vec<PathBuf>> = Mutex::new(Vec::new());

/// Held from before an engine is started with a settings file until it has ended: between the two moments
/// the engine has no marker of its own yet.
pub struct Using(PathBuf);

pub fn using(path: &Path) -> Using {
    held(&STARTING).push(path.to_path_buf());
    Using(path.to_path_buf())
}

impl Drop for Using {
    fn drop(&mut self) {
        let mut all = held(&STARTING);
        if let Some(at) = all.iter().position(|p| *p == self.0) {
            all.swap_remove(at);
        }
    }
}

/// Whether an engine runs with this settings file.
pub fn in_use(path: &Path) -> bool {
    if held(&STARTING).iter().any(|p| p == path) {
        return true;
    }
    match std::fs::read(lock_path(path)) {
        Ok(marker) => matches!(classify_marker(&String::from_utf8_lossy(&marker), engine_lives), LockProbe::Held(_)),
        Err(e) => e.kind() != std::io::ErrorKind::NotFound,
    }
}

/// The engine's own rule (`suspect-hle` `settings/boot.rs`): its program, started when the marker says.
fn engine_lives(pid: u32, started_unix: u64) -> bool {
    const TOLERANCE_S: u64 = 120;
    process(pid).is_some_and(|(image, started)| is_engine(&image) && started.abs_diff(started_unix) <= TOLERANCE_S)
}

/// (Under the name it has from 3.0.0 on or the one before: a version of then stays installed as it is.)
pub fn is_engine(image: &str) -> bool {
    let name = image.rsplit(['\\', '/']).next().unwrap_or("").to_ascii_lowercase();
    (name.starts_with("suspect-classic") || name.starts_with("victory-suspect")) && name.ends_with(".exe") && !name.starts_with("victory-suspect-launcher")
}

/// The program and the start (seconds since 1970) of a process that still runs.
fn process(pid: u32) -> Option<(String, u64)> {
    use windows::core::PWSTR;
    use windows::Win32::Foundation::{CloseHandle, FILETIME};
    use windows::Win32::System::Threading::{GetExitCodeProcess, GetProcessTimes, OpenProcess, QueryFullProcessImageNameW, PROCESS_NAME_WIN32, PROCESS_QUERY_LIMITED_INFORMATION};
    const STILL_ACTIVE: u32 = 259;
    // SAFETY: a handle of ours, closed here; every buffer and its length live through the calls.
    unsafe {
        let handle = OpenProcess(PROCESS_QUERY_LIMITED_INFORMATION, false, pid).ok()?;
        let facts = (|| {
            let mut code = 0;
            GetExitCodeProcess(handle, &mut code).ok().filter(|()| code == STILL_ACTIVE)?;
            let mut name = [0u16; 1024];
            let mut len = name.len() as u32;
            QueryFullProcessImageNameW(handle, PROCESS_NAME_WIN32, PWSTR(name.as_mut_ptr()), &mut len).ok()?;
            let [mut created, mut exited, mut kernel, mut user] = [FILETIME::default(); 4];
            GetProcessTimes(handle, &mut created, &mut exited, &mut kernel, &mut user).ok()?;
            let ticks = u64::from(created.dwHighDateTime) << 32 | u64::from(created.dwLowDateTime);
            Some((String::from_utf16_lossy(&name[..len as usize]), (ticks / 10_000_000).saturating_sub(11_644_473_600)))
        })();
        let _ = CloseHandle(handle);
        facts
    }
}

/// Ends the engine `pid` names, when it is one of `root`'s; for a start the player stopped before its window.
pub fn end_engine(pid: u32, root: &Path) {
    use windows::Win32::Foundation::CloseHandle;
    use windows::Win32::System::Threading::{OpenProcess, TerminateProcess, PROCESS_TERMINATE};
    let ours = process(pid).is_some_and(|(image, _)| is_engine(&image) && Path::new(&image).parent().is_some_and(|p| p.as_os_str().eq_ignore_ascii_case(root.as_os_str())));
    if !ours {
        return;
    }
    // SAFETY: a handle of ours, closed here.
    unsafe {
        if let Ok(handle) = OpenProcess(PROCESS_TERMINATE, false, pid) {
            let _ = TerminateProcess(handle, 1);
            let _ = CloseHandle(handle);
        }
    }
}

/// One key that is not the same in two files.
struct Diff {
    section: String,
    key: String,
    before: Option<UnifiedValue>,
    after: Option<UnifiedValue>,
}

impl Diff {
    /// What the key says in each file. `None`: the same in both, because a default written out is no change.
    fn words(&self) -> Option<(String, String)> {
        let def = at(&self.section, &self.key);
        let say = |v: Option<&UnifiedValue>| match (def, v) {
            (Some(def), v) => v.and_then(|v| def.word(v)).unwrap_or_else(|| def.default().into()),
            (None, v) => v.and_then(UnifiedValue::scalar_text).unwrap_or_default(),
        };
        let words = (say(self.before.as_ref()), say(self.after.as_ref()));
        (words.0 != words.1).then_some(words)
    }
}

/// The sections with options.
pub fn sections() -> Vec<&'static str> {
    let mut all: Vec<&str> = REGISTRY.iter().map(|d| d.section).chain([own::SECTION, RAW, TITLE, KEYS, OVERRIDES]).collect();
    all.sort_unstable();
    all.dedup();
    all
}

/// What differs between two files, in the sections with options.
fn diff(a: &UnifiedDoc, b: &UnifiedDoc) -> Vec<Diff> {
    let mut out = Vec::new();
    for section in sections() {
        let mut keys: Vec<&str> = a.section(section).chain(b.section(section)).map(|(k, _)| k).collect();
        keys.sort_unstable();
        keys.dedup();
        for key in keys {
            let (before, after) = (a.get(section, key), b.get(section, key));
            if before != after && (section, key) != LAYOUT {
                out.push(Diff { section: section.into(), key: key.into(), before: before.cloned(), after: after.cloned() });
            }
        }
    }
    out
}

/// What the options say in `after` and did not in `before`, in their own words.
pub(crate) fn told(before: &UnifiedDoc, after: &UnifiedDoc) -> Vec<Difference> {
    diff(before, after).iter().filter_map(|d| d.words().map(|(now, then)| Difference { key: format!("{}.{}", d.section, d.key), now, then })).collect()
}

fn put(doc: &mut UnifiedDoc, section: &str, key: &str, v: Option<&UnifiedValue>) {
    match v {
        Some(v) => doc.set(section, key, v.clone()),
        None => drop(doc.remove(section, key)),
    }
}

/// What this window last changed, so that it can be taken back.
#[derive(Serialize, Deserialize, Default)]
#[serde(default)]
struct Undo {
    what: String,
    at: u64,
    keys: Vec<(String, String)>,
    before: String,
    after: String,
}

/// The files a change writes, byte for byte as they are now (`None`: not there). One that cannot be read is left alone.
pub(crate) struct Before(Vec<(PathBuf, Option<Vec<u8>>)>);

impl Before {
    pub(crate) fn of(home: &Home) -> Before {
        let one = |path: PathBuf| match std::fs::read(&path) {
            Ok(bytes) => Some((path, Some(bytes))),
            Err(e) => (e.kind() == std::io::ErrorKind::NotFound).then_some((path, None)),
        };
        Before([path(home), undo_file(home), seen_file(home), own_keys_file(home)].into_iter().filter_map(one).collect())
    }

    /// Puts them back. One that could not be written is as it was already.
    fn put_back(&self) -> Result<(), String> {
        let mut done = Ok(());
        for (path, bytes) in self.0.iter().filter(|(path, bytes)| std::fs::read(path).ok() != *bytes) {
            let one = match bytes {
                Some(bytes) => home::write_atomic(path, bytes),
                None => std::fs::remove_file(path).map_err(|e| e.to_string()),
            };
            done = done.and(one);
        }
        done
    }
}

/// Everything as `before` has it, when what goes with a change has failed.
pub(crate) fn back_to(before: &Before) -> Result<(), String> {
    let _one = held(&WRITE);
    before.put_back()
}

/// Changes the file through `f`, keeps what it replaced for [`undo`] and leaves what F10 changed, and this
/// window has not said yet, to be said.
pub fn edit(home: &Home, what: &str, f: impl FnOnce(&mut UnifiedDoc) -> Result<(), String>) -> Result<(), String> {
    let _one = held(&WRITE);
    let path = path(home);
    if in_use(&path) {
        return Err("settings_running".into());
    }
    let before = load(&path)?;
    let mut after = before.clone();
    f(&mut after)?;
    migrate_in_place(&mut after);
    let changed = diff(&before, &after);
    if changed.is_empty() {
        return Ok(());
    }
    let files = Before::of(home);
    keep_unreadable(home, &path);
    let mut seen = load(&seen_file(home)).ok().filter(|_| seen_file(home).is_file()).unwrap_or_else(|| before.clone());
    let (mut old, mut new) = (UnifiedDoc::new(), UnifiedDoc::new());
    for d in &changed {
        put(&mut seen, &d.section, &d.key, d.after.as_ref());
        put(&mut old, &d.section, &d.key, d.before.as_ref());
        put(&mut new, &d.section, &d.key, d.after.as_ref());
    }
    let undo = Undo { what: what.into(), at: home::now(), keys: changed.into_iter().map(|d| (d.section, d.key)).collect(), before: old.to_toml(), after: new.to_toml() };
    let undo = serde_json::to_string_pretty(&undo).map_err(|e| e.to_string())?;
    let written = || {
        // What an undo takes out was put there by the change before it, which kept those of the player.
        if what != "undo" {
            keep_own_keys(home, &before, &after)?;
        }
        save(&path, &after)?;
        home::write_atomic(&undo_file(home), undo.as_bytes())?;
        home::write_atomic(&seen_file(home), seen.to_toml().as_bytes())
    };
    // Without its undo a change that failed halfway could not be taken back.
    written().inspect_err(|_| drop(files.put_back()))
}

/// Puts a whole file in place of the present one, byte for byte, as this window's own doing. There is no undo
/// of it here: who asks keeps a copy first (`tools::snapshots`).
pub fn put_back(home: &Home, bytes: &[u8]) -> Result<(), String> {
    let _one = held(&WRITE);
    let path = path(home);
    if in_use(&path) {
        return Err("settings_running".into());
    }
    home::write_atomic(&path, bytes)?;
    let _ = std::fs::remove_file(undo_file(home));
    home::write_atomic(&seen_file(home), load(&path)?.to_toml().as_bytes())
}

/// When the last stable settings were kept (seconds since 1970), if there are any.
pub fn stable_since(home: &Home) -> Option<u64> {
    crate::agree::kept_since(&stable_path(home))
}

/// Puts the last stable settings in place of the present ones, which are copied first.
pub fn back_to_stable(home: &Home) -> Result<(), String> {
    let stable = std::fs::read(stable_path(home)).ok().filter(|b| !b.trim_ascii().is_empty()).ok_or("no_stable")?;
    if path(home).is_file() {
        crate::tools::snapshots::make(home, "restore", "")?;
    }
    put_back(home, &stable)
}

/// What was changed in the file of one run alone goes into the player's: the options that do not say the same in
/// `after` as in `before`, the file the run was given. The rest of the player's stays as it is now.
pub fn take_changes(home: &Home, before: &UnifiedDoc, after: &UnifiedDoc) -> Result<(), String> {
    let changed: Vec<Diff> = diff(before, after).into_iter().filter(|d| d.words().is_some()).collect();
    // A graphics preset or a picture mode picked there comes whole: what it has in common with the values of that run
    // does not differ, and the player's own of before would stay beside the rest.
    let picked = |section: &str, key: &str| changed.iter().find(|d| d.section == section && d.key == key).and_then(|d| d.after.as_ref()?.as_str());
    let preset = picked("meta", "profile").and_then(|name| presets::active_preset(after, &*presets::BUILTIN_PRESETS).filter(|p| p.name == name));
    let mode = picked(own::SECTION, own::PICTURE_MODE).filter(|m| presets::picture_mode_in(after) == *m);
    edit(home, "change", |doc| {
        if let Some(preset) = preset {
            presets::apply_preset(doc, preset);
        }
        if let Some(mode) = mode {
            picture::apply_from_a_run(doc, mode);
        }
        for d in &changed {
            put(doc, &d.section, &d.key, d.after.as_ref());
        }
        Ok(())
    })
}

/// A copy of the file before a change of many options at once. Without one of the file yet there is none.
fn keep_copy(home: &Home) {
    let _ = crate::tools::snapshots::make(home, "settings", "");
}

/// A file edited by hand with lines that do not read loses them when it is written again: a copy is kept.
fn keep_unreadable(home: &Home, path: &Path) {
    let Ok(text) = std::fs::read_to_string(path) else { return };
    if !UnifiedDoc::parse_with_issues(&text).1.is_empty() {
        let _ = home::write_atomic(&home.launcher().join(format!("suspect.unreadable-{}.toml", home::now())), text.as_bytes());
    }
}

/// Whether a key still says what a change here left in it. The engine writes its defaults out, and its numbers as it
/// holds them, in 32 bits.
fn still_says(section: &str, key: &str, left: Option<&UnifiedValue>, now: Option<&UnifiedValue>) -> bool {
    if let (Some(UnifiedValue::Float(a)), Some(UnifiedValue::Float(b))) = (left, now) {
        return *a as f32 == *b as f32;
    }
    Diff { section: section.into(), key: key.into(), before: left.cloned(), after: now.cloned() }.words().is_none()
}

/// Takes back the last change made here. A key that F10 changed since stays as F10 left it.
pub fn undo(home: &Home) -> Result<(), String> {
    let last: Undo = std::fs::read(undo_file(home)).ok().and_then(|b| serde_json::from_slice(&b).ok()).ok_or("settings_no_undo")?;
    let (before, after) = (parse(&last.before), parse(&last.after));
    edit(home, "undo", |doc| {
        let still: Vec<bool> = last.keys.iter().map(|(s, k)| still_says(s, k, after.get(s, k), doc.get(s, k))).collect();
        // While the layout chosen here is the file's, its keys are those the engine wrote for it: one changed in F10
        // makes the layout the player's own.
        let layout = last.keys.iter().zip(&still).any(|((s, k), still)| *still && format!("{s}.{k}") == PRESET) && layout_of(&after) != "custom";
        if layout {
            forget_keys(doc);
        }
        for ((section, key), still) in last.keys.iter().zip(still) {
            if still || (layout && section == KEYS) {
                put(doc, section, key, before.get(section, key));
            }
        }
        Ok(())
    })?;
    let _ = std::fs::remove_file(undo_file(home));
    Ok(())
}

/// The window has shown what F10 changed.
pub fn seen(home: &Home) -> Result<(), String> {
    let _one = held(&WRITE);
    home::write_atomic(&seen_file(home), load(&path(home))?.to_toml().as_bytes())
}

// ---- what the window asks ----

/// A new word for one option; none: back to the default.
#[derive(Deserialize, Clone, Debug)]
pub struct Change {
    pub id: String,
    pub value: Option<String>,
}

/// What the engine takes from `[controls.bindings]` beside the keys: numbers and switches, which no layout replaces.
const NOT_KEYS: [&str; 15] = [
    "sensitivity", "mouse_sensitivity", "invert_y", "inverty", "wheel_invert", "vehicle_auto_center", "keyboard_driving", "enabled", "shift_sprint_toggle",
    "lmb_melee", "ads_sensitivity", "walk_scale", "flight_mouse", "stick_drag_range", "partial_trigger_level",
];

/// Whether the player never chose keys: the layout is the engine's own, and there are none of theirs, nor any kept.
pub fn keys_untouched(home: &Home, doc: &UnifiedDoc) -> bool {
    layout_of(doc) == "default" && keys_in(doc).is_empty() && !own_keys_file(home).is_file()
}

fn keys_in(doc: &UnifiedDoc) -> Vec<(String, UnifiedValue)> {
    doc.section(KEYS).filter(|(k, _)| !NOT_KEYS.iter().any(|n| k.eq_ignore_ascii_case(n))).map(|(k, v)| (k.to_string(), v.clone())).collect()
}

/// Takes out the keys F10 saved: they win over the layout.
pub fn forget_keys(doc: &mut UnifiedDoc) {
    for (k, _) in keys_in(doc) {
        doc.remove(KEYS, &k);
    }
}

/// The word of the layout the file names.
fn layout_of(doc: &UnifiedDoc) -> String {
    find(PRESET).map(|def| def.read(doc)).unwrap_or_default()
}

/// Whether the keys of the file can be the engine's own: it writes the whole set of these layouts with any change of
/// the controls.
fn has_its_set(doc: &UnifiedDoc) -> bool {
    matches!(layout_of(doc).as_str(), "classic" | "vodka")
}

/// Keeps the player's keys that a change is about to take out or replace. The undo of the change is gone with the next
/// one, and trying a layout is no reason to lose them.
fn keep_own_keys(home: &Home, before: &UnifiedDoc, after: &UnifiedDoc) -> Result<(), String> {
    let keys = keys_in(before);
    if keys.is_empty() || keys == keys_in(after) || (has_its_set(before) && own_keys_file(home).is_file()) {
        return Ok(());
    }
    let mut kept = UnifiedDoc::new();
    for (k, v) in keys {
        kept.set(KEYS, &k, v);
    }
    home::write_atomic(&own_keys_file(home), kept.to_toml().as_bytes())
}

/// Puts the kept keys back when the player goes from another layout to their own. Keys that are there and may be
/// theirs stay.
fn own_keys_back(home: &Home, doc: &mut UnifiedDoc) {
    let kept = load(&own_keys_file(home)).map(|kept| keys_in(&kept)).unwrap_or_default();
    if layout_of(doc) == "custom" || kept.is_empty() || !(has_its_set(doc) || keys_in(doc).is_empty()) {
        return;
    }
    forget_keys(doc);
    for (k, v) in kept {
        doc.set(KEYS, &k, v);
    }
}

pub fn change(home: &Home, changes: &[Change]) -> Result<(), String> {
    change_on(home, changes, 0)
}

/// [`change`] on a PC whose card has `vram_mb`: a graphics preset may go by it.
pub fn change_on(home: &Home, changes: &[Change], vram_mb: u64) -> Result<(), String> {
    if let [Change { id, value: Some(name) }] = changes {
        if id == "meta.profile" && builtin(name).is_some() {
            return apply(home, name, vram_mb);
        }
    }
    edit(home, "change", |doc| change_in(home, doc, changes))
}

/// [`change`] in the options themselves: nothing is written, so a preview shows what a change does.
pub(crate) fn change_in(home: &Home, doc: &mut UnifiedDoc, changes: &[Change]) -> Result<(), String> {
    let mut leaves_preset = false;
    // A picture mode writes other options, and the ray tracing preset and FPS mode take fields out: what the
    // same change says of those goes over them.
    let turn = |c: &&Change| match find(&c.id) {
        Some(def) if def.is_picture_mode() => 0,
        Some(Def::Own(d)) if presets::GOVERNING.contains(&d.key) => 1,
        _ => 2,
    };
    let mut ordered: Vec<&Change> = changes.iter().collect();
    ordered.sort_by_key(turn);
    for c in ordered {
        let def = find(&c.id).ok_or_else(|| format!("settings_unknown:{}", c.id))?;
        leaves_preset |= def.quality();
        if c.id == PRESET && c.value.as_deref() == Some("custom") {
            own_keys_back(home, doc);
        }
        match &c.value {
            Some(text) => def.set(doc, text)?,
            None => drop(doc.remove(def.section(), def.key())),
        }
        if c.id == PRESET && c.value.as_deref() != Some("custom") {
            forget_keys(doc);
        }
    }
    raw_reflections(doc, changes)?;
    if leaves_preset && doc.get("meta", "profile").is_some() {
        doc.set("meta", "profile", "custom");
    }
    Ok(())
}

/// Raw reflections turned on bring what they need, as the engine's menu does: DLSS with Ray Reconstruction and
/// at least the crisp ray tracing, unless the same change says otherwise.
fn raw_reflections(doc: &mut UnifiedDoc, changes: &[Change]) -> Result<(), String> {
    let asked = |id: &str| changes.iter().find(|c| c.id == id).and_then(|c| c.value.as_deref());
    if asked("graphics.rr_raw").is_none_or(|v| UnifiedValue::from(v).as_bool() != Some(true)) {
        return Ok(());
    }
    for (id, word) in [("graphics.upscaler", "dlss"), ("graphics.ray_reconstruction", "on"), ("graphics.rt_ultra", "crisp")] {
        let def = find(id).ok_or("settings_unknown")?;
        if asked(id).is_none() && (id != "graphics.rt_ultra" || def.read(doc) == "off") {
            def.set(doc, word)?;
        }
    }
    Ok(())
}

/// Options back to their default: the ones given, or every one the window lists or an earlier one listed, with what F10
/// or a code changed of the title ([`TITLE`]). The keys go back to those of a new install ([`PC_KEYS`]).
pub fn reset(home: &Home, ids: &[String], every: bool) -> Result<(), String> {
    let mut defs = Vec::new();
    for id in ids {
        defs.push(find(id).ok_or_else(|| format!("settings_unknown:{id}"))?);
    }
    if every {
        keep_copy(home);
        defs = all().filter(|d| !LEFT_OUT.contains(&d.id().as_str())).collect();
    }
    edit(home, "reset", |doc| {
        for def in &defs {
            doc.remove(def.section(), def.key());
        }
        let of_the_title: Vec<String> = doc.section(TITLE).filter(|_| every).map(|(key, _)| key.to_owned()).collect();
        for key in of_the_title {
            doc.remove(TITLE, &key);
        }
        if defs.iter().any(|d| d.id() == PRESET) {
            forget_keys(doc);
            set_pc_keys(doc);
        }
        Ok(())
    })
}

/// What a variable of `[overrides]` may not be: the start's own (its folders and files) and what puts the
/// engine in its benchmark mode, without its menu and most settings.
pub fn refused_variable(name: &str) -> bool {
    let name = name.to_ascii_uppercase();
    name.starts_with("SUSPECT_BENCH_")
        || ["SUSPECT_INPUT_SCRIPT", "SUSPECT_CACHE_DIR", "SUSPECT_DATA_DIR", "SUSPECT_CONFIG", "SUSPECT_PROGRESS_FILE"].contains(&name.as_str())
}

/// Sets, empties (`Some("")`: the engine runs without the variable) or takes out a variable of `[overrides]`,
/// the file's list for what has no option.
pub fn set_variable(home: &Home, name: &str, value: Option<&str>) -> Result<(), String> {
    let name = name.trim().to_ascii_uppercase();
    let plain = name.bytes().all(|b| b.is_ascii_uppercase() || b.is_ascii_digit() || b == b'_');
    if !plain || !(name.starts_with("SUSPECT_") || name.starts_with("MIMALLOC_")) || refused_variable(&name) {
        return Err(format!("switch_refused:{name}"));
    }
    if value.is_some_and(|v| v.len() > 1024 || v.chars().any(char::is_control)) {
        return Err(format!("settings_value:{name}"));
    }
    edit(home, "variable", |doc| {
        put(doc, OVERRIDES, &name, value.map(UnifiedValue::from).as_ref());
        Ok(())
    })
}

#[derive(Serialize, Debug)]
pub struct Row {
    /// `section.key`: what [`change`] and [`reset`] take.
    pub id: String,
    pub section: &'static str,
    pub key: &'static str,
    /// English, as the engine's table has it.
    pub label: &'static str,
    /// What it does, where the table says it (VIctory Suspect's own options and [`MORE`]).
    pub about: &'static str,
    /// "graphics", "display", "controls", "overlay", "experimental", "before_start", "advanced" (the title's own
    /// fields), "achievements" or, of VIctory Suspect's own, "monitor", "game", "performance", "ray_tracing",
    /// "controller", "picture", "memory".
    pub group: &'static str,
    /// "standard", "experimental" or "raw".
    pub tier: &'static str,
    /// "switch" (off, on), "choice", "number" (from `min` to `max` by `step`) or "text".
    pub kind: &'static str,
    /// The words it takes; of a "number", the ones outside its range.
    pub choices: Vec<String>,
    pub min: Option<i64>,
    pub max: Option<i64>,
    pub step: Option<i64>,
    pub unit: &'static str,
    /// "" for the title's own fields: what the title sets.
    pub default: &'static str,
    pub value: String,
    /// The file says it (`value` is not merely the default).
    pub set: bool,
    /// What the file holds when the option does not take it: the default is used.
    pub refused: Option<String>,
    /// "live" (at once), "frame_reset" (a short black screen) or "restart" (the next start).
    pub when: &'static str,
    /// Only this window has it: it is decided before the engine's menu exists.
    pub launcher_only: bool,
    /// The variable of `[overrides]` that wins over it.
    pub overridden_by: Option<String>,
    /// Why it does nothing on this card ([`fit::on_card`]).
    pub no_use: &'static str,
    /// The engine may leave it off for want of the card's memory ([`fit::short_of_memory`]).
    pub short_of_memory: bool,
    /// The option, and its word, that keeps it from doing anything now ([`fit::idle`]).
    pub idle: Option<(String, String)>,
    /// The variable that takes the option's own words for one start: what a benchmark compares it with.
    pub variable: Option<&'static str>,
}

fn row(def: Def, doc: &UnifiedDoc, pc: &Pc) -> Row {
    let texts = |c: &[suspect_settings_core::registry::Choice]| c.iter().map(|c| c.text.to_string()).collect::<Vec<_>>();
    let switch = || ("switch", vec!["off".to_string(), "on".to_string()]);
    let kind = match def {
        Def::Main(d) => d.kind,
        Def::Own(d) => d.kind,
        Def::More(d) => d.kind,
        Def::Raw(d) if d.kind == BlockKind::Bool => Kind::Bool,
        Def::Raw(d) => Kind::Enum(d.choices),
    };
    let (mut min, mut max, mut step, mut unit) = (None, None, None, "");
    let (kind, mut choices) = match kind {
        Kind::Bool => switch(),
        Kind::Enum(c) => ("choice", texts(c)),
        Kind::FloatStep { values } => ("choice", values.iter().map(f64::to_string).collect()),
        Kind::Text => ("text", Vec::new()),
        Kind::IntRange { min: a, max: b, step: s, unit: u } => {
            (min, max, step, unit) = (Some(a), Some(b), Some(s), u);
            // A first-person view of 0 degrees is the title's own.
            let outside = def.default().parse::<i64>().ok().filter(|n| !(a..=b).contains(n));
            ("number", outside.map(|n| n.to_string()).into_iter().collect())
        }
    };
    let group = match def {
        Def::Raw(_) => "advanced",
        Def::More(_) => "achievements",
        Def::Main(d) => match d.tab {
            Tab::Graphics => "graphics",
            Tab::DisplayHdr => "display",
            Tab::Controls => "controls",
            Tab::OverlayHud => "overlay",
            Tab::Experimental => "experimental",
            Tab::PreLaunch => "before_start",
        },
        Def::Own(d) => match d.group {
            own::Group::Monitor => "monitor",
            own::Group::Game => "game",
            own::Group::Performance => "performance",
            own::Group::RayTracing => "ray_tracing",
            own::Group::Controller => "controller",
            own::Group::Picture => "picture",
            own::Group::Memory => "memory",
        },
    };
    let held = doc.get(def.section(), def.key());
    let word = held.and_then(|v| def.word(v));
    // A picture mode counts only while every option of its set still has its word.
    let word = if def.is_picture_mode() { word.map(|_| def.read(doc)).filter(|w| w != def.default()) } else { word };
    let refused = held.filter(|v| def.word(v).is_none());
    // A word that is not offered stays a choice while the file has it.
    choices.retain(|w| offered::word(def.section(), def.key(), w) || word.as_ref() == Some(w));
    Row {
        id: def.id(),
        section: def.section(),
        key: def.key(),
        label: def.label(),
        about: match def {
            Def::Own(d) => d.about,
            Def::More(d) => d.about,
            _ => "",
        },
        group,
        tier: match def {
            Def::Raw(_) => "raw",
            Def::Main(d) if d.tier == Tier::Experimental => "experimental",
            _ => "standard",
        },
        kind,
        choices,
        min,
        max,
        step,
        unit,
        default: def.default(),
        refused: refused.map(|v| v.scalar_text().unwrap_or_else(|| "?".into())),
        set: word.is_some(),
        value: word.unwrap_or_else(|| def.default().into()),
        when: match def.when() {
            When::Live => "live",
            When::FrameReset => "frame_reset",
            When::Restart => "restart",
        },
        launcher_only: matches!(def, Def::Main(d) if d.surface == Surface::LauncherOnly),
        overridden_by: variables(def).into_iter().find(|v| override_of(doc, v).is_some()).map(str::to_string),
        no_use: fit::on_card(&def.id(), pc),
        short_of_memory: fit::short_of_memory(&def.id(), pc, doc),
        idle: fit::idle(&def.id(), doc),
        variable: if let Def::Own(d) = def { d.env.filter(|e| e.starts_with("SUSPECT_")) } else { None },
    }
}

/// Every option the window offers, as `doc` has it.
pub fn rows(doc: &UnifiedDoc, pc: &Pc) -> Vec<Row> {
    shown().map(|d| row(d, doc, pc)).collect()
}

/// A change F10 (or the player, by hand) made to the file.
#[derive(Serialize, Debug, PartialEq)]
pub struct Outside {
    pub id: String,
    pub label: String,
    pub before: String,
    pub after: String,
}

fn outside(home: &Home, doc: &UnifiedDoc) -> Vec<Outside> {
    if !seen_file(home).is_file() {
        return Vec::new();
    }
    let Ok(known) = load(&seen_file(home)) else { return Vec::new() };
    let mut out = Vec::new();
    for d in diff(&known, doc) {
        if let Some((before, after)) = d.words() {
            out.push(Outside { id: format!("{}.{}", d.section, d.key), label: at(&d.section, &d.key).map_or(d.key, |d| d.label().into()), before, after });
        }
    }
    out
}

#[derive(Serialize, Debug, Clone, PartialEq)]
pub struct PresetRow {
    pub name: String,
    /// "builtin" (the engine's) or "own" (one the player brought or saved).
    pub kind: &'static str,
    /// How many options it sets.
    pub options: usize,
    /// It turns something on that the engine may leave off for want of the card's memory ([`fit::short_of_memory`]).
    pub short_of_memory: bool,
}

#[derive(Serialize, Debug)]
pub struct Feature {
    pub key: &'static str,
    pub asked: String,
    pub gives: String,
    /// "on", "off", "adjusted", "blocked" or "override".
    pub state: &'static str,
    /// Why it is adjusted or blocked, in the engine's English words, or the variable that wins.
    pub why: String,
}

/// Everything the settings pages show.
#[derive(Serialize, Debug)]
pub struct View {
    pub path: String,
    /// An engine runs with the file: it is shown, and not written.
    pub running: bool,
    pub rows: Vec<Row>,
    /// `[overrides]`: variables that win over the options.
    pub variables: Vec<(String, String)>,
    /// The preset the options are, or "custom".
    pub preset: String,
    pub presets: Vec<PresetRow>,
    /// What F10 changed since the window last showed it ([`seen`]).
    pub outside: Vec<Outside>,
    /// What [`undo`] would take back: the kind of change and its options.
    pub undo: Option<(String, Vec<String>)>,
    /// What the upscaling, frame generation and latency choices really give on this card.
    pub pipeline: Vec<Feature>,
    /// What was brought over from the settings of earlier engines, the first time.
    pub brought: Option<crate::carry::Report>,
    /// The keys of 1.x, if their file is there.
    pub old_keys: Option<crate::old_keys::State>,
    /// The screens `display.monitor` can name.
    pub monitors: Vec<fit::Monitor>,
    /// What each picture mode does with the output's size.
    pub picture_sizes: Vec<picture::ModeSize>,
}

pub fn view(home: &Home, doc: &UnifiedDoc, pipeline: &EffectivePipeline, pc: &Pc) -> View {
    let undo: Option<Undo> = std::fs::read(undo_file(home)).ok().and_then(|b| serde_json::from_slice(&b).ok());
    let active = presets::detect_active_preset(doc, &*presets::BUILTIN_PRESETS);
    View {
        path: path(home).display().to_string(),
        running: in_use(&path(home)),
        rows: rows(doc, pc),
        variables: doc.section(OVERRIDES).map(|(k, v)| (k.to_string(), v.scalar_text().unwrap_or_default())).collect(),
        preset: if active == "Custom" { "custom".into() } else { active.into() },
        presets: list_presets(home, pc, doc),
        outside: outside(home, doc),
        undo: undo.map(|u| (u.what, u.keys.iter().map(|(s, k)| format!("{s}.{k}")).collect())),
        pipeline: features(pipeline),
        brought: crate::carry::report(home),
        old_keys: crate::old_keys::state(home),
        monitors: fit::monitors(),
        picture_sizes: picture::sizes(doc),
    }
}

// ---- presets ----

fn builtin(name: &str) -> Option<&'static Preset> {
    presets::BUILTIN_PRESETS.iter().find(|p| p.name == name)
}

/// VIctory Suspect's own options a preset file carries: those that change what is drawn.
fn portable(def: &'static OwnDef) -> bool {
    def.key != own::PICTURE_MODE && (Def::Own(def).quality() || matches!(def.key, "crowd_density" | "traffic_density" | "dark_edges"))
}

/// A preset as its file holds it: its name, and its options with VIctory Suspect's own among them.
fn read_preset(text: &str) -> Result<(String, Preset, Vec<String>), String> {
    let doc = UnifiedDoc::parse(text);
    let mut ours = UnifiedDoc::new();
    for def in OWN.iter().filter(|d| portable(d)) {
        if let Some(v) = doc.get(own::SECTION, def.key) {
            let word = Def::Own(def).word(v).ok_or_else(|| format!("settings_value:{}.{}", own::SECTION, def.key))?;
            ours.set(own::SECTION, def.key, word.as_str());
        }
    }
    let named = doc.get("meta", "name").and_then(UnifiedValue::as_str).unwrap_or("Imported").to_string();
    let (mut preset, left) = match presets::import_preset(text) {
        Ok(found) => (found.preset, found.stripped_keys),
        Err(presets::PresetError::Empty) if ours.section(own::SECTION).next().is_some() => (Preset::new(named.clone(), UnifiedDoc::new()), Vec::new()),
        Err(presets::PresetError::Empty) => return Err("preset_empty".into()),
        Err(e) => return Err(format!("preset_wrong:{e}")),
    };
    for (key, v) in ours.section(own::SECTION) {
        preset.settings.set(own::SECTION, key, v.clone());
    }
    let left = left.into_iter().filter(|k| !ours.section(own::SECTION).any(|(o, _)| *k == format!("{}.{o}", own::SECTION))).collect();
    Ok((named, preset, left))
}

fn preset_text(path: &Path) -> Result<String, String> {
    let most = std::fs::metadata(path).map_err(|e| e.to_string())?;
    if !most.is_file() || most.len() > PRESET_MOST {
        return Err("preset_wrong:size".into());
    }
    std::fs::read_to_string(path).map_err(|e| e.to_string())
}

fn options_of(p: &Preset) -> usize {
    all().filter(|d| p.settings.get(d.section(), d.key()).is_some()).count()
}

fn saved_presets(home: &Home) -> Vec<(PathBuf, String, Preset)> {
    let mut out: Vec<_> = std::fs::read_dir(preset_dir(home))
        .into_iter()
        .flatten()
        .flatten()
        .map(|e| e.path())
        .filter(|p| p.extension().is_some_and(|e| e == "toml"))
        .filter_map(|p| read_preset(&preset_text(&p).ok()?).ok().map(|(name, preset, _)| (p, name, preset)))
        .collect();
    out.sort_by_cached_key(|(_, name, _)| name.to_lowercase());
    out
}

/// The memory of the PC's card in MB, 0 without one.
pub fn card_memory(pc: &Pc) -> u64 {
    pc.card.as_ref().map_or(0, |card| card.vram_mb)
}

/// Whether raw reflections (Beer RR) may not fit the card SUSPECT NATIVE draws with, for its PS5 Pro profile: as Classic warns of its own.
pub(crate) fn raw_reflections_short(pc: &Pc) -> bool {
    pc.card_for(true).is_some_and(|card| card.arch.rtx() && pipeline::raw_reflections_may_not_fit(fit::budget(card, &UnifiedDoc::new()), None, None, false))
}

fn list_presets(home: &Home, pc: &Pc, doc: &UnifiedDoc) -> Vec<PresetRow> {
    let short = |p: &Preset| {
        // As the options would stay after it.
        let mut after = doc.clone();
        presets::apply_preset(&mut after, p);
        all().any(|d| p.settings.get(d.section(), d.key()) == Some(&UnifiedValue::Bool(true)) && fit::short_of_memory(&d.id(), pc, &after))
    };
    let vram_mb = presets::memory_asked(doc, card_memory(pc));
    let row = |name: String, kind: &'static str, p: &Preset| {
        let p = p.for_card(vram_mb);
        PresetRow { name, kind, options: options_of(p), short_of_memory: short(p) }
    };
    let engines = presets::BUILTIN_PRESETS.iter().map(|p| row(p.name.clone(), "builtin", p));
    engines.chain(saved_presets(home).into_iter().map(|(_, name, p)| row(name, "own", &p))).collect()
}

/// Puts a preset over the options: one of the engine's resets every graphics option it does not set, one of
/// the player's changes only what it names. Best picture is what fits a card of `vram_mb`.
pub fn apply(home: &Home, name: &str, vram_mb: u64) -> Result<(), String> {
    let ours = builtin(name);
    let preset = match ours {
        Some(p) => p.clone(),
        None => saved_presets(home).into_iter().find(|(_, n, _)| n == name).ok_or("preset_none")?.2,
    };
    keep_copy(home);
    edit(home, &format!("preset:{name}"), |doc| {
        let preset = preset.for_card(presets::memory_asked(doc, vram_mb));
        // As [`Def::set`]; the fields the preset itself names come after.
        for key in presets::GOVERNING {
            if let Some(word) = preset.settings.get(own::SECTION, key).and_then(UnifiedValue::as_str) {
                presets::clear_governed(doc, key, word);
            }
        }
        presets::apply_preset(doc, preset);
        if ours.is_some() {
            for def in OWN.iter().filter(|d| Def::Own(d).quality()) {
                doc.remove(own::SECTION, def.key);
            }
        }
        doc.set("meta", "profile", if ours.is_some() { name } else { "custom" });
        Ok(())
    })
}

/// The present options as a preset file, without anything of this PC or the player.
fn preset_of(home: &Home, name: &str) -> Result<String, String> {
    let doc = load(&path(home))?;
    let mut out = UnifiedDoc::parse(&presets::export_preset(&doc, name));
    for def in OWN.iter().filter(|d| portable(d)) {
        if doc.get(own::SECTION, def.key).is_some() {
            out.set(own::SECTION, def.key, def.read(&doc));
        }
    }
    Ok(out.to_toml())
}

/// Writes the present options as the preset file `to`.
pub fn export(home: &Home, name: &str, to: &Path) -> Result<(), String> {
    home::write_atomic(to, preset_of(home, name)?.as_bytes())
}

/// Keeps the present options in the player's list under `name`.
pub fn save_preset(home: &Home, name: &str) -> Result<ImportedPreset, String> {
    take(home, &preset_of(home, name)?)
}

#[derive(Serialize, Debug, PartialEq)]
pub struct ImportedPreset {
    pub name: String,
    pub options: usize,
    /// Keys of the file that a preset may not carry, left out.
    pub left: Vec<String>,
}

/// Takes a preset file into the player's list, under a name of its own; [`apply`] uses it.
pub fn import(home: &Home, from: &Path) -> Result<ImportedPreset, String> {
    take(home, &preset_text(from)?)
}

fn take(home: &Home, text: &str) -> Result<ImportedPreset, String> {
    let (named, preset, left) = read_preset(text)?;
    let plain: String = named.chars().filter(|c| c.is_alphanumeric() || " -_.()".contains(*c)).take(60).collect();
    let plain = plain.trim().trim_matches('.').to_string();
    let plain = if plain.is_empty() { "Imported".to_string() } else { plain };
    let taken: Vec<String> = list_presets(home, &Pc::default(), &UnifiedDoc::new()).into_iter().map(|p| p.name.to_lowercase()).chain(["custom".into()]).collect();
    let name = std::iter::once(plain.clone()).chain((2..).map(|n| format!("{plain} ({n})"))).find(|n| !taken.contains(&n.to_lowercase())).unwrap_or(plain);
    let mut doc = preset.settings.clone();
    doc.set("meta", "name", name.as_str());
    home::write_atomic(&preset_dir(home).join(format!("{name}.toml")), doc.to_toml().as_bytes())?;
    Ok(ImportedPreset { name, options: options_of(&preset), left })
}

/// Forgets a preset of the player's; the settings stay.
pub fn forget_preset(home: &Home, name: &str) -> Result<(), String> {
    let (file, ..) = saved_presets(home).into_iter().find(|(_, n, _)| n == name).ok_or("preset_none")?;
    std::fs::remove_file(file).map_err(|e| e.to_string())
}

// ---- what the choices give on this card ----

fn arch(a: crate::gpu::Arch) -> NvidiaArch {
    use crate::gpu::Arch;
    match a {
        Arch::Blackwell => NvidiaArch::Blackwell50,
        Arch::Ada => NvidiaArch::Ada40,
        Arch::Ampere => NvidiaArch::Ampere30,
        Arch::Turing => NvidiaArch::Turing20,
        Arch::TuringGtx | Arch::Older | Arch::Unknown => NvidiaArch::Older,
    }
}

/// The folder of the openNR build in `root`, where that route is chosen and the build is there: the engine names it to
/// its resolver as the DLSS 5 model's (`opennr_folder` of its `run.rs`).
fn opennr_folder(root: &Path, doc: &UnifiedDoc) -> Option<PathBuf> {
    let chosen = find("suspect.neural_rendering_route").is_some_and(|d| d.read(doc) == "opennr");
    (chosen && crate::nvfiles::open_model(root)).then(|| root.join(crate::nvfiles::OPENNR_FOLDER))
}

/// The last engine whose automatic frame generator is AMD's FSR (2x) where NVIDIA's cannot run.
const LAST_WITH_FSR: (u64, u64, u64) = (2, 3, 0);

/// Whether the automatic frame generator of the engine `version` is its own, MVFG (2x to 6x), where NVIDIA's cannot run.
pub fn own_generator(version: &str) -> bool {
    let (major, minor, patch, ..) = crate::engine::version_key(version);
    // A build of the repository may be numbered below 1.0.
    major == 0 || (major, minor, patch) > LAST_WITH_FSR
}

/// What the engine in `root` would make of the file's choices here, by its own resolver. `unlocker`: a start
/// puts the player's MFG Unlocker beside it.
pub fn effective(root: &Path, doc: &UnifiedDoc, pc: &Pc, unlocker: bool) -> EffectivePipeline {
    let caps = caps(root, doc, pc, unlocker, pc.card.as_ref());
    let mut intent = pipeline::resolve_pipeline_intent(doc, |name| override_of(doc, name));
    let given = pipeline::resolve_pipeline(&intent, &caps);
    let to_own = intent.fg_backend == pipeline::FgBackend::Auto && given.fg_backend == pipeline::FgBackend::Mvfg;
    if !to_own || own_generator(&crate::engine::noted(root).version) {
        return given;
    }
    // The resolver here is the newest engine's: an older one takes FSR there.
    intent.fg_backend = pipeline::FgBackend::Fsr;
    let mut older = pipeline::resolve_pipeline(&intent, &caps);
    older.frame_gen.requested = given.frame_gen.requested;
    older
}

/// What this PC can do with `card`, as the engine's resolver asks for it.
fn caps(root: &Path, doc: &UnifiedDoc, pc: &Pc, unlocker: bool, card: Option<&crate::gpu::Card>) -> SystemCaps {
    let dir = |name: &str| override_of(doc, name).filter(|v| !v.trim().is_empty()).map(|v| root.join(v.trim()));
    let nr = dir("SUSPECT_DLSS_NR_PATH").or_else(|| dir("SUSPECT_DLSS_NR_DIR")).or_else(|| opennr_folder(root, doc));
    let mut dlls = pipeline::probe_install_dlls_with_overrides(root, dir("SUSPECT_STREAMLINE_DIR").as_deref(), dir("SUSPECT_DLSS_PATH").as_deref(), nr.as_deref());
    dlls.has_external_mfg_dll |= unlocker;
    pipeline::normalize_caps(&RawHardwareProbe {
        vendor_id: card.map(|c| c.vendor),
        nvidia_arch: card.filter(|c| c.vendor == crate::gpu::NVIDIA).map(|c| arch(c.arch)),
        vram_mib: card.map_or(0, |c| c.vram_mb as u32),
        hags_registry_value: pc.hags,
        is_windows_11_or_newer: pc.windows.split('.').next().and_then(|b| b.parse::<u32>().ok()).is_some_and(|b| b >= 22_000),
        dlls,
        hdr_capable: None,
        vrr_capable: None,
        refresh_hz: (pc.refresh > 0).then_some(pc.refresh),
    })
}

fn features(p: &EffectivePipeline) -> Vec<Feature> {
    [
        ("upscaler", &p.upscaler),
        ("ray_reconstruction", &p.ray_reconstruction),
        ("frame_generation", &p.frame_gen),
        ("mfg_unlocker", &p.mfg_unlocker),
        ("dlss_nr", &p.dlss5_nr),
        ("latency", &p.latency),
        ("frame_warp", &p.frame_warp),
        ("hdr", &p.hdr),
    ]
    .into_iter()
    .map(|(key, t)| {
        let (state, why) = match &t.status {
            FeatureStatus::Active => ("on", String::new()),
            FeatureStatus::Off => ("off", String::new()),
            FeatureStatus::Adjusted { reason } => ("adjusted", reason.clone()),
            FeatureStatus::Blocked { reason, .. } => ("blocked", reason.clone()),
            FeatureStatus::OverriddenByEnv { env_var } => ("override", env_var.clone()),
        };
        Feature { key, asked: t.requested.clone(), gives: t.effective.clone(), state, why }
    })
    .collect()
}
#[cfg(test)]
mod tests {
    use super::*;
    use crate::gpu::{features, Arch, Card, Pc, NVIDIA};
    use crate::home::scratch::Scratch;

    fn to(id: &str, value: &str) -> Change {
        Change { id: id.into(), value: Some(value.into()) }
    }
    fn now(home: &Home) -> UnifiedDoc {
        load(&path(home)).unwrap()
    }
    fn word(home: &Home, id: &str) -> String {
        find(id).unwrap().read(&now(home))
    }
    fn pc(arch: Arch) -> Pc {
        let card = Card { name: "NVIDIA GeForce".into(), vendor: NVIDIA, arch, vram_mb: 8018, feature_level_12: true, mesh_shaders: true, ray_tracing: 11, ..Card::default() };
        Pc { features: features(Some(&card), Some(true)), card: Some(card), hags: Some(true), ..Pc::default() }
    }
    fn seen_now(home: &Home) -> View {
        let doc = now(home);
        view(home, &doc, &effective(Path::new("nowhere"), &doc, &pc(Arch::Ampere), false), &pc(Arch::Ampere))
    }

    /// Every option of the engine's three tables is listed once, with words the file takes.
    #[test]
    fn every_option_is_listed_and_takes_its_own_words() {
        let doc = UnifiedDoc::new();
        let rows: Vec<Row> = all().map(|d| row(d, &doc, &pc(Arch::Ampere))).collect();
        assert_eq!(rows.len(), REGISTRY.len() + OWN.len() + MORE.len() + RAW_BLOCK_REGISTRY.len());
        assert_eq!(shown().count(), rows.len() - LEFT_OUT.len() - offered::OPTIONS.len(), "each one left out is an option");
        let mut ids: Vec<&str> = rows.iter().map(|r| r.id.as_str()).collect();
        ids.sort_unstable();
        ids.dedup();
        assert_eq!(ids.len(), rows.len(), "an id twice");
        for r in &rows {
            let def = find(&r.id).unwrap();
            assert!(!r.set && r.refused.is_none() && r.value == r.default && !r.label.is_empty(), "{}", r.id);
            assert_eq!(r.kind == "number", r.min.is_some() && r.max.is_some() && r.step.is_some(), "{}", r.id);
            let numbers = r.min.into_iter().chain(r.max).map(|n| n.to_string());
            for text in r.choices.iter().cloned().chain(numbers).chain((!r.default.is_empty()).then(|| r.default.to_string())) {
                let v = def.value(&text).unwrap_or_else(|| panic!("{}: {text}", r.id));
                assert_eq!(def.word(&v).as_deref(), Some(text.as_str()), "{}", r.id);
            }
            // The engine reads every word of its retired blend as the only one left.
            assert!(r.kind == "text" || r.id == "graphics.rr_rt_blend" || def.value("banana").is_none(), "{}", r.id);
        }
        let of = |id: &str| rows.iter().find(|r| r.id == id).unwrap();
        assert_eq!((of("display.hdr_paper_white").min, of("display.hdr_paper_white").unit), (Some(80), "nits"));
        assert_eq!((of("meta.console").group, of("meta.console").launcher_only), ("before_start", true));
        assert_eq!((of("suspect.monitor").group, of("suspect.monitor").when), ("monitor", "live"));
        assert_eq!((of("raw_block.tree_quality").tier, of("raw_block.tree_quality").default), ("raw", ""));
    }

    /// What changes nothing in the engine is not there to be chosen; a file that has it keeps it until everything goes
    /// back to its default.
    #[test]
    fn what_changes_nothing_is_not_offered_and_stays_in_the_file() {
        let s = Scratch::new("settings-offered");
        let home = &s.0;
        std::fs::create_dir_all(home.data()).unwrap();
        std::fs::write(path(home), "[graphics]\nshader_replace = \"on\"\nui_half = \"off\"\nupscaler = \"dittosr\"\n[display]\nwindow_mode = \"fullscreen\"\n").unwrap();
        let has = |v: &View, id: &str, word: &str| v.rows.iter().find(|r| r.id == id).unwrap().choices.iter().any(|w| w == word);
        let v = seen_now(home);
        for (section, key) in offered::OPTIONS {
            assert!(!v.rows.iter().any(|r| r.id == format!("{section}.{key}")), "{section}.{key}");
        }
        assert!(has(&v, "graphics.upscaler", "dittosr") && has(&v, "display.window_mode", "fullscreen"), "the file has them");
        assert!(!has(&v, "meta.profile", "low-end") && !has(&v, "suspect.native_throw_key", "Mouse2") && !has(&v, "suspect.native_vehicle_aim_key", "Ctrl"));
        change(home, &[to("graphics.upscaler", "fsr"), to("display.window_mode", "borderless")]).unwrap();
        let v = seen_now(home);
        assert!(!has(&v, "graphics.upscaler", "dittosr") && !has(&v, "display.window_mode", "fullscreen"));
        assert_eq!((word(home, "graphics.shader_replace"), word(home, "graphics.ui_half")), ("on".into(), "off".into()), "another option written leaves them");
        reset(home, &[], true).unwrap();
        assert!(offered::OPTIONS.iter().all(|(section, key)| now(home).get(section, key).is_none()));
        // A new file does not come to have them.
        change(home, &[to("graphics.vignette", "off")]).unwrap();
        assert!(offered::OPTIONS.iter().all(|(section, key)| now(home).get(section, key).is_none()));
    }

    #[test]
    fn a_change_is_kept_can_go_back_and_be_undone() {
        let s = Scratch::new("settings-change");
        let home = &s.0;
        change(home, &[to("graphics.upscaler", "fsr"), to("suspect.crowd_density", "50%"), to("raw_block.tree_quality", "ultra"), to("display.frame_rate", "90")]).unwrap();
        assert_eq!((word(home, "graphics.upscaler"), word(home, "suspect.crowd_density"), word(home, "raw_block.tree_quality"), word(home, "display.frame_rate")), ("fsr".into(), "50%".into(), "ultra".into(), "90".into()));
        assert_eq!(now(home).get("meta", "schema_version"), Some(&UnifiedValue::Int(1)));
        // One wrong word, and nothing of the change is written.
        assert_eq!(change(home, &[to("graphics.vignette", "off"), to("graphics.upscaler", "banana")]).unwrap_err(), "settings_value:graphics.upscaler");
        assert_eq!(change(home, &[to("graphics.nope", "1")]).unwrap_err(), "settings_unknown:graphics.nope");
        assert_eq!(word(home, "graphics.vignette"), "on");
        // An own option at its default is not in the file, as the engine's menu leaves it.
        change(home, &[to("suspect.crowd_density", "100%")]).unwrap();
        assert_eq!(now(home).get("suspect", "crowd_density"), None);
        undo(home).unwrap();
        assert_eq!(word(home, "suspect.crowd_density"), "50%");
        assert_eq!(undo(home).unwrap_err(), "settings_no_undo", "one step back");
        reset(home, &["graphics.upscaler".into(), "display.frame_rate".into()], false).unwrap();
        assert_eq!((word(home, "graphics.upscaler"), word(home, "raw_block.tree_quality")), ("dlss".into(), "ultra".into()));
        reset(home, &[], true).unwrap();
        for d in all() {
            let pc = PC_KEYS.iter().find(|(id, _)| *id == d.id()).map(|(_, word)| *word);
            assert_eq!(now(home).get(d.section(), d.key()).and_then(|v| d.word(v)).as_deref(), pc, "{}", d.id());
        }
        undo(home).unwrap();
        assert_eq!((word(home, "raw_block.tree_quality"), word(home, "suspect.crowd_density")), ("ultra".into(), "50%".into()));
    }

    /// What F10 and a code change of the title has no row in the window: only "everything" takes it out, and its undo
    /// brings it back.
    #[test]
    fn everything_back_is_of_the_options_of_the_title_too() {
        let s = Scratch::new("settings-title");
        let home = &s.0;
        std::fs::create_dir_all(home.data()).unwrap();
        std::fs::write(path(home), "[graphics]\nupscaler = \"fsr\"\n[graphics.game]\nhud_scale = \"125%\"\nrr_preset = \"e\"\n").unwrap();
        let title = |home: &Home| now(home).section(TITLE).map(|(key, value)| format!("{key}={}", value.scalar_text().unwrap_or_default())).collect::<Vec<_>>();
        let had = title(home);
        assert_eq!(had.len(), 2);
        reset(home, &["graphics.upscaler".into()], false).unwrap();
        assert_eq!(title(home), had, "one option alone");
        reset(home, &[], true).unwrap();
        assert_eq!(title(home), [""; 0]);
        undo(home).unwrap();
        assert_eq!(title(home), had);
    }

    /// The keys F10 saved win over the layout: choosing one here, or going back to the default, takes them out.
    #[test]
    fn a_layout_takes_out_the_keys_of_f10() {
        let s = Scratch::new("settings-keys");
        let home = &s.0;
        let write = || {
            std::fs::create_dir_all(path(home).parent().unwrap()).unwrap();
            std::fs::write(path(home), "[controls]\npreset = \"custom\"\nbindings_rev = 2\n[controls.bindings]\njump = \"J\"\nY = \"G\"\nstick_drag_range = \"300\"\n").unwrap();
        };
        let left = || now(home).section(KEYS).map(|(k, _)| k.to_string()).collect::<Vec<_>>();
        write();
        change(home, &[to(PRESET, "classic")]).unwrap();
        assert_eq!((word(home, PRESET), left()), ("classic".into(), vec!["stick_drag_range".to_string()]));
        undo(home).unwrap();
        assert_eq!((word(home, PRESET), left().len()), ("custom".into(), 3), "undo brings the keys back");
        change(home, &[to(PRESET, "custom")]).unwrap();
        assert_eq!(left().len(), 3, "the player's own keys are what custom means");
        // The window says the default by taking the option out.
        change(home, &[Change { id: PRESET.into(), value: None }]).unwrap();
        assert_eq!((word(home, PRESET), left().len()), ("default".into(), 1));
        write();
        reset(home, &[PRESET.into()], false).unwrap();
        assert_eq!(left().len(), 1);
        write();
        reset(home, &["controls.keyboard_driving".into()], false).unwrap();
        change(home, &[to("controls.keyboard_driving", "on")]).unwrap();
        assert_eq!(left().len(), 3, "other options leave the keys alone");
        reset(home, &[], true).unwrap();
        assert_eq!(left().len(), 1, "and all of them take the keys along");
        // What stays is what the engine reads there and is no key.
        let engine = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../engine/crates/suspect-hle/src/modules/gameinput/mouse.rs");
        let engine = std::fs::read_to_string(engine).unwrap();
        assert!(NOT_KEYS.iter().all(|n| engine.contains(&format!("\"{n}\""))));
    }

    /// `[controls]` as the engine leaves it: any change of the controls there writes all of it (`mutate_and_save`).
    fn the_game_saves(home: &Home, preset: &str, keys: &[(&str, &str)]) {
        std::fs::create_dir_all(home.data()).unwrap();
        let mut doc = now(home);
        let sens = if let Some(UnifiedValue::Float(v)) = doc.get("controls", "sensitivity") { *v as f32 } else { 1.0 };
        doc.set("controls", "sensitivity", UnifiedValue::Float(f64::from(sens)));
        for key in ["keyboard_driving", "invert_y", "wheel_invert"] {
            let on = doc.get("controls", key).and_then(UnifiedValue::as_bool).unwrap_or(false);
            doc.set("controls", key, UnifiedValue::Bool(on));
        }
        doc.set("controls", "kbm_enabled", UnifiedValue::Bool(true));
        doc.set("controls", "preset", preset);
        doc.set("controls", "bindings_rev", UnifiedValue::Int(2));
        let old: Vec<String> = doc.section(KEYS).map(|(k, _)| k.to_string()).collect();
        for k in &old {
            doc.remove(KEYS, k);
        }
        for (k, v) in keys {
            doc.set(KEYS, k, *v);
        }
        save_atomic(path(home), &doc).unwrap();
    }
    fn keys_now(home: &Home) -> Vec<(String, String)> {
        now(home).section(KEYS).map(|(k, v)| (k.to_string(), v.scalar_text().unwrap())).collect()
    }
    fn named(keys: &[(&str, &str)]) -> Vec<(String, String)> {
        keys.iter().map(|(k, v)| (k.to_string(), v.to_string())).collect()
    }
    const MINE: &[(&str, &str)] = &[("jump", "J"), ("reload", "T")];
    const CLASSIC: &[(&str, &str)] = &[("jump", "R, MOUSE3, B"), ("reload", "CTRL"), ("sprint", "SPACE")];

    /// Trying another layout is no reason to lose the keys made in F10: "your own" is still theirs.
    #[test]
    fn the_players_own_keys_come_back_with_their_layout() {
        let s = Scratch::new("settings-own-keys");
        let home = &s.0;
        let away = |id: &str, word: Option<&str>| Change { id: id.into(), value: word.map(Into::into) };
        for (word, set) in [(Some("classic"), CLASSIC), (Some("vodka"), CLASSIC), (Some("default"), &[]), (None, &[])] {
            for played in [false, true] {
                the_game_saves(home, "custom", MINE);
                change(home, &[away(PRESET, word)]).unwrap();
                assert!(keys_now(home).is_empty());
                if played {
                    the_game_saves(home, word.unwrap_or("default"), set);
                }
                // The one step back is taken by another change.
                change(home, &[to("graphics.vignette", if played { "off" } else { "on" }), to("display.vsync", if played { "on" } else { "off" })]).unwrap();
                change(home, &[to(PRESET, "custom")]).unwrap();
                assert_eq!((word_of(home), keys_now(home)), ("custom".into(), named(MINE)), "{word:?} {played}");
            }
        }
        // Through two layouts, by the button and by all of them at once.
        change(home, &[to(PRESET, "classic")]).unwrap();
        the_game_saves(home, "classic", CLASSIC);
        change(home, &[to(PRESET, "vodka")]).unwrap();
        change(home, &[to(PRESET, "custom")]).unwrap();
        assert_eq!(keys_now(home), named(MINE));
        reset(home, &[PRESET.into()], false).unwrap();
        change(home, &[to(PRESET, "custom")]).unwrap();
        assert_eq!(keys_now(home), named(MINE));
        reset(home, &[], true).unwrap();
        change(home, &[to(PRESET, "custom")]).unwrap();
        assert_eq!(keys_now(home), named(MINE));
        // The last ones made are those that come back, and keys that are there are not replaced.
        the_game_saves(home, "custom", &[("jump", "K")]);
        change(home, &[to(PRESET, "classic")]).unwrap();
        change(home, &[to(PRESET, "custom")]).unwrap();
        assert_eq!(keys_now(home), named(&[("jump", "K")]));
        the_game_saves(home, "default", MINE);
        change(home, &[to(PRESET, "custom")]).unwrap();
        assert_eq!(keys_now(home), named(MINE));
    }
    fn word_of(home: &Home) -> String {
        word(home, PRESET)
    }

    /// The second and the third file of a change cannot be written: the first is as it was.
    #[test]
    fn a_change_that_cannot_be_finished_leaves_every_file_as_it_was() {
        for stuck in ["settings-undo.json", "settings-seen.toml"] {
            let s = Scratch::new(&format!("half-{stuck}"));
            std::fs::create_dir_all(s.0.data()).unwrap();
            let ours = "# mine\n[graphics]\nupscaler = \"fsr\"\n";
            std::fs::write(path(&s.0), ours).unwrap();
            let place = [undo_file(&s.0), seen_file(&s.0)].into_iter().find(|p| p.ends_with(stuck)).unwrap();
            std::fs::create_dir_all(place.join("in the way")).unwrap();
            edit(&s.0, "import", |doc| {
                doc.set("graphics", "upscaler", "xess");
                doc.set("display", "vsync", UnifiedValue::Bool(true));
                Ok(())
            })
            .unwrap_err();
            assert_eq!(std::fs::read_to_string(path(&s.0)).unwrap(), ours, "{stuck}");
            assert!(place.is_dir());
            assert_eq!([undo_file(&s.0), seen_file(&s.0), own_keys_file(&s.0)].iter().filter(|p| p.is_file()).count(), 0, "nothing of it stays");
        }
    }

    /// The engine writes the whole layout with any change of the controls, a sensitivity key among them: that is not the
    /// player changing keys after the change here.
    #[test]
    fn an_undo_brings_the_keys_back_after_the_game_saved_its_controls() {
        let s = Scratch::new("settings-undo-keys");
        let home = &s.0;
        the_game_saves(home, "custom", MINE);
        change(home, &[to(PRESET, "classic")]).unwrap();
        the_game_saves(home, "classic", CLASSIC);
        undo(home).unwrap();
        assert_eq!((word_of(home), keys_now(home)), ("custom".into(), named(MINE)));
        // The button leaves the keys of a PC, with driving, and the engine writes that layout whole.
        reset(home, &[PRESET.into()], false).unwrap();
        assert_eq!((word_of(home), word(home, "controls.keyboard_driving"), keys_now(home)), ("classic".into(), "on".into(), named(&[])));
        the_game_saves(home, "classic", CLASSIC);
        undo(home).unwrap();
        assert_eq!((word_of(home), keys_now(home)), ("custom".into(), named(MINE)));
        // A key changed there afterwards is a choice.
        change(home, &[to(PRESET, "classic")]).unwrap();
        the_game_saves(home, "custom", &[("jump", "K"), ("reload", "CTRL")]);
        undo(home).unwrap();
        assert_eq!((word_of(home), keys_now(home)), ("custom".into(), named(&[("jump", "K"), ("reload", "CTRL")])));
        // Those of 1.x go back with their options, whose number the engine keeps in 32 bits.
        the_game_saves(home, "custom", MINE);
        std::fs::write(home.data().join("bindings.ini"), "A = LAlt\nX = Space\nAimSensitivity = 0.0022\n").unwrap();
        crate::old_keys::bring(home, crate::old_keys::Pad::Classic).unwrap();
        let brought = keys_now(home);
        let brought: Vec<(&str, &str)> = brought.iter().map(|(k, v)| (k.as_str(), v.as_str())).collect();
        the_game_saves(home, "custom", &brought);
        assert!(matches!(now(home).get("controls", "sensitivity"), Some(UnifiedValue::Float(v)) if (v - 1.467).abs() < 1e-6));
        undo(home).unwrap();
        assert_eq!((keys_now(home), now(home).get("controls", "sensitivity").cloned()), (named(MINE), Some(UnifiedValue::Float(1.0))));
    }
    /// The options of the achievements' notices are those the engine reads, with its words and defaults.
    #[test]
    fn the_notice_options_are_the_engines() {
        let source = |path: &str| {
            let file = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../engine/crates").join(path);
            std::fs::read_to_string(&file).unwrap_or_else(|e| panic!("{}: {e}", file.display()))
        };
        let reads = source("suspect-hle/src/settings/unified_config.rs");
        let words = source("suspect-ingame-ui/src/achievements.rs");
        for d in MORE {
            assert!(reads.contains(&format!("\"achievements\", \"{}\"", d.key)), "{}", d.key);
            if let Kind::Enum(choices) = d.kind {
                assert!(choices.iter().all(|c| words.contains(&format!("=> \"{}\"", c.text))), "{}", d.key);
            }
        }
        let defaults = source("suspect-hle/src/achievements.rs");
        for line in ["toasts: ToastsMode::Auto,", "sound: true,", "volume: 50,", "position: ToastPosition::TopCenter,", "hide_secrets: true,", "progress_toasts: false,"] {
            assert!(defaults.contains(line), "{line}");
        }
    }

    /// Picking a picture mode writes its whole set; an option of the set changed after it leaves the mode.
    #[test]
    fn a_picture_mode_writes_its_set() {
        let s = Scratch::new("settings-picture");
        let home = &s.0;
        change(home, &[to("graphics.fg_multiplier", "2x"), to("display.vsync", "on")]).unwrap();
        change(home, &[to("suspect.picture_mode", "native-1440p")]).unwrap();
        assert_eq!((word(home, "suspect.picture_mode"), word(home, "display.resolution"), word(home, "graphics.scaling_mode")), ("native-1440p".into(), "2560x1440".into(), "1/1".into()));
        assert_eq!((word(home, "graphics.upscaler"), word(home, "graphics.fg_multiplier"), word(home, "display.vsync")), ("off".into(), "off".into(), "on".into()));
        change(home, &[to("graphics.upscaler", "dlss")]).unwrap();
        let v = seen_now(home);
        let picture = v.rows.iter().find(|r| r.id == "suspect.picture_mode").unwrap();
        assert_eq!((picture.value.as_str(), picture.set), ("custom", false));
        // The rest of the same change goes over the set, whatever its order.
        change(home, &[to("graphics.upscaler", "fsr"), to("suspect.picture_mode", "series-x")]).unwrap();
        assert_eq!((word(home, "graphics.upscaler"), word(home, "display.resolution")), ("fsr".into(), "match_monitor".into()));
        undo(home).unwrap();
        assert_eq!((word(home, "graphics.upscaler"), word(home, "display.resolution")), ("dlss".into(), "2560x1440".into()), "the whole set goes back");
    }

    /// Ray tracing off and FPS mode win over what a preset or a picture mode wrote before; a field of the same change
    /// or set afterwards wins over them.
    #[test]
    fn an_option_chosen_over_a_preset_takes_its_fields_back() {
        let s = Scratch::new("settings-governed");
        let home = &s.0;
        let there = |home: &Home, section: &str, key: &str| now(home).get(section, key).is_some();
        apply(home, "high_end_pc", 8018).unwrap();
        assert!(there(home, "raw_block", "bvh_quality") && there(home, "graphics", "reflection_quality"));
        change(home, &[to("suspect.ray_tracing", "off"), to("suspect.fps_mode", "on")]).unwrap();
        for field in ["bvh_quality", "rt_directional_shadows", "rt_lod_light_shadows", "rt_dynamic_shadows", "mirror_quality"] {
            assert!(!there(home, "raw_block", field), "{field}");
        }
        assert!(!there(home, "graphics", "reflection_quality") && !there(home, "graphics", "local_shadow_quality"));
        assert!(there(home, "raw_block", "texture_quality"), "the rest of the preset stays");
        assert_eq!((word(home, "meta.profile"), seen_now(home).preset), ("custom".into(), "custom".into()));
        undo(home).unwrap();
        assert_eq!((word(home, "raw_block.bvh_quality"), word(home, "suspect.ray_tracing")), ("ultra+".into(), "full".into()));

        change(home, &[to("suspect.picture_mode", "ps5-pro")]).unwrap();
        change(home, &[to("raw_block.bvh_quality", "high"), to("suspect.ray_tracing", "lite")]).unwrap();
        assert_eq!((word(home, "suspect.ray_tracing"), word(home, "raw_block.bvh_quality")), ("lite".into(), "high".into()), "whatever the order of the change");
        assert!(!there(home, "raw_block", "rt_lod_light_shadows"));
        change(home, &[to("raw_block.rt_dynamic_shadows", "on")]).unwrap();
        change(home, &[to("suspect.ray_tracing", "full")]).unwrap();
        assert_eq!(word(home, "raw_block.rt_dynamic_shadows"), "on", "the game's own takes nothing out");

        // The same from a preset of the player's, which names one of the fields.
        reset(home, &[], true).unwrap();
        change(home, &[to("suspect.ray_tracing", "off"), to("raw_block.rt_dynamic_shadows", "on")]).unwrap();
        save_preset(home, "Mine").unwrap();
        apply(home, "high_end_pc", 8018).unwrap();
        apply(home, "Mine", 8018).unwrap();
        assert_eq!((word(home, "suspect.ray_tracing"), word(home, "raw_block.rt_dynamic_shadows")), ("off".into(), "on".into()));
        assert!(!there(home, "raw_block", "bvh_quality") && there(home, "raw_block", "texture_quality"));
    }

    /// A change of one add-on says nothing of the others: one that is on because its files are there stays on.
    #[test]
    fn one_add_on_changed_leaves_the_others_unsaid() {
        let s = Scratch::new("settings-addons");
        let home = &s.0;
        change(home, &[to("addons.extra_ids", "abc, CODE123456789012345678901")]).unwrap();
        assert_eq!(now(home).get("addons", "ultimate_edition"), None);
        assert_eq!(word(home, "addons.extra_ids"), "abc, CODE123456789012345678901", "whatever length the engine takes");
        assert_eq!(change(home, &[to("addons.extra_ids", "../../x")]).unwrap_err(), "settings_value:addons.extra_ids");
    }

    /// What F10 writes is said once, is not taken back by an undo made here, and is not lost by a change here.
    #[test]
    fn what_f10_changed_is_noticed_and_kept() {
        let s = Scratch::new("settings-f10");
        let home = &s.0;
        change(home, &[to("graphics.upscaler", "fsr"), to("graphics.vignette", "off")]).unwrap();
        assert!(seen_now(home).outside.is_empty(), "our own change");
        // The engine's menu: two options, one of them ours of before.
        let mut doc = now(home);
        doc.set("graphics", "upscaler", "xess");
        doc.set("suspect", "monitor", "compact");
        save_atomic(path(home), &doc).unwrap();
        let said = |home: &Home| seen_now(home).outside.into_iter().map(|o| (o.id, o.before, o.after)).collect::<Vec<_>>();
        let both = vec![("graphics.upscaler".to_string(), "fsr".to_string(), "xess".to_string()), ("suspect.monitor".to_string(), "off".to_string(), "compact".to_string())];
        assert_eq!(said(home), both);
        // An undo leaves what the menu changed after it.
        undo(home).unwrap();
        assert_eq!((word(home, "graphics.vignette"), word(home, "graphics.upscaler")), ("on".into(), "xess".into()));
        change(home, &[to("display.vsync", "on")]).unwrap();
        assert_eq!(said(home), both, "still to be said after a change here");
        seen(home).unwrap();
        assert!(seen_now(home).outside.is_empty() && word(home, "graphics.upscaler") == "xess");
    }

    /// The way back where the game does not start with a change: what the engine kept, with a copy of the present first.
    #[test]
    fn the_stable_settings_of_the_engine_can_be_put_back() {
        let s = Scratch::new("settings-stable");
        let home = &s.0;
        change(home, &[to("graphics.upscaler", "fsr")]).unwrap();
        assert_eq!((stable_since(home), back_to_stable(home).unwrap_err()), (None, "no_stable".into()));
        let kept = "[graphics]\nupscaler = \"xess\"\n";
        std::fs::write(home.data().join("suspect.stable.toml"), kept).unwrap();
        assert!(stable_since(home).is_some_and(|at| home::now().abs_diff(at) < 60));
        back_to_stable(home).unwrap();
        assert_eq!(std::fs::read_to_string(path(home)).unwrap(), kept);
        assert!(seen_now(home).outside.is_empty(), "this window's own doing");
        let copy = crate::tools::snapshots::list(home).remove(0);
        crate::tools::snapshots::restore(home, &copy.id).unwrap();
        assert_eq!(word(home, "graphics.upscaler"), "fsr", "and the same way back");
        let copies = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../engine/crates/suspect-hle/src/settings/copies.rs");
        assert!(std::fs::read_to_string(copies).unwrap().contains("with_file_name(\"suspect.stable.toml\")"), "the engine's name for it");
    }

    #[test]
    fn nothing_is_written_while_an_engine_has_the_file() {
        let s = Scratch::new("settings-lock");
        let home = &s.0;
        change(home, &[to("graphics.upscaler", "fsr")]).unwrap();
        let guard = using(&path(home));
        assert!(in_use(&path(home)) && seen_now(home).running);
        assert_eq!(change(home, &[to("graphics.upscaler", "off")]).unwrap_err(), "settings_running");
        assert_eq!(undo(home).unwrap_err(), "settings_running");
        drop(guard);
        // A marker of a process that is gone, or of another program, holds nothing.
        let marker = |pid: u32, started: u64| std::fs::write(lock_path(&path(home)), format!("pid = {pid}\nstarted_unix = {started}\nimage_hint = x\n")).unwrap();
        marker(std::process::id(), home::now());
        assert!(!in_use(&path(home)), "this test is not an engine");
        // A program under an engine's name, started when the marker says.
        let exe = s.0.root.join("victory-suspect-test.exe");
        std::fs::copy(Path::new(&std::env::var("SystemRoot").unwrap()).join("System32").join("ping.exe"), &exe).unwrap();
        let mut child = std::process::Command::new(&exe).args(["-n", "60", "127.0.0.1"]).stdout(std::process::Stdio::null()).spawn().unwrap();
        marker(child.id(), home::now());
        assert!(in_use(&path(home)));
        marker(child.id(), home::now() - 3600);
        assert!(!in_use(&path(home)), "the number of an earlier process");
        marker(child.id(), home::now());
        end_engine(child.id(), Path::new("C:\\elsewhere"));
        assert!(child.try_wait().unwrap().is_none(), "not one of that folder");
        end_engine(child.id(), &s.0.root);
        child.wait().unwrap();
        assert!(!in_use(&path(home)));
        change(home, &[to("graphics.upscaler", "off")]).unwrap();
    }

    #[test]
    fn an_engine_is_told_from_this_program_by_its_name() {
        for yes in [r"C:\v\victory-suspect.exe", "Victory-Suspect-znver5.exe", r"C:\v\suspect-classic.exe", "Suspect-Classic-ZNVER5.exe"] {
            assert!(is_engine(yes), "{yes}");
        }
        for no in ["VIctory-Suspect-Launcher.exe", r"C:\VIctory-Suspect-Launcher (1).exe", "Suspect-Launcher.exe", r"C:\Suspect-Launcher (1).exe", "game.exe", "victory-suspect.txt", "suspect-classic.txt", "suspect.exe", ""] {
            assert!(!is_engine(no), "{no}");
        }
        // Every name the engine and this program have is told apart the same way.
        assert!(home::ENGINE_NAMES.iter().chain(&home::ENGINE_ZEN5_NAMES).all(|name| is_engine(name)) && !home::LAUNCHER_NAMES.iter().any(|name| is_engine(name)));
        let boot = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../engine/crates/suspect-hle/src/settings/boot.rs");
        let boot = std::fs::read_to_string(&boot).unwrap_or_else(|e| panic!("{}: {e}", boot.display()));
        // The engine tells a start of its own by the same two names (3.0.0 changes the three places together: this
        // one, that one and `mantenimiento/importar_motor.py`).
        assert!(boot.contains("starts_with(\"victory-suspect\")") && boot.contains("starts_with(\"suspect-classic\")") && boot.contains("name.ends_with(\".exe\")"), "the engine's rule does not know both names");
        assert!(boot.contains("const START_TOLERANCE_SECS: u64 = 120;"));
    }

    #[test]
    fn a_value_the_engine_does_not_take_is_said_and_lines_that_do_not_read_are_kept() {
        let s = Scratch::new("settings-wrong");
        let home = &s.0;
        std::fs::create_dir_all(home.data()).unwrap();
        std::fs::write(path(home), "[graphics]\nupscaler = \"banana\"\n= broken\n[suspect]\nmonitor = \"huge\"\n[mine]\nown = 1\n").unwrap();
        let v = seen_now(home);
        let of = |id: &str| v.rows.iter().find(|r| r.id == id).unwrap();
        assert_eq!((of("graphics.upscaler").refused.as_deref(), of("graphics.upscaler").value.as_str(), of("graphics.upscaler").set), (Some("banana"), "dlss", false));
        assert_eq!(of("suspect.monitor").refused.as_deref(), Some("huge"));
        change(home, &[to("graphics.vignette", "off")]).unwrap();
        assert_eq!(now(home).get("mine", "own"), Some(&UnifiedValue::Int(1)), "what this version does not know stays");
        let kept = std::fs::read_dir(home.launcher()).unwrap().flatten().find(|e| e.file_name().to_string_lossy().starts_with("suspect.unreadable-")).unwrap();
        assert!(std::fs::read_to_string(kept.path()).unwrap().contains("= broken"));
    }

    #[test]
    fn a_variable_wins_over_its_option_and_the_starts_own_are_refused() {
        let s = Scratch::new("settings-variables");
        let home = &s.0;
        set_variable(home, "suspect_upscaler", Some("fsr")).unwrap();
        set_variable(home, "SUSPECT_REFLEX", Some("")).unwrap();
        let v = seen_now(home);
        assert_eq!(v.variables, [("SUSPECT_REFLEX".to_string(), String::new()), ("SUSPECT_UPSCALER".to_string(), "fsr".to_string())]);
        let by = |id: &str| v.rows.iter().find(|r| r.id == id).unwrap().overridden_by.clone();
        assert_eq!((by("graphics.upscaler").as_deref(), by("graphics.vignette")), (Some("SUSPECT_UPSCALER"), None));
        for bad in ["SUSPECT_INPUT_SCRIPT", "suspect_bench_scene", "SUSPECT_DATA_DIR", "PATH", "SUSPECT_X=1", ""] {
            assert!(set_variable(home, bad, Some("1")).unwrap_err().starts_with("switch_refused:"), "{bad}");
        }
        set_variable(home, "SUSPECT_UPSCALER", None).unwrap();
        assert_eq!(seen_now(home).variables.len(), 1);
    }

    #[test]
    fn raw_reflections_bring_what_they_need() {
        let s = Scratch::new("settings-rr");
        let home = &s.0;
        change(home, &[to("graphics.upscaler", "fsr")]).unwrap();
        change(home, &[to("graphics.rr_raw", "on")]).unwrap();
        assert_eq!((word(home, "graphics.upscaler"), word(home, "graphics.ray_reconstruction"), word(home, "graphics.rt_ultra")), ("dlss".into(), "on".into(), "crisp".into()));
        undo(home).unwrap();
        assert_eq!((word(home, "graphics.upscaler"), word(home, "graphics.rr_raw")), ("fsr".into(), "off".into()));
        change(home, &[to("graphics.rt_ultra", "max")]).unwrap();
        change(home, &[to("graphics.rr_raw", "on"), to("graphics.ray_reconstruction", "off")]).unwrap();
        assert_eq!((word(home, "graphics.rt_ultra"), word(home, "graphics.ray_reconstruction")), ("max".into(), "off".into()), "said otherwise in the same change");
    }

    /// The presets keep Beer RR on where the engine may leave it off, and say it before one is applied.
    #[test]
    fn a_preset_says_beforehand_what_the_cards_memory_may_not_do() {
        let s = Scratch::new("presets-memory");
        let flagged = |vram_mb: u64, text: &str| {
            let doc = parse(text);
            let mut pc = pc(Arch::Ampere);
            pc.card.as_mut().unwrap().vram_mb = vram_mb;
            let v = view(&s.0, &doc, &effective(Path::new("nowhere"), &doc, &pc, false), &pc);
            let rows: Vec<String> = v.rows.into_iter().filter(|r| r.short_of_memory).map(|r| r.id).collect();
            (v.presets.into_iter().filter(|p| p.short_of_memory).map(|p| p.name).collect::<Vec<_>>(), rows)
        };
        let beer = || vec!["ps5_pro".to_string(), "high_end_pc".into()];
        let option = || vec!["graphics.rr_raw".to_string()];
        assert_eq!(flagged(6018, ""), (beer(), option()));
        let beside = suspect_settings_core::pipeline::RAW_BESIDE_SHARED_ON;
        assert_eq!(flagged(8018, ""), if beside { (vec![], vec![]) } else { (beer(), option()) });
        assert_eq!(flagged(16_303, ""), (vec![], vec![]));
        // What the player set holds for a preset as it would stay after it: the variable and the card's budget do, the
        // limit of the graphics options goes with the preset.
        assert_eq!(flagged(6018, "[overrides]\nSUSPECT_ALIAS_SHARE = \"0\"\n"), (vec![], vec![]));
        let every = || [beer(), vec!["best_picture".into()]].concat();
        assert_eq!(flagged(16_303, "[graphics]\ncard_budget = 5000\n"), (every(), option()));
        assert_eq!(flagged(12_052, "[graphics]\nvram_limit = \"50\"\n"), (vec![], option()));
        for name in ["ps5_pro", "high_end_pc"] {
            assert_eq!(builtin(name).unwrap().settings.get("graphics", "rr_raw"), Some(&UnifiedValue::Bool(true)), "{name} keeps it on");
        }
    }

    #[test]
    fn a_preset_of_the_engine_owns_the_graphics_and_leaves_the_rest() {
        let s = Scratch::new("settings-preset");
        let home = &s.0;
        change(home, &[to("graphics.fg_multiplier", "4x"), to("suspect.fps_mode", "max"), to("controls.kbm_enabled", "off"), to("suspect.monitor", "advanced"), to("raw_block.tree_quality", "low")]).unwrap();
        apply(home, "high_end_pc", 8018).unwrap();
        assert_eq!(seen_now(home).preset, "high_end_pc");
        assert_eq!((word(home, "graphics.fg_multiplier"), word(home, "raw_block.texture_quality"), word(home, "raw_block.tree_quality")), ("2x".into(), "ultra".into(), String::new()));
        assert_eq!((word(home, "suspect.fps_mode"), word(home, "controls.kbm_enabled"), word(home, "suspect.monitor")), ("off".into(), "off".into(), "advanced".into()));
        // A graphics option changed after it leaves the preset; one of the player's own does not.
        change(home, &[to("suspect.monitor", "off")]).unwrap();
        assert_eq!(seen_now(home).preset, "high_end_pc");
        change(home, &[to("graphics.upscaler_mode", "native")]).unwrap();
        assert_eq!((seen_now(home).preset, word(home, "meta.profile")), ("custom".into(), "custom".into()));
        assert_eq!(apply(home, "nope", 8018).unwrap_err(), "preset_none");
        // The option of the table that names the preset is the same thing.
        change(home, &[to("meta.profile", "series_s")]).unwrap();
        assert_eq!((seen_now(home).preset, word(home, "meta.console")), ("series_s".into(), "series-s".into()));
        undo(home).unwrap();
        assert_eq!(word(home, "graphics.upscaler_mode"), "native", "a preset goes back whole");
    }

    /// Best picture is another set with another card, by the preset's button, by the option of the table and by a run's
    /// file, and the variable of the settings file says which one whatever the card.
    #[test]
    fn best_picture_goes_by_the_memory_of_the_card() {
        let s = Scratch::new("settings-best-picture");
        let home = &s.0;
        let of = |vram_mb: u64| builtin("best_picture").unwrap().for_card(vram_mb);
        let in_file = || presets::active_preset(&now(home), &*presets::BUILTIN_PRESETS).cloned();
        for (vram_mb, class) in [(0, 0), (6018, 0), (8018, 0), (10_053, 1), (12_052, 1), (16_303, 2), (24_142, 2)] {
            let want = of([8018, 12_052, 16_303][class]);
            apply(home, "best_picture", vram_mb).unwrap();
            assert_eq!((seen_now(home).preset.as_str(), in_file().as_ref()), ("best_picture", Some(want)), "{vram_mb}");
            change(home, &[to("graphics.upscaler_mode", "native")]).unwrap();
            assert_eq!(seen_now(home).preset, "custom");
            change_on(home, &[to("meta.profile", "best_picture")], vram_mb).unwrap();
            assert_eq!(in_file().as_ref(), Some(want), "{vram_mb}");
        }
        assert!(of(8018) != of(12_052) && of(12_052) != of(16_303));

        // The game's menu put the one for 16 GB in the file of one run: it is that one that comes.
        let before = parse("[controls]\nkbm_enabled = false\n");
        let mut after = before.clone();
        presets::apply_preset(&mut after, of(16_303));
        after.set("meta", "profile", "best_picture");
        apply(home, "series_s", 8018).unwrap();
        take_changes(home, &before, &after).unwrap();
        assert_eq!(in_file().as_ref(), Some(of(16_303)));

        set_variable(home, presets::BEST_PICTURE_GB, Some("12")).unwrap();
        apply(home, "best_picture", 24_142).unwrap();
        assert_eq!(in_file().as_ref(), Some(of(12_052)));
    }

    #[test]
    fn a_preset_file_carries_the_options_and_nothing_of_the_pc() {
        let s = Scratch::new("settings-preset-file");
        let home = &s.0;
        change(home, &[to("graphics.upscaler", "xess"), to("suspect.draw_scale", "60%"), to("suspect.traffic_density", "50%"), to("suspect.pad_a", "B"), to("display.monitor", "DISPLAY2")]).unwrap();
        set_variable(home, "SUSPECT_DLSS_PATH", Some("D:\\mine")).unwrap();
        let file = s.0.root.join("shared.toml");
        export(home, "Mine: fast", &file).unwrap();
        let text = std::fs::read_to_string(&file).unwrap();
        assert!(text.contains("draw_scale = \"60%\"") && !text.contains("pad_a") && !text.contains("mine") && !text.contains("DISPLAY2"), "{text}");
        reset(home, &[], true).unwrap();
        let got = import(home, &file).unwrap();
        assert_eq!((got.name.as_str(), got.options, got.left.is_empty()), ("Mine fast", 4, true), "the upscaler, Ray Reconstruction beside it, and two of ours");
        assert_eq!(import(home, &file).unwrap().name, "Mine fast (2)");
        assert_eq!(word(home, "graphics.upscaler"), "dlss", "taken into the list, not applied");
        apply(home, "Mine fast", 8018).unwrap();
        assert_eq!((word(home, "graphics.upscaler"), word(home, "suspect.draw_scale"), word(home, "suspect.traffic_density")), ("xess".into(), "60%".into(), "50%".into()));
        assert_eq!(seen_now(home).presets.iter().filter(|p| p.kind == "own").count(), 2);
        // The present options, kept under a name of the player's.
        change(home, &[to("graphics.upscaler", "fsr")]).unwrap();
        assert_eq!(save_preset(home, "Evening").unwrap().name, "Evening");
        change(home, &[to("graphics.upscaler", "off")]).unwrap();
        apply(home, "Evening", 8018).unwrap();
        assert_eq!(word(home, "graphics.upscaler"), "fsr");
        forget_preset(home, "Evening").unwrap();
        forget_preset(home, "Mine fast (2)").unwrap();
        assert_eq!(forget_preset(home, "high_end_pc").unwrap_err(), "preset_none");
        // Files that are not presets.
        std::fs::write(&file, "[graphics]\nupscaler = \"banana\"\n").unwrap();
        assert!(import(home, &file).unwrap_err().starts_with("preset_wrong:"));
        std::fs::write(&file, "[overrides]\nSUSPECT_X = \"1\"\n").unwrap();
        assert_eq!(import(home, &file).unwrap_err(), "preset_empty");
        std::fs::write(&file, "[meta]\nname = \"..\\\\..\\\\x\"\n[suspect]\nfps_mode = \"on\"\nmonitor = \"compact\"\n").unwrap();
        let ours = import(home, &file).unwrap();
        assert_eq!((ours.options, preset_dir(home).join(format!("{}.toml", ours.name)).is_file()), (1, true), "{ours:?}");
        assert!(!s.0.root.join("x.toml").exists());
    }

    /// The engine's own resolver says what a choice gives here.
    #[test]
    fn the_window_says_what_a_choice_gives_on_this_card() {
        let s = Scratch::new("settings-pipeline");
        let home = &s.0;
        change(home, &[to("graphics.fg_multiplier", "4x"), to("graphics.ray_reconstruction", "on")]).unwrap();
        let v = seen_now(home);
        let of = |key: &str| v.pipeline.iter().find(|f| f.key == key).unwrap();
        assert_eq!((of("upscaler").state, of("ray_reconstruction").state), ("on", "on"));
        assert_eq!((of("frame_generation").state, of("frame_generation").gives.as_str()), ("on", "mvfg 4x"), "an RTX 30 without the unlocker");
        change(home, &[to("graphics.fg_backend", "fsr")]).unwrap();
        let v = seen_now(home);
        let of = |key: &str| v.pipeline.iter().find(|f| f.key == key).unwrap();
        assert_eq!((of("frame_generation").state, of("frame_generation").gives.as_str()), ("adjusted", "fsr 2x"), "FSR by name stays FSR");
        set_variable(home, "SUSPECT_UPSCALER", Some("fsr")).unwrap();
        assert_eq!(seen_now(home).pipeline[0].state, "override");
    }

    /// Up to 2.3.0 the automatic generator is FSR where NVIDIA's cannot run, and later the engine's own.
    #[test]
    fn the_automatic_generator_is_that_of_the_engine_chosen() {
        let gives = |tag: &str, backend: &str| {
            let doc = parse(&format!("[graphics]\nfg_backend = \"{backend}\"\nfg_multiplier = \"4x\"\n"));
            let given = effective(Path::new(tag), &doc, &pc(Arch::Ampere), false);
            let f = super::features(&given).into_iter().find(|f| f.key == "frame_generation").unwrap();
            (f.asked, f.gives, f.state)
        };
        for later in ["v2.3.1", "v2.3.1-beta", "v2.3.1-local-283ec7ed", "v2.4.0", "v3.0.0", "v0.1.0"] {
            assert!(own_generator(later), "{later}");
            assert_eq!(gives(later, "auto"), ("auto 4x".into(), "mvfg 4x".into(), "on"), "{later}");
        }
        for older in ["v2.0.0", "v2.2.1", "v2.3.0-beta", "v2.3.0", "v2.3.0-local-283ec7ed"] {
            assert!(!own_generator(older), "{older}");
            assert_eq!(gives(older, "auto"), ("auto 4x".into(), "fsr 2x".into(), "adjusted"), "{older}");
        }
        // One chosen by name is that one with every engine.
        for tag in ["v2.3.0", "v2.3.1"] {
            assert_eq!(gives(tag, "mvfg").1, "mvfg 4x", "{tag}");
            assert_eq!(gives(tag, "fsr").1, "fsr 2x", "{tag}");
        }
    }

    /// RTX 20 to 40 have DLSS 5 through the openNR build alone: its folder counts as the model's where it is chosen.
    #[test]
    fn dlss_5_counts_the_opennr_build_where_it_is_chosen() {
        let s = Scratch::new("settings-opennr");
        let root = s.0.root.join("engine");
        std::fs::create_dir_all(root.join("dlss")).unwrap();
        std::fs::write(root.join("dlss").join("nvngx_dlss.dll"), "x").unwrap();
        let of = |text: &str| {
            let given = effective(&root, &parse(&format!("[graphics]\ndlss_nr = true\n{text}")), &pc(Arch::Ampere), false);
            (matches!(given.dlss5_nr.status, FeatureStatus::Blocked { .. }), given.dlss5_nr.effective)
        };
        let chosen = "[suspect]\nneural_rendering_route = \"opennr\"\n";
        assert!(of(chosen).0, "without the file");
        std::fs::create_dir_all(root.join(crate::nvfiles::OPENNR_FOLDER)).unwrap();
        std::fs::write(root.join(crate::nvfiles::OPENNR_FOLDER).join(crate::nvfiles::NEURAL_MODEL), "x").unwrap();
        assert!(of(chosen).0, "a file of that name that cannot be the build, which the engine would refuse");
        std::fs::File::create(root.join(crate::nvfiles::OPENNR_FOLDER).join(crate::nvfiles::NEURAL_MODEL)).unwrap().set_len(crate::nvfiles::OPENNR.size).unwrap();
        assert!(of("").0, "NVIDIA's own, for RTX 50");
        assert_eq!(of(chosen), (false, "fp16".into()));
        assert!(of(&format!("{chosen}[overrides]\nSUSPECT_DLSS_NR_DIR = \"elsewhere\"\n")).0, "the player's own folder goes first");
    }
}