// SPDX-License-Identifier: GPL-3.0-or-later
//! The launcher steps aside for its checked new file (`update.rs`): Windows lets a running program be
//! renamed, so the swap is two renames. If the new one does not start, the old one comes back and
//! that version is not offered again on its own.

use std::path::{Path, PathBuf};

/// Where the program being replaced waits to be deleted.
pub fn old_of(program: &Path) -> PathBuf {
    program.with_extension("old")
}

/// Where the new program is put until it is checked: beside the old one, so that the swap is a rename.
pub fn new_of(program: &Path) -> PathBuf {
    program.with_extension("new")
}

/// Puts the checked `new` in the place of `program`; if it cannot, `program` is as it was.
pub fn swap(program: &Path, new: &Path) -> Result<(), String> {
    let old = old_of(program);
    let _ = std::fs::remove_file(&old);
    std::fs::rename(program, &old).map_err(|e| e.to_string())?;
    if let Err(e) = std::fs::rename(new, program) {
        std::fs::rename(&old, program).map_err(|back| format!("{e}; {back}"))?;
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
    let _ = std::fs::write(dir.join(STARTED), format!("{version} {}", std::process::id()));
}

fn started_by(dir: &Path, pid: u32) -> bool {
    std::fs::read_to_string(dir.join(STARTED)).is_ok_and(|s| s.split_whitespace().last() == Some(&pid.to_string()))
}

pub fn failed_version(dir: &Path) -> Option<String> {
    std::fs::read_to_string(dir.join(FAILED)).ok().map(|s| s.trim().to_string()).filter(|s| !s.is_empty())
}

/// Puts the program that stepped aside back in its place (the new one that did not start leaves).
pub fn revert(program: &Path) -> Result<(), String> {
    let old = old_of(program);
    if !old.is_file() {
        return Err("the previous program is not there".into());
    }
    let failed = program.with_extension("failed");
    let _ = std::fs::remove_file(&failed);
    std::fs::rename(program, &failed).map_err(|e| e.to_string())?;
    if let Err(e) = std::fs::rename(&old, program) {
        let _ = std::fs::rename(&failed, program);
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
    let _ = std::fs::remove_file(dir.join(STARTED));
    let failed = |why: String| -> String {
        let _ = std::fs::create_dir_all(dir);
        let _ = std::fs::write(dir.join(FAILED), version);
        match revert(program) {
            Ok(()) => format!("the new launcher {version} did not start ({why}); the previous one was put back"),
            Err(e) => format!("the new launcher {version} did not start ({why}) and the previous one could not be put back: {e}"),
        }
    };
    let mut child = spawn().map_err(|e| failed(e.to_string()))?;
    let end = std::time::Instant::now() + wait;
    loop {
        if started_by(dir, child.id()) {
            return Ok(());
        }
        match child.try_wait() {
            Ok(Some(status)) => return Err(failed(format!("it ended: {status}"))),
            Ok(None) if std::time::Instant::now() < end => std::thread::sleep(std::time::Duration::from_millis(100)),
            Ok(None) => {
                let _ = child.kill();
                let _ = child.wait();
                return Err(failed("no sign of life in time".into()));
            }
            Err(e) => return Err(failed(e.to_string())),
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
}
