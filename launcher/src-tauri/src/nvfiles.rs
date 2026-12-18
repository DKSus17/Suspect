// SPDX-License-Identifier: GPL-3.0-or-later
//! NVIDIA's own files a version needs for DLSS, Reflex and Frame Generation (`<version>\dlss` and
//! `<version>\streamline`, where the engine looks).
//! They are NVIDIA's, under its licence: this project ships none. The player gives them from a
//! place on this PC (NVIDIA's Streamline SDK ZIP, or another installation already accepted), and
//! only the pinned files are taken, each by its size and SHA-256. Nothing is downloaded.

use crate::home::Home;
use serde::Serialize;
use sha2::{Digest, Sha256};
use std::io::Read;
use std::path::{Path, PathBuf};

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

#[derive(Serialize, Debug, Default, PartialEq)]
pub struct State {
    pub present: usize,
    pub total: usize,
    pub missing: Vec<&'static str>,
}

/// By name and size (the SHA-256 was checked when they were put there).
pub fn state(version: &Path) -> State {
    let missing: Vec<&str> = FILES.iter().filter(|p| !std::fs::metadata(version.join(p.name)).is_ok_and(|m| m.len() == p.size)).map(|p| p.name).collect();
    State { present: FILES.len() - missing.len(), total: FILES.len(), missing }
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

/// Puts the pinned files that `from` has into the version's folder. Copied, never moved.
pub fn put(version: &Path, from: &From) -> Result<State, String> {
    for p in FILES {
        if std::fs::metadata(version.join(p.name)).is_ok_and(|m| m.len() == p.size) {
            continue;
        }
        if let Some(bytes) = read(from, p) {
            crate::home::write_atomic(&version.join(p.name), &bytes)?;
        }
    }
    let s = state(version);
    if s.present == 0 {
        return Err("nv_none".into());
    }
    Ok(s)
}

/// Every installed version gets the files another one already has.
pub fn share(home: &Home, version: &Path) {
    if state(version).missing.is_empty() {
        return;
    }
    let others: Vec<PathBuf> = std::fs::read_dir(home.versions()).into_iter().flatten().flatten().map(|e| e.path()).filter(|p| p != version).collect();
    let _ = put(version, &From::Folders(others));
}

#[cfg(test)]
mod tests {
    use super::*;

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
