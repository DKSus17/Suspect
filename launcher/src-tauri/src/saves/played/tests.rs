// SPDX-License-Identifier: GPL-3.0-or-later
use super::*;

const SLOT: &str = "SARC0015~f3ad35e1a05a7da0";
const PLAYER: &str = "Player~333dc56ddffd8ea0";
const SETTINGS: &str = "SettingsProfileSettings~0b4e25fca06268d0";
const DAY: u64 = 86_400;
/// Noon of a day in UTC.
const NOON: u64 = 20_000 * DAY + DAY / 2;

/// With the game closed.
fn keep_played(p: &Places, now: u64, offset: i64) -> Result<Option<String>, String> {
    super::keep_played(p, now, offset, &|| false)
}

fn keep_missed(p: &Places, now: u64, offset: i64) -> Result<Option<String>, String> {
    super::keep_missed(p, now, offset, &|| false)
}
/// Saves of a player's; the folder goes at the end.
struct Home(Places, PathBuf);
impl Drop for Home {
    fn drop(&mut self) {
        let _ = std::fs::remove_dir_all(&self.1);
    }
}

fn home(name: &str) -> Home {
    let root = std::env::temp_dir().join(format!("victory-suspect-played-{}-{name}", std::process::id()));
    let _ = std::fs::remove_dir_all(&root);
    let h = Home(places(&root), root);
    save(&h.0, SLOT, 1, "one");
    save(&h.0, PLAYER, 1, "me");
    save(&h.0, SETTINGS, 1, "set");
    h
}

fn container(p: &Places, name: &str) -> PathBuf {
    p.saves.join("0009").join("svc").join(name)
}

/// As the engine saves: a new version of the container in place of the last one.
fn save(p: &Places, name: &str, version: u32, text: &str) {
    let dir = container(p, name);
    let _ = std::fs::remove_dir_all(&dir);
    std::fs::create_dir_all(dir.join(format!("v{version}"))).unwrap();
    std::fs::write(dir.join(format!("v{version}")).join("0"), text).unwrap();
}

fn read(p: &Places, name: &str, version: u32) -> Option<String> {
    std::fs::read_to_string(container(p, name).join(format!("v{version}")).join("0")).ok()
}

fn of_kind(p: &Places, kind: &str) -> Vec<Copy> {
    list(p).copies.into_iter().filter(|c| c.kind == kind).collect()
}

fn folders(p: &Places) -> Vec<String> {
    subdirs(&p.library).iter().map(|d| name_of(d)).collect()
}

#[test]
fn a_session_with_something_saved_leaves_one_copy() {
    let h = home("change");
    let p = &h.0;
    let first = keep_played(p, NOON, 0).unwrap().expect("the first session");
    assert_eq!(keep_played(p, NOON + 60, 0), Ok(None), "nothing was saved since");
    save(p, SLOT, 2, "two");
    let second = keep_played(p, NOON + 120, 0).unwrap().expect("a new save");
    let copies = list(p).copies;
    assert_eq!(copies.iter().map(|c| (c.id.as_str(), c.kind, c.automatic, c.created, c.slots)).collect::<Vec<_>>(), [(second.as_str(), "played", true, NOON + 120, 1), (first.as_str(), "played", true, NOON, 1)]);
    // The saves in use were only read, and either copy can be played.
    assert_eq!(read(p, SLOT, 2).as_deref(), Some("two"));
    restore(p, &first).unwrap();
    assert_eq!((read(p, SLOT, 1).as_deref(), read(p, SLOT, 2), read(p, PLAYER, 1).as_deref()), (Some("one"), None, Some("me")));
    let undo = of_kind(p, "safety").remove(0);
    restore(p, &undo.id).unwrap();
    assert_eq!(read(p, SLOT, 2).as_deref(), Some("two"));
}

/// The engine names each save by its number: the same number with another text is another save too.
#[test]
fn the_bytes_count_and_not_only_the_sizes() {
    let h = home("bytes");
    keep_played(&h.0, NOON, 0).unwrap().unwrap();
    save(&h.0, SLOT, 1, "ONE");
    assert!(keep_played(&h.0, NOON + 60, 0).unwrap().is_some());
}

#[test]
fn a_start_with_nothing_saved_leaves_none() {
    let h = home("profile");
    let p = &h.0;
    keep_played(p, NOON, 0).unwrap().unwrap();
    // The game writes its profile again at each start, and its settings when they are changed.
    save(p, PLAYER, 2, "me, later");
    save(p, SETTINGS, 2, "other");
    // A save that was cut short, which the engine takes away by itself.
    std::fs::create_dir_all(container(p, SLOT).join("v2.new")).unwrap();
    std::fs::write(container(p, SLOT).join("v2.new").join("0"), "tw").unwrap();
    assert_eq!(keep_played(p, NOON + 60, 0), Ok(None));
    assert_eq!(list(p).copies.len(), 1);
}

#[test]
fn an_emptied_folder_is_never_a_copy() {
    let h = home("empty");
    let p = &h.0;
    keep_played(p, NOON, 0).unwrap().unwrap();
    std::fs::remove_dir_all(container(p, SLOT)).unwrap();
    assert_eq!(keep_played(p, NOON + 60, 0), Ok(None), "only the profile and the settings are left");
    std::fs::remove_dir_all(&p.saves).unwrap();
    assert_eq!(keep_played(p, NOON + 120, 0), Ok(None));
    assert_eq!(keep_missed(p, NOON + 180, 0), Ok(None));
    assert_eq!(list(p).copies.len(), 1, "the one of before stays");
}

/// The copies made before a change are few and go soon: the state after a session has one of its own.
#[test]
fn a_copy_before_a_change_does_not_stand_for_the_session() {
    let h = home("safety");
    let p = &h.0;
    keep(p, "Before a change", true).unwrap().unwrap();
    assert!(keep_played(p, NOON, 0).unwrap().is_some());
    // One of the player's own does: it is never taken away.
    save(p, SLOT, 2, "two");
    keep(p, "Mine", false).unwrap().unwrap();
    assert_eq!(keep_played(p, NOON + 60, 0), Ok(None));
}

#[test]
fn a_session_the_launcher_did_not_see_is_copied_with_the_time_it_was_saved() {
    let h = home("missed");
    let p = &h.0;
    let written = measure(&container(p, SLOT)).1;
    let id = keep_missed(p, written + 3 * DAY, 0).unwrap().unwrap();
    assert_eq!(list(p).copies[0].created, written);
    assert_eq!(keep_missed(p, written + 3 * DAY, 0), Ok(None), "and only once");
    assert_eq!(list(p).copies[0].id, id);
    // A clock set back: never a copy of tomorrow.
    save(p, SLOT, 2, "two");
    keep_missed(p, written - DAY, 0).unwrap().unwrap();
    assert!(list(p).copies.iter().any(|c| c.created == written - DAY));
}

#[test]
fn the_others_are_never_taken_away() {
    let h = home("others");
    let p = &h.0;
    let mine = keep(p, "Mine", false).unwrap().unwrap();
    let safety = keep(p, "Before a change", true).unwrap().unwrap();
    backup_before_version(p, "v2.1.0", 5).unwrap().unwrap();
    for n in 0..100u32 {
        save(p, SLOT, n + 2, &format!("save {n}"));
        keep_played(p, NOON + u64::from(n) * 60, 0).unwrap().unwrap();
    }
    let played = of_kind(p, "played");
    assert_eq!((played.len(), played[0].created), (OF_TODAY, NOON + 99 * 60));
    assert_eq!((of_kind(p, "own").remove(0).id, of_kind(p, "safety").remove(0).id), (mine, safety));
    assert_eq!(subdirs(&version_backups_dir(p)).len(), 1);
    // And those made before a change take none of these with them.
    for _ in 0..AUTOMATIC_KEPT + 3 {
        keep(p, "Before a change", true).unwrap().unwrap();
    }
    assert_eq!((of_kind(p, "safety").len(), of_kind(p, "played").len()), (AUTOMATIC_KEPT, OF_TODAY));
}

#[test]
fn an_earlier_day_keeps_its_newest_in_the_local_time() {
    let h = home("days");
    let p = &h.0;
    // 21:30 and 23:30 of one day, 00:30 of the next, at two hours from UTC.
    let midnight = 20_000 * DAY - 2 * 3600;
    let at = [midnight - 9000, midnight - 1800, midnight + 1800];
    for (n, t) in at.iter().enumerate() {
        save(p, SLOT, n as u32 + 2, &format!("save {n}"));
        keep_played(p, *t, 7200).unwrap().unwrap();
    }
    assert_eq!(of_kind(p, "played").iter().map(|c| c.created).collect::<Vec<_>>(), [at[2], at[1]]);
}

#[test]
fn what_goes_is_by_day_and_by_size() {
    let copy = |n: u64, at: u64, bytes: u64| (format!("play-{at}-{n}"), at, bytes, HashSet::from([SLOT.to_string()]));
    let left = |all: &[Made], made: &str, now: u64| {
        let gone = too_many(all, made, now, 0);
        all.iter().filter(|c| !gone.contains(&c.0.as_str())).map(|c| c.1).collect::<Vec<_>>()
    };
    // Forty days with two each: the newest of the thirty days before today, and all of today.
    let days: Vec<_> = (0..40).flat_map(|d| [copy(0, NOON - d * DAY, 1), copy(0, NOON - d * DAY - 60, 1)]).collect();
    let kept = left(&days, "", NOON);
    assert_eq!((kept.len(), kept[0], kept[1], kept[2], *kept.last().unwrap()), (2 + EARLIER_DAYS, NOON, NOON - 60, NOON - DAY, NOON - 30 * DAY));
    // After two months away they are all still there: the days are those with a copy.
    let away: Vec<_> = (0..10).map(|d| copy(0, NOON - d * DAY, 1)).collect();
    assert_eq!(left(&away, "", NOON + 60 * DAY).len(), 10);
    // By size the oldest go, and with them a small one that would still fit; never the newest five.
    let mb = |n: u64| n << 20;
    let large: Vec<_> = (0..9).map(|d| copy(0, NOON - d * DAY, if d == 8 { 1 } else { mb(90) })).collect();
    assert_eq!(left(&large, "", NOON).len(), 5);
    let huge: Vec<_> = (0..9).map(|d| copy(0, NOON - d * DAY, mb(400))).collect();
    assert_eq!(left(&huge, "", NOON), (0..NEWEST as u64).map(|d| NOON - d * DAY).collect::<Vec<_>>());
    // The one just made stays, also when its day has a later one.
    let late = [copy(0, NOON - DAY, 1), copy(0, NOON - DAY - 60, 1)];
    assert_eq!(left(&late, "", NOON), [NOON - DAY]);
    assert_eq!(left(&late, &late[1].0, NOON), [NOON - DAY, NOON - DAY - 60]);
    // A clock that was ahead: what it made counts as of today.
    assert_eq!(left(&[copy(0, NOON + 5 * DAY, 1), copy(0, NOON, 1)], "", NOON).len(), 2);
}

#[test]
fn a_copy_cut_short_is_not_listed_and_goes() {
    let h = home("cut");
    let p = &h.0;
    for left in ["play-5-0.part", "copy-5-0.part"] {
        std::fs::create_dir_all(p.library.join(left).join("saves").join("0009").join("svc").join(SLOT)).unwrap();
    }
    assert!(list(p).copies.is_empty());
    assert!(restore(p, "play-5-0.part").is_err());
    let id = keep_played(p, NOON, 0).unwrap().unwrap();
    assert_eq!(folders(p), ["copy-5-0.part".to_string(), id], "only what is of here");
}

#[test]
fn a_failure_is_said_until_a_copy_is_made() {
    let h = home("failed");
    let p = &h.0;
    assert_eq!(list(p).failed, "");
    // A link among the saves: where it leads is not the player's saves, so there is no copy.
    let (to, link) = (h.1.join("elsewhere"), container(p, SLOT).join("v9"));
    std::fs::create_dir_all(&to).unwrap();
    let made = std::process::Command::new("cmd").args(["/c", "mklink", "/J"]).arg(&link).arg(&to).output().unwrap();
    assert!(made.status.success(), "{}", String::from_utf8_lossy(&made.stderr));
    let why = keep_played(p, NOON, 0).unwrap_err();
    assert!(why.contains("link"), "{why}");
    assert_eq!((list(p).failed, list(p).copies.len(), folders(p).len()), (why, 0, 0));
    assert_eq!(read(p, SLOT, 1).as_deref(), Some("one"));
    std::fs::remove_dir(&link).unwrap();
    keep_played(p, NOON + 60, 0).unwrap().unwrap();
    assert_eq!(list(p).failed, "");
}

/// Through the launcher's own start, with a script in place of the engine: a session that saves and then ends in
/// a crash leaves its copy, one that saves nothing leaves none, and what an unseen one saved is copied before.
#[test]
fn every_way_a_session_ends_leaves_its_copy() {
    use crate::engine::{self, Start};
    if engine::running_game() == "suspect" {
        eprintln!("the game is open on this PC: not tried");
        return;
    }
    let _one = crate::held(&engine::CANCEL_TESTS);
    let h = home("session");
    let p = &h.0;
    let (root, cache) = (h.1.join("engine"), h.1.join("cache"));
    std::fs::create_dir_all(&root).unwrap();
    std::fs::create_dir_all(&cache).unwrap();
    let cmd = Path::new(&std::env::var("SystemRoot").unwrap()).join("System32").join("cmd.exe");
    let start = Start { root: root.clone(), exe: cmd, tag: "v0".into(), args: vec!["/d".into(), "/c".into(), root.join("game.cmd").display().to_string()], cache: cache.clone(), ..Start::default() };
    // Its shaders are made: nothing runs before the game.
    std::fs::write(cache.join(engine::MARKS), format!("{{\"{}\":1}}", engine::prepare_key(&start))).unwrap();
    let session = |script: &str| {
        std::fs::write(root.join("game.cmd"), format!("@echo off\r\n{script}\r\n")).unwrap();
        let home = crate::home::Home { root: h.1.clone() };
        for _ in 0..200 {
            match engine::play(&home, &crate::home::Config::default(), &crate::gpu::Pc::default(), &start, &|_| {}) {
                // Another test has the one start there can be.
                Err(e) if e == "busy" => std::thread::sleep(std::time::Duration::from_millis(50)),
                ended => return ended.unwrap().code,
            }
        }
        panic!("the start stayed busy");
    };
    let count = || of_kind(p, "played").len();

    // What was there from before this version had copies of this kind.
    assert_eq!((session("exit /b 0"), count()), (0, 1));
    assert_eq!((session("exit /b 0"), count()), (0, 1), "nothing was saved");
    let new = container(p, SLOT).join("v2");
    let save_it = format!("mkdir \"{0}\"\r\necho saved> \"{0}\\0\"", new.display());
    assert_eq!((session(&format!("{save_it}\r\nexit /b 101")), count()), (101, 2), "a crash after saving");
    let last = of_kind(p, "played").remove(0);
    let copied = p.library.join(&last.id).join("saves").join("0009").join("svc").join(SLOT).join("v2").join("0");
    assert_eq!(std::fs::read_to_string(copied).unwrap().trim(), "saved");
    // The launcher was closed when this one ended: its copy is made before the next start changes anything.
    save(p, SLOT, 7, "unseen");
    let wipe = format!("rmdir /s /q \"{}\"", container(p, SLOT).display());
    assert_eq!((session(&format!("{wipe}\r\nexit /b 0")), count()), (0, 3));
    let seven = |c: &Copy| p.library.join(&c.id).join("saves").join("0009").join("svc").join(SLOT).join("v7").join("0");
    assert!(of_kind(p, "played").iter().any(|c| std::fs::read_to_string(seven(c)).is_ok_and(|t| t == "unseen")));
    assert_eq!(read(p, SLOT, 7), None, "and the emptied saves were not copied over it");
}

/// A launcher before 3.0.0 that shares the folder does not know a game of this one by its name. While one runs, the two
/// locks that launcher asks for before it touches the saved games or the engines are held, and it finds them busy;
/// they are free again before this session's own copy is made.
#[test]
fn another_launcher_finds_the_saved_games_and_the_engines_busy_while_a_game_runs() {
    use crate::engine::{self, Start};
    use std::os::windows::fs::OpenOptionsExt;
    if engine::running_game() == "suspect" {
        eprintln!("the game is open on this PC: not tried");
        return;
    }
    let _one = crate::held(&engine::CANCEL_TESTS);
    let h = home("apart");
    let p = &h.0;
    let (root, cache) = (h.1.join("engine"), h.1.join("cache"));
    std::fs::create_dir_all(&root).unwrap();
    std::fs::create_dir_all(&cache).unwrap();
    let cmd = Path::new(&std::env::var("SystemRoot").unwrap()).join("System32").join("cmd.exe");
    let start = Start { root: root.clone(), exe: cmd, tag: "v0".into(), args: vec!["/d".into(), "/c".into(), root.join("game.cmd").display().to_string()], cache: cache.clone(), ..Start::default() };
    std::fs::write(cache.join(engine::MARKS), format!("{{\"{}\":1}}", engine::prepare_key(&start))).unwrap();
    let locks = [p.library.with_file_name("saves.lock"), h.1.join("launcher").join("component-update.lock")];
    // The game saves, and then tries what the other launcher would: to open each of the two.
    let (new, seen) = (container(p, SLOT).join("v2"), root.join("seen.txt"));
    let mut script = format!("@echo off\r\nmkdir \"{0}\"\r\necho saved> \"{0}\\0\"\r\n", new.display());
    for lock in &locks {
        script += &format!("type \"{}\" >nul 2>&1 && (echo free>> \"{1}\") || (echo busy>> \"{1}\")\r\n", lock.display(), seen.display());
    }
    std::fs::write(root.join("game.cmd"), script + "exit /b 0\r\n").unwrap();
    let home = crate::home::Home { root: h.1.clone() };
    // From this program too, as any other handle: Windows' error 32 while the game is there.
    let tried = std::cell::RefCell::new(Vec::new());
    let say = |progress: engine::Progress| {
        if progress.state == "running" {
            tried.borrow_mut().extend(locks.iter().map(|lock| std::fs::File::open(lock).err().and_then(|e| e.raw_os_error())));
        }
    };
    let ended = (0..200).find_map(|_| match engine::play(&home, &crate::home::Config::default(), &crate::gpu::Pc::default(), &start, &say) {
        // Another test has the one start there can be.
        Err(e) if e == "busy" => {
            std::thread::sleep(std::time::Duration::from_millis(50));
            None
        }
        ended => Some(ended.unwrap()),
    });
    assert_eq!(ended.expect("the start stayed busy").code, 0);
    assert_eq!(std::fs::read_to_string(&seen).unwrap().split_whitespace().collect::<Vec<_>>(), ["busy", "busy"]);
    assert!(!tried.borrow().is_empty() && tried.borrow().iter().all(|error| *error == Some(32)), "{:?}", tried.borrow());
    // The game is closed: both are anybody's again, and what it saved has its copy.
    for lock in &locks {
        assert!(std::fs::OpenOptions::new().write(true).share_mode(0).open(lock).is_ok(), "{}", lock.display());
    }
    let last = of_kind(p, "played").remove(0);
    let copied = p.library.join(&last.id).join("saves").join("0009").join("svc").join(SLOT).join("v2").join("0");
    assert_eq!(std::fs::read_to_string(copied).unwrap().trim(), "saved");
}