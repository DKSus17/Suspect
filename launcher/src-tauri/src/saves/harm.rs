// SPDX-License-Identifier: GPL-3.0-or-later
//! What may go wrong around the player's saved games: each test tries to make the launcher lose or damage one.

use super::*;
use std::os::windows::fs::OpenOptionsExt;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::Barrier;
use std::time::{Duration, Instant, UNIX_EPOCH};

const GAMES: [&str; 3] = ["SARC0000~00000000000000a0", "SARC0001~00000000000000a1", "SARC0015~f3ad35e1a05a7da0"];
const PLAYER: &str = "Player~333dc56ddffd8ea0";
const DAY: u64 = 86_400;
const NOON: u64 = 20_000 * DAY + DAY / 2;
/// A clock that was far ahead: the year 2096.
const AHEAD: u64 = 4_000_000_000;
/// Files of a version besides its manifest.
const BLOBS: usize = 4;

/// With the game closed.
fn keep_played(p: &Places, now: u64, offset: i64) -> Result<Option<String>, String> {
    super::keep_played(p, now, offset, &|| false)
}

fn keep_missed(p: &Places, now: u64, offset: i64) -> Result<Option<String>, String> {
    super::keep_missed(p, now, offset, &|| false)
}
struct Home(Places, PathBuf);
impl Drop for Home {
    fn drop(&mut self) {
        let _ = std::fs::remove_dir_all(&self.1);
    }
}

fn at(root: PathBuf) -> Home {
    let _ = std::fs::remove_dir_all(&root);
    let h = Home(places(&root), root);
    save_all(&h.0, 1, "first");
    h
}

fn home(name: &str) -> Home {
    at(std::env::temp_dir().join(format!("victory-suspect-harm-{}-{name}", std::process::id())))
}

fn below(saves: &Path, container: &str) -> PathBuf {
    saves.join("0009").join("svc").join(container)
}

/// As the engine saves (`xgamesave.rs`): a whole new version, given its name at once, and then the earlier ones go.
fn save(p: &Places, container: &str, version: u32, text: &str) {
    let dir = below(&p.saves, container);
    let staged = dir.join(format!("v{version}.new"));
    std::fs::create_dir_all(&staged).unwrap();
    for n in 0..BLOBS {
        std::fs::write(staged.join(n.to_string()), text).unwrap();
    }
    std::fs::write(staged.join("manifest"), text).unwrap();
    std::fs::rename(&staged, dir.join(format!("v{version}"))).unwrap();
    for old in subdirs(&dir) {
        if name_of(&old) != format!("v{version}") {
            let _ = std::fs::remove_dir_all(old);
        }
    }
}

fn save_all(p: &Places, version: u32, text: &str) {
    for c in GAMES.iter().chain([&PLAYER]) {
        save(p, c, version, text);
    }
}

/// What the engine would load of a container: the text of its newest version, when that one is whole.
fn loads(saves: &Path, container: &str) -> Option<String> {
    let newest = subdirs(&below(saves, container)).into_iter().filter(|d| !name_of(d).ends_with(".new")).max_by_key(|d| name_of(d)[1..].parse::<u32>().unwrap())?;
    let text = std::fs::read_to_string(newest.join("manifest")).ok()?;
    (0..BLOBS).all(|n| std::fs::read_to_string(newest.join(n.to_string())).is_ok_and(|t| t == text)).then_some(text)
}

/// The one state all of `saves` is in; an error when a container is missing, not whole or of another moment.
fn state(saves: &Path) -> Result<String, String> {
    let all: Vec<_> = GAMES.iter().map(|c| loads(saves, c)).collect();
    match &all[0] {
        Some(t) if all.iter().all(|a| a.as_ref() == Some(t)) => Ok(t.clone()),
        _ => Err(format!("{all:?}")),
    }
}

fn copied(p: &Places, id: &str) -> PathBuf {
    p.library.join(id).join("saves")
}

fn listed(p: &Places) -> Vec<Copy> {
    list(p).copies
}

/// Every copy in the list can be gone back to.
fn all_whole(p: &Places) -> Result<(), String> {
    listed(p).iter().try_for_each(|c| state(&copied(p, &c.id)).map(drop).map_err(|why| format!("{}: {why}", c.id)))
}

fn holds(p: &Places, container: &str, text: &str) -> bool {
    listed(p).iter().any(|c| loads(&copied(p, &c.id), container).as_deref() == Some(text))
}

/// A copy that is there already, with this time in its name.
fn earlier(p: &Places, id: &str, text: &str) {
    for c in GAMES {
        let dir = below(&copied(p, id), c).join("v1");
        std::fs::create_dir_all(&dir).unwrap();
        for n in 0..BLOBS {
            std::fs::write(dir.join(n.to_string()), text).unwrap();
        }
        std::fs::write(dir.join("manifest"), text).unwrap();
    }
    std::fs::write(p.library.join(id).join("name.txt"), "Earlier").unwrap();
}

fn junction(link: &Path, to: &Path) {
    std::fs::create_dir_all(to).unwrap();
    let made = std::process::Command::new("cmd").args(["/c", "mklink", "/J"]).arg(link).arg(to).output().unwrap();
    assert!(made.status.success(), "{}", String::from_utf8_lossy(&made.stderr));
}

fn change(p: &Places, what: &str, id: &str) -> Result<(), String> {
    super::change(p, what, id, &|| false)
}

/// The folders of a change that was not finished.
fn leftovers(p: &Places) -> Vec<String> {
    let title = p.saves.parent().unwrap();
    subdirs(title).iter().chain(&subdirs(&p.library)).map(|d| name_of(d)).filter(|n| [".next", ".before", ".part", ".gone"].iter().any(|e| n.ends_with(e))).collect()
}

// ---- the game still writes ----

/// The game can start itself again as it ends, and then it is there when the launcher sees the session end.
#[test]
fn nothing_is_read_while_the_game_is_open() {
    let h = home("open");
    let p = &h.0;
    assert_eq!(super::keep_played(p, NOON, 0, &|| true), Ok(None));
    assert_eq!(super::keep_missed(p, NOON, 0, &|| true), Ok(None));
    assert_eq!((listed(p).len(), list(p).failed), (0, String::new()));
    assert!(keep_missed(p, NOON, 0).unwrap().is_some(), "the next start makes it");
}

/// And should it be opened in that very moment, no save of its own fails because of the copy: the names it gives
/// (`save`, above) are refused by Windows while somebody has a file of theirs open.
#[test]
fn a_copy_made_while_the_game_saves_is_whole_or_is_not_there() {
    let h = home("writing");
    let p = &h.0;
    // At first the game saves without a rest, and then now and again.
    let (stop, rest) = (AtomicBool::new(false), AtomicBool::new(false));
    let made = std::thread::scope(|s| {
        s.spawn(|| {
            for n in 2.. {
                if stop.load(Ordering::SeqCst) {
                    break;
                }
                save_all(p, n, &format!("save {n}"));
                std::thread::sleep(Duration::from_millis(if rest.load(Ordering::SeqCst) { 700 } else { u64::from(n % 7) }));
            }
        });
        let (began, mut made) = (Instant::now(), 0);
        while began.elapsed() < Duration::from_secs(9) {
            rest.store(began.elapsed() > Duration::from_secs(6), Ordering::SeqCst);
            made += keep_played(p, NOON + made * 60, 0).is_ok_and(|id| id.is_some()) as u64;
        }
        stop.store(true, Ordering::SeqCst);
        made
    });
    // A copy may be of between two containers of the same save, as the game itself would find them; but each is whole.
    for c in listed(p) {
        for g in GAMES {
            assert!(loads(&copied(p, &c.id), g).is_some(), "{} of {made} has half of {g}", c.id);
        }
    }
    assert!(made > 0, "and copies are made in between");
}

/// Plays a game that gives a save its name over and over while `look` goes on beside it, and counts how often Windows
/// refuses. The engine asks only once (`commit` in `xgamesave.rs`): each of these is a save the player loses. The save
/// has many files, so that who looks into it is in there for long, and the first ones are those of the version before,
/// as the engine shares what did not change.
fn refused_while(p: &Places, look: impl Fn() + Sync) -> usize {
    let dir = below(&p.saves, GAMES[1]);
    let (before, writing, saved) = (dir.join("v1"), dir.join("v2.new"), dir.join("v2"));
    std::fs::create_dir_all(&writing).unwrap();
    for n in 0..200 {
        let file = writing.join(n.to_string());
        if n < BLOBS {
            std::fs::hard_link(before.join(n.to_string()), file).unwrap();
        } else {
            std::fs::write(file, "new").unwrap();
        }
    }
    let stop = AtomicBool::new(false);
    std::thread::scope(|s| {
        let looks = s.spawn(|| {
            let mut looks = 0;
            while !stop.load(Ordering::SeqCst) {
                look();
                looks += 1;
            }
            looks
        });
        let (began, mut refused) = (Instant::now(), 0);
        while began.elapsed() < Duration::from_millis(1500) {
            // The save is still being written most of the time, and has its name only for a moment.
            let writes = Instant::now();
            while writes.elapsed() < Duration::from_micros(300) {
                std::hint::spin_loop();
            }
            refused += usize::from(std::fs::rename(&writing, &saved).is_err());
            // Back for the next time, once nobody reads it: a save that has its name may be read.
            while saved.exists() && std::fs::rename(&saved, &writing).is_err() {
                std::thread::yield_now();
            }
        }
        stop.store(true, Ordering::SeqCst);
        assert!(looks.join().unwrap() > 0);
        refused
    })
}

/// The page of the saved games can be opened with the game running.
#[test]
fn the_list_of_the_page_costs_the_game_no_save() {
    let h = home("refused-list");
    assert_eq!(refused_while(&h.0, || drop(list(&h.0))), 0, "saves the game lost");
}

/// The game can be opened again while the copy of the last session is made.
#[test]
fn the_copy_after_a_session_costs_the_game_no_save() {
    let h = home("refused-copy");
    let p = &h.0;
    let look = || {
        // Without the last one, or the next is not made: nothing would be new.
        let _ = std::fs::remove_dir_all(&p.library);
        let _ = keep_played(p, NOON, 0);
    };
    assert_eq!(refused_while(p, look), 0, "saves the game lost");
}

/// The page of the storage can measure with the game running.
#[test]
fn the_sizes_of_the_storage_page_cost_the_game_no_save() {
    let h = home("refused-sizes");
    assert_eq!(refused_while(&h.0, || drop(crate::storage::state(&h.1, &h.1.join("backups"), true))), 0, "saves the game lost");
}

/// The game can be opened while the backup is written.
#[test]
fn the_backup_in_a_zip_costs_the_game_no_save() {
    let h = home("refused-zip");
    assert_eq!(refused_while(&h.0, || drop(crate::storage::backup(&h.1, &h.1.join("backups"), ""))), 0, "saves the game lost");
}

/// What the page says of a saved game is of what the game would load, not of a save cut short beside it.
#[test]
fn an_unfinished_save_is_not_in_the_size_of_the_game() {
    let h = home("half-size");
    let p = &h.0;
    let size = |s: Saves| s.slots.into_iter().find(|s| s.id == GAMES[1]).unwrap().bytes;
    let whole = size(list(p));
    let half = below(&p.saves, GAMES[1]).join("v2.new");
    std::fs::create_dir_all(&half).unwrap();
    std::fs::write(half.join("0"), "half a save").unwrap();
    assert_eq!(size(list(p)), whole);
}

/// Nor does the copy after a session take its time from one: it is of when the player last saved.
#[test]
fn an_unfinished_save_does_not_give_the_copy_its_time() {
    let h = home("half-time");
    let p = &h.0;
    let dated = |file: &Path, at: u64| {
        let f = std::fs::OpenOptions::new().write(true).open(file).unwrap();
        f.set_modified(UNIX_EPOCH + Duration::from_secs(at)).unwrap();
    };
    for g in GAMES {
        for n in (0..BLOBS).map(|n| n.to_string()).chain(["manifest".into()]) {
            dated(&below(&p.saves, g).join("v1").join(n), NOON);
        }
    }
    let half = below(&p.saves, GAMES[1]).join("v2.new");
    std::fs::create_dir_all(&half).unwrap();
    std::fs::write(half.join("0"), "half a save").unwrap();
    dated(&half.join("0"), NOON + 3600);
    keep_missed(p, NOON + DAY, 0).unwrap().unwrap();
    assert_eq!(listed(p)[0].created, NOON);
}

// ---- two windows of the launcher ----

#[test]
fn two_launchers_at_once_leave_whole_copies_and_whole_saves() {
    let h = home("two");
    let p = &h.0;
    earlier(p, "copy-5-0", "old");
    let mut wrong = Vec::new();
    for round in 0..32u64 {
        let text = format!("round {round}");
        save_all(p, round as u32 + 2, &text);
        let (gate, now) = (Barrier::new(2), NOON + round * 60);
        std::thread::scope(|s| {
            s.spawn(|| {
                gate.wait();
                let _ = keep_played(p, now, 0);
            });
            s.spawn(|| {
                gate.wait();
                std::thread::sleep(Duration::from_millis(round / 4 * 3));
                let _ = match round % 4 {
                    0 => keep_played(p, now, 0).map(drop),
                    1 => keep_played(p, now + 1, 0).map(drop),
                    2 => change(p, "keep", "Mine"),
                    _ => change(p, "restore", "copy-5-0"),
                };
            });
        });
        if let Err(why) = state(&p.saves).map(drop).and_then(|()| all_whole(p)) {
            wrong.push(format!("round {round}: {why}"));
        }
        if !p.saves.exists() {
            break;
        }
    }
    assert!(wrong.is_empty(), "{} of 32: {}", wrong.len(), wrong[0]);
}
#[test]
fn one_window_at_a_time_has_the_saves_and_none_with_the_game_open() {
    let h = home("one");
    let p = &h.0;
    earlier(p, "copy-5-0", "old");
    let held = hold(p).unwrap();
    let started = &AtomicBool::new(false);
    assert_eq!(super::safe::hold_for(p, Duration::from_millis(60)).err().as_deref(), Some("busy"));
    std::thread::scope(|s| {
        // The game is started from the other window while this one waits for its turn.
        let asked = s.spawn(move || super::change(p, "restore", "copy-5-0", &|| started.load(Ordering::SeqCst)));
        std::thread::sleep(Duration::from_millis(80));
        started.store(true, Ordering::SeqCst);
        drop(held);
        assert_eq!(asked.join().unwrap(), Err("running".into()));
    });
    for (what, id) in [("restore", "copy-5-0"), ("start_over", ""), ("delete_slot", GAMES[0]), ("delete_copy", "copy-5-0"), ("keep", "Mine")] {
        assert_eq!(super::change(p, what, id, &|| true), Err("running".into()), "{what}");
    }
    assert_eq!((state(&p.saves).as_deref(), listed(p).len()), (Ok("first"), 1));
}

// ---- the clock ----

/// The copy made just before a change is what the player goes back with: no other one takes its place, however late
/// their dates are.
#[test]
fn a_copy_before_a_change_stays_when_the_clock_was_ahead() {
    let h = home("ahead");
    let p = &h.0;
    for n in 0..AUTOMATIC_KEPT {
        earlier(p, &format!("auto-{AHEAD}-{n}"), "old");
    }
    change(p, "delete_slot", GAMES[0]).unwrap();
    assert_eq!(loads(&p.saves, GAMES[0]), None);
    assert!(holds(p, GAMES[0], "first"), "the game taken away is in no copy");
    change(p, "delete_slot", GAMES[1]).unwrap();
    change(p, "start_over", "").unwrap();
    assert!(GAMES.iter().all(|g| holds(p, g, "first")), "each of the last changes can be undone");
    assert_eq!(listed(p).len(), AUTOMATIC_KEPT);
}

#[test]
fn going_back_can_be_undone_when_the_clock_was_ahead() {
    let h = home("ahead-back");
    let p = &h.0;
    for n in 0..AUTOMATIC_KEPT {
        earlier(p, &format!("auto-{AHEAD}-{n}"), "old");
    }
    change(p, "restore", &format!("auto-{AHEAD}-0")).unwrap();
    assert_eq!(state(&p.saves).as_deref(), Ok("old"));
    assert!(GAMES.iter().all(|g| holds(p, g, "first")), "what was played before going back is in no copy");
}

#[test]
fn the_copy_before_a_version_stays_when_the_clock_was_ahead() {
    let h = home("ahead-version");
    let p = &h.0;
    for n in 0..VERSION_BACKUPS_KEPT {
        std::fs::create_dir_all(version_backups_dir(p).join(format!("{:011}-v{n}", AHEAD + n as u64)).join("saves")).unwrap();
    }
    let made = backup_before_version(p, "v2.1.0", NOON).unwrap().unwrap();
    assert_eq!(state(&made.join("saves")).as_deref(), Ok("first"));
    assert_eq!(subdirs(&version_backups_dir(p)).len(), VERSION_BACKUPS_KEPT);
}

/// A PC whose clock went back years (an empty battery on the board) takes none of the copies of before away.
#[test]
fn a_clock_that_goes_back_takes_no_copy_away() {
    let h = home("back");
    let p = &h.0;
    for d in (0..29).rev() {
        earlier(p, &format!("play-{}-0", NOON - d * DAY), &format!("day {d}"));
    }
    for n in 0..OF_ONE_DAY {
        earlier(p, &format!("play-{}-1", NOON + 60 + n), &format!("today {n}"));
    }
    let before: Vec<String> = listed(p).into_iter().map(|c| c.id).collect();
    for n in 0..3 {
        save_all(p, n + 2, &format!("wrong clock {n}"));
        keep_played(p, 5_000 * DAY + u64::from(n), 0).unwrap().unwrap();
    }
    let after: Vec<String> = listed(p).into_iter().map(|c| c.id).collect();
    let lost: Vec<_> = before.iter().filter(|id| !after.contains(id)).collect();
    assert!(lost.is_empty(), "{} lost: {lost:?}", lost.len());
    assert!((0..3).all(|n| holds(p, GAMES[0], &format!("wrong clock {n}"))));
}
const OF_ONE_DAY: u64 = 15;

/// Two games deleted by the player, and the launcher closed when the last session ended: the copy of what is left
/// is of today, and does not push out the whole one of that day.
#[test]
fn a_copy_after_a_deletion_does_not_take_the_place_of_the_one_with_the_game() {
    let h = home("deleted");
    let p = &h.0;
    for g in GAMES {
        for n in (0..BLOBS).map(|n| n.to_string()).chain(["manifest".into()]) {
            let f = std::fs::OpenOptions::new().write(true).open(below(&p.saves, g).join("v1").join(n)).unwrap();
            f.set_modified(UNIX_EPOCH + Duration::from_secs(NOON)).unwrap();
        }
    }
    keep_missed(p, NOON + 3600, 0).unwrap().expect("the session the launcher did not see");
    assert_eq!(listed(p)[0].created, NOON);
    change(p, "delete_slot", GAMES[0]).unwrap();
    keep_missed(p, NOON + DAY, 0).unwrap().unwrap();
    save(p, GAMES[1], 2, "second");
    keep_played(p, NOON + DAY + 600, 0).unwrap().unwrap();
    let played: Vec<Copy> = listed(p).into_iter().filter(|c| c.kind == "played").collect();
    let of_that_day: Vec<_> = played.iter().filter(|c| c.created == NOON).map(|c| c.slots).collect();
    assert_eq!(of_that_day, [3], "that day had three games: {played:?}");
}

/// The day of a copy goes by the time zone of now: after a journey some days join, and of those the newest stays.
#[test]
fn another_time_zone_leaves_no_long_gap() {
    let h = home("zone");
    let p = &h.0;
    let times: Vec<u64> = (0..18).map(|n| NOON + n * 8 * 3600).collect();
    for (from, to) in [(0, 10 * 3600), (9 * 3600, -8 * 3600), (3600, 7200)] {
        let _ = std::fs::remove_dir_all(&p.library);
        for (n, t) in times.iter().enumerate() {
            save_all(p, n as u32 + 2, &format!("{from} {t}"));
            keep_played(p, *t, if n < 9 { from } else { to }).unwrap().unwrap();
        }
        let kept: Vec<u64> = listed(p).iter().map(|c| c.created).collect();
        for t in &times {
            assert!(kept.iter().any(|k| k >= t && k - t <= 2 * DAY), "nothing for two days after {t}: {kept:?}");
        }
    }
}

// ---- what is taken away ----

/// Files the player lost in one evening (or a story begun again): the copy with fewer games is the newest of the
/// day, and the one that still has the others stays beside it.
#[test]
fn the_last_copy_with_a_game_stays_when_a_later_one_has_fewer() {
    let h = home("fewer");
    let p = &h.0;
    keep_played(p, NOON, 0).unwrap().unwrap();
    for g in &GAMES[1..] {
        std::fs::remove_dir_all(below(&p.saves, g)).unwrap();
    }
    save(p, GAMES[0], 2, "alone");
    keep_played(p, NOON + 3600, 0).unwrap().unwrap();
    save(p, GAMES[0], 3, "next day");
    keep_played(p, NOON + DAY, 0).unwrap().unwrap();
    assert!(GAMES[1..].iter().all(|g| holds(p, g, "first")), "{:?}", listed(p));
}

/// A program that holds a file of a copy open (an antivirus, a backup) stops its removal halfway.
#[test]
fn a_copy_that_cannot_be_removed_whole_is_not_left_in_half() {
    let h = home("held");
    let p = &h.0;
    let hold = |id: &str| std::fs::OpenOptions::new().read(true).share_mode(3).open(below(&copied(p, id), GAMES[2]).join("v1").join("manifest")).unwrap();
    earlier(p, "copy-5-0", "old");
    let open = hold("copy-5-0");
    let _ = change(p, "delete_copy", "copy-5-0");
    all_whole(p).unwrap();
    drop(open);
    for n in 0..AUTOMATIC_KEPT {
        earlier(p, &format!("auto-{}-0", 100 + n), "old");
    }
    let open = hold("auto-100-0");
    keep(p, "Before a change", true).unwrap().unwrap();
    all_whole(p).unwrap();
    drop(open);
    keep(p, "Before a change", true).unwrap().unwrap();
    assert_eq!(listed(p).iter().filter(|c| c.kind == "safety").count(), AUTOMATIC_KEPT, "and it goes later");
}

// ---- going back that is cut short ----

#[test]
fn saves_set_aside_when_the_pc_went_off_come_back() {
    let h = home("cut");
    let p = &h.0;
    // Between the two names of `restore`.
    std::fs::rename(&p.saves, p.saves.with_extension("before")).unwrap();
    std::fs::create_dir_all(p.saves.with_extension("next")).unwrap();
    let made = keep_missed(p, NOON, 0);
    assert_eq!(state(&p.saves).as_deref(), Ok("first"), "the next start finds no saved games");
    assert!(made.unwrap().is_some());
    assert_eq!(state(&copied(p, &listed(p)[0].id)).as_deref(), Ok("first"));
}

#[test]
fn a_copy_with_nothing_in_it_does_not_replace_the_saves() {
    let h = home("hollow");
    let p = &h.0;
    std::fs::create_dir_all(copied(p, "copy-5-0").join("0009").join("svc")).unwrap();
    assert!(change(p, "restore", "copy-5-0").is_err());
    assert_eq!(state(&p.saves).as_deref(), Ok("first"));
}

// ---- links ----

#[test]
fn saves_behind_a_link_are_never_changed_without_a_copy() {
    let h = home("link");
    let p = &h.0;
    earlier(p, "copy-5-0", "old");
    // The player's folder moved to another drive, with a link in its place.
    let away = h.1.join("away");
    std::fs::rename(p.saves.join("0009"), &away).unwrap();
    junction(&p.saves.join("0009"), &away);
    let safe = |what: &str| {
        assert!(GAMES.iter().all(|g| loads(&p.saves, g).as_deref() == Some("first") || holds(p, g, "first")), "after {what} the games are in no copy and not in use");
    };
    let _ = change(p, "restore", "copy-5-0");
    safe("going back");
    let _ = change(p, "start_over", "");
    safe("starting over");
    assert!(keep_played(p, NOON, 0).is_err(), "that no copy is made is said");
    assert_ne!(list(p).failed, "");
    assert_eq!(loads(&p.saves, GAMES[0]).as_deref(), Some("first"));
}

#[test]
fn the_whole_saves_folder_may_be_a_link() {
    let h = home("link-whole");
    let p = &h.0;
    let away = h.1.join("away");
    std::fs::rename(&p.saves, &away).unwrap();
    junction(&p.saves, &away);
    let first = keep_played(p, NOON, 0).unwrap().unwrap();
    save_all(p, 2, "second");
    keep_played(p, NOON + 60, 0).unwrap().unwrap();
    change(p, "restore", &first).unwrap();
    assert_eq!(state(&p.saves).as_deref(), Ok("first"));
    assert_eq!(state(&away).as_deref(), Ok("second"), "what the link leads to is not emptied");
    assert!(GAMES.iter().all(|g| holds(p, g, "second")));
}

// ---- long paths, files that cannot be written over, a full disk ----

#[test]
fn a_very_long_path_works_like_any_other() {
    let top = std::env::temp_dir().join(format!("victory-suspect-harm-{}-long", std::process::id()));
    // Exceed 400 characters even with a short runner TEMP and a one-digit PID.
    let mut h = at((0..4).fold(top.clone(), |d, _| d.join("l".repeat(110))));
    // All of it goes at the end, and not only the deepest folder.
    h.1 = top;
    let p = &h.0;
    assert!(p.saves.as_os_str().len() > 400);
    let first = keep_played(p, NOON, 0).unwrap().unwrap();
    save_all(p, 2, "second");
    keep_played(p, NOON + 60, 0).unwrap().unwrap();
    all_whole(p).unwrap();
    change(p, "restore", &first).unwrap();
    assert_eq!(state(&p.saves).as_deref(), Ok("first"));
    for n in 0..30 {
        save_all(p, n + 3, &format!("save {n}"));
        keep_played(p, NOON + 120 + u64::from(n), 0).unwrap().unwrap();
    }
    assert!(leftovers(p).is_empty() && listed(p).len() < 30, "{:?}", leftovers(p));
}

#[test]
fn read_only_files_stop_nothing() {
    let h = home("read-only");
    let p = &h.0;
    let locked = below(&p.saves, GAMES[0]).join("v1").join("0");
    let mut rights = std::fs::metadata(&locked).unwrap().permissions();
    rights.set_readonly(true);
    std::fs::set_permissions(&locked, rights).unwrap();
    let first = keep_played(p, NOON, 0).unwrap().unwrap();
    for n in 0..3 {
        change(p, "restore", &first).unwrap();
        assert_eq!(state(&p.saves).as_deref(), Ok("first"), "time {n}");
    }
    change(p, "delete_copy", &first).unwrap();
    assert!(leftovers(p).is_empty() && !p.library.join(&first).exists(), "{:?}", leftovers(p));
}

/// Tries every change of the saves, which have to fail and leave all as it was.
fn nothing_changes(p: &Places, why: &str) {
    earlier(p, "copy-5-0", "old");
    let ids = || listed(p).into_iter().map(|c| c.id).collect::<Vec<_>>();
    let before = ids();
    for (what, id) in [("keep", "Mine"), ("delete_slot", GAMES[0]), ("start_over", ""), ("restore", "copy-5-0")] {
        assert!(change(p, what, id).is_err(), "{what} with {why}");
        assert!(leftovers(p).is_empty(), "{what} with {why}: {:?}", leftovers(p));
    }
    assert!(keep_played(p, NOON, 0).is_err() && keep_missed(p, NOON, 0).is_err(), "{why}");
    assert_ne!(list(p).failed, "", "{why}");
    assert!(backup_before_version(p, "v2.1.0", NOON).is_err(), "{why}");
    assert_eq!((ids(), leftovers(p)), (before, vec![]), "{why}");
}

/// Windows' own "there is not enough space": a file with nothing in it, larger than any disk of a player's.
#[test]
fn a_full_disk_costs_no_saved_game() {
    let h = home("full");
    let p = &h.0;
    let big = below(&p.saves, PLAYER).join("v1").join("big");
    std::fs::write(&big, "x").unwrap();
    let sparse = std::process::Command::new("fsutil").args(["sparse", "setflag"]).arg(&big).output().unwrap();
    let made = std::fs::OpenOptions::new().write(true).open(&big).and_then(|f| f.set_len(8 << 40));
    if !sparse.status.success() || made.is_err() {
        eprintln!("no file of that kind on this disk: not tried");
        return;
    }
    nothing_changes(p, "a full disk");
    assert!(list(p).failed.contains("112"), "{}", list(p).failed);
    assert_eq!(state(&p.saves).as_deref(), Ok("first"));
    std::fs::remove_file(&big).unwrap();
    keep_played(p, NOON, 0).unwrap().unwrap();
    assert_eq!(list(p).failed, "");
}

/// The note on a full disk may be a file with nothing in it: the page says it all the same.
#[test]
fn a_failure_is_said_when_there_was_no_room_for_its_reason() {
    let h = home("note");
    let p = &h.0;
    std::fs::create_dir_all(&p.library).unwrap();
    std::fs::write(p.library.join("last-copy-failed.txt"), "").unwrap();
    assert_ne!(list(p).failed, "");
}

/// The copying stops at each of the files in turn.
#[test]
fn a_file_that_cannot_be_read_costs_no_saved_game() {
    let h = home("unread");
    let p = &h.0;
    for (c, n) in [(GAMES[0], "0"), (GAMES[1], "2"), (GAMES[2], "manifest"), (PLAYER, "3")] {
        let file = below(&p.saves, c).join("v1").join(n);
        let open = std::fs::OpenOptions::new().read(true).share_mode(0).open(&file).unwrap();
        nothing_changes(p, &format!("{c} {n} held by another program"));
        drop(open);
        assert_eq!(state(&p.saves).as_deref(), Ok("first"));
    }
}

// ---- the session ----

#[test]
fn a_copy_that_fails_does_not_change_how_a_session_ends() {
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
    std::fs::write(cache.join(engine::MARKS), format!("{{\"{}\":1}}", engine::prepare_key(&start))).unwrap();
    let session = |code: u32| {
        std::fs::write(root.join("game.cmd"), format!("@echo off\r\nexit /b {code}\r\n")).unwrap();
        for _ in 0..400 {
            match engine::play(&crate::home::Home { root: h.1.clone() }, &crate::home::Config::default(), &crate::gpu::Pc::default(), &start, &|_| {}) {
                Err(e) if e == "busy" => std::thread::sleep(Duration::from_millis(50)),
                ended => return ended.map(|e| e.code),
            }
        }
        panic!("the start stayed busy");
    };
    assert_eq!(session(0), Ok(0));
    junction(&below(&p.saves, GAMES[0]).join("v9"), &h.1.join("elsewhere"));
    assert_eq!((session(0), session(7)), (Ok(0), Ok(7)));
    assert!(list(p).failed.contains("link"));
    // Names nobody gives, but a folder can have.
    std::fs::remove_dir(below(&p.saves, GAMES[0]).join("v9")).unwrap();
    for id in ["play-9223372036854775807-0", "play-18446744073709551615-0", "play--", "auto-9223372036854775807-0"] {
        earlier(p, id, "odd");
    }
    save_all(p, 2, "second");
    assert_eq!(keep_played(p, NOON, 7200).map(|id| id.is_some()), Ok(true));
    assert_eq!(session(0), Ok(0));
}
