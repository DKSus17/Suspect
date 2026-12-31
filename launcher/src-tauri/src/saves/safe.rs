// SPDX-License-Identifier: GPL-3.0-or-later
//! What keeps the saved games and their copies whole when something happens meanwhile: another window of the
//! launcher, the game still writing, a program that holds a file open, a PC that goes off, a clock that is wrong.

use super::*;
use std::time::{Duration, Instant};

/// Held while the saved games or their copies change: one window of the launcher at a time.
pub struct Held(#[allow(dead_code)] std::fs::File);

/// "busy" when another window has them for ten seconds.
pub fn hold(p: &Places) -> Result<Held, String> {
    hold_for(p, Duration::from_secs(10))
}

/// The same without waiting, for as long as a game of ours is open (`engine::play`): a launcher before 3.0.0 that
/// shares the folder does not know that game by its name, and finds the saved games busy by this.
pub fn hold_now(p: &Places) -> Option<Held> {
    hold_for(p, Duration::ZERO).ok()
}

pub(super) fn hold_for(p: &Places, most: Duration) -> Result<Held, String> {
    use std::os::windows::fs::OpenOptionsExt;
    let file = p.library.with_file_name("saves.lock");
    std::fs::create_dir_all(file.parent().ok_or("no folder")?).map_err(|e| e.to_string())?;
    let began = Instant::now();
    loop {
        // Windows lets it go by itself when this program ends, however it ends.
        match std::fs::OpenOptions::new().create(true).write(true).truncate(false).share_mode(0).open(&file) {
            Ok(f) => {
                bring_back(p);
                return Ok(Held(f));
            }
            Err(e) if e.raw_os_error() == Some(32) && began.elapsed() < most => std::thread::sleep(Duration::from_millis(20)),
            Err(e) if e.raw_os_error() == Some(32) => return Err("busy".into()),
            Err(e) => return Err(e.to_string()),
        }
    }
}

/// A PC that went off between the two names of `restore` left the saves set aside: without them the game would begin
/// from zero.
fn bring_back(p: &Places) {
    let there = |path: &Path| std::fs::symlink_metadata(path).is_ok();
    let before = p.saves.with_extension("before");
    if !there(&p.saves) && there(&before) {
        let _ = rename(&before, &p.saves);
    }
}

/// Tries again for half a second: what the game or an antivirus has open is free a moment later.
pub(super) fn patiently<T>(mut work: impl FnMut() -> Result<T, String>) -> Result<T, String> {
    for ms in [50, 150, 300] {
        if let Ok(done) = work() {
            return Ok(done);
        }
        std::thread::sleep(Duration::from_millis(ms));
    }
    work()
}

pub(super) fn rename(from: &Path, to: &Path) -> Result<(), String> {
    patiently(|| std::fs::rename(from, to).map_err(|e| e.to_string()))
}

/// `v12.new`: a save the game is writing, or one that was cut short, which it takes away by itself. No file in it is
/// ever opened, not even to ask what it is: while one is, however it is shared, Windows does not let the game give
/// the folder its name, and the save is lost.
pub(crate) fn unfinished(folder: &std::ffi::OsStr) -> bool {
    folder.to_string_lossy().ends_with(".new")
}

/// Every file below `dir` by its path from there, with its size, but not those of an [`unfinished`] save; none when
/// the folder is not there. A link is an error: where it leads is not looked into, so a copy would lack it without
/// a word.
pub(super) fn tree(dir: &Path) -> Result<Vec<(PathBuf, u64)>, String> {
    fn add(dir: &Path, root: &Path, out: &mut Vec<(PathBuf, u64)>) -> Result<(), String> {
        for e in std::fs::read_dir(dir).map_err(|e| e.to_string())? {
            let e = e.map_err(|e| e.to_string())?;
            let kind = e.file_type().map_err(|e| e.to_string())?;
            if kind.is_symlink() {
                return Err("saves_link".into());
            } else if kind.is_dir() {
                if !unfinished(&e.file_name()) {
                    add(&e.path(), root, out)?;
                }
            } else {
                let from = e.path().strip_prefix(root).map_err(|e| e.to_string())?.to_path_buf();
                out.push((from, e.metadata().map_err(|e| e.to_string())?.len()));
            }
        }
        Ok(())
    }
    let mut out = Vec::new();
    if dir.exists() {
        add(dir, dir, &mut out)?;
    }
    out.sort();
    Ok(out)
}

/// These files have the same bytes below both folders.
pub(super) fn equal(a: &Path, b: &Path, files: &[(PathBuf, u64)]) -> bool {
    files.iter().all(|(f, _)| matches!((std::fs::read(a.join(f)), std::fs::read(b.join(f))), (Ok(a), Ok(b)) if a == b))
}

/// Copies `from` to `to`, and then sees that the copy is what is there, file by file, and that nothing changed
/// meanwhile: the game never writes over a file, so the copy is of one moment. It is on the disk at the end, because
/// what it is the copy of may be taken away next.
pub(super) fn copy_whole(from: &Path, to: &Path) -> Result<(), String> {
    let files = tree(from)?;
    if to.exists() {
        std::fs::remove_dir_all(to).map_err(|e| e.to_string())?;
    }
    copy_tree(from, to)?;
    if tree(from)? != files || tree(to)? != files || !equal(from, to, &files) {
        return Err("saves_changing".into());
    }
    for (f, _) in &files {
        // One that is read-only cannot be asked for it: Windows writes it in its own time.
        if let Ok(f) = std::fs::OpenOptions::new().write(true).open(to.join(f)) {
            f.sync_all().map_err(|e| e.to_string())?;
        }
    }
    Ok(())
}

/// Removes a copy. It loses its name first: one that can only be removed in part must not look like a whole one.
pub(super) fn take_away(copy: &Path) -> Result<(), String> {
    let gone = copy.with_file_name(format!("{}.gone", name_of(copy)));
    let _ = std::fs::remove_dir_all(&gone);
    rename(copy, &gone)?;
    let _ = std::fs::remove_dir_all(&gone);
    Ok(())
}

/// What an earlier removal left of the copies below `root`.
pub(super) fn sweep(root: &Path) {
    for left in subdirs(root).iter().filter(|d| name_of(d).ends_with(".gone")) {
        let _ = std::fs::remove_dir_all(left);
    }
}

/// Which of the other copies go so that `most` are left with the one just made, which always stays. The oldest do,
/// and before them those dated after tomorrow: the clock was ahead then, or is behind now.
pub(super) fn too_old<T>(mut others: Vec<(T, u64)>, now: u64, most: usize) -> Vec<T> {
    others.sort_by_key(|(_, at)| (*at > now + 86_400, std::cmp::Reverse(*at)));
    others.into_iter().skip(most - 1).map(|(id, _)| id).collect()
}
