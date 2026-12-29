// SPDX-License-Identifier: GPL-3.0-or-later
//! The player's own mods: one folder of ours, `mods`, that both engines load (Classic by `SUSPECT_MODS_DIR`, Native by
//! `SUSPECT_NATIVE_MODS_DIR`). This launcher has no mod inside and fetches none; the player's own go in and out by [`add`].
//!
//! Launchers up to 2.4.0 did. The first menu they had went into `mods`: it is taken out once ([`retire`]), moved below
//! the home's `backups`, never deleted. The last one went beside an engine's program and stays there for whoever still
//! plays with that engine: all that is left of it here is to turn it off and on again ([`turn_old_menu`]).

use crate::home::{self, Home};
use crate::sessions;
use crate::update::patiently;
use serde::Serialize;
use std::path::{Path, PathBuf};

pub mod add;

/// What an earlier launcher left in the data folder of its menu: after a first line of its own, the SHA-256 of each
/// library it put in `mods`.
const NOTE: &str = "victory-suspect.txt";
/// The plugin host it brought, which also loads the player's own `.asi` files of the folder.
const HOST: &str = "ViceHook.dll";
/// The end of the name under which a library of the player's own waited while one of those had its name.
const WAITS: &str = ".yours";

#[derive(Serialize, Clone, Debug, Default, PartialEq)]
pub struct State {
    /// The menu that an earlier launcher put into the engine chosen ([`old_menu`]).
    pub menu: &'static str,
    /// The versions, in their order, that have what an earlier launcher put into them.
    pub before: Vec<String>,
    /// The mods of the folder, and those that only one version loads.
    #[serde(flatten)]
    pub list: add::List,
    pub also: Vec<Also>,
    /// The player's MFG Unlocker in the engine chosen, which is no mod of the list.
    pub unlocker: Option<Unlocker>,
    /// Each mods' loader beside Native's two programs that goes by the name of a library of Windows' ([`beside`]), by its
    /// whole path. A start without mods may have it too: Windows loads the one beside the game's program before anything
    /// of the engine runs, and the engine the other one (`load_proxies` of its `mods.rs`). It is told, and never touched.
    pub beside: Vec<String>,
    /// The versions that still have Spotify Radio ([`home::has_radio`]): deleted with it, the game stays changed.
    pub radio: Vec<String>,
}

/// Another folder whose libraries an engine loads besides `mods`, with some in it. Nothing is changed there: what is
/// turned off or taken out of `mods` may still load from it.
#[derive(Serialize, Clone, Debug, PartialEq)]
pub struct Also {
    /// "classic" or "native".
    pub engine: &'static str,
    pub dir: String,
    pub mods: Vec<String>,
}

#[derive(Serialize, Clone, Debug, PartialEq)]
pub struct Unlocker {
    pub file: String,
    pub last: add::Last,
}

fn is(name: &str, ext: &str) -> bool {
    Path::new(name).extension().is_some_and(|e| e.eq_ignore_ascii_case(ext))
}

fn library(name: &str) -> bool {
    is(name, "asi") || is(name, "dll")
}

fn files(dir: &Path) -> Vec<String> {
    let Ok(entries) = std::fs::read_dir(dir) else { return Vec::new() };
    let mut names: Vec<String> = entries.flatten().filter(|e| e.path().is_file()).map(|e| e.file_name().to_string_lossy().into_owned()).collect();
    names.sort();
    names
}

/// What the engine loads from the folder: its `.asi` and `.dll` files.
fn there(dir: &Path) -> Vec<String> {
    files(dir).into_iter().filter(|n| library(n)).collect()
}

/// `engine`: the folder of the Classic version chosen. `local`: `%LOCALAPPDATA%`.
pub fn state(home: &Home, engine: Option<&Path>, local: Option<&Path>) -> State {
    let dir = home.mods();
    let (earlier, _) = put_in(&dir, &noted_folders(home));
    let mut list = add::list(home);
    // (Put there by hand: a mod of the player's that is noted is theirs, whatever it brought.)
    list.mods.retain(|m| m.added != 0 || !earlier.contains(&m.name));
    State {
        menu: engine.map_or("", old_menu),
        // (Everything those launchers put into a version left something in its `community`, which no engine brings.)
        before: versions_that(home, |version| version.join("community").is_dir()),
        list,
        also: also(home, local),
        unlocker: engine.and_then(|root| {
            // As the engine takes them: winmm.dll first.
            let dll = crate::toml_start::UNLOCKERS.iter().rev().map(|n| root.join("mfg").join(n)).find(|p| p.is_file())?;
            Some(Unlocker { file: dll.file_name()?.to_string_lossy().into_owned(), last: add::last_of(home, &dll) })
        }),
        beside: beside(home).map(|file| file.display().to_string()).collect(),
        radio: versions_that(home, home::has_radio),
    }
}

/// Each `winmm.dll` beside Native's two programs.
fn winmm(home: &Home) -> impl Iterator<Item = PathBuf> {
    of_native(home, "winmm.dll").into_iter().filter(|file| file.is_file())
}

/// The same, and an `xinput1_4.dll` beside the game's own program, which Windows loads with it. (The one beside the other, Native
/// leaves out of a start without mods: `proxies` of its `mods.rs`.)
fn beside(home: &Home) -> impl Iterator<Item = PathBuf> {
    let [_, below] = of_native(home, LOADER);
    winmm(home).chain(Some(below).filter(|file| file.is_file()))
}

/// What has this name beside each of Native's two programs.
fn of_native(home: &Home, name: &str) -> [PathBuf; 2] {
    let native = crate::native::dir(home);
    [native.join(name), native.join(crate::native::NATIVE).join(name)]
}

/// Whether Native loads what may be another maker's MFG Unlocker, by its name, and so leaves its own off: `begins` and
/// `is_unlocker` of its `render/mfg.rs`.
pub(crate) fn others_unlocker(home: &Home) -> bool {
    let is_one = |name: &String| {
        let name = name.to_ascii_lowercase();
        name == "winmm.dll" || name.replace(['-', '_', ' '], "").contains("mfgunlock")
    };
    winmm(home).next().is_some() || std::iter::once(home.mods()).chain(of_native(home, "mods")).any(|dir| there(&dir).iter().any(is_one))
}

fn versions_that(home: &Home, has: impl Fn(&Path) -> bool) -> Vec<String> {
    let versions = std::fs::read_dir(home.versions()).into_iter().flatten().flatten();
    let mut tags: Vec<String> = versions.filter(|e| has(&e.path())).map(|e| e.file_name().to_string_lossy().into_owned()).collect();
    tags.sort();
    tags
}

/// Classic goes by both names of the data folder, whichever is in use, and by the folder above its own; Native by
/// those beside its two programs. (`mod_folders` and `dirs_of` of their `mods.rs`.)
fn also(home: &Home, local: Option<&Path>) -> Vec<Also> {
    let classic = [home::FOLDER, home::FOLDER_BEFORE].into_iter().filter_map(|name| Some(local?.join(name).join("mods"))).chain([home.versions().join("mods")]);
    let used = std::fs::canonicalize(home.mods()).ok();
    classic
        .map(|dir| (crate::native::CLASSIC, dir))
        .chain(of_native(home, "mods").map(|dir| (crate::native::NATIVE, dir)))
        // (One data folder may be a link to the other.)
        .filter(|(_, dir)| std::fs::canonicalize(dir).is_ok_and(|at| Some(at) != used))
        .map(|(engine, dir)| Also { engine, mods: there(&dir), dir: dir.display().to_string() })
        .filter(|a| !a.mods.is_empty())
        .collect()
}

/// Adds what the player gave ([`add::add`]), with the game closed. `engine`: the folder of the Classic version chosen.
/// One with a loader of its own does not go in while that version has the menu of an earlier launcher on: the loader of
/// that one is beside the program, and there would be two.
pub fn add_given(home: &Home, engine: Option<&Path>, paths: &[PathBuf], base: &str, replace: bool) -> Result<add::Added, String> {
    if engine.is_some_and(|root| old_menu(root) == "on") && add::look(home, paths, base)?.loader {
        return Err("mods_old_menu".into());
    }
    Ok(add::add(home, paths, base, replace, false)?)
}

/// Turns a mod of the list on or off ([`add::set`]), and never on as a second loader ([`add_given`]).
pub fn set_given(home: &Home, engine: Option<&Path>, id: &str, on: bool) -> Result<Vec<String>, String> {
    if on && engine.is_some_and(|root| old_menu(root) == "on") && add::brings(home, id, LOADER) {
        return Err("mods_old_menu".into());
    }
    Ok(add::set(home, id, on, false)?)
}

/// Brings the mods of a version ([`add::bring`]), and never a second loader ([`add_given`]).
pub fn bring_given(home: &Home, engine: Option<&Path>, tag: &str) -> Result<add::Brought, String> {
    let loader = |dir: PathBuf| there(&dir).iter().any(|n| n.eq_ignore_ascii_case(LOADER));
    if engine.is_some_and(|root| old_menu(root) == "on") && crate::engine::tag_ok(tag) && loader(home.versions().join(tag).join("mods")) {
        return Err("mods_old_menu".into());
    }
    Ok(add::bring(home, tag, false)?)
}

/// [`turn_old_menu`], and never on beside a loader that the player has on in `mods`.
pub fn switch_old_menu(home: &Home, engine: &Path, on: bool) -> Result<(), String> {
    if on && home.mods().join(LOADER).is_file() {
        return Err("mod_two_loaders".into());
    }
    turn_old_menu(engine, on)
}

/// Held by whoever changes the mods, alone, and by every start until its game is closed: neither goes on over the other,
/// in this launcher or in another one that has the same folder. A start waits for a change, which is short; a change
/// only for a program that looks at the file, as an antivirus does.
pub fn hold(home: &Home, change: bool) -> Result<std::fs::File, String> {
    use std::os::windows::fs::OpenOptionsExt;
    let tries = if cfg!(test) { 3 } else if change { 15 } else { 100 };
    std::fs::create_dir_all(home.launcher()).map_err(|e| e.to_string())?;
    let file = home.launcher().join("mods.lock");
    let _ = std::fs::OpenOptions::new().write(true).create_new(true).open(&file);
    for at in 1.. {
        // (0: nobody else has it open; 1: only others that read it.)
        match std::fs::OpenOptions::new().read(true).share_mode(if change { 0 } else { 1 }).open(&file) {
            Err(e) if e.raw_os_error() == Some(32) && at < tries => std::thread::sleep(std::time::Duration::from_millis(100)),
            Err(e) if e.raw_os_error() == Some(32) => return Err("mods_busy".into()),
            done => return done.map_err(|e| e.to_string()),
        }
    }
    unreachable!()
}

/// Whether somebody is changing the mods at this moment: a start would wait for them, and perhaps in vain.
pub fn held(home: &Home) -> bool {
    use std::os::windows::fs::OpenOptionsExt;
    std::fs::OpenOptions::new().read(true).share_mode(1).open(home.launcher().join("mods.lock")).is_err_and(|e| e.raw_os_error() == Some(32))
}

/// What a session is noted with ("SUSPECT Menu + 2": the menu of an earlier launcher in the engine's folder and two mods
/// of the player's), `None` when nothing would load. With the loader of that menu in place and its own file not there,
/// the session is noted with that and not with the menu.
pub fn noted(home: &Home, engine: &Path) -> Option<String> {
    let menu = (old_menu(engine) == "on").then(|| if engine.join("plugins/vise-menu.asi").is_file() { sessions::MENU } else { sessions::NO_MENU });
    match (menu, there(&home.mods()).len()) {
        (Some(menu), 0) => Some(menu.into()),
        (Some(menu), n) => Some(format!("{menu} + {n}")),
        (None, 0) => None,
        (None, n) => Some(n.to_string()),
    }
}

/// Before a start: a menu that an earlier launcher put into `mods` goes out of it. One that cannot be moved stops no
/// start, and the next one tries again.
pub fn settle(home: &Home) {
    let _ = retire(home);
}

/// Before the folder of an engine is deleted: what a player may have put in it goes to the backups ([`add::keep`]), all
/// of it or none. The window says the error in its own words, with Windows' after `:`.
pub fn keep(home: &Home, tag: &str) -> Result<(), String> {
    add::keep(home, tag).map(drop).map_err(|e| match e {
        add::Error::Write(why) => format!("mods:{why}"),
        other => format!("mods:{}", other.code()),
    })
}

// ---- the menu that launchers up to 2.4.0 put beside an engine's program ----

/// Its loader, where that waits while the menu is off, and the note those launchers left.
const LOADER: &str = "xinput1_4.dll";
const ASIDE: &str = "community/vise.disabled";
const LOADER_NOTE: &str = "community/VISE-0.9.5.txt";
/// The SHA-256 of the loaders they put there. Any other is the player's own.
const LOADERS: &[&str] = &[
    "ccc77abc8a6218f569892cdd03187a24827c39c20e79e6403f654e48fbc9dfdd",
    "5d413b7a489c162140555534951ed3c1959bf840bb6c35de3ae3737add4ab6fc",
    #[cfg(test)]
    tests::LOADER_SHA,
];

/// "on": the menu that an earlier launcher put into this engine loads with it; "off": it was turned off; "": it has none.
pub fn old_menu(engine: &Path) -> &'static str {
    let plain = |name: &str| std::fs::symlink_metadata(engine.join(name)).is_ok_and(|m| m.is_file());
    let theirs = |name: &str| plain(name) && crate::update::sha256_file(&engine.join(name)).is_ok_and(|sha| LOADERS.contains(&sha.as_str()));
    if !plain(LOADER_NOTE) {
        ""
    } else if theirs(LOADER) {
        "on"
    } else if std::fs::symlink_metadata(engine.join(LOADER)).is_err() && theirs(ASIDE) {
        "off"
    } else {
        ""
    }
}

/// Turns it off, or on again: its loader is moved, and nothing else of it is touched.
pub fn turn_old_menu(engine: &Path, on: bool) -> Result<(), String> {
    let (from, to, now) = if on { (ASIDE, LOADER, "off") } else { (LOADER, ASIDE, "on") };
    if old_menu(engine) != now || std::fs::symlink_metadata(engine.join(to)).is_ok() {
        return Err("mod_changed".into());
    }
    patiently(|| std::fs::rename(engine.join(from), engine.join(to))).map_err(|_| "mod_write".into())
}

// ---- the menu that the first launchers put into `mods` ----

/// The data folders of an earlier menu: directly in `mods`, not links, with the note of the launcher that put it there.
/// A note that came with a mod of the player's is no launcher's, whatever it says.
fn noted_folders(home: &Home) -> Vec<PathBuf> {
    let Ok(entries) = std::fs::read_dir(home.mods()) else { return Vec::new() };
    let brought = |p: &Path| add::of_a_mod(home, &format!("{}/{NOTE}", p.file_name().unwrap_or_default().to_string_lossy()));
    entries.flatten().map(|e| e.path()).filter(|p| std::fs::symlink_metadata(p).is_ok_and(|m| m.is_dir()) && p.join(NOTE).is_file() && !brought(p)).collect()
}

/// The libraries of `mods` that those notes name, going by what is in them: one the player changed or put there is
/// none of them. With them, whether everything could be read: what one that could not is stays unknown.
fn put_in(dir: &Path, folders: &[PathBuf]) -> (Vec<String>, Result<(), String>) {
    let (mut names, mut hashes, mut read) = (Vec::new(), Vec::new(), Ok(()));
    if folders.is_empty() {
        return (names, read);
    }
    for folder in folders {
        match std::fs::read(folder.join(NOTE)) {
            Ok(note) => hashes.extend(String::from_utf8_lossy(&note).lines().skip(1).map(|l| l.trim().to_ascii_lowercase())),
            Err(e) => read = Err(e.to_string()),
        }
    }
    for name in there(dir) {
        match crate::update::sha256_file(&dir.join(&name)) {
            Ok(sha) if hashes.contains(&sha) => names.push(name),
            Ok(_) => {}
            Err(e) => read = Err(e),
        }
    }
    (names, read)
}

/// The names of the player's own libraries that wait.
fn waiting(dir: &Path) -> Vec<String> {
    files(dir).iter().filter_map(|n| n.strip_suffix(WAITS)).filter(|n| library(n)).map(str::to_string).collect()
}

/// Moves an earlier menu out of `mods`, all of it to one new folder of the backups, and gives the player's own
/// libraries that waited their names back. The host stays while the player has other plugins for it and no host of
/// their own waits. The data folder goes last: as long as it is there, the next start does the rest.
fn retire(home: &Home) -> Result<(), String> {
    let dir = home.mods();
    let folders = noted_folders(home);
    if folders.is_empty() {
        return Ok(());
    }
    let ((mut names, read), waits) = (put_in(&dir, &folders), waiting(&dir));
    let others = there(&dir).iter().filter(|n| !names.contains(n)).chain(&waits).any(|n| is(n, "asi"));
    if others && !waits.iter().any(|n| n.eq_ignore_ascii_case(HOST)) {
        names.retain(|n| !n.eq_ignore_ascii_case(HOST));
    }
    // What needs the host goes before it.
    names.sort_by_key(|n| is(n, "dll"));
    let to = backup(home, "old-menu");
    let away = |from: &Path| std::fs::rename(from, to.join(from.file_name().unwrap_or_default())).map_err(|e| e.to_string());
    let done = std::fs::create_dir_all(&to)
        .map_err(|e| e.to_string())
        .and_then(|()| {
            let moved = names.iter().try_for_each(|n| away(&dir.join(n)));
            // Whatever else went wrong, the player's own do not wait for it.
            give_back(&dir, &waits).map_err(|e| e.to_string()).and(moved)
        })
        .and(read)
        .and_then(|()| folders.iter().try_for_each(|f| away(f)));
    // An empty one only: Windows refuses the others.
    let _ = std::fs::remove_dir(&to);
    done
}

/// A folder of the backups that is not there yet.
pub(crate) fn backup(home: &Home, what: &str) -> PathBuf {
    let first = home.root.join("backups").join(format!("{what}-{}", home::now()));
    let more = (2..).map(|n| first.with_file_name(format!("{}-{n}", first.file_name().unwrap_or_default().to_string_lossy())));
    std::iter::once(first.clone()).chain(more).find(|p| !p.exists()).unwrap_or(first)
}

fn give_back(dir: &Path, waits: &[String]) -> std::io::Result<()> {
    let back = |name: &String| {
        let to = dir.join(name);
        if to.exists() { Ok(()) } else { std::fs::rename(dir.join(format!("{name}{WAITS}")), to) }
    };
    // Each is tried; the first that failed is told.
    waits.iter().map(back).fold(Ok(()), |all, one| all.and(one))
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::home::scratch::Scratch;
    use sha2::Digest;
    use std::collections::BTreeMap;

    fn sha(text: &str) -> String {
        hex::encode(sha2::Sha256::digest(text))
    }
    fn write(dir: &Path, name: &str, text: &str) {
        let file = dir.join(name);
        std::fs::create_dir_all(file.parent().unwrap()).unwrap();
        std::fs::write(file, text).unwrap();
    }
    /// Every file below `dir` with its bytes.
    fn tree(dir: &Path) -> BTreeMap<String, Vec<u8>> {
        let mut all = BTreeMap::new();
        let mut todo = vec![dir.to_path_buf()];
        while let Some(d) = todo.pop() {
            for e in std::fs::read_dir(d).into_iter().flatten().flatten() {
                if e.path().is_dir() {
                    todo.push(e.path());
                } else {
                    all.insert(e.path().strip_prefix(dir).unwrap().display().to_string().replace('\\', "/"), std::fs::read(e.path()).unwrap());
                }
            }
        }
        all
    }
    fn names(dir: &Path) -> Vec<String> {
        tree(dir).into_keys().collect()
    }
    /// The names on the player's list.
    fn own(home: &Home) -> Vec<String> {
        state(home, None, None).list.mods.into_iter().map(|m| m.name).collect()
    }
    /// `mods` as an earlier launcher left it with its menu on.
    fn earlier(home: &Home) -> PathBuf {
        let dir = home.mods();
        write(&dir, "OldMenu.asi", "its menu");
        write(&dir, "ViceHook.dll", "its host");
        write(&dir, "OldMenu/settings.ini", "the player's settings");
        write(&dir, "OldMenu/victory-suspect.txt", &[sha("the zip"), sha("its menu"), sha("its host")].join("\n"));
        dir
    }
    fn backups(home: &Home) -> Vec<PathBuf> {
        std::fs::read_dir(home.root.join("backups")).into_iter().flatten().flatten().map(|e| e.path()).collect()
    }
    /// Stands for the loader of an earlier launcher, by its SHA-256.
    const THEIRS: &str = "their loader";
    pub(super) const LOADER_SHA: &str = "123fc7d20a1eb1f1b3bdb662b86d51525f79f9600bc07d3930227690ddb753cd";
    /// An engine as a launcher up to 2.4.0 left it, with its menu on.
    fn with_menu(home: &Home) -> PathBuf {
        let root = home.versions().join("v2.4.0");
        for (name, text) in [(home::ENGINE_NAMES[1], "x"), (LOADER, THEIRS), ("vise_core.dll", "x"), ("vise.ini", "the player's settings"), (LOADER_NOTE, "x"), ("plugins/vise-menu.asi", "x")] {
            write(&root, name, text);
        }
        root
    }

    #[test]
    fn an_earlier_menu_is_taken_out_once_and_kept() {
        let s = Scratch::new("menu-retired");
        assert_eq!((retire(&s.0), s.0.mods().exists()), (Ok(()), false), "nothing is made without one");
        let dir = earlier(&s.0);
        assert!(own(&s.0).is_empty(), "it is not shown as the player's");
        retire(&s.0).unwrap();
        assert!(names(&dir).is_empty() && !dir.join("OldMenu").exists());
        let kept = backups(&s.0);
        assert_eq!(kept.len(), 1);
        assert!(kept[0].file_name().unwrap().to_string_lossy().starts_with("old-menu-"));
        assert_eq!(names(&kept[0]), ["OldMenu.asi", "OldMenu/settings.ini", "OldMenu/victory-suspect.txt", "ViceHook.dll"]);
        assert_eq!(std::fs::read_to_string(kept[0].join("OldMenu/settings.ini")).unwrap(), "the player's settings");
        // The next start has nothing more to do, whatever the player puts there meanwhile.
        write(&dir, "OldMenu.asi", "its menu");
        let before = tree(&s.0.root);
        retire(&s.0).unwrap();
        assert_eq!(tree(&s.0.root), before);
        // Another one in the same second gets a folder of its own.
        earlier(&s.0);
        std::fs::create_dir_all(backup(&s.0, "old-menu")).unwrap();
        retire(&s.0).unwrap();
        assert!(names(&dir).is_empty() && backups(&s.0).iter().filter(|b| names(b).len() == 4).count() == 2);
    }

    /// Its libraries went when it was turned off; its settings stayed.
    #[test]
    fn a_menu_that_was_off_leaves_its_folder() {
        let s = Scratch::new("menu-retired-off");
        let dir = earlier(&s.0);
        std::fs::remove_file(dir.join("OldMenu.asi")).unwrap();
        std::fs::remove_file(dir.join("ViceHook.dll")).unwrap();
        retire(&s.0).unwrap();
        assert!(names(&dir).is_empty());
        assert_eq!(names(&backups(&s.0)[0]), ["OldMenu/settings.ini", "OldMenu/victory-suspect.txt"]);
    }

    #[test]
    fn the_players_own_files_stay_as_they_are() {
        let s = Scratch::new("menu-own");
        let dir = earlier(&s.0);
        // Changed since it was put there; a library of the same words under another name is not: it is that library.
        write(&dir, "OldMenu.asi", "changed by the player");
        for (name, text) in [("trainer.asi", "x"), ("helper.dll", "x"), ("readme.txt", "its menu"), ("victory-suspect.txt", "not in a folder"), ("Trainer/data.ini", "x"), ("Trainer/deep/victory-suspect.txt", "-")] {
            write(&dir, name, text);
        }
        let mut wanted = tree(&dir);
        wanted.retain(|n, _| !n.starts_with("OldMenu/"));
        retire(&s.0).unwrap();
        assert_eq!(tree(&dir), wanted, "all but the folder of the earlier menu");
        assert_eq!(own(&s.0), ["OldMenu.asi", "ViceHook.dll", "helper.dll", "trainer.asi"]);
    }

    #[test]
    fn a_library_that_waited_gets_its_name_back() {
        let s = Scratch::new("menu-yours");
        let dir = earlier(&s.0);
        for (name, text) in [("OldMenu.asi.yours", "own menu"), ("ViceHook.dll.yours", "own host"), ("trainer.asi", "x"), ("trainer.asi.yours", "an older one"), ("notes.txt.yours", "x")] {
            write(&dir, name, text);
        }
        retire(&s.0).unwrap();
        assert_eq!(names(&dir), ["OldMenu.asi", "ViceHook.dll", "notes.txt.yours", "trainer.asi", "trainer.asi.yours"]);
        let text = |name: &str| std::fs::read_to_string(dir.join(name)).unwrap();
        assert_eq!((text("OldMenu.asi"), text("ViceHook.dll"), text("trainer.asi")), ("own menu".into(), "own host".into(), "x".into()));
        assert_eq!(names(&backups(&s.0)[0]).len(), 4, "the earlier ones are kept apart");
    }

    #[test]
    fn the_host_stays_for_the_players_other_plugins() {
        for (own, stays) in [("trainer.asi", true), ("OldMenu.asi.yours", true), ("helper.dll", false)] {
            let s = Scratch::new("menu-host");
            let dir = earlier(&s.0);
            write(&dir, own, "x");
            retire(&s.0).unwrap();
            assert_eq!(dir.join("ViceHook.dll").is_file(), stays, "{own}");
            assert!(dir.join(own.trim_end_matches(".yours")).is_file() && !dir.join("OldMenu").exists(), "{own}");
        }
    }

    /// Enough of a 64-bit library for the look at what is given.
    fn dll() -> Vec<u8> {
        let mut d = vec![0u8; 0x98];
        d[..2].copy_from_slice(b"MZ");
        d[0x3C] = 0x80;
        d[0x80..0x84].copy_from_slice(b"PE\0\0");
        d[0x84..0x86].copy_from_slice(&0x8664u16.to_le_bytes());
        d[0x96..0x98].copy_from_slice(&0x2022u16.to_le_bytes());
        d
    }

    #[test]
    fn the_window_gets_every_folder_an_engine_loads_apart() {
        let s = Scratch::new("mods-window");
        let (home, local) = (&s.0, s.0.root.join("local"));
        let root = home.versions().join("v2.4.0");
        let dir = earlier(home);
        for file in [dir.join("own.asi"), root.join("mods/of-that.asi"), root.join("mfg/MFGUnlocker.dll"), local.join("VIctorySuspect/mods/there.asi"), local.join("Suspect/mods/notes.txt"), home.root.join("native/native/mods/n.dll")] {
            write(file.parent().unwrap(), file.file_name().unwrap().to_str().unwrap(), "x");
        }
        let unlocker = root.join("mfg").join("MFGUnlocker.dll");
        write(&home.logs(), "1-runtime.log", &format!("2026-12-27T01:00:00.000000Z  WARN suspect::mods: MFG Unlocker failed to load path={} error=126\n", unlocker.display()));
        let boot = serde_json::to_value(state(home, Some(&root), Some(&local))).unwrap();
        let names = |list: &serde_json::Value| list.as_array().unwrap().iter().map(|m| m["name"].as_str().unwrap().to_string()).collect::<Vec<_>>();
        assert_eq!(names(&boot["mods"]), ["own.asi"], "none of the menu that goes at the next start");
        assert_eq!(boot["elsewhere"], serde_json::json!([{ "tag": "v2.4.0", "mods": ["of-that.asi"] }]));
        assert_eq!(boot["also"], serde_json::json!([
            { "engine": "classic", "dir": local.join("VIctorySuspect").join("mods").display().to_string(), "mods": ["there.asi"] },
            { "engine": "native", "dir": home.root.join("native").join("native").join("mods").display().to_string(), "mods": ["n.dll"] },
        ]));
        assert_eq!(boot["unlocker"], serde_json::json!({ "file": "MFGUnlocker.dll", "last": { "state": "failed", "file": "MFGUnlocker.dll", "error": 126 } }));
        // The log is as it was: what it said is known. It has more: it is read again.
        write(&home.logs(), "1-runtime.log", &format!("2026-12-27T01:00:00.000000Z  INFO suspect::mods: MFG Unlocker loaded (Backspace opens its menu) path={}\n", unlocker.display()));
        assert_eq!(state(home, Some(&root), None).unlocker.unwrap().last.state, "loaded");
        // The folder in use is not told twice, by whichever of its names.
        let own = Home { root: local.join("VIctorySuspect") };
        assert!(state(&own, None, Some(&local)).also.is_empty());
    }

    #[test]
    fn the_window_is_told_what_a_start_without_mods_has_all_the_same() {
        let s = Scratch::new("mods-winmm");
        let told = || serde_json::to_value(state(&s.0, None, None)).unwrap()["beside"].clone();
        let native = s.0.root.join("native");
        // Only those names, and only there: not another engine's, nor a mod's.
        for file in ["versions/v2.4.0/winmm.dll", "versions/v2.4.0/xinput1_4.dll", "mods/xinput1_4.dll", "mods/winmm.dll", "native/mods/winmm.dll", "native/native/other.dll"] {
            write(&s.0.root, file, "x");
        }
        std::fs::create_dir_all(native.join("winmm.dll")).unwrap();
        assert_eq!(told(), serde_json::json!([]));
        std::fs::remove_dir(native.join("winmm.dll")).unwrap();
        let (beside, below) = (native.join("winmm.dll"), native.join("native").join("winmm.dll"));
        write(&native, "native/winmm.dll", "x");
        assert_eq!(told(), serde_json::json!([below.display().to_string()]));
        write(&native, "winmm.dll", "y");
        let before = tree(&s.0.root);
        assert_eq!(told(), serde_json::json!([beside.display().to_string(), below.display().to_string()]));
        assert_eq!(tree(&s.0.root), before, "neither is touched");
        // The other name counts beside the game's program alone: a start without mods leaves out the one beside Native's own.
        write(&native, "xinput1_4.dll", "z");
        assert_eq!(told().as_array().unwrap().len(), 2);
        write(&native, "native/xinput1_4.dll", "z");
        assert_eq!(told()[2], serde_json::json!(native.join("native").join("xinput1_4.dll").display().to_string()));
    }

    #[test]
    fn the_window_knows_which_versions_still_have_the_radio() {
        let s = Scratch::new("mods-radio");
        let told = || state(&s.0, None, None).radio;
        write(&s.0.versions(), "v2.3.0/community/SUSPECT-SpotifyRadioSetup-2.0.1.exe", "never run");
        assert_eq!((told(), state(&s.0, None, None).before), (vec![], vec!["v2.3.0".to_string()]));
        write(&s.0.versions(), "v2.4.0/SpotifyRadio-pending-game.json", "{}");
        write(&s.0.versions(), "v2.3.0/SpotifyRadio-install.json", "{}");
        assert_eq!(told(), ["v2.3.0", "v2.4.0"]);
    }

    #[test]
    fn a_second_loader_waits_for_the_old_menu_to_be_off() {
        let s = Scratch::new("mods-two-loaders");
        let root = with_menu(&s.0);
        let given = s.0.root.join("given");
        std::fs::create_dir_all(&given).unwrap();
        for name in [LOADER, "own.asi"] {
            std::fs::write(given.join(name), dll()).unwrap();
        }
        let add = |name: &str| add_given(&s.0, Some(&root), &[given.join(name)], "", false);
        assert_eq!(add(LOADER).unwrap_err(), "mods_old_menu");
        assert!(!s.0.mods().exists());
        assert_eq!(add("own.asi").unwrap().look.files, ["own.asi"], "any other goes in");
        turn_old_menu(&root, false).unwrap();
        let id = add(LOADER).unwrap().id;
        assert!(there(&s.0.mods()).iter().any(|n| n == LOADER));
        // Nor by any other way: the menu on again, the mod on again, or one brought from a version.
        assert_eq!(switch_old_menu(&s.0, &root, true).unwrap_err(), "mod_two_loaders");
        set_given(&s.0, Some(&root), &id, false).unwrap();
        switch_old_menu(&s.0, &root, true).unwrap();
        assert_eq!(set_given(&s.0, Some(&root), &id, true).unwrap_err(), "mods_old_menu");
        write(&root, "mods/xinput1_4.dll", "x");
        assert_eq!(bring_given(&s.0, Some(&root), "v2.4.0").unwrap_err(), "mods_old_menu");
        assert!(root.join("mods/xinput1_4.dll").is_file() && !s.0.mods().join(LOADER).exists());
    }

    /// A ZIP may bring a note like that of an earlier launcher, with the SHA-256 of another mod in it.
    #[test]
    fn a_note_that_a_mod_brought_takes_nothing_out() {
        let s = Scratch::new("mods-false-note");
        let given = s.0.root.join("given");
        std::fs::create_dir_all(given.join("x")).unwrap();
        std::fs::write(given.join("hostile.asi"), dll()).unwrap();
        write(&s.0.mods(), "good.asi", "good");
        std::fs::write(given.join("x").join(NOTE), format!("zip\n{}\n", sha("good"))).unwrap();
        add_given(&s.0, None, &[given], "", false).unwrap();
        let before = tree(&s.0.mods());
        settle(&s.0);
        assert_eq!(tree(&s.0.mods()), before);
        assert_eq!(own(&s.0), ["hostile", "good.asi"].map(|n| if n == "hostile" { "given" } else { n }));
    }

    #[test]
    fn a_menu_that_cannot_be_moved_stops_no_start() {
        use std::os::windows::fs::OpenOptionsExt;
        let s = Scratch::new("menu-stuck");
        let dir = earlier(&s.0);
        write(&dir, "OldMenu.asi.yours", "own menu");
        // No folder can be made where a file is: nothing is touched.
        write(&s.0.root, "backups", "a file");
        let before = tree(&dir);
        settle(&s.0);
        assert_eq!(tree(&dir), before);
        std::fs::remove_file(s.0.root.join("backups")).unwrap();
        // Another program holds one of the two libraries: the note stays, and the next start does the rest.
        let held = std::fs::OpenOptions::new().read(true).share_mode(0).open(dir.join("ViceHook.dll")).unwrap();
        settle(&s.0);
        assert!(dir.join("OldMenu/victory-suspect.txt").is_file());
        assert_eq!(own(&s.0), ["OldMenu.asi", "ViceHook.dll"], "what cannot be read is not known to be the earlier launcher's");
        assert_eq!(std::fs::read_to_string(dir.join("OldMenu.asi")).unwrap(), "own menu", "it does not wait for the rest");
        drop(held);
        settle(&s.0);
        assert_eq!(names(&dir), ["OldMenu.asi", "ViceHook.dll"], "the player's own, and the host it needs");
    }

    #[test]
    fn a_start_and_a_change_wait_for_each_other() {
        let s = Scratch::new("mods-hold");
        let (one, two) = (hold(&s.0, false).unwrap(), hold(&s.0, false).unwrap());
        assert_eq!(hold(&s.0, true).unwrap_err(), "mods_busy", "a game is open");
        drop((one, two));
        let change = hold(&s.0, true).unwrap();
        assert_eq!((hold(&s.0, false).unwrap_err(), hold(&s.0, true).unwrap_err()), ("mods_busy".into(), "mods_busy".into()));
        // Native does not start over it, whatever is to be started.
        assert_eq!(crate::native::play(&s.0, &Default::default(), "", "", None, &|_| {}).map(drop).unwrap_err(), "mods_busy");
        drop(change);
        assert!(hold(&s.0, false).is_ok());
        // Another program that looks at the file for a moment stops no change.
        let looks = std::fs::File::open(s.0.launcher().join("mods.lock")).unwrap();
        let other = std::thread::spawn(move || {
            std::thread::sleep(std::time::Duration::from_millis(120));
            drop(looks);
        });
        assert!(hold(&s.0, true).is_ok());
        other.join().unwrap();
    }

    #[test]
    fn a_start_puts_nothing_anywhere() {
        let s = Scratch::new("mods-none");
        settle(&s.0);
        assert!(names(&s.0.root).is_empty());
        let root = s.0.versions().join("v3.0.0");
        write(&root, home::ENGINE_EXE, "x");
        write(&s.0.mods(), "own.asi", "x");
        let before = tree(&s.0.root);
        settle(&s.0);
        assert_eq!(tree(&s.0.root), before);
        let now = state(&s.0, Some(&root), None);
        assert_eq!((own(&s.0), now.menu, now.before, noted(&s.0, &root).as_deref()), (vec!["own.asi".to_string()], "", Vec::new(), Some("1")));
    }

    #[test]
    fn the_menu_of_an_earlier_launcher_is_turned_off_and_on_again() {
        let s = Scratch::new("menu-old");
        let root = with_menu(&s.0);
        let before = tree(&root);
        settle(&s.0);
        assert_eq!(tree(&root), before, "a start leaves it as it is");
        assert_eq!((state(&s.0, Some(&root), None).menu, noted(&s.0, &root).as_deref()), ("on", Some("SUSPECT Menu")));
        assert_eq!(turn_old_menu(&root, true), Err("mod_changed".into()), "on already");
        turn_old_menu(&root, false).unwrap();
        assert_eq!((state(&s.0, Some(&root), None).menu, noted(&s.0, &root)), ("off", None));
        write(&s.0.versions().join("v3.0.0"), home::ENGINE_EXE, "x");
        assert_eq!(state(&s.0, None, None).before, ["v2.4.0"], "whichever is chosen, and on or off");
        let mut wanted = before.clone();
        let loader = wanted.remove(LOADER).unwrap();
        wanted.insert(ASIDE.into(), loader);
        assert_eq!(tree(&root), wanted, "its loader is moved, and nothing else");
        turn_old_menu(&root, true).unwrap();
        assert_eq!(tree(&root), before);
        // Its own file is gone (an antivirus, as a rule): the session does not say that it was there.
        std::fs::remove_file(root.join("plugins/vise-menu.asi")).unwrap();
        write(&s.0.mods(), "own.asi", "x");
        assert_eq!(noted(&s.0, &root).as_deref(), Some("VISE (menu missing) + 1"));
    }

    #[test]
    fn a_loader_of_the_players_own_is_left_alone() {
        let s = Scratch::new("menu-theirs");
        let root = with_menu(&s.0);
        // Something waits in that place already: turning the menu off does not go over it.
        write(&root, ASIDE, "another");
        let before = tree(&root);
        assert_eq!((turn_old_menu(&root, false), tree(&root)), (Err("mod_changed".into()), before));
        std::fs::remove_file(root.join(ASIDE)).unwrap();
        write(&root, LOADER, "the player's");
        assert_eq!((old_menu(&root), turn_old_menu(&root, false)), ("", Err("mod_changed".into())));
        write(&root, LOADER, THEIRS);
        std::fs::remove_file(root.join(LOADER_NOTE)).unwrap();
        assert_eq!(old_menu(&root), "", "without the note nobody knows who put it there");
    }

    #[test]
    fn the_mods_of_an_engine_are_kept_when_it_is_deleted() {
        use std::os::windows::fs::OpenOptionsExt;
        let s = Scratch::new("mods-kept");
        let root = with_menu(&s.0);
        write(&root, "mods/own.asi", "own");
        write(&root, "scripts/deep/own.luau", "own");
        let before = tree(&root);
        // A program holds the last of them: the others come back, and the engine is not deleted.
        let held = std::fs::OpenOptions::new().read(true).share_mode(0).open(root.join("vise.ini")).unwrap();
        assert!(crate::update::remove_engine(&s.0, "v2.4.0").unwrap_err().starts_with("mods:"));
        drop(held);
        assert_eq!((tree(&root), backups(&s.0).len()), (before, 0));
        // The same with a file of the engine itself: its mods do not go to the backups from under a version that stays.
        write(&root, "xess/libxess.dll", "x");
        let before = tree(&root);
        let held = std::fs::OpenOptions::new().read(true).share_mode(1).open(root.join("xess/libxess.dll")).unwrap();
        assert!(crate::update::remove_engine(&s.0, "v2.4.0").unwrap_err().starts_with("mods:libxess.dll"));
        drop(held);
        assert_eq!((tree(&root), backups(&s.0).len()), (before, 0));
        crate::update::remove_engine(&s.0, "v2.4.0").unwrap();
        assert!(!root.exists());
        let kept = backups(&s.0);
        assert!(kept.len() == 1 && kept[0].file_name().unwrap().to_string_lossy().starts_with("mods-v2.4.0-"));
        assert_eq!(names(&kept[0]), ["community/VISE-0.9.5.txt", "mods/own.asi", "plugins/vise-menu.asi", "scripts/deep/own.luau", "vise.ini", "vise_core.dll", "xinput1_4.dll"]);
        // An engine without any leaves no folder.
        write(&root, home::ENGINE_EXE, "x");
        crate::update::remove_engine(&s.0, "v2.4.0").unwrap();
        assert!(!root.exists() && backups(&s.0).len() == 1);
    }
}
