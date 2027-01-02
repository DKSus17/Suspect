// SPDX-License-Identifier: GPL-3.0-or-later
//! "Look for DLSS 5 on this PC", for a version without it: the model file is NVIDIA's (or, for RTX 20 to 40, the openNR
//! build of it, which is made here where the version has what it takes), and many players already have it on the PC. This
//! looks in the few places where it usually is, takes only the file that is the pinned one by its size and SHA-256,
//! and copies it to where the engine looks. The original is never moved, changed or removed.
//! Nothing leaves the PC, and what is answered names a kind of place ("downloads"), never a path.

use super::{neural_model, place_pin, there, Pinned, NEURAL_MODEL};
use crate::dialect::{self, Dialect};
use crate::home::Home;
use serde::Serialize;
use sha2::{Digest, Sha256};
use std::io::{Read, Write};
use std::path::{Path, PathBuf};
use std::time::{Duration, Instant};

/// What the search came to. `what`: "made" ([`super::make_open`]), "placed", "already" (it was where the engine looks), "refused" (a file of that
/// name is there and is not the pinned one: `why` is "sha" (other bytes), "read" (it cannot be read to its end),
/// "size", or "nvidia" or "opennr" for the size of the other build of that name, the one this card does not use),
/// "failed" (a candidate could not be copied into the version's folder: `why` is "full" or "write") or "none".
/// `place`: the kind of place of the file taken, refused or not copied.
#[derive(Serialize, Debug, PartialEq, Clone, Copy)]
pub struct Found {
    pub what: &'static str,
    pub place: &'static str,
    pub why: &'static str,
    /// The openNR build was asked for, not NVIDIA's own model.
    pub open: bool,
    /// One of the [`Limits`] ended the search before every place was looked at: "none" and "refused" then do not
    /// say that the file is nowhere.
    pub cut: bool,
}

/// A folder to look in, and how many levels of folders below it.
#[derive(Debug, PartialEq)]
pub struct Root {
    pub place: &'static str,
    pub dir: PathBuf,
    pub depth: usize,
}

/// How far a search goes. What ends at one of them is said ([`Found::cut`]).
pub struct Limits {
    /// Names looked at, in all the places together.
    pub names: usize,
    /// The time spent looking at names.
    pub time: Duration,
    /// The time spent reading the lists of names of ZIP files, in all the places together. The list being read is
    /// read to its end. There is no limit of how many: a folder of downloads has many ZIP files, and which of them
    /// has the model is not known before its list is read.
    pub lists: Duration,
    /// Files of the pinned size that are copied and checked. That copy and check has no limit of time.
    pub tries: usize,
}

pub const LIMITS: Limits = Limits { names: 150_000, time: Duration::from_secs(5), lists: Duration::from_secs(5), tries: 4 };

/// Looks for NVIDIA's model (`open`: for the openNR build) for this version in the usual places of this PC.
pub fn find(home: &Home, version: &Path, open: bool) -> Result<Found, String> {
    if let Some(made) = made(version, open) {
        return Ok(made);
    }
    let p = if open { &super::OPENNR } else { &super::EXTRA[0] };
    look(version, p, open, &roots(home, version), &LIMITS)
}

/// Before any search: the openNR build a version can have without one.
fn made(version: &Path, open: bool) -> Option<Found> {
    (open && !super::open_model(version) && super::make_open(version) == Ok(true)).then_some(Found { what: "made", place: "", why: "", open, cut: false })
}

/// What the launcher does by itself: the same search and the same check. `quick`: only where a browser leaves a file
/// and where a player puts it, for when they come back to the window.
pub fn by_itself(home: &Home, version: &Path, open: bool, quick: bool) -> Result<Found, String> {
    if let Some(made) = made(version, open && !quick) {
        return Ok(made);
    }
    let p = if open { &super::OPENNR } else { &super::EXTRA[0] };
    let mut roots = roots(home, version);
    if quick {
        roots.retain(|r| ["downloads", "desktop"].contains(&r.place));
    }
    look(version, p, open, &roots, &LIMITS)
}

/// The file, the ZIP or the folder the player dropped on the window: only there, by the same check.
pub fn given(version: &Path, open: bool, path: &Path) -> Result<Found, String> {
    let p = if open { &super::OPENNR } else { &super::EXTRA[0] };
    look(version, p, open, &[Root { place: "given", dir: path.to_path_buf(), depth: 6 }], &LIMITS)
}

/// One search at a time: the button, the launcher's own and a dropped file write the same place. The one that waits
/// finds the model there.
static ONE: std::sync::Mutex<()> = std::sync::Mutex::new(());

fn look(version: &Path, p: &Pinned, open: bool, roots: &[Root], limits: &Limits) -> Result<Found, String> {
    let _one = ONE.lock().unwrap_or_else(|e| e.into_inner());
    let said = |what, place, why| Found { what, place, why, open, cut: false };
    let later = dialect::of(&crate::engine::noted(version)) == Dialect::Toml;
    let dest = version.join(p.name);
    if open {
        // Only an engine with `suspect.toml` has the openNR route.
        if !later {
            return Ok(said("none", "", ""));
        }
        if there(version, p) && crate::update::sha256_file(&dest).is_ok_and(|hash| hash == p.sha256) {
            return Ok(said("already", "", ""));
        }
    } else {
        // The pinned file an import left in `dlss` goes where a later engine looks.
        let _ = place_pin(version, p);
        if neural_model(version) {
            return Ok(said("already", "", ""));
        }
    }
    let mut left = Left { names: limits.names, time: limits.time, lists: limits.lists, tries: limits.tries, cut: false };
    // Both builds have one name: the size says which one a file that is not wanted here would be.
    let twin = if open { (super::EXTRA[0].size, "nvidia") } else { (super::OPENNR.size, "opennr") };
    // The version's folder cannot be written: the next candidate would fare the same, so the search ends and says so.
    let failed = |place, e: std::io::Error| said("failed", place, e.raw_os_error().map_or("write", full));
    let mut refused = None;
    for root in roots {
        for seen in walk(root, p, &mut left) {
            match take(&seen, p, twin, &dest, &mut left) {
                Ok(Taken::Good) => {
                    let placed = if open { Ok(()) } else { place_pin(version, p) };
                    return Ok(placed.map_or_else(|e| failed(root.place, e), |()| said("placed", root.place, "")));
                }
                Ok(Taken::Not(why)) => {
                    refused.get_or_insert((root.place, why));
                }
                Ok(Taken::Nothing) => {}
                Err(e) => return Ok(failed(root.place, e)),
            }
        }
    }
    Ok(Found { cut: left.cut, ..refused.map_or(said("none", "", ""), |(place, why)| said("refused", place, why)) })
}

/// Windows' `ERROR_DISK_FULL` and `ERROR_HANDLE_DISK_FULL`.
const DISK_FULL: i32 = 112;
const HANDLE_DISK_FULL: i32 = 39;

/// Which of the two a copy that could not be written is, by Windows' own number.
fn full(error: i32) -> &'static str {
    if matches!(error, DISK_FULL | HANDLE_DISK_FULL) { "full" } else { "write" }
}

/// What is left of the [`Limits`], and whether one of them left something not looked at.
struct Left {
    names: usize,
    time: Duration,
    lists: Duration,
    tries: usize,
    cut: bool,
}

enum Seen {
    /// A file of the model's name, and its size.
    File(PathBuf, u64),
    Zip(PathBuf),
}

const REPARSE_POINT: u32 = 0x400;
/// `FILE_ATTRIBUTE_OFFLINE`, `_RECALL_ON_OPEN` and `_RECALL_ON_DATA_ACCESS`: a file kept in the cloud, which reading
/// would download.
const NOT_HERE: u32 = 0x1000 | 0x4_0000 | 0x40_0000;

/// Words in the name of a ZIP file that say it may bring the model: those are opened before the others.
const HINTS: [&str; 6] = ["dlss", "nvngx", "remix", "streamline", "opennr", "nvidia"];

/// The files of the model's exact name under a root, down to its depth, and then its ZIP files: those whose name
/// says they may bring it first, and of each kind the newest first. No link is followed, and no ZIP is opened here.
fn walk(root: &Root, p: &Pinned, left: &mut Left) -> Vec<Seen> {
    use std::os::windows::fs::MetadataExt;
    let started = Instant::now();
    // One file the player gave: whatever its name, its size and its SHA-256 say what it is.
    if let Some(meta) = std::fs::metadata(&root.dir).ok().filter(|m| m.is_file()) {
        let zip = root.dir.extension().is_some_and(|e| e.eq_ignore_ascii_case("zip"));
        return vec![if zip { Seen::Zip(root.dir.clone()) } else { Seen::File(root.dir.clone(), meta.len()) }];
    }
    let (mut seen, mut zips) = (Vec::new(), Vec::new());
    let mut dirs = vec![(root.dir.clone(), root.depth)];
    'all: while let Some((dir, depth)) = dirs.pop() {
        // The root itself may be a link the player made; nothing below it is followed.
        for entry in std::fs::read_dir(&dir).into_iter().flatten().flatten() {
            if left.names == 0 || started.elapsed() >= left.time {
                left.cut = true;
                break 'all;
            }
            left.names -= 1;
            let Ok(meta) = entry.metadata() else { continue };
            let attributes = meta.file_attributes();
            if attributes & REPARSE_POINT != 0 {
                continue;
            }
            if meta.is_dir() {
                if depth > 0 {
                    dirs.push((entry.path(), depth - 1));
                }
                continue;
            }
            if attributes & NOT_HERE != 0 {
                continue;
            }
            let name = entry.file_name();
            let name = name.to_string_lossy();
            if name.eq_ignore_ascii_case(NEURAL_MODEL) {
                seen.push(Seen::File(entry.path(), meta.len()));
            } else if meta.len() >= p.size / 8 && name.get(name.len().saturating_sub(4)..).is_some_and(|end| end.eq_ignore_ascii_case(".zip")) {
                // (a ZIP much smaller than the model cannot hold it)
                let name = name.to_ascii_lowercase();
                let plain = !HINTS.iter().any(|hint| name.contains(hint));
                zips.push((plain, std::cmp::Reverse(meta.modified().unwrap_or(std::time::UNIX_EPOCH)), entry.path()));
            }
        }
    }
    left.time = left.time.saturating_sub(started.elapsed());
    zips.sort_by_key(|&(plain, newest, _)| (plain, newest));
    seen.extend(zips.into_iter().map(|(_, _, path)| Seen::Zip(path)));
    seen
}

enum Taken {
    Good,
    Not(&'static str),
    Nothing,
}

/// Copies a candidate of the pinned size beside `dest` while its SHA-256 is counted, and gives it the name only when
/// that is the pinned one. Anything else leaves nothing behind. A candidate that cannot be read is
/// refused as any other; the error is that of the version's folder, which could not be written.
fn take(seen: &Seen, p: &Pinned, twin: (u64, &'static str), dest: &Path, left: &mut Left) -> std::io::Result<Taken> {
    let other = |size: u64| Taken::Not(if size == twin.0 { twin.1 } else { "size" });
    let (mut zip, mut file, mut file_in_zip);
    let from: &mut dyn Read = match seen {
        Seen::File(path, size) => {
            if *size != p.size {
                return Ok(other(*size));
            }
            let Ok(opened) = std::fs::File::open(path) else { return Ok(Taken::Not("read")) };
            file = opened;
            &mut file
        }
        Seen::Zip(path) => {
            if left.lists.is_zero() {
                left.cut = true;
                return Ok(Taken::Nothing);
            }
            let started = Instant::now();
            let listed = std::fs::File::open(path).ok().and_then(|f| zip::ZipArchive::new(std::io::BufReader::new(f)).ok()).map(|mut zip| (named(&mut zip), zip));
            left.lists = left.lists.saturating_sub(started.elapsed());
            let Some((named, opened)) = listed else { return Ok(Taken::Nothing) };
            zip = opened;
            let Some(&(at, _)) = named.iter().find(|(_, size)| *size == p.size) else {
                return Ok(named.first().map_or(Taken::Nothing, |&(_, size)| other(size)));
            };
            let Ok(entry) = zip.by_index(at) else { return Ok(Taken::Not("read")) };
            file_in_zip = entry;
            &mut file_in_zip
        }
    };
    if left.tries == 0 {
        left.cut = true;
        return Ok(Taken::Nothing);
    }
    left.tries -= 1;
    let part = dest.with_extension("found.part");
    std::fs::create_dir_all(dest.parent().unwrap_or(dest))?;
    let done = match pour(&mut from.take(p.size + 1), &part) {
        Ok(Some(hash)) if hash == p.sha256 => std::fs::rename(&part, dest).map(|()| Taken::Good),
        Ok(Some(_)) => Ok(Taken::Not("sha")),
        Ok(None) => Ok(Taken::Not("read")),
        Err(e) => Err(e),
    };
    if !matches!(done, Ok(Taken::Good)) {
        let _ = std::fs::remove_file(&part);
    }
    done
}

/// The entries of a ZIP that have the model's name, each with its size. The names are those of the list the ZIP ends
/// with, already read; only an entry of the name is looked at in the ZIP itself, and no more than a few of them.
fn named<R: Read + std::io::Seek>(zip: &mut zip::ZipArchive<R>) -> Vec<(usize, u64)> {
    let of_the_name = |name: &str| name.rsplit(['/', '\\']).next().is_some_and(|n| n.eq_ignore_ascii_case(NEURAL_MODEL));
    let entries: Vec<usize> = (0..zip.len()).filter(|&i| zip.name_for_index(i).is_some_and(|name| of_the_name(name))).take(16).collect();
    entries.into_iter().filter_map(|i| zip.by_index_raw(i).ok().map(|f| (i, f.size()))).collect()
}

/// Writes what `from` gives to a new file. `Ok(Some)`: the SHA-256 of what was written. `Ok(None)`: `from` could not
/// be read to its end. `Err`: the new file could not be written.
fn pour(from: &mut dyn Read, to: &Path) -> std::io::Result<Option<String>> {
    let mut out = std::fs::File::create(to)?;
    let (mut hash, mut buf) = (Sha256::new(), vec![0u8; 1 << 20]);
    loop {
        let n = match from.read(&mut buf) {
            Ok(n) => n,
            Err(e) if e.kind() == std::io::ErrorKind::Interrupted => continue,
            Err(_) => return Ok(None),
        };
        if n == 0 {
            out.sync_all()?;
            return Ok(Some(hex::encode(hash.finalize())));
        }
        hash.update(&buf[..n]);
        out.write_all(&buf[..n])?;
    }
}

/// Where the file usually is, the likeliest first. No path of any one PC is written here: each comes from Windows'
/// own settings or from the lists the game stores keep. Only folders of this PC's own drives.
pub fn roots(home: &Home, version: &Path) -> Vec<Root> {
    use windows::Win32::System::Registry::{HKEY_CURRENT_USER, HKEY_LOCAL_MACHINE};
    let reg = |key, sub: &str, value: &str| crate::gpu::reg_string(key, sub, value).filter(|s| !s.is_empty()).map(|s| PathBuf::from(s.replace('/', "\\")));
    let var = |name: &str| std::env::var_os(name).map(PathBuf::from);
    let mut out: Vec<Root> = Vec::new();
    let mut add = |place, dir: PathBuf, depth| {
        if local(&dir) && dir.is_dir() && !out.iter().any(|r| r.dir == dir) {
            out.push(Root { place, dir, depth });
        }
    };
    // The other versions installed, the newest first: the engine's own folders and one level more.
    let mut others: Vec<PathBuf> = std::fs::read_dir(home.versions()).into_iter().flatten().flatten().map(|e| e.path()).filter(|p| p != version).collect();
    others.sort_by_cached_key(|dir| std::cmp::Reverse(crate::engine::version_key(&crate::engine::noted(dir).version)));
    for dir in others {
        add("version", dir, 2);
    }
    // Where a browser leaves it and where a player unpacks it (the folders may have been moved: Windows says where).
    const SHELL: &str = r"Software\Microsoft\Windows\CurrentVersion\Explorer\Shell Folders";
    for (place, value, name) in [("downloads", "{374DE290-123F-4565-9164-39C4925E467B}", "Downloads"), ("desktop", "Desktop", "Desktop"), ("documents", "Personal", "Documents")] {
        if let Some(dir) = reg(HKEY_CURRENT_USER, SHELL, value).filter(|p| p.is_dir()).or_else(|| var("USERPROFILE").map(|h| h.join(name))) {
            add(place, dir, 3);
        }
    }
    // The games of Steam (each library of its own list) and of Epic (each game of its own list) that bring the model.
    if let Some(steam) = reg(HKEY_CURRENT_USER, r"Software\Valve\Steam", "SteamPath").or_else(|| reg(HKEY_LOCAL_MACHINE, r"SOFTWARE\WOW6432Node\Valve\Steam", "InstallPath")) {
        let list = std::fs::read_to_string(steam.join("steamapps").join("libraryfolders.vdf")).unwrap_or_default();
        for library in std::iter::once(steam.clone()).chain(steam_libraries(&list)) {
            add("games", library.join("steamapps").join("common"), 4);
        }
    }
    let data = var("ProgramData");
    if let Some(data) = &data {
        let items = std::fs::read_dir(data.join("Epic").join("EpicGamesLauncher").join("Data").join("Manifests")).into_iter().flatten().flatten();
        for item in items.map(|e| e.path()).filter(|p| p.extension().is_some_and(|e| e == "item")).take(300) {
            let game = std::fs::metadata(&item).ok().filter(|m| m.len() < 1 << 20).and_then(|_| std::fs::read(&item).ok()).and_then(|b| serde_json::from_slice::<serde_json::Value>(&b).ok());
            if let Some(dir) = game.as_ref().and_then(|v| v["InstallLocation"].as_str()).filter(|s| !s.is_empty()) {
                add("games", PathBuf::from(dir), 3);
            }
        }
    }
    // NVIDIA's own programs.
    if let Some(programs) = var("ProgramFiles") {
        add("nvidia", programs.join("NVIDIA Corporation"), 5);
    }
    if let Some(data) = data {
        add("nvidia", data.join("NVIDIA"), 5);
    }
    // NVIDIA's driver as Windows keeps it, and as its installer unpacks it.
    if let Some(windows) = var("SystemRoot") {
        let store = windows.join("System32").join("DriverStore").join("FileRepository");
        for dir in std::fs::read_dir(&store).into_iter().flatten().flatten().filter(|e| e.file_name().to_string_lossy().to_ascii_lowercase().starts_with("nv")) {
            add("nvidia", dir.path(), 2);
        }
    }
    if let Some(drive) = var("SystemDrive") {
        add("nvidia", PathBuf::from(format!("{}\\NVIDIA", drive.display())), 6);
    }
    out
}

/// The libraries of Steam's `libraryfolders.vdf`: its `"path"` lines.
fn steam_libraries(list: &str) -> Vec<PathBuf> {
    list.lines()
        .filter_map(|line| line.trim().strip_prefix("\"path\""))
        .filter_map(|rest| rest.trim().strip_prefix('"')?.strip_suffix('"'))
        .map(|path| PathBuf::from(path.replace("\\\\", "\\")))
        .take(32)
        .collect()
}

/// A folder of a drive of this PC, by its letter, not one of the network.
fn local(dir: &Path) -> bool {
    use std::path::{Component, Prefix};
    use windows::core::HSTRING;
    use windows::Win32::Storage::FileSystem::GetDriveTypeW;
    const DRIVE_REMOTE: u32 = 4;
    let Some(Component::Prefix(prefix)) = dir.components().next() else { return false };
    let Prefix::Disk(letter) = prefix.kind() else { return false };
    // SAFETY: a null-terminated name of a drive's root, alive for the call.
    unsafe { GetDriveTypeW(&HSTRING::from(format!("{}:\\", letter as char))) != DRIVE_REMOTE }
}

#[cfg(test)]
mod tests {
    use super::super::{pin, EXTRA, OPENNR, OPENNR_FOLDER};
    use super::*;
    use crate::home::scratch::Scratch;

    /// SHA-256 of "abc".
    const ABC: &str = "ba7816bf8f01cfea414140de5dae2223b00361a396177a9cb410ff61f20015ad";
    const MODEL: Pinned = pin(NEURAL_MODEL, "dlss/nvngx_dlssnr.dll", 3, ABC);
    const OPEN: Pinned = pin(NEURAL_MODEL, "dlss-nr-compat/nvngx_dlssnr.dll", 3, ABC);
    const FAR: Limits = Limits { names: 1000, time: Duration::from_secs(30), lists: Duration::from_secs(30), tries: 4 };

    fn said(what: &'static str, place: &'static str, why: &'static str) -> Found {
        Found { what, place, why, open: false, cut: false }
    }
    /// The same, of a search that one of its limits ended.
    fn cut(what: &'static str, place: &'static str, why: &'static str) -> Result<Found, String> {
        Ok(Found { cut: true, ..said(what, place, why) })
    }
    fn file(path: PathBuf, text: &str) -> PathBuf {
        std::fs::create_dir_all(path.parent().unwrap()).unwrap();
        std::fs::write(&path, text).unwrap();
        path
    }
    fn root(place: &'static str, dir: &Path, depth: usize) -> Vec<Root> {
        vec![Root { place, dir: dir.to_path_buf(), depth }]
    }
    /// Every file under a folder, with what it has.
    fn all(dir: &Path) -> Vec<(PathBuf, Vec<u8>)> {
        let mut out = Vec::new();
        for e in std::fs::read_dir(dir).into_iter().flatten().flatten() {
            if e.path().is_dir() { out.extend(all(&e.path())) } else { out.push((e.path(), std::fs::read(e.path()).unwrap())) }
        }
        out.sort();
        out
    }

    #[test]
    fn the_pinned_file_is_found_and_copied_to_where_the_engine_looks() {
        let s = Scratch::new("find-placed");
        let (later, before, pc) = (s.0.root.join("v2.1.0"), s.0.root.join("v1.5.0"), s.0.root.join("pc"));
        let original = file(pc.join("Remix").join("runtime").join("NVNGX_DLSSNR.DLL"), "abc");
        file(pc.join("notes.txt"), "abc");
        let kept = all(&pc);
        assert_eq!(look(&later, &MODEL, false, &root("downloads", &pc, 3), &FAR), Ok(said("placed", "downloads", "")));
        assert_eq!(std::fs::read(later.join("dlss").join(NEURAL_MODEL)).unwrap(), b"abc");
        assert_eq!(std::fs::read(later.join("dlssnr/fp8").join(NEURAL_MODEL)).unwrap(), b"abc", "where an engine with suspect.toml looks");
        assert!(neural_model(&later));
        assert!(original.is_file() && all(&pc) == kept, "the player's files are as they were");
        // Asked again, it is there: nothing is looked for or written.
        assert_eq!(look(&later, &MODEL, false, &[], &FAR), Ok(said("already", "", "")));
        // An engine of before looks in `dlss`.
        assert_eq!(look(&before, &MODEL, false, &root("games", &pc, 2), &FAR), Ok(said("placed", "games", "")));
        assert!(neural_model(&before) && !before.join("dlssnr").exists());
        assert!(all(&s.0.root).iter().all(|(f, _)| f.extension().is_none_or(|e| e != "part")), "no part of a copy is left");
    }

    #[test]
    fn a_file_of_the_name_that_is_not_the_pinned_one_is_not_copied() {
        let s = Scratch::new("find-refused");
        let (version, pc) = (s.0.root.join("v2.1.0"), s.0.root.join("pc"));
        // The right name and size, other bytes.
        file(pc.join(NEURAL_MODEL), "abd");
        let kept = all(&pc);
        assert_eq!(look(&version, &MODEL, false, &root("desktop", &pc, 3), &FAR), Ok(said("refused", "desktop", "sha")));
        assert!(all(&version).is_empty() && !neural_model(&version), "{:?}", all(&version));
        // The right name, another size: not even read.
        file(pc.join(NEURAL_MODEL), "abcd");
        assert_eq!(look(&version, &MODEL, false, &root("documents", &pc, 3), &FAR), Ok(said("refused", "documents", "size")));
        assert!(all(&version).is_empty());
        // Another name with the right bytes is no candidate: only the exact name is.
        std::fs::rename(pc.join(NEURAL_MODEL), pc.join("nvngx_dlssnr (1).dll")).unwrap();
        file(pc.join("nvngx_dlssnr.dll.txt"), "abc");
        assert_eq!(look(&version, &MODEL, false, &root("downloads", &pc, 3), &FAR), Ok(said("none", "", "")));
        // The good one further on is taken, whatever was refused before it.
        file(pc.join("good").join(NEURAL_MODEL), "abc");
        file(pc.join(NEURAL_MODEL), "abd");
        let roots = [Root { place: "downloads", dir: pc.clone(), depth: 0 }, Root { place: "games", dir: pc.join("good"), depth: 0 }];
        assert_eq!(look(&version, &MODEL, false, &roots, &FAR), Ok(said("placed", "games", "")));
        assert_eq!(std::fs::read(pc.join(NEURAL_MODEL)).unwrap(), b"abd", "the refused file is left as it is");
        assert!(kept.len() == 1);
    }

    #[test]
    fn the_search_goes_no_deeper_and_no_longer_than_its_limits() {
        let s = Scratch::new("find-limits");
        let (version, pc) = (s.0.root.join("v2.1.0"), s.0.root.join("pc"));
        file(pc.join("a").join("b").join("c").join(NEURAL_MODEL), "abc");
        let none = Ok(said("none", "", ""));
        assert_eq!(look(&version, &MODEL, false, &root("downloads", &pc, 2), &FAR), none, "three folders down, two allowed");
        assert_eq!(look(&version, &MODEL, false, &root("downloads", &pc.join("a").join("b"), 0), &FAR), none, "no folder below the root");
        assert_eq!(look(&version, &MODEL, false, &root("downloads", &pc, 3), &Limits { names: 3, ..FAR }), cut("none", "", ""), "the fourth name is not looked at");
        assert_eq!(look(&version, &MODEL, false, &root("downloads", &pc, 3), &Limits { time: Duration::ZERO, ..FAR }), cut("none", "", ""), "no time left");
        assert_eq!(look(&version, &MODEL, false, &root("downloads", &pc, 3), &Limits { tries: 0, ..FAR }), cut("none", "", ""), "no file is copied to be checked");
        assert!(all(&version).is_empty());
        // The names looked at are counted over all the places together.
        let two = [Root { place: "desktop", dir: pc.join("a"), depth: 0 }, Root { place: "downloads", dir: pc.clone(), depth: 3 }];
        assert_eq!(look(&version, &MODEL, false, &two, &Limits { names: 4, ..FAR }), cut("none", "", ""));
        assert_eq!(look(&version, &MODEL, false, &root("downloads", &pc, 3), &Limits { names: 4, ..FAR }), Ok(said("placed", "downloads", "")));
        // What was refused before the end is still said, and that the search did not look at everything.
        let other = s.0.root.join("v2.2.0");
        file(pc.join(NEURAL_MODEL), "abd");
        assert_eq!(look(&other, &MODEL, false, &root("downloads", &pc, 3), &Limits { names: 2, ..FAR }), cut("refused", "downloads", "sha"));
    }

    #[test]
    fn no_link_is_followed() {
        let s = Scratch::new("find-link");
        let (version, pc, away) = (s.0.root.join("v2.1.0"), s.0.root.join("pc"), s.0.root.join("away"));
        file(away.join(NEURAL_MODEL), "abc");
        std::fs::create_dir_all(&pc).unwrap();
        // A junction needs no right that a player lacks.
        let made = std::process::Command::new("cmd").args(["/c", "mklink", "/J"]).arg(pc.join("link")).arg(&away).output().unwrap();
        assert!(made.status.success() && pc.join("link").join(NEURAL_MODEL).is_file(), "{made:?}");
        assert_eq!(look(&version, &MODEL, false, &root("downloads", &pc, 3), &FAR), Ok(said("none", "", "")));
        std::fs::remove_dir(pc.join("link")).unwrap();
        assert!(away.join(NEURAL_MODEL).is_file());
    }

    #[test]
    fn the_file_is_taken_from_a_zip_by_the_same_check() {
        use std::io::Write;
        let s = Scratch::new("find-zip");
        let (version, pc) = (s.0.root.join("v2.1.0"), s.0.root.join("pc"));
        std::fs::create_dir_all(&pc).unwrap();
        let pack = |name: &str, files: &[(&str, &str)]| {
            let mut w = zip::ZipWriter::new(std::fs::File::create(pc.join(name)).unwrap());
            for (entry, text) in files {
                w.start_file(*entry, zip::write::SimpleFileOptions::default()).unwrap();
                w.write_all(text.as_bytes()).unwrap();
            }
            w.finish().unwrap();
        };
        pack("other.zip", &[("readme.txt", "abc"), ("runtime/.trex_arm64/nvngx_dlssnr.dll", "abcd")]);
        assert_eq!(look(&version, &MODEL, false, &root("downloads", &pc, 1), &FAR), Ok(said("refused", "downloads", "size")));
        pack("bad.zip", &[("runtime/nvngx_dlssnr.dll", "abd")]);
        std::fs::remove_file(pc.join("other.zip")).unwrap();
        assert_eq!(look(&version, &MODEL, false, &root("downloads", &pc, 1), &FAR), Ok(said("refused", "downloads", "sha")));
        assert!(all(&version).is_empty());
        pack("remix.zip", &[("runtime/.trex_arm64/nvngx_dlssnr.dll", "abcd"), ("runtime/.trex/nvngx_dlssnr.dll", "abc")]);
        assert_eq!(look(&version, &MODEL, false, &root("downloads", &pc, 1), &Limits { lists: Duration::ZERO, ..FAR }), cut("none", "", ""), "no ZIP is opened");
        assert_eq!(look(&version, &MODEL, false, &root("downloads", &pc, 1), &FAR), Ok(said("placed", "downloads", "")));
        assert_eq!(std::fs::read(version.join("dlssnr/fp8").join(NEURAL_MODEL)).unwrap(), b"abc");
        assert_eq!(all(&pc).len(), 2, "the ZIP files stay");
    }

    /// A ZIP of its own whose entries are kept as they are, not compressed.
    fn stored(path: &Path, files: &[(&str, &str)]) {
        let mut w = zip::ZipWriter::new(std::fs::File::create(path).unwrap());
        for (entry, text) in files {
            w.start_file(*entry, zip::write::SimpleFileOptions::default().compression_method(zip::CompressionMethod::Stored)).unwrap();
            w.write_all(text.as_bytes()).unwrap();
        }
        w.finish().unwrap();
    }

    /// Downloads with many ZIP files of mods: the one that has the model is opened wherever it comes among them.
    #[test]
    fn the_zip_that_has_it_is_opened_among_many_others() {
        let s = Scratch::new("find-many-zips");
        let (version, pc) = (s.0.root.join("v2.1.0"), s.0.root.join("pc"));
        std::fs::create_dir_all(&pc).unwrap();
        for i in 0..13 {
            stored(&pc.join(format!("mod-{i:02}.zip")), &[("readme.txt", "abc")]);
        }
        stored(&pc.join("z-last.zip"), &[("runtime/.trex/nvngx_dlssnr.dll", "abc")]);
        assert_eq!(look(&version, &MODEL, false, &root("downloads", &pc, 1), &LIMITS), Ok(said("placed", "downloads", "")));
        assert_eq!(std::fs::read(version.join("dlssnr/fp8").join(NEURAL_MODEL)).unwrap(), b"abc");
    }

    /// A candidate that cannot be read to its end is one more that is not the pinned file: the next one is tried.
    #[test]
    fn a_damaged_candidate_is_refused_and_the_search_goes_on() {
        let s = Scratch::new("find-damaged");
        let (version, pc, games) = (s.0.root.join("v2.1.0"), s.0.root.join("pc"), s.0.root.join("games"));
        std::fs::create_dir_all(&pc).unwrap();
        let bad = pc.join("bad.zip");
        stored(&bad, &[("runtime/nvngx_dlssnr.dll", "abc")]);
        // The entry says it has "abc" (its size and its CRC-32) and has other bytes: reading it to the end fails.
        let mut bytes = std::fs::read(&bad).unwrap();
        let at = bytes.windows(3).position(|w| w == b"abc").unwrap();
        bytes[at + 2] = b'd';
        std::fs::write(&bad, bytes).unwrap();
        assert_eq!(look(&version, &MODEL, false, &root("downloads", &pc, 1), &FAR), Ok(said("refused", "downloads", "read")));
        assert!(all(&version).is_empty(), "nothing of it is left: {:?}", all(&version));
        file(games.join(NEURAL_MODEL), "abc");
        let roots = [Root { place: "downloads", dir: pc.clone(), depth: 1 }, Root { place: "games", dir: games.clone(), depth: 0 }];
        assert_eq!(look(&version, &MODEL, false, &roots, &FAR), Ok(said("placed", "games", "")));
        assert_eq!(std::fs::read(version.join("dlss").join(NEURAL_MODEL)).unwrap(), b"abc");
    }

    /// A copy that is the pinned file but cannot be read now (a ZIP with a password, a file in use) is there all the
    /// same: "none" would not be true of it.
    #[test]
    fn a_candidate_that_cannot_be_opened_is_not_said_to_be_nowhere() {
        use std::os::windows::fs::OpenOptionsExt;
        let s = Scratch::new("find-locked");
        let (version, pc) = (s.0.root.join("v2.1.0"), s.0.root.join("pc"));
        let held = std::fs::OpenOptions::new().read(true).share_mode(0).open(file(pc.join(NEURAL_MODEL), "abc")).unwrap();
        assert_eq!(look(&version, &MODEL, false, &root("downloads", &pc, 1), &FAR), Ok(said("refused", "downloads", "read")));
        drop(held);
        std::fs::remove_file(pc.join(NEURAL_MODEL)).unwrap();
        let locked = pc.join("locked.zip");
        stored(&locked, &[("runtime/nvngx_dlssnr.dll", "abc")]);
        // The flag that says an entry is encrypted, in its own header and in the list at the end.
        let mut bytes = std::fs::read(&locked).unwrap();
        for (header, flags) in [(b"PK\x03\x04", 6), (b"PK\x01\x02", 8)] {
            let at = bytes.windows(4).position(|w| w == header).unwrap();
            bytes[at + flags] |= 1;
        }
        std::fs::write(&locked, bytes).unwrap();
        assert_eq!(look(&version, &MODEL, false, &root("downloads", &pc, 1), &FAR), Ok(said("refused", "downloads", "read")));
        assert!(all(&version).is_empty());
    }

    /// The version's folder cannot be written: said as such with the place of the file found, and nothing is left.
    #[test]
    fn a_copy_that_cannot_be_written_is_said_and_is_no_error() {
        let s = Scratch::new("find-write");
        let (version, pc) = (s.0.root.join("v2.1.0"), s.0.root.join("pc"));
        file(pc.join(NEURAL_MODEL), "abc");
        // A file where the folder should be.
        file(version.join("dlss"), "x");
        assert_eq!(look(&version, &MODEL, false, &root("downloads", &pc, 1), &FAR), Ok(said("failed", "downloads", "write")));
        assert_eq!(all(&version).len(), 1);
        // The copy is made and cannot take its name: a folder has it.
        std::fs::remove_file(version.join("dlss")).unwrap();
        file(version.join("dlss").join(NEURAL_MODEL).join("x"), "x");
        assert_eq!(look(&version, &MODEL, false, &root("downloads", &pc, 1), &FAR), Ok(said("failed", "downloads", "write")));
        assert_eq!(all(&version).len(), 1, "no part of a copy is left");
        assert_eq!([full(DISK_FULL), full(HANDLE_DISK_FULL), full(5)], ["full", "full", "write"]);
    }

    /// The ZIP files whose name says they may bring the model go first, and of each kind the newest.
    #[test]
    fn the_likeliest_zip_goes_first() {
        let s = Scratch::new("find-order");
        let pc = s.0.root.join("pc");
        let now = std::time::SystemTime::now();
        for (name, days) in [("a-mod.zip", 1), ("b-mod.zip", 0), ("rtx-Remix-1.5.zip", 90), ("z-dlss5.zip", 30)] {
            file(pc.join(name), "abc");
            std::fs::File::options().write(true).open(pc.join(name)).unwrap().set_modified(now - Duration::from_secs(days * 86_400)).unwrap();
        }
        file(pc.join("sub").join(NEURAL_MODEL), "abc");
        let mut left = Left { names: 100, time: FAR.time, lists: FAR.lists, tries: 4, cut: false };
        let seen = walk(&root("downloads", &pc, 1)[0], &MODEL, &mut left);
        let names: Vec<String> = seen.iter().map(|s| match s { Seen::File(p, _) | Seen::Zip(p) => p.file_name().unwrap().to_string_lossy().into_owned() }).collect();
        assert_eq!(names, [NEURAL_MODEL, "z-dlss5.zip", "rtx-Remix-1.5.zip", "b-mod.zip", "a-mod.zip"]);
    }

    /// A ZIP of many entries: its list says which have the model's name, and only those are read from the disk.
    #[test]
    fn the_list_of_a_zip_says_which_entries_to_read() {
        use std::io::{Cursor, Seek, SeekFrom};
        struct Counted(Cursor<Vec<u8>>, std::rc::Rc<std::cell::Cell<usize>>);
        impl Read for Counted {
            fn read(&mut self, buf: &mut [u8]) -> std::io::Result<usize> {
                self.1.set(self.1.get() + 1);
                self.0.read(buf)
            }
        }
        impl Seek for Counted {
            fn seek(&mut self, to: SeekFrom) -> std::io::Result<u64> {
                self.0.seek(to)
            }
        }
        let mut w = zip::ZipWriter::new(Cursor::new(Vec::new()));
        let options = zip::write::SimpleFileOptions::default();
        for i in 0..500 {
            w.start_file(format!("game/file-{i}.bin"), options).unwrap();
            w.write_all(b"x").unwrap();
        }
        for (entry, text) in [("game/bin/NVNGX_dlssnr.dll", "abc"), ("game/bin/nvngx_dlssnr.dll.txt", "abcd")] {
            w.start_file(entry, options).unwrap();
            w.write_all(text.as_bytes()).unwrap();
        }
        let reads = std::rc::Rc::new(std::cell::Cell::new(0));
        let mut zip = zip::ZipArchive::new(Counted(w.finish().unwrap(), reads.clone())).unwrap();
        reads.set(0);
        assert_eq!(named(&mut zip), [(500, 3)]);
        assert!(reads.get() <= 4, "{} reads for the one entry of that name", reads.get());
    }

    #[test]
    fn what_is_dropped_is_taken_whatever_its_name_and_only_by_the_same_check() {
        let s = Scratch::new("find-given");
        let (version, pc) = (s.0.root.join("v2.1.0"), s.0.root.join("pc"));
        let one = |path: &Path| vec![Root { place: "given", dir: path.to_path_buf(), depth: 6 }];
        let bad = file(pc.join("nvngx_dlssnr.dll"), "abd");
        assert_eq!(look(&version, &MODEL, false, &one(&bad), &FAR), Ok(said("refused", "given", "sha")));
        let other = file(pc.join("photo.png"), "abcd");
        assert_eq!(look(&version, &MODEL, false, &one(&other), &FAR), Ok(said("refused", "given", "size")));
        assert_eq!(look(&version, &MODEL, false, &one(&pc.join("gone.dll")), &FAR), Ok(said("none", "", "")));
        assert!(all(&version).is_empty());
        // A browser that had one already gives the second another name.
        let good = file(pc.join("nvngx_dlssnr (1).dll"), "abc");
        assert_eq!(look(&version, &MODEL, false, &one(&good), &FAR), Ok(said("placed", "given", "")));
        assert_eq!(std::fs::read(version.join("dlssnr/fp8").join(NEURAL_MODEL)).unwrap(), b"abc");
        assert_eq!(all(&pc).len(), 3, "the player's files stay");
        // A folder dropped is looked in.
        let (again, folder) = (s.0.root.join("v2.2.0"), s.0.root.join("folder"));
        file(folder.join("a").join(NEURAL_MODEL), "abc");
        assert_eq!(look(&again, &MODEL, false, &one(&folder), &FAR), Ok(said("placed", "given", "")));
    }

    #[test]
    fn the_opennr_build_goes_to_its_own_folder_by_its_own_pin() {
        let s = Scratch::new("find-open");
        let (later, before, pc) = (s.0.root.join("v2.1.0"), s.0.root.join("v1.5.0"), s.0.root.join("pc"));
        file(pc.join(NEURAL_MODEL), "abc");
        let open = |what, place, why| Found { what, place, why, open: true, cut: false };
        assert_eq!(look(&before, &OPEN, true, &root("downloads", &pc, 0), &FAR), Ok(open("none", "", "")), "an engine of before has no such route");
        assert!(all(&before).is_empty());
        // A file already there that is not the build is not taken for it, and the good one takes its place.
        file(later.join(OPENNR_FOLDER).join(NEURAL_MODEL), "abd");
        assert_eq!(look(&later, &OPEN, true, &[], &FAR), Ok(open("none", "", "")));
        assert_eq!(look(&later, &OPEN, true, &root("version", &pc, 0), &FAR), Ok(open("placed", "version", "")));
        assert_eq!(all(&later), [(later.join(OPENNR_FOLDER).join(NEURAL_MODEL), b"abc".to_vec())], "nowhere else");
        assert_eq!(look(&later, &OPEN, true, &[], &FAR), Ok(open("already", "", "")));
        // NVIDIA's own model has that name too: its size says so, and it is not read.
        let twin = s.0.root.join("twin");
        std::fs::create_dir_all(&twin).unwrap();
        std::fs::File::create(twin.join(NEURAL_MODEL)).unwrap().set_len(EXTRA[0].size).unwrap();
        std::fs::remove_dir_all(&later).unwrap();
        assert_eq!(look(&later, &OPEN, true, &root("downloads", &twin, 0), &FAR), Ok(open("refused", "downloads", "nvidia")));
        assert_eq!(look(&later, &MODEL, false, &root("downloads", &twin, 0), &FAR), Ok(said("refused", "downloads", "size")));
        std::fs::File::create(twin.join(NEURAL_MODEL)).unwrap().set_len(OPENNR.size).unwrap();
        assert_eq!(look(&later, &MODEL, false, &root("downloads", &twin, 0), &FAR), Ok(said("refused", "downloads", "opennr")));
        assert!(all(&later).is_empty());
        // The two real pins are two files, and the build's is the one the engine accepts.
        let digest = std::fs::read_to_string(Path::new(env!("CARGO_MANIFEST_DIR")).join("../../engine/crates/suspect-gpu/src/nr/opennr/digest.rs")).unwrap();
        assert!(digest.contains(&format!("const OPENNR_310_9_16: &str = \"{}\";", OPENNR.sha256.to_uppercase())), "the engine's own pin");
        assert_eq!(OPENNR.name, format!("{OPENNR_FOLDER}/{NEURAL_MODEL}"));
        assert!(OPENNR.sha256 != EXTRA[0].sha256 && OPENNR.size != EXTRA[0].size && OPENNR.sha256.len() == 64);
    }

    /// What the button would do on this PC, into a home of the test's own: nothing of the player's is written.
    /// `cargo test --lib on_this_pc -- --ignored --nocapture`; it says the kind of place, never a path.
    #[test]
    #[ignore = "looks in the real folders of this PC"]
    fn on_this_pc() {
        let s = Scratch::new("find-pc");
        let version = s.0.versions().join("v2.2.0");
        std::fs::create_dir_all(&version).unwrap();
        for open in [false, true] {
            let started = Instant::now();
            let p = if open { &OPENNR } else { &EXTRA[0] };
            // VS_FIND_IN: one more folder to look in first, for a PC that keeps the file elsewhere.
            let mut places: Vec<Root> = std::env::var_os("VS_FIND_IN").map(|dir| Root { place: "downloads", dir: dir.into(), depth: 3 }).into_iter().collect();
            places.extend(roots(&s.0, &version));
            let found = look(&version, p, open, &places, &LIMITS).unwrap();
            println!("{found:?} in {:?}, {} places", started.elapsed(), places.len());
            if found.what == "placed" {
                assert_eq!(crate::update::sha256_file(&version.join(p.name)).unwrap(), p.sha256);
            } else {
                assert!(!version.join(p.name).exists());
            }
        }
    }

    #[test]
    fn the_places_are_the_other_versions_and_what_windows_and_the_stores_say() {
        let s = Scratch::new("find-roots");
        for tag in ["v2.0.0", "v2.1.0", "v2.2.0"] {
            std::fs::create_dir_all(s.0.versions().join(tag)).unwrap();
        }
        let roots = roots(&s.0, &s.0.versions().join("v2.2.0"));
        let versions: Vec<&Root> = roots.iter().filter(|r| r.place == "version").collect();
        assert_eq!(versions.iter().map(|r| r.dir.clone()).collect::<Vec<_>>(), [s.0.versions().join("v2.1.0"), s.0.versions().join("v2.0.0")], "the newest first, not itself");
        assert_eq!(roots.iter().position(|r| r.place != "version"), Some(2), "they come first");
        assert!(roots.iter().all(|r| r.dir.is_absolute() && r.depth <= 6 && ["version", "downloads", "desktop", "documents", "games", "nvidia"].contains(&r.place)));
        assert!(!local(Path::new(r"\\server\share\folder")) && !local(Path::new("relative")));
        let list = "\"libraryfolders\"\n{\n\t\"0\"\n\t{\n\t\t\"path\"\t\t\"C:\\\\Program Files (x86)\\\\Steam\"\n\t\t\"label\"\t\t\"\"\n\t}\n\t\"1\"\n\t{\n\t\t\"path\"\t\t\"D:\\\\SteamLibrary\"\n\t}\n}\n";
        assert_eq!(steam_libraries(list), [PathBuf::from(r"C:\Program Files (x86)\Steam"), PathBuf::from(r"D:\SteamLibrary")]);
        // Nothing here is a folder of one PC.
        let code = include_str!("find.rs").split("#[cfg(test)]").next().unwrap();
        assert!(["C:", "D:", "Users", "AppData"].iter().all(|part| !code.contains(part)), "no fixed path");
    }
}