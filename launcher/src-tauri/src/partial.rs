// SPDX-License-Identifier: GPL-3.0-or-later
//! The first release predates the standalone assets. Rebuild the two ZIPs
//! from five pinned ranges. The engine includes F2, licenses and shaders.
//! A reuse hit skips all five runtime libraries. No remote index is parsed.
use super::{sha256_file, Release, CANCEL};
use std::path::{Path, PathBuf};
use std::sync::atomic::Ordering;
use tokio::io::AsyncWriteExt;

const URL: &str = "https://github.com/DKSus17/Suspect/releases/download/v1.1.0/VIctory-Suspect-v1.1.0.zip";
const SOURCE_SIZE: u64 = 81_750_427;
const CORE: &[(u64,u64)] = &[(0, 41_656), (1_254_572, 12_230_108), (69_675_220, 81_730_303)];
const LIBS: &[(u64,u64)] = &[(41_656, 1_254_572), (12_230_108, 69_675_220)];
const INDEX: &[u8] = include_bytes!("../engine-core.idx");
const LIB_INDEX: &[u8] = include_bytes!("../engine-runtime.idx");
const DIGEST: &str = "89db3d9f6e05f832a0081085dbf3efae98ac9d4d8a8d93c07aebee67e7fa693e";
const LIB_DIGEST: &str = "c7666711f2722f485ebd3a9cf6cb9b0651f24b5ac0a4944521f26ff9f87f47b1";

fn body_size(spans: &[(u64,u64)]) -> u64 {
    spans.iter().map(|(a,b)| b-a).sum()
}

pub(super) fn matches(r: &Release) -> bool {
    r.tag == "v1.1.0" && r.version == "1.1.0" && r.url == URL
        && r.size == body_size(CORE) + INDEX.len() as u64 && r.sha256 == DIGEST
        && r.exe_sha256 == "6ff27fc28c5f268f1e5ef3a23a58f0a371c00d3f9244c2ea2db1ade19d1def06"
        && r.runtime.as_ref().is_some_and(|rt| rt.url == URL && rt.sha256 == LIB_DIGEST
            && rt.size == body_size(LIBS) + LIB_INDEX.len() as u64 && rt.files.len()==5)
}

fn interval(spans: &[(u64,u64)], mut have: u64) -> Option<(u64, u64)> {
    for &(start, end) in spans {
        if have < end-start { return Some((start+have, end-1)); }
        have -= end-start;
    }
    None
}

pub(super) async fn download(
    c: &reqwest::Client, r: &Release, part: &Path, done: &Path,
    say: &(dyn Fn(u64, u64) + Sync),
) -> Result<PathBuf, String> {
    fetch_part(c, r, part, done, say, false).await
}

pub(super) async fn download_runtime(
    c: &reqwest::Client, r: &Release, part: &Path, done: &Path,
    say: &(dyn Fn(u64, u64) + Sync),
) -> Result<PathBuf, String> {
    fetch_part(c, r, part, done, say, true).await
}

async fn fetch_part(
    c: &reqwest::Client, r: &Release, part: &Path, done: &Path,
    say: &(dyn Fn(u64, u64) + Sync), runtime: bool,
) -> Result<PathBuf, String> {
    if !matches(r) { return Err("download_wrong".into()); }
    let (spans, index, digest) = if runtime { (LIBS, LIB_INDEX, LIB_DIGEST) } else { (CORE, INDEX, DIGEST) };
    let body = body_size(spans);
    let size = body + index.len() as u64;
    let io = |e: std::io::Error| e.to_string();
    let mut file = tokio::fs::OpenOptions::new().create(true).append(true).open(part).await.map_err(io)?;
    let mut have = file.metadata().await.map_err(io)?.len();
    if have > body {
        // Only append our own complete directory, including after a power loss.
        have = if have <= size { body } else { 0 };
        file.set_len(have).await.map_err(io)?;
    }
    let mut retries = 0;
    while let Some((start, end)) = interval(spans, have) {
        if CANCEL.swap(false, Ordering::SeqCst) { return Err("cancelled".into()); }
        if retries >= 5 { return Err("offline".into()); }
        if retries > 0 { tokio::time::sleep(std::time::Duration::from_secs(1 << (retries - 1))).await; }
        retries += 1;
        let Ok(mut response) = c.get(URL)
            .header("Accept-Encoding", "identity")
            .header("Range", format!("bytes={start}-{end}"))
            .send().await else { continue };
        let expected = format!("bytes {start}-{end}/{SOURCE_SIZE}");
        // Never silently fall back to downloading the complete release.
        if response.status().as_u16() != 206 ||
            response.headers().get("Content-Range").and_then(|h| h.to_str().ok()) != Some(expected.as_str()) {
            return Err("range".into());
        }
        let mut left = end - start + 1;
        while let Ok(Some(bytes)) = response.chunk().await {
            if CANCEL.swap(false, Ordering::SeqCst) { return Err("cancelled".into()); }
            let n = bytes.len() as u64;
            if n > left { return Err("download_wrong".into()); }
            file.write_all(&bytes).await.map_err(io)?;
            left -= n;
            have += n;
            say(have, size);
        }
        file.flush().await.map_err(io)?;
        if left == 0 { retries = 0; }
    }
    file.write_all(index).await.map_err(io)?;
    file.flush().await.map_err(io)?;
    file.sync_all().await.map_err(io)?;
    drop(file);
    let path = part.to_owned();
    let sha = tokio::task::spawn_blocking(move || sha256_file(&path)).await.map_err(|e| e.to_string())??;
    if sha != digest {
        let _ = tokio::fs::remove_file(part).await;
        return Err("download_wrong".into());
    }
    if CANCEL.swap(false, Ordering::SeqCst) { return Err("cancelled".into()); }
    tokio::fs::rename(part, done).await.map_err(io)?;
    say(size, size);
    Ok(done.to_owned())
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn every_public_byte_is_preserved_once_and_resume_skips_reused_files() {
        let mut spans = [CORE, LIBS].concat();
        spans.sort_unstable();
        assert_eq!(spans[0].0, 0);
        for pair in spans.windows(2) {assert_eq!(pair[0].1,pair[1].0);}
        assert_eq!(interval(CORE,41_656), Some((1_254_572,12_230_107)));
        assert_eq!(interval(LIBS,1_212_916), Some((12_230_108,69_675_219)));
        assert_eq!(interval(CORE,body_size(CORE)), None);
        assert_eq!(body_size(CORE)+INDEX.len() as u64,23_092_029);
        assert_eq!(body_size(LIBS)+LIB_INDEX.len() as u64,58_658_420);
    }

    #[test]
    #[ignore = "online smoke test against the pinned public release"]
    fn public_core_install() {
        let r = super::super::own_engine().expect("public bootstrap");
        assert!(matches(&r) || super::super::release_address(&r, super::super::RELEASES, true));
        let root = std::env::temp_dir().join(format!("vs-core-{}-{}",std::process::id(),crate::home::now()));
        std::fs::create_dir(&root).unwrap();
        let home = crate::home::Home { root: root.clone() };
        let package = tauri::async_runtime::block_on(super::super::engine_package(&home, &r, &|_,_| {})).unwrap();
        let inst = super::super::install_package(&home, &package, &r, "official").unwrap();
        assert_eq!(inst.tag, r.tag);
        assert!(inst.missing.is_empty(), "missing required runtime");
        let folder = home.versions().join(&r.tag);
        assert!(crate::mods::adds(&root.join("empty"), &folder));
        for (rel,hash) in &r.runtime.as_ref().unwrap().files {
            assert_eq!(sha256_file(&folder.join(rel)).unwrap(),*hash);
        }
        assert_eq!(sha256_file(&folder.join("victory-suspect.exe")).unwrap(), r.exe_sha256);
        std::fs::remove_dir_all(&root).unwrap();
    }
}
