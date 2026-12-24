// SPDX-License-Identifier: GPL-3.0-or-later
//! The mod menu (Bogdy Menu, story mode) and the player's own mods. After VIctory Bogdy's launcher
//! (`menus.rs`, see NOTICE.md): put in place at each start while it is on (it is, unless the player
//! turns it off), its settings and bookmarks kept when it is turned off. Here it is one folder of ours,
//! `mods`, that every engine version loads (`SUSPECT_MODS_DIR`).
//!
//! The menu is neither inside this program nor downloaded: it comes in the engine package, the way
//! VIctory Bogdy's launcher takes Bogdy Menu from a game version (`bundled_zip`). That is a version's
//! `mods\BogdyMenu-<version>-suspect.zip`, with the ZIP's SHA-256 as the first word of the
//! `<zip>.sha256` beside it. A start takes the selected version's own, else that of the newest other
//! installed version that has one, else none: then the menu cannot be put in place and the folder is
//! left as it is. A package of a program that is installed already gives that version the menu it
//! brings, when it has none ([`add_to`]). The engine loads only the `.dll` and `.asi` files of its own
//! `mods` folder, so the ZIP there never loads by itself: this launcher's switch alone puts the menu in
//! place or takes it out.
//!
//! Only the menu's own files are replaced or taken out, and only where this launcher put them: a menu or
//! a host of the player's own is set aside (`<name>.yours`) while ours is on, and put back after.

use crate::home::{Config, Home};
use serde::Serialize;
use sha2::Digest;
use std::io::{Cursor, Read};
use std::path::{Component, Path, PathBuf};

const MENU_ASI: &str = "BogdyMenu.asi";
/// The plugin host; it also loads the player's own `.asi` files of the folder.
const HOST: &str = "ViceHook.dll";
const DATA: &str = "BogdyMenu";
const LICENCES: &str = "BogdyMenu/licenses";
/// In the menu's data folder: the SHA-256 of the ZIP its files came from (`-` until they are all
/// there), then that of each library this launcher put in. It is written before them, so that a start
/// that stopped half-way can be undone.
const NOTE: &str = "victory-suspect.txt";
/// The menu's ZIP in an engine version's `mods` folder (`scripts/package-engine.ps1`), named as
/// VIctory Bogdy's `BogdyMenu-<version>-victory.zip`: `BogdyMenu-<version>-suspect.zip`.
const ZIP_HEAD: &str = "BogdyMenu-";
const ZIP_TAIL: &str = "-suspect.zip";
/// The most a menu ZIP may weigh, as in VIctory Bogdy's launcher (ours is under 7 MB).
const ZIP_MOST: u64 = 64 << 20;

#[derive(Serialize, Clone, Debug, Default, PartialEq)]
pub struct State {
    /// An installed engine version brings the menu ([`found`]): a start can put it in place.
    pub available: bool,
    /// The menu this launcher put in the folder is there: it loads while it is on, and the switch can
    /// take it out even when no version brings it any more.
    pub placed: bool,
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

/// Our menu's library is in the folder: an earlier start put it there.
fn placed(dir: &Path) -> bool {
    there(dir).iter().any(|n| n.eq_ignore_ascii_case(MENU_ASI) && ours(dir, n))
}

/// The version in a menu ZIP's name (`BogdyMenu-1.0.0-suspect.zip`: `1.0.0`); `None` for any other
/// name. Only letters, digits, dots and dashes go between the two ends.
fn zip_version(name: &str) -> Option<&str> {
    let v = name.strip_prefix(ZIP_HEAD)?.strip_suffix(ZIP_TAIL)?;
    (!v.is_empty() && v.bytes().all(|b| b.is_ascii_alphanumeric() || b == b'.' || b == b'-')).then_some(v)
}

/// Where a menu ZIP's SHA-256 is written: `<zip>.sha256`.
fn sidecar(zip: &Path) -> PathBuf {
    let mut side = zip.as_os_str().to_owned();
    side.push(".sha256");
    PathBuf::from(side)
}

/// An entry's name below the folder it is unpacked to; `None` for a link, an empty name, or one that
/// is absolute, names a drive or holds `..` anywhere.
fn inside<R: Read>(f: &zip::read::ZipFile<'_, R>) -> Option<PathBuf> {
    let simple = |n: &PathBuf| !n.as_os_str().is_empty() && n.components().all(|c| matches!(c, Component::Normal(_) | Component::CurDir));
    // On Linux `C:` is a folder name, but the engine reads it through Wine as a drive.
    f.enclosed_name().filter(|n| !f.is_symlink() && !f.name().contains(':') && simple(n))
}

/// A ZIP the menu can come from: its two libraries at the root, and every name [`inside`] the folder.
fn usable(zip: &[u8]) -> bool {
    let Ok(mut z) = zip::ZipArchive::new(Cursor::new(zip)) else { return false };
    [MENU_ASI, HOST].iter().all(|n| z.index_for_name(n).is_some()) && (0..z.len()).all(|i| z.by_index_raw(i).is_ok_and(|f| inside(&f).is_some()))
}

/// The bytes of a menu ZIP, when it and its `.sha256` are plain files (not links), the ZIP is at most
/// [`ZIP_MOST`] and [`usable`], and its SHA-256 is the first word of the `.sha256` (in any case), as
/// VIctory Bogdy's launcher reads it.
fn checked(zip: &Path) -> Option<Vec<u8>> {
    let side = sidecar(zip);
    let plain = |p: &Path| std::fs::symlink_metadata(p).ok().filter(|m| m.file_type().is_file()).map(|m| m.len());
    if plain(zip)? > ZIP_MOST || plain(&side)? > 4096 {
        return None;
    }
    let want = std::fs::read_to_string(&side).ok()?.split_whitespace().next()?.to_ascii_lowercase();
    if want.len() != 64 || !want.bytes().all(|b| b.is_ascii_hexdigit()) {
        return None;
    }
    let bytes = std::fs::read(zip).ok()?;
    (sha(&bytes) == want && usable(&bytes)).then_some(bytes)
}

/// The menu ZIP of one version's folder that passes [`checked`], the newest by its name when there are
/// several, with its bytes. Nothing but `mods\BogdyMenu-<version>-suspect.zip` names is looked at.
fn menu_in(version: &Path) -> Option<(PathBuf, Vec<u8>)> {
    let mods = version.join("mods");
    let mut names: Vec<String> = std::fs::read_dir(&mods).ok()?.flatten().filter_map(|e| e.file_name().into_string().ok()).filter(|n| zip_version(n).is_some()).collect();
    names.sort_by_cached_key(|n| std::cmp::Reverse(crate::engine::version_key(zip_version(n).unwrap_or_default())));
    names.iter().map(|n| mods.join(n)).find_map(|zip| checked(&zip).map(|bytes| (zip, bytes)))
}

/// The menu ZIP for a start with `cfg`: the selected version's own (the one [`crate::engine::chosen`]
/// plays), else that of the newest other installed version that has one, else none.
fn found(home: &Home, cfg: &Config) -> Option<Vec<u8>> {
    let chosen = crate::engine::chosen(home, cfg).map(|i| i.tag);
    let others = crate::engine::installed(home).into_iter().map(|i| i.tag).filter(|t| Some(t) != chosen.as_ref());
    chosen.clone().into_iter().chain(others).find_map(|tag| menu_in(&home.versions().join(tag)).map(|(_, bytes)| bytes))
}

/// A name inside an engine package that is one of the menu's two files there: `mods/<menu ZIP>` or
/// `mods/<menu ZIP>.sha256`.
pub fn in_package(name: &Path) -> bool {
    let mut parts = name.components();
    match (parts.next(), parts.next(), parts.next()) {
        (Some(Component::Normal(dir)), Some(Component::Normal(file)), None) if dir == "mods" => file.to_str().is_some_and(|f| zip_version(f.strip_suffix(".sha256").unwrap_or(f)).is_some()),
        _ => false,
    }
}

/// `from` (an engine package's folder, or the menu's two files of one, [`in_package`]) brings a menu that
/// passes [`checked`], and the installed `version` has none.
pub fn adds(version: &Path, from: &Path) -> bool {
    menu_in(version).is_none() && menu_in(from).is_some()
}

/// Gives an installed version the menu that `from` brings, when [`adds`]: a package made again with Bogdy
/// Menu, of a program that is installed already, still brings it. Only the ZIP and its `.sha256` are
/// copied, the ZIP first (one without the other is passed over). `Ok(false)`: nothing to add.
pub fn add_to(version: &Path, from: &Path) -> Result<bool, String> {
    if menu_in(version).is_some() {
        return Ok(false);
    }
    let Some((zip, _)) = menu_in(from) else { return Ok(false) };
    let to = version.join("mods").join(zip.file_name().ok_or("no name")?);
    // Over a file of that name that failed its check, never over a link or a folder.
    if [&to, &sidecar(&to)].iter().any(|p| std::fs::symlink_metadata(p).is_ok_and(|m| !m.file_type().is_file())) {
        return Err("mods: not a file".into());
    }
    std::fs::create_dir_all(version.join("mods")).map_err(|e| e.to_string())?;
    std::fs::copy(&zip, &to).map_err(|e| e.to_string())?;
    std::fs::copy(sidecar(&zip), sidecar(&to)).map_err(|e| e.to_string())?;
    Ok(menu_in(version).is_some())
}

pub fn state(home: &Home, cfg: &Config) -> State {
    let dir = home.mods();
    State { available: found(home, cfg).is_some(), placed: placed(&dir), own: own(&dir) }
}

/// What a session is noted with ("Bogdy Menu + 2": the menu and two mods of the player's), `None`
/// when nothing would load.
pub fn noted(home: &Home) -> Option<String> {
    let dir = home.mods();
    match (placed(&dir), own(&dir).len()) {
        (true, 0) => Some("Bogdy Menu".into()),
        (true, n) => Some(format!("Bogdy Menu + {n}")),
        (false, 0) => None,
        (false, n) => Some(n.to_string()),
    }
}

/// Before a start. On: the menu's files in the folder, from the ZIP [`found`] gives; without one the
/// folder is left as it is (the menu cannot be put in place, and what is there stays). Off: its two
/// libraries out of the folder.
pub fn settle(home: &Home, cfg: &Config) -> Result<(), String> {
    let dir = home.mods();
    let done = match cfg.mod_menu.then(|| found(home, cfg)) {
        None => take_out(&dir),
        Some(Some(zip)) => put(&dir, &zip),
        Some(None) => Ok(()),
    };
    done.map_err(|e| format!("mods:{e}"))
}

/// Before a start of an engine after 2.0.0-beta: this menu is for the ones before it, and would load there too.
pub fn retire(home: &Home) -> Result<(), String> {
    take_out(&home.mods()).map_err(|e| format!("mods:{e}"))
}

/// The menu's licence texts: put in their folder from the ZIP [`found`] gives when they are not there
/// yet, else the ones an earlier start put there.
pub fn licences(home: &Home, cfg: &Config) -> Result<PathBuf, String> {
    let dir = home.mods();
    if let Some(zip) = found(home, cfg) {
        unpack(&dir, &zip, |name| name.starts_with(LICENCES))?;
    }
    let at = dir.join(LICENCES);
    if at.is_dir() {
        Ok(at)
    } else {
        Err("menu_unavailable".into())
    }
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

/// Writes the ZIP's files that `wanted` picks, where they are not already the same. A name that is not
/// [`inside`] the folder stops it before anything is written.
fn unpack(dir: &Path, zip: &[u8], wanted: impl Fn(&Path) -> bool) -> Result<(), String> {
    let mut z = zip::ZipArchive::new(Cursor::new(zip)).map_err(|e| e.to_string())?;
    for i in 0..z.len() {
        z.by_index_raw(i).ok().and_then(|f| inside(&f)).ok_or("a name in the ZIP")?;
    }
    for i in 0..z.len() {
        let mut f = z.by_index(i).map_err(|e| e.to_string())?;
        let name = inside(&f).ok_or("a name in the ZIP")?;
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

    fn zip_of(entries: &[(&str, &str)]) -> Vec<u8> {
        let mut z = zip::ZipWriter::new(Cursor::new(Vec::new()));
        for (name, text) in entries {
            z.start_file(*name, zip::write::SimpleFileOptions::default()).unwrap();
            z.write_all(text.as_bytes()).unwrap();
        }
        z.finish().unwrap().into_inner()
    }
    fn menu(asi: &str, words: &str) -> Vec<u8> {
        zip_of(&[("BogdyMenu.asi", asi), ("ViceHook.dll", "host"), ("BogdyMenu/peds.txt", words), ("BogdyMenu/licenses/LICENSE.txt", "MIT")])
    }
    fn text(dir: &Path, name: &str) -> Option<String> {
        std::fs::read_to_string(dir.join(name)).ok()
    }
    /// An installed engine version; with `zip`, its `mods` folder holds it as `name` and the `.sha256`
    /// beside it holds `side` ("good": the ZIP's own SHA-256, in VIctory Bogdy's `<sha256>  <name>`).
    fn version(home: &Home, tag: &str, zip: Option<(&str, &[u8], &str)>) -> PathBuf {
        let dir = home.versions().join(tag);
        std::fs::create_dir_all(dir.join("mods")).unwrap();
        std::fs::write(dir.join(crate::home::ENGINE_EXE), "x").unwrap();
        if let Some((name, bytes, side)) = zip {
            let file = dir.join("mods").join(name);
            std::fs::write(&file, bytes).unwrap();
            let side = if side == "good" { format!("{}  {name}\n", sha(bytes)) } else { side.to_string() };
            std::fs::write(sidecar(&file), side).unwrap();
        }
        dir
    }
    fn playing(tag: &str) -> Config {
        Config { selected: tag.into(), mod_menu: true, ..Config::default() }
    }
    /// Every file below `dir` with its bytes.
    fn files(dir: &Path) -> Vec<(PathBuf, Vec<u8>)> {
        let mut all = Vec::new();
        for e in std::fs::read_dir(dir).into_iter().flatten().flatten() {
            if e.path().is_dir() {
                all.extend(files(&e.path()));
            } else {
                all.push((e.path(), std::fs::read(e.path()).unwrap()));
            }
        }
        all.sort();
        all
    }

    const ZIP: &str = "BogdyMenu-1.0.0-suspect.zip";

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
        let mods = s.0.mods();
        for bad in ["../out.asi", "BogdyMenu/../../out.asi", "BogdyMenu/../out.asi", "/out.asi", "C:/out.asi", "C:out.asi"] {
            let zip = zip_of(&[("BogdyMenu.asi", "one"), ("ViceHook.dll", "host"), ("BogdyMenu/peds.txt", "a"), (bad, "x")]);
            assert!(put(&mods, &zip).is_err(), "{bad}");
            assert!(!usable(&zip), "{bad}: not a menu a version may bring");
            assert!(!s.0.root.join("out.asi").exists() && !mods.join("out.asi").exists(), "{bad}");
            assert!(!mods.join("BogdyMenu").join("peds.txt").exists(), "{bad}: nothing of that ZIP is written");
        }
        assert!(usable(&menu("one", "a")) && !usable(&zip_of(&[("BogdyMenu.asi", "one")])) && !usable(b"not a zip"));
    }

    #[test]
    fn should_take_the_menu_of_the_selected_version_first() {
        let s = Scratch::new("menu-selected");
        let (old, new) = (menu("old", "a"), menu("new", "b"));
        version(&s.0, "v1.0.0", Some((ZIP, &old, "good")));
        version(&s.0, "v1.1.0", Some(("BogdyMenu-1.0.1-suspect.zip", &new, "good")));
        assert_eq!(found(&s.0, &playing("v1.0.0")), Some(old.clone()), "the selected one's own, not the newest");
        assert_eq!(found(&s.0, &playing("v1.1.0")), Some(new.clone()));
        assert_eq!(found(&s.0, &playing("")), Some(new), "none selected: the newest installed plays");
        let cfg = playing("v1.0.0");
        assert_eq!(state(&s.0, &cfg), State { available: true, placed: false, own: Vec::new() });
        settle(&s.0, &cfg).unwrap();
        assert_eq!((text(&s.0.mods(), "BogdyMenu.asi"), noted(&s.0)), (Some("old".into()), Some("Bogdy Menu".into())));
        assert!(licences(&s.0, &cfg).unwrap().join("LICENSE.txt").is_file());
        settle(&s.0, &Config { mod_menu: false, ..cfg }).unwrap();
        assert!(there(&s.0.mods()).is_empty(), "off: taken out");
    }

    #[test]
    fn should_fall_back_to_the_newest_other_version_with_a_good_menu() {
        let s = Scratch::new("menu-fallback");
        let (a, b, c) = (menu("a", "a"), menu("b", "b"), menu("c", "c"));
        version(&s.0, "v1.0.1", None);
        version(&s.0, "v1.0.0", Some((ZIP, &a, "good")));
        let middle = version(&s.0, "v1.1.0", Some((ZIP, &b, "good")));
        version(&s.0, "v1.2.0", Some((ZIP, &c, &"ab".repeat(32))));
        let cfg = playing("v1.0.1");
        assert_eq!(found(&s.0, &cfg), Some(b), "the newest whose ZIP passes its check");
        std::fs::remove_file(middle.join("mods").join(ZIP)).unwrap();
        assert_eq!(found(&s.0, &cfg), Some(a.clone()));
        // The selected version's own ZIP, refused, is passed over like a missing one.
        version(&s.0, "v1.0.1", Some((ZIP, &c, "0")));
        assert_eq!(found(&s.0, &cfg), Some(a));
    }

    #[test]
    fn should_refuse_a_menu_zip_its_sha256_file_does_not_name() {
        let s = Scratch::new("menu-sidecar");
        let zip = menu("one", "a");
        let dir = version(&s.0, "v1.1.0", Some((ZIP, &zip, &"ab".repeat(32))));
        let file = dir.join("mods").join(ZIP);
        let cfg = playing("v1.1.0");
        assert!(found(&s.0, &cfg).is_none(), "a SHA-256 of other bytes");
        for (side, taken) in [
            (sha(&zip).to_uppercase(), true),
            (format!("{}  {ZIP}\r\n", sha(&zip)), true),
            (format!("{}0", sha(&zip)), false),
            (sha(&zip)[..63].to_string(), false),
            (String::new(), false),
            (format!("sha256:{}", sha(&zip)), false),
        ] {
            std::fs::write(sidecar(&file), &side).unwrap();
            assert_eq!(found(&s.0, &cfg).is_some(), taken, "{side:?}");
        }
        std::fs::remove_file(sidecar(&file)).unwrap();
        assert!(found(&s.0, &cfg).is_none(), "no .sha256 beside it");
        std::fs::remove_file(&file).unwrap();
        // Only that name, in that folder.
        for (name, at) in [("BogdyMenu-1.0.0-victory.zip", "mods"), ("bogdymenu-1.0.0-suspect.zip", "mods"), ("BogdyMenu--suspect.zip", "mods"), ("BogdyMenu-1 0-suspect.zip", "mods"), (ZIP, "."), (ZIP, "mods/sub")] {
            let other = dir.join(at).join(name);
            std::fs::create_dir_all(other.parent().unwrap()).unwrap();
            std::fs::write(&other, &zip).unwrap();
            std::fs::write(sidecar(&other), sha(&zip)).unwrap();
            assert!(found(&s.0, &cfg).is_none(), "{at}/{name}");
            std::fs::remove_file(&other).unwrap();
            std::fs::remove_file(sidecar(&other)).unwrap();
        }
        // A folder by the ZIP's name, and a ZIP that is not a menu, though their .sha256 match.
        std::fs::create_dir_all(&file).unwrap();
        std::fs::write(sidecar(&file), sha(&zip)).unwrap();
        assert!(found(&s.0, &cfg).is_none());
        std::fs::remove_dir(&file).unwrap();
        let not_menu = zip_of(&[("readme.txt", "x")]);
        version(&s.0, "v1.1.0", Some((ZIP, &not_menu, "good")));
        assert!(found(&s.0, &cfg).is_none());
        version(&s.0, "v1.1.0", Some((ZIP, &zip, "good")));
        assert_eq!(found(&s.0, &cfg), Some(zip), "and the right one is taken");
    }

    #[test]
    fn should_say_unavailable_and_write_nothing_without_a_menu() {
        let s = Scratch::new("menu-none");
        version(&s.0, "v1.0.1", None);
        let cfg = playing("v1.0.1");
        assert_eq!(state(&s.0, &cfg), State { available: false, placed: false, own: Vec::new() });
        settle(&s.0, &cfg).unwrap();
        assert!(!s.0.mods().exists(), "nothing is made");
        assert!(licences(&s.0, &cfg).is_err() && !s.0.mods().exists());
        // What the player has in the folder stays exactly as it is.
        let dir = s.0.mods();
        std::fs::create_dir_all(dir.join("BogdyMenu")).unwrap();
        std::fs::write(dir.join("BogdyMenu.asi"), "the player's").unwrap();
        std::fs::write(dir.join("trainer.asi"), "x").unwrap();
        std::fs::write(dir.join("BogdyMenu").join("settings.ini"), "mine").unwrap();
        let before = files(&dir);
        settle(&s.0, &cfg).unwrap();
        assert_eq!(files(&dir), before);
        assert_eq!(state(&s.0, &cfg), State { available: false, placed: false, own: vec!["BogdyMenu.asi".into(), "trainer.asi".into()] });
    }

    #[test]
    fn should_leave_a_menu_put_in_before_until_the_switch_takes_it_out() {
        let s = Scratch::new("menu-placed");
        let v = version(&s.0, "v1.1.0", Some((ZIP, &menu("one", "a"), "good")));
        version(&s.0, "v1.0.1", None);
        let cfg = playing("v1.1.0");
        settle(&s.0, &cfg).unwrap();
        // The version that brought it is gone, and v1.0.1 has none.
        std::fs::remove_dir_all(v).unwrap();
        let cfg = playing("v1.0.1");
        assert_eq!(state(&s.0, &cfg), State { available: false, placed: true, own: Vec::new() });
        let before = files(&s.0.mods());
        settle(&s.0, &cfg).unwrap();
        assert_eq!(files(&s.0.mods()), before, "on, and nothing to put in place: left as it is");
        assert!(licences(&s.0, &cfg).unwrap().join("LICENSE.txt").is_file(), "the licences of the menu that is there");
        settle(&s.0, &Config { mod_menu: false, ..cfg.clone() }).unwrap();
        assert!(there(&s.0.mods()).is_empty() && !state(&s.0, &cfg).placed, "the switch still takes it out");
    }

    #[test]
    fn should_add_to_a_version_only_a_good_menu_it_does_not_have() {
        let s = Scratch::new("menu-add");
        let zip = menu("one", "a");
        let dir = version(&s.0, "v1.1.0", None);
        let from = s.0.root.join("package");
        std::fs::create_dir_all(from.join("mods")).unwrap();
        assert!(!adds(&dir, &from) && !add_to(&dir, &from).unwrap(), "a package without the menu");
        let file = from.join("mods").join(ZIP);
        std::fs::write(&file, &zip).unwrap();
        std::fs::write(sidecar(&file), "ab".repeat(32)).unwrap();
        assert!(!adds(&dir, &from) && !add_to(&dir, &from).unwrap(), "a .sha256 of other bytes");
        assert!(files(&dir.join("mods")).is_empty());
        std::fs::write(sidecar(&file), sha(&zip)).unwrap();
        // A folder where the ZIP would go is left as it is.
        std::fs::create_dir_all(dir.join("mods").join(ZIP)).unwrap();
        assert!(adds(&dir, &from) && add_to(&dir, &from).is_err());
        std::fs::remove_dir(dir.join("mods").join(ZIP)).unwrap();
        assert!(add_to(&dir, &from).unwrap());
        let names: Vec<String> = std::fs::read_dir(dir.join("mods")).unwrap().flatten().map(|e| e.file_name().to_string_lossy().into_owned()).collect();
        assert_eq!(names.len(), 2, "{names:?}");
        assert_eq!(found(&s.0, &playing("v1.1.0")), Some(zip));
        assert!(!adds(&dir, &from) && !add_to(&dir, &from).unwrap(), "it has one now");
        for (name, picked) in [
            ("mods/BogdyMenu-1.0.0-suspect.zip", true),
            ("mods/BogdyMenu-1.0.0-suspect.zip.sha256", true),
            ("BogdyMenu-1.0.0-suspect.zip", false),
            ("mods/sub/BogdyMenu-1.0.0-suspect.zip", false),
            ("mods/BogdyMenu.asi", false),
            ("mods/BogdyMenu-1.0.0-victory.zip", false),
            ("mods/BogdyMenu-1.0.0-suspect.zip.txt", false),
            ("victory-suspect.exe", false),
        ] {
            assert_eq!(in_package(Path::new(name)), picked, "{name}");
        }
    }

    /// With the real menu (SUSPECT_TEST_MENU_ZIP names the ZIP build-menu.ps1 made): what it holds is
    /// what the launcher puts in place, taken from an engine version as package-engine.ps1 leaves it.
    #[test]
    fn should_bring_the_whole_real_menu_from_an_engine_version() {
        let Some(real) = std::env::var_os("SUSPECT_TEST_MENU_ZIP").filter(|v| !v.is_empty()) else { return };
        let bytes = std::fs::read(&real).unwrap();
        let s = Scratch::new("real-menu");
        let name = Path::new(&real).file_name().unwrap().to_string_lossy().into_owned();
        version(&s.0, "v1.1.0-beta", Some((&name, &bytes, "good")));
        let cfg = playing("v1.1.0-beta");
        assert!(state(&s.0, &cfg).available, "{name}");
        settle(&s.0, &cfg).unwrap();
        let dir = s.0.mods();
        assert!(std::fs::read(dir.join(MENU_ASI)).unwrap().starts_with(b"MZ") && std::fs::read(dir.join(HOST)).unwrap().starts_with(b"MZ"));
        assert!(dir.join(DATA).join("locales").join("es-MX.ini").is_file() && licences(&s.0, &cfg).unwrap().join("BogdyMenu-LICENSE.txt").is_file());
        settle(&s.0, &Config { mod_menu: false, ..cfg }).unwrap();
        assert!(there(&dir).is_empty());
    }
}
