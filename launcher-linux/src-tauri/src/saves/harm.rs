// SPDX-License-Identifier: GPL-3.0-or-later
//! What may go wrong around the player's saved games: each test tries to make the launcher lose one.

use super::*;

const GAMES: [&str; 3] = ["SARC0000~00000000000000a0", "SARC0001~00000000000000a1", "SARC0015~f3ad35e1a05a7da0"];
const PLAYER: &str = "Player~333dc56ddffd8ea0";
const DAY: u64 = 86_400;
const NOON: u64 = 20_000 * DAY + DAY / 2;
/// A clock that was far ahead: the year 2096.
const AHEAD: u64 = 4_000_000_000;

struct Home(Places, PathBuf);
impl Drop for Home {
    fn drop(&mut self) {
        let _ = std::fs::remove_dir_all(&self.1);
    }
}

fn save_all(saves: &Path, text: &str) {
    for c in GAMES.iter().chain([&PLAYER]) {
        let dir = below(saves, c).join("v1");
        std::fs::create_dir_all(&dir).unwrap();
        std::fs::write(dir.join("0"), text).unwrap();
    }
}

fn home(name: &str) -> Home {
    let root = std::env::temp_dir().join(format!("victory-suspect-harm-{}-{name}", std::process::id()));
    let _ = std::fs::remove_dir_all(&root);
    let h = Home(places(&root), root);
    save_all(&h.0.saves, "first");
    h
}

fn below(saves: &Path, container: &str) -> PathBuf {
    saves.join("0009").join("svc").join(container)
}

fn loads(saves: &Path, container: &str) -> Option<String> {
    std::fs::read_to_string(below(saves, container).join("v1").join("0")).ok()
}

/// The one state every saved game of `saves` is in.
fn state(saves: &Path) -> Option<String> {
    let first = loads(saves, GAMES[0])?;
    GAMES.iter().all(|g| loads(saves, g).as_ref() == Some(&first)).then_some(first)
}

fn listed(p: &Places) -> Vec<Copy> {
    list(p).copies
}

fn holds(p: &Places, container: &str, text: &str) -> bool {
    listed(p).iter().any(|c| loads(&p.library.join(&c.id).join("saves"), container).as_deref() == Some(text))
}

/// A copy that is there already, with this time in its name.
fn earlier(p: &Places, id: &str, text: &str) {
    save_all(&p.library.join(id).join("saves"), text);
    std::fs::write(p.library.join(id).join("name.txt"), "Earlier").unwrap();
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
    delete_slot(p, GAMES[0]).unwrap();
    assert_eq!(loads(&p.saves, GAMES[0]), None);
    assert!(holds(p, GAMES[0], "first"), "the game taken away is in no copy");
    delete_slot(p, GAMES[1]).unwrap();
    start_over(p).unwrap();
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
    restore(p, &format!("auto-{AHEAD}-0")).unwrap();
    assert_eq!(state(&p.saves).as_deref(), Some("old"));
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
    assert_eq!(state(&made.join("saves")).as_deref(), Some("first"));
    assert_eq!(subdirs(&version_backups_dir(p)).len(), VERSION_BACKUPS_KEPT);
}

/// With the clock right again, the copies of before the wrong one are not the ones that go.
#[test]
fn those_dated_ahead_go_before_those_with_a_date_of_the_past() {
    let h = home("ahead-order");
    let p = &h.0;
    let now = seconds(std::time::SystemTime::now());
    earlier(p, &format!("auto-{}-0", now - 40 * DAY), "of last month");
    for n in 0..AUTOMATIC_KEPT - 1 {
        earlier(p, &format!("auto-{AHEAD}-{n}"), "old");
    }
    for text in ["second", "third"] {
        save_all(&p.saves, text);
        start_over(p).unwrap();
    }
    assert!(["of last month", "second", "third"].iter().all(|text| holds(p, GAMES[0], text)));
    assert_eq!(listed(p).len(), AUTOMATIC_KEPT);
    // The clock of a PC that came from another time zone is no wrong clock: the oldest goes, as always.
    for c in listed(p) {
        delete_copy(p, &c.id).unwrap();
    }
    earlier(p, &format!("auto-{}-0", now + DAY / 2), "of this evening");
    for n in 1..AUTOMATIC_KEPT as u64 {
        earlier(p, &format!("auto-{}-0", now - n * DAY), &format!("{n} days ago"));
    }
    save_all(&p.saves, "now");
    start_over(p).unwrap();
    assert!(holds(p, GAMES[0], "of this evening") && holds(p, GAMES[0], "now") && !holds(p, GAMES[0], "9 days ago"));
}

/// Names nobody gives, but a folder can have; and the eleventh copy of one second is newer than the tenth.
#[test]
fn a_copy_with_an_odd_number_in_its_name_is_listed_with_a_date() {
    let h = home("odd");
    let p = &h.0;
    for id in ["auto-9223372036854775807-0", "auto-18446744073709551615-0", "auto--"] {
        earlier(p, id, "odd");
    }
    assert_eq!(listed(p).iter().map(|c| c.created).max(), Some(253_402_300_799), "the last second of the year 9999");
    delete_slot(p, GAMES[0]).unwrap();
    assert!(holds(p, GAMES[0], "first"));
    for n in [9, 10] {
        earlier(p, &format!("copy-{NOON}-{n}"), "own");
    }
    let of_noon: Vec<String> = listed(p).into_iter().filter(|c| c.created == NOON).map(|c| c.id).collect();
    assert_eq!(of_noon, [format!("copy-{NOON}-10"), format!("copy-{NOON}-9")]);
}

// ---- a change cut short, and the other engine ----

#[test]
fn saves_left_aside_by_a_change_cut_short_go_back_before_the_game_starts() {
    let h = home("cut");
    let p = &h.0;
    std::fs::rename(&p.saves, p.saves.with_extension("before")).unwrap();
    backup_before_version(p, "v3.3.0", NOON).unwrap().unwrap();
    assert_eq!(state(&p.saves).as_deref(), Some("first"));
    // Those of a change that ended are not touched by what an earlier one left.
    save_all(&p.saves.with_extension("before"), "old");
    put_back(p).unwrap();
    assert_eq!(state(&p.saves).as_deref(), Some("first"));
}

#[test]
fn what_is_brought_keeps_its_date() {
    let (h, from) = (home("date"), home("date-from"));
    let file = |p: &Places| below(&p.saves, GAMES[0]).join("v1").join("0");
    let then = std::time::UNIX_EPOCH + std::time::Duration::from_secs(NOON);
    std::fs::OpenOptions::new().write(true).open(file(&from.0)).unwrap().set_modified(then).unwrap();
    bring(&h.0, &from.0).unwrap();
    assert_eq!(std::fs::metadata(file(&h.0)).unwrap().modified().unwrap(), then);
}

#[test]
fn one_window_at_a_time_has_the_saves() {
    let h = home("hold");
    let ours = crate::home::Home { root: h.1.clone() };
    std::fs::create_dir_all(ours.launcher()).unwrap();
    let first = hold(&ours).unwrap();
    assert!(first.is_some() && hold(&ours).is_err());
    drop(first);
    assert!(hold(&ours).unwrap().is_some());
}

/// A copy cut short while it was deleted is not played: the game would start with nothing.
#[test]
fn an_empty_copy_is_not_played() {
    let h = home("empty-copy");
    std::fs::create_dir_all(h.0.library.join("copy-1-0").join("saves").join("0009")).unwrap();
    assert_eq!(restore(&h.0, "copy-1-0").unwrap_err(), "saves_gone");
    assert_eq!(state(&h.0.saves).as_deref(), Some("first"));
}

#[cfg(unix)]
#[test]
fn saves_behind_a_link_are_not_taken_for_none() {
    let (h, from) = (home("link"), home("link-from"));
    let user = h.0.saves.join("0009");
    let away = h.1.join("away");
    std::fs::rename(&user, &away).unwrap();
    std::os::unix::fs::symlink(&away, &user).unwrap();
    assert!(bring(&h.0, &from.0).is_err());
    assert!(user.join("svc").join(GAMES[0]).exists() && !h.0.saves.with_extension("next").exists());
}
