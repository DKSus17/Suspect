// SPDX-License-Identifier: GPL-3.0-or-later
//! The player's own mods: a ZIP, a 7z or a rar ([`unpack`]), a folder or files they give go into `mods`, and the list of
//! what is there.
//!
//! Only what the player gives is copied, nothing of it is ever run, and nothing of theirs is deleted: what is
//! replaced or taken out goes to `backups`. A change is done whole or undone whole. Which files are of which mod is
//! noted in `launcher\mods.json`; a mod loads or not by the names of its libraries alone (`<name>.disabled`), so the
//! note can be lost and the mods go on as they were. A file that is missing is told and never written again: an
//! antivirus may have taken it.
//!
//! What comes from outside is where the mod is, never where it goes: a mod of the list is asked for by its id.

use super::{backup, is, library, there};
use crate::home::{self, Home};
use crate::update::{patiently, sha256_file};
use serde::{Deserialize, Serialize};
use sha2::{Digest, Sha256};
use std::collections::{HashMap, HashSet};
use std::fs;
use std::io::{Read, Write};
use std::path::{Path, PathBuf};

mod unpack;

/// The most entries a mod may have, and the most bytes, counted as they are read.
const MOST: usize = 4_000;
const MOST_BYTES: u64 = 2 << 30;
/// The most folders one in another.
const DEEP: usize = 32;
/// The most ends a ZIP may seem to have: the reader tries each one, and each may list 65,535 entries.
const ENDS: usize = 20;
/// How much of a library its check gets: the header is in the first few hundred bytes.
const HEAD: u64 = 64 << 10;
/// The end of the name of a library that is off.
const OFF: &str = ".disabled";
/// The end of the name of new settings beside the ones the player changed.
const NEW: &str = ".new";
/// The start of the name of the folder a mod is unpacked in, in `mods` itself: the same disk, wherever that is.
const STAGE: &str = ".suspect-";

/// Why something was not done. The window has the words for each code.
#[derive(Clone, Debug, PartialEq)]
pub enum Error {
    /// The game is open or starting.
    Running,
    /// What was given is not there.
    Missing,
    /// A `.7z` or `.rar` that Windows cannot unpack: damaged, with a password or of a kind it does not know.
    Archive,
    /// A ZIP, 7z or rar together with something else: each is a mod of its own, and the window gives them one by one.
    Several,
    /// What was given is in the folder of mods already.
    Inside,
    /// The ZIP is damaged, has a password or does not have what it declares.
    Zip(String),
    /// A name that leads out of its folder or that Windows does not take as it is.
    Path(String),
    /// Two entries with one name.
    Twice(String),
    /// A link, in what was given or in the way below `mods`.
    Link(String),
    Many,
    Big,
    /// Nothing that an engine loads.
    None,
    /// The same, with `.luau` scripts: for a loader of their own.
    Luau,
    /// Only NVIDIA's own files.
    Nvidia,
    /// More than one folder could be the mod, or the one asked for is none of them.
    Choose,
    NotDll(String),
    NotX64(String),
    /// These would be replaced, and that was not agreed to.
    Replace(Vec<String>),
    /// Something else has the name.
    Taken(String),
    /// Mods that are on use all of its libraries.
    Shared(Vec<String>),
    /// None of its libraries is there.
    Gone(String),
    /// No mod of the list has the id.
    Unknown,
    /// No version has the tag.
    Tag,
    /// It failed with the error inside and could not all be put back: what is not in `mods` is in `backups`.
    Half(String),
    Write(String),
}

impl Error {
    /// The window's code, with a detail after `:` where there is one.
    pub fn code(&self) -> String {
        let with = |code: &str, what: &str| format!("mods_{code}:{what}");
        match self {
            Error::Running => "mods_running".into(),
            Error::Missing => "mods_missing".into(),
            Error::Archive => "mods_archive".into(),
            Error::Several => "mods_several".into(),
            Error::Inside => "mods_inside".into(),
            Error::Zip(e) => with("zip", e),
            Error::Path(n) => with("path", n),
            Error::Twice(n) => with("twice", n),
            Error::Link(n) => with("link", n),
            Error::Many => "mods_many".into(),
            Error::Big => "mods_big".into(),
            Error::None => "mods_none".into(),
            Error::Luau => "mods_luau".into(),
            Error::Nvidia => "mods_nvidia".into(),
            Error::Choose => "mods_choose".into(),
            Error::NotDll(n) => with("not_dll", n),
            Error::NotX64(n) => with("not_x64", n),
            Error::Replace(n) => with("replace", &n.join(", ")),
            Error::Taken(n) => with("taken", n),
            Error::Shared(n) => with("shared", &n.join(", ")),
            Error::Gone(n) => with("gone", n),
            Error::Unknown => "mods_unknown".into(),
            Error::Tag => "mods_tag".into(),
            Error::Half(e) => with("half", e),
            Error::Write(e) => with("write", e),
        }
    }
}

impl From<Error> for String {
    fn from(e: Error) -> String {
        e.code()
    }
}

impl From<std::io::Error> for Error {
    fn from(e: std::io::Error) -> Error {
        Error::Write(e.to_string())
    }
}

type Done<T> = Result<T, Error>;

// ---- what is noted ----

/// A file of a mod, by its path below `mods` with `/`, as the mod brought it.
#[derive(Serialize, Deserialize, Clone, Debug, Default, PartialEq)]
struct Noted {
    path: String,
    sha256: String,
    /// A `.dll` the player had there already, the very same: the mod uses it, and it does not go off or out with it.
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    had: bool,
}

#[derive(Serialize, Deserialize, Clone, Debug, Default, PartialEq)]
#[serde(default)]
struct Mod {
    id: String,
    name: String,
    added: u64,
    files: Vec<Noted>,
    /// What a later launcher noted of it.
    #[serde(flatten)]
    more: serde_json::Map<String, serde_json::Value>,
}

impl Mod {
    fn file(&self, path: &str) -> Option<&Noted> {
        self.files.iter().find(|f| low(&f.path) == low(path))
    }
    /// What an engine loads of it.
    fn libraries(&self) -> impl Iterator<Item = &str> {
        self.files.iter().map(|f| f.path.as_str()).filter(|p| loads(p))
    }
}

fn low(name: &str) -> String {
    name.to_lowercase()
}

/// A library directly in the folder: an engine looks no deeper.
fn native_library(path: &str) -> bool {
    !path.contains('/') && library(path)
}

/// A ViceHook Lua script entry point (`scripts/<id>/main.lua`).
fn lua_entry(path: &str) -> bool {
    let mut parts = path.split('/');
    matches!(
        (parts.next(), parts.next(), parts.next(), parts.next()),
        (Some(a), Some(b), Some(c), None) if a.eq_ignore_ascii_case("scripts") && !b.is_empty() && c.eq_ignore_ascii_case("main.lua")
    )
}

/// The folder above `scripts/<id>/main.lua` in an archive or dropped folder.
fn lua_base(path: &str) -> Option<&str> {
    let (dir, file) = split(path);
    if !file.eq_ignore_ascii_case("main.lua") || dir.is_empty() {
        return None;
    }
    let (parent, mod_dir) = split(dir);
    if mod_dir.is_empty() {
        return None;
    }
    let (root, scripts) = split(parent);
    scripts.eq_ignore_ascii_case("scripts").then_some(root)
}

/// A ViceHook Lua mod metadata file (`scripts/<id>/manifest.ini`).
fn lua_manifest(path: &str) -> bool {
    let mut parts = path.split('/');
    matches!(
        (parts.next(), parts.next(), parts.next(), parts.next()),
        (Some(a), Some(b), Some(c), None) if a.eq_ignore_ascii_case("scripts") && !b.is_empty() && c.eq_ignore_ascii_case("manifest.ini")
    )
}

/// The display name from a ViceHook `manifest.ini` (`name = ...`), when present.
fn manifest_name(text: &str) -> Option<String> {
    let mut in_meta = true;
    for raw in text.lines() {
        let line = raw.trim();
        if line.is_empty() || line.starts_with([';', '#']) {
            continue;
        }
        if let Some(sec) = line.strip_prefix('[').and_then(|s| s.strip_suffix(']')) {
            in_meta = ["", "mod", "metadata"].iter().any(|k| sec.trim().eq_ignore_ascii_case(k));
            continue;
        }
        if !in_meta {
            continue;
        }
        let Some((k, v)) = line.split_once('=') else { continue };
        if !k.trim().eq_ignore_ascii_case("name") {
            continue;
        }
        let name: String = v.trim().trim_matches('"').trim_matches('\'').trim().chars().filter(|c| !c.is_control()).take(128).collect();
        let name = name.trim();
        if !name.is_empty() {
            return Some(name.to_string());
        }
    }
    None
}

/// What an engine or ViceHook loads of a mod.
fn loads(path: &str) -> bool {
    native_library(path) || lua_entry(path)
}

/// The library that this one is when it is on.
fn off_of(path: &str) -> Option<&str> {
    let end = path.len().checked_sub(OFF.len())?;
    path.get(end..).filter(|e| e.eq_ignore_ascii_case(OFF)).map(|_| &path[..end]).filter(|p| loads(p))
}

/// Whether something has the name, a link that leads nowhere too.
fn has(path: &Path) -> bool {
    fs::symlink_metadata(path).is_ok()
}

fn sha(path: &Path) -> Done<String> {
    sha256_file(path).map_err(Error::Write)
}

fn note_file(home: &Home) -> PathBuf {
    home.launcher().join("mods.json")
}

/// What is noted; nothing when the note is lost or broken. One that is there and cannot be read is an error, so that
/// it is not written over.
fn noted(home: &Home) -> Done<Vec<Mod>> {
    let bytes = match fs::read(note_file(home)) {
        Ok(bytes) => bytes,
        Err(e) if e.kind() == std::io::ErrorKind::NotFound => return Ok(Vec::new()),
        Err(e) => return Err(e.into()),
    };
    let mut all: Vec<Mod> = serde_json::from_slice(&bytes).unwrap_or_default();
    // It says what is moved: no path of it leads out of `mods`, nor is there twice.
    for m in &mut all {
        let mut seen = HashSet::new();
        m.files.retain(|f| safe(&f.path).as_deref() == Some(f.path.as_str()) && seen.insert(low(&f.path)));
    }
    Ok(all)
}

/// A broken note is set aside, never overwritten.
fn save(home: &Home, all: &[Mod]) -> Done<()> {
    let path = note_file(home);
    if fs::read(&path).is_ok_and(|b| serde_json::from_slice::<Vec<Mod>>(&b).is_err()) {
        fs::rename(&path, path.with_extension(format!("broken-{}.json", home::now())))?;
    }
    let text = serde_json::to_string(all).map_err(|e| Error::Write(e.to_string()))?;
    home::write_atomic(&path, text.as_bytes()).map_err(Error::Write)
}

/// The libraries of the folder (and ViceHook Lua scripts under `scripts/<id>/`) that no mod noted has, each as a mod
/// of its own. (The id of a noted one is a number: no library or script path has it.)
fn loose(dir: &Path, notes: &[Mod]) -> Vec<Mod> {
    let mut seen = HashSet::new();
    let names = super::files(dir);
    let ours = |n: &str| notes.iter().any(|m| m.file(n).is_some());
    let mut out: Vec<Mod> = names
        .iter()
        .filter(|n| !ours(n))
        .map(|n| n.strip_suffix(OFF).unwrap_or(n))
        .filter(|n| library(n) && !n.starts_with("._") && !ours(n) && seen.insert(low(n)))
        .map(|n| Mod { id: low(n), name: n.into(), files: vec![Noted { path: n.into(), sha256: String::new(), had: false }], ..Mod::default() })
        .collect();
    let scripts = dir.join("scripts");
    if fs::symlink_metadata(&scripts).is_ok_and(|m| m.is_dir()) {
        if let Ok(entries) = fs::read_dir(&scripts) {
            let mut folders: Vec<String> = entries
                .flatten()
                .filter(|e| e.file_type().is_ok_and(|t| t.is_dir()))
                .map(|e| e.file_name().to_string_lossy().into_owned())
                .collect();
            folders.sort();
            for folder in folders {
                let entry = format!("scripts/{folder}/main.lua");
                let entry_off = format!("{entry}{OFF}");
                if ours(&entry) || ours(&entry_off) || (!has(&dir.join(&entry)) && !has(&dir.join(&entry_off))) {
                    continue;
                }
                let id = format!("scripts/{}", low(&folder));
                if !seen.insert(id.clone()) {
                    continue;
                }
                let manifest = scripts.join(&folder).join("manifest.ini");
                let name = fs::symlink_metadata(&manifest)
                    .ok()
                    .filter(|m| m.is_file() && m.len() <= HEAD)
                    .and_then(|_| fs::read_to_string(&manifest).ok())
                    .and_then(|t| manifest_name(&t))
                    .unwrap_or_else(|| folder.clone());
                let mut found = Vec::new();
                let mut links = Vec::new();
                let mut left = MOST;
                let _ = gather(&scripts.join(&folder), &format!("scripts/{folder}"), &mut found, &mut links, &mut left);
                let mut files = Vec::new();
                let mut file_seen = HashSet::new();
                for (path, _) in found {
                    let norm = off_of(&path).unwrap_or(&path).to_string();
                    if file_seen.insert(low(&norm)) {
                        files.push(Noted { path: norm, sha256: String::new(), had: false });
                    }
                }
                if files.iter().any(|f| loads(&f.path)) {
                    out.push(Mod { id, name, files, ..Mod::default() });
                }
            }
        }
    }
    out
}

fn find(dir: &Path, notes: &[Mod], id: &str) -> Done<Mod> {
    notes.iter().find(|m| m.id == id).cloned().or_else(|| loose(dir, notes).into_iter().find(|m| m.id == id)).ok_or(Error::Unknown)
}

/// Whether a mod of the note has the file, by its path below `mods`. When that cannot be told, one may.
pub(super) fn of_a_mod(home: &Home, path: &str) -> bool {
    noted(home).map_or(true, |all| all.iter().any(|m| m.file(path).is_some()))
}

/// Whether what this id is of has the library.
pub(super) fn brings(home: &Home, id: &str, library: &str) -> bool {
    noted(home).and_then(|notes| find(&home.mods(), &notes, id)).is_ok_and(|m| m.file(library).is_some())
}

/// Whether a mod is on: a library that is of no other one is there under its name. One that has only shared ones is
/// on with any of them.
fn active(dir: &Path, m: &Mod, all: &[Mod]) -> bool {
    let own: Vec<&str> = m.libraries().filter(|l| !m.file(l).is_some_and(|f| f.had) && !all.iter().any(|o| o.id != m.id && o.file(l).is_some())).collect();
    let of = if own.is_empty() { m.libraries().collect() } else { own };
    of.iter().any(|l| dir.join(l).is_file())
}

/// Whether the file is the player's own, or a mod other than this one is on and has it.
fn needed(dir: &Path, m: &Mod, path: &str, all: &[Mod]) -> bool {
    m.file(path).is_some_and(|f| f.had) || all.iter().any(|o| o.id != m.id && o.file(path).is_some() && active(dir, o, all))
}

/// No folder on the way to a file below `dir` is a link: what is written or moved stays in there.
fn no_links(dir: &Path, path: &str) -> Done<()> {
    for (at, _) in path.match_indices('/') {
        match fs::symlink_metadata(dir.join(&path[..at])) {
            Ok(m) if m.file_type().is_symlink() => return Err(Error::Link(path[..at].into())),
            Ok(m) if !m.is_dir() => return Err(Error::Taken(path[..at].into())),
            Ok(_) => {}
            Err(_) => break,
        }
    }
    Ok(())
}

// ---- moving, whole or not at all ----

struct Moves<'a>(&'a Home, Vec<(PathBuf, PathBuf)>);

impl Moves<'_> {
    fn go(&mut self, from: PathBuf, to: PathBuf) -> Done<()> {
        // (Windows renames over what is there.)
        if has(&to) {
            return Err(Error::Taken(to.file_name().unwrap_or_default().to_string_lossy().into_owned()));
        }
        if let Some(dir) = to.parent() {
            fs::create_dir_all(dir)?;
        }
        if let Err(e) = shift(&from, &to) {
            tidy(self.0, &to);
            return Err(e.into());
        }
        self.1.push((from, to));
        Ok(())
    }

    /// Keeps what was moved, or puts all of it back if something failed.
    fn end<T>(self, done: Done<T>) -> Done<T> {
        let Err(why) = done else {
            self.1.iter().for_each(|(from, _)| tidy(self.0, from));
            return done;
        };
        let mut whole = true;
        for (from, to) in self.1.iter().rev() {
            let back = from.parent().map_or(Ok(()), fs::create_dir_all).and_then(|()| if has(from) { Err(std::io::ErrorKind::AlreadyExists.into()) } else { shift(to, from) });
            whole &= back.is_ok();
            tidy(self.0, to);
        }
        Err(if whole { why } else { Error::Half(why.code()) })
    }
}

/// A rename that waits for an antivirus looking at the file. `mods` may be a link to another disk: then a copy, and
/// the original goes only once that is whole.
fn shift(from: &Path, to: &Path) -> std::io::Result<()> {
    match patiently(|| fs::rename(from, to)) {
        Err(e) if e.kind() == std::io::ErrorKind::CrossesDevices => across(from, to),
        done => done,
    }
}

fn across(from: &Path, to: &Path) -> std::io::Result<()> {
    let kind = fs::symlink_metadata(from)?;
    if kind.is_dir() {
        crate::update::copy_tree(from, to).map_err(|e| {
            let _ = fs::remove_dir_all(to);
            std::io::Error::other(e)
        })?;
        // One that goes in part leaves the copy: what went is in there.
        return patiently(|| fs::remove_dir_all(from));
    }
    let done = if kind.is_symlink() { Err(std::io::Error::other("link")) } else { fs::copy(from, to).and_then(|_| patiently(|| fs::remove_file(from))) };
    if done.is_err() {
        let _ = fs::remove_file(to);
    }
    done
}

/// The folders that a file left empty go, up to `mods`, a version's or the home. (Windows refuses one with something in it.)
fn tidy(home: &Home, file: &Path) {
    let (mut at, versions) = (file.parent(), home.versions());
    while let Some(dir) = at.filter(|d| *d != home.mods() && d.parent() != Some(&versions) && *d != home.root && d.starts_with(&home.root)) {
        if fs::remove_dir(dir).is_err() {
            break;
        }
        at = dir.parent();
    }
}

// ---- what is given ----

enum Whence {
    Disk(PathBuf),
    Zip(usize),
}

/// All there is in what was given, by its path in there with `/`.
struct Given {
    name: String,
    entries: Vec<(String, Whence)>,
    zip: Option<zip::ZipArchive<fs::File>>,
    /// What the entries of a 7z or rar are read from: it goes with this.
    _unpacked: Option<unpack::Unpacked>,
}

/// A path as it goes on the disk, or `None`: it leads out of its folder or too deep, Windows would make another name of
/// it (a stream after `:`, a device, a dot or space at the end, a short name), or it is shown as another (written backwards).
fn safe(path: &str) -> Option<String> {
    let steps: Vec<&str> = path.strip_suffix(['/', '\\']).unwrap_or(path).split(['/', '\\']).filter(|s| *s != ".").collect();
    let bad = |c: char| c < ' ' || "<>:\"|?*".contains(c) || matches!(c, '\u{202a}'..='\u{202e}' | '\u{2066}'..='\u{2069}');
    let fine = |s: &&str| !s.is_empty() && !s.ends_with(['.', ' ']) && !s.contains(bad) && !device(s) && !short(s);
    ((1..=DEEP).contains(&steps.len()) && steps.iter().all(fine)).then(|| steps.join("/"))
}

/// The form of the second name Windows gives to a long one (`LONGNA~1.INI`): it could be of a file that is there.
fn short(name: &str) -> bool {
    name.split('.').next().and_then(|stem| stem.rsplit_once('~')).is_some_and(|(_, n)| !n.is_empty() && n.bytes().all(|b| b.is_ascii_digit()))
}

/// A name Windows keeps for a device, whatever its extension.
fn device(name: &str) -> bool {
    let stem = name.split('.').next().unwrap_or_default().trim_end().to_uppercase();
    let numbered = ["COM", "LPT"].iter().filter_map(|d| stem.strip_prefix(d)).any(|n| n.chars().count() == 1 && "0123456789¹²³".contains(n));
    numbered || ["CON", "PRN", "AUX", "NUL", "CONIN$", "CONOUT$"].contains(&stem.as_str())
}

/// The files at and below `path`, as `at`, and the links, which are not followed.
fn gather(path: &Path, at: &str, out: &mut Vec<(String, PathBuf)>, links: &mut Vec<String>, left: &mut usize) -> Done<()> {
    *left = left.checked_sub(1).ok_or(Error::Many)?;
    if at.split('/').count() > DEEP {
        return Err(Error::Path(at.into()));
    }
    let kind = fs::symlink_metadata(path)?;
    if kind.file_type().is_symlink() {
        links.push(at.into());
    } else if kind.is_dir() {
        for entry in fs::read_dir(path)? {
            let entry = entry?;
            let name = entry.file_name();
            let name = name.to_str().ok_or_else(|| Error::Path(name.to_string_lossy().into_owned()))?;
            gather(&entry.path(), &if at.is_empty() { name.into() } else { format!("{at}/{name}") }, out, links, left)?;
        }
    } else {
        out.push((at.into(), path.into()));
    }
    Ok(())
}

fn open(home: &Home, paths: &[PathBuf]) -> Done<Given> {
    let name = |p: &Path| p.file_name().unwrap_or_default().to_string_lossy().into_owned();
    let mods = fs::canonicalize(home.mods()).ok();
    for path in paths {
        let kind = fs::symlink_metadata(path).map_err(|_| Error::Missing)?;
        if kind.file_type().is_symlink() {
            return Err(Error::Link(name(path)));
        }
        if let (Some(mods), Ok(path)) = (&mods, fs::canonicalize(path)) {
            if path.starts_with(mods) || mods.starts_with(&path) {
                return Err(Error::Inside);
            }
        }
    }
    let first = paths.first().ok_or(Error::Missing)?;
    let stem = |p: &Path| p.file_stem().unwrap_or_default().to_string_lossy().into_owned();
    let packed = |p: &Path| p.is_file() && ["zip", "7z", "rar"].iter().any(|e| is(&name(p), e));
    if paths.len() > 1 && paths.iter().any(|p| packed(p)) {
        return Err(Error::Several);
    }
    let given = if packed(first) && is(&name(first), "zip") {
        from_zip(first, stem(first))?
    } else if packed(first) {
        let unpacked = unpack::unpack(home, first, MOST_BYTES)?;
        let entries = unpacked.entries()?.into_iter().map(|(at, from)| (at, Whence::Disk(from))).collect();
        Given { name: stem(first), entries, zip: None, _unpacked: Some(unpacked) }
    } else {
        let (mut found, mut links, mut left) = (Vec::new(), Vec::new(), MOST);
        for path in paths {
            let whole = paths.len() == 1 && path.is_dir();
            gather(path, &if whole { String::new() } else { name(path) }, &mut found, &mut links, &mut left)?;
        }
        if let Some(link) = links.into_iter().next() {
            return Err(Error::Link(link));
        }
        let called = if first.is_dir() { name(first) } else { stem(paths.iter().find(|p| is(&name(p), "asi")).or(paths.iter().find(|p| is(&name(p), "dll"))).unwrap_or(first)) };
        let entries = found.into_iter().map(|(at, from)| Ok((safe(&at).ok_or(Error::Path(at))?, Whence::Disk(from)))).collect::<Done<_>>()?;
        Given { name: called, entries, zip: None, _unpacked: None }
    };
    let mut seen = HashSet::new();
    if let Some((twice, _)) = given.entries.iter().find(|(at, _)| !seen.insert(low(at))) {
        return Err(Error::Twice(twice.clone()));
    }
    Ok(given)
}

/// Every entry of the ZIP is looked at, whether it is of the mod or not: one that leaves doubts is refused whole.
fn from_zip(path: &Path, name: String) -> Done<Given> {
    let broken = |e: zip::result::ZipError| Error::Zip(e.to_string());
    let file = fs::File::open(path)?;
    if file.metadata()?.len() > MOST_BYTES {
        return Err(Error::Big);
    }
    ends(&file)?;
    let mut zip = zip::ZipArchive::new(file).map_err(broken)?;
    if zip.len() > MOST {
        return Err(Error::Many);
    }
    let (mut entries, mut folders) = (Vec::new(), HashSet::new());
    for i in 0..zip.len() {
        let entry = zip.by_index_raw(i).map_err(broken)?;
        // (Some write UTF-8 and do not say so.)
        let raw = std::str::from_utf8(entry.name_raw()).unwrap_or(entry.name()).to_string();
        // Another one may ask for gigabytes of memory by its header alone.
        if !matches!(entry.compression(), zip::CompressionMethod::Stored | zip::CompressionMethod::Deflated) {
            return Err(Error::Zip(format!("{raw}: {}", entry.compression())));
        }
        if entry.is_symlink() {
            return Err(Error::Link(raw));
        }
        if entry.is_dir() && matches!(raw.as_str(), "./" | ".\\") {
            continue;
        }
        let at = safe(&raw).filter(|_| entry.enclosed_name().is_some()).ok_or(Error::Path(raw))?;
        if !entry.is_dir() {
            folders.extend(at.match_indices('/').map(|(end, _)| low(&at[..end])));
            entries.push((at, Whence::Zip(i)));
        }
        if folders.len() > MOST {
            return Err(Error::Many);
        }
    }
    // The reader shows one of those with the very same name.
    if crate::tools::mfg::listed(fs::File::open(path)?, zip.central_directory_start())? != zip.len() {
        return Err(Error::Twice(name));
    }
    Ok(Given { name, entries, zip: Some(zip), _unpacked: None })
}

/// Refuses a ZIP whose end counts in 64 bits or that has very many ends: its reader keeps the whole list before it says
/// how long that is, and goes through the one of each end that it finds. A mod within the limits needs neither.
fn ends(mut from: &fs::File) -> Done<()> {
    let (mut buf, mut kept, mut count) = (vec![0u8; 1 << 20], 0, 0);
    loop {
        let n = from.read(&mut buf[kept..])?;
        let end = kept + n;
        for w in buf[..end].windows(20).filter(|w| w[0] == b'P' && w.starts_with(b"PK\x05\x06")) {
            count += 1;
            if w[10..12] == [0xFF; 2] || w[16..20] == [0xFF; 4] {
                return Err(Error::Many);
            }
        }
        if count > ENDS {
            return Err(Error::Zip(format!("{count} ends")));
        }
        if n == 0 {
            return Ok(());
        }
        kept = end.min(19);
        buf.copy_within(end - kept..end, 0);
    }
}

// ---- what of it is the mod ----

/// What would become of what was given; [`Added`] has it for what did.
#[derive(Serialize, Clone, Debug, Default, PartialEq)]
pub struct Look {
    pub name: String,
    /// The folders that could be the mod, when there is more than one: with them, all but the name is empty.
    pub bases: Vec<String>,
    /// What the mod has, by its path below `mods`.
    pub files: Vec<String>,
    pub replaces: Vec<Replaced>,
    /// Settings that the player changed and that stay; the mod's own are put beside them as `<name>.new`.
    pub kept: Vec<String>,
    pub skipped: Vec<Skipped>,
    /// How many files are not in the mod's folder and are left where they are.
    pub outside: usize,
    /// It brings `xinput1_4.dll`, a loader of its own.
    pub loader: bool,
}

/// A file that goes to `backups`.
#[derive(Serialize, Clone, Debug, PartialEq)]
pub struct Replaced {
    pub file: String,
    /// The mod it is of; "": of none noted.
    pub of: String,
}

#[derive(Serialize, Clone, Debug, PartialEq)]
pub struct Skipped {
    pub file: String,
    /// "program", "nvidia" or "off": a library that comes turned off, under the name another one gets when it goes off.
    pub why: &'static str,
}

#[derive(Serialize, Clone, Debug, PartialEq)]
pub struct Added {
    pub id: String,
    /// Where what was replaced is; "": nothing was.
    pub backup: String,
    #[serde(flatten)]
    pub look: Look,
}

fn split(path: &str) -> (&str, &str) {
    path.rsplit_once('/').unwrap_or(("", path))
}

/// What Windows runs, installs or follows when it is opened, whatever is before the dot. (`.js` and `.py` are not here:
/// there are loaders whose mods are those.)
fn program(path: &str) -> bool {
    const ENDS: [&str; 41] = [
        ".exe", ".bat", ".cmd", ".ps1", ".vbs", ".msi", ".lnk", ".com", ".scr", ".pif", ".cpl", ".jse", ".vbe", ".wsf", ".wsh", ".hta", ".reg", ".url", ".scf", ".psm1", ".ps1xml", ".msp", ".mst", ".msix", ".appx", ".jar", ".inf",
        ".library-ms", ".settingcontent-ms", ".appref-ms", ".application", ".chm", ".msc", ".ws", ".wsc", ".sct", ".gadget", ".msixbundle", ".appxbundle", ".appinstaller", ".diagcab",
    ];
    let path = low(path);
    ENDS.iter().any(|e| path.ends_with(e))
}

/// A library of NVIDIA's, which has a page of its own.
fn nvidia(name: &str) -> bool {
    library(name) && ["nvngx_", "sl."].iter().any(|s| low(name).starts_with(s))
}

/// What macOS puts in a ZIP beside each file: it has the file's name and is none.
fn mac(path: &str) -> bool {
    split(path).1.starts_with("._") || low(path).starts_with("__macosx/")
}

/// The rest of a path below a folder, whatever the case.
fn below<'a>(path: &'a str, base: &str) -> Option<&'a str> {
    let mut rest = path;
    for step in base.split('/').filter(|s| !s.is_empty()) {
        let (head, more) = rest.split_once('/')?;
        if low(head) != low(step) {
            return None;
        }
        rest = more;
    }
    Some(rest)
}

/// The mod in what was given: the folder nearest the top with a library an engine loads, with all it has. The files
/// are by their path below that folder and their place in [`Given`].
fn choose(given: &Given, base: &str) -> Done<(Look, Vec<(String, usize)>)> {
    let paths = || given.entries.iter().map(|(at, _)| at.as_str());
    let depth = |dir: &str| dir.split('/').filter(|s| !s.is_empty()).count();
    let mut bases: Vec<&str> = paths().filter(|p| library(p) && !mac(p) && !nvidia(split(p).1)).map(|p| split(p).0).collect();
    if bases.is_empty() {
        bases = paths().filter(|p| !mac(p)).filter_map(lua_base).collect();
    }
    let nearest = bases.iter().map(|b| depth(b)).min().ok_or_else(|| {
        if paths().any(|p| nvidia(split(p).1) && !mac(p)) {
            Error::Nvidia
        } else if paths().any(|p| is(p, "luau")) {
            Error::Luau
        } else {
            Error::None
        }
    })?;
    let mut seen = HashSet::new();
    bases.retain(|b| depth(b) == nearest && seen.insert(low(b)));
    bases.sort();
    let mut look = Look { name: given.name.clone(), ..Look::default() };
    let base = match bases[..] {
        [only] if base.is_empty() || base == only => only,
        [_] => return Err(Error::Choose),
        _ if base.is_empty() => {
            look.bases = bases.iter().map(|b| b.to_string()).collect();
            return Ok((look, Vec::new()));
        }
        _ => {
            look.name = split(base).1.into();
            bases.iter().find(|b| **b == base).ok_or(Error::Choose)?
        }
    };
    let mut files = Vec::new();
    for (i, path) in paths().enumerate() {
        let inside = below(path, base).filter(|_| !mac(path));
        if program(path) {
            look.skipped.push(Skipped { file: path.into(), why: "program" });
        } else if inside.is_some_and(|p| !p.contains('/') && nvidia(p)) {
            look.skipped.push(Skipped { file: path.into(), why: "nvidia" });
        } else if inside.is_some_and(|p| off_of(p).is_some()) {
            look.skipped.push(Skipped { file: path.into(), why: "off" });
        } else if let Some(p) = inside {
            if low(p).starts_with(STAGE) {
                return Err(Error::Path(p.into()));
            }
            files.push((p.to_string(), i));
        } else {
            look.outside += 1;
        }
    }
    files.sort();
    look.files = files.iter().map(|(p, _)| p.clone()).collect();
    look.loader = look.files.iter().any(|p| p.eq_ignore_ascii_case("xinput1_4.dll"));
    Ok((look, files))
}

/// Keeps a folder where it is while the handle lives: nobody can put a link in its place, and what is written below it
/// stays there.
fn hold(dir: &Path) -> Done<fs::File> {
    use std::os::windows::fs::OpenOptionsExt;
    // FILE_SHARE_READ | FILE_SHARE_WRITE, without FILE_SHARE_DELETE; FILE_FLAG_BACKUP_SEMANTICS | FILE_FLAG_OPEN_REPARSE_POINT.
    let held = fs::OpenOptions::new().read(true).share_mode(3).custom_flags(0x0220_0000).open(dir)?;
    if held.metadata()?.file_type().is_symlink() {
        return Err(Error::Link(dir.file_name().unwrap_or_default().to_string_lossy().into_owned()));
    }
    Ok(held)
}

/// Reads the files of the mod to their end, into `stage` if there is one, and gives the SHA-256 of each together with
/// any ViceHook `manifest.ini` display name. Bytes are counted as they come: a ZIP may declare less. No library is
/// written before its header was looked at. The folders made are in `held`, for as long as nobody may swap them.
fn read(given: &mut Given, files: &[(String, usize)], stage: Option<&Path>, most: u64, held: &mut Vec<fs::File>) -> Done<(Vec<Noted>, Option<String>)> {
    let mut left = most;
    let mut out = Vec::new();
    let mut name = None;
    let mut buf = vec![0u8; 256 << 10];
    let mut made = HashSet::new();
    for (path, i) in files {
        let (mut from, declared): (Box<dyn Read + '_>, _) = match &given.entries[*i].1 {
            Whence::Disk(file) => (Box::new(fs::File::open(file)?), None),
            Whence::Zip(n) => {
                let zip = given.zip.as_mut().ok_or(Error::Missing)?;
                let entry = zip.by_index(*n).map_err(|e| Error::Zip(e.to_string()))?;
                if !path.is_ascii() && std::str::from_utf8(entry.name_raw()).is_err() {
                    // Its letters are of a code page that the ZIP does not name: it would go in under another name.
                    return Err(Error::Path(path.clone()));
                }
                let size = entry.size();
                (Box::new(entry), Some(size))
            }
        };
        let torn = |e: std::io::Error| if declared.is_some() { Error::Zip(format!("{path}: {e}")) } else { Error::from(e) };
        let mut head = Vec::new();
        from.by_ref().take(HEAD).read_to_end(&mut head).map_err(torn)?;
        if native_library(path) {
            crate::tools::mfg::library(&head).map_err(|e| if e == "mfg_not_x64" { Error::NotX64(path.clone()) } else { Error::NotDll(path.clone()) })?;
        } else if name.is_none() && lua_manifest(path) {
            name = std::str::from_utf8(&head).ok().and_then(manifest_name);
        }
        let mut to = None;
        if let Some(stage) = stage {
            for (end, _) in path.match_indices('/').filter(|(end, _)| made.insert(low(&path[..*end]))) {
                fs::create_dir(stage.join(&path[..end]))?;
                held.push(hold(&stage.join(&path[..end]))?);
            }
            to = Some(fs::File::create_new(stage.join(path))?);
        }
        let (mut hash, mut size, mut part) = (Sha256::new(), 0u64, &head[..]);
        while !part.is_empty() {
            size += part.len() as u64;
            left = left.checked_sub(part.len() as u64).ok_or(Error::Big)?;
            hash.update(part);
            if let Some(to) = &mut to {
                to.write_all(part)?;
            }
            let n = from.read(&mut buf).map_err(torn)?;
            part = &buf[..n];
        }
        if declared.is_some_and(|d| d != size) {
            return Err(Error::Zip(format!("{path}: {size} bytes")));
        }
        out.push(Noted { path: path.clone(), sha256: hex::encode(hash.finalize()), had: false });
    }
    Ok((out, name))
}

// ---- what is there already ----

/// What an addition changes in `mods`.
#[derive(Default)]
struct Change {
    /// To `backups`.
    away: Vec<String>,
    /// From the stage, under this name.
    place: Vec<(String, String)>,
    replaces: Vec<Replaced>,
    kept: Vec<String>,
    /// What the mod is noted with.
    files: Vec<Noted>,
    /// The mods noted that this one is a new copy of.
    olds: Vec<String>,
}

fn settings(path: &str) -> bool {
    !lua_manifest(path) && ["ini", "json", "toml", "cfg"].iter().any(|e| is(path, e))
}

/// Whether what comes is a mod noted before, in another version as a rule: it has all of its `.asi`, or all of its
/// `.dll` when neither has any `.asi`. (Many mods bring the same `.dll`, and ZIPs of one mod differ in name.) Not if it
/// has them as they are and more: that is a pack with that mod in it, and they share them.
fn again(old: &Mod, new: &[Noted]) -> bool {
    let of = |files: &[Noted], ext: &str| files.iter().filter(|f| loads(&f.path) && is(&f.path, ext)).map(|f| low(&f.path)).collect::<HashSet<_>>();
    let (old_asi, new_asi) = (of(&old.files, "asi"), of(new, "asi"));
    let (old_dll, new_dll) = (of(&old.files, "dll"), of(new, "dll"));
    let (old_lua, new_lua) = (of(&old.files, "lua"), of(new, "lua"));
    let same = old.files.iter().filter(|f| loads(&f.path)).all(|f| new.iter().any(|n| low(&n.path) == low(&f.path) && n.sha256 == f.sha256));
    if same && new_asi.len() + new_dll.len() + new_lua.len() > old_asi.len() + old_dll.len() + old_lua.len() {
        return false;
    }
    if !old_asi.is_empty() {
        old_asi.is_subset(&new_asi)
    } else if !old_dll.is_empty() {
        new_asi.is_empty() && old_dll.is_subset(&new_dll)
    } else {
        new_asi.is_empty() && new_dll.is_empty() && !old_lua.is_empty() && old_lua.is_subset(&new_lua)
    }
}

fn compare(dir: &Path, notes: &[Mod], new: &[Noted]) -> Done<Change> {
    // Of a pack and a mod that is in it too, what comes is the pack.
    let most = notes.iter().filter(|m| again(m, new)).map(|m| m.libraries().count()).max();
    let (olds, others): (Vec<&Mod>, Vec<&Mod>) = notes.iter().partition(|m| again(m, new) && Some(m.libraries().count()) == most);
    let own = |path: &str| olds.iter().find_map(|m| m.file(path));
    let other = |path: &str| others.iter().find(|m| m.file(path).is_some());
    let of = |path: &str| other(path).or(olds.iter().find(|m| m.file(path).is_some())).map(|m| m.name.clone()).unwrap_or_default();
    // What has the name: "" nothing, else its SHA-256.
    let now = |path: &str| {
        match no_links(dir, path) {
            // What was a file of the version before is a folder in this one: that file goes.
            Err(Error::Taken(at)) if own(&at).is_some() && other(&at).is_none() => return Ok(String::new()),
            done => done?,
        }
        match fs::symlink_metadata(dir.join(path)) {
            Err(_) => Ok(String::new()),
            Ok(m) if m.is_dir() => Err(Error::Taken(path.into())),
            Ok(_) => sha(&dir.join(path)),
        }
    };
    let mut c = Change { olds: olds.iter().map(|m| m.id.clone()).collect(), ..Change::default() };
    for f in new {
        let (there, before) = (if c.away.contains(&f.path) { String::new() } else { now(&f.path)? }, own(&f.path));
        // As it was noted, by another mod if this one had none. What is there and is not that is the player's.
        let known = before.or(other(&f.path).and_then(|m| m.file(&f.path)));
        // (With an `.asi` of its own: a mod of `.dll` alone that was put there by hand and is given again is that mod.)
        let had = there == f.sha256 && loads(&f.path) && is(&f.path, "dll") && known.is_none_or(|k| k.had) && new.iter().any(|n| loads(&n.path) && is(&n.path, "asi"));
        c.files.push(Noted { had, ..f.clone() });
        if there.is_empty() {
            c.place.push((f.path.clone(), f.path.clone()));
        } else if there == f.sha256 {
            // The very same: it stays, and is shared if another mod has it.
        } else if settings(&f.path) && known.is_none_or(|k| k.sha256 != there && (before.is_some() || k.sha256 == f.sha256)) {
            c.kept.push(f.path.clone());
            let beside = format!("{}{NEW}", f.path);
            if new.iter().any(|n| low(&n.path) == low(&beside)) {
                // The mod has a file of that name itself.
            } else if known.is_none_or(|k| k.sha256 != f.sha256) {
                let there = now(&beside)?;
                if there != f.sha256 {
                    if !there.is_empty() && own(&beside).is_none() {
                        c.replaces.push(Replaced { file: beside.clone(), of: of(&beside) });
                    }
                    c.place.push((f.path.clone(), beside.clone()));
                    c.away.extend((!there.is_empty()).then(|| beside.clone()));
                }
                c.files.push(Noted { path: beside, sha256: f.sha256.clone(), had: false });
            } else {
                // The mod's own did not change since: there is nothing new to put beside.
                c.files.extend(own(&beside).cloned());
            }
        } else {
            c.replaces.push(Replaced { file: f.path.clone(), of: of(&f.path) });
            c.away.push(f.path.clone());
            c.place.push((f.path.clone(), f.path.clone()));
        }
        // The one that was off does not stay beside the new one, which is on.
        let off = format!("{}{OFF}", f.path);
        let there = if loads(&f.path) { now(&off)? } else { String::new() };
        if !there.is_empty() {
            if there != f.sha256 {
                c.replaces.push(Replaced { file: off.clone(), of: of(&f.path) });
            }
            c.away.push(off);
        }
    }
    // What the version before had and this one has not.
    for f in olds.iter().flat_map(|m| &m.files) {
        if c.files.iter().any(|n| low(&n.path) == low(&f.path)) || other(&f.path).is_some() {
            continue;
        }
        for path in [f.path.clone(), format!("{}{OFF}", f.path)].into_iter().take(if loads(&f.path) { 2 } else { 1 }) {
            let there = now(&path)?;
            if there.is_empty() || c.away.contains(&path) {
                continue;
            }
            if settings(&f.path) && there != f.sha256 {
                c.files.push(f.clone());
                continue;
            }
            if !path.ends_with(NEW) {
                c.replaces.push(Replaced { file: path.clone(), of: of(&f.path) });
            }
            c.away.push(path);
        }
    }
    Ok(c)
}

// ---- the window's ----

/// Says what adding this would do, and writes nothing. `base` is the folder chosen of [`Look::bases`], or "".
pub fn look(home: &Home, paths: &[PathBuf], base: &str) -> Done<Look> {
    let mut given = open(home, paths)?;
    let (mut look, files) = choose(&given, base)?;
    if look.bases.is_empty() {
        let (new, manifest) = read(&mut given, &files, None, MOST_BYTES, &mut Vec::new())?;
        if look.files.iter().all(|p| !native_library(p)) {
            if let Some(name) = manifest {
                look.name = name;
            }
        }
        let c = compare(&home.mods(), &noted(home)?, &new)?;
        (look.replaces, look.kept) = (c.replaces, c.kept);
    }
    Ok(look)
}

/// Adds it, on. All is looked at again: nothing is taken from an earlier [`look`]. Something with other contents is
/// replaced only with `replace`. `playing`: the game is open or starting.
pub fn add(home: &Home, paths: &[PathBuf], base: &str, replace: bool, playing: bool) -> Done<Added> {
    if playing {
        return Err(Error::Running);
    }
    let mut given = open(home, paths)?;
    let (mut look, files) = choose(&given, base)?;
    if !look.bases.is_empty() {
        return Err(Error::Choose);
    }
    let dir = home.mods();
    fs::create_dir_all(&dir)?;
    let stage = dir.join(format!("{STAGE}{}", std::process::id()));
    sweep(&dir, &stage);
    fs::create_dir(&stage)?;
    let mut held = vec![hold(&stage)?];
    let done = read(&mut given, &files, Some(&stage), MOST_BYTES, &mut held).and_then(|(new, manifest)| {
        let notes = noted(home)?;
        let c = compare(&dir, &notes, &new)?;
        if !replace && !c.replaces.is_empty() {
            return Err(Error::Replace(c.replaces.into_iter().map(|r| r.file).collect()));
        }
        (look.replaces, look.kept) = (c.replaces.clone(), c.kept.clone());
        if look.files.iter().all(|p| !native_library(p)) {
            if let Some(name) = manifest {
                look.name = name;
            }
        }
        put(home, notes, c, &stage, look)
    });
    drop(held);
    let _ = patiently(|| fs::remove_dir_all(&stage));
    done
}

/// Takes away the stage of a launcher that ended in the middle: it has only copies. Another one's of today may be in use.
fn sweep(dir: &Path, own: &Path) {
    let stage = |name: &str| name.strip_prefix(STAGE).is_some_and(|pid| pid.split('-').all(|n| n.parse::<u32>().is_ok()));
    for entry in fs::read_dir(dir).into_iter().flatten().flatten().filter(|e| stage(&e.file_name().to_string_lossy())) {
        let old = entry.metadata().and_then(|m| m.modified()).is_ok_and(|at| at.elapsed().is_ok_and(|e| e.as_secs() > 24 * 60 * 60));
        if old || entry.path() == own {
            let _ = fs::remove_dir_all(entry.path());
        }
    }
}

fn put(home: &Home, mut notes: Vec<Mod>, c: Change, stage: &Path, look: Look) -> Done<Added> {
    let (dir, to) = (home.mods(), backup(home, "mods"));
    let mut moves = Moves(home, Vec::new());
    let id = c.olds.first().cloned().unwrap_or_else(|| (home::now()..).map(|n| n.to_string()).find(|n| notes.iter().all(|m| m.id != *n)).unwrap_or_default());
    let done = c
        .away
        .iter()
        .try_for_each(|p| moves.go(dir.join(p), to.join(p)))
        .and_then(|()| c.place.iter().try_for_each(|(from, p)| moves.go(stage.join(from), dir.join(p))))
        .and_then(|()| {
            notes.retain(|m| !c.olds.contains(&m.id));
            // Another mod's file that was replaced is shared from now on, as it is now.
            for f in notes.iter_mut().flat_map(|m| &mut m.files) {
                if let Some(new) = c.files.iter().find(|n| low(&n.path) == low(&f.path)) {
                    (f.sha256, f.had) = (new.sha256.clone(), new.had);
                }
            }
            notes.push(Mod { id: id.clone(), name: look.name.clone(), added: home::now(), files: c.files.clone(), ..Mod::default() });
            save(home, &notes)
        });
    moves.end(done)?;
    Ok(Added { id, backup: if c.away.is_empty() { String::new() } else { to.display().to_string() }, look })
}

/// Turns a mod on or off, by the names of its libraries. Gives those that stay on because another mod that is on has
/// them too.
pub fn set(home: &Home, id: &str, on: bool, playing: bool) -> Done<Vec<String>> {
    if playing {
        return Err(Error::Running);
    }
    let (dir, notes) = (home.mods(), noted(home)?);
    let m = find(&dir, &notes, id)?;
    let (mut todo, mut stay, mut any) = (Vec::new(), Vec::new(), false);
    for l in m.libraries() {
        no_links(&dir, l)?;
        let (name, off) = (dir.join(l), dir.join(format!("{l}{OFF}")));
        any |= has(&name) || has(&off);
        if on && !has(&name) && has(&off) {
            todo.push((off, name));
        } else if !on && has(&name) {
            if needed(&dir, &m, l, &notes) {
                stay.push(l.to_string());
            } else if has(&off) {
                return Err(Error::Taken(format!("{l}{OFF}")));
            } else {
                todo.push((name, off));
            }
        }
    }
    if !any {
        return Err(Error::Gone(m.name));
    }
    if !on && todo.is_empty() && !stay.is_empty() {
        return Err(Error::Shared(stay));
    }
    let mut moves = Moves(home, Vec::new());
    let done = todo.into_iter().try_for_each(|(from, to)| moves.go(from, to));
    moves.end(done).map(|()| stay)
}

/// Takes a mod out, to a new folder of `backups`, whose path it gives ("": nothing of it was there), all under the names
/// it came with: that folder can be given again. What another mod has too stays, and a library of those goes off if none
/// of them is on.
pub fn remove(home: &Home, id: &str, playing: bool) -> Done<String> {
    if playing {
        return Err(Error::Running);
    }
    let (dir, mut notes) = (home.mods(), noted(home)?);
    let m = find(&dir, &notes, id)?;
    let to = backup(home, "mods");
    let mut todo = Vec::new();
    for f in &m.files {
        no_links(&dir, &f.path)?;
        if f.had {
            continue;
        }
        let off = format!("{}{OFF}", f.path);
        if notes.iter().any(|o| o.id != m.id && o.file(&f.path).is_some()) {
            if loads(&f.path) && has(&dir.join(&f.path)) && !has(&dir.join(&off)) && !needed(&dir, &m, &f.path, &notes) {
                todo.push((dir.join(&f.path), dir.join(&off)));
            }
        } else {
            // One that is there under both names goes under both.
            let there: Vec<_> = [&f.path, &off].into_iter().take(if loads(&f.path) { 2 } else { 1 }).filter(|p| has(&dir.join(p))).collect();
            todo.extend(there.iter().zip([&f.path, &off]).map(|(p, name)| (dir.join(p), to.join(name))));
        }
    }
    let mut moves = Moves(home, Vec::new());
    let done = todo.into_iter().try_for_each(|(from, to)| moves.go(from, to)).and_then(|()| {
        let before = notes.len();
        notes.retain(|o| o.id != m.id);
        if notes.len() == before { Ok(()) } else { save(home, &notes) }
    });
    moves.end(done)?;
    Ok(if to.exists() { to.display().to_string() } else { String::new() })
}

// ---- the folder of a version ----

/// Mods in a version's own folder, which only that version loads.
#[derive(Serialize, Clone, Debug, PartialEq)]
pub struct Elsewhere {
    pub tag: String,
    pub mods: Vec<String>,
}

#[derive(Serialize, Clone, Debug, Default, PartialEq)]
pub struct Brought {
    pub moved: Vec<String>,
    /// What stays in the version's folder: something else in `mods` has the name, it is a link or a program, or it goes
    /// with a library that stays.
    pub left: Vec<String>,
}

fn version(home: &Home, tag: &str) -> Done<PathBuf> {
    let dir = home.versions().join(tag);
    // (Windows takes a dot at the end for nothing: it would be another version.)
    if !crate::engine::tag_ok(tag) || tag.ends_with('.') || !fs::symlink_metadata(&dir).is_ok_and(|m| m.is_dir()) {
        return Err(Error::Tag);
    }
    Ok(dir)
}

fn elsewhere(home: &Home) -> Vec<Elsewhere> {
    // (One that is a link has the mods of another folder, `mods` itself as a rule.)
    let own = |dir: PathBuf| if fs::symlink_metadata(&dir).is_ok_and(|m| m.is_dir()) { there(&dir) } else { Vec::new() };
    let tags = fs::read_dir(home.versions()).into_iter().flatten().flatten().map(|e| e.file_name().to_string_lossy().into_owned());
    let mut all: Vec<Elsewhere> = tags.filter_map(|tag| Some(Elsewhere { mods: own(version(home, &tag).ok()?.join("mods")), tag })).filter(|e| !e.mods.is_empty()).collect();
    all.sort_by(|a, b| a.tag.cmp(&b.tag));
    all
}

/// Moves the mods of a version's own folder to `mods`. Vehicles (`stream`) stay: their loader looks for them there.
/// What `mods` has already as it is goes to `backups`, so that no second copy loads.
pub fn bring(home: &Home, tag: &str, playing: bool) -> Done<Brought> {
    if playing {
        return Err(Error::Running);
    }
    let (from, dir, to) = (version(home, tag)?.join("mods"), home.mods(), backup(home, &format!("mods-{tag}")));
    if fs::symlink_metadata(&from).is_ok_and(|m| m.file_type().is_symlink()) {
        return Err(Error::Link("mods".into()));
    }
    if there(&from).is_empty() {
        return Err(Error::None);
    }
    let (mut found, mut links, mut left) = (Vec::new(), Vec::new(), usize::MAX);
    for entry in fs::read_dir(&from)? {
        let entry = entry?;
        let name = entry.file_name();
        let name = name.to_str().ok_or_else(|| Error::Path(name.to_string_lossy().into_owned()))?;
        if !name.eq_ignore_ascii_case("stream") {
            gather(&entry.path(), name, &mut found, &mut links, &mut left)?;
        }
    }
    found.sort();
    let mut brought = Brought { left: links, ..Brought::default() };
    let mut todo = Vec::new();
    for (path, file) in found {
        let at = dir.join(&path);
        // On in one folder and off in the other, or both in this one: beside each other the switch could not move.
        let twin = (loads(&path) && has(&dir.join(format!("{path}{OFF}")))) || off_of(&path).is_some_and(|l| has(&dir.join(l)) || has(&from.join(l)));
        if program(&path) {
            brought.left.push(path);
        } else if !twin && no_links(&dir, &path).is_ok() && !has(&at) {
            todo.push((path, file, at));
        } else if !twin && at.is_file() && no_links(&dir, &path).is_ok() && sha(&at)? == sha(&file)? {
            todo.push((path.clone(), file, to.join(&path)));
        } else {
            brought.left.push(path);
        }
    }
    // A library that stays goes on there with its settings and its folder, and one whose settings stay stays with them.
    let first = |p: &str| low(Path::new(off_of(p).unwrap_or(p.split('/').next().unwrap_or_default())).file_stem().unwrap_or_default().to_str().unwrap_or_default());
    let stay: HashSet<String> = brought.left.iter().filter(|p| loads(p) || settings(p) || off_of(p).is_some_and(|l| has(&dir.join(l)))).map(|p| first(p)).collect();
    todo.retain(|(path, ..)| {
        let goes = !stay.contains(&first(path));
        brought.left.extend((!goes).then(|| path.clone()));
        goes
    });
    // Without a library that goes, the rest is of those that stay, whatever it is called.
    if !todo.iter().any(|(p, ..)| loads(p) || off_of(p).is_some()) {
        brought.left.extend(todo.drain(..).map(|(path, ..)| path));
    }
    let mut moves = Moves(home, Vec::new());
    let done = todo.iter().try_for_each(|(_, file, at)| moves.go(file.clone(), at.clone()));
    moves.end(done)?;
    brought.moved = todo.into_iter().map(|(path, ..)| path).collect();
    brought.left.sort();
    Ok(brought)
}

/// What the packages of the engines and this launcher put directly in a version's folder, in lower case, besides the
/// programs, and the folder of the openNR model, which goes with the version as the one of NVIDIA's does. Anything else
/// there is the player's or a mod's.
const PACKAGED: [&str; 15] = ["build-info.json", "discord-app-id.txt", "license", "notice.md", "source.txt", "sdl3.dll", "d3d12", "dlss", "dlssnr", crate::nvfiles::OPENNR_FOLDER, "fsr", "xess", "streamline", "licenses", crate::engine::NOTE];

/// Before a version is deleted: what is in its folder and is not the engine's goes to `backups`, whose folder it gives
/// ("": there was nothing). With an error the version must not be deleted.
pub fn keep(home: &Home, tag: &str) -> Done<String> {
    let (dir, to) = (version(home, tag)?, backup(home, &format!("mods-{tag}")));
    let mut moves = Moves(home, Vec::new());
    let ours = |name: &str| PACKAGED.contains(&low(name).as_str()) || home::is_engine_name(name);
    let names: Vec<_> = fs::read_dir(&dir)?.collect::<Result<Vec<_>, _>>()?.into_iter().map(|e| e.file_name()).filter(|n| !ours(&n.to_string_lossy())).collect();
    let done = names.iter().try_for_each(|n| moves.go(dir.join(n), to.join(n)));
    moves.end(done)?;
    Ok(if to.exists() { to.display().to_string() } else { String::new() })
}

// ---- the list ----

/// What the last run says of a mod.
#[derive(Serialize, Clone, Debug, Default, PartialEq)]
pub struct Last {
    /// "loaded", "failed", "left" (to the plugin host in `file`, which says nothing here of how it went) or "": the
    /// last run says nothing of it.
    pub state: &'static str,
    /// The library that failed, or the host.
    pub file: String,
    /// Windows' error.
    pub error: u32,
    /// The libraries it needs and this PC has not, where the log names them.
    #[serde(skip_serializing_if = "String::is_empty")]
    pub needs: String,
}

#[derive(Serialize, Clone, Debug, PartialEq)]
pub struct Row {
    pub id: String,
    pub name: String,
    pub on: bool,
    /// When it was added; 0: a library that was put there by hand.
    pub added: u64,
    pub files: Vec<String>,
    /// Noted and not there.
    pub missing: Vec<String>,
    pub last: Last,
}

#[derive(Serialize, Clone, Debug, Default, PartialEq)]
pub struct List {
    pub mods: Vec<Row>,
    pub elsewhere: Vec<Elsewhere>,
}

/// The mods noted, then the libraries that are there without a note. Only reads.
pub fn list(home: &Home) -> List {
    let (dir, notes) = (home.mods(), noted(home).unwrap_or_default());
    let (ended, said) = last_run(home);
    let all = notes.iter().cloned().chain(loose(&dir, &notes));
    let row = |m: Mod| {
        let gone = |p: &&str| !p.ends_with(NEW) && !has(&dir.join(p)) && !(loads(p) && has(&dir.join(format!("{p}{OFF}"))));
        let paths = || m.files.iter().map(|f| f.path.as_str());
        // A run before it was added was of another copy.
        let runs: Vec<&Last> = m.libraries().filter(|_| m.added <= ended).filter_map(|l| said.get(&key(&dir.join(l)))).collect();
        let mut last = ["failed", "left", "loaded"].iter().find_map(|s| runs.iter().find(|r| r.state == *s)).map(|r| (*r).clone());
        if last.is_none() && m.added <= ended && m.libraries().next().is_some() && m.libraries().all(lua_entry) {
            if let Some(host) = ["ViceLua.asi", "ViceHook.dll"].iter().find(|h| said.get(&key(&dir.join(h))).is_some_and(|r| matches!(r.state, "loaded" | "left"))) {
                last = Some(Last { state: "left", file: (*host).into(), ..Last::default() });
            }
        }
        Row { on: active(&dir, &m, &notes), added: m.added, files: paths().map(String::from).collect(), missing: paths().filter(gone).map(String::from).collect(), last: last.unwrap_or_default(), id: m.id, name: m.name }
    };
    List { mods: all.map(row).collect(), elsewhere: elsewhere(home) }
}

fn key(path: &Path) -> String {
    low(path.display().to_string().replace('/', "\\").trim_start_matches(r"\\?\"))
}

/// What the last run says of a library that is no mod of the list.
pub(super) fn last_of(home: &Home, library: &Path) -> Last {
    last_run(home).1.remove(&key(library)).unwrap_or_default()
}

/// When the last run of either engine ended, and what its log says of each library, by [`key`]. The window asks for
/// it with each of its states: a log that is as it was is not read again.
fn last_run(home: &Home) -> (u64, HashMap<String, Last>) {
    use std::io::BufRead;
    type Read = (PathBuf, std::time::SystemTime, u64, HashMap<String, Last>);
    static READ: std::sync::Mutex<Option<Read>> = std::sync::Mutex::new(None);
    let logs = fs::read_dir(home.logs()).into_iter().flatten().flatten().filter(|e| {
        let name = e.file_name().to_string_lossy().into_owned();
        name.ends_with("-runtime.log") || name.ends_with("-native.log")
    });
    let newest = logs.filter_map(|e| Some((e.metadata().ok()?.modified().ok()?, e.path()))).max();
    let mut said = HashMap::new();
    let Some((at, log)) = newest else { return (0, said) };
    let ended = at.duration_since(std::time::UNIX_EPOCH).map_or(0, |d| d.as_secs());
    let Ok(file) = fs::File::open(&log) else { return (ended, said) };
    let size = file.metadata().map_or(0, |m| m.len());
    let mut read = READ.lock().unwrap_or_else(|e| e.into_inner());
    if let Some((.., before)) = read.as_ref().filter(|r| (&r.0, r.1, r.2) == (&log, at, size)) {
        return (ended, before.clone());
    }
    let (mut from, mut line) = (std::io::BufReader::with_capacity(256 << 10, file), Vec::new());
    while from.read_until(b'\n', &mut line).is_ok_and(|n| n > 0) {
        said.extend(said_of(&String::from_utf8_lossy(&line)));
        line.clear();
    }
    *read = Some((log, at, size, said.clone()));
    (ended, said)
}

/// The words of both engines (`mods.rs` of each: `load_mod`, `load_with` and `load_mfg`; `load_mods`), as `tracing`
/// writes them: the message, then its fields.
fn said_of(line: &str) -> Option<(String, Last)> {
    const WORDS: [(&str, &str, &str); 6] = [
        (": MFG Unlocker loaded (", "loaded", ""),
        (": MFG Unlocker failed to load", "failed", " error="),
        (": mod loaded mod_name=", "loaded", ""),
        (": mod failed to load", "failed", " error="),
        (": mod left to its plugin host mod_name=", "left", " host="),
        (": plugin left to delegated host", "left", " host="),
    ];
    let line = crate::logscan::plain(line.trim_end());
    let (rest, state, end) = WORDS.iter().find_map(|(words, state, end)| Some((line.split_once(words)?.1, *state, *end)))?;
    let (why, path) = rest.split_once(" path=")?;
    let (path, more) = if end.is_empty() { (path, "") } else { path.rsplit_once(end)? };
    let leaf = |p: &str| p.rsplit(['/', '\\']).next().unwrap_or_default().to_string();
    let last = match state {
        // (Native says more of its 126 since 3.2.0, `why_not` of its `mods.rs`: which are missing, or that it is no library
        // for this PC, which is 193.)
        "failed" => {
            let needs = why.strip_prefix(": it needs ").and_then(|w| w.split_once(", not found on this PC")).map_or("", |w| w.0).into();
            let error = if why.starts_with(": the file is damaged") { 193 } else { more.parse().ok()? };
            Last { state, file: leaf(path), error, needs }
        }
        "left" => Last { state, file: leaf(more), ..Last::default() },
        _ => Last { state, ..Last::default() },
    };
    // Native writes `<user>` for the name of the profile's folder (`masked.rs` of its core); no real name has a `<`.
    let profile = std::env::var("USERPROFILE").unwrap_or_default();
    let user = profile.trim_end_matches(['/', '\\']).rsplit(['/', '\\']).next().unwrap_or_default();
    Some((key(Path::new(&path.replace("<user>", user))), last))
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::home::scratch::Scratch;
    use std::collections::BTreeMap;
    use std::io::Cursor;
    use std::os::windows::fs::OpenOptionsExt;

    /// The header of a library of this machine and kind, with something of its own after it.
    pub(super) fn dll(machine: u16, kind: u16, end: &str) -> Vec<u8> {
        let mut d = vec![0u8; 0x80 + 24];
        d[..2].copy_from_slice(b"MZ");
        d[0x3C] = 0x80;
        d[0x80..0x84].copy_from_slice(b"PE\0\0");
        d[0x84..0x86].copy_from_slice(&machine.to_le_bytes());
        d[0x96..0x98].copy_from_slice(&kind.to_le_bytes());
        d.extend(end.as_bytes());
        d
    }
    /// What is written under this name: a library for `.asi` and `.dll`, else the text.
    fn data(name: &str, text: &str) -> Vec<u8> {
        if library(name) { dll(0x8664, 0x2022, text) } else { text.into() }
    }
    fn zipped(entries: &[(&str, Vec<u8>)]) -> Vec<u8> {
        let mut z = zip::ZipWriter::new(Cursor::new(Vec::new()));
        for (name, data) in entries {
            z.start_file(*name, zip::write::SimpleFileOptions::default()).unwrap();
            z.write_all(data).unwrap();
        }
        z.finish().unwrap().into_inner()
    }
    pub(super) fn put_file(path: &Path, bytes: &[u8]) -> PathBuf {
        fs::create_dir_all(path.parent().unwrap()).unwrap();
        fs::write(path, bytes).unwrap();
        path.into()
    }
    /// A ZIP in the downloads with these files and texts.
    fn zip_of(home: &Home, name: &str, entries: &[(&str, &str)]) -> PathBuf {
        let entries: Vec<_> = entries.iter().map(|(n, t)| (*n, data(n, t))).collect();
        put_file(&home.root.join("downloads").join(name), &zipped(&entries))
    }
    /// The same as files in a folder of the downloads.
    fn folder_of(home: &Home, name: &str, entries: &[(&str, &str)]) -> PathBuf {
        let dir = home.root.join("downloads").join(name);
        entries.iter().for_each(|(n, t)| drop(put_file(&dir.join(n), &data(n, t))));
        dir
    }
    fn mod_file(home: &Home, name: &str, text: &str) {
        put_file(&home.mods().join(name), &data(name.trim_end_matches(OFF), text));
    }
    pub(super) fn read_mod(home: &Home, name: &str) -> Vec<u8> {
        fs::read(home.mods().join(name)).unwrap_or_else(|e| panic!("{name}: {e}"))
    }
    /// Every file and every folder below `dir`.
    fn tree(dir: &Path) -> BTreeMap<String, Vec<u8>> {
        let mut all = BTreeMap::new();
        let mut todo = vec![dir.to_path_buf()];
        while let Some(d) = todo.pop() {
            for e in fs::read_dir(d).into_iter().flatten().flatten() {
                let name = e.path().strip_prefix(dir).unwrap().display().to_string().replace('\\', "/");
                if e.path().is_dir() {
                    all.insert(format!("{name}/"), Vec::new());
                    todo.push(e.path());
                } else {
                    all.insert(name, fs::read(e.path()).unwrap());
                }
            }
        }
        all
    }
    pub(super) fn names(dir: &Path) -> Vec<String> {
        tree(dir).into_keys().filter(|n| !n.ends_with('/')).collect()
    }
    fn added(home: &Home, path: &Path) -> Added {
        add(home, &[path.into()], "", false, false).unwrap()
    }
    fn row(home: &Home, name: &str) -> Row {
        list(home).mods.into_iter().find(|m| m.name == name).unwrap_or_else(|| panic!("{name}"))
    }
    fn junction(link: &Path, to: &Path) {
        use std::os::windows::process::CommandExt;
        let done = std::process::Command::new("cmd").args(["/c", "mklink", "/J"]).arg(link).arg(to).creation_flags(0x0800_0000).output().unwrap();
        assert!(done.status.success(), "{done:?}");
        assert!(fs::symlink_metadata(link).unwrap().file_type().is_symlink());
    }

    #[test]
    fn a_zip_with_a_folder_around_it_goes_in_with_all_the_mod_has() {
        let s = Scratch::new("add-zip");
        let home = &s.0;
        let zip = zip_of(home, "Trainer 1.2.zip", &[("Pack/readme.txt", "x"), ("Pack/setup.exe", "x"), ("Pack/Mod/Trainer.asi", "1"), ("Pack/Mod/keys of mine.ini", "k=1"), (r"Pack\Mod\data\deep\x.bin", "b"), ("Pack/Mod/data/run.PS1", "x")]);
        let before = tree(&home.root);
        let said = look(home, std::slice::from_ref(&zip), "").unwrap();
        assert_eq!(tree(&home.root), before, "looking writes nothing");
        assert_eq!((said.name.as_str(), said.outside, said.loader), ("Trainer 1.2", 1, false));
        assert_eq!(said.files, ["Trainer.asi", "data/deep/x.bin", "keys of mine.ini"]);
        assert_eq!(said.skipped.iter().map(|s| (s.file.as_str(), s.why)).collect::<Vec<_>>(), [("Pack/setup.exe", "program"), ("Pack/Mod/data/run.PS1", "program")]);
        let done = added(home, &zip);
        assert_eq!((done.look, done.backup.as_str()), (said, ""));
        assert_eq!(names(&home.mods()), ["Trainer.asi", "data/deep/x.bin", "keys of mine.ini"]);
        assert_eq!(read_mod(home, "Trainer.asi"), data("a.asi", "1"));
        let row = row(home, "Trainer 1.2");
        assert!(row.on && row.id == done.id && row.missing.is_empty() && row.last == Last::default() && row.added > 0);
        assert!(!home.root.join("backups").exists());
    }

    #[test]
    fn a_folder_and_loose_files_go_in_as_one_mod() {
        let s = Scratch::new("add-loose");
        let home = &s.0;
        let dir = folder_of(home, "My Mod", &[("bin/menu.dll", "1"), ("bin/other.cfg", "c"), ("notes.md", "x")]);
        assert_eq!(added(home, &dir).look.name, "My Mod");
        let loose = folder_of(home, "loose", &[("helper.dll", "h"), ("Fly.asi", "f"), ("whatever.ini", "i"), ("Fly/data.bin", "d")]);
        let paths = ["helper.dll", "Fly.asi", "whatever.ini", "Fly"].map(|n| loose.join(n));
        let done = add(home, &paths, "", false, false).unwrap();
        assert_eq!((done.look.name.as_str(), done.look.files.len()), ("Fly", 4));
        assert_eq!(names(&home.mods()), ["Fly.asi", "Fly/data.bin", "helper.dll", "menu.dll", "other.cfg", "whatever.ini"]);
        assert_eq!(list(home).mods.len(), 2);
        assert_ne!(list(home).mods[0].id, list(home).mods[1].id, "also in the same second");
    }

    #[test]
    fn several_folders_that_could_be_it_are_asked_about() {
        let s = Scratch::new("add-choose");
        let home = &s.0;
        let zip = zip_of(home, "both.zip", &[("both/easy/a.asi", "e"), ("both/hard/a.asi", "h"), ("both/hard/more/b.asi", "h"), ("both/Easy/x.ini", "x"), ("__MACOSX/both/._a.asi", "x")]);
        let said = look(home, std::slice::from_ref(&zip), "").unwrap();
        assert_eq!((said.bases, said.files.len()), (vec!["both/easy".to_string(), "both/hard".into()], 0));
        for base in ["", "both", "both/hard/more", "../x"] {
            assert_eq!(add(home, std::slice::from_ref(&zip), base, true, false), Err(Error::Choose), "{base}");
        }
        assert!(!home.mods().exists());
        assert_eq!(look(home, std::slice::from_ref(&zip), "both/easy").unwrap().files, ["a.asi", "x.ini"], "one folder whatever its case");
        assert_eq!(add(home, &[zip], "both/hard", false, false).unwrap().look.name, "hard");
        assert_eq!(names(&home.mods()), ["a.asi", "more/b.asi"]);
    }

    #[test]
    fn what_is_no_mod_says_why() {
        let s = Scratch::new("add-none");
        let home = &s.0;
        let no = |path: PathBuf| {
            let (said, did) = (look(home, std::slice::from_ref(&path), "").unwrap_err(), add(home, &[path], "", true, false).unwrap_err());
            assert_eq!(said, did);
            said
        };
        assert_eq!(no(zip_of(home, "a.zip", &[("readme.txt", "x"), ("setup.exe", "x")])), Error::None);
        assert_eq!(no(zip_of(home, "b.zip", &[("scripts/x.luau", "x")])), Error::Luau);
        assert_eq!(no(zip_of(home, "c.zip", &[("nvngx_dlss.dll", "x"), ("x/sl.interposer.dll", "x")])), Error::Nvidia);
        assert_eq!(no(folder_of(home, "d", &[("x.txt", "x")])), Error::None);
        assert_eq!(no(home.root.join("downloads/e.zip")), Error::Missing);
        for name in ["f.7z", "f.RAR"] {
            assert_eq!(no(put_file(&home.root.join("downloads").join(name), b"x")), Error::Archive);
        }
        assert!(matches!(no(put_file(&home.root.join("downloads/g.zip"), b"no zip")), Error::Zip(_)));
        assert_eq!(look(home, &[], ""), Err(Error::Missing));
        let (zip, asi) = (zip_of(home, "h.zip", &[("a.asi", "x")]), put_file(&home.root.join("downloads/b.asi"), &data("b.asi", "x")));
        assert_eq!(look(home, &[asi, zip], ""), Err(Error::Several));
        assert!(!home.mods().exists());
        mod_file(home, "own.asi", "x");
        assert_eq!(no(home.mods().join("own.asi")), Error::Inside);
        assert_eq!(no(home.mods()), Error::Inside);
        assert_eq!(no(home.root.clone()), Error::Inside);
    }

    #[test]
    fn nvidias_files_and_a_loader_of_its_own_are_told() {
        let s = Scratch::new("add-told");
        let zip = zip_of(&s.0, "a.zip", &[("m/XInput1_4.dll", "x"), ("m/nvngx_dlss.dll", "x"), ("m/plugins/p.asi", "x")]);
        let done = added(&s.0, &zip);
        assert!(done.look.loader);
        assert_eq!(done.look.skipped, [Skipped { file: "m/nvngx_dlss.dll".into(), why: "nvidia" }]);
        assert_eq!(names(&s.0.mods()), ["XInput1_4.dll", "plugins/p.asi"]);
    }

    #[test]
    fn a_zip_that_leaves_doubts_is_refused_whole() {
        let s = Scratch::new("add-doubts");
        let home = &s.0;
        let no = |bytes: Vec<u8>| {
            let zip = put_file(&home.root.join("downloads/doubt.zip"), &bytes);
            let (said, did) = (look(home, std::slice::from_ref(&zip), "").unwrap_err(), add(home, &[zip], "", true, false).unwrap_err());
            assert_eq!(said, did);
            said
        };
        let bad = [
            "../x.ini", r"d\..\..\x.ini", "a/../x.ini", "C:/x.ini", r"C:\x.ini", "C:x.ini", "/x.ini", r"\\server\share\x.ini", "a.asi:x", "CON", "d/NUL.asi", "nul .txt", "com1.ini", "LPT¹", "CONOUT$",
            "x.exe.", "x.exe ", "d./x", "d//x", "a\u{1}b", "a?b", "a|b",
        ];
        for name in bad {
            assert_eq!(no(zipped(&[("a.asi", data("a.asi", "x")), (name, b"x".to_vec())])), Error::Path(name.into()), "{name}");
        }
        assert_eq!(no(zipped(&[("a.asi", data("a.asi", "x")), (".suspect-1/x", b"x".to_vec())])), Error::Path(".suspect-1/x".into()));
        for name in ["CONFIG.ini", "command.txt", "COM10.ini", "./d/x", "ñ/日本.ini", ".hidden"] {
            assert!(safe(name).is_some(), "{name}");
        }
        assert_eq!(no(zipped(&[("m/a.asi", data("a.asi", "x")), ("M/A.ASI", data("a.asi", "y"))])), Error::Twice("M/A.ASI".into()));
        // The very same name, of which a reader shows one.
        let mut twice = zipped(&[("a.asi", data("a.asi", "x")), ("z.asi", data("z.asi", "y"))]);
        while let Some(at) = twice.windows(5).position(|w| w == b"z.asi") {
            twice[at] = b'a';
        }
        assert!(matches!(no(twice), Error::Twice(_)));
        let mut z = zip::ZipWriter::new(Cursor::new(Vec::new()));
        z.start_file("a.asi", zip::write::SimpleFileOptions::default()).unwrap();
        z.write_all(&data("a.asi", "x")).unwrap();
        z.add_symlink("data", r"C:\Windows", zip::write::SimpleFileOptions::default()).unwrap();
        assert_eq!(no(z.finish().unwrap().into_inner()), Error::Link("data".into()));
        // A file where a folder of another has to be.
        let zip = zip_of(home, "clash.zip", &[("a.asi", "x"), ("d", "x"), ("d/e", "x")]);
        assert!(matches!(add(home, &[zip], "", true, false), Err(Error::Write(_))));
        assert_eq!(tree(&home.mods()), BTreeMap::new(), "nothing is left of any of them");
    }

    /// The ZIP with the size that its two headers of `name` declare set to one byte.
    fn declares_one_byte(mut zip: Vec<u8>, name: &str) -> Vec<u8> {
        for (mark, size, at) in [(b"PK\x03\x04", 22, 30), (b"PK\x01\x02", 24, 46)] {
            let head = (0..zip.len()).find(|&i| zip[i..].starts_with(mark) && zip[i + at..].starts_with(name.as_bytes())).unwrap();
            zip[head + size..head + size + 4].copy_from_slice(&1u32.to_le_bytes());
        }
        zip
    }

    #[test]
    fn entries_and_bytes_are_counted_as_they_come() {
        let s = Scratch::new("add-most");
        let home = &s.0;
        let lies = declares_one_byte(zipped(&[("a.asi", data("a.asi", "x")), ("big.bin", vec![0; 3 << 20])]), "big.bin");
        let zip = put_file(&home.root.join("downloads/lies.zip"), &lies);
        assert!(matches!(add(home, std::slice::from_ref(&zip), "", true, false), Err(Error::Zip(_))), "it has more than it declares");
        // The limit, made small: what is declared (some 200 bytes) would pass.
        let mut given = open(home, &[zip]).unwrap();
        let (_, files) = choose(&given, "").unwrap();
        let stage = home.root.join("stage");
        fs::create_dir(&stage).unwrap();
        assert_eq!(read(&mut given, &files, Some(&stage), 1 << 20, &mut Vec::new()), Err(Error::Big));
        assert!(fs::metadata(stage.join("big.bin")).unwrap().len() <= 1 << 20);
        let whole = folder_of(home, "whole", &[("a.asi", "x"), ("b.bin", "12345678")]);
        let mut given = open(home, &[whole]).unwrap();
        let (_, files) = choose(&given, "").unwrap();
        let size = data("a.asi", "x").len() as u64 + 8;
        assert_eq!(read(&mut given, &files, None, size - 1, &mut Vec::new()), Err(Error::Big));
        assert_eq!(read(&mut given, &files, None, size, &mut Vec::new()).unwrap().0.len(), 2);
        assert_eq!((MOST, MOST_BYTES), (4_000, 2_147_483_648));
        let many = |n: usize| {
            let names: Vec<String> = (0..n - 1).map(|i| format!("d/{i}")).collect();
            zipped(&std::iter::once(("a.asi", data("a.asi", "x"))).chain(names.iter().map(|n| (n.as_str(), Vec::new()))).collect::<Vec<_>>())
        };
        let zip = put_file(&home.root.join("downloads/many.zip"), &many(MOST + 1));
        assert_eq!(add(home, std::slice::from_ref(&zip), "", true, false), Err(Error::Many));
        put_file(&zip, &many(MOST));
        assert_eq!(look(home, &[zip], "").unwrap().files.len(), MOST);
        let dir = folder_of(home, "many", &[("a.asi", "x")]);
        (0..MOST).for_each(|i| fs::write(dir.join(i.to_string()), "").unwrap());
        assert_eq!(look(home, &[dir], ""), Err(Error::Many));
        assert_eq!(tree(&home.mods()), BTreeMap::new());
    }

    #[test]
    fn a_library_that_no_engine_loads_is_refused_before_it_is_written() {
        let s = Scratch::new("add-kind");
        let home = &s.0;
        for (bytes, why) in [(dll(0x014C, 0x2022, ""), Error::NotX64("m.dll".into())), (dll(0x8664, 0x0022, ""), Error::NotDll("m.dll".into())), (b"text".to_vec(), Error::NotDll("m.dll".into())), (vec![], Error::NotDll("m.dll".into()))] {
            let zip = put_file(&home.root.join("downloads/k.zip"), &zipped(&[("m.dll", bytes)]));
            assert_eq!(look(home, std::slice::from_ref(&zip), ""), Err(why.clone()));
            let mut given = open(home, std::slice::from_ref(&zip)).unwrap();
            assert_eq!(read(&mut given, &[("m.dll".into(), 0)], Some(&home.root.join("stage")), MOST_BYTES, &mut Vec::new()), Err(why.clone()), "before anything is written: that folder is not even there");
            assert_eq!(add(home, &[zip], "", true, false), Err(why));
        }
        // One that no engine loads may be of another kind: it is in a folder of the mod's.
        let zip = put_file(&home.root.join("downloads/k.zip"), &zipped(&[("m.dll", data("m.dll", "")), ("net/x.dll", dll(0x014C, 0x2022, ""))]));
        added(home, &zip);
        assert_eq!(names(&home.mods()), ["m.dll", "net/x.dll"]);
    }

    #[test]
    fn a_new_version_replaces_and_keeps_what_the_player_set() {
        let s = Scratch::new("add-again");
        let home = &s.0;
        let first = zip_of(home, "mod-1.zip", &[("m.asi", "1"), ("mine.ini", "a=1"), ("same.json", "s"), ("plain.toml", "p1"), ("old/gone.bin", "g"), ("gone.cfg", "g"), ("set.cfg", "g")]);
        let id = added(home, &first).id;
        assert_eq!(added(home, &first).backup, "", "the very same again changes nothing");
        mod_file(home, "mine.ini", "a=7");
        mod_file(home, "same.json", "changed");
        mod_file(home, "set.cfg", "changed");
        let second = zip_of(home, "mod-2.zip", &[("x/m.asi", "2"), ("x/mine.ini", "a=2"), ("x/same.json", "s"), ("x/plain.toml", "p2")]);
        let before = tree(&home.root);
        let said = look(home, std::slice::from_ref(&second), "").unwrap();
        assert_eq!(said.kept, ["mine.ini", "same.json"]);
        assert_eq!(said.replaces.iter().map(|r| r.file.as_str()).collect::<Vec<_>>(), ["m.asi", "plain.toml", "gone.cfg", "old/gone.bin"]);
        assert!(said.replaces.iter().all(|r| r.of == "mod-1"));
        assert_eq!(add(home, std::slice::from_ref(&second), "", false, false), Err(Error::Replace(["m.asi", "plain.toml", "gone.cfg", "old/gone.bin"].map(String::from).to_vec())));
        assert_eq!(tree(&home.root), before, "not agreed to: nothing is done");
        let done = add(home, std::slice::from_ref(&second), "", true, false).unwrap();
        assert_eq!((&done.id, &done.look), (&id, &said));
        assert_eq!(names(&home.mods()), ["m.asi", "mine.ini", "mine.ini.new", "plain.toml", "same.json", "set.cfg"]);
        assert_eq!((read_mod(home, "m.asi"), read_mod(home, "mine.ini"), read_mod(home, "mine.ini.new"), read_mod(home, "plain.toml")), (data("m.asi", "2"), b"a=7".to_vec(), b"a=2".to_vec(), b"p2".to_vec()));
        let kept = PathBuf::from(&done.backup);
        assert_eq!(names(&kept), ["gone.cfg", "m.asi", "old/gone.bin", "plain.toml"]);
        assert_eq!(fs::read(kept.join("m.asi")).unwrap(), data("m.asi", "1"));
        assert_eq!(list(home).mods.len(), 1);
        // The player took over the new settings by hand and let the copy go: nothing is missing.
        fs::remove_file(home.mods().join("mine.ini.new")).unwrap();
        assert!(row(home, "mod-2").missing.is_empty());
        // The next one: what was kept is still the player's, and an older copy beside it is not lost.
        put_file(&home.mods().join("mine.ini.new"), b"something");
        let third = zip_of(home, "mod-3.zip", &[("m.asi", "2"), ("mine.ini", "a=3"), ("plain.toml", "p2"), ("same.json", "s")]);
        let done = add(home, &[third], "", false, false).unwrap();
        assert_eq!(names(Path::new(&done.backup)), ["mine.ini.new"]);
        assert_eq!((read_mod(home, "mine.ini"), read_mod(home, "mine.ini.new"), read_mod(home, "set.cfg")), (b"a=7".to_vec(), b"a=3".to_vec(), b"changed".to_vec()));
    }

    #[test]
    fn a_new_version_of_one_that_was_off_goes_in_on() {
        let s = Scratch::new("add-off");
        let home = &s.0;
        let id = added(home, &zip_of(home, "m.zip", &[("m.asi", "1")])).id;
        set(home, &id, false, false).unwrap();
        assert_eq!(names(&home.mods()), ["m.asi.disabled"]);
        let second = zip_of(home, "m.zip", &[("m.asi", "2")]);
        assert_eq!(add(home, std::slice::from_ref(&second), "", false, false), Err(Error::Replace(vec!["m.asi.disabled".into()])));
        let done = add(home, &[second], "", true, false).unwrap();
        assert_eq!((names(&home.mods()), names(Path::new(&done.backup))), (vec!["m.asi".to_string()], vec!["m.asi.disabled".to_string()]));
        assert!(row(home, "m").on);
    }

    #[test]
    fn a_file_of_another_mod_is_shared_or_asked_about() {
        let s = Scratch::new("add-shared");
        let home = &s.0;
        let a = added(home, &zip_of(home, "a.zip", &[("a.asi", "a"), ("ViceHook.dll", "1"), ("set.ini", "a")])).id;
        let b = added(home, &zip_of(home, "b.zip", &[("b.asi", "b"), ("vicehook.dll", "1")])).id;
        let other = zip_of(home, "c.zip", &[("c.asi", "c"), ("ViceHook.dll", "2"), ("set.ini", "c")]);
        let said = look(home, std::slice::from_ref(&other), "").unwrap();
        assert_eq!(said.replaces, [Replaced { file: "ViceHook.dll".into(), of: "a".into() }, Replaced { file: "set.ini".into(), of: "a".into() }]);
        assert!(matches!(add(home, std::slice::from_ref(&other), "", false, false), Err(Error::Replace(_))));
        assert_eq!(read_mod(home, "ViceHook.dll"), data("x.dll", "1"));
        // Off one by one: the host stays on for whoever is on, and goes with the last.
        assert_eq!(set(home, &a, false, false).unwrap(), ["ViceHook.dll"]);
        assert_eq!((row(home, "a").on, row(home, "b").on), (false, true));
        assert_eq!(set(home, &b, false, false).unwrap(), [""; 0]);
        assert_eq!(names(&home.mods()), ["a.asi.disabled", "b.asi.disabled", "set.ini", "vicehook.dll.disabled"]);
        assert_eq!(set(home, &a, true, false).unwrap(), [""; 0]);
        assert_eq!((row(home, "a").on, row(home, "b").on), (true, false));
        // One goes for good: what the other has too stays, off as that is.
        let to = remove(home, &a, false).unwrap();
        assert_eq!(names(Path::new(&to)), ["a.asi", "set.ini"]);
        assert_eq!(names(&home.mods()), ["ViceHook.dll.disabled", "b.asi.disabled"]);
        assert!(!row(home, "b").on);
        // Agreed to: the one before is in the backups, and both have the new one.
        set(home, &b, true, false).unwrap();
        let done = add(home, &[other], "", true, false).unwrap();
        assert_eq!(names(Path::new(&done.backup)), ["ViceHook.dll"]);
        remove(home, &done.id, false).unwrap();
        assert_eq!((names(&home.mods()), read_mod(home, "ViceHook.dll")), (vec!["ViceHook.dll".to_string(), "b.asi".into()], data("x.dll", "2")));
    }

    #[test]
    fn a_mod_with_only_shared_libraries_does_not_go_off_alone() {
        let s = Scratch::new("add-only-shared");
        let home = &s.0;
        let host = added(home, &zip_of(home, "host.zip", &[("ViceHook.dll", "1")])).id;
        added(home, &zip_of(home, "b.zip", &[("b.asi", "b"), ("ViceHook.dll", "1")]));
        assert_eq!(list(home).mods.len(), 2);
        assert_eq!(set(home, &host, false, false), Err(Error::Shared(vec!["ViceHook.dll".into()])));
    }

    #[test]
    fn what_fails_in_the_middle_is_undone_whole() {
        let s = Scratch::new("add-undone");
        let home = &s.0;
        added(home, &zip_of(home, "m.zip", &[("a.asi", "1"), ("d/x.bin", "1"), ("z.dll", "1")]));
        fs::create_dir_all(home.mods().join("empty")).unwrap();
        let next = zip_of(home, "n.zip", &[("a.asi", "2"), ("d/x.bin", "2"), ("new/y.bin", "2"), ("z.dll", "2")]);
        // The last of the files to replace is held by another program.
        let before = tree(&home.root);
        let held = fs::OpenOptions::new().read(true).share_mode(1).open(home.mods().join("z.dll")).unwrap();
        assert!(matches!(add(home, std::slice::from_ref(&next), "", true, false), Err(Error::Write(_))));
        drop(held);
        assert_eq!(tree(&home.root), before);
        // The note cannot be written, with everything moved already.
        let (note, aside) = (note_file(home), home.root.join("aside"));
        fs::rename(&note, &aside).unwrap();
        fs::create_dir(&note).unwrap();
        assert!(matches!(add(home, std::slice::from_ref(&next), "", true, false), Err(Error::Write(_))));
        fs::remove_dir(&note).unwrap();
        fs::rename(&aside, &note).unwrap();
        assert_eq!(tree(&home.root), before);
        let read_only = |on: bool| {
            let mut may = fs::metadata(&note).unwrap().permissions();
            may.set_readonly(on);
            fs::set_permissions(&note, may).unwrap();
        };
        read_only(true);
        assert!(matches!(add(home, std::slice::from_ref(&next), "", true, false), Err(Error::Write(_))));
        let id = list(home).mods[0].id.clone();
        assert!(matches!(remove(home, &id, false), Err(Error::Write(_))));
        read_only(false);
        assert_eq!(tree(&home.root), before, "what was replaced is back too");
        assert!(add(home, &[next], "", true, false).is_ok());
    }

    #[test]
    fn what_cannot_be_put_back_is_told() {
        let s = Scratch::new("add-half");
        let home = &s.0;
        let (from, to) = (home.mods().join("a.asi"), home.root.join("backups/x/a.asi"));
        mod_file(home, "a.asi", "1");
        let mut moves = Moves(home, Vec::new());
        moves.go(from, to.clone()).unwrap();
        mod_file(home, "a.asi", "somebody else's");
        assert_eq!(moves.end::<()>(Err(Error::Big)), Err(Error::Half("mods_big".into())));
        assert_eq!((fs::read(to).unwrap(), read_mod(home, "a.asi")), (data("a.asi", "1"), data("a.asi", "somebody else's")));
    }

    #[test]
    fn the_switch_goes_over_nothing() {
        let s = Scratch::new("mods-switch");
        let home = &s.0;
        let id = added(home, &zip_of(home, "m.zip", &[("a.asi", "1"), ("b.dll", "1"), ("sub/c.dll", "1")])).id;
        mod_file(home, "b.dll.disabled", "the player's");
        let before = tree(&home.root);
        assert_eq!(set(home, &id, false, false), Err(Error::Taken("b.dll.disabled".into())));
        assert_eq!(tree(&home.root), before, "nor half of it");
        fs::remove_file(home.mods().join("b.dll.disabled")).unwrap();
        set(home, &id, false, false).unwrap();
        assert_eq!(names(&home.mods()), ["a.asi.disabled", "b.dll.disabled", "sub/c.dll"]);
        assert!(!row(home, "m").on && row(home, "m").missing.is_empty());
        set(home, &id, false, false).unwrap();
        set(home, &id, true, false).unwrap();
        assert_eq!(names(&home.mods()), ["a.asi", "b.dll", "sub/c.dll"]);
        // One put there by hand, by the id of the list alone.
        mod_file(home, "Own.asi", "o");
        assert_eq!((row(home, "Own.asi").id.as_str(), row(home, "Own.asi").added), ("own.asi", 0));
        set(home, "own.asi", false, false).unwrap();
        assert!(home.mods().join("Own.asi.disabled").is_file() && !row(home, "Own.asi").on);
        for id in ["", "other.asi", "sub/c.dll", r"..\launcher\mods.json", "Own.asi.disabled"] {
            assert_eq!(set(home, id, true, false), Err(Error::Unknown), "{id}");
            assert_eq!(remove(home, id, false), Err(Error::Unknown), "{id}");
        }
    }

    #[test]
    fn what_is_taken_out_is_in_the_backups() {
        let s = Scratch::new("mods-remove");
        let home = &s.0;
        let id = added(home, &zip_of(home, "m.zip", &[("a.asi", "1"), ("b.dll", "1"), ("a.ini", "x"), ("d/e/f.bin", "f")])).id;
        mod_file(home, "a.ini", "the player's");
        mod_file(home, "d/log.txt", "written by the mod");
        mod_file(home, "own.dll", "o");
        set(home, &id, false, false).unwrap();
        let to = PathBuf::from(remove(home, &id, false).unwrap());
        assert!(to.starts_with(home.root.join("backups")) && to.file_name().unwrap().to_string_lossy().starts_with("mods-"));
        assert_eq!(names(&to), ["a.asi", "a.ini", "b.dll", "d/e/f.bin"], "as they came, though it was off");
        assert_eq!(fs::read_to_string(to.join("a.ini")).unwrap(), "the player's");
        assert_eq!(tree(&home.mods()).into_keys().collect::<Vec<_>>(), ["d/", "d/log.txt", "own.dll"]);
        assert_eq!(remove(home, &id, false), Err(Error::Unknown));
        assert_eq!(names(Path::new(&remove(home, "own.dll", false).unwrap())), ["own.dll"]);
        assert!(list(home).mods.is_empty());
    }

    #[test]
    fn a_missing_file_is_told_and_not_written_again() {
        let s = Scratch::new("mods-missing");
        let home = &s.0;
        let id = added(home, &zip_of(home, "m.zip", &[("a.asi", "1"), ("d/x.bin", "1")])).id;
        fs::remove_file(home.mods().join("a.asi")).unwrap();
        let before = tree(&home.root);
        let row = row(home, "m");
        assert_eq!((row.on, row.missing), (false, vec!["a.asi".to_string()]));
        assert_eq!(set(home, &id, true, false), Err(Error::Gone("m".into())));
        assert_eq!(tree(&home.root), before);
        fs::remove_dir_all(home.mods()).unwrap();
        assert_eq!(remove(home, &id, false), Ok(String::new()), "its row can go");
        assert!(list(home).mods.is_empty());
    }

    #[test]
    fn a_lost_or_broken_note_leaves_the_mods_as_loose_ones() {
        let s = Scratch::new("mods-note");
        let home = &s.0;
        added(home, &zip_of(home, "m.zip", &[("a.asi", "1"), ("b.dll", "1"), ("a.ini", "x"), ("sub/c.dll", "1")]));
        let note = note_file(home);
        fs::write(&note, "{ broken").unwrap();
        let before = tree(&home.root);
        assert_eq!(list(home).mods.iter().map(|m| (m.id.as_str(), m.on)).collect::<Vec<_>>(), [("a.asi", true), ("b.dll", true)]);
        assert_eq!(tree(&home.root), before, "the list writes nothing");
        // The next one noted sets it aside. The settings there are not known to be the mod's own: they stay.
        mod_file(home, "a.ini", "the player's");
        let done = added(home, &zip_of(home, "m.zip", &[("a.asi", "1"), ("a.ini", "y")]));
        assert_eq!((done.look.kept, read_mod(home, "a.ini"), read_mod(home, "a.ini.new")), (vec!["a.ini".to_string()], b"the player's".to_vec(), b"y".to_vec()));
        assert!(names(&home.launcher()).iter().any(|n| n.starts_with("mods.broken-")));
        fs::remove_file(&note).unwrap();
        assert_eq!(list(home).mods.len(), 2);
        // A note that was changed leads nowhere else.
        fs::write(&note, r#"[{"id":"1","name":"x","files":[{"path":"../launcher/mods.json","sha256":""},{"path":"a.asi","sha256":""}]}]"#).unwrap();
        remove(home, "1", false).unwrap();
        assert!(note.is_file() && !home.mods().join("a.asi").exists());
        // One that cannot be read now is not taken for an empty one.
        fs::remove_file(&note).unwrap();
        fs::create_dir(&note).unwrap();
        assert!(matches!(set(home, "b.dll", false, false), Err(Error::Write(_))));
    }

    #[test]
    fn nothing_changes_while_the_game_is_open() {
        let s = Scratch::new("mods-playing");
        let home = &s.0;
        let zip = zip_of(home, "m.zip", &[("a.asi", "1")]);
        mod_file(home, "own.asi", "x");
        put_file(&home.versions().join("v2.4.0/mods/b.asi"), b"x");
        let before = tree(&home.root);
        assert_eq!(add(home, &[zip], "", true, true), Err(Error::Running));
        assert_eq!(set(home, "own.asi", false, true), Err(Error::Running));
        assert_eq!(remove(home, "own.asi", true), Err(Error::Running));
        assert_eq!(bring(home, "v2.4.0", true), Err(Error::Running));
        assert_eq!(tree(&home.root), before);
    }

    #[test]
    fn nothing_is_written_through_a_link() {
        let s = Scratch::new("mods-link");
        let home = &s.0;
        let away = home.root.join("elsewhere");
        put_file(&away.join("x.bin"), b"not of the mods");
        fs::create_dir_all(home.mods()).unwrap();
        junction(&home.mods().join("data"), &away);
        let zip = zip_of(home, "m.zip", &[("a.asi", "1"), ("data/x.bin", "1"), ("data/y.bin", "1")]);
        assert_eq!(look(home, std::slice::from_ref(&zip), ""), Err(Error::Link("data".into())));
        assert_eq!(add(home, std::slice::from_ref(&zip), "", true, false), Err(Error::Link("data".into())));
        assert_eq!((names(&away), names(&home.mods())), (vec!["x.bin".to_string()], vec!["data/x.bin".to_string()]));
        // The same in what is given.
        let given = folder_of(home, "given", &[("a.asi", "1")]);
        junction(&given.join("more"), &away);
        assert_eq!(add(home, &[given], "", true, false), Err(Error::Link("more".into())));
        // A folder that became a link later: its files are not the mod's.
        fs::remove_dir(home.mods().join("data")).unwrap();
        let id = added(home, &zip).id;
        fs::remove_dir_all(home.mods().join("data")).unwrap();
        junction(&home.mods().join("data"), &away);
        assert_eq!(remove(home, &id, false), Err(Error::Link("data".into())));
        assert_eq!(names(&away), ["x.bin"]);
        // `mods` itself may be one.
        let s = Scratch::new("mods-link-all");
        let home = &s.0;
        let far = home.root.join("far");
        fs::create_dir_all(&far).unwrap();
        junction(&home.mods(), &far);
        let id = added(home, &zip_of(home, "m.zip", &[("a.asi", "1"), ("d/x.bin", "1")])).id;
        assert_eq!(names(&far), ["a.asi", "d/x.bin"]);
        remove(home, &id, false).unwrap();
        assert!(tree(&far).is_empty() && fs::symlink_metadata(home.mods()).is_ok());
    }

    #[test]
    fn across_disks_the_original_goes_once_the_copy_is_whole() {
        let s = Scratch::new("mods-across");
        assert_eq!(std::io::Error::from_raw_os_error(17).kind(), std::io::ErrorKind::CrossesDevices, "what Windows says of a rename to another disk");
        let root = &s.0.root;
        put_file(&root.join("a/b/x"), b"1");
        across(&root.join("a"), &root.join("c")).unwrap();
        across(&root.join("c/b/x"), &root.join("y")).unwrap();
        assert_eq!(names(root), ["y"]);
        let held = fs::OpenOptions::new().read(true).share_mode(1).open(root.join("y")).unwrap();
        assert!(across(&root.join("y"), &root.join("z")).is_err());
        drop(held);
        assert_eq!(names(root), ["y"]);
    }

    #[test]
    fn a_stage_left_behind_goes() {
        let s = Scratch::new("mods-stage");
        let home = &s.0;
        let own = put_file(&home.mods().join(format!("{STAGE}{}/a.asi", std::process::id())), b"x");
        put_file(&home.mods().join(".suspect-1/a.asi"), b"another launcher's of now");
        added(home, &zip_of(home, "m.zip", &[("a.asi", "1")]));
        assert!(!own.exists() && names(&home.mods()) == [".suspect-1/a.asi", "a.asi"]);
    }

    #[test]
    fn the_mods_of_a_version_come_to_the_folder_that_stays() {
        let s = Scratch::new("mods-bring");
        let home = &s.0;
        let old = home.versions().join("v2.4.0/mods");
        for (name, text) in [
            ("a.asi", "1"), ("a.ini", "x"), ("A/d/x.bin", "x"), ("same.dll", "s"), ("clash.asi", "old"), ("clash.ini", "old"), ("clash/x", "old"), ("off.asi", "o"), ("notes.txt", "old"), ("later.dll.disabled", "l"),
            ("stream/vehicles/car.bin", "c"),
        ] {
            put_file(&old.join(name), &data(name, text));
        }
        for (name, text) in [("same.dll", "s"), ("clash.asi", "new"), ("off.asi.disabled", "o"), ("notes.txt", "new")] {
            mod_file(home, name, text);
        }
        put_file(&home.versions().join("v3.0.0/mods/readme.txt"), b"x");
        assert_eq!(list(home).elsewhere, [Elsewhere { tag: "v2.4.0".into(), mods: ["a.asi", "clash.asi", "off.asi", "same.dll"].map(String::from).to_vec() }]);
        for tag in ["", "..", "v9", r"v2.4.0\mods", "../versions/v2.4.0"] {
            assert_eq!(bring(home, tag, false), Err(Error::Tag), "{tag}");
        }
        assert_eq!(bring(home, "v3.0.0", false), Err(Error::None));
        let done = bring(home, "v2.4.0", false).unwrap();
        assert_eq!(done.moved, ["A/d/x.bin", "a.asi", "a.ini", "later.dll.disabled", "same.dll"]);
        assert_eq!(done.left, ["clash.asi", "clash.ini", "clash/x", "notes.txt", "off.asi"]);
        assert_eq!(names(&old), ["clash.asi", "clash.ini", "clash/x", "notes.txt", "off.asi", "stream/vehicles/car.bin"]);
        assert_eq!((read_mod(home, "clash.asi"), read_mod(home, "notes.txt")), (data("x.asi", "new"), b"new".to_vec()));
        assert_eq!(names(&home.root.join("backups")).iter().filter(|n| n.ends_with("same.dll")).count(), 1);
        assert!(row(home, "a.asi").on && !row(home, "later.dll").on);
        // One that fails leaves both folders as they were.
        for name in ["n1.asi", "n2.asi"] {
            put_file(&old.join(name), b"x");
        }
        let before = tree(&home.root);
        let held = fs::OpenOptions::new().read(true).share_mode(1).open(old.join("n2.asi")).unwrap();
        assert!(matches!(bring(home, "v2.4.0", false), Err(Error::Write(_))));
        drop(held);
        assert_eq!(tree(&home.root), before);
    }

    #[test]
    fn a_version_goes_only_once_its_mods_are_kept() {
        let s = Scratch::new("mods-keep");
        let home = &s.0;
        let dir = home.versions().join("v2.4.0");
        for name in ["suspect-classic.exe", "mods/a.asi", "mods/stream/car.bin", "plugins/p.asi", "scripts/s.luau", "community/setup.bin", "vise.ini"] {
            put_file(&dir.join(name), name.as_bytes());
        }
        assert_eq!(keep(home, r"..\launcher"), Err(Error::Tag));
        let before = tree(&home.root);
        let held = fs::OpenOptions::new().read(true).share_mode(1).open(dir.join("scripts/s.luau")).unwrap();
        assert!(matches!(keep(home, "v2.4.0"), Err(Error::Write(_))), "with an error the caller does not delete it");
        drop(held);
        assert_eq!(tree(&home.root), before, "and it is as it was");
        put_file(&home.root.join("backups"), b"a file where the folder has to be");
        assert!(matches!(keep(home, "v2.4.0"), Err(Error::Write(_))));
        fs::remove_file(home.root.join("backups")).unwrap();
        assert_eq!(tree(&home.root), before);
        let to = PathBuf::from(keep(home, "v2.4.0").unwrap());
        assert!(to.file_name().unwrap().to_string_lossy().starts_with("mods-v2.4.0-"));
        assert_eq!(names(&to), ["community/setup.bin", "mods/a.asi", "mods/stream/car.bin", "plugins/p.asi", "scripts/s.luau", "vise.ini"]);
        assert_eq!(names(&dir), ["suspect-classic.exe"]);
        assert_eq!(keep(home, "v2.4.0"), Ok(String::new()));
    }

    #[test]
    fn what_was_put_beside_the_program_is_kept_too() {
        let s = Scratch::new("mods-keep-beside");
        let home = &s.0;
        let dir = home.versions().join("v2.4.0");
        let ours = ["LICENSE", "SDL3.dll", "build-info.json", "dlss-nr-compat/nvngx_dlssnr.dll", "dlss/nvngx_dlss.dll", "suspect-install.json", "victory-suspect.exe"];
        let theirs = ["MiMod.asi", "OptiScaler.ini", "SpotifyRadio-install.json", "ViceHook.dll", "mfg/MFGUnlocker.dll", "mfg/winmm.dll.yours-1", "vise/x.bin", "winmm.dll", "xinput1_4.dll"];
        for name in ours.iter().chain(&theirs) {
            put_file(&dir.join(name), name.as_bytes());
        }
        let to = PathBuf::from(keep(home, "v2.4.0").unwrap());
        assert_eq!(names(&to), theirs);
        assert_eq!(names(&dir), ours);
    }

    #[test]
    fn a_library_the_player_had_is_not_taken_with_the_mod_that_brings_it_too() {
        let s = Scratch::new("mods-had");
        let home = &s.0;
        mod_file(home, "old.asi", "old");
        mod_file(home, "ViceHook.dll", "host");
        let id = added(home, &zip_of(home, "b.zip", &[("b.asi", "b"), ("ViceHook.dll", "host")])).id;
        set(home, &id, false, false).unwrap();
        assert_eq!((names(&home.mods()), row(home, "b").on), (["ViceHook.dll", "b.asi.disabled", "old.asi"].map(String::from).to_vec(), false));
        set(home, &id, true, false).unwrap();
        // A new version of it does not make it the mod's.
        let id = added(home, &zip_of(home, "b.zip", &[("b.asi", "b"), ("ViceHook.dll", "host"), ("b.txt", "x")])).id;
        remove(home, &id, false).unwrap();
        assert_eq!(names(&home.mods()), ["ViceHook.dll", "old.asi"]);
        // A mod that was put there by hand and is given again is one like any other.
        let id = added(home, &zip_of(home, "old.zip", &[("old.asi", "old")])).id;
        remove(home, &id, false).unwrap();
        assert_eq!(names(&home.mods()), ["ViceHook.dll"]);
    }

    #[test]
    fn both_names_of_a_library_go_when_it_is_taken_out() {
        let s = Scratch::new("mods-both-names");
        mod_file(&s.0, "c.asi", "new");
        mod_file(&s.0, "c.asi.disabled", "old");
        let to = PathBuf::from(remove(&s.0, "c.asi", false).unwrap());
        assert!(names(&s.0.mods()).is_empty() && list(&s.0).mods.is_empty());
        assert_eq!(names(&to), ["c.asi", "c.asi.disabled"]);
    }

    #[test]
    fn a_mod_is_brought_with_its_settings_or_not_at_all() {
        let s = Scratch::new("mods-bring-settings");
        let home = &s.0;
        let old = home.versions().join("v2.4.0/mods");
        for name in ["t.asi", "t.ini", "u.asi", "u.ini"] {
            put_file(&old.join(name), &data(name, "mine"));
        }
        mod_file(home, "t.ini", "of another");
        let done = bring(home, "v2.4.0", false).unwrap();
        assert_eq!((done.moved, done.left), (vec!["u.asi".to_string(), "u.ini".into()], vec!["t.asi".to_string(), "t.ini".into()]));
        // The folder of a version that is a link to the one in use has nothing to bring.
        let linked = home.versions().join("v2.3.0");
        fs::create_dir_all(&linked).unwrap();
        junction(&linked.join("mods"), &home.mods());
        assert_eq!(list(home).elsewhere.iter().map(|e| e.tag.as_str()).collect::<Vec<_>>(), ["v2.4.0"]);
    }

    #[test]
    fn a_pack_is_updated_and_the_mod_in_it_stays_its_own() {
        let s = Scratch::new("add-pack");
        let home = &s.0;
        added(home, &zip_of(home, "ViceHook.zip", &[("ViceHook.dll", "1")]));
        let pack = added(home, &zip_of(home, "Menu.zip", &[("ViceHook.dll", "1"), ("menu.dll", "1")])).id;
        let next = zip_of(home, "Menu 2.zip", &[("ViceHook.dll", "2"), ("menu.dll", "2")]);
        assert_eq!(add(home, &[next], "", true, false).unwrap().id, pack);
        assert_eq!(list(home).mods.iter().map(|m| m.name.as_str()).collect::<Vec<_>>(), ["ViceHook", "Menu 2"]);
        remove(home, &pack, false).unwrap();
        assert_eq!(read_mod(home, "ViceHook.dll"), data("x.dll", "2"));
    }

    #[test]
    fn a_library_that_comes_off_is_told_and_left_out() {
        let s = Scratch::new("add-comes-off");
        let home = &s.0;
        let done = added(home, &zip_of(home, "m.zip", &[("m/a.asi", "1"), ("m/b.asi.Disabled", "x"), ("m/sub/c.asi.disabled", "x")]));
        assert_eq!(done.look.skipped, [Skipped { file: "m/b.asi.Disabled".into(), why: "off" }]);
        assert_eq!(names(&home.mods()), ["a.asi", "sub/c.asi.disabled"]);
        assert_eq!(off_of("\u{f1}.disabled"), None);
        assert_eq!(off_of("\u{65e5}\u{672c}.asi.disabled"), Some("\u{65e5}\u{672c}.asi"));
    }

    #[test]
    fn folders_are_counted_and_not_too_deep() {
        let s = Scratch::new("add-folders");
        let home = &s.0;
        let deep = |n: usize| zip_of(home, "deep.zip", &[("a.asi", "1"), (&format!("{}x", "d/".repeat(n)), "x")]);
        assert_eq!(look(home, &[deep(DEEP - 1)], "").unwrap().files.len(), 2);
        assert!(matches!(look(home, &[deep(DEEP)], ""), Err(Error::Path(_))));
        // 200 files, each below 25 folders of its own: 5,000 folders.
        let all: Vec<String> = (0..200).map(|i| format!("{i}/{}x", "d/".repeat(24))).collect();
        let entries: Vec<_> = std::iter::once(("a.asi", "1")).chain(all.iter().map(|n| (n.as_str(), ""))).collect();
        assert_eq!(look(home, &[zip_of(home, "wide.zip", &entries)], ""), Err(Error::Many));
    }

    #[test]
    fn a_zip_with_very_many_ends_is_not_gone_through() {
        let s = Scratch::new("add-ends");
        let home = &s.0;
        // A list of 60,000 whose last one is broken, and 20,000 ends that each point to it.
        let mut zip = vec![0u8; 4];
        for _ in 0..59_999 {
            let mut head = [0u8; 46];
            head[..4].copy_from_slice(b"PK\x01\x02");
            zip.extend(head);
        }
        zip.extend([0u8; 46]);
        for _ in 0..20_000 {
            zip.extend(b"PK\x05\x06\0\0\0\0");
            zip.extend([60_000u16.to_le_bytes(), 60_000u16.to_le_bytes()].concat());
            zip.extend([0, 0, 0, 0, 4, 0, 0, 0, 0, 0]);
        }
        let zip = put_file(&home.root.join("downloads/ends.zip"), &zip);
        let began = std::time::Instant::now();
        assert!(matches!(look(home, &[zip], ""), Err(Error::Zip(_))));
        assert!(began.elapsed().as_secs() < 20, "{:?}", began.elapsed());
        // Names in UTF-8 that do not say so, as macOS writes them.
        let mut zip = zipped(&[("a.asi", data("a.asi", "1")), ("\u{f1}.ini", b"x".to_vec())]);
        for (mark, at) in [(b"PK\x03\x04", 6), (b"PK\x01\x02", 8)] {
            (0..zip.len() - 10).filter(|&i| zip[i..].starts_with(mark)).collect::<Vec<_>>().into_iter().for_each(|i| zip[i + at + 1] &= !8);
        }
        let zip = put_file(&home.root.join("downloads/mac.zip"), &zip);
        assert_eq!(look(home, &[zip], "").unwrap().files, ["a.asi", "\u{f1}.ini"]);
    }

    #[test]
    fn bringing_leaves_no_library_on_and_off_at_once() {
        let s = Scratch::new("mods-bring-both");
        let home = &s.0;
        let old = home.versions().join("v2.4.0/mods");
        for name in ["a.asi", "a.asi.disabled", "a.ini", "x.asi.disabled", "x.ini", "any.cfg", "run.bat"] {
            put_file(&old.join(name), &data(name, "old"));
        }
        mod_file(home, "x.asi", "new");
        let done = bring(home, "v2.4.0", false).unwrap();
        assert_eq!((done.moved, done.left), (["a.asi", "a.ini", "any.cfg"].map(String::from).to_vec(), ["a.asi.disabled", "run.bat", "x.asi.disabled", "x.ini"].map(String::from).to_vec()));
        for id in ["a.asi", "x.asi"] {
            set(home, id, false, false).unwrap();
        }
    }

    /// The lines as `tracing` writes them from the calls in both engines' `mods.rs`, with colours and without.
    #[test]
    fn the_last_run_says_what_loaded() {
        let s = Scratch::new("mods-last");
        let home = &s.0;
        for name in ["My Mod.asi", "bad.dll", "left.asi", "ViceHook.dll", "quiet.asi"] {
            mod_file(home, name, "x");
        }
        let at = |name: &str| home.mods().join(name).display().to_string();
        let classic = format!(
            "2026-12-27T01:00:00.000000Z  INFO victory_suspect::mods: mod loaded mod_name=My Mod path={}\n\
             Mod My Mod loaded ({}).\n\
             \x1b[2m2026-12-27T01:00:00.000000Z\x1b[0m \x1b[33m WARN\x1b[0m \x1b[2mvictory_suspect::mods\x1b[0m\x1b[2m:\x1b[0m mod failed to load \x1b[3mmod_name\x1b[0m\x1b[2m=\x1b[0mbad \x1b[3mpath\x1b[0m\x1b[2m=\x1b[0m{} \x1b[3merror\x1b[0m\x1b[2m=\x1b[0m126\r\n\
             2026-12-27T01:00:00.000000Z  INFO victory_suspect::mods: mod loaded mod_name=ViceHook path={}\n\
             2026-12-27T01:00:00.000000Z  INFO victory_suspect::mods: plugin left to delegated host path={} host={}\n\
             2026-12-27T01:00:00.000000Z  INFO victory_suspect::mods: mod loaded mod_name=quiet path=C:\\other\\mods\\quiet.asi\n",
            at("My Mod.asi"), at("My Mod.asi"), at("bad.dll"), at("ViceHook.dll"), at("left.asi"), at("ViceHook.dll")
        );
        let last = |name: &str| row(home, name).last;
        assert_eq!(last("My Mod.asi"), Last::default(), "no run yet");
        let runtime = put_file(&home.logs().join("20261227-010000-000-1-runtime.log"), classic.as_bytes());
        assert_eq!(last("My Mod.asi").state, "loaded");
        assert_eq!(last("bad.dll"), Last { state: "failed", file: "bad.dll".into(), error: 126, ..Last::default() });
        assert_eq!(last("left.asi"), Last { state: "left", file: "ViceHook.dll".into(), ..Last::default() });
        assert_eq!(last("quiet.asi"), Last::default(), "that was another folder's");
        // A later run of Native, whose log the launcher adds to its own; other logs are no runs.
        let profile = std::env::var("USERPROFILE").unwrap();
        let masked = |name: &str| at(name).replace(&profile, &format!("{}<user>", &profile[..=profile.rfind('\\').unwrap()]));
        // Where the temporary folder is not below the profile, as on GitHub's runners, those paths have nothing to
        // mask: so the name of the profile is tried by itself too.
        assert_eq!(
            said_of(r"x: mod loaded mod_name=a path=C:\Users\<user>\mods\a.asi").unwrap().0,
            key(Path::new(&format!(r"C:\Users\{}\mods\a.asi", &profile[profile.rfind('\\').unwrap() + 1..])))
        );
        let native = format!(
            "steps done\n\
             2026-12-27T02:00:00.000000Z  INFO suspect_pc::mods: mods: folders read: {}\n\
             2026-12-27T02:00:00.000000Z  WARN suspect_pc::mods: mod failed to load mod_name=My Mod path={} error=193\n\
             2026-12-27T02:00:00.000000Z  INFO suspect_pc::mods: mod loaded mod_name=bad path={}\n\
             2026-12-27T02:00:00.000000Z  INFO suspect_pc::mods: mod left to its plugin host mod_name=left path={} host={}\n",
            home.mods().display(), masked("MY MOD.asi").replace("mods", "Mods"), masked("bad.dll"), masked("left.asi"), masked("ViceHook.dll")
        );
        let later = |path: &Path, s: u64| fs::File::options().append(true).open(path).unwrap().set_modified(std::time::SystemTime::now() + std::time::Duration::from_secs(s)).unwrap();
        let log = put_file(&home.logs().join("20261227-020000-000-1-native.log"), native.as_bytes());
        later(&log, 60);
        later(&put_file(&home.logs().join("20261227-030000-000-1-prepare.log"), b"x"), 90);
        assert_eq!(last("My Mod.asi"), Last { state: "failed", file: "MY MOD.asi".into(), error: 193, ..Last::default() });
        assert_eq!((last("bad.dll").state, last("left.asi").state, last("ViceHook.dll").state), ("loaded", "left", ""));
        // A run without mods says nothing of them, and one from before a mod was added was of another copy.
        later(&runtime, 120);
        put_file(&runtime, b"2026-12-27T03:00:00.000000Z  INFO x: nothing\n");
        later(&runtime, 120);
        assert_eq!(last("bad.dll"), Last::default());
        put_file(&runtime, classic.as_bytes());
        later(&runtime, 120);
        added(home, &zip_of(home, "one.zip", &[("My Mod.asi", "x"), ("bad.dll", "x")]));
        assert_eq!(last("one"), Last { state: "failed", file: "bad.dll".into(), error: 126, ..Last::default() }, "of a mod with several, the one that failed");
        let past = std::time::SystemTime::now() - std::time::Duration::from_secs(3600);
        for log in [&runtime, &log] {
            fs::File::options().append(true).open(log).unwrap().set_modified(past).unwrap();
        }
        assert_eq!(last("one"), Last::default());
    }

    /// The words of SUSPECT NATIVE since 3.2.0 for its 126.
    #[test]
    fn a_library_that_is_missing_is_named() {
        let said = |why: &str| said_of(&format!(r"2026-12-29T01:00:00.000000Z  WARN suspect_pc::mods: mod failed to load: {why} mod_name=a path=C:\mods\a.asi error=126")).unwrap().1;
        let failed = |error, needs: &str| Last { state: "failed", file: "a.asi".into(), error, needs: needs.into() };
        assert_eq!(said("it needs ViceHook.dll, d3dx9_43.dll, not found on this PC"), failed(126, "ViceHook.dll, d3dx9_43.dll"));
        assert_eq!(said("the file is damaged, or no 64-bit library"), failed(193, ""));
        assert_eq!(said("all it needs is there, but one of those files needs another one that is not"), failed(126, ""));
    }

    /// What the window gets: these names are its contract.
    #[test]
    fn the_window_gets_these_names() {
        let s = Scratch::new("mods-json");
        let home = &s.0;
        let done = serde_json::to_value(added(home, &zip_of(home, "m.zip", &[("a.asi", "1")]))).unwrap();
        let mut keys: Vec<_> = done.as_object().unwrap().keys().cloned().collect();
        keys.sort();
        assert_eq!(keys, ["backup", "bases", "files", "id", "kept", "loader", "name", "outside", "replaces", "skipped"]);
        let list = serde_json::to_value(list(home)).unwrap();
        assert_eq!(list["mods"][0]["last"], serde_json::json!({ "state": "", "file": "", "error": 0 }));
        assert_eq!(String::from(Error::Replace(vec!["a.asi".into(), "b.dll".into()])), "mods_replace:a.asi, b.dll");
        assert_eq!((Error::Big.code().as_str(), Error::Path("a:b".into()).code().as_str()), ("mods_big", "mods_path:a:b"));
    }

    #[test]
    fn vicehook_lua_mods_can_be_added_toggled_updated_and_removed() {
        let s = Scratch::new("mods-lua");
        let home = &s.0;
        let zip = zip_of(
            home,
            "better-driving-vodka-1.7.4.zip",
            &[
                ("scripts/betterdriving/main.lua", "print('v1')"),
                ("scripts/betterdriving/manifest.ini", "id = betterdriving\nname = Better Driving\nversion = 1.7.4\n"),
                ("scripts/betterdriving/README.md", "readme"),
            ],
        );
        let done = added(home, &zip);
        assert_eq!(look(home, &[zip.clone()], "").unwrap().name, "Better Driving");
        assert_eq!(done.look.name, "Better Driving");
        assert!(home.mods().join("scripts/betterdriving/main.lua").is_file());
        let rows = list(home).mods;
        assert_eq!(rows.len(), 1);
        assert_eq!((rows[0].name.as_str(), rows[0].on, rows[0].missing.is_empty()), ("Better Driving", true, true));

        // Turn off and back on.
        assert_eq!(set(home, &done.id, false, false).unwrap(), Vec::<String>::new());
        assert!(!home.mods().join("scripts/betterdriving/main.lua").exists());
        assert!(home.mods().join("scripts/betterdriving/main.lua.disabled").is_file());
        let rows = list(home).mods;
        assert_eq!((rows[0].on, rows[0].missing.is_empty()), (false, true));
        assert_eq!(set(home, &done.id, true, false).unwrap(), Vec::<String>::new());
        assert!(home.mods().join("scripts/betterdriving/main.lua").is_file());
        assert!(list(home).mods[0].on);

        // Update replaces the same mod entry (and metadata manifest.ini) without duplicating it.
        let zip2 = zip_of(
            home,
            "better-driving-vodka-1.8.0.zip",
            &[
                ("wrapped/scripts/betterdriving/main.lua", "print('v2')"),
                ("wrapped/scripts/betterdriving/manifest.ini", "id = betterdriving\nname = Better Driving\nversion = 1.8.0\n"),
            ],
        );
        let updated = add(home, &[zip2], "", true, false).unwrap();
        assert_eq!(updated.id, done.id);
        assert!(updated.look.kept.is_empty(), "manifest.ini is metadata, not user settings");
        assert_eq!(list(home).mods.len(), 1);

        // Remove backs up all files and cleans up the folder.
        let backup_dir = remove(home, &done.id, false).unwrap();
        assert!(!backup_dir.is_empty());
        assert!(list(home).mods.is_empty());
        assert!(!home.mods().join("scripts/betterdriving").exists());

        // Loose Lua script placed manually in mods/scripts/<id>/ is also visible and toggleable.
        put_file(&home.mods().join("scripts/betterdriving/main.lua"), b"print('loose')");
        put_file(&home.mods().join("scripts/betterdriving/manifest.ini"), b"; comment\nname = \"Better Driving\"\n[other]\nname = Ignored\n");
        let rows = list(home).mods;
        assert_eq!(rows.len(), 1);
        assert_eq!((rows[0].id.as_str(), rows[0].name.as_str(), rows[0].on), ("scripts/betterdriving", "Better Driving", true));
        assert_eq!(set(home, "scripts/betterdriving", false, false).unwrap(), Vec::<String>::new());
        assert!(!list(home).mods[0].on);
        assert!(!remove(home, "scripts/betterdriving", false).unwrap().is_empty());
        assert!(list(home).mods.is_empty());
    }
}
