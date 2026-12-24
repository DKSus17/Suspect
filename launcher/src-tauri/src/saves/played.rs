// SPDX-License-Identifier: GPL-3.0-or-later
//! The copy the launcher makes on its own after each session, so that the player can go back to the
//! game of another day. The saves are only read, and nothing here stops a start or undoes a session.
//!
//! A copy is made only when a saved game is new or has changed. The game writes its profile (`Player`)
//! again at every start, also when nothing is saved in it, and its settings when they are changed:
//! neither is a reason for a copy, but both are in it.

use super::*;
use std::collections::HashSet;

/// Copies kept of today, and earlier days with their newest one kept, and with the last one that has a saved game the
/// later ones of that day lack. The days are those with a copy: who comes back after two months still has the last ones.
const OF_TODAY: usize = 20;
const EARLIER_DAYS: usize = 30;
/// Together. Past it the oldest go, but never the newest few.
const MOST_BYTES: u64 = 500 << 20;
const NEWEST: usize = 5;
/// `name.txt`; the window says it in the player's language.
const NAME: &str = "After playing";
/// Beside the copies: why the last one could not be made.
const FAILED: &str = "last-copy-failed.txt";

/// After a session, however it ended. `offset`: of the local time, in seconds. The copy's id, or none
/// when there is no saved game, a copy with the same ones is there or the game is `in_use` (it can start
/// itself again as it ends): the saves are left alone then, and [`keep_missed`] copies them.
pub fn keep_played(p: &Places, now: u64, offset: i64, in_use: &dyn Fn() -> bool) -> Result<Option<String>, String> {
    noted(p, in_use, || make(p, now, offset, false))
}

/// The same before a start, for a session that ended while the launcher was closed: with the time the
/// player last saved in it. When nothing was saved since the last copy, what is new is of a change made
/// here (a game deleted, another copy chosen), and its time is now.
pub fn keep_missed(p: &Places, now: u64, offset: i64, in_use: &dyn Fn() -> bool) -> Result<Option<String>, String> {
    noted(p, in_use, || make(p, now, offset, true))
}

/// Why the last copy could not be made; empty when it could.
pub(super) fn failed(p: &Places) -> String {
    match std::fs::read_to_string(p.library.join(FAILED)) {
        // Windows' own words for a full disk: there was no room for the reason either.
        Ok(why) if why.trim().is_empty() => std::io::Error::from_raw_os_error(112).to_string(),
        why => why.unwrap_or_default(),
    }
}

fn noted(p: &Places, in_use: &dyn Fn() -> bool, work: impl FnMut() -> Result<Option<String>, String>) -> Result<Option<String>, String> {
    let done = match safe::hold(p) {
        Ok(_held) if in_use() => return Ok(None),
        Ok(_held) => safe::patiently(work),
        Err(why) if why == "busy" => Err("another window of the launcher had the saved games".into()),
        Err(why) => Err(why),
    };
    let note = p.library.join(FAILED);
    match &done {
        Ok(_) => drop(std::fs::remove_file(note)),
        Err(why) => {
            let _ = std::fs::create_dir_all(&p.library);
            let _ = std::fs::write(note, why);
        }
    }
    done
}

fn make(p: &Places, now: u64, offset: i64, missed: bool) -> Result<Option<String>, String> {
    let ours = files(&p.saves)?;
    // An emptied folder never becomes the newest copy.
    if ours.is_empty() {
        return Ok(None);
    }
    // Not those made before a change: they are few and go soon, and this state would go with them.
    let there = copies(p);
    if there.iter().filter(|c| c.kind != "safety").any(|c| same(&p.saves, &ours, &p.library.join(&c.id).join("saves"))) {
        return Ok(None);
    }
    let last = there.iter().filter(|c| c.kind == "played").map(|c| c.created).max().unwrap_or(0);
    let saved = games(&p.saves).iter().map(|c| measure(c).1).max().unwrap_or(0);
    let at = if missed && saved > last && saved <= now { saved } else { now };
    let id = store(p, PLAYED, at, NAME)?;
    prune(p, &id, now, offset);
    Ok(Some(id))
}

/// The containers of the saved games.
fn games(saves: &Path) -> Vec<PathBuf> {
    containers(saves).into_iter().filter(|c| slot_name(&name_of(c)).is_some()).collect()
}

/// The files of the saved games below `saves`, by their path from there, and their sizes. An error for a link
/// anywhere in it: the copy would lack what is behind it.
fn files(saves: &Path) -> Result<Vec<(PathBuf, u64)>, String> {
    let mut out = safe::tree(saves)?;
    out.retain(|(f, _)| game_of(f).is_some());
    Ok(out)
}

/// The saved game a file is of, by its path below `saves`: `<user>\<service>\<container>\...`.
fn game_of(file: &Path) -> Option<String> {
    let container = file.components().nth(2)?.as_os_str().to_string_lossy().into_owned();
    slot_name(&container).is_some().then_some(container)
}

/// `copy` holds these same saved games: the paths and sizes first, then every byte.
fn same(saves: &Path, ours: &[(PathBuf, u64)], copy: &Path) -> bool {
    files(copy).is_ok_and(|theirs| theirs == ours) && safe::equal(saves, copy, ours)
}

/// Takes away the copies after a session that are too many; the others are never touched.
fn prune(p: &Places, made: &str, now: u64, offset: i64) {
    // What the launcher was making when it was ended: nobody else is making one now (`safe::hold`).
    for left in subdirs(&p.library).iter().filter(|d| name_of(d).starts_with(PLAYED) && name_of(d).ends_with(".part")) {
        let _ = std::fs::remove_dir_all(left);
    }
    safe::sweep(&p.library);
    let games = |saves: &Path| files(saves).unwrap_or_default().iter().filter_map(|(f, _)| game_of(f)).collect();
    let all: Vec<Made> = copies(p).into_iter().filter(|c| c.kind == "played").map(|c| (p.library.join(&c.id), c)).map(|(dir, c)| (c.id, c.created, measure(&dir).0, games(&dir.join("saves")))).collect();
    for id in too_many(&all, made, now, offset) {
        let _ = safe::take_away(&p.library.join(id));
    }
}

/// A copy after a session: its id, when it was made, its bytes and its saved games.
type Made = (String, u64, u64, HashSet<String>);

/// Which of `all` go. `made`: the newest one's id, which stays whatever day it is of.
fn too_many<'a>(all: &'a [Made], made: &str, now: u64, offset: i64) -> Vec<&'a str> {
    let day = |t: u64| (t as i64 + offset).div_euclid(86_400);
    let today = day(now);
    let mut newest_first: Vec<_> = all.iter().collect();
    // Those of a day still to come go to the end and are not counted: the clock was ahead then, or is behind now, and
    // nobody can say which. There are never more of them than were kept by that clock.
    newest_first.sort_by(|a, b| (day(a.1) > today).cmp(&(day(b.1) > today)).then(b.1.cmp(&a.1)).then_with(|| b.0.cmp(&a.0)));
    let (mut last, mut of_day, mut earlier, mut seen) = (None, 0, 0, HashSet::new());
    let (mut kept, mut bytes, mut full) = (0, 0, false);
    let mut out = Vec::new();
    for (id, at, size, games) in newest_first {
        let of = day(*at);
        if last != Some(of) {
            (last, of_day) = (Some(of), 0);
            seen.clear();
            earlier += usize::from(of < today);
        }
        of_day += 1;
        let more = games.iter().any(|g| !seen.contains(g));
        let wanted = of > today || (of == today && of_day <= OF_TODAY) || (earlier <= EARLIER_DAYS && (of_day == 1 || more));
        full |= wanted && kept >= NEWEST && bytes + size > MOST_BYTES;
        if id == made || (wanted && !full) {
            kept += 1;
            bytes += size;
            seen.extend(games);
        } else {
            out.push(id.as_str());
        }
    }
    out
}

#[cfg(test)]
mod tests;
