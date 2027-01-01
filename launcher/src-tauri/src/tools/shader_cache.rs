// SPDX-License-Identifier: GPL-3.0-or-later
//! The engine's cache by what is in it: how much the shaders and the decoded game data take, clearing
//! one without the other, and moving it to another drive with what it holds. The engines up to 2.0.0-beta
//! and the later ones have a cache each, side by side, and SUSPECT NATIVE has one too (`cachesize.rs`): the one shown
//! and cleared is that of the engine chosen, and all move together, because one choice of folder is for all. Moving follows `move_cache` of the launcher that came with the engine (GPL-3.0-or-later).
//!
//! Everything here can be made again by the engine: clearing costs a longer first start.

use crate::cachesize::holds;
use crate::home::{Config, Home, CACHE_FOLDER, NATIVE_CACHE_FOLDER, TOML_CACHE_FOLDER};
use crate::{cachesize, engine, gpu, storage};
use serde::Serialize;
use std::path::{Path, PathBuf};

/// Of the engine's folders: translated shaders with the pipelines made of them, and the game's own files
/// decoded (`apps\suspect\src\run.rs`).
/// Classic's two caches, side by side in the folder chosen.
const BOTH: [&str; 2] = [CACHE_FOLDER, TOML_CACHE_FOLDER];
const PARTS: [(&str, &[&str]); 2] = [("shaders", &["shaders", "pipelines"]), ("game_data", &["dstorage", "images"])];
/// What stays free on a drive the cache is moved to.
const LEFT_FREE_GB: u64 = 5;

#[derive(Serialize, Clone, Debug, PartialEq)]
pub struct Part {
    pub name: &'static str,
    pub bytes: u64,
}

#[derive(Serialize, Clone, Debug, PartialEq)]
pub struct State {
    pub path: String,
    /// In a folder the player chose, not in the launcher's own.
    pub chosen: bool,
    pub bytes: u64,
    pub files: u64,
    pub parts: Vec<Part>,
    pub free_gb: Option<u64>,
    /// The caches of before, in the launcher's own folder, when the ones in use are elsewhere.
    pub left: Option<u64>,
    /// The folder this program is in, for a cache that goes with it.
    pub beside: String,
}

/// A real folder: not a file, and not a link to another place.
fn real(path: &Path) -> bool {
    std::fs::symlink_metadata(path).is_ok_and(|m| m.is_dir() && !m.file_type().is_symlink())
}

/// The folder Classic's two caches are in.
fn place(home: &Home) -> PathBuf {
    home.cache().parent().map(Path::to_path_buf).unwrap_or_else(|| home.root.clone())
}

fn left_behind(home: &Home) -> Vec<PathBuf> {
    if place(home) == home.root {
        return Vec::new();
    }
    // Native's own is no leftover while it is the one in use.
    let native = Some(cachesize::native_own_cache(&home.root)).filter(|own| *own != home.native_cache());
    BOTH.iter().map(|n| home.root.join(n)).chain(native).filter(|p| real(p)).collect()
}

/// Slow with many shader files: call it off the window's thread.
pub fn state(home: &Home, cfg: &Config) -> State {
    let path = home.chosen_cache(cfg);
    let (bytes, files, _) = storage::measure(&path);
    let left = left_behind(home);
    State {
        chosen: cachesize::custom_cache(&home.root).is_some(),
        parts: PARTS.iter().map(|(name, dirs)| Part { name, bytes: dirs.iter().map(|d| storage::measure(&path.join(d)).0).sum() }).collect(),
        free_gb: gpu::free_gb(&path),
        left: (!left.is_empty()).then(|| left.iter().map(|p| storage::measure(p).0).sum()),
        beside: std::env::current_exe().ok().and_then(|e| Some(e.parent()?.display().to_string())).unwrap_or_default(),
        path: path.display().to_string(),
        bytes,
        files,
    }
}

/// Deletes one part ("shaders" or "game_data"), "all", or what was "left" in the launcher's own folder:
/// the bytes freed. The game must be closed: the caller checks.
pub fn clear(home: &Home, cfg: &Config, what: &str) -> Result<u64, String> {
    let cache = home.chosen_cache(cfg);
    let dirs: Vec<PathBuf> = match what {
        "all" => {
            let id = if cache == home.cache() {
                "engine"
            } else if cache == home.native_cache() {
                "native"
            } else {
                "engine2"
            };
            return storage::delete_cache(&home.root, id);
        }
        "left" => left_behind(home),
        _ => {
            let (_, dirs) = PARTS.iter().find(|p| p.0 == what).ok_or("unknown")?;
            if cache.exists() && !real(&cache) {
                return Err("cache_link".into());
            }
            // Which engines have their shaders prepared: first, or a start would go without them and not say so.
            if what == "shaders" {
                match std::fs::remove_file(cache.join(engine::MARKS)) {
                    Err(e) if e.kind() != std::io::ErrorKind::NotFound => return Err(format!("cache_in_use:{e}")),
                    _ => {}
                }
            }
            dirs.iter().map(|d| cache.join(d)).collect()
        }
    };
    let mut freed = 0;
    for dir in dirs.iter().filter(|d| d.exists()) {
        if !real(dir) {
            return Err("cache_link".into());
        }
        let (bytes, _, _) = storage::measure(dir);
        std::fs::remove_dir_all(dir).map_err(|e| format!("cache_in_use:{e}"))?;
        freed += bytes;
    }
    Ok(freed)
}

/// Uses `folder` (`None`: the launcher's own) for every cache and takes there what they hold: the bytes
/// moved. The folder in use, chosen again, takes in Native's from before the choice counted for it. When something
/// stops it the old folder stays in use, whole; "cache_left:<folder>" says the move was made and the old copy could not be deleted. The game must be closed: the caller checks.
pub fn relocate(home: &Home, folder: Option<&Path>) -> Result<u64, String> {
    let from = place(home);
    let to = match folder {
        Some(f) if !f.is_absolute() || !f.is_dir() => return Err("cache_folder".into()),
        // One of the caches itself was picked: the folder it is in.
        Some(f) if BOTH.iter().chain([&NATIVE_CACHE_FOLDER]).any(|n| f.file_name().is_some_and(|name| name == *n)) => f.parent().ok_or("cache_folder")?.to_path_buf(),
        Some(f) => f.to_path_buf(),
        None => home.root.clone(),
    };
    let choose = || cachesize::choose_cache(&home.root, folder.map(|_| to.as_path()));
    let native = (home.native_cache(), if folder.is_some() { to.join(NATIVE_CACHE_FOLDER) } else { cachesize::native_own_cache(&home.root) });
    let all: Vec<(PathBuf, PathBuf)> = BOTH.iter().map(|n| (from.join(n), to.join(n))).chain([native]).filter(|(a, b)| a != b).collect();
    if all.iter().any(|(a, b)| to.starts_with(a) || a.starts_with(b)) {
        return Err("cache_folder".into());
    }
    // Where a cache is there already, that one is used, and the present one stays where it is.
    let moving: Vec<(PathBuf, PathBuf)> = all.into_iter().filter(|(a, b)| real(a) && holds(a) && !holds(b)).collect();
    let bytes: u64 = moving.iter().map(|(a, _)| storage::measure(a).0).sum();
    let mut renamed = Vec::new();
    let mut copied = Vec::new();
    let mut moved = Ok(());
    for (a, b) in &moving {
        let _ = std::fs::remove_dir(b);
        if std::fs::rename(a, b).is_ok() {
            renamed.push((a, b));
            continue;
        }
        // Another drive: copied whole first, under another name, or a copy cut short would pass for the cache.
        let part = b.with_extension("moving");
        let _ = std::fs::remove_dir_all(&part);
        if copied.is_empty() && gpu::free_gb(&to).is_some_and(|free| free < (bytes >> 30) + LEFT_FREE_GB) {
            moved = Err(format!("cache_room:{}", (bytes >> 30) + LEFT_FREE_GB));
            break;
        }
        copied.push((a, b));
        if let Err(e) = copy(a, &part).and_then(|()| name(&part, b)) {
            let _ = std::fs::remove_dir_all(&part);
            moved = Err(format!("cache_move:{e}"));
            break;
        }
    }
    if let Err(e) = moved.and_then(|()| choose()) {
        for (a, b) in renamed {
            let _ = std::fs::rename(b, a);
        }
        for (_, b) in copied {
            let _ = std::fs::remove_dir_all(b);
        }
        return Err(e);
    }
    // They are in use at their new place already; what is left of the old ones is only room taken.
    for (a, _) in copied {
        std::fs::remove_dir_all(a).map_err(|_| format!("cache_left:{}", a.display()))?;
    }
    Ok(bytes)
}

/// Gives a whole copy its name. An antivirus may have one of the new files open for a moment, and then Windows refuses.
pub(crate) fn name(part: &Path, to: &Path) -> std::io::Result<()> {
    for _ in 0..20 {
        if std::fs::rename(part, to).is_ok() {
            return Ok(());
        }
        std::thread::sleep(std::time::Duration::from_millis(250));
    }
    std::fs::rename(part, to)
}

fn copy(from: &Path, to: &Path) -> std::io::Result<()> {
    std::fs::create_dir_all(to)?;
    for e in std::fs::read_dir(from)? {
        let e = e?;
        let (kind, there) = (e.file_type()?, to.join(e.file_name()));
        if kind.is_symlink() {
            continue;
        } else if kind.is_dir() {
            copy(&e.path(), &there)?;
        } else if std::fs::copy(e.path(), &there)? != e.metadata()?.len() {
            return Err(std::io::Error::other("a file changed while it was copied"));
        }
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::home::scratch::Scratch;

    /// The settings with an engine of the earlier kind chosen, or a later one.
    fn chosen(home: &Home, tag: &str) -> Config {
        put(&home.versions().join(tag).join(crate::home::ENGINE_EXE), "x");
        Config { selected: tag.into(), ..Config::default() }
    }
    fn put(path: &Path, text: &str) {
        std::fs::create_dir_all(path.parent().unwrap()).unwrap();
        std::fs::write(path, text).unwrap();
    }
    fn filled(home: &Home) -> PathBuf {
        let cache = home.cache();
        put(&cache.join("shaders").join("a.pack"), "123");
        put(&cache.join("pipelines").join("b.bin"), "12");
        put(&cache.join("dstorage").join("c.bin"), "1234567");
        put(&cache.join("suspect-prepared.json"), "{}");
        put(&home.data().join("saves").join("mine"), "story");
        cache
    }

    #[test]
    fn should_clear_the_shaders_and_leave_the_games_data() {
        let s = Scratch::new("shader-cache");
        let cfg = chosen(&s.0, "v1.2.0");
        assert_eq!((state(&s.0, &cfg).bytes, clear(&s.0, &cfg, "shaders").unwrap()), (0, 0));
        let cache = filled(&s.0);
        let now = state(&s.0, &cfg);
        assert_eq!((now.bytes, now.files, now.chosen, now.left), (14, 4, false, None));
        assert_eq!(now.parts, [Part { name: "shaders", bytes: 5 }, Part { name: "game_data", bytes: 7 }]);
        assert_eq!(clear(&s.0, &cfg, "shaders").unwrap(), 5);
        assert!(!cache.join("shaders").exists() && cache.join("dstorage").join("c.bin").is_file());
        assert!(!cache.join(engine::MARKS).exists(), "they are to be prepared again");
        assert_eq!(clear(&s.0, &cfg, "all").unwrap(), 7);
        assert!(!cache.exists() && s.0.data().join("saves").join("mine").is_file());
        for other in ["", "data", "..", "saves"] {
            assert_eq!(clear(&s.0, &cfg, other).unwrap_err(), "unknown");
        }
    }

    /// The cache of the engine chosen is the one shown and cleared; both go to the folder chosen.
    #[test]
    fn should_work_on_the_cache_of_the_engine_chosen_and_move_both() {
        let s = Scratch::new("shader-cache-both");
        let (old, new) = (chosen(&s.0, "v1.2.0"), chosen(&s.0, "v2.0.0"));
        filled(&s.0);
        put(&s.0.root.join(TOML_CACHE_FOLDER).join("shaders").join("n.pack"), "12345678");
        assert_eq!((state(&s.0, &old).bytes, state(&s.0, &new).bytes), (14, 8));
        let other = s.0.root.join("other drive");
        std::fs::create_dir_all(&other).unwrap();
        assert_eq!(relocate(&s.0, Some(&other)).unwrap(), 22);
        for name in BOTH {
            assert!(other.join(name).join("shaders").is_dir() && !s.0.root.join(name).exists(), "{name}");
        }
        assert!(state(&s.0, &new).path.starts_with(&other.display().to_string()) && state(&s.0, &new).left.is_none());
        assert_eq!(clear(&s.0, &new, "all").unwrap(), 8);
        assert_eq!(state(&s.0, &old).bytes, 14, "the other engines' stays");
        // Each of the two that is left behind is told of.
        put(&s.0.root.join(TOML_CACHE_FOLDER).join("shaders").join("n.pack"), "123");
        put(&s.0.root.join(CACHE_FOLDER).join("shaders").join("o.pack"), "12");
        assert_eq!(state(&s.0, &new).left, Some(5));
        assert_eq!(relocate(&s.0, Some(&other.join(TOML_CACHE_FOLDER))).unwrap_err(), "cache_folder", "a cache that was cleared is no folder to choose");
    }

    /// Native's goes with the others, and one from before the choice counted for it is used where it is until it is moved.
    #[test]
    fn should_move_natives_cache_with_the_others() {
        let s = Scratch::new("shader-cache-native");
        let home = &s.0;
        put(&home.root.join("built.exe"), "MZ");
        crate::native::install(home, &home.root.join("built.exe"), "v3.1.1").unwrap();
        let cfg = Config { engine: crate::native::NATIVE.into(), ..Config::default() };
        let own = cachesize::native_own_cache(&home.root);
        let other = home.root.join("other drive");
        std::fs::create_dir_all(&other).unwrap();
        let there = other.join(NATIVE_CACHE_FOLDER);
        put(&own.join("pipelines").join("p.bin"), "12345");
        filled(home);
        assert_eq!((state(home, &cfg).path, state(home, &cfg).bytes), (own.display().to_string(), 5));

        // Chosen by a launcher that left Native's where it was: still the one in use, and no leftover to delete.
        cachesize::choose_cache(&home.root, Some(&other)).unwrap();
        let now = state(home, &cfg);
        assert_eq!((now.path, now.bytes, now.left), (own.display().to_string(), 5, Some(14)), "what is left is Classic's alone");
        clear(home, &cfg, "left").unwrap();
        assert!(own.join("pipelines").join("p.bin").is_file(), "the one in use is not cleared as a leftover");
        // The same folder chosen again takes it in.
        assert_eq!(relocate(home, Some(&other)).unwrap(), 5);
        assert!(there.join("pipelines").join("p.bin").is_file() && !own.exists());
        assert_eq!((state(home, &cfg).path, state(home, &cfg).left), (there.display().to_string(), None));
        assert_eq!(relocate(home, Some(&there)).unwrap(), 0, "Native's cache itself picked: the folder it is in");
        assert_eq!(relocate(home, Some(&there.join("pipelines"))).unwrap_err(), "cache_folder", "not inside itself");

        // One left behind is told of, and cleared apart from the one in use; and back to its own folder.
        put(&own.join("pipelines").join("old.bin"), "123");
        assert_eq!((state(home, &cfg).bytes, state(home, &cfg).left), (5, Some(3)));
        assert_eq!(clear(home, &cfg, "left").unwrap(), 3);
        assert_eq!(relocate(home, None).unwrap(), 5);
        assert!(own.join("pipelines").join("p.bin").is_file() && !there.exists() && home.native_cache() == own);
        assert_eq!(clear(home, &cfg, "all").unwrap(), 5);
        assert!(!own.exists());
        // Another folder, with nothing made yet: the next start makes it there.
        relocate(home, Some(&other)).unwrap();
        assert_eq!(home.native_cache(), there);
        put(&there.join("pipelines").join("p.bin"), "12");
        assert_eq!(clear(home, &cfg, "all").unwrap(), 2, "also in the folder chosen");
    }

    /// Native's cache in both places, as on a second drive that was used before: the one of the folder chosen is used, and
    /// neither takes anything from the other or loses anything, there and back.
    #[test]
    fn should_keep_both_of_natives_caches_where_each_place_has_one() {
        let s = Scratch::new("shader-cache-native-both");
        let home = &s.0;
        put(&home.root.join("built.exe"), "MZ");
        crate::native::install(home, &home.root.join("built.exe"), "v3.2.0").unwrap();
        let cfg = Config { engine: crate::native::NATIVE.into(), ..Config::default() };
        let own = cachesize::native_own_cache(&home.root);
        let other = home.root.join("other drive");
        let there = other.join(NATIVE_CACHE_FOLDER);
        // One file has the same name in both, with other contents; the chosen place has a part of a cache only.
        let files = [
            (own.join("pipelines").join("same.bin"), "from the old one"),
            (own.join("pipelines").join("old.bin"), "old"),
            (own.join("shaders").join("old.pack"), "older"),
            (there.join("pipelines").join("same.bin"), "from the new"),
            (there.join("pipelines").join("new.bin"), "new"),
        ];
        for (path, text) in &files {
            put(path, text);
        }
        let whole = |when: &str| {
            for (path, text) in &files {
                assert_eq!(std::fs::read_to_string(path).ok().as_deref(), Some(*text), "{when}: {}", path.display());
            }
            let count = storage::measure(&own).1 + storage::measure(&there).1;
            assert_eq!(count, files.len() as u64, "{when}: nothing was added to either");
        };
        assert_eq!(home.native_cache(), own);
        // There, the same again (which takes in an old one only where there is none), back, and there once more.
        for (folder, used, left) in [(Some(&other), &there, Some(24)), (Some(&other), &there, Some(24)), (None, &own, None), (Some(&other), &there, Some(24))] {
            let when = format!("{folder:?}");
            assert_eq!(relocate(home, folder.map(PathBuf::as_path)).unwrap(), 0, "{when}: nothing is moved");
            assert_eq!(home.native_cache(), *used, "{when}");
            assert_eq!((state(home, &cfg).path, state(home, &cfg).left), (used.display().to_string(), left), "{when}");
            whole(&when);
        }
        // Only the player's word clears the old one, and the one in use stays whole.
        assert_eq!(clear(home, &cfg, "left").unwrap(), 24);
        assert!(!own.exists());
        for (path, text) in &files[3..] {
            assert_eq!(std::fs::read_to_string(path).unwrap(), *text);
        }
    }

    #[test]
    fn should_move_what_it_holds_and_come_back() {
        let s = Scratch::new("shader-cache-move");
        let cfg = Config::default();
        let own = filled(&s.0);
        let other = s.0.root.join("other drive");
        std::fs::create_dir_all(&other).unwrap();
        assert_eq!(relocate(&s.0, Some(&other)).unwrap(), 14);
        assert_eq!(s.0.cache(), other.join(CACHE_FOLDER));
        assert!(!own.exists() && s.0.cache().join("shaders").join("a.pack").is_file());
        assert!(state(&s.0, &cfg).chosen);
        assert_eq!(relocate(&s.0, None).unwrap(), 14);
        assert!(s.0.cache() == own && own.join("dstorage").join("c.bin").is_file());
        assert!(!state(&s.0, &cfg).chosen);
        for bad in [s.0.root.join("missing"), PathBuf::from("relative")] {
            assert_eq!(relocate(&s.0, Some(&bad)).unwrap_err(), "cache_folder");
        }
        assert_eq!(relocate(&s.0, Some(&own.join("shaders"))).unwrap_err(), "cache_folder", "not inside itself");
        assert_eq!(state(&s.0, &cfg).bytes, 14, "nothing was lost");
    }

    #[test]
    fn should_use_a_cache_that_is_there_and_clear_the_one_left() {
        let s = Scratch::new("shader-cache-left");
        let cfg = Config::default();
        let own = filled(&s.0);
        let other = s.0.root.join("other");
        put(&other.join(CACHE_FOLDER).join("shaders").join("d.pack"), "1");
        assert_eq!(relocate(&s.0, Some(&other)).unwrap(), 0);
        let now = state(&s.0, &cfg);
        assert_eq!((now.bytes, now.left), (1, Some(14)));
        assert_eq!(clear(&s.0, &cfg, "left").unwrap(), 14);
        assert!(!own.exists() && state(&s.0, &cfg).left.is_none() && state(&s.0, &cfg).bytes == 1);
    }

    /// To another drive it is copied, and has the cache's name only once it is whole.
    #[test]
    fn should_not_take_a_copy_cut_short_for_the_cache() {
        use std::os::windows::fs::OpenOptionsExt;
        let s = Scratch::new("shader-cache-cut");
        let (own, other) = (filled(&s.0), s.0.root.join("other drive"));
        let part = other.join("suspect-cache.moving");
        put(&part.join("shaders").join("half.pack"), "1");
        // A folder with a file open in it cannot be renamed, like one that goes to another drive.
        let open = |share: u32| std::fs::OpenOptions::new().read(true).share_mode(share).open(own.join("shaders").join("a.pack")).unwrap();
        let alone = open(0);
        assert!(relocate(&s.0, Some(&other)).unwrap_err().starts_with("cache_move:"));
        assert!(!other.join(CACHE_FOLDER).exists() && !part.exists() && s.0.cache() == own);
        drop(alone);
        put(&part.join("shaders").join("half.pack"), "1");
        let read = open(1);
        assert!(relocate(&s.0, Some(&other)).unwrap_err().starts_with("cache_left:"), "moved, with the old one still open");
        drop(read);
        assert_eq!((s.0.cache(), storage::measure(&s.0.cache()).0), (other.join(CACHE_FOLDER), 14));
        assert!(!part.exists() && !s.0.cache().join("shaders").join("half.pack").exists(), "nothing of the copy cut short");
    }

    #[test]
    fn should_copy_everything_between_drives() {
        let s = Scratch::new("shader-cache-copy");
        let (from, to) = (filled(&s.0), s.0.root.join("to"));
        copy(&from, &to).unwrap();
        assert_eq!(storage::measure(&from).0, storage::measure(&to).0);
        assert_eq!(std::fs::read_to_string(to.join("dstorage").join("c.bin")).unwrap(), "1234567");
    }
}
