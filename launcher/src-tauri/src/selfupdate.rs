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

/// The same word in the `launcher` folder of each other place a launcher may wait for it (`home::elsewhere`): one
/// before 3.0.0 that replaced itself with this one waits where the data folder had its earlier name, wherever this
/// one found the data. `std::fs::write` makes no folder: a place that is not there gets nothing.
pub fn mark_elsewhere(dirs: &[PathBuf], version: &str) {
    let signal = format!("{version} {}", std::process::id());
    for dir in dirs {
        let _ = std::fs::write(dir.join(STARTED), &signal);
    }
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
        return Err("launcher_gone".into());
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
/// version is noted as failed: the error says so, with why (and, in a line of its own, why the previous one could not
/// be put back), and the caller (still the previous program) goes on.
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
                Ok(()) => Err(format!("launcher_back:{why}")),
                Err(e) => Err(format!("launcher_lost:{why}\n{e}")),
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
                return Err(format!("launcher_ended:{}", status.code().unwrap_or(-1)));
            }
            Ok(None) if std::time::Instant::now() < end => std::thread::sleep(std::time::Duration::from_millis(100)),
            status => {
                // Only the child we started can be stopped here.
                if child.kill().is_ok() { let _ = child.wait(); }
                return Err(status.err().map(|e| e.to_string()).unwrap_or_else(|| "launcher_slow".into()));
            }
        }
    }
}

// ---- the launcher under its other name ----

/// The version a program says it is in its version resource (`2.4.0`), as every launcher of ours has it.
pub fn version_of(exe: &Path) -> Option<String> {
    use windows::core::{w, HSTRING};
    use windows::Win32::Storage::FileSystem::{GetFileVersionInfoSizeW, GetFileVersionInfoW, VerQueryValueW, VS_FIXEDFILEINFO};
    let name = HSTRING::from(exe.as_os_str());
    // SAFETY: the buffer is as long as Windows asked for and lives through the calls; what it points into is read
    // while the buffer is there, and only when it is as long as the structure.
    unsafe {
        let size = GetFileVersionInfoSizeW(&name, None);
        let mut data = vec![0u8; size as usize];
        if size == 0 || GetFileVersionInfoW(&name, None, size, data.as_mut_ptr().cast()).is_err() {
            return None;
        }
        let (mut info, mut len) = (std::ptr::null_mut(), 0u32);
        if !VerQueryValueW(data.as_ptr().cast(), w!("\\"), &mut info, &mut len).as_bool() || info.is_null() || (len as usize) < std::mem::size_of::<VS_FIXEDFILEINFO>() {
            return None;
        }
        let info = std::ptr::read_unaligned(info as *const VS_FIXEDFILEINFO);
        Some(format!("{}.{}.{}", info.dwFileVersionMS >> 16, info.dwFileVersionMS & 0xFFFF, info.dwFileVersionLS >> 16))
    }
}

/// The launcher under the other name beside this one, when it is an earlier version: the player's shortcuts and
/// Steam may still open that one. Its file and its version. `version_of` reads a file's ([`version_of`]).
pub fn twin(program: &Path, own_version: &str, version_of: &dyn Fn(&Path) -> Option<String>) -> Option<(PathBuf, String)> {
    let own = program.file_name()?.to_string_lossy().to_lowercase();
    crate::home::LAUNCHER_NAMES.iter().filter(|name| name.to_lowercase() != own).map(|name| program.with_file_name(name)).filter(|file| file.is_file()).find_map(|file| {
        let version = version_of(&file)?;
        (crate::engine::version_key(&version) < crate::engine::version_key(own_version)).then_some((file, version))
    })
}

/// Puts this program in the place of the earlier launcher beside it, as an update of that one would: a copy beside
/// it, checked whole, and the two renames of [`swap`]. The one that was there stays beside it as `.old`. Only when
/// the player asks, and never under a launcher that is open.
pub fn replace_twin(own: &Path, twin: &Path, other_launcher: bool) -> Result<(), String> {
    if other_launcher {
        return Err("other_launcher".into());
    }
    let new = new_of(twin);
    let _ = std::fs::remove_file(&new);
    let staged = (|| {
        let copied = std::fs::copy(own, &new).map_err(|e| e.to_string())?;
        if copied != std::fs::metadata(own).map_err(|e| e.to_string())?.len() || crate::update::sha256_file(&new)? != crate::update::sha256_file(own)? {
            return Err("download_wrong".to_string());
        }
        swap(twin, &new)
    })();
    if staged.is_err() {
        let _ = std::fs::remove_file(&new);
    }
    staged
}

/// Whether the window offers [`rename_self`]: the file still has its name of before 3.0.0 (a launcher that updates
/// itself keeps it), and none beside it has the new one.
pub fn renamable(program: &Path) -> bool {
    let [new, before] = crate::home::LAUNCHER_NAMES;
    program.file_name().is_some_and(|name| name.eq_ignore_ascii_case(before)) && std::fs::symlink_metadata(program.with_file_name(new)).is_err()
}

/// Gives this program's file the name a new install has (`Suspect-Launcher.exe`), where it is: Windows lets a running
/// program be renamed. Our shortcuts on `desktop` follow it, and it is started under the new name (`spawn`) and waited
/// for as after an update; if that one does not start, the name and the shortcuts are as they were. The new file.
pub fn rename_self(from: &Path, desktop: Option<&Path>, dir: &Path, version: &str, other_launcher: bool, spawn: impl FnOnce(&Path) -> std::io::Result<std::process::Child>) -> Result<PathBuf, String> {
    let to = from.with_file_name(crate::home::LAUNCHER_NAMES[0]);
    if from.file_name().is_some_and(|name| name.eq_ignore_ascii_case(crate::home::LAUNCHER_NAMES[0])) {
        return Err("launcher_named".into());
    }
    if std::fs::symlink_metadata(&to).is_ok() {
        return Err("launcher_there".into());
    }
    if other_launcher {
        return Err("other_launcher".into());
    }
    patiently(|| std::fs::rename(from, &to)).map_err(|e| e.to_string())?;
    let follow = |from: &Path, to: &Path| desktop.map_or(0, |desktop| crate::shortcut::retarget(desktop, from, to));
    follow(from, &to);
    if let Err(why) = watch_ready(dir, version, std::time::Duration::from_secs(30), || spawn(&to)) {
        follow(&to, from);
        return Err(match patiently(|| std::fs::rename(&to, from)) {
            Ok(()) => format!("launcher_name_kept:{why}"),
            Err(back) => format!("launcher_name_lost:{why}\n{back}"),
        });
    }
    Ok(to)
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
        // As `ready` does it: where this launcher found the data, and wherever else one may wait for the word.
        if let Some(local) = std::env::var_os("SUSPECT_TEST_WATCH_LOCAL").map(PathBuf::from) {
            let used = local.join(crate::home::FOLDER);
            mark_started(&used.join("launcher"), "3.0.0-test");
            mark_elsewhere(&crate::home::elsewhere_of(&used, Some(&local), &[]), "3.0.0-test");
        }
        let Some(dir) = std::env::var_os("SUSPECT_TEST_WATCH_CHILD") else { return };
        mark_started(Path::new(&dir), "1.2.0-test");
    }

    /// A launcher before 3.0.0 replaces its own file with this one, starts it and waits for its word in the folder
    /// of then (`VIctorySuspect\launcher`), while this one found the data under the new name: the word reaches both.
    #[test]
    fn the_launcher_before_hears_that_this_one_started_wherever_the_data_is() {
        use std::{process::Command, time::Duration};
        let scratch = crate::home::scratch::Scratch::new("twin-watch");
        let local = scratch.0.root.join("Local");
        let (old, new) = (local.join(crate::home::FOLDER_BEFORE).join("launcher"), local.join(crate::home::FOLDER).join("launcher"));
        std::fs::create_dir_all(&old).unwrap();
        // Its own file, under the name it keeps, swapped as its update does.
        let program = scratch.0.root.join(crate::home::LAUNCHER_NAMES[1]);
        std::fs::write(&program, b"2.4.0").unwrap();
        std::fs::write(new_of(&program), b"3.0.0").unwrap();
        swap(&program, &new_of(&program)).unwrap();
        let launch = || {
            Command::new(std::env::current_exe()?)
                .args(["--exact", "selfupdate::tests::component_fixture_child"])
                .env("SUSPECT_TEST_WATCH_LOCAL", &local)
                .env_remove("SUSPECT_TEST_WATCH_CHILD")
                .stdout(std::process::Stdio::null())
                .spawn()
        };
        start_and_watch(&program, &old, "3.0.0-test", Duration::from_secs(8), &launch).unwrap();
        assert_eq!(std::fs::read(&program).unwrap(), b"3.0.0", "the update stays");
        assert!(failed_version(&old).is_none());
        let word = |dir: &Path| std::fs::read_to_string(dir.join(STARTED)).unwrap();
        assert_eq!(word(&old), word(&new));
        // Without it, as a launcher of 2.4.0 finds it: no word in its folder, and the update is undone and not tried again.
        let silent = || {
            Command::new(std::env::current_exe()?)
                .args(["--exact", "selfupdate::tests::component_fixture_child"])
                .env("SUSPECT_TEST_WATCH_CHILD", &new)
                .stdout(std::process::Stdio::null())
                .spawn()
        };
        assert!(start_and_watch(&program, &old, "1.2.0-test", Duration::from_secs(3), &silent).is_err());
        assert_eq!((std::fs::read(&program).unwrap(), failed_version(&old).as_deref()), (b"2.4.0".to_vec(), Some("1.2.0-test")));
        // With no folder of the earlier name there is nowhere else to say it, and none is made.
        std::fs::remove_dir_all(local.join(crate::home::FOLDER_BEFORE)).unwrap();
        assert!(launch().unwrap().wait().unwrap().success());
        assert!(!local.join(crate::home::FOLDER_BEFORE).exists() && new.join(STARTED).is_file());
    }

    #[test]
    fn an_earlier_launcher_beside_this_one_is_offered_and_replaced_only_when_asked() {
        let scratch = crate::home::scratch::Scratch::new("twin");
        let dir = scratch.0.root.join("Games");
        std::fs::create_dir_all(&dir).unwrap();
        let (own, other) = (dir.join(crate::home::LAUNCHER_NAMES[0]), dir.join(crate::home::LAUNCHER_NAMES[1]));
        std::fs::write(&own, b"MZ this launcher").unwrap();
        let says = |version: &'static str| move |_: &Path| Some(version.to_string());
        assert_eq!(twin(&own, "3.0.0", &says("2.4.0")), None, "nothing beside it");
        std::fs::write(&other, b"MZ the one before").unwrap();
        assert_eq!(twin(&own, "3.0.0", &says("2.4.0")), Some((other.clone(), "2.4.0".to_string())));
        assert_eq!(twin(&PathBuf::from(own.to_string_lossy().to_uppercase()), "3.0.0", &says("2.4.0")).map(|t| t.1).as_deref(), Some("2.4.0"));
        // The same version or a later one is not this one's to replace, nor a file that says none.
        for not_older in ["3.0.0", "3.0.1", "10.0.0"] {
            assert_eq!(twin(&own, "3.0.0", &says(not_older)), None, "{not_older}");
        }
        assert_eq!(twin(&own, "3.0.0", &|_| None), None);
        // From the other name the same, and a file the player renamed has both names to look at.
        assert_eq!(twin(&other, "3.0.0", &says("2.4.0")).map(|t| t.0), Some(own.clone()));
        let renamed = dir.join("Play.exe");
        std::fs::write(&renamed, b"MZ").unwrap();
        assert_eq!(twin(&renamed, "3.0.0", &says("2.4.0")).map(|t| t.0), Some(own.clone()));
        // Windows' own programs say their version; a file that is no program says none.
        let ping = Path::new(&std::env::var("SystemRoot").unwrap()).join("System32").join("ping.exe");
        let version = version_of(&ping).expect("a program of Windows says its version");
        assert!(version.split('.').count() == 3 && version.split('.').all(|n| n.parse::<u32>().is_ok()), "{version}");
        assert_eq!((version_of(&own), version_of(&dir.join("missing.exe"))), (None, None));

        // Refused under an open launcher; then the file beside is this program, byte for byte.
        assert_eq!(replace_twin(&own, &other, true), Err("other_launcher".into()));
        assert_eq!(std::fs::read(&other).unwrap(), b"MZ the one before");
        replace_twin(&own, &other, false).unwrap();
        assert_eq!(crate::update::sha256_file(&other).unwrap(), crate::update::sha256_file(&own).unwrap());
        assert_eq!(std::fs::read(old_of(&other)).unwrap(), b"MZ the one before", "the one that was there is kept beside it");
        assert!(!new_of(&other).exists() && std::fs::read(&own).unwrap() == b"MZ this launcher");
        // One that cannot be moved away stays what it was, and nothing is left beside it.
        std::fs::write(&other, b"MZ the one before").unwrap();
        std::fs::remove_file(&own).unwrap();
        assert!(replace_twin(&own, &other, false).is_err());
        assert!(std::fs::read(&other).unwrap() == b"MZ the one before" && !new_of(&other).exists());
    }

    #[test]
    fn the_launcher_takes_its_new_name_with_its_shortcuts_or_stays_as_it_was() {
        use crate::shortcut::{look, make};
        use std::process::Command;
        let scratch = crate::home::scratch::Scratch::new("rename-self");
        let (games, desktop, dir) = (scratch.0.root.join("Games"), scratch.0.root.join("Desktop"), scratch.0.launcher());
        for folder in [&games, &desktop] {
            std::fs::create_dir_all(folder).unwrap();
        }
        let (from, to, other) = (games.join(crate::home::LAUNCHER_NAMES[1]), games.join(crate::home::LAUNCHER_NAMES[0]), games.join("other.exe"));
        std::fs::write(&from, b"MZ launcher").unwrap();
        std::fs::write(&other, b"MZ other").unwrap();
        // Its own shortcut, and one of the player's to another program.
        assert_eq!((make(&desktop, &from).unwrap().1.as_str(), make(&desktop, &other).unwrap().1.as_str()), ("Suspect", "Suspect Launcher"));
        let as_it_was = || from.is_file() && !to.exists() && look(&desktop, &from).as_deref() == Some("Suspect") && look(&desktop, &other).as_deref() == Some("Suspect Launcher");
        // Refused under another open launcher, before anything is touched.
        assert_eq!(rename_self(&from, Some(&desktop), &dir, "1.2.0-test", true, |_| unreachable!()), Err("other_launcher".into()));
        assert!(as_it_was());
        // It does not start under the new name: the name and the shortcut come back.
        let tried = std::cell::Cell::new(false);
        let failed = rename_self(&from, Some(&desktop), &dir, "1.2.0-test", false, |program| {
            tried.set(program == to && program.is_file() && look(&desktop, &to).is_some());
            Err(std::io::Error::other("simulated failure"))
        });
        assert!(failed == Err("launcher_name_kept:simulated failure".into()) && tried.get() && as_it_was(), "{failed:?}");
        // It starts: the file has the new name, its shortcut starts it there, and the other is as it was.
        let launch = |program: &Path| {
            assert_eq!(program, to);
            Command::new(std::env::current_exe()?)
                .args(["--exact", "selfupdate::tests::component_fixture_child"])
                .env("SUSPECT_TEST_WATCH_CHILD", &dir)
                .stdout(std::process::Stdio::null())
                .spawn()
        };
        assert_eq!(rename_self(&from, Some(&desktop), &dir, "1.2.0-test", false, launch), Ok(to.clone()));
        assert!(!from.exists() && std::fs::read(&to).unwrap() == b"MZ launcher");
        assert_eq!((look(&desktop, &to).as_deref(), look(&desktop, &from), look(&desktop, &other).as_deref()), (Some("Suspect"), None, Some("Suspect Launcher")));
        // With that name there is nothing to do, and a file that has it is never written over.
        assert_eq!(rename_self(&to, None, &dir, "1.2.0-test", false, |_| unreachable!()), Err("launcher_named".into()));
        std::fs::write(&from, b"MZ another").unwrap();
        assert_eq!(rename_self(&from, None, &dir, "1.2.0-test", false, |_| unreachable!()), Err("launcher_there".into()));
        assert_eq!((std::fs::read(&from).unwrap(), std::fs::read(&to).unwrap()), (b"MZ another".to_vec(), b"MZ launcher".to_vec()));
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
        assert_eq!(watch_ready(&dir, "1.2.1", wait, &launch), Err("launcher_ended:0".into()));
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
        assert!(result.as_ref().is_err_and(|e| e.starts_with("launcher_back:")), "{result:?}");
        assert_eq!(std::fs::read(&program).unwrap(), b"before");
        assert!(!old_of(&program).exists() && !program.with_extension("failed").exists());
        assert_eq!(failed_version(&dir).as_deref(), Some("1.2.1"));
        // With neither of the two there is nothing to put back, and it is said.
        std::fs::remove_file(&program).unwrap();
        assert_eq!(revert(&program), Err("launcher_gone".into()));
    }
}
