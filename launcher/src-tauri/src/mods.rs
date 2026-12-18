// SPDX-License-Identifier: GPL-3.0-or-later
//! The mod menu (Bogdy Menu, story mode) and the player's own mods. After VIctory Bogdy's launcher
//! (`menus.rs`, see NOTICE.md): off until the player turns it on, put in place at each start, its
//! settings and bookmarks kept when it is turned off. Here it is one folder of ours, `mods`, that
//! every engine version loads (`BOGDY_MODS_DIR`), and the menu comes inside this program.
//!
//! Only the menu's own files are replaced or taken out, and only where this launcher put them: a menu or
//! a host of the player's own is set aside (`<name>.yours`) while ours is on, and put back after.

use crate::home::Home;
use serde::Serialize;
use sha2::Digest;
use std::io::{Cursor, Read};
use std::path::{Path, PathBuf};

/// The ZIP of `scripts/build-menu.ps1` (`build.rs`); empty when this launcher was built without it.
static MENU: &[u8] = include_bytes!(concat!(env!("OUT_DIR"), "/bogdy-menu.zip"));
const MENU_ASI: &str = "BogdyMenu.asi";
/// The plugin host; it also loads the player's own `.asi` files of the folder.
const HOST: &str = "ViceHook.dll";
const DATA: &str = "BogdyMenu";
const LICENCES: &str = "BogdyMenu/licenses";
/// In the menu's data folder: the SHA-256 of the ZIP its files came from (`-` until they are all
/// there), then that of each library this launcher put in. It is written before them, so that a start
/// that stopped half-way can be undone.
const NOTE: &str = "victory-suspect.txt";

#[derive(Serialize, Clone, Debug, Default, PartialEq)]
pub struct State {
    /// This launcher brings the menu.
    pub included: bool,
    /// The player's own mods in the folder.
    pub own: Vec<String>,
}

fn is(name: &str, ext: &str) -> bool {
    Path::new(name).extension().is_some_and(|e| e.eq_ignore_ascii_case(ext))
}

/// What the engine loads from the folder: its `.asi` and `.dll` files.
fn there(dir: &Path) -> Vec<String> {
    let Ok(entries) = std::fs::read_dir(dir) else { return Vec::new() };
    let mut names: Vec<String> = entries.flatten().filter(|e| e.path().is_file()).map(|e| e.file_name().to_string_lossy().into_owned()).filter(|n| is(n, "asi") || is(n, "dll")).collect();
    names.sort();
    names
}

fn note(dir: &Path) -> PathBuf {
    dir.join(DATA).join(NOTE)
}

fn sha(bytes: &[u8]) -> String {
    hex::encode(sha2::Sha256::digest(bytes))
}

/// A library of the folder that this launcher put there, going by what is in it.
fn ours(dir: &Path, name: &str) -> bool {
    let Ok(noted) = std::fs::read_to_string(note(dir)) else { return false };
    [MENU_ASI, HOST].iter().any(|n| n.eq_ignore_ascii_case(name)) && std::fs::read(dir.join(name)).is_ok_and(|b| noted.lines().skip(1).any(|l| l == sha(&b)))
}

/// The folder's mods without the menu's two files.
fn own(dir: &Path) -> Vec<String> {
    there(dir).into_iter().filter(|n| !ours(dir, n)).collect()
}

pub fn state(home: &Home) -> State {
    State { included: !MENU.is_empty(), own: own(&home.mods()) }
}

/// What a session is noted with ("Bogdy Menu + 2": the menu and two mods of the player's), `None`
/// when nothing would load.
pub fn noted(home: &Home) -> Option<String> {
    let dir = home.mods();
    let (all, own) = (there(&dir), own(&dir).len());
    let menu = all.iter().any(|n| n.eq_ignore_ascii_case(MENU_ASI) && ours(&dir, n));
    match (menu, own) {
        (true, 0) => Some("Bogdy Menu".into()),
        (true, n) => Some(format!("Bogdy Menu + {n}")),
        (false, 0) => None,
        (false, n) => Some(n.to_string()),
    }
}

/// Before a start: the menu's files in the folder, or its two libraries out of it.
pub fn settle(home: &Home, on: bool) -> Result<(), String> {
    let done = if on && !MENU.is_empty() { put(&home.mods(), MENU) } else { take_out(&home.mods()) };
    done.map_err(|e| format!("mods:{e}"))
}

/// The menu's licence texts, put in their folder when they are not there yet.
pub fn licences(home: &Home) -> Result<PathBuf, String> {
    unpack(&home.mods(), MENU, |name| name.starts_with(LICENCES))?;
    Ok(home.mods().join(LICENCES))
}

fn put(dir: &Path, zip: &[u8]) -> Result<(), String> {
    let whole = sha(zip);
    let note = note(dir);
    let before = std::fs::read_to_string(&note).unwrap_or_default();
    let fresh = before.lines().next() == Some(whole.as_str());
    let libraries = libraries(zip)?;
    let write = |first: &str, shas: Vec<&str>| std::fs::write(&note, [&[first], &shas[..]].concat().join("\n")).map_err(|e| format!("{NOTE}: {e}"));
    let new = || libraries.iter().map(|(_, sha)| sha.as_str());
    for (name, sha_) in &libraries {
        let file = dir.join(name);
        if std::fs::read(&file).is_ok_and(|b| sha(&b) != *sha_) && !ours(dir, name) {
            std::fs::rename(&file, aside(dir, name)).map_err(|e| format!("{name}: {e}"))?;
        }
    }
    if !fresh {
        std::fs::create_dir_all(dir.join(DATA)).map_err(|e| format!("{DATA}: {e}"))?;
        write("-", before.lines().skip(1).chain(new()).collect())?;
    }
    // The two libraries are compared at each start (an antivirus may have taken one); the data only
    // when the menu is another one, so that nothing of the player's is undone.
    unpack(dir, zip, |name| !fresh || name.components().count() == 1)?;
    if !fresh {
        write(&whole, new().collect())?;
    }
    match [MENU_ASI, HOST].iter().find(|n| !dir.join(n).is_file()) {
        Some(gone) => Err(format!("{gone} is missing")),
        None => Ok(()),
    }
}

/// The ZIP's libraries (they are not in a folder) with the SHA-256 of each.
fn libraries(zip: &[u8]) -> Result<Vec<(String, String)>, String> {
    let mut z = zip::ZipArchive::new(Cursor::new(zip)).map_err(|e| e.to_string())?;
    let mut all = Vec::new();
    for name in [MENU_ASI, HOST] {
        let mut bytes = Vec::new();
        z.by_name(name).map_err(|e| format!("{name}: {e}"))?.read_to_end(&mut bytes).map_err(|e| e.to_string())?;
        all.push((name.to_string(), sha(&bytes)));
    }
    Ok(all)
}

/// Where a library of the player's own waits; the first name is the one that is put back.
fn aside(dir: &Path, name: &str) -> PathBuf {
    let first = dir.join(format!("{name}.yours"));
    if !first.exists() {
        return first;
    }
    (2..).map(|n| dir.join(format!("{name}.yours-{n}"))).find(|p| !p.exists()).unwrap_or(first)
}

/// Writes the ZIP's files that `wanted` picks, where they are not already the same.
fn unpack(dir: &Path, zip: &[u8], wanted: impl Fn(&Path) -> bool) -> Result<(), String> {
    let mut z = zip::ZipArchive::new(Cursor::new(zip)).map_err(|e| e.to_string())?;
    for i in 0..z.len() {
        let mut f = z.by_index(i).map_err(|e| e.to_string())?;
        let name = f.enclosed_name().filter(|_| !f.is_symlink()).ok_or("a name in the ZIP")?;
        if f.is_dir() || !wanted(&name) {
            continue;
        }
        let mut bytes = Vec::new();
        f.read_to_end(&mut bytes).map_err(|e| e.to_string())?;
        let to = dir.join(&name);
        if std::fs::read(&to).is_ok_and(|b| b == bytes) {
            continue;
        }
        std::fs::create_dir_all(to.parent().ok_or("no folder")?).map_err(|e| e.to_string())?;
        std::fs::write(&to, &bytes).map_err(|e| format!("{}: {e}", name.display()))?;
    }
    Ok(())
}

fn take_out(dir: &Path) -> Result<(), String> {
    if !note(dir).is_file() {
        return Ok(());
    }
    let others = own(dir).iter().any(|n| is(n, "asi"));
    for name in [MENU_ASI, HOST] {
        let (file, theirs) = (dir.join(name), dir.join(format!("{name}.yours")));
        if ours(dir, name) && (theirs.is_file() || !(name == HOST && others)) {
            std::fs::remove_file(&file).map_err(|e| format!("{name}: {e}"))?;
        }
        if theirs.is_file() && !file.exists() {
            std::fs::rename(&theirs, &file).map_err(|e| format!("{name}: {e}"))?;
        }
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::home::scratch::Scratch;
    use std::io::Write;

    fn menu(asi: &str, words: &str) -> Vec<u8> {
        let mut z = zip::ZipWriter::new(Cursor::new(Vec::new()));
        for (name, text) in [("BogdyMenu.asi", asi), ("ViceHook.dll", "host"), ("BogdyMenu/peds.txt", words), ("BogdyMenu/licenses/LICENSE.txt", "MIT")] {
            z.start_file(name, zip::write::SimpleFileOptions::default()).unwrap();
            z.write_all(text.as_bytes()).unwrap();
        }
        z.finish().unwrap().into_inner()
    }
    fn text(dir: &Path, name: &str) -> Option<String> {
        std::fs::read_to_string(dir.join(name)).ok()
    }

    #[test]
    fn should_put_the_menu_in_and_take_it_out_with_the_players_data_kept() {
        let s = Scratch::new("menu");
        let dir = s.0.mods();
        take_out(&dir).unwrap();
        assert!(!dir.exists() && noted(&s.0).is_none(), "nothing is made for a menu that was never on");
        put(&dir, &menu("one", "a")).unwrap();
        assert_eq!((noted(&s.0), own(&dir)), (Some("Bogdy Menu".into()), Vec::new()));
        std::fs::write(dir.join("BogdyMenu").join("settings.ini"), "mine").unwrap();
        std::fs::write(dir.join("BogdyMenu").join("peds.txt"), "changed by the player").unwrap();
        std::fs::remove_file(dir.join("ViceHook.dll")).unwrap();
        put(&dir, &menu("one", "a")).unwrap();
        assert_eq!(text(&dir, "ViceHook.dll").as_deref(), Some("host"), "a library that went missing comes back");
        assert_eq!(text(&dir, "BogdyMenu/peds.txt").as_deref(), Some("changed by the player"));
        put(&dir, &menu("two", "b")).unwrap();
        assert_eq!((text(&dir, "BogdyMenu.asi"), text(&dir, "BogdyMenu/peds.txt")), (Some("two".into()), Some("b".into())), "another menu brings its files");
        take_out(&dir).unwrap();
        assert!(there(&dir).is_empty() && noted(&s.0).is_none());
        assert_eq!(text(&dir, "BogdyMenu/settings.ini").as_deref(), Some("mine"));
    }

    #[test]
    fn should_leave_the_players_own_mods_and_what_they_need() {
        let s = Scratch::new("own-mods");
        let dir = s.0.mods();
        std::fs::create_dir_all(&dir).unwrap();
        std::fs::write(dir.join("BogdyMenu.asi"), "the player's").unwrap();
        take_out(&dir).unwrap();
        assert_eq!(text(&dir, "BogdyMenu.asi").as_deref(), Some("the player's"), "not ours: no note");
        assert_eq!(noted(&s.0).as_deref(), Some("1"));
        put(&dir, &menu("one", "a")).unwrap();
        std::fs::write(dir.join("trainer.asi"), "x").unwrap();
        std::fs::write(dir.join("readme.txt"), "x").unwrap();
        assert_eq!(noted(&s.0).as_deref(), Some("Bogdy Menu + 1"));
        take_out(&dir).unwrap();
        assert_eq!(there(&dir), ["BogdyMenu.asi", "ViceHook.dll", "trainer.asi"], "the host stays for the player's plugin");
        assert_eq!(text(&dir, "BogdyMenu.asi").as_deref(), Some("the player's"), "theirs is put back");
        assert_eq!(noted(&s.0).as_deref(), Some("2"));
        std::fs::write(dir.join("ViceHook.dll"), "the player's host").unwrap();
        take_out(&dir).unwrap();
        assert_eq!((text(&dir, "BogdyMenu.asi"), text(&dir, "ViceHook.dll")), (Some("the player's".into()), Some("the player's host".into())), "off again: nothing of theirs is taken");
        put(&dir, &menu("one", "a")).unwrap();
        take_out(&dir).unwrap();
        assert_eq!(text(&dir, "ViceHook.dll").as_deref(), Some("the player's host"));
    }

    #[test]
    fn should_undo_a_start_that_stopped_half_way() {
        let s = Scratch::new("half-menu");
        let dir = s.0.mods();
        // A folder in the host's place: the menu's library is written and the host is refused.
        std::fs::create_dir_all(dir.join("ViceHook.dll")).unwrap();
        assert!(put(&dir, &menu("one", "a")).is_err());
        assert_eq!(there(&dir), ["BogdyMenu.asi"]);
        assert!(own(&dir).is_empty(), "it is not shown as the player's");
        take_out(&dir).unwrap();
        assert!(there(&dir).is_empty() && noted(&s.0).is_none());
        std::fs::remove_dir(dir.join("ViceHook.dll")).unwrap();
        put(&dir, &menu("one", "a")).unwrap();
        assert_eq!((there(&dir).len(), noted(&s.0)), (2, Some("Bogdy Menu".into())), "the next start repairs it");
        assert!(put(&dir, &menu("two", "b")).is_ok() && take_out(&dir).is_ok() && there(&dir).is_empty());
    }

    #[test]
    fn should_refuse_a_name_outside_the_folder() {
        let s = Scratch::new("menu-names");
        let mut z = zip::ZipWriter::new(Cursor::new(Vec::new()));
        z.start_file("../out.asi", zip::write::SimpleFileOptions::default()).unwrap();
        let zip = z.finish().unwrap().into_inner();
        assert!(put(&s.0.mods(), &zip).is_err() && !s.0.root.join("out.asi").exists());
    }

    /// With the menu in this build: what it holds is what the launcher says it puts in place.
    #[test]
    fn should_bring_the_whole_menu_when_it_is_included() {
        if MENU.is_empty() {
            return;
        }
        let s = Scratch::new("real-menu");
        settle(&s.0, true).unwrap();
        let dir = s.0.mods();
        assert!(std::fs::read(dir.join(MENU_ASI)).unwrap().starts_with(b"MZ") && std::fs::read(dir.join(HOST)).unwrap().starts_with(b"MZ"));
        assert!(dir.join(DATA).join("locales").join("es-MX.ini").is_file() && licences(&s.0).unwrap().join("BogdyMenu-LICENSE.txt").is_file());
        settle(&s.0, false).unwrap();
        assert!(there(&dir).is_empty());
    }
}
