// SPDX-License-Identifier: GPL-3.0-or-later
//! Where the data folder is, and the one time it changes its name.
//!
//! Up to 2.4.0 it was `%LOCALAPPDATA%\VIctorySuspect`; from 3.0.0 it is `%LOCALAPPDATA%\Suspect`. The first start of
//! the window (or of `--play`) with nothing of ours open gives the folder its new name: one rename on the same disk,
//! which Windows does whole or not at all. Nothing is ever copied, merged or deleted here, and a folder that cannot
//! be renamed now is used where it is and tried again at the next start.
//!
//! The player may choose another folder instead, while nothing is in the one there is ([`choose`]): a note in
//! `%LOCALAPPDATA%\Suspect` names it ([`CHOSEN`]). Two small files of settings are copied there and nothing is moved. Without that note
//! everything above is as it was.
//!
//! What Windows does, tried on NTFS (Windows 11, 2026-12): a folder is not renamed (error 5) while any file below it
//! is open, however it is shared, or a folder below it, or while a program has its working folder below it; a
//! program that only *runs* from a file below it stops nothing. So the programs of ours are looked for by name
//! first, and [`LOCK`] is held open by every launcher from 3.0.0 on: no other one renames the folder under it.

use super::*;

/// Open in `launcher\` while a launcher from 3.0.0 on runs. A `Suspect` folder that has it, and data, was taken by one
/// of them: any other `Suspect` is somebody else's or an empty one, and is never used over the player's data.
const LOCK: &str = "home.lock";
/// Beside it once the folder was renamed: its place before, and when.
const MOVED: &str = "home-moved.txt";
/// The note in `%LOCALAPPDATA%\Suspect` with the whole path of the folder the player chose instead of that one.
const CHOSEN: &str = "home.txt";
/// The variable that names the folder, and its name before 3.0.0, which is still taken; the first one wins.
const ENV: &str = "SUSPECT_HOME";
const ENV_BEFORE: &str = "VICTORY_SUSPECT_HOME";
/// Native's programs and its helpers, under every name they have had (`native.rs`): with Classic's, the games.
const NATIVE_NAMES: [&str; 5] = ["suspect-native.exe", "suspect-native-maker.exe", "victory-suspect-native.exe", "darner.exe", "darner-native.exe"];

/// What Spotify Radio, which launchers of 2.x installed, leaves in its version's folder until its own installer takes it
/// out, or while that is half done. It changed files of the game, and noted there the whole path of this version's
/// folder: under any other one its installer says it is done and does not put the game's files back.
const RADIO: [&str; 2] = ["SpotifyRadio-install.json", "SpotifyRadio-pending-game.json"];

/// Whether the folder of a version still has it. The game is not asked for: its drive may not be there.
pub fn has_radio(version: &Path) -> bool {
    RADIO.iter().any(|name| version.join(name).is_file())
}

/// Where its installer is, in the first version that still has it; that version's folder when it is not there.
fn radio_in(root: &Path) -> Option<PathBuf> {
    let version = std::fs::read_dir(root.join("versions")).ok()?.flatten().map(|e| e.path()).filter(|dir| has_radio(dir)).min()?;
    Some(version.join("community")).filter(|dir| dir.is_dir()).or(Some(version))
}

/// What a start finds the folder with. [`resolve`] asks the PC for nothing but the folders themselves: a test gives
/// its own.
pub struct Asked<'a> {
    /// `%LOCALAPPDATA%`.
    pub local: Option<&'a Path>,
    /// `SUSPECT_HOME` and `VICTORY_SUSPECT_HOME`, when they say something.
    pub env: Option<PathBuf>,
    pub env_before: Option<PathBuf>,
    /// The window or `--play`: no other start gives the folder its new name.
    pub migrate: bool,
    /// This program's file.
    pub exe: &'a Path,
    /// The file names, in lower case, of the other programs that run; asked only before a rename.
    pub others: &'a dyn Fn() -> Vec<String>,
}

#[derive(Clone, Debug, Default, PartialEq)]
pub struct Found {
    pub root: PathBuf,
    /// Why it is not simply `%LOCALAPPDATA%\Suspect`: "" (it is), "env", "chosen" ([`CHOSEN`]), "link", "radio" (a version still has it:
    /// [`has_radio`]), "other_launcher", "game_running", "launcher_inside", "locked:<Windows' error>", "both_exist" (a `Suspect` with no data is in the way),
    /// "both_data" (one with data that no launcher took), or "look" (this start renames nothing).
    pub why: String,
    /// This very start gave the folder its new name.
    pub moved: bool,
    /// With both folders there, the one that is not used and matters: the earlier one with data in it, or the
    /// `Suspect` that is not ours and in the way.
    pub other: Option<PathBuf>,
}

#[derive(Clone, Copy, PartialEq)]
enum Kind {
    None,
    Folder,
    /// A junction or a link to a folder that is there.
    Link,
    /// One to a place that does not answer (a drive that is not connected), or a folder Windows tells nothing of.
    Dangling,
}

fn kind(dir: &Path) -> Kind {
    match std::fs::symlink_metadata(dir) {
        Err(e) if e.kind() == std::io::ErrorKind::NotFound => Kind::None,
        // (Made beside it, an empty `Suspect` would be what the next start finds.)
        Err(_) => Kind::Dangling,
        Ok(m) if !m.file_type().is_symlink() => Kind::Folder,
        Ok(_) if std::fs::metadata(dir).is_ok() => Kind::Link,
        Ok(_) => Kind::Dangling,
    }
}

/// What is left of `path` below `dir`, whatever the case of the letters and by whole names (`VIctorySuspectOther`
/// is not below `VIctorySuspect`); `None` when it is not there.
fn below(path: &Path, dir: &Path) -> Option<PathBuf> {
    let (mut path, same) = (path.components(), |a: &std::ffi::OsStr, b: &std::ffi::OsStr| a.to_string_lossy().to_lowercase() == b.to_string_lossy().to_lowercase());
    for part in dir.components() {
        if !same(path.next()?.as_os_str(), part.as_os_str()) {
            return None;
        }
    }
    Some(path.as_path().to_path_buf())
}

/// `path` under `to`, where it was under `from`.
fn rebased(path: &Path, from: &Path, to: &Path) -> Option<PathBuf> {
    below(path, from).filter(|rest| !rest.as_os_str().is_empty()).map(|rest| to.join(rest))
}

/// Where a file below `%LOCALAPPDATA%\Suspect` was while the folder had its earlier name: what Windows keeps by a
/// program's whole path (`toml_start.rs`) is still under that one.
pub fn before(path: &Path) -> Option<PathBuf> {
    let local = local_app_data().ok()?;
    rebased(path, &local.join(FOLDER), &local.join(FOLDER_BEFORE))
}

/// Whether `path` is `dir` or in it, by what both really are (behind a short name or a link) where Windows says it.
fn within(path: &Path, dir: &Path) -> bool {
    match (std::fs::canonicalize(path), std::fs::canonicalize(dir)) {
        (Ok(path), Ok(dir)) => below(&path, &dir).is_some(),
        _ => below(path, dir).is_some(),
    }
}

/// A launcher of ours among the running programs (`name` in lower case): one with this program's own name, or with
/// both words in it, as the file of 3.0.0, the one before and a browser's `VIctory-Suspect-Launcher (1).exe` have.
pub fn is_launcher_name(name: &str, own: &str) -> bool {
    name == own || name.contains("suspect") && name.contains("launcher")
}

/// A game of ours, of either engine, or a helper of Native's.
fn is_game_name(name: &str) -> bool {
    is_engine_name(name) || NATIVE_NAMES.contains(&name)
}

/// One rename, never a copy and never over something: Windows' error number when it cannot be.
fn rename(from: &Path, to: &Path) -> Result<(), u32> {
    use windows::core::HSTRING;
    use windows::Win32::Storage::FileSystem::{MoveFileExW, MOVE_FILE_FLAGS};
    // SAFETY: two strings of ours, which live through the call.
    unsafe { MoveFileExW(&HSTRING::from(from.as_os_str()), &HSTRING::from(to.as_os_str()), MOVE_FILE_FLAGS(0)) }.map_err(|e| (e.code().0 as u32 & 0xFFFF).max(1))
}

/// Gives the earlier folder its new name. What stops it is looked for in this order, and the first one found is
/// the answer: the folder is left where it is.
fn rename_home(a: &Asked, old: &Path, new: &Path, old_is: Kind) -> Result<(), String> {
    if old_is == Kind::Link {
        return Err("link".into());
    }
    // (Before what is open: so the first start after an update says it too.)
    if radio_in(old).is_some() {
        return Err("radio".into());
    }
    let own = a.exe.file_name().map(|n| n.to_string_lossy().to_ascii_lowercase()).unwrap_or_default();
    let running = (a.others)();
    if running.iter().any(|name| is_launcher_name(name, &own)) {
        return Err("other_launcher".into());
    }
    if running.iter().any(|name| is_game_name(name)) {
        return Err("game_running".into());
    }
    // (Windows would rename the folder under a program that runs from it, and leave it with a path that is gone.)
    if within(a.exe, old) {
        return Err("launcher_inside".into());
    }
    if std::env::current_dir().is_ok_and(|dir| within(&dir, old)) {
        let _ = std::env::set_current_dir(a.exe.parent().unwrap_or(a.exe));
    }
    let mut tried = rename(old, new);
    // What an antivirus or an indexer has open is free a moment later; what a program of the player's has is not.
    for _ in 0..4 {
        if tried.is_ok() {
            break;
        }
        std::thread::sleep(std::time::Duration::from_millis(200));
        tried = rename(old, new);
    }
    tried.map_err(|code| format!("locked:{code}"))?;
    let _ = std::fs::create_dir_all(new.join("launcher"));
    let _ = std::fs::write(new.join("launcher").join(MOVED), format!("{}\n{}\n", old.display(), crate::storage::stamp(std::time::SystemTime::now())));
    Ok(())
}

/// The folder that [`CHOSEN`] names, when there is that note. One that says no folder, or a folder that is not there
/// now, is an error: the player's data is not looked for, nor made, anywhere else.
fn chosen(local: &Path) -> Result<Option<PathBuf>, String> {
    let folder = local.join(FOLDER);
    let root = match std::fs::read_to_string(folder.join(CHOSEN)) {
        Ok(text) => PathBuf::from(text.trim_start_matches('\u{feff}').trim()),
        // (A `Suspect` that leads nowhere is `resolve`'s to say.)
        Err(e) if e.kind() == std::io::ErrorKind::NotFound || kind(&folder) == Kind::Dangling => return Ok(None),
        Err(_) => return Err("home_note_bad".into()),
    };
    if !root.is_absolute() {
        return Err("home_note_bad".into());
    }
    if root.is_dir() { Ok(Some(root)) } else { Err(format!("home_note_gone:{}", root.display())) }
}

/// The data folder of this start and why it is that one; the folder is renamed here when it can be (`a.migrate`).
/// An error when a variable names no absolute folder, when the folder the player chose is not there ([`chosen`]), or
/// when a folder of ours is a link to a place that does not answer: nothing is made then, so that the data is found
/// again when its drive is back.
pub fn resolve(a: &Asked) -> Result<Found, String> {
    let at = |root: &Path, why: &str| Found { root: root.to_path_buf(), why: why.into(), ..Found::default() };
    for (name, asked) in [(ENV, &a.env), (ENV_BEFORE, &a.env_before)] {
        if let Some(root) = asked {
            return if root.is_absolute() { Ok(at(root, "env")) } else { Err(format!("{name} must be an absolute folder")) };
        }
    }
    let local = a.local.ok_or("LOCALAPPDATA is not set")?;
    if let Some(root) = chosen(local)? {
        return Ok(at(&root, "chosen"));
    }
    let (new, old) = (local.join(FOLDER), local.join(FOLDER_BEFORE));
    let (new_is, mut old_is) = (kind(&new), kind(&old));
    // With data: an engine was installed there (Classic's versions, Native) or a game was played.
    let has = |dir: &Path| ["versions", "data", crate::native::NATIVE].iter().any(|part| dir.join(part).is_dir());
    // Ours: a launcher from 3.0.0 on took it and it has data. [`LOCK`] alone is what one start leaves that found
    // nothing else yet (a new PC before the player's folder is put back, `SUSPECT_HOME` naming it once): such a
    // folder never hides the player's data.
    let ours = new.join("launcher").join(LOCK).is_file() && has(&new);
    // The earlier name left as a link to a place that is gone says nothing against the folder in use.
    if ours && old_is == Kind::Dangling {
        old_is = Kind::None;
    }
    if let Some(gone) = [(&new, new_is), (&old, old_is)].iter().find(|(_, is)| *is == Kind::Dangling) {
        return Err(format!("home_unreachable:{}", gone.0.display()));
    }
    if old_is == Kind::None {
        return Ok(at(&new, ""));
    }
    if new_is == Kind::None {
        let why = if !a.migrate { "look".to_string() } else { rename_home(a, &old, &new, old_is).err().unwrap_or_default() };
        return Ok(if why.is_empty() { Found { moved: true, ..at(&new, "") } } else { at(&old, &why) });
    }
    // One folder under its two names (one is a link to the other): there is no second one to speak of.
    if matches!((std::fs::canonicalize(&new), std::fs::canonicalize(&old)), (Ok(a), Ok(b)) if a == b) {
        return Ok(at(&new, ""));
    }
    // Both are there, and neither is touched. The earlier one is left only when nothing was played in it; the new
    // one is used over its data only when it is ours.
    Ok(match (has(&old), ours, has(&new)) {
        (false, ..) => at(&new, ""),
        (true, true, _) => Found { other: Some(old), ..at(&new, "") },
        (true, false, true) => Found { other: Some(new), ..at(&old, "both_data") },
        (true, false, false) => Found { other: Some(new), ..at(&old, "both_exist") },
    })
}

/// Opens [`LOCK`] in that folder, for as long as the file given back lives. `make`: with its `launcher` folder, where
/// there is none yet; a start that only looks makes no folder.
fn hold(root: &Path, make: bool) -> Option<std::fs::File> {
    use std::os::windows::fs::OpenOptionsExt;
    let dir = root.join("launcher");
    if make {
        let _ = std::fs::create_dir_all(&dir);
    } else if !dir.is_dir() {
        return None;
    }
    // Every launcher of ours opens it at once, and nobody deletes it meanwhile.
    std::fs::OpenOptions::new().write(true).create(true).truncate(false).share_mode(3).open(dir.join(LOCK)).ok()
}

/// The folders the player's own files name by their whole path, which the rename left behind: each is named where
/// it is now, when it is not where the file says and is at the same place below the new name. Every start of the
/// folder with the new name; a second time changes nothing.
fn heal(root: &Path, before: &Path) {
    let now = |said: &str| -> Option<String> {
        let moved = rebased(Path::new(said), before, root)?;
        (!Path::new(said).exists() && moved.exists()).then(|| moved.display().to_string())
    };
    let launcher = root.join("launcher");
    for (file, keys) in [("config.json", &["mfg_unlocker", "backups_dir", "game_dir"][..]), ("settings-brought.json", &["copies"][..])] {
        let file = launcher.join(file);
        let Some(mut json) = std::fs::read_to_string(&file).ok().and_then(|t| serde_json::from_str::<serde_json::Value>(t.trim_start_matches('\u{feff}')).ok()) else { continue };
        let mut changed = false;
        for key in keys {
            if let Some(moved) = json.get(*key).and_then(|v| v.as_str()).and_then(&now) {
                json[*key] = moved.into();
                changed = true;
            }
        }
        if changed {
            let _ = serde_json::to_string_pretty(&json).map(|text| write_atomic(&file, text.as_bytes()));
        }
    }
    let choice = root.join(crate::cachesize::CACHE_CHOICE);
    if let Some(moved) = std::fs::read_to_string(&choice).ok().as_deref().map(str::trim).and_then(&now) {
        let _ = write_atomic(&choice, moved.as_bytes());
    }
}

/// Two launchers that start at once find the folder one after the other: Windows' own named mutex, for this session.
struct Turn(windows::Win32::Foundation::HANDLE);

impl Turn {
    /// `None` when another launcher has it for five seconds: this one then only looks.
    fn wait() -> Option<Turn> {
        use windows::Win32::Foundation::{CloseHandle, WAIT_ABANDONED, WAIT_OBJECT_0};
        use windows::Win32::System::Threading::{CreateMutexW, WaitForSingleObject};
        // SAFETY: a handle of ours, closed here or with the turn; the name is a constant.
        unsafe {
            let mutex = CreateMutexW(None, false, windows::core::w!("Local\\Suspect-Home")).ok()?;
            let got = WaitForSingleObject(mutex, 5000);
            if got == WAIT_OBJECT_0 || got == WAIT_ABANDONED {
                return Some(Turn(mutex));
            }
            let _ = CloseHandle(mutex);
            None
        }
    }
}

impl Drop for Turn {
    fn drop(&mut self) {
        // SAFETY: ours, taken on this same thread, and not used after this.
        unsafe {
            let _ = windows::Win32::System::Threading::ReleaseMutex(self.0);
            let _ = windows::Win32::Foundation::CloseHandle(self.0);
        }
    }
}

/// What [`start`] found, and the file it holds open until the program ends.
static STARTED: std::sync::OnceLock<(Result<Found, String>, Option<std::fs::File>)> = std::sync::OnceLock::new();

fn said(name: &str) -> Option<PathBuf> {
    std::env::var_os(name).filter(|v| !v.is_empty()).map(PathBuf::from)
}

/// The folder by this PC's own variables and `%LOCALAPPDATA%`.
fn here(migrate: bool, others: &dyn Fn() -> Vec<String>) -> Result<Found, String> {
    let (local, exe) = (local_app_data().ok(), std::env::current_exe().unwrap_or_default());
    resolve(&Asked { local: local.as_deref(), env: said(ENV), env_before: said(ENV_BEFORE), migrate, exe: &exe, others })
}

/// Once, before anything else of a run of the program: finds the data folder, gives the earlier one its new name
/// when this is a start of the player's own (`migrate`) and nothing of ours is open, and keeps the folder for the
/// whole run ([`LOCK`]). Any other start only looks: it renames nothing and makes no folder.
pub fn start(migrate: bool) {
    STARTED.get_or_init(|| {
        let named = said(ENV).is_some() || said(ENV_BEFORE).is_some();
        // (A folder that a variable names is nobody else's to rename.)
        let turn = if named { None } else { Turn::wait() };
        let alone = named || turn.is_some();
        let others = || crate::engine::processes().into_iter().filter(|p| p.id != std::process::id()).map(|p| p.name).collect();
        let mut found = here(migrate && alone, &others);
        if let Ok(f) = &mut found {
            // Another launcher was finding the folder all that time: the window says why this one renamed nothing.
            if migrate && !alone && f.why == "look" {
                f.why = "other_launcher".into();
            }
            // (No reason: it is the folder with the new name.)
            if f.why.is_empty() {
                heal(&f.root, &f.root.with_file_name(FOLDER_BEFORE));
            }
        }
        let held = found.as_ref().ok().and_then(|f| hold(&f.root, migrate && alone));
        drop(turn);
        (found, held)
    });
}

/// The folder [`start`] found. Without one (a test, a tool) it is looked for again each time, and no more: nothing
/// is renamed, held or repaired from here.
pub(super) fn found() -> Result<Found, String> {
    if LEAVING.load(std::sync::atomic::Ordering::SeqCst) {
        return Err("busy".into());
    }
    match STARTED.get() {
        Some((found, _)) => found.clone(),
        None => here(false, &Vec::new),
    }
}

// ---- the folder the player chooses ----

/// Set while the launcher starts again in the folder just chosen, and until this one ends: no command of this window
/// finds the data folder any more ([`found`]), so none saves anything in the one that is left.
static LEAVING: std::sync::atomic::AtomicBool = std::sync::atomic::AtomicBool::new(false);

/// No file in it, nor in any folder below it; a link counts as something. `false` when it cannot be read.
fn bare(dir: &Path) -> bool {
    std::fs::read_dir(dir).is_ok_and(|mut all| all.all(|e| e.is_ok_and(|e| e.file_type().is_ok_and(|t| t.is_dir()) && bare(&e.path()))))
}

/// Whether the folder in use is as a first start leaves it: the launcher's own few files, and nothing installed,
/// prepared, played or added. Only then is another one offered: nothing would have to be moved.
fn pristine(f: &Found) -> bool {
    let own = |dir: &Path| std::fs::read_dir(dir).is_ok_and(|mut all| all.all(|e| e.is_ok_and(|e| e.path().is_file() || bare(&e.path()))));
    ["", "chosen"].contains(&f.why.as_str()) && f.other.is_none()
        && std::fs::read_dir(&f.root).is_ok_and(|mut all| all.all(|e| e.is_ok_and(|e| match e.file_name().to_str() {
            Some(CHOSEN) => true,
            Some("launcher") => own(&e.path()),
            _ => bare(&e.path()),
        })))
}

/// [`pristine`], for the window.
pub fn fresh() -> bool {
    found().is_ok_and(|f| pristine(&f))
}

/// A folder chosen and noted, and what it takes to be as before.
#[derive(Debug)]
struct Chosen {
    root: PathBuf,
    note: PathBuf,
    /// The note there was.
    before: Option<Vec<u8>>,
    /// The files put in the folder, and the folders made for it, the innermost first.
    copied: Vec<PathBuf>,
    made: Vec<PathBuf>,
}

impl Chosen {
    /// The note as it was, and only what was put there just now taken away (Windows deletes no folder with something in it).
    fn undo(&self) -> Result<(), String> {
        let noted = match &self.before {
            Some(text) => write_atomic(&self.note, text),
            None => match std::fs::remove_file(&self.note) {
                Err(e) if e.kind() != std::io::ErrorKind::NotFound => Err(e.to_string()),
                _ => Ok(()),
            },
        };
        // (Still noted: the next start needs what is there.)
        if noted.is_ok() {
            self.copied.iter().for_each(|file| drop(std::fs::remove_file(file)));
            self.made.iter().for_each(|dir| drop(std::fs::remove_dir(dir)));
        }
        noted
    }
}

/// Makes `Suspect` in the folder picked the data folder of the next start. One that a launcher of ours already used is
/// taken as it is, and one with anything else in it is not. `used` is the folder of this run, whose settings go along;
/// the note is written the last.
fn choose_in(local: &Path, picked: &Path, used: &Path) -> Result<Chosen, String> {
    use std::path::{Component, Prefix};
    let ours = |dir: &Path| dir.join("launcher").join(LOCK).is_file();
    let named = picked.file_name().is_some_and(|name| name.eq_ignore_ascii_case(FOLDER));
    let root = if ours(picked) || named && bare(picked) { picked.to_path_buf() } else { picked.join(FOLDER) };
    // Where it really is, behind a link or a drive's letter: on a drive of this PC, not on the network.
    let real = std::fs::canonicalize(picked).map_err(|_| "home_place_bad")?;
    let on_a_drive = matches!(real.components().next(), Some(Component::Prefix(p)) if matches!(p.kind(), Prefix::VerbatimDisk(_) | Prefix::Disk(_)));
    let in_the_game = real.ancestors().any(game_folder_ok);
    let in_our_own = [&local.join(FOLDER), &local.join(FOLDER_BEFORE), used].into_iter().any(|own| within(picked, own) || within(&root, own));
    if !picked.is_absolute() || !on_a_drive || in_the_game || in_our_own {
        return Err("home_place_bad".into());
    }
    if kind(&root) != Kind::None && !ours(&root) && !bare(&root) {
        return Err(format!("home_place_taken:{}", root.display()));
    }
    let text = root.to_str().ok_or("home_place_bad")?;
    let (launcher, note) = (root.join("launcher"), local.join(FOLDER).join(CHOSEN));
    let before = match std::fs::read(&note) {
        Ok(text) => Some(text),
        Err(e) if e.kind() == std::io::ErrorKind::NotFound => None,
        Err(_) => return Err("home_note_bad".into()),
    };
    let made = [&launcher, &root].into_iter().filter(|dir| !dir.exists()).cloned().collect();
    let mut chosen = Chosen { root: root.clone(), note, before, copied: Vec::new(), made };
    let put = |chosen: &mut Chosen| -> Result<(), String> {
        let failed = |e: std::io::Error| e.to_string();
        std::fs::create_dir_all(&launcher).map_err(failed)?;
        let probe = launcher.join(format!("write-test-{}.tmp", std::process::id()));
        std::fs::write(&probe, "x").and_then(|()| std::fs::remove_file(&probe)).map_err(failed)?;
        // The game's folder just chosen, and the count that takes no earlier signed list (`update.rs`).
        for name in ["config.json", "update-seen.json"] {
            let (from, to) = (used.join("launcher").join(name), launcher.join(name));
            if from.is_file() && !to.exists() {
                chosen.copied.push(to.clone());
                std::fs::copy(from, to).map_err(failed)?;
            }
        }
        write_atomic(&chosen.note, text.as_bytes())
    };
    if put(&mut chosen).is_err() {
        let _ = chosen.undo();
        return Err(format!("home_place_write:{}", root.display()));
    }
    Ok(chosen)
}

/// The player's choice of another folder ([`choose_in`]), and `restart` in it. `alone` says that no other command of
/// this window is at work. When the new launcher does not start, everything is as it was, and this one goes on: the
/// error says why (and, in a line of its own, why something could not be put back).
pub fn choose(picked: &Path, alone: impl Fn() -> bool, restart: impl FnOnce(&Path) -> Result<(), String>) -> Result<(), String> {
    use std::sync::atomic::Ordering::SeqCst;
    let (found, local) = (found()?, local_app_data()?);
    LEAVING.store(true, SeqCst);
    let done = (|| {
        // What began before is let finish: it may be saving.
        for _ in 0..50 {
            if alone() {
                break;
            }
            std::thread::sleep(std::time::Duration::from_millis(100));
        }
        if !alone() {
            return Err("busy".to_string());
        }
        if !pristine(&found) {
            return Err("home_used".into());
        }
        let chosen = choose_in(&local, picked, &found.root)?;
        restart(&chosen.root).map_err(|why| match chosen.undo() {
            Ok(()) => format!("home_restart:{why}"),
            Err(back) => format!("home_restart:{why}\n{back}"),
        })
    })();
    if done.is_err() {
        LEAVING.store(false, SeqCst);
    }
    done
}

/// What the window says of the data folder.
#[derive(Serialize, Clone, Debug, Default, PartialEq)]
pub struct Note {
    /// Why the folder in use is not `%LOCALAPPDATA%\Suspect` ([`Found::why`]), for the Folders page.
    pub why: String,
    /// What is said when the window opens: "", "moved" (in the start that renamed it), "old_again" or "old_other"
    /// (the earlier folder is there again with data, after the rename or without one), "both_exist", "both_data",
    /// "launcher_inside" or "radio" (until it is uninstalled).
    pub notice: &'static str,
    /// The folder a notice is about, which `open_folder("home_other")` opens.
    pub other: String,
}

fn note_of(f: &Found) -> Note {
    // (Taken away or renamed since: there is nothing left to say of it.)
    let other = if f.why == "radio" { radio_in(&f.root) } else { f.other.clone().filter(|dir| dir.is_dir()) };
    let notice = match (f.why.as_str(), &other) {
        _ if f.moved => "moved",
        ("both_exist", Some(_)) => "both_exist",
        ("both_data", Some(_)) => "both_data",
        ("radio", Some(_)) => "radio",
        ("launcher_inside", _) => "launcher_inside",
        ("", Some(_)) if f.root.join("launcher").join(MOVED).is_file() => "old_again",
        ("", Some(_)) => "old_other",
        _ => "",
    };
    Note { why: f.why.clone(), notice, other: other.map(|dir| dir.display().to_string()).unwrap_or_default() }
}

pub fn note() -> Note {
    found().map(|f| note_of(&f)).unwrap_or_default()
}

/// The `launcher` folders of the other places where a launcher may wait for this one's word that it started
/// (`selfupdate::mark_started`): one before 3.0.0 that replaced itself waits in the folder of its own name, wherever
/// this one found the data. Only those that are there: none is made.
pub fn elsewhere(used: &Path) -> Vec<PathBuf> {
    elsewhere_of(used, local_app_data().ok().as_deref(), &[said(ENV_BEFORE), said(ENV)])
}

pub(crate) fn elsewhere_of(used: &Path, local: Option<&Path>, named: &[Option<PathBuf>]) -> Vec<PathBuf> {
    let same = |a: &Path, b: &Path| below(a, b).is_some_and(|rest| rest.as_os_str().is_empty());
    local.iter().flat_map(|l| [l.join(FOLDER_BEFORE), l.join(FOLDER)]).chain(named.iter().flatten().cloned())
        .filter(|root| root.is_absolute() && !same(root, used))
        .map(|root| root.join("launcher"))
        .filter(|dir| dir.is_dir())
        .collect()
}

#[cfg(test)]
mod tests;
