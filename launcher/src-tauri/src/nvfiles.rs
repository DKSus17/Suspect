// SPDX-License-Identifier: GPL-3.0-or-later
//! NVIDIA's own files a version needs for DLSS, Reflex and Frame Generation (`<version>\dlss` and
//! `<version>\streamline`, where the engine looks).
//! They are NVIDIA's, under its licences, not the GPL. Since 2.2.1 the engine's package brings them, unmodified. For
//! a version without them the player gives them from a place on this PC (NVIDIA's Streamline SDK
//! ZIP, or another installation already accepted), and only the pinned files are taken, each by
//! its size and SHA-256. Nothing is downloaded.

use crate::dialect::{self, Dialect};
use crate::home::Home;
use serde::Serialize;
use sha2::{Digest, Sha256};
use std::io::Read;
use std::path::{Path, PathBuf};

pub mod find;

pub struct Pinned {
    /// Its name in the SDK ZIP.
    pub entry: &'static str,
    /// Its place in a version's folder.
    pub name: &'static str,
    pub size: u64,
    pub sha256: &'static str,
}

const fn pin(entry: &'static str, name: &'static str, size: u64, sha256: &'static str) -> Pinned {
    Pinned { entry, name, size, sha256 }
}

/// NVIDIA's own release page of the SDK whose files are pinned in [`FILES`] (as in the public
/// README). The launcher only opens it in the player's browser when they ask; it downloads nothing.
pub const SDK_PAGE: &str = "https://github.com/NVIDIA-RTX/Streamline/releases/tag/v2.14.16";

/// NVIDIA Streamline SDK 2.14.16 (`streamline-2.14.16.zip`) and the DLSS files in it.
pub const FILES: &[Pinned] = &[
    pin("bin/x64/nvngx_dlss.dll", "dlss/nvngx_dlss.dll", 58_956_912, "d00b5b0ab29c3ca101b70c3a5ecb3a01b7ef33766a3383a28a18623083e6123e"),
    pin("bin/x64/nvngx_dlssg.dll", "streamline/nvngx_dlssg.dll", 7_506_544, "8d59d49b36410dd6b62fef2503a5871d347415bd85d943fa0848563a95dd50c7"),
    pin("bin/x64/sl.interposer.dll", "streamline/sl.interposer.dll", 652_928, "b1d7395aebd7b9722841d64dcf7433680020b6a8e421f851c16d5ba0c2182edf"),
    pin("bin/x64/sl.common.dll", "streamline/sl.common.dll", 843_904, "38eea3b4209afc455636ea372b5933d65fcc13becec6c84d101dcfc4d8648f75"),
    pin("bin/x64/sl.dlss.dll", "streamline/sl.dlss.dll", 422_016, "18871eea87c90345da97d8109faa81ea7d5840e8d99b51b55b0e46cfa177f84e"),
    pin("bin/x64/sl.dlss_g.dll", "streamline/sl.dlss_g.dll", 637_056, "3ed9538df724993bea8a050195a6a78b9c8c8a566d5b05ade477aab3c390e90f"),
    pin("bin/x64/sl.reflex.dll", "streamline/sl.reflex.dll", 388_736, "443577e869352436ff7ec8f4d9c90418d3e95368436ce219261e0f4f07a38122"),
    pin("bin/x64/sl.pcl.dll", "streamline/sl.pcl.dll", 360_064, "5698c38e722318681f215c9fe68e45b9bedd51378acc699d8eee26e961e57770"),
    pin("bin/x64/nvngx_dlss.license.txt", "dlss/nvngx_dlss.license.txt", 26_727, "3027f23ca5a46dd9cb8183fbd522983a86f64d7daac5982912bf9f214671f294"),
    pin("license.txt", "streamline/license.txt", 1_591, "7b6f23e7d6f3ad6292f9308d2b42cdc3d82ae4e9b2abb55f230279d83bedd43d"),
    pin("bin/x64/reflex.license.txt", "streamline/reflex.license.txt", 20_504, "ebf83c07fb3b2939908c3795d887afde3161c89a28ba391724efc784ce1bdabe"),
    pin("bin/x64/nvngx_dlssd.dll", "dlss/nvngx_dlssd.dll", 48_343_664, "b49435ae346f227feafe7bbe937d88277ea0ee7323975ec06488f377fdb46cee"),
];

/// NVIDIA's files no version needs, taken like the others (by size and SHA-256) when the place
/// given has them, and never counted as missing. The owner gave these copies, signed by NVIDIA
/// Corporation; the engine checks that signature again before it uses them.
pub const EXTRA: &[Pinned] = &[
    // DLSS 5 (neural rendering) model 310.9.16.0, not in the Streamline SDK.
    pin("nvngx_dlssnr.dll", "dlss/nvngx_dlssnr.dll", 266_424_944, "2bc19bc09a7b89dd44f73e2ac0108fcc586e2154bdd0830f242f4f040e28789f"),
];

#[derive(Serialize, Debug, Default, PartialEq)]
pub struct State {
    pub present: usize,
    pub total: usize,
    pub missing: Vec<&'static str>,
    /// The DLSS 5 model is where the engine looks ([`neural_model`]).
    pub model: bool,
}

fn there(version: &Path, p: &Pinned) -> bool {
    std::fs::metadata(version.join(p.name)).is_ok_and(|m| m.len() == p.size)
}

/// By name and size (the SHA-256 was checked when they were put there).
pub fn state(version: &Path) -> State {
    let missing: Vec<&str> = FILES.iter().filter(|p| !there(version, p)).map(|p| p.name).collect();
    State { present: FILES.len() - missing.len(), total: FILES.len(), missing, model: neural_model(version) }
}

/// NVIDIA's DLSS 5 model, which the Streamline SDK does not bring; the engine's package does since 2.2.1. An engine up to
/// 2.0.0-beta looks for it beside its program and in `dlss`, a later one in the folder of its number
/// format ([`MODEL_FOLDERS`]); both use it only when NVIDIA's signature on it is valid, which they check
/// themselves at start.
pub const NEURAL_MODEL: &str = "nvngx_dlssnr.dll";
/// Where a later engine looks. The pinned model is the one for RTX 50 (`fp8`); the other RTX cards need a
/// build in `fp16` that this launcher does not know.
const MODEL_FOLDERS: [&str; 3] = ["dlssnr/fp8", "dlssnr/fp16", "dlssnr/standard"];
/// Where a later engine looks for the openNR build of the model, which RTX 20, 30 and 40 need (`nr/opennr.rs` of its
/// `suspect-gpu`). The player brings it; the engine checks it by its SHA-256.
pub const OPENNR_FOLDER: &str = "dlss-nr-compat";
/// The one openNR build the engine accepts (310.9.16; `nr/opennr/digest.rs` of its `suspect-gpu`, which a test here
/// reads). It has the name of NVIDIA's own model and is another file: no one's signature is on it, so its SHA-256
/// is all that says what it is. This project ships none; the player's own copy is taken by this pin ([`find`]).
pub const OPENNR: Pinned = pin(NEURAL_MODEL, "dlss-nr-compat/nvngx_dlssnr.dll", 276_162_560, "cdfa6c1ec784867182164c7836f324f087b5c9f374d0c9fe46f54999feabf3ed");

/// Whether a version has the DLSS 5 model where the engine looks. Only its presence is seen here.
pub fn neural_model(version: &Path) -> bool {
    let folders: &[&str] = if dialect::of(&crate::engine::noted(version)) == Dialect::Toml { &MODEL_FOLDERS } else { &["dlss", ""] };
    folders.iter().any(|f| version.join(f).join(NEURAL_MODEL).is_file())
}

/// Whether a version has a file of the size of the openNR build where a later engine looks (its SHA-256 is checked
/// when it is put there by [`find`], and by the engine at each start).
pub fn open_model(version: &Path) -> bool {
    there(version, &OPENNR)
}

/// Puts the pinned model where a later engine looks for it: the same file under a second name, or a copy where
/// the drive has no such names.
pub fn place_model(version: &Path) -> Result<(), String> {
    place_pin(version, &EXTRA[0]).map_err(|e| e.to_string())
}

fn place_pin(version: &Path, p: &Pinned) -> std::io::Result<()> {
    let (from, to) = (version.join(p.name), version.join(MODEL_FOLDERS[0]).join(NEURAL_MODEL));
    if dialect::of(&crate::engine::noted(version)) != Dialect::Toml || to.exists() || !there(version, p) {
        return Ok(());
    }
    second_name(&from, &to)
}

/// The same file under a second name, or a whole copy where the drive has no such names.
fn second_name(from: &Path, to: &Path) -> std::io::Result<()> {
    std::fs::create_dir_all(to.parent().unwrap_or(to))?;
    if std::fs::hard_link(from, to).is_ok() {
        return Ok(());
    }
    let part = to.with_extension("part");
    let copied = std::fs::copy(from, &part).and_then(|_| std::fs::rename(&part, to));
    if copied.is_err() {
        let _ = std::fs::remove_file(part);
    }
    copied
}

/// Where the pinned files can be read: a ZIP, or folders.
pub enum From {
    Zip(PathBuf),
    Folders(Vec<PathBuf>),
}

fn read(from: &From, p: &Pinned) -> Option<Vec<u8>> {
    let good = |b: Vec<u8>| (b.len() as u64 == p.size && hex::encode(Sha256::digest(&b)) == p.sha256).then_some(b);
    match from {
        From::Zip(z) => {
            let mut zip = zip::ZipArchive::new(std::fs::File::open(z).ok()?).ok()?;
            let at = (0..zip.len()).find(|&i| zip.by_index_raw(i).is_ok_and(|f| f.size() == p.size && (f.name() == p.entry || f.name().ends_with(&format!("/{}", p.entry)) || f.name() == p.name)))?;
            let mut bytes = Vec::with_capacity(p.size as usize);
            zip.by_index(at).ok()?.take(p.size + 1).read_to_end(&mut bytes).ok()?;
            good(bytes)
        }
        From::Folders(dirs) => dirs.iter().flat_map(|d| [d.join(p.name), d.join(p.entry), d.join(p.entry.rsplit('/').next().unwrap_or(p.entry))]).find_map(|f| {
            std::fs::metadata(&f).ok().filter(|m| m.len() == p.size)?;
            good(std::fs::read(f).ok()?)
        }),
    }
}

/// Puts the pinned files that `from` has into the version's folder ([`FILES`], then [`EXTRA`]).
/// Copied, never moved.
pub fn put(version: &Path, from: &From) -> Result<State, String> {
    // An explicit re-import also repairs damaged files of the correct length.
    // Keep this verification out of the normal boot and frame paths.
    for p in FILES.iter().chain(EXTRA) {
        install_pin(version, from, p, true)?;
    }
    let s = state(version);
    if s.present == 0 && !EXTRA.iter().any(|p| there(version, p)) {
        return Err("nv_none".into());
    }
    Ok(s)
}

fn install_pin(version: &Path, from: &From, p: &Pinned, repair: bool) -> Result<(), String> {
    let dest = version.join(p.name);
    let exists = there(version, p);
    if exists && (!repair || crate::update::sha256_file(&dest).is_ok_and(|hash| hash == p.sha256)) {
        return Ok(());
    }
    if let Some(bytes) = read(from, p) {
        crate::home::write_atomic(&dest, &bytes)?;
    } else if exists && FILES.iter().any(|file| file.name == p.name) {
        return Err("nv_none".into());
    }
    Ok(())
}

/// Every installed version gets the files another one already has.
pub fn share(home: &Home, version: &Path) {
    share_pins(home, version, FILES, EXTRA);
}

fn share_pins(home: &Home, version: &Path, files: &[Pinned], extra: &[Pinned]) {
    let mut others: Vec<PathBuf> = std::fs::read_dir(home.versions()).into_iter().flatten().flatten().map(|e| e.path()).filter(|p| p != version).collect();
    others.sort_by_cached_key(|dir| std::cmp::Reverse(crate::engine::version_key(&crate::engine::noted(dir).version)));
    if dialect::of(&crate::engine::noted(version)) == Dialect::Toml {
        share_models(&others, version);
    }
    if files.iter().chain(extra).all(|p| there(version, p)) {
        return;
    }
    let from = From::Folders(others);
    for p in files.iter().chain(extra) {
        let _ = install_pin(version, &from, p, false);
    }
    // The model taken now is where a later engine looks at once, not only from the next start of the game.
    if let Some(model) = extra.first() {
        let _ = place_pin(version, model);
    }
}

/// The DLSS 5 models the player put in another version, of the first that has each: no download brings them, and the new
/// engine would start without DLSS 5. The engine checks them itself.
fn share_models(others: &[PathBuf], version: &Path) {
    for folder in MODEL_FOLDERS.into_iter().chain([OPENNR_FOLDER]) {
        let at = |dir: &Path| dir.join(folder).join(NEURAL_MODEL);
        let to = at(version);
        if let Some(from) = others.iter().map(|dir| at(dir)).find(|file| file.is_file()).filter(|_| !to.exists()) {
            let _ = second_name(&from, &to);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn reimport_repairs_same_length_damage_only_from_a_matching_source() {
        let s = crate::home::scratch::Scratch::new("nvfiles-repair");
        let version = s.0.root.join("v");
        let from = s.0.root.join("sdk");
        std::fs::create_dir_all(&from).unwrap();
        std::fs::create_dir_all(version.join("dlss")).unwrap();
        let p = pin("sample.bin", "dlss/sample.bin", 3, "ba7816bf8f01cfea414140de5dae2223b00361a396177a9cb410ff61f20015ad");
        let dest = version.join(p.name);
        std::fs::write(&dest, b"bad").unwrap();
        let source = From::Folders(vec![from.clone()]);
        std::fs::write(from.join(p.entry), b"xyz").unwrap();
        install_pin(&version, &source, &p, true).unwrap();
        assert_eq!(std::fs::read(&dest).unwrap(), b"bad");
        std::fs::write(from.join(p.entry), b"abc").unwrap();
        install_pin(&version, &source, &p, true).unwrap();
        assert_eq!(std::fs::read(&dest).unwrap(), b"abc");
    }

    #[test]
    fn should_see_the_dlss_5_model_where_the_engine_looks() {
        let s = crate::home::scratch::Scratch::new("nvfiles-nr");
        let version = s.0.root.join("v");
        std::fs::create_dir_all(version.join("dlss")).unwrap();
        assert!(!neural_model(&version));
        std::fs::write(version.join("streamline").with_file_name(NEURAL_MODEL).with_extension("txt"), "x").unwrap();
        assert!(!neural_model(&version), "another name");
        std::fs::write(version.join("dlss").join(NEURAL_MODEL), "x").unwrap();
        assert!(neural_model(&version));
        std::fs::remove_file(version.join("dlss").join(NEURAL_MODEL)).unwrap();
        std::fs::write(version.join(NEURAL_MODEL), "x").unwrap();
        assert!(neural_model(&version), "beside the engine");
        // A later engine has a folder for each number format, and is given the pinned file there.
        let later = s.0.root.join("v2.0.0");
        let model = &EXTRA[0];
        std::fs::create_dir_all(later.join("dlss")).unwrap();
        std::fs::File::create(later.join(model.name)).unwrap().set_len(model.size).unwrap();
        assert!(!neural_model(&later), "not where it looks");
        place_model(&later).unwrap();
        assert!(neural_model(&later) && later.join("dlssnr/fp8").join(NEURAL_MODEL).is_file());
        place_model(&version).unwrap();
        assert!(!version.join("dlssnr").exists(), "an earlier engine is left as it is");
        assert!(!FILES.iter().any(|p| p.name.ends_with(NEURAL_MODEL)), "not one of the SDK's");
    }

    #[test]
    fn should_look_for_the_opennr_build_where_the_engine_does() {
        let source = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../engine/crates/suspect-gpu/src/nr/opennr.rs");
        assert!(std::fs::read_to_string(source).unwrap().contains(&format!("pub const FOLDER: &str = \"{OPENNR_FOLDER}\";")));
        let s = crate::home::scratch::Scratch::new("nvfiles-open");
        let version = s.0.root.join("v2.1.0");
        std::fs::create_dir_all(version.join(OPENNR_FOLDER)).unwrap();
        assert!(!open_model(&version));
        std::fs::write(version.join(OPENNR_FOLDER).join(NEURAL_MODEL), "x").unwrap();
        assert!(!open_model(&version), "a file of the name that cannot be the build");
        std::fs::File::create(version.join(OPENNR_FOLDER).join(NEURAL_MODEL)).unwrap().set_len(OPENNR.size).unwrap();
        assert!(open_model(&version) && !neural_model(&version), "not NVIDIA's own");
    }

    /// An engine of before keeps the pinned model in `dlss` alone. The new version that takes it has it where it looks
    /// at once: the page says so without a start of the game.
    #[test]
    fn a_new_version_has_the_pinned_model_of_an_engine_of_before_where_it_looks() {
        let s = crate::home::scratch::Scratch::new("nvfiles-carried-pin");
        let home = &s.0;
        let model = pin(NEURAL_MODEL, "dlss/nvngx_dlssnr.dll", 3, "ba7816bf8f01cfea414140de5dae2223b00361a396177a9cb410ff61f20015ad");
        let (before, new, bad) = (home.versions().join("v1.5.0"), home.versions().join("v2.1.0"), home.versions().join("v2.0.0"));
        for (dir, text) in [(&before, "abc"), (&bad, "abd")] {
            std::fs::create_dir_all(dir.join("dlss")).unwrap();
            std::fs::write(dir.join(model.name), text).unwrap();
        }
        std::fs::create_dir_all(&new).unwrap();
        for _ in 0..2 {
            share_pins(home, &new, &[], std::slice::from_ref(&model));
            assert_eq!(std::fs::read(new.join(model.name)).unwrap(), b"abc", "the one that is the pinned file, not the newer one that is not");
            assert_eq!(std::fs::read(new.join("dlssnr/fp8").join(NEURAL_MODEL)).unwrap(), b"abc");
            assert!(neural_model(&new));
        }
        assert_eq!(std::fs::read(before.join(model.name)).unwrap(), b"abc", "copied, not moved");
    }

    #[test]
    fn should_take_the_dlss_5_model_only_by_its_pin_and_never_count_it_missing() {
        let s = crate::home::scratch::Scratch::new("nvfiles-extra");
        let (version, from) = (s.0.root.join("v"), s.0.root.join("from"));
        std::fs::create_dir_all(&from).unwrap();
        let model = &EXTRA[0];
        assert_eq!((model.name, model.sha256.len()), ("dlss/nvngx_dlssnr.dll", 64));
        assert!(state(&version).missing.iter().all(|m| !m.ends_with(NEURAL_MODEL)), "not missing when absent");
        // The right name and size, other bytes: not taken.
        let f = std::fs::File::create(from.join(NEURAL_MODEL)).unwrap();
        f.set_len(model.size).unwrap();
        drop(f);
        assert_eq!(put(&version, &From::Folders(vec![from])).unwrap_err(), "nv_none");
        assert!(!state(&version).model);
    }

    /// An update of the engine is another folder: the model files the player put in the last one go with it.
    #[test]
    fn a_new_version_has_the_model_files_the_player_put_in_another() {
        let s = crate::home::scratch::Scratch::new("nvfiles-carried");
        let home = &s.0;
        let at = |tag: &str, folder: &str| home.versions().join(tag).join(folder).join(NEURAL_MODEL);
        let put = |tag: &str, folder: &str, text: &str| {
            std::fs::create_dir_all(home.versions().join(tag).join(folder)).unwrap();
            std::fs::write(at(tag, folder), text).unwrap();
        };
        put("v2.0.0", "dlss-nr-compat", "open, older");
        put("v2.0.0", "dlssnr/standard", "standard");
        put("v2.0.1", "dlss-nr-compat", "open");
        put("v2.0.1", "dlssnr/fp16", "half");
        put("v2.0.1", "dlssnr/fp8", "of the player");
        put("v2.1.0-beta", "dlssnr/fp16", "its own");
        std::fs::create_dir_all(home.versions().join("v1.5.0")).unwrap();
        let said = |tag: &str| ["dlss-nr-compat", "dlssnr/fp16", "dlssnr/standard", "dlssnr/fp8"].map(|folder| std::fs::read_to_string(at(tag, folder)).unwrap_or_default());
        for _ in 0..2 {
            share(home, &home.versions().join("v2.1.0-beta"));
            assert_eq!(said("v2.1.0-beta"), ["open", "its own", "standard", "of the player"], "of the newest that has it");
        }
        std::fs::remove_dir_all(home.versions().join("v2.0.1")).unwrap();
        assert_eq!(said("v2.1.0-beta")[0], "open", "it does not go with the version it came from");
        share(home, &home.versions().join("v1.5.0"));
        assert_eq!(said("v1.5.0"), [""; 4], "an engine of before looks elsewhere");
    }

    #[test]
    fn should_take_nothing_that_is_not_the_pinned_file() {
        let s = crate::home::scratch::Scratch::new("nvfiles");
        let (version, from) = (s.0.root.join("v"), s.0.root.join("from"));
        std::fs::create_dir_all(&from).unwrap();
        // The right name and size, other bytes.
        std::fs::write(from.join("license.txt"), vec![b'x'; 1_591]).unwrap();
        assert_eq!(put(&version, &From::Folders(vec![from])).unwrap_err(), "nv_none");
        assert_eq!(state(&version).present, 0);
        assert!(FILES.iter().all(|p| p.sha256.len() == 64));
    }
}
