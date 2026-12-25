// SPDX-License-Identifier: GPL-3.0-or-later
//! The mods of a normal start: the menu in the game ("SUSPECT Menu", which is VISE's, for story mode) and the
//! player's own, one folder of ours, `mods`, that every engine version loads (`SUSPECT_MODS_DIR`).
//!
//! VISE is inside this program (`shared/vise.rs`) and goes into the folder of the engine that plays. While the
//! switch is on (it is, unless the player turns it off) a start puts it there when it is missing or parked; with
//! the switch off it is parked, by the rules of `community.rs`. Neither ever stops a start: what could not be done
//! is noted for the Mods page and tried again at the next one. Except a menu that another program took, an antivirus
//! as a rule: that is tried again when the player asks for it, and by a start only now and then ([`AGAIN_AFTER`]),
//! not at every one.
//!
//! Earlier launchers put another menu in `mods`, which would load beside VISE's. It is taken out once ([`retire`]):
//! moved below the home's `backups`, never deleted.

use crate::home::{self, Config, Home};
use crate::{community, shared_vise};
use serde::Serialize;
use std::path::{Path, PathBuf};

/// VISE's menu as it is called here; a session is noted with it.
pub const MENU: &str = "SUSPECT Menu";
/// What a session is noted with when VISE loads and the file of its menu is not in the engine's folder.
pub const NO_MENU: &str = "VISE (menu missing)";
/// What an earlier launcher left in the data folder of its menu: after a first line of its own, the SHA-256 of each
/// library it put in `mods`.
const NOTE: &str = "victory-suspect.txt";
/// The plugin host it brought, which also loads the player's own `.asi` files of the folder.
const HOST: &str = "ViceHook.dll";
/// The end of the name under which a library of the player's own waited while one of those had its name.
const WAITS: &str = ".yours";

#[derive(Serialize, Clone, Debug, Default, PartialEq)]
pub struct State {
    /// The player's own mods in the folder.
    pub own: Vec<String>,
    /// Why the last start of the engine chosen could not do with the menu what the switch says ("": it could).
    pub problem: String,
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

pub fn state(home: &Home, cfg: &Config) -> State {
    let dir = home.mods();
    let (earlier, _) = put_in(&dir, &noted_folders(&dir));
    let problem = crate::engine::chosen(home, cfg).map(|i| problem(home, &asked(&i.tag, cfg)));
    State { own: there(&dir).into_iter().filter(|n| !earlier.contains(n)).collect(), problem: problem.unwrap_or_default() }
}

/// What is noted as the problem of this engine with the switch this way ([`asked`]); "": nothing.
fn problem(home: &Home, of: &str) -> String {
    noted_problem(home, of).0
}

/// The problem, and for a menu that another program took the try that found it so, which is the note's last line.
fn noted_problem(home: &Home, of: &str) -> (String, Option<Tried>) {
    let note = std::fs::read_to_string(problem_file(home)).unwrap_or_default();
    let Some((_, why)) = note.split_once('\n').filter(|(noted, _)| *noted == of) else { return Default::default() };
    match why.trim().split_once('\n') {
        Some((why, tried)) if why.starts_with(BLOCKED) => (why.trim().into(), Tried::of(tried)),
        _ => (why.trim().into(), None),
    }
}

/// A try that found the menu taken by another program: when it was, and the launcher and the engine it was made
/// with. A start goes by the last one ([`Tried::again`]).
#[derive(Debug, PartialEq)]
struct Tried {
    at: u64,
    launcher: String,
    /// When the engine was installed (`Installed::installed`): its folder may be another one later, under the same
    /// name.
    engine: u64,
}

/// How long a start leaves a menu that another program took before it tries again without being asked. A try that
/// the antivirus still answers is one more alert of it; one that it does not answer any more is the menu back, also
/// for whoever starts without the window and sees no page.
const AGAIN_AFTER: u64 = 3 * 24 * 60 * 60;

impl Tried {
    fn line(&self) -> String {
        format!("tried {} launcher {} engine {}", self.at, self.launcher, self.engine)
    }

    fn of(line: &str) -> Option<Tried> {
        match line.split_whitespace().collect::<Vec<_>>()[..] {
            ["tried", at, "launcher", launcher, "engine", engine] => Some(Tried { at: at.parse().ok()?, launcher: launcher.into(), engine: engine.parse().ok()? }),
            _ => None,
        }
    }

    /// Whether a start, which would be the try `now`, writes the menu again by itself: with another launcher, with
    /// the engine installed again, or once [`AGAIN_AFTER`] has passed. A try later than now was noted by a clock
    /// that was wrong, and waits for nothing.
    fn again(&self, now: &Tried) -> bool {
        self.launcher != now.launcher || self.engine != now.engine || now.at.checked_sub(self.at).is_none_or(|passed| passed >= AGAIN_AFTER)
    }
}

/// What a session is noted with ("SUSPECT Menu + 2": the menu in the engine's folder and two mods of the player's),
/// `None` when nothing would load. With VISE's loader in place and the file of its menu not there (its entry is
/// looked at), the session is noted with that and not with the menu.
pub fn noted(home: &Home, engine: &Path) -> Option<String> {
    let vise = community::vise_on(engine).then(|| if shared_vise::menu_there(engine) { MENU } else { NO_MENU });
    match (vise, there(&home.mods()).len()) {
        (Some(vise), 0) => Some(vise.into()),
        (Some(vise), n) => Some(format!("{vise} + {n}")),
        (None, 0) => None,
        (None, n) => Some(n.to_string()),
    }
}

/// What the page of Play says of the menu before a start (`checks.rs`), going by what is there: "on" with its file
/// in the engine chosen (its entry is looked at, nothing of it is read), "blocked" when the last try found that
/// another program has it, and "" when there is nothing to say: the switch is off, there is no engine, something
/// else is noted, or the file is not there, which a start may or may not be able to change.
pub fn before_play(home: &Home, cfg: &Config) -> &'static str {
    let Some(version) = crate::engine::chosen(home, cfg).filter(|_| cfg.mod_menu) else { return "" };
    let problem = problem(home, &asked(&version.tag, cfg));
    if problem.starts_with(BLOCKED) {
        "blocked"
    } else if problem.is_empty() && shared_vise::menu_there(&home.versions().join(&version.tag)) {
        "on"
    } else {
        ""
    }
}

/// Before a start: an earlier menu out of `mods`, and VISE's as the switch says. While the earlier one cannot be moved
/// VISE stays as it is, so that no start puts two menus side by side.
pub fn settle(home: &Home, cfg: &Config) {
    settle_as(home, cfg, crate::VERSION, home::now());
}

/// [`settle`], by the launcher of this version at this time.
fn settle_as(home: &Home, cfg: &Config, launcher: &str, now: u64) {
    let Some(version) = crate::engine::chosen(home, cfg) else { return };
    let (engine, of) = (home.versions().join(&version.tag), asked(&version.tag, cfg));
    let (before, tried) = noted_problem(home, &of);
    let this = Tried { at: now, launcher: launcher.into(), engine: version.installed };
    let done = retire(home).map_err(Some).and_then(|()| {
        // Another program took the menu at the last try, and it is still not there (its entry is looked at, nothing
        // of it is read): written again it would be taken again, with one more alert of the antivirus at every
        // start. "Put it in now" tries ([`put`]), and so does a start once the switch was turned ([`switched`]) or
        // when that try is long ago, or was another launcher's or in another engine ([`Tried::again`]): the
        // antivirus may let it be by now, and nobody tells the launcher. A note that does not say when it was tried
        // keeps no start from trying.
        let taken = cfg.mod_menu && before.starts_with(BLOCKED) && !shared_vise::menu_there(&engine);
        if taken && tried.is_some_and(|last| !last.again(&this)) {
            return Err(None);
        }
        menu(&engine, cfg.mod_menu).map_err(Some)
    });
    match done {
        Ok(()) => drop(std::fs::remove_file(problem_file(home))),
        // Left alone: the note stays as the last try wrote it, with its time.
        Err(None) => {}
        Err(Some(why)) => note(home, &of, &why, &this),
    }
}

/// Notes what a try could not do, for the Mods page, the report and the next start; a menu that another program
/// took with the try itself.
fn note(home: &Home, of: &str, why: &str, tried: &Tried) {
    let tried = if why.starts_with(BLOCKED) { format!("\n{}", tried.line()) } else { String::new() };
    let _ = home::write_atomic(&problem_file(home), format!("{of}\n{why}{tried}").as_bytes());
}

/// In a file, because a start without the window (`--play`) has nobody else to tell.
fn problem_file(home: &Home) -> PathBuf {
    home.launcher().join("menu-problem.txt")
}

/// What a problem is of: with another engine or the switch the other way it is none any more.
fn asked(tag: &str, cfg: &Config) -> String {
    format!("{tag} {}", if cfg.mod_menu { "on" } else { "off" })
}

/// VISE in an engine's folder: in place, or parked while nothing else there needs it.
fn menu(engine: &Path, on: bool) -> Result<(), String> {
    if !on {
        return if community::vise_on(engine) { community::sleep_vise(engine) } else { Ok(()) };
    }
    if shared_vise::ready(engine) {
        return Ok(());
    }
    install(engine)
}

/// The code of [`install`] when another program has the menu.
const BLOCKED: &str = "menu_blocked";

/// Puts VISE in an engine's folder. That another program, an antivirus as a rule, took the menu or does not let it
/// be read has a code of its own, with the file: the page says that, and not to look for a file of the player's.
fn install(engine: &Path) -> Result<(), String> {
    let Err(e) = shared_vise::install(engine) else { return Ok(()) };
    match shared_vise::taken(&e) {
        Some(file) => Err(format!("menu_blocked:{file}")),
        None => Err(format!("vise_shared:{e}")),
    }
}

/// "Put it in now" of the Mods page, in the engine chosen: the one try that the player asks for. What became of it is
/// noted as a start notes it, for the page and for the next start.
pub(crate) fn put(home: &Home, cfg: &Config, tag: &str) -> Result<(), String> {
    let (engine, of) = (home.versions().join(tag), asked(tag, cfg));
    let done = install(&engine);
    match &done {
        Ok(()) if [BLOCKED, "vise_shared"].iter().any(|code| problem(home, &of).starts_with(code)) => drop(std::fs::remove_file(problem_file(home))),
        Ok(()) => {}
        Err(why) => note(home, &of, why, &Tried { at: home::now(), launcher: crate::VERSION.into(), engine: crate::engine::noted(&engine).installed }),
    }
    done
}

/// The switch of the menu was turned: what the last start could not do is none of the next one's, which tries.
pub(crate) fn switched(home: &Home) {
    let _ = std::fs::remove_file(problem_file(home));
}

// ---- the menu of an earlier launcher ----

/// The data folders of an earlier menu: directly in `mods`, not links, with the note of the launcher that put it there.
fn noted_folders(dir: &Path) -> Vec<PathBuf> {
    let Ok(entries) = std::fs::read_dir(dir) else { return Vec::new() };
    entries.flatten().map(|e| e.path()).filter(|p| std::fs::symlink_metadata(p).is_ok_and(|m| m.is_dir()) && p.join(NOTE).is_file()).collect()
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
    let folders = noted_folders(&dir);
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
    done.map_err(|e| format!("mods:{e}"))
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
    /// The settings of a player with one engine, and its folder.
    fn playing(home: &Home) -> (Config, PathBuf) {
        let root = home.versions().join("v2.0.0");
        write(&root, home::ENGINE_EXE, "x");
        (Config { selected: "v2.0.0".into(), mod_menu: true, ..Config::default() }, root)
    }

    #[test]
    fn an_earlier_menu_is_taken_out_once_and_kept() {
        let s = Scratch::new("menu-retired");
        assert_eq!((retire(&s.0), s.0.mods().exists()), (Ok(()), false), "nothing is made without one");
        let dir = earlier(&s.0);
        assert!(state(&s.0, &Config::default()).own.is_empty(), "it is not shown as the player's");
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
        assert_eq!(state(&s.0, &Config::default()).own, ["OldMenu.asi", "ViceHook.dll", "helper.dll", "trainer.asi"]);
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

    #[test]
    fn a_menu_that_cannot_be_moved_stops_no_start() {
        use std::os::windows::fs::OpenOptionsExt;
        let s = Scratch::new("menu-stuck");
        let (cfg, root) = playing(&s.0);
        let dir = earlier(&s.0);
        write(&dir, "OldMenu.asi.yours", "own menu");
        // No folder can be made where a file is: nothing is touched, VISE neither.
        write(&s.0.root, "backups", "a file");
        let before = tree(&dir);
        settle(&s.0, &cfg);
        assert_eq!((tree(&dir), names(&root)), (before, vec![home::ENGINE_EXE.to_string()]));
        assert!(state(&s.0, &cfg).problem.starts_with("mods:"), "{:?}", state(&s.0, &cfg));
        std::fs::remove_file(s.0.root.join("backups")).unwrap();
        // Another program holds one of the two libraries: the note stays, and the next start does the rest.
        let held = std::fs::OpenOptions::new().read(true).share_mode(0).open(dir.join("ViceHook.dll")).unwrap();
        settle(&s.0, &cfg);
        assert!(dir.join("OldMenu/victory-suspect.txt").is_file() && !shared_vise::ready(&root));
        assert_eq!(state(&s.0, &cfg).own, ["OldMenu.asi", "ViceHook.dll"], "what cannot be read is not known to be the earlier launcher's");
        assert_eq!(std::fs::read_to_string(dir.join("OldMenu.asi")).unwrap(), "own menu", "it does not wait for the rest");
        drop(held);
        settle(&s.0, &cfg);
        assert_eq!(names(&dir), ["OldMenu.asi", "ViceHook.dll"], "the player's own, and the host it needs");
        assert!(shared_vise::ready(&root) && state(&s.0, &cfg).problem.is_empty());
    }

    #[test]
    fn the_menu_goes_in_once_and_follows_the_switch() {
        let s = Scratch::new("menu-switch");
        let (mut cfg, root) = playing(&s.0);
        settle(&s.0, &cfg);
        assert!(shared_vise::ready(&root) && community::overview(&root).licences);
        assert_eq!((noted(&s.0, &root).as_deref(), state(&s.0, &cfg)), (Some("SUSPECT Menu"), State::default()));
        write(&s.0.mods(), "own.asi", "x");
        assert_eq!(noted(&s.0, &root).as_deref(), Some("SUSPECT Menu + 1"));
        write(&root, "vise.ini", "the player's settings");
        let before = tree(&root);
        settle(&s.0, &cfg);
        assert_eq!(tree(&root), before, "in place already: nothing is written");
        cfg.mod_menu = false;
        settle(&s.0, &cfg);
        assert!(!community::vise_on(&root) && !root.join("xinput1_4.dll").exists());
        assert_eq!((noted(&s.0, &root).as_deref(), state(&s.0, &cfg).problem.as_str()), (Some("1"), ""));
        let parked = tree(&root);
        settle(&s.0, &cfg);
        assert_eq!(tree(&root), parked, "off already");
        cfg.mod_menu = true;
        settle(&s.0, &cfg);
        assert!(shared_vise::ready(&root));
        assert_eq!(std::fs::read_to_string(root.join("vise.ini")).unwrap(), "the player's settings");
    }

    #[test]
    fn a_file_of_the_players_own_in_its_place_stops_no_start() {
        let s = Scratch::new("menu-conflict");
        let (mut cfg, root) = playing(&s.0);
        write(&root, "xinput1_4.dll", "another loader");
        settle(&s.0, &cfg);
        let now = state(&s.0, &cfg);
        assert!(now.problem.starts_with("vise_shared:") && now.problem.contains("xinput1_4.dll"), "{now:?}");
        assert_eq!(std::fs::read_to_string(root.join("xinput1_4.dll")).unwrap(), "another loader");
        assert!(!root.join("vise_core.dll").exists() && noted(&s.0, &root).is_none());
        // It is of that engine and of the switch as it was.
        let other = s.0.versions().join("v2.0.1");
        write(&other, home::ENGINE_EXE, "x");
        assert!(state(&s.0, &Config { selected: "v2.0.1".into(), ..cfg.clone() }).problem.is_empty());
        cfg.mod_menu = false;
        assert!(state(&s.0, &cfg).problem.is_empty());
        settle(&s.0, &cfg);
        assert!(!problem_file(&s.0).exists() && root.join("xinput1_4.dll").is_file(), "off: it is left alone");
        cfg.mod_menu = true;
        std::fs::remove_file(root.join("xinput1_4.dll")).unwrap();
        settle(&s.0, &cfg);
        assert!(shared_vise::ready(&root) && state(&s.0, &cfg).problem.is_empty());
    }

    /// An antivirus that takes the menu as it is written, in the test as `shared_vise::TAKEN` does it.
    struct Antivirus;
    impl Antivirus {
        fn on() -> Antivirus {
            shared_vise::TAKEN.set(true);
            Antivirus
        }
    }
    impl Drop for Antivirus {
        fn drop(&mut self) {
            shared_vise::TAKEN.set(false);
        }
    }
    const TAKEN: &str = "menu_blocked:plugins/vise-menu.asi";

    #[test]
    fn a_menu_that_an_antivirus_takes_stops_no_start_and_is_told_as_that() {
        let s = Scratch::new("menu-taken");
        let (cfg, root) = playing(&s.0);
        let antivirus = Antivirus::on();
        settle(&s.0, &cfg);
        assert_eq!(state(&s.0, &cfg).problem, TAKEN);
        assert_eq!((names(&root), noted(&s.0, &root)), (vec![".suspect-vise.lock".to_string(), home::ENGINE_EXE.to_string()], None), "a new engine is left as it was");
        // The same with the rest of VISE there already: the file went while the launcher was closed.
        drop(antivirus);
        put(&s.0, &cfg, "v2.0.0").unwrap();
        assert!(shared_vise::ready(&root) && state(&s.0, &cfg).problem.is_empty());
        std::fs::remove_file(root.join("plugins/vise-menu.asi")).unwrap();
        let before = tree(&root);
        let _antivirus = Antivirus::on();
        settle(&s.0, &cfg);
        assert_eq!((state(&s.0, &cfg).problem.as_str(), tree(&root) == before), (TAKEN, true));
    }

    /// Every try writes the file again, and the antivirus takes it again with one more alert. So what is known to be
    /// taken, and is still not there, is left alone by a start: "Put it in now" tries, and so does the next start
    /// once the switch was turned or the file is back. (And a start a good while later: the test after this one.)
    #[test]
    fn a_menu_known_to_be_taken_is_not_written_again_at_every_start() {
        let s = Scratch::new("menu-taken-once");
        let (cfg, root) = playing(&s.0);
        let tried = |s: &Scratch| {
            settle(&s.0, &cfg);
            (state(&s.0, &cfg).problem, shared_vise::ready(&root))
        };
        let antivirus = Antivirus::on();
        assert_eq!(tried(&s), (TAKEN.to_string(), false));
        // Without the antivirus a try would put it in: there is none.
        drop(antivirus);
        let before = tree(&s.0.root);
        assert_eq!(tried(&s), (TAKEN.to_string(), false), "known to be taken: a start does not write it again");
        assert_eq!(tree(&s.0.root), before, "nor anything else");
        // "Put it in now" is a try, and what it finds is noted.
        let antivirus = Antivirus::on();
        assert_eq!(put(&s.0, &cfg, "v2.0.0"), Err(TAKEN.into()));
        drop(antivirus);
        assert_eq!(tried(&s), (TAKEN.to_string(), false));
        assert_eq!((put(&s.0, &cfg, "v2.0.0"), state(&s.0, &cfg).problem.as_str(), shared_vise::ready(&root)), (Ok(()), "", true));
        // Taken again while the launcher was closed, and known at the next start: turning the switch asks for a try.
        std::fs::remove_file(root.join("plugins/vise-menu.asi")).unwrap();
        let antivirus = Antivirus::on();
        assert_eq!(tried(&s), (TAKEN.to_string(), false));
        drop(antivirus);
        assert_eq!(tried(&s), (TAKEN.to_string(), false));
        switched(&s.0);
        assert_eq!(tried(&s), (String::new(), true));
        let commands = include_str!("lib.rs").replace("\r\n", "\n");
        let save = commands.split_once("async fn save_config(").unwrap().1.split_once("\n}").unwrap().0;
        assert!(save.contains("config.mod_menu != old.mod_menu") && save.contains("mods::switched(&home)"), "the window says when it was turned");
        // The player got the file back (the antivirus gives back what it took): a start goes on by itself.
        let menu = std::fs::read(root.join("plugins/vise-menu.asi")).unwrap();
        std::fs::remove_file(root.join("plugins/vise-menu.asi")).unwrap();
        let antivirus = Antivirus::on();
        assert_eq!(tried(&s), (TAKEN.to_string(), false));
        drop(antivirus);
        std::fs::write(root.join("plugins/vise-menu.asi"), menu).unwrap();
        assert_eq!(tried(&s), (String::new(), true));
        // It is of this engine: another one gets its own try.
        let other = s.0.versions().join("v2.0.1");
        write(&other, home::ENGINE_EXE, "x");
        std::fs::remove_file(root.join("plugins/vise-menu.asi")).unwrap();
        let antivirus = Antivirus::on();
        assert_eq!(tried(&s), (TAKEN.to_string(), false));
        drop(antivirus);
        settle(&s.0, &Config { selected: "v2.0.1".into(), ..cfg.clone() });
        assert!(shared_vise::ready(&other));
    }

    /// What was taken once is not taken for ever: the antivirus may let it be by now, and nobody tells the launcher.
    /// A start tries by itself once [`AGAIN_AFTER`] has passed since the last try, and at once with another launcher
    /// or with the engine installed again. Before that it writes nothing, as above.
    #[test]
    fn a_menu_that_was_taken_is_tried_again_by_itself_in_time() {
        const DAY: u64 = 24 * 60 * 60;
        assert!((DAY..=30 * DAY).contains(&AGAIN_AFTER), "not at every start, and not never");
        let s = Scratch::new("menu-taken-again");
        let (cfg, root) = playing(&s.0);
        let menu = root.join("plugins/vise-menu.asi");
        let installed = |at: u64| crate::engine::note_installed(&root, &crate::engine::Installed { installed: at, ..Default::default() }).unwrap();
        installed(1_000);
        let start = |launcher: &str, at: u64| {
            settle_as(&s.0, &cfg, launcher, at);
            (state(&s.0, &cfg).problem, shared_vise::ready(&root))
        };
        let (taken, there) = ((TAKEN.to_string(), false), (String::new(), true));
        // The antivirus takes it at this start, and is not there any more afterwards.
        let found_taken = |launcher: &str, at: u64| {
            let _antivirus = Antivirus::on();
            let _ = std::fs::remove_file(&menu);
            assert_eq!(start(launcher, at), taken, "at {at}");
        };
        let first = 1_800_000_000;
        found_taken("2.2.1", first);
        let before = tree(&s.0.root);
        assert_eq!(start("2.2.1", first + AGAIN_AFTER - 1), taken);
        assert_eq!(tree(&s.0.root), before, "too early: nothing is written, and the time of the try stays");
        assert_eq!(start("2.2.1", first + AGAIN_AFTER), there, "in time it goes in by itself");
        assert!(!problem_file(&s.0).exists());
        // With an antivirus that still takes it that is one try, and the time counts from it. The note says of each
        // try when it was, and with which launcher and engine.
        found_taken("2.2.1", first);
        let note = std::fs::read_to_string(problem_file(&s.0)).unwrap();
        assert_eq!(note, format!("v2.0.0 on\n{TAKEN}\ntried {first} launcher 2.2.1 engine 1000"));
        {
            let _antivirus = Antivirus::on();
            assert_eq!(start("2.2.1", first + AGAIN_AFTER), taken);
        }
        assert_eq!(start("2.2.1", first + 2 * AGAIN_AFTER - 1), taken, "counted from the last try");
        // Another launcher tries at its first start, whenever that is.
        assert_eq!(start("2.2.2", first + AGAIN_AFTER + 1), there);
        // The engine installed again is a new folder under the same name: all of VISE is missing in it, not the menu
        // alone, and the note was of the one before.
        found_taken("2.2.2", first);
        std::fs::remove_dir_all(&root).unwrap();
        write(&root, home::ENGINE_EXE, "x");
        installed(2_000);
        assert_eq!(start("2.2.2", first + 1), there);
        // A clock that was wrong at the try and is right now does not keep the menu out.
        found_taken("2.2.2", first);
        assert_eq!(start("2.2.2", first - 1), there);
        // A note that does not say when it was tried (nobody knows) is no reason to leave it.
        found_taken("2.2.2", first);
        std::fs::write(problem_file(&s.0), format!("v2.0.0 on\n{TAKEN}")).unwrap();
        assert_eq!(start("2.2.2", first), there);
        // "Put it in now" is a try like a start's: by this launcher, now, in this engine.
        std::fs::remove_file(&menu).unwrap();
        let (now, antivirus) = (home::now(), Antivirus::on());
        assert_eq!(put(&s.0, &cfg, "v2.0.0"), Err(TAKEN.into()));
        drop(antivirus);
        assert_eq!(start(crate::VERSION, now + AGAIN_AFTER - 60), taken);
        assert_eq!(start(crate::VERSION, now + AGAIN_AFTER + 60), there);
    }

    /// The page of Play, the note of the session and the report say what is there, not what the switch asks for.
    #[test]
    fn a_menu_that_is_not_there_is_not_said_to_be_on() {
        use std::io::Read;
        let s = Scratch::new("menu-said");
        let (mut cfg, root) = playing(&s.0);
        let menu = root.join("plugins/vise-menu.asi");
        assert_eq!(before_play(&s.0, &cfg), "", "not in the engine yet: nothing is promised");
        settle(&s.0, &cfg);
        assert_eq!((before_play(&s.0, &cfg), noted(&s.0, &root).as_deref()), ("on", Some(MENU)));
        // Taken while the game was open, or with the launcher closed: nobody has tried since, and nothing is noted.
        std::fs::remove_file(&menu).unwrap();
        assert_eq!((before_play(&s.0, &cfg), noted(&s.0, &root).as_deref()), ("", Some(NO_MENU)));
        write(&s.0.mods(), "own.asi", "x");
        assert_eq!(noted(&s.0, &root).as_deref(), Some("VISE (menu missing) + 1"));
        // The next start finds that another program takes it: a warning, and the session is noted without the menu.
        let _antivirus = Antivirus::on();
        settle(&s.0, &cfg);
        assert_eq!((before_play(&s.0, &cfg), noted(&s.0, &root).as_deref()), ("blocked", Some("VISE (menu missing) + 1")));
        // The report has the note of the launcher, which says why.
        let files = crate::report_files(&s.0);
        let parts = crate::report::Parts { summary: String::new(), pc: "{}".into(), config: "{}".into(), logs_dir: s.0.logs(), files, dump: None };
        let zip = crate::report::write(&s.0.reports(), &parts, &[], 7).unwrap();
        let mut zip = zip::ZipArchive::new(std::fs::File::open(zip).unwrap()).unwrap();
        let mut said = String::new();
        zip.by_name("launcher/menu-problem.txt").expect("the note is in the report").read_to_string(&mut said).unwrap();
        let tried = said.strip_prefix(&format!("v2.0.0 on\n{TAKEN}\n")).and_then(Tried::of).expect(&said);
        assert_eq!((tried.launcher.as_str(), tried.engine), (crate::VERSION, 0), "and which launcher tried, when");
        assert!(home::now().abs_diff(tried.at) < 600, "{said}");
        // With the switch off nothing is said of it.
        cfg.mod_menu = false;
        assert_eq!(before_play(&s.0, &cfg), "");
        assert_eq!(before_play(&Scratch::new("menu-said-none").0, &Config::default()), "", "nor without an engine");
    }

    #[test]
    fn it_stays_on_while_something_there_needs_it() {
        let s = Scratch::new("menu-needed");
        let (mut cfg, root) = playing(&s.0);
        settle(&s.0, &cfg);
        cfg.mod_menu = false;
        std::fs::create_dir_all(root.join("mods/stream/vehicles/demo")).unwrap();
        settle(&s.0, &cfg);
        assert_eq!((community::vise_on(&root), state(&s.0, &cfg).problem.as_str()), (true, "vise_cars"));
        std::fs::remove_dir_all(root.join("mods")).unwrap();
        for name in ["SpotifyRadioVise.asi", "SpotifySpatialAudio.exe", "SpotifyRadioMetadata.exe", "SpotifyRadio.ini"] {
            write(&root.join("plugins"), name, "x");
        }
        settle(&s.0, &cfg);
        assert!(community::vise_on(&root) && community::overview(&root).radio.enabled);
        community::set(&root, "radio", "VISE", false).unwrap();
        settle(&s.0, &cfg);
        assert!(!community::vise_on(&root) && state(&s.0, &cfg).problem.is_empty(), "with the radio off it goes");
        community::set(&root, "radio", "VISE", true).unwrap();
        assert!(community::vise_on(&root), "and comes back with it");
    }

    #[test]
    fn it_stays_on_with_kerosene_whoever_put_it() {
        let s = Scratch::new("menu-kerosene");
        let (mut cfg, root) = playing(&s.0);
        settle(&s.0, &cfg);
        cfg.mod_menu = false;
        write(&root, "plugins/Kerosene.asi", "x");
        settle(&s.0, &cfg);
        assert_eq!((community::vise_on(&root), state(&s.0, &cfg).problem.as_str()), (true, "mod_changed"));
        // Turned off by hand it needs nothing.
        std::fs::create_dir_all(root.join("plugins/disabled")).unwrap();
        std::fs::rename(root.join("plugins/Kerosene.asi"), root.join("plugins/disabled/Kerosene.asi")).unwrap();
        settle(&s.0, &cfg);
        assert!(!community::vise_on(&root) && state(&s.0, &cfg).problem.is_empty());
    }

    #[test]
    fn nothing_is_done_without_an_engine() {
        let s = Scratch::new("menu-no-engine");
        settle(&s.0, &Config::default());
        assert!(names(&s.0.root).is_empty());
    }
}
