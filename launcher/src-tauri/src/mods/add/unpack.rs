// SPDX-License-Identifier: GPL-3.0-or-later
//! A 7z or rar that the player gives, unpacked by Windows' own `tar.exe` (libarchive) into a folder of ours that goes
//! when it was read: from there on it is a folder like any other.
//!
//! That program is asked twice for what is in the file and once to unpack it, and is trusted with nothing: only a 7z or
//! rar gets to it (it takes other things too, some of which bring files of this PC), its list is looked at before it
//! unpacks, what it wrote is counted while it writes and compared with the list after, and one that takes too much of
//! the disk, the memory or the time is stopped. All of it or nothing: what it could not unpack whole is refused.

use super::{gather, hold, low, safe, sweep, Done, Error, Home, MOST, STAGE};
use crate::update::patiently;
use std::collections::HashSet;
use std::fs::{self, File};
use std::io::{Read, Seek, SeekFrom};
use std::os::windows::fs::OpenOptionsExt;
use std::os::windows::io::{AsRawHandle, FromRawHandle, OwnedHandle};
use std::os::windows::process::CommandExt;
use std::path::{Path, PathBuf};
use std::process::{Child, Command, Stdio};
use std::sync::atomic::{AtomicU32, Ordering};
use std::time::{Duration, Instant};

/// How long it may take to list and to unpack, how long a list may be, and how much memory it may take: a file of a few
/// bytes can ask for gigabytes.
const LIST_TIME: Duration = Duration::from_secs(120);
const UNPACK_TIME: Duration = Duration::from_secs(600);
const MOST_LISTED: u64 = 4 << 20;
const MOST_MEMORY: usize = 1 << 30;

/// The folder it was unpacked in, which goes with this.
pub(super) struct Unpacked {
    dir: PathBuf,
    held: Vec<File>,
    files: usize,
}

impl Drop for Unpacked {
    fn drop(&mut self) {
        self.held.clear();
        let _ = patiently(|| fs::remove_dir_all(&self.dir));
    }
}

impl Unpacked {
    fn within(&self) -> PathBuf {
        self.dir.join("mod")
    }

    /// The files as they are on the disk, each with its path in the archive: as many as were listed, none of them a link.
    pub(super) fn entries(&self) -> Done<Vec<(String, PathBuf)>> {
        let (mut found, mut links) = (Vec::new(), Vec::new());
        gather(&self.within(), "", &mut found, &mut links, &mut { MOST + 1 })?;
        if let Some(link) = links.into_iter().next() {
            return Err(Error::Link(link));
        }
        if found.len() != self.files {
            return Err(Error::Archive);
        }
        found.into_iter().map(|(at, from)| Ok((safe(&at).ok_or(Error::Path(at))?, from))).collect()
    }
}

/// `most`: the bytes it may have.
pub(super) fn unpack(home: &Home, path: &Path, most: u64) -> Done<Unpacked> {
    // Nobody writes to it (FILE_SHARE_READ alone) between its list and its files.
    let mut file = fs::OpenOptions::new().read(true).share_mode(1).open(path).map_err(|_| Error::Archive)?;
    if file.metadata()?.len() > most {
        return Err(Error::Big);
    }
    let mut start = Vec::new();
    file.by_ref().take(6).read_to_end(&mut start)?;
    if start != b"7z\xBC\xAF\x27\x1C" && start != b"Rar!\x1A\x07" {
        return Err(Error::Archive);
    }
    static NEXT: AtomicU32 = AtomicU32::new(0);
    let dir = home.launcher().join(format!("{STAGE}{}-{}", std::process::id(), NEXT.fetch_add(1, Ordering::Relaxed)));
    fs::create_dir_all(home.launcher())?;
    sweep(&home.launcher(), &dir);
    fs::create_dir(&dir)?;
    let mut un = Unpacked { dir, held: Vec::new(), files: 0 };
    un.held.push(hold(&un.dir)?);
    fs::create_dir(un.within())?;
    un.held.push(hold(&un.within())?);
    // The names alone, and then what each one is: that line has a date in the PC's own words before the name.
    let list = |file: &mut File, how: &str| -> Done<Vec<u8>> {
        let to = un.dir.join(how);
        let short = || if fs::metadata(&to)?.len() > MOST_LISTED { Err(Error::Many) } else { Ok(()) };
        run(file, &[how, "-f", "-"], &un.dir, Stdio::from(File::create_new(&to)?), LIST_TIME, short)?;
        Ok(fs::read(&to)?)
    };
    let (names, kinds) = (list(&mut file, "-t")?, list(&mut file, "-tv")?);
    un.files = listed(&names, &kinds)?;
    if un.files == 0 {
        // (It says nothing of a rar that is cut short.)
        return Err(Error::Archive);
    }
    let args = ["-x", "-f", "-", "-m", "--no-same-owner", "--no-same-permissions", "--no-acls", "--no-xattrs", "--no-fflags"];
    // (As many folders as files, as in a ZIP.)
    run(&mut file, &args, &un.within(), Stdio::null(), UNPACK_TIME, || weigh(&un.within(), &mut { 2 * MOST }, &mut { most }))?;
    Ok(un)
}

/// How many files there are in what `tar -t` and `tar -tv` say, one entry a line: every one is looked at, and one that
/// leaves doubts refuses all. The bytes are of the PC's code page, each taken here for a letter; the names on the disk
/// are looked at again as they are ([`Unpacked::entries`]).
fn listed(names: &[u8], kinds: &[u8]) -> Done<usize> {
    let lines = |all: &[u8]| all.split(|b| *b == b'\n').map(|l| l.strip_suffix(b"\r").unwrap_or(l)).filter(|l| !l.is_empty()).map(|l| l.iter().map(|b| *b as char).collect::<String>()).collect::<Vec<_>>();
    let (names, kinds) = (lines(names), lines(kinds));
    if names.len() > MOST {
        return Err(Error::Many);
    }
    if names.len() != kinds.len() {
        return Err(Error::Archive);
    }
    let (mut seen, mut files) = (HashSet::new(), 0);
    for (name, kind) in names.iter().zip(kinds) {
        // It writes `\\` for that sign, and what no name may have as `\n` or `\033`.
        let name = name.replace(r"\\", "/");
        let folder = kind.starts_with('d');
        if folder && matches!(name.as_str(), "." | "./") {
            continue;
        }
        let at = safe(&name).filter(|_| !name.contains('\\')).ok_or(Error::Path(name.clone()))?;
        if !folder && !kind.starts_with('-') {
            return Err(Error::Link(name));
        }
        if !folder && !seen.insert(low(&at)) {
            return Err(Error::Twice(name));
        }
        files += usize::from(!folder);
    }
    Ok(files)
}

/// What is there so far, against what may be. (By each file and not by its folder, which says the size of one that is
/// being written only when it is closed.)
fn weigh(dir: &Path, left: &mut usize, bytes: &mut u64) -> Done<()> {
    for entry in fs::read_dir(dir)?.flatten() {
        *left = left.checked_sub(1).ok_or(Error::Many)?;
        match fs::symlink_metadata(entry.path()) {
            Ok(m) if m.is_dir() => weigh(&entry.path(), left, bytes)?,
            Ok(m) => *bytes = bytes.checked_sub(m.len()).ok_or(Error::Big)?,
            Err(_) => {}
        }
    }
    Ok(())
}

/// Runs Windows' `tar.exe`, and no other of that name, on the file from its start, and stops it as soon as `fine` says no.
fn run(file: &mut File, args: &[&str], at: &Path, out: Stdio, time: Duration, fine: impl Fn() -> Done<()>) -> Done<()> {
    let windows = std::env::var_os("SystemRoot").map(PathBuf::from).filter(|p| p.is_absolute()).ok_or(Error::Archive)?;
    file.seek(SeekFrom::Start(0))?;
    // (CREATE_NO_WINDOW. Without the variables: some are options of its own.)
    let mut tar = Command::new(windows.join("System32").join("tar.exe"));
    tar.args(args).current_dir(at).env_clear().env("SystemRoot", &windows).stdin(file.try_clone()?).stdout(out).stderr(Stdio::null()).creation_flags(0x0800_0000);
    let mut child = tar.spawn().map_err(|_| Error::Archive)?;
    let (job, until) = (bound(&child), Instant::now() + time);
    let done = loop {
        match child.try_wait() {
            Ok(Some(ended)) => break if ended.success() { fine() } else { Err(fine().err().unwrap_or(Error::Archive)) },
            Ok(None) if job.is_err() || Instant::now() > until => break Err(Error::Archive),
            Ok(None) => {}
            Err(e) => break Err(e.into()),
        }
        if let Err(e) = fine() {
            break Err(e);
        }
        std::thread::sleep(Duration::from_millis(50));
    };
    if done.is_err() {
        let _ = child.kill();
        let _ = child.wait();
    }
    done
}

/// Its memory has a limit, and it ends with this launcher.
fn bound(child: &Child) -> windows::core::Result<OwnedHandle> {
    use windows::Win32::Foundation::HANDLE;
    use windows::Win32::System::JobObjects::*;
    let mut limits = JOBOBJECT_EXTENDED_LIMIT_INFORMATION { ProcessMemoryLimit: MOST_MEMORY, ..Default::default() };
    limits.BasicLimitInformation.LimitFlags = JOB_OBJECT_LIMIT_PROCESS_MEMORY | JOB_OBJECT_LIMIT_KILL_ON_JOB_CLOSE;
    // SAFETY: a job of our own, whose handle is closed once by its owner, with limits that live through the call.
    unsafe {
        let job = OwnedHandle::from_raw_handle(CreateJobObjectW(None, None)?.0);
        SetInformationJobObject(HANDLE(job.as_raw_handle()), JobObjectExtendedLimitInformation, (&raw const limits).cast(), size_of_val(&limits) as u32)?;
        AssignProcessToJobObject(HANDLE(job.as_raw_handle()), HANDLE(child.as_raw_handle()))?;
        Ok(job)
    }
}

#[cfg(test)]
mod tests {
    use super::super::tests::{dll, names, put_file, read_mod};
    use super::super::{add, look};
    use super::*;
    use crate::home::scratch::Scratch;

    /// A 7z with these entries, made by the same `tar.exe`: `what` is "file" (with the bytes of the text), or as mtree says
    /// it. `None`: this Windows has none that can.
    fn packed(home: &Home, entries: &[(&str, &str)]) -> Option<PathBuf> {
        let dir = home.root.join("downloads");
        put_file(&dir.join("lib"), &dll(0x8664, 0x2022, "x"));
        put_file(&dir.join("text"), b"k=1");
        put_file(&dir.join("big"), &vec![0; 32 << 20]);
        let list: String = entries.iter().map(|(name, what)| format!("{name} {what}\n")).collect();
        put_file(&dir.join("list"), format!("#mtree\n{list}").as_bytes());
        let made = Command::new(Path::new(&std::env::var_os("SystemRoot")?).join("System32").join("tar.exe")).args(["-P", "--format=7zip", "-cf", "made.7z", "@list"]).current_dir(&dir).output();
        if !made.is_ok_and(|m| m.status.success()) {
            eprintln!("no tar.exe that writes a 7z: not tried");
            return None;
        }
        Some(dir.join("made.7z"))
    }
    const LIB: &str = "type=file contents=lib";
    const TEXT: &str = "type=file contents=text";

    #[test]
    fn a_7z_goes_in_as_its_folder_would() {
        let s = Scratch::new("unpack-in");
        let home = &s.0;
        let Some(file) = packed(home, &[("./Pack", "type=dir"), ("./Pack/Mod/a.asi", LIB), ("./Pack/Mod/data/set.ini", TEXT), ("./Pack/Mod/setup.exe", TEXT), ("./Pack/readme.txt", TEXT)]) else { return };
        let said = look(home, std::slice::from_ref(&file), "").unwrap();
        assert_eq!((said.name.as_str(), said.outside, said.skipped.len()), ("made", 1, 1));
        assert!(!home.mods().exists(), "looking adds nothing");
        assert_eq!(add(home, std::slice::from_ref(&file), "", false, false).unwrap().look, said);
        assert_eq!(names(&home.mods()), ["a.asi", "data/set.ini"]);
        assert_eq!(read_mod(home, "a.asi"), dll(0x8664, 0x2022, "x"));
        assert_eq!(names(&home.launcher()), ["mods.json"], "nothing is left of what was unpacked");
        assert_eq!(look(home, &[file.clone(), file], ""), Err(Error::Several));
    }

    #[test]
    fn a_7z_that_leaves_doubts_is_refused_whole() {
        let s = Scratch::new("unpack-doubts");
        let home = &s.0;
        let path = |n: &str| Error::Path(n.into());
        for (name, what, why) in [
            ("../evil.txt", TEXT, path("../evil.txt")), ("C:/evil.txt", TEXT, path("C:/evil.txt")), ("a.asi:x", TEXT, path("a.asi:x")), ("d/NUL.asi", TEXT, path("d/NUL.asi")), (r"n\012x", TEXT, path(r"n\nx")),
            ("link", r"type=link link=C:/Windows", Error::Link("link".into())), ("A.ASI", LIB, Error::Twice("A.ASI".into())),
        ] {
            let Some(file) = packed(home, &[("./a.asi", LIB), (name, what)]) else { return };
            assert_eq!(add(home, &[file], "", true, false), Err(why), "{name}");
        }
        assert!(!home.mods().exists() && names(&home.launcher()).is_empty() && !home.root.join("evil.txt").exists());
        // What is no 7z does not get to the program, whatever it is called.
        for (name, bytes) in [("a.rar", &b"#mtree\n./a.asi type=file contents=lib\n"[..]), ("b.7z", b"7z\xBC\xAF\x27\x1Cno more"), ("c.rar", b"Rar!\x1A\x07\x01\x00no more")] {
            let file = put_file(&home.root.join("downloads").join(name), bytes);
            assert_eq!(look(home, &[file], ""), Err(Error::Archive), "{name}");
        }
    }

    #[test]
    fn a_7z_with_more_than_it_may_have_is_stopped() {
        let s = Scratch::new("unpack-most");
        let home = &s.0;
        let Some(file) = packed(home, &[("./a.asi", LIB), ("./big.bin", "type=file contents=big")]) else { return };
        assert!(fs::metadata(&file).unwrap().len() < 1 << 20, "it is small as it comes");
        assert_eq!(unpack(home, &file, 1 << 20).err(), Some(Error::Big));
        assert_eq!(unpack(home, &file, 64 << 20).unwrap().entries().unwrap().len(), 2);
        assert!(names(&home.launcher()).is_empty());
        let lines = |n: usize, line: &str| line.repeat(n).into_bytes();
        assert_eq!(listed(&lines(MOST + 1, "a\n"), &lines(MOST + 1, "-\n")), Err(Error::Many));
        assert_eq!(listed(b"a\nb\n", b"-rw a\n"), Err(Error::Archive), "a line for each");
    }
}
