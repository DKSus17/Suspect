//! Same offline installer and compatibility checks for both Windows applications.
//! Inputs are pinned by generate.py. Only specific files from the verified ZIP are embedded.
use sha2::{Digest, Sha256};
use std::{
    fs, io,
    io::Write,
    os::windows::fs::MetadataExt,
    path::{Path, PathBuf},
};
struct Item {
    name: &'static str,
    bytes: &'static [u8],
    old: &'static str,
    optional: bool,
}
include!("files.rs");

const MARK: &str = "community/VISE-0.9.5.txt";
const PROXY: &str = "xinput1_4.dll";
const PARK: &str = "community/vise.disabled";
const MANIFEST: &str = ".vise-install-manifest.json";
const CORE: &str = "vise_core.dll";
const MENU: &str = "plugins/vise-menu.asi";
/// The files of VISE 0.9.5 that are not as its author publishes them (vise/suspect.patch: the menu with VIctory
/// Suspect's name and colours, and the keyboard and mouse plugin with a shorter list of the programs it waits in),
/// each with the SHA-256 of the author's, which earlier launchers brought. Whoever has those is taken to ours.
const AS_PUBLISHED: &[(&str, &str)] = &[
    ("plugins/locales/tr.json", "f26c5aa76f4f836be8aaac5981c09c09e890d9f94932d85b3afe2e7ff8ab7d0e"),
    ("plugins/vise-menu.asi", "cb90dbb7a1a1024f2a272a438ee47724c69a8c0bdd02232ac2f0e2aa177065d1"),
    ("plugins/vise-mnk.asi", "b45ef93c2c2754de6541d54e57cf0b695a7512d3fb28c8f06024af8e5818c755"),
    ("scripts/lib/ui_kit.luau", "5ea4133d67aa6427e3c9309983f0eae29a711769ecbb0125c58e7f6a26ee11f6"),
];
fn invalid(name: &str) -> io::Error {
    io::Error::other(format!("VISE conflict: {name}"))
}
/// Another program, an antivirus as a rule, has a file of VISE: the menu that was written a moment ago is gone or
/// cannot be read while all the rest is in place, or Windows says of a file that it holds a virus.
#[derive(Debug)]
struct Taken(&'static str);
impl std::fmt::Display for Taken {
    fn fmt(&self, f: &mut std::fmt::Formatter) -> std::fmt::Result {
        write!(f, "another program has removed {} or does not let it be read", self.0)
    }
}
impl std::error::Error for Taken {}
/// The file that another program has, when that is what `install` failed for.
pub fn taken(e: &io::Error) -> Option<&'static str> {
    e.get_ref().and_then(|inner| inner.downcast_ref::<Taken>()).map(|t| t.0)
}
/// Windows' own two answers for a file that an antivirus holds or has removed (`ERROR_VIRUS_INFECTED` and
/// `ERROR_VIRUS_DELETED`) are told as that, with the file; any other error stays what it is.
fn held(name: &'static str, e: io::Error) -> io::Error {
    if matches!(e.raw_os_error(), Some(225 | 226)) {
        io::Error::other(Taken(name))
    } else {
        e
    }
}
fn read(root: &Path, rel: &str) -> io::Result<Option<Vec<u8>>> {
    let mut p = root.to_owned();
    let mut parts = Path::new(rel).iter().peekable();
    while let Some(c) = parts.next() {
        p.push(c);
        let meta = match fs::symlink_metadata(&p) {
            Err(e) if e.kind() == io::ErrorKind::NotFound => return Ok(None),
            m => m?,
        };
        if meta.file_attributes() & 0x400 != 0 || (parts.peek().is_some() && !meta.is_dir()) {
            return Err(invalid(rel));
        }
        if parts.peek().is_none() && (!meta.is_file() || meta.len() > 64 * 1024 * 1024) {
            return Err(invalid(rel));
        }
    }
    fs::read(p).map(Some)
}
fn item(name: &str) -> &'static Item {
    FILES.iter().find(|f| f.name == name).expect("known file")
}
fn matches_file(root: &Path, rel: &str) -> bool {
    read(root, rel).is_ok_and(|b| b.as_deref() == Some(item(rel).bytes))
}
/// The bridge that loads the plugins made for ViceHook. VISE goes in without it: a mod that needs it brings it.
pub const BRIDGE: &str = "ViceHook.dll";
pub fn bridge() -> &'static [u8] {
    item(BRIDGE).bytes
}
/// Whether VISE has a file of this name.
pub fn has(name: &str) -> bool {
    FILES.iter().any(|f| f.name.eq_ignore_ascii_case(name))
}
/// `None` when the engine's folder has none; whether it is this one when it has.
pub fn bridge_there(root: &Path) -> Option<bool> {
    match read(root, BRIDGE) {
        Ok(None) => None,
        there => Some(there.is_ok_and(|b| b.as_deref() == Some(item(BRIDGE).bytes))),
    }
}
pub fn ready(root: &Path) -> bool {
    whole(root, "")
}
/// Whether the menu's file is in the engine's folder, going by its entry alone: nothing of it is read.
pub fn menu_there(root: &Path) -> bool {
    fs::symlink_metadata(root.join(MENU)).is_ok_and(|m| m.is_file())
}
/// `ready`, without a look at the file `but`.
fn whole(root: &Path, but: &str) -> bool {
    [
        MARK,
        PROXY,
        CORE,
        "plugins/vise-luau.asi",
        "plugins/vise-vfs.asi",
        MENU,
    ]
    .iter()
    .filter(|rel| **rel != but)
    .all(|rel| matches_file(root, rel))
        && matches!(read(root, PARK), Ok(None))
        && !is_as_published(root, "plugins/vise-mnk.asi")
}
/// What a look at a file that was just written finds in its place.
#[derive(Debug, PartialEq)]
enum Found {
    /// It is not there, or Windows says that it holds a virus (`held`): another program took it.
    Gone,
    /// Windows does not let it be read, for any other reason: whoever has it open may be done with it in a moment.
    Closed,
    /// It can be read, whatever it holds, or it is no plain file.
    There,
}
fn found(look: io::Result<Option<Vec<u8>>>) -> Found {
    match look.map_err(|e| e.raw_os_error()) {
        Ok(None) | Err(Some(225 | 226)) => Found::Gone,
        Err(Some(_)) => Found::Closed,
        Ok(Some(_)) | Err(None) => Found::There,
    }
}
/// The author's file is there, in place of ours: `install` has it to change.
fn is_as_published(root: &Path, rel: &str) -> bool {
    read(root, rel).is_ok_and(|b| b.is_some_and(|b| b != item(rel).bytes && as_published(rel, &b)))
}
fn sha256(data: &[u8]) -> String {
    Sha256::digest(data)
        .iter()
        .map(|b| format!("{b:02x}"))
        .collect()
}
fn from_old(f: &Item, data: &[u8]) -> bool {
    !f.old.is_empty() && sha256(data) == f.old
}
fn as_published(name: &str, data: &[u8]) -> bool {
    AS_PUBLISHED
        .iter()
        .any(|(n, sha)| *n == name && sha256(data) == *sha)
}
pub fn lock(root: &Path) -> io::Result<fs::File> {
    if !root.is_absolute()
        || fs::symlink_metadata(root)?.file_attributes() & 0x400 != 0
        || !fs::symlink_metadata(root.join("victory-suspect.exe"))
            .is_ok_and(|m| m.is_file() && m.file_attributes() & 0x400 == 0)
    {
        return Err(invalid("engine"));
    }
    let path = root.join(".suspect-vise.lock");
    if let Ok(m) = fs::symlink_metadata(&path) {
        if !m.is_file() || m.file_attributes() & 0x400 != 0 {
            return Err(invalid("lock"));
        }
    }
    let f = fs::OpenOptions::new()
        .read(true)
        .write(true)
        .create(true)
        .truncate(false)
        .open(path)?;
    f.try_lock().map_err(|_| io::Error::other("VISE is busy"))?;
    Ok(f)
}
/// A menu that was just written and that Windows does not let be read is looked at again this many times, this far
/// apart, before it is told as taken: whoever has it open may only be reading what is new.
const LOOKS: usize = 4;
const PAUSE: std::time::Duration = std::time::Duration::from_millis(250);

pub fn install(root: &Path) -> io::Result<()> {
    let _lock = lock(root)?;
    let written = || {
        #[cfg(test)]
        if TAKEN.get() {
            let _ = fs::remove_file(root.join(MENU));
        }
    };
    apply(root, None, &written, &|| std::thread::sleep(PAUSE))
}

// In a test: another program takes the menu away as soon as `install` has written it, as an antivirus does.
#[cfg(test)]
thread_local!(pub(crate) static TAKEN: std::cell::Cell<bool> = const { std::cell::Cell::new(false) });

/// `written` runs between the last file and the look at what is there (a test takes a file away in it), and `pause`
/// between two looks at a menu that cannot be read (a test lets go of the file in it).
fn apply(root: &Path, fail_at: Option<usize>, written: &dyn Fn(), pause: &dyn Fn()) -> io::Result<()> {
    if root.join("vise").try_exists()? || root.join("xinput1_4.dll.off").try_exists()? {
        return Err(invalid("other loader"));
    }
    let old = read(root, CORE)?.is_some_and(|b| from_old(item(CORE), &b));
    let mut changes: Vec<(&'static str, Option<Vec<u8>>, Option<&[u8]>)> = vec![];
    if let Some(m) = read(root, MANIFEST)? {
        let json: serde_json::Value =
            serde_json::from_slice(m.strip_prefix(&[239, 187, 191]).unwrap_or(&m))
                .map_err(|_| invalid(MANIFEST))?;
        let bundle = json["bundle_name"].as_str().unwrap_or_default();
        if old && bundle == "VISE-Runner-Bundle-0.9.0-windows-x64" {
            if json["backed_up_existing_xinput"] == true
                || json["backed_up_existing_vicehook"] == true
            {
                return Err(invalid(MANIFEST));
            }
            changes.push((MANIFEST, Some(m), None));
        } else if bundle != "VISE-Runner-Bundle-0.9.5-windows-x64" {
            return Err(invalid(MANIFEST));
        }
    }
    if let Some(b) = read(root, PARK)? {
        if b != item(PROXY).bytes || read(root, PROXY)?.is_some() || !matches_file(root, MARK) {
            return Err(invalid(PARK));
        }
        changes.push((PARK, Some(b), None));
    }
    for f in FILES {
        let existing = read(root, f.name).map_err(|e| held(f.name, e))?;
        if let Some(ref b) = existing {
            // Preserve all user settings, even if the old installer generated the INI.
            if f.name == "vise.ini" || b == f.bytes {
                continue;
            }
            if !(old && from_old(f, b)) && !as_published(f.name, b) {
                return Err(invalid(f.name));
            }
        } else if f.optional {
            continue;
        }
        changes.push((f.name, existing, Some(f.bytes)));
    }
    if changes.is_empty() {
        return Ok(());
    }
    // Backups stay outside plugins, scripts and mods. None of the paths come from a manifest.
    let parent = root.join("community");
    fs::create_dir_all(&parent)?;
    let nonce = std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .unwrap_or_default()
        .as_nanos();
    let backup = parent.join(format!("backup-before-095-{nonce}"));
    fs::create_dir(&backup)?;
    let mut applied = Vec::<(PathBuf, Option<PathBuf>, bool)>::new();
    let result = (|| -> io::Result<()> {
        let mut log = fs::File::create_new(backup.join("changes.txt"))?;
        for (name, prev, new) in &changes {
            writeln!(
                log,
                "{} {}",
                if prev.is_none() {
                    "new"
                } else if new.is_none() {
                    "parked"
                } else {
                    "replaced"
                },
                name
            )?;
        }
        log.sync_all()?;
        for (i, (name, prev, new)) in changes.iter().enumerate() {
            if fail_at == Some(i) {
                return Err(invalid("test rollback"));
            }
            let mut one = || -> io::Result<()> {
                if &read(root, name)? != prev {
                    return Err(invalid(name));
                }
                let dst = root.join(name);
                fs::create_dir_all(dst.parent().unwrap())?;
                let saved = if prev.is_some() {
                    let path = backup.join(name);
                    fs::create_dir_all(path.parent().unwrap())?;
                    fs::rename(&dst, &path)?;
                    Some(path)
                } else {
                    None
                };
                applied.push((dst.clone(), saved, false));
                if let Some(bytes) = new {
                    let mut file = fs::File::create_new(&dst)?;
                    applied.last_mut().unwrap().2 = true;
                    file.write_all(bytes)?;
                    file.sync_all()?;
                }
                Ok(())
            };
            one().map_err(|e| held(*name, e))?;
        }
        written();
        if ready(root) {
            return Ok(());
        }
        let wrote = changes.iter().any(|(name, _, new)| *name == MENU && new.is_some());
        let mut looks = 0;
        loop {
            // The menu before the whole, so that one that opens between the two looks is not taken for somebody's.
            let menu = found(read(root, MENU));
            if ready(root) {
                // It could not be read a moment ago and can be now: whoever had it open was only reading it.
                return Ok(());
            }
            // All of it is as it should be but the menu, written a moment ago: that is not a file of the player's
            // in its place, it is another program taking it, and it is told as that. One that is there and closed
            // to us is told so only when it stays closed: a file is not taken because it was read once.
            let alone = wrote && whole(root, MENU);
            match menu {
                Found::Closed if alone && looks < LOOKS => {
                    looks += 1;
                    pause();
                }
                Found::Gone | Found::Closed if alone => return Err(io::Error::other(Taken(MENU))),
                _ => return Err(invalid("verification")),
            }
        }
    })();
    if let Err(e) = result {
        let (kept, left) = undo(applied);
        if kept {
            let folder = backup.file_name().unwrap_or_default().to_string_lossy();
            return Err(io::Error::other(format!("{e}. Restore VISE from community/{folder}")));
        }
        // Nothing of before is in it: a try that changed nothing leaves no folder either.
        let _ = fs::remove_file(backup.join("changes.txt"));
        remove_empty(&backup);
        // (the file a program holds may be one that cannot be removed: what is said of it stays the same)
        if !left.is_empty() && taken(&e).is_none() {
            let names: Vec<String> = left.iter().map(|p| p.strip_prefix(root).unwrap_or(p).display().to_string()).collect();
            return Err(io::Error::other(format!("{e}. Could not be taken out again: {}", names.join(", "))));
        }
        return Err(e);
    }
    Ok(())
}

/// Takes back what `apply` did, the last first: `(the file, where the one before it waits, whether a new one was
/// written)`. A new one that is not there any more is taken back already: another program, an antivirus as a rule,
/// took it. Answers whether a file of before stays in the folder of the copy, for its place could not be made free,
/// and with the new files that could not be removed.
fn undo(applied: Vec<(PathBuf, Option<PathBuf>, bool)>) -> (bool, Vec<PathBuf>) {
    let (mut kept, mut left) = (false, Vec::new());
    for (dst, saved, created) in applied.into_iter().rev() {
        let gone = !created || fs::remove_file(&dst).map_or_else(|e| e.kind() == io::ErrorKind::NotFound, |()| true);
        if let Some(s) = &saved {
            if !gone || dst.exists() || fs::rename(s, &dst).is_err() {
                kept |= fs::symlink_metadata(s).is_ok();
            }
        }
        if !gone {
            left.push(dst);
        }
    }
    (kept, left)
}

/// Removes a folder that holds nothing but folders with nothing in them. Whether it is gone.
fn remove_empty(dir: &Path) -> bool {
    let inside = |p: PathBuf| fs::symlink_metadata(&p).is_ok_and(|m| m.is_dir() && m.file_attributes() & 0x400 == 0) && remove_empty(&p);
    fs::read_dir(dir).is_ok_and(|all| all.flatten().all(|e| inside(e.path()))) && fs::remove_dir(dir).is_ok()
}

#[cfg(test)]
mod tests {
    use super::*;
    /// The name of a test's folder. Its own by a count: the clock of Windows goes in steps of 100 ns, which two
    /// tests of the same run see alike.
    fn fixture_name() -> String {
        static NEXT: std::sync::atomic::AtomicUsize = std::sync::atomic::AtomicUsize::new(0);
        format!(
            "vise095-{}-{}-{}",
            std::process::id(),
            std::time::SystemTime::now()
                .duration_since(std::time::UNIX_EPOCH)
                .unwrap()
                .as_nanos(),
            NEXT.fetch_add(1, std::sync::atomic::Ordering::Relaxed)
        )
    }
    fn fixture() -> PathBuf {
        let p = std::env::temp_dir().join(fixture_name());
        fs::create_dir(&p).unwrap();
        fs::write(p.join("victory-suspect.exe"), "test").unwrap();
        p
    }
    /// The tests run side by side and each makes its folder: no two of them get the same name, whatever the clock
    /// says to both.
    #[test]
    fn folders_asked_for_at_the_same_moment_have_names_of_their_own() {
        let go = std::sync::Barrier::new(4);
        let mut names: Vec<String> = std::thread::scope(|s| {
            let all: Vec<_> = (0..4)
                .map(|_| {
                    s.spawn(|| {
                        go.wait();
                        (0..5000).map(|_| fixture_name()).collect::<Vec<_>>()
                    })
                })
                .collect();
            all.into_iter().flat_map(|t| t.join().unwrap()).collect()
        });
        let asked = names.len();
        names.sort();
        names.dedup();
        assert_eq!(asked - names.len(), 0, "names given twice, of {asked}");
    }
    #[test]
    fn clean_reuse_resume_and_lock() {
        let p = fixture();
        let guard = lock(&p).unwrap();
        assert!(install(&p).is_err());
        drop(guard);
        install(&p).unwrap();
        assert!(ready(&p));
        fs::write(p.join("vise.ini"), "my settings").unwrap();
        install(&p).unwrap();
        fs::rename(p.join(PROXY), p.join(PARK)).unwrap();
        assert!(!ready(&p));
        install(&p).unwrap();
        assert!(ready(&p));
        assert_eq!(fs::read(p.join("vise.ini")).unwrap(), b"my settings");
        fs::remove_dir_all(p).unwrap();
    }
    /// The changed files are named by the installer's own list, and their hashes are not those of ours.
    #[test]
    fn the_menu_as_its_author_publishes_it_is_taken_to_ours() {
        for (name, sha) in AS_PUBLISHED {
            assert_ne!(
                sha256(item(name).bytes),
                *sha,
                "{name} is as published: it does not belong in the list"
            );
        }
        let p = fixture();
        install(&p).unwrap();
        // The keyboard and mouse plugin is only changed where it already is, and a player's own is left alone.
        let mnk = p.join("plugins/vise-mnk.asi");
        assert!(!mnk.exists());
        fs::write(&mnk, "somebody's").unwrap();
        assert!(ready(&p) && install(&p).is_err());
        assert_eq!(fs::read(&mnk).unwrap(), b"somebody's");
        fs::write(&mnk, item("plugins/vise-mnk.asi").bytes).unwrap();
        assert!(ready(&p));
        install(&p).unwrap();
        // The author's file itself is not in the repository any more: another one in its place stays a conflict.
        fs::write(p.join("plugins/vise-menu.asi"), "somebody's").unwrap();
        assert!(!ready(&p));
        assert!(install(&p).is_err());
        assert_eq!(
            fs::read(p.join("plugins/vise-menu.asi")).unwrap(),
            b"somebody's"
        );
        assert!(!as_published("plugins/vise-menu.asi", b"somebody's"));
        fs::remove_dir_all(p).unwrap();
    }
    /// A mod that needs the bridge puts it there: another install leaves it, and never takes another one for it.
    #[test]
    fn the_bridge_stays_where_a_mod_put_it() {
        let p = fixture();
        install(&p).unwrap();
        assert_eq!(bridge_there(&p), None);
        fs::write(p.join(BRIDGE), bridge()).unwrap();
        fs::remove_file(p.join("plugins/vise-luau.asi")).unwrap();
        install(&p).unwrap();
        assert_eq!(bridge_there(&p), Some(true));
        fs::write(p.join(BRIDGE), "another").unwrap();
        assert_eq!((bridge_there(&p), ready(&p)), (Some(false), true));
        fs::remove_dir_all(p).unwrap();
    }
    #[test]
    fn preserve_unknown_and_rollback() {
        let p = fixture();
        fs::write(p.join(PROXY), "other").unwrap();
        assert!(install(&p).is_err());
        assert!(!p.join(CORE).exists());
        assert_eq!(fs::read(p.join(PROXY)).unwrap(), b"other");
        fs::remove_file(p.join(PROXY)).unwrap();
        assert!(apply(&p, Some(12), &|| (), &|| ()).is_err());
        assert!(FILES.iter().all(|f| !p.join(f.name).exists()));
        fs::remove_dir_all(p).unwrap();
    }
    /// The folders of the copies that an install left in `community`.
    fn copies(p: &Path) -> Vec<String> {
        let all = fs::read_dir(p.join("community")).into_iter().flatten().flatten();
        all.map(|e| e.file_name().to_string_lossy().into_owned()).filter(|n| n.starts_with("backup-before-095-")).collect()
    }
    /// An antivirus that takes the menu between its writing and the look at it: a file that is gone already counts
    /// as taken back, so the engine is as it was, the answer is what went wrong, and no try leaves a folder.
    #[test]
    fn a_menu_that_another_program_takes_leaves_the_engine_as_it_was() {
        let p = fixture();
        for _ in 0..2 {
            let e = apply(&p, None, &|| fs::remove_file(p.join(MENU)).unwrap(), &|| panic!("gone: nothing to wait for")).unwrap_err();
            assert_eq!(taken(&e), Some(MENU), "{e}");
            assert!(FILES.iter().all(|f| !p.join(f.name).exists()));
            assert_eq!(copies(&p), [""; 0], "nothing is kept: no folder for it");
        }
        // The rest of it is there, parked: the loader goes back to where it waited, and the copy is not named.
        install(&p).unwrap();
        fs::rename(p.join(PROXY), p.join(PARK)).unwrap();
        fs::remove_file(p.join(MENU)).unwrap();
        let before = copies(&p);
        let e = apply(&p, None, &|| fs::remove_file(p.join(MENU)).unwrap(), &|| ()).unwrap_err();
        assert_eq!(taken(&e), Some(MENU), "{e}");
        assert!(p.join(PARK).is_file() && !p.join(PROXY).exists() && !p.join(MENU).exists());
        assert_eq!(copies(&p), before);
        // Without that program it goes in.
        install(&p).unwrap();
        assert!(ready(&p));
        fs::remove_dir_all(p).unwrap();
    }
    /// Only the menu that was just written, gone or closed to us with the rest in place, is told as taken by another
    /// program. Anything else that is wrong stays the conflict it was.
    #[test]
    fn only_a_menu_that_is_gone_or_cannot_be_read_is_told_as_taken() {
        use std::os::windows::fs::OpenOptionsExt;
        let p = fixture();
        // Held by another program so that nobody can read it, as an antivirus holds a file it looks at, and for
        // longer than a moment: it is looked at again, and told as taken when the last look finds it closed still.
        let held_open = std::cell::RefCell::new(None);
        let hold = || *held_open.borrow_mut() = Some(fs::OpenOptions::new().read(true).share_mode(4).open(p.join(MENU)).unwrap());
        let waits = std::cell::Cell::new(0);
        let e = apply(&p, None, &hold, &|| waits.set(waits.get() + 1)).unwrap_err();
        assert_eq!((taken(&e), waits.get()), (Some(MENU), LOOKS), "{e}");
        drop(held_open.take());
        assert!(FILES.iter().all(|f| !p.join(f.name).exists()));
        // Another file with it: that is no antivirus taking the menu, and nothing to wait for.
        let never = || panic!("nothing to wait for");
        let both = || [MENU, CORE].iter().for_each(|f| fs::remove_file(p.join(f)).unwrap());
        let e = apply(&p, None, &both, &never).unwrap_err();
        assert_eq!((taken(&e), e.to_string().as_str()), (None, "VISE conflict: verification"));
        // Somebody's own file in its place.
        let e = apply(&p, None, &|| fs::write(p.join(MENU), "somebody's").unwrap(), &never).unwrap_err();
        assert_eq!((taken(&e), e.to_string().as_str()), (None, "VISE conflict: verification"));
        // What Windows itself answers when an antivirus has a file, whatever the language of the text.
        for code in [225, 226] {
            assert_eq!(taken(&held(CORE, io::Error::from_raw_os_error(code))), Some(CORE));
        }
        let denied = held(MENU, io::Error::from_raw_os_error(5));
        assert_eq!((taken(&denied), denied.raw_os_error()), (None, Some(5)));
        assert_eq!(taken(&invalid(MENU)), None);
        // The look at what was written: those two answers are a file that is gone, with nothing to wait for; "in
        // use" and "denied" may pass; a folder in its place, or a file that can be read, is somebody's.
        let windows = |code| found(Err(io::Error::from_raw_os_error(code)));
        assert_eq!([found(Ok(None)), windows(225), windows(226)], [Found::Gone, Found::Gone, Found::Gone]);
        assert_eq!([windows(32), windows(5)], [Found::Closed, Found::Closed]);
        assert_eq!([found(Err(invalid(MENU))), found(Ok(Some(vec![])))], [Found::There, Found::There]);
        fs::remove_dir_all(p).unwrap();
    }
    /// Another program may only be reading the menu that was just written. Closed to us at the first looks and open
    /// at a later one, it is in place: nothing is taken out again, and nothing is said of an antivirus.
    #[test]
    fn a_menu_that_cannot_be_read_for_a_moment_is_not_told_as_taken() {
        use std::os::windows::fs::OpenOptionsExt;
        let p = fixture();
        let held_open = std::cell::RefCell::new(None);
        let hold = || *held_open.borrow_mut() = Some(fs::OpenOptions::new().read(true).share_mode(4).open(p.join(MENU)).unwrap());
        let waits = std::cell::Cell::new(0);
        let let_go_at_the_second = || {
            waits.set(waits.get() + 1);
            if waits.get() == 2 {
                drop(held_open.take());
            }
        };
        let done = apply(&p, None, &hold, &let_go_at_the_second);
        drop(held_open.take());
        assert!(done.is_ok() && ready(&p), "{done:?}");
        assert_eq!(waits.get(), 2, "no wait after the look that could read it");
        fs::remove_dir_all(p).unwrap();
    }
    /// In an update the menu of before waits in the folder of the copy: it comes back when the new one is gone.
    #[test]
    fn the_menu_of_before_comes_back_when_the_new_one_is_taken() {
        let p = fixture();
        let (menu, kept) = (p.join(MENU), p.join("community/backup-before-095-1").join(MENU));
        fs::create_dir_all(kept.parent().unwrap()).unwrap();
        fs::create_dir_all(menu.parent().unwrap()).unwrap();
        fs::write(&kept, "the one before").unwrap();
        assert_eq!(undo(vec![(menu.clone(), Some(kept.clone()), true)]), (false, vec![]), "nothing is left to restore by hand");
        assert_eq!(fs::read(&menu).unwrap(), b"the one before");
        assert!(!kept.exists());
        // A new one that cannot be removed (a folder is in its place here) stays, and the one before it in the copy.
        fs::rename(&menu, &kept).unwrap();
        fs::create_dir(&menu).unwrap();
        assert_eq!(undo(vec![(menu.clone(), Some(kept.clone()), true)]), (true, vec![menu.clone()]));
        assert_eq!(fs::read(&kept).unwrap(), b"the one before");
        assert_eq!(undo(vec![(menu.clone(), None, true)]), (false, vec![menu.clone()]), "no copy to speak of");
        fs::remove_dir_all(p).unwrap();
    }
    /// What could not be put back is in a folder that is there, and the answer names that one.
    #[test]
    fn a_copy_that_stays_is_named_by_its_folder() {
        let p = fixture();
        install(&p).unwrap();
        fs::rename(p.join(PROXY), p.join(PARK)).unwrap();
        fs::remove_file(p.join(MENU)).unwrap();
        let before = copies(&p);
        // Another program takes the menu and puts a file where the parked loader was.
        let taken_and_put = || {
            fs::remove_file(p.join(MENU)).unwrap();
            fs::write(p.join(PARK), "another").unwrap();
        };
        let e = apply(&p, None, &taken_and_put, &|| ()).unwrap_err();
        let new: Vec<String> = copies(&p).into_iter().filter(|n| !before.contains(n)).collect();
        assert_eq!(new.len(), 1, "{e}");
        assert!(e.to_string().contains("VISE conflict: verification") && e.to_string().ends_with(&format!("community/{}", new[0])), "{e}");
        assert_eq!(fs::read(p.join("community").join(&new[0]).join(PARK)).unwrap(), item(PROXY).bytes);
        fs::remove_dir_all(p).unwrap();
    }
}
