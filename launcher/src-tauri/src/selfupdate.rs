// SPDX-License-Identifier: GPL-3.0-or-later
//! The launcher steps aside for its checked new file (`update.rs`): Windows lets a running program be
//! renamed, so the swap is two renames. If the new one does not start, the old one comes back and
//! that version is not offered again on its own.

use crate::update::{patiently, while_held, HELD_MOST};
use std::path::{Path, PathBuf};
use std::time::Instant;

/// Where the program being replaced waits to be deleted.
pub fn old_of(program: &Path) -> PathBuf {
    program.with_extension("old")
}

/// Where the new program is put until it is checked: beside the old one, so that the swap is a rename.
pub fn new_of(program: &Path) -> PathBuf {
    program.with_extension("new")
}

/// Whether nobody keeps `file` from being renamed: it is opened for that and let go.
fn movable(file: &Path) -> std::io::Result<()> {
    use std::os::windows::fs::OpenOptionsExt;
    const DELETE: u32 = 0x0001_0000;
    std::fs::OpenOptions::new().access_mode(DELETE).open(file).map(drop)
}

/// Puts the checked `new` in the place of `program`; if it cannot, `program` is as it was. A file that another program
/// holds is waited for, the new one before `program` leaves its place: there is a launcher there in the meantime.
pub fn swap(program: &Path, new: &Path) -> Result<(), String> {
    let old = old_of(program);
    let _ = std::fs::remove_file(&old);
    let end = Instant::now() + HELD_MOST;
    while_held(end, || movable(new)).map_err(|e| e.to_string())?;
    while_held(end, || std::fs::rename(program, &old)).map_err(|e| e.to_string())?;
    if let Err(e) = while_held(end, || std::fs::rename(new, program)) {
        patiently(|| std::fs::rename(&old, program)).map_err(|back| format!("{e}; {back}"))?;
        return Err(e.to_string());
    }
    Ok(())
}

/// Deletes the program the last update replaced (it may still be closing), in a thread of its own.
pub fn clean() {
    let Ok(program) = std::env::current_exe() else { return };
    let old = old_of(&program);
    if old.is_file() {
        std::thread::spawn(move || {
            for _ in 0..20 {
                if std::fs::remove_file(&old).is_ok() {
                    return;
                }
                std::thread::sleep(std::time::Duration::from_millis(500));
            }
        });
    }
}

/// Written by a launcher as soon as it runs: its version and process id. The program that replaced
/// itself waits for this file to know the new one starts.
pub const STARTED: &str = "launcher-started.txt";
/// The version that was installed and did not start: not tried again automatically.
pub const FAILED: &str = "launcher-update-failed.txt";

pub fn mark_started(dir: &Path, version: &str) {
    let _ = std::fs::create_dir_all(dir);
    let signal = format!("{version} {}", std::process::id());
    let _ = crate::home::write_atomic(&dir.join(STARTED), signal.as_bytes());
}

fn started_by(dir: &Path, pid: u32, version: &str) -> bool {
    std::fs::read_to_string(dir.join(STARTED)).is_ok_and(|s| s.trim() == format!("{version} {pid}"))
}

pub fn failed_version(dir: &Path) -> Option<String> {
    std::fs::read_to_string(dir.join(FAILED)).ok().map(|s| s.trim().to_string()).filter(|s| !s.is_empty())
}

/// Puts the program that stepped aside back in its place (the new one that did not start leaves). A new one that
/// is not there any more, taken by an antivirus as it started, is in nobody's way.
pub fn revert(program: &Path) -> Result<(), String> {
    let old = old_of(program);
    if !old.is_file() {
        return Err("the previous program is not there".into());
    }
    let failed = program.with_extension("failed");
    let _ = std::fs::remove_file(&failed);
    match patiently(|| std::fs::rename(program, &failed)) {
        Err(e) if e.kind() != std::io::ErrorKind::NotFound => return Err(e.to_string()),
        _ => {}
    }
    if let Err(e) = patiently(|| std::fs::rename(&old, program)) {
        let _ = patiently(|| std::fs::rename(&failed, program));
        return Err(e.to_string());
    }
    let _ = std::fs::remove_file(&failed);
    Ok(())
}

/// Starts the new program with `spawn` and waits up to `wait` for it to say it runs ([`mark_started`]).
/// If it exits first, or says nothing in time, it is stopped, the previous program is put back and the
/// version is noted as failed: the error says so, and the caller (still the previous program) goes on.
pub fn start_and_watch(
    program: &Path,
    dir: &Path,
    version: &str,
    wait: std::time::Duration,
    spawn: impl FnOnce() -> std::io::Result<std::process::Child>,
) -> Result<(), String> {
    match watch_ready(dir, version, wait, spawn) {
        Ok(()) => {
            let _ = std::fs::remove_file(dir.join(FAILED));
            Ok(())
        }
        Err(why) => {
            let _ = std::fs::create_dir_all(dir);
            let _ = crate::home::write_atomic(&dir.join(FAILED), version.as_bytes());
            match revert(program) {
                Ok(()) => Err(format!("The new launcher {version} did not start ({why}). The previous version was restored.")),
                Err(e) => Err(format!("The new launcher {version} did not start ({why}). Restore failed ({e}).")),
            }
        }
    }
}

// Wait for the new window's ready signal, not merely a successful spawn.
// Engine-only updates restart this executable and roll back the selection
// instead of renaming the launcher.
pub fn watch_ready(
    dir: &Path,
    version: &str,
    wait: std::time::Duration,
    spawn: impl FnOnce() -> std::io::Result<std::process::Child>,
) -> Result<(), String> {
    match std::fs::remove_file(dir.join(STARTED)) {
        Err(e) if e.kind() != std::io::ErrorKind::NotFound => return Err(e.to_string()),
        _ => {}
    }
    let mut child = spawn().map_err(|e| e.to_string())?;
    let end = std::time::Instant::now() + wait;
    loop {
        if started_by(dir, child.id(), version) { return Ok(()); }
        match child.try_wait() {
            Ok(Some(status)) => {
                if started_by(dir, child.id(), version) { return Ok(()); }
                return Err(format!("launcher exited before ready ({status})"));
            }
            Ok(None) if std::time::Instant::now() < end => std::thread::sleep(std::time::Duration::from_millis(100)),
            status => {
                // Only the child we started can be stopped here.
                if child.kill().is_ok() { let _ = child.wait(); }
                return Err(status.err().map(|e| e.to_string()).unwrap_or_else(|| "launcher_ready_timeout".into()));
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn should_swap_the_program_or_leave_it() {
        let dir = std::env::temp_dir().join(format!("victory-suspect-swap-{}", std::process::id()));
        std::fs::create_dir_all(&dir).unwrap();
        let program = dir.join("launcher.exe");
        std::fs::write(&program, "one").unwrap();
        assert!(swap(&program, &new_of(&program)).is_err());
        assert_eq!(std::fs::read_to_string(&program).unwrap(), "one");
        std::fs::write(new_of(&program), "two").unwrap();
        swap(&program, &new_of(&program)).unwrap();
        assert_eq!(std::fs::read_to_string(&program).unwrap(), "two");
        assert_eq!(std::fs::read_to_string(old_of(&program)).unwrap(), "one");
        std::fs::remove_dir_all(&dir).unwrap();
    }

    #[test]
    fn a_swap_and_its_way_back_wait_for_a_held_file() {
        use std::os::windows::fs::OpenOptionsExt;
        use std::time::Duration;
        let scratch = crate::home::scratch::Scratch::new("component-held");
        let program = scratch.0.root.join("launcher.exe");
        let new = new_of(&program);
        let hold = |file: &Path, ms: u64| {
            let held = std::fs::OpenOptions::new().read(true).share_mode(1).open(file).unwrap();
            std::thread::spawn(move || {
                std::thread::sleep(Duration::from_millis(ms));
                drop(held);
            })
        };
        std::fs::write(&program, b"before").unwrap();
        std::fs::write(&new, b"after").unwrap();
        let other = hold(&new, 1200);
        std::thread::scope(|s| {
            let swapped = s.spawn(|| swap(&program, &new));
            std::thread::sleep(Duration::from_millis(400));
            assert_eq!(std::fs::read(&program).unwrap(), b"before", "in its place while the new one is held");
            assert!(!old_of(&program).exists());
            swapped.join().unwrap().unwrap();
        });
        other.join().unwrap();
        assert_eq!((std::fs::read(&program).unwrap(), std::fs::read(old_of(&program)).unwrap()), (b"after".to_vec(), b"before".to_vec()));
        for held in [program.clone(), old_of(&program)] {
            let other = hold(&held, 600);
            revert(&program).unwrap();
            other.join().unwrap();
            assert_eq!(std::fs::read(&program).unwrap(), b"before");
            std::fs::write(&new, b"after").unwrap();
            swap(&program, &new).unwrap();
        }
        // Held for as long as it is waited for: the program that works is where it was, and the new one is not lost here.
        revert(&program).unwrap();
        std::fs::write(&new, b"after").unwrap();
        let held = std::fs::OpenOptions::new().read(true).share_mode(1).open(&new).unwrap();
        assert!(swap(&program, &new).is_err());
        drop(held);
        assert_eq!((std::fs::read(&program).unwrap(), std::fs::read(&new).unwrap()), (b"before".to_vec(), b"after".to_vec()));
        assert!(!old_of(&program).exists());
    }

    #[test]
    fn component_fixture_child() {
        let Some(dir) = std::env::var_os("SUSPECT_TEST_WATCH_CHILD") else { return };
        mark_started(Path::new(&dir), "1.2.0-test");
    }

    #[test]
    fn restart_requires_a_ready_signal_from_the_expected_child_and_version() {
        use std::{process::Command, time::Duration};
        let scratch = crate::home::scratch::Scratch::new("component-watch");
        let dir = scratch.0.launcher();
        let launch = || {
            Command::new(std::env::current_exe()?)
                .args(["--exact", "selfupdate::tests::component_fixture_child"])
                .env("SUSPECT_TEST_WATCH_CHILD", &dir)
                .stdout(std::process::Stdio::null())
                .spawn()
        };
        let wait = Duration::from_secs(8);
        mark_started(&dir, "1.2.0-test");
        assert!(!started_by(&dir, std::process::id().wrapping_add(1), "1.2.0-test"));
        assert!(!started_by(&dir, std::process::id(), "other"));
        watch_ready(&dir, "1.2.0-test", wait, &launch).unwrap();
        assert!(watch_ready(&dir, "1.2.1", wait, &launch).is_err());
    }

    #[test]
    fn launcher_swap_and_restart_restore_on_failed_spawn() {
        let scratch = crate::home::scratch::Scratch::new("component-revert");
        let program = scratch.0.root.join("launcher.exe");
        let new = new_of(&program);
        std::fs::write(&program, b"before").unwrap();
        std::fs::write(&new, b"after").unwrap();
        swap(&program, &new).unwrap();
        let dir = scratch.0.launcher();
        let result = start_and_watch(&program, &dir, "1.2.1", std::time::Duration::from_secs(2),
            || Err(std::io::Error::other("simulated failure")));
        assert!(result.is_err());
        assert_eq!(std::fs::read(&program).unwrap(), b"before");
        assert_eq!(failed_version(&dir).as_deref(), Some("1.2.1"));
    }

    /// An antivirus that takes the new program as it starts leaves nothing to move away: the one before still
    /// comes back, so that the shortcuts and `--play` find a launcher.
    #[test]
    fn the_previous_launcher_comes_back_when_the_new_one_is_gone() {
        let scratch = crate::home::scratch::Scratch::new("component-revert-gone");
        let program = scratch.0.root.join("launcher.exe");
        std::fs::write(&program, b"before").unwrap();
        std::fs::write(new_of(&program), b"after").unwrap();
        swap(&program, &new_of(&program)).unwrap();
        let dir = scratch.0.launcher();
        let result = start_and_watch(&program, &dir, "1.2.1", std::time::Duration::from_secs(2), || {
            std::fs::remove_file(&program)?;
            Err(std::io::Error::from_raw_os_error(225))
        });
        assert!(result.as_ref().is_err_and(|e| e.ends_with("The previous version was restored.")), "{result:?}");
        assert_eq!(std::fs::read(&program).unwrap(), b"before");
        assert!(!old_of(&program).exists() && !program.with_extension("failed").exists());
        assert_eq!(failed_version(&dir).as_deref(), Some("1.2.1"));
        // With neither of the two there is nothing to put back, and it is said.
        std::fs::remove_file(&program).unwrap();
        assert_eq!(revert(&program), Err("the previous program is not there".into()));
    }
}
