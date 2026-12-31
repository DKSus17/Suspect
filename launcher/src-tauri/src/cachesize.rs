// SPDX-License-Identifier: GPL-3.0-or-later
//! Where the engine's cache is: `suspect-cache` in our own folder, or inside a folder the player
//! chose (a drive with more room). Never another edition's cache.

use crate::home::{CACHE_FOLDER, NATIVE_CACHE_FOLDER, TOML_CACHE_FOLDER};
use std::path::{Path, PathBuf};

pub(crate) const CACHE_CHOICE: &str = "cache-folder.txt";

pub fn engine_cache_in(root: &Path) -> PathBuf {
    custom_cache(root).unwrap_or_else(|| root.join(CACHE_FOLDER))
}

/// The cache of the engines after 2.0.0-beta, beside the earlier ones': the same folders inside, with other files.
pub fn toml_cache_in(root: &Path) -> PathBuf {
    engine_cache_in(root).with_file_name(TOML_CACHE_FOLDER)
}

/// SUSPECT NATIVE's cache in its own folder, where it is while the player chose none.
pub fn native_own_cache(root: &Path) -> PathBuf {
    root.join(crate::native::NATIVE).join("home").join("cache-next")
}

/// SUSPECT NATIVE's cache: beside the other engines' in the folder chosen, else in its own. One made in its own folder
/// before that choice counted for it stays in use there until it is moved (`tools/shader_cache.rs`): a start would
/// otherwise prepare everything again and leave the old one behind.
pub fn native_cache_in(root: &Path) -> PathBuf {
    let own = native_own_cache(root);
    match custom_cache(root).map(|c| c.with_file_name(NATIVE_CACHE_FOLDER)) {
        Some(chosen) if holds(&chosen) || !holds(&own) => chosen,
        _ => own,
    }
}

/// Whether there is something in `folder`.
pub(crate) fn holds(folder: &Path) -> bool {
    std::fs::read_dir(folder).is_ok_and(|mut d| d.next().is_some())
}

/// The `suspect-cache` folder inside the one chosen; `None` when not chosen, or its drive is gone.
pub fn custom_cache(root: &Path) -> Option<PathBuf> {
    let path = PathBuf::from(std::fs::read_to_string(root.join(CACHE_CHOICE)).ok()?.trim());
    (path.is_absolute() && path.file_name().is_some_and(|n| n == CACHE_FOLDER) && path.parent().is_some_and(Path::is_dir)).then_some(path)
}

/// Notes (or, with `None`, forgets) the folder the player chose for the engine's cache.
pub fn choose_cache(root: &Path, folder: Option<&Path>) -> Result<(), String> {
    let note = root.join(CACHE_CHOICE);
    let Some(folder) = folder else {
        return match std::fs::remove_file(&note) {
            Err(e) if e.kind() != std::io::ErrorKind::NotFound => Err(e.to_string()),
            _ => Ok(()),
        };
    };
    if !folder.is_absolute() || !folder.is_dir() {
        return Err("cache_missing".into());
    }
    let own = if folder.file_name().is_some_and(|n| n == CACHE_FOLDER) { folder.to_path_buf() } else { folder.join(CACHE_FOLDER) };
    std::fs::create_dir_all(&own).map_err(|e| format!("cache_write:{e}"))?;
    crate::home::write_atomic(&note, own.display().to_string().as_bytes())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_chosen_folder_gets_its_own_cache_and_can_be_forgotten() {
        let s = crate::home::scratch::Scratch::new("cache-choice");
        let (root, other) = (s.0.root.join("home"), s.0.root.join("other"));
        std::fs::create_dir_all(&other).unwrap();
        assert_eq!(engine_cache_in(&root), root.join(CACHE_FOLDER));
        choose_cache(&root, Some(&other)).unwrap();
        assert_eq!(engine_cache_in(&root), other.join(CACHE_FOLDER));
        choose_cache(&root, None).unwrap();
        choose_cache(&root, None).unwrap();
        assert_eq!(engine_cache_in(&root), root.join(CACHE_FOLDER));
        assert_eq!(choose_cache(&root, Some(&s.0.root.join("missing"))), Err("cache_missing".into()));
    }
}
