// SPDX-License-Identifier: GPL-3.0-or-later
// Signed release metadata is loaded from the latest GitHub release. Only this
// project's pinned components may be installed. See redirect_allowed for the
// strictly limited handoff to GitHub's release CDN.
//!
//! A manifest counts only when its signature is of a key built into the launcher, it has not
//! expired and it is not older than the last one seen (so an old one cannot be served again). A
//! download continues where it was cut and is used only with the signed size and SHA-256. An
//! engine is unpacked beside the others and never over one (to a version of the same program, its
//! package adds only the mod menu it brings); the launcher steps aside for its new file and comes
//! back if that one does not start.

use crate::engine::{self, Installed};
use crate::home::{self, Home, ENGINE_EXE};
use ed25519_dalek::{Signature, VerifyingKey};
use serde::{Deserialize, Serialize};
use sha2::{Digest, Sha256};
use std::collections::BTreeMap;
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicBool, Ordering};

#[path = "partial.rs"]
mod partial;
#[path = "component_runtime.rs"]
mod runtime;
pub use runtime::Runtime;
pub(crate) use runtime::{engine_package, install_package, runtime_bytes, runtime_installed};

pub const BASE: &str = "https://github.com/DKSus17/Suspect/releases/latest/download/";
pub const PROJECT: &str = "victory-suspect";
/// Where the project publishes its releases.
pub const RELEASES: &str = "https://github.com/DKSus17/Suspect/releases/download/";
/// The engine this launcher came out with. It needs no manifest: its size and SHA-256 are in the program.
const ENGINE: &str = include_str!("../engine-release.json");
/// The public keys (hex, one a line, `#` comments). Empty until the publisher makes theirs.
const KEYS: &str = include_str!("../update-keys.txt");
const MANIFEST_MOST: u64 = 1 << 20;
const DOWNLOAD_MOST: u64 = 4 << 30;

#[derive(Serialize, Deserialize, Clone, Debug, Default, PartialEq)]
pub struct Release {
    pub version: String,
    pub tag: String,
    pub url: String,
    pub size: u64,
    pub sha256: String,
    /// An engine ZIP's program.
    #[serde(default)]
    pub exe_sha256: String,
    #[serde(default)]
    pub min_launcher: String,
    #[serde(default)]
    pub notes: BTreeMap<String, String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub runtime: Option<Runtime>,
}

#[derive(Serialize, Deserialize, Clone, Debug, Default, PartialEq)]
pub struct News {
    pub id: String,
    pub date: String,
    pub title: BTreeMap<String, String>,
    #[serde(default)]
    pub body: BTreeMap<String, String>,
}

#[derive(Serialize, Deserialize, Clone, Debug, Default, PartialEq)]
pub struct Manifest {
    pub schema: u32,
    pub project: String,
    pub channel: String,
    /// Grows with every manifest published in the channel.
    pub serial: u64,
    /// Seconds since 1970 after which it no longer counts.
    pub expires: u64,
    #[serde(default)]
    pub launcher: Option<Release>,
    #[serde(default)]
    pub engines: Vec<Release>,
    #[serde(default)]
    pub news: Vec<News>,
    #[serde(default)]
    pub links: BTreeMap<String, String>,
}

pub fn keys(text: &str) -> Vec<VerifyingKey> {
    text.lines()
        .map(str::trim)
        .filter(|l| !l.is_empty() && !l.starts_with('#'))
        .filter_map(|l| VerifyingKey::from_bytes(&hex::decode(l).ok()?.try_into().ok()?).ok())
        .collect()
}

/// Whether updates can work at all in this build.
pub fn configured() -> bool {
    !keys(KEYS).is_empty()
}

/// The engine this launcher can download by itself.
pub fn own_engine() -> Option<Release> {
    let r: Release = serde_json::from_str(ENGINE).ok()?;
    let pinned = partial::matches(&r) && own_address(&r.url, RELEASES)
        && r.runtime.as_ref().is_some_and(|rt| rt.valid(&r, RELEASES, true))
        && engine::tag_ok(&r.tag) && hex64(&r.sha256) && hex64(&r.exe_sha256)
        && (1..=DOWNLOAD_MOST).contains(&r.size);
    (pinned || release_address(&r, RELEASES, true)).then_some(r)
}

fn hex64(s: &str) -> bool {
    s.len() == 64 && s.bytes().all(|b| b.is_ascii_hexdigit())
}

/// Letters, digits and `-._/` after the base, with no `..`: an address that can only be ours.
fn own_address(url: &str, base: &str) -> bool {
    url.strip_prefix(base).is_some_and(|rest| !rest.is_empty() && !rest.contains("..") && !rest.contains("//") && rest.bytes().all(|b| b.is_ascii_alphanumeric() || b"-._/".contains(&b)))
}

fn release_address(r: &Release, base: &str, engine_package: bool) -> bool {
    if !own_address(&r.url, base) || !hex64(&r.sha256) || !(1..=DOWNLOAD_MOST).contains(&r.size) {
        return false;
    }
    let Some((release, file)) = r.url[base.len()..].split_once('/') else { return false };
    if release.starts_with('.') || release.is_empty() || file.contains('/') {
        return false;
    }
    let version = r.version.strip_prefix('v').unwrap_or(&r.version);
    if !version.starts_with(|c: char| c.is_ascii_digit())
        || version.contains("..")
        || !version.bytes().all(|c| c.is_ascii_alphanumeric() || matches!(c, b'.' | b'-' | b'_'))
    {
        return false;
    }
    if engine_package {
        engine::tag_ok(&r.tag) && !r.tag.ends_with('.') && hex64(&r.exe_sha256)
            && file == format!("VIctory-Suspect-Engine-{version}.zip")
            && r.runtime.as_ref().is_none_or(|rt| rt.valid(r, base, false))
    } else {
        file == "VIctory-Suspect-Launcher.exe" && r.runtime.is_none()
    }
}

pub fn recommended<'a>(m: &'a Manifest, selected: Option<&Installed>) -> Option<&'a Release> {
    m.engines.iter()
        .filter(|r| selected.is_none_or(|i| engine::version_key(&r.version) > engine::version_key(&i.version)))
        .max_by_key(|r| engine::version_key(&r.version))
}

fn channel_name(channel: &str) -> &'static str {
    if channel == "experimental" { "experimental" } else { "stable" }
}

// GitHub resolves /latest/download via the tagged release, then a short-lived URL.
// Only that asset can follow the tag hop. Never forward a request to another repo.
fn redirect_allowed(previous: &[reqwest::Url], next: &reqwest::Url) -> bool {
    let Some(from) = previous.last() else { return false };
    if previous.len() > 2 || next.scheme() != "https" || next.port().is_some()
        || !next.username().is_empty() || next.password().is_some() || next.fragment().is_some()
    {
        return false;
    }
    let url = from.as_str();
    if let Some(name) = url.strip_prefix(BASE) {
        if !matches!(name, "stable.json" | "stable.json.sig" | "experimental.json" | "experimental.json.sig") {
            return false;
        }
        if let Some((tag, asset)) = next.as_str().strip_prefix(RELEASES).and_then(|v| v.split_once('/')) {
            return !tag.is_empty() && !tag.starts_with('.') && asset == name && own_address(next.as_str(), RELEASES);
        }
    } else if !own_address(url, RELEASES) {
        return false;
    }
    matches!(next.host_str(), Some("release-assets.githubusercontent.com" | "objects.githubusercontent.com"))
        && next.path().starts_with("/github-production-release-asset")
}

fn load_seen(home: &Home) -> Result<Seen, String> {
    match std::fs::read(seen_file(home)) {
        Ok(b) => serde_json::from_slice(&b).map_err(|_| "manifest_wrong".to_string()),
        Err(e) if e.kind() == std::io::ErrorKind::NotFound => Ok(Seen::default()),
        Err(e) => Err(e.to_string()),
    }
}

pub fn current(home: &Home, m: &Manifest, channel: &str) -> Result<(), String> {
    if m.channel != channel_name(channel) { return Err("manifest_changed".into()); }
    if m.expires <= home::now() { return Err("manifest_expired".into()); }
    if load_seen(home)?.serials.get(&m.channel) != Some(&m.serial) {
        return Err("manifest_changed".into());
    }
    Ok(())
}

/// The manifest in `bytes`, checked in full; an error names what is wrong.
pub fn verify(bytes: &[u8], signature: &str, keys: &[VerifyingKey], channel: &str, now: u64, last_serial: u64, base: &str) -> Result<Manifest, String> {
    let sig = hex::decode(signature.trim()).ok().and_then(|b| Signature::from_slice(&b).ok()).ok_or("manifest_signature")?;
    if !keys.iter().any(|k| k.verify_strict(bytes, &sig).is_ok()) {
        return Err("manifest_signature".into());
    }
    let m: Manifest = serde_json::from_slice(bytes).map_err(|e| format!("manifest_format: {e}"))?;
    if m.schema != 1 || m.project != PROJECT || m.channel != channel {
        return Err("manifest_wrong".into());
    }
    if m.expires <= now {
        return Err("manifest_expired".into());
    }
    if m.serial < last_serial {
        return Err("manifest_older".into());
    }
    let mut tags = std::collections::BTreeSet::new();
    if m.engines.iter().any(|r| !release_address(r, base, true) || !tags.insert(r.tag.to_ascii_lowercase()))
        || m.launcher.as_ref().is_some_and(|r| !release_address(r, base, false))
    {
        return Err("manifest_wrong".into());
    }
    Ok(m)
}

#[derive(Serialize, Deserialize, Default)]
struct Seen {
    #[serde(default)]
    serials: BTreeMap<String, u64>,
}

fn seen_file(home: &Home) -> PathBuf {
    home.launcher().join("update-seen.json")
}

fn client() -> Result<reqwest::Client, String> {
    reqwest::Client::builder()
        .user_agent(concat!("VIctory-Suspect-Launcher/", env!("CARGO_PKG_VERSION")))
        .https_only(true)
        .referer(false)
        .redirect(reqwest::redirect::Policy::custom(|hop| {
            if redirect_allowed(hop.previous(), hop.url()) { hop.follow() } else { hop.stop() }
        }))
        .connect_timeout(std::time::Duration::from_secs(15))
        .read_timeout(std::time::Duration::from_secs(30))
        .build()
        .map_err(|e| e.to_string())
}

async fn small(c: &reqwest::Client, url: &str) -> Result<Vec<u8>, String> {
    let mut r = c.get(url).send().await.map_err(|_| "offline")?;
    if r.status().as_u16() == 404 { return Err("channel_unpublished".into()); }
    if !r.status().is_success() {
        return Err(format!("server:{}", r.status().as_u16()));
    }
    let mut out = Vec::new();
    while let Some(part) = r.chunk().await.map_err(|_| "offline")? {
        out.extend_from_slice(&part);
        if out.len() as u64 > MANIFEST_MOST {
            return Err("manifest_wrong".into());
        }
    }
    Ok(out)
}

/// Reads a channel's manifest from the project's server. Nothing about the player or the PC is sent.
pub async fn fetch(home: &Home, channel: &str) -> Result<Manifest, String> {
    let keys = keys(KEYS);
    if keys.is_empty() {
        return Err("not_configured".into());
    }
    let channel = channel_name(channel);
    let c = client()?;
    let bytes = small(&c, &format!("{BASE}{channel}.json")).await?;
    let sig = small(&c, &format!("{BASE}{channel}.json.sig")).await?;
    let mut seen = load_seen(home)?;
    let last = seen.serials.get(channel).copied().unwrap_or(0);
    let m = verify(&bytes, &String::from_utf8_lossy(&sig), &keys, channel, home::now(), last, RELEASES)?;
    seen.serials.insert(channel.into(), m.serial);
    home::write_atomic(&seen_file(home), serde_json::to_string(&seen).map_err(|e| e.to_string())?.as_bytes())?;
    Ok(m)
}

static CANCEL: AtomicBool = AtomicBool::new(false);

pub fn cancel() {
    CANCEL.store(true, Ordering::SeqCst);
}

pub fn sha256_file(path: &Path) -> Result<String, String> {
    sha256_of(std::fs::File::open(path).map_err(|e| e.to_string())?)
}

fn sha256_of(mut from: impl std::io::Read) -> Result<String, String> {
    let (mut h, mut buf) = (Sha256::new(), vec![0u8; 1 << 20]);
    loop {
        let n = from.read(&mut buf).map_err(|e| e.to_string())?;
        if n == 0 {
            return Ok(hex::encode(h.finalize()));
        }
        h.update(&buf[..n]);
    }
}

/// What to do with a server's answer to "from byte `have`": keep what is there, or start again.
fn resumes(status: u16, have: u64, content_range: Option<&str>, size: u64) -> Result<bool, String> {
    match status {
        206 if content_range == Some(format!("bytes {have}-{}/{size}", size - 1).as_str()) => Ok(true),
        200 => Ok(false),
        206 | 416 => Err("range".into()),
        s => Err(format!("server:{s}")),
    }
}

/// Downloads `r` into the downloads folder, going on from a part left by an earlier try, and
/// returns the file once its size and SHA-256 are the signed ones.
pub async fn download(home: &Home, r: &Release, say: &(dyn Fn(u64, u64) + Sync)) -> Result<PathBuf, String> {
    CANCEL.store(false, Ordering::SeqCst);
    download_blob(home, r, say, None).await
}

async fn download_blob(
    home: &Home,
    r: &Release,
    say: &(dyn Fn(u64, u64) + Sync),
    runtime_parent: Option<&Release>,
) -> Result<PathBuf, String> {
    use tokio::io::AsyncWriteExt;
    if CANCEL.swap(false, Ordering::SeqCst) { return Err("cancelled".into()); }
    let dir = home.downloads();
    std::fs::create_dir_all(&dir).map_err(|e| e.to_string())?;
    // Named by the content: a part is never continued with another file's bytes.
    let done = dir.join(format!("{}.bin", r.sha256.to_ascii_lowercase()));
    let part = done.with_extension("part");
    if done.is_file() && std::fs::metadata(&done).is_ok_and(|m| m.len() == r.size)
        && sha256_file(&done)? == r.sha256.to_ascii_lowercase() {
        say(r.size, r.size);
        return Ok(done);
    }
    #[cfg(test)]
    if std::env::var_os("VS_TEST_PACKAGE_DIR").is_some() {
        return Err("unseeded_cache".into());
    }
    if crate::gpu::free_gb(&dir).is_some_and(|g| g < (r.size >> 30) * 3 + 2) {
        return Err("disk".into());
    }
    let c = client()?;
    if let Some(parent) = runtime_parent {
        if !partial::matches(parent) { return Err("manifest_wrong".into()); }
        return partial::download_runtime(&c, parent, &part, &done, say).await;
    }
    if partial::matches(r) { return partial::download(&c, r, &part, &done, say).await; }
    for attempt in 0..5u32 {
        if CANCEL.swap(false, Ordering::SeqCst) { return Err("cancelled".into()); }
        let mut have = std::fs::metadata(&part).map_or(0, |m| m.len());
        if have > r.size {
            let _ = std::fs::remove_file(&part);
            have = 0;
        }
        if have < r.size {
            let mut ask = c.get(&r.url);
            if have > 0 {
                ask = ask.header("Range", format!("bytes={have}-"));
            }
            let answer = match ask.send().await {
                Ok(a) => a,
                Err(_) => {
                    tokio::time::sleep(std::time::Duration::from_secs(1 << attempt)).await;
                    continue;
                }
            };
            let range = answer.headers().get("Content-Range").and_then(|v| v.to_str().ok()).map(str::to_string);
            let resume = match resumes(answer.status().as_u16(), have, range.as_deref(), r.size) {
                Ok(v) => v,
                Err(e) if e == "range" => {
                    let _ = std::fs::remove_file(&part);
                    continue;
                }
                Err(e) => return Err(e),
            };
            let mut file = tokio::fs::OpenOptions::new().create(true).write(true).append(resume).truncate(!resume).open(&part).await.map_err(|e| e.to_string())?;
            have = if resume { have } else { 0 };
            let mut answer = answer;
            loop {
                match answer.chunk().await {
                    Ok(Some(bytes)) => {
                        have += bytes.len() as u64;
                        if have > r.size {
                            drop(file);
                            let _ = std::fs::remove_file(&part);
                            return Err("download_wrong".into());
                        }
                        file.write_all(&bytes).await.map_err(|e| e.to_string())?;
                        say(have, r.size);
                    }
                    Ok(None) | Err(_) => break,
                }
                if CANCEL.swap(false, Ordering::SeqCst) {
                    let _ = file.flush().await;
                    return Err("cancelled".into());
                }
            }
            file.flush().await.map_err(|e| e.to_string())?;
            file.sync_all().await.map_err(|e| e.to_string())?;
        }
        if CANCEL.swap(false, Ordering::SeqCst) { return Err("cancelled".into()); }
        if have == r.size {
            let p = part.clone();
            let sha = tokio::task::spawn_blocking(move || sha256_file(&p)).await.map_err(|e| e.to_string())??;
            if sha != r.sha256.to_ascii_lowercase() {
                let _ = std::fs::remove_file(&part);
                return Err("download_wrong".into());
            }
            std::fs::rename(&part, &done).map_err(|e| e.to_string())?;
            return Ok(done);
        }
    }
    Err("offline".into())
}

/// Unpacks an engine ZIP into `versions\<tag>`: complete and checked beside it first, never over
/// a version that is there (of the same program, only its menu is added: [`add_menu`]).
/// `exe_sha256`: the signed one ("" for a local build).
pub fn install_engine(home: &Home, zip: &Path, tag: &str, version: &str, exe_sha256: &str, source: &str) -> Result<Installed, String> {
    if !engine::tag_ok(tag) {
        return Err("tag".into());
    }
    let dir = home.versions().join(tag);
    if dir.exists() {
        return add_menu(home, tag, exe_sha256, zip);
    }
    let part = home.versions().join(format!("{tag}.unpacking"));
    let _ = std::fs::remove_dir_all(&part);
    std::fs::create_dir_all(&part).map_err(|e| e.to_string())?;
    let done = (|| {
        unpack(zip, &part, |_| true)?;
        finish_install(&part, tag, version, exe_sha256, source)
    })();
    match done.and_then(|i| std::fs::rename(&part, &dir).map(|()| i).map_err(|e| e.to_string())) {
        Ok(mut i) => {
            i.missing = engine::missing(&dir);
            Ok(i)
        }
        Err(e) => {
            let _ = std::fs::remove_dir_all(&part);
            Err(e)
        }
    }
}

/// A package (`from`: its ZIP or its folder) of the program that is installed already as `tag`: all it
/// adds is the Bogdy Menu it brings, when that version has none (`mods.rs`), so that a package made
/// again with the menu, around the same program, still brings it. Nothing else of the version is
/// touched; with nothing to add, or another program, it is `version_there` as before.
fn add_menu(home: &Home, tag: &str, exe_sha256: &str, from: &Path) -> Result<Installed, String> {
    let same = |i: &Installed| i.tag == tag && !exe_sha256.is_empty() && i.exe_sha256.eq_ignore_ascii_case(exe_sha256);
    let i = engine::installed(home).into_iter().find(same).ok_or("version_there")?;
    let dir = home.versions().join(tag);
    let part = home.versions().join(format!("{tag}.menu"));
    let _ = std::fs::remove_dir_all(&part);
    let added = (|| {
        let menu = if from.is_dir() {
            from.to_path_buf()
        } else {
            unpack(from, &part, crate::mods::in_package)?;
            part.clone()
        };
        if !crate::mods::adds(&dir, &menu) {
            return Ok(false);
        }
        // Checked as a whole install would check it, before anything is written.
        if program_sha(from)? != exe_sha256.to_ascii_lowercase() {
            return Err("download_wrong".to_string());
        }
        crate::mods::add_to(&dir, &menu)
    })();
    let _ = std::fs::remove_dir_all(&part);
    if added? {
        Ok(i)
    } else {
        Err("version_there".into())
    }
}

/// The SHA-256 of the program in a package: its ZIP or its folder.
fn program_sha(from: &Path) -> Result<String, String> {
    if from.is_dir() {
        return sha256_file(&from.join(ENGINE_EXE));
    }
    let mut z = zip::ZipArchive::new(std::fs::File::open(from).map_err(|e| e.to_string())?).map_err(|_| "not_engine")?;
    let f = z.by_name(ENGINE_EXE).map_err(|_| "not_engine")?;
    sha256_of(f)
}

fn finish_install(part: &Path, tag: &str, version: &str, exe_sha256: &str, source: &str) -> Result<Installed, String> {
    let exe = part.join(ENGINE_EXE);
    if !exe.is_file() {
        return Err("not_engine".into());
    }
    let sha = sha256_file(&exe)?;
    if !exe_sha256.is_empty() && sha != exe_sha256.to_ascii_lowercase() {
        return Err("download_wrong".into());
    }
    let i = Installed { tag: tag.into(), version: version.into(), source: source.into(), exe_sha256: sha, installed: home::now(), missing: Vec::new() };
    engine::note_installed(part, &i)?;
    Ok(i)
}

/// A build the player has on this PC: a package ZIP, or its unpacked folder (copied, never moved).
pub fn install_local(home: &Home, from: &Path) -> Result<Installed, String> {
    install_build(home, from, "local")
}

/// An engine package, named by what it says of itself; `source` is where it came from.
pub fn install_build(home: &Home, from: &Path, source: &str) -> Result<Installed, String> {
    let info = |text: &[u8]| serde_json::from_slice::<serde_json::Value>(text.strip_prefix(b"\xEF\xBB\xBF").unwrap_or(text)).ok();
    let value = if from.is_dir() {
        std::fs::read(from.join("build-info.json")).ok().as_deref().and_then(info)
    } else {
        let mut z = zip::ZipArchive::new(std::fs::File::open(from).map_err(|e| e.to_string())?).map_err(|_| "not_engine")?;
        let mut text = Vec::new();
        if let Ok(f) = z.by_name("build-info.json") {
            use std::io::Read;
            f.take(64 << 10).read_to_end(&mut text).map_err(|e| e.to_string())?;
        }
        info(&text)
    }
    .ok_or("not_engine")?;
    let of = |k: &str| value.get(k).and_then(|v| v.as_str()).unwrap_or("").to_string();
    let (version, sha) = (of("version"), of("sha256"));
    if of("project") != PROJECT || version.is_empty() || !hex64(&sha) {
        return Err("not_engine".into());
    }
    // A finished release takes its plain name while that is free; any other local build has one of its own.
    let plain = format!("v{version}");
    let there = engine::installed(home).into_iter().find(|i| i.tag == plain);
    if there.as_ref().is_some_and(|i| i.exe_sha256.eq_ignore_ascii_case(&sha)) {
        return add_menu(home, &plain, &sha, from);
    }
    let release = !version.contains('-') && value.get("dirty").and_then(|v| v.as_bool()) == Some(false);
    let base = if release && there.is_none() && !home.versions().join(&plain).exists() { plain } else { format!("v{version}-local-{}", &sha[..8]) };
    let tag = if engine::tag_ok(&base) { base } else { return Err("tag".into()) };
    if from.is_file() {
        return install_engine(home, from, &tag, &version, &sha, source);
    }
    let dir = home.versions().join(&tag);
    if dir.exists() {
        return add_menu(home, &tag, &sha, from);
    }
    let part = home.versions().join(format!("{tag}.unpacking"));
    let _ = std::fs::remove_dir_all(&part);
    let done = copy_tree(from, &part).and_then(|()| finish_install(&part, &tag, &version, &sha, source));
    match done.and_then(|i| std::fs::rename(&part, &dir).map(|()| i).map_err(|e| e.to_string())) {
        Ok(mut i) => {
            i.missing = engine::missing(&dir);
            Ok(i)
        }
        Err(e) => {
            let _ = std::fs::remove_dir_all(&part);
            Err(e)
        }
    }
}

pub fn copy_tree(from: &Path, to: &Path) -> Result<(), String> {
    std::fs::create_dir_all(to).map_err(|e| e.to_string())?;
    for e in std::fs::read_dir(from).map_err(|e| e.to_string())?.flatten() {
        let kind = e.file_type().map_err(|e| e.to_string())?;
        if kind.is_symlink() {
            return Err("link".into());
        } else if kind.is_dir() {
            copy_tree(&e.path(), &to.join(e.file_name()))?;
        } else {
            std::fs::copy(e.path(), to.join(e.file_name())).map_err(|e| e.to_string())?;
        }
    }
    Ok(())
}

/// The files of the ZIP that `wanted` picks, below `to`; a name that would leave it, a link or a huge
/// archive is refused, whether it is picked or not.
fn unpack(zip: &Path, to: &Path, wanted: impl Fn(&Path) -> bool) -> Result<(), String> {
    let mut z = zip::ZipArchive::new(std::fs::File::open(zip).map_err(|e| e.to_string())?).map_err(|_| "not_engine")?;
    if z.len() > 20_000 {
        return Err("not_engine".into());
    }
    let mut total = 0u64;
    for i in 0..z.len() {
        let mut f = z.by_index(i).map_err(|e| e.to_string())?;
        let name = f.enclosed_name().filter(|_| !f.is_symlink()).ok_or("not_engine")?;
        total += f.size();
        if total > 3 * DOWNLOAD_MOST {
            return Err("not_engine".into());
        }
        if !wanted(&name) {
            continue;
        }
        let target = to.join(name);
        if f.is_dir() {
            std::fs::create_dir_all(&target).map_err(|e| e.to_string())?;
            continue;
        }
        std::fs::create_dir_all(target.parent().ok_or("not_engine")?).map_err(|e| e.to_string())?;
        let mut out = std::fs::File::create(&target).map_err(|e| e.to_string())?;
        std::io::copy(&mut f, &mut out).map_err(|e| e.to_string())?;
    }
    Ok(())
}

/// Deletes a version's own folder (the caches and saved games are elsewhere).
pub fn remove_engine(home: &Home, tag: &str) -> Result<(), String> {
    let dir = home.versions().join(tag);
    if !engine::tag_ok(tag) || !std::fs::symlink_metadata(&dir).is_ok_and(|m| m.is_dir()) {
        return Err("tag".into());
    }
    std::fs::remove_dir_all(dir).map_err(|e| e.to_string())
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::home::scratch::Scratch;
    use ed25519_dalek::{Signer, SigningKey};
    use std::io::Write;

    fn release(tag: &str) -> Release {
        let version = tag.trim_start_matches('v');
        Release { version: version.into(), tag: tag.into(),
            url: format!("{RELEASES}{tag}/VIctory-Suspect-Engine-{version}.zip"), size: 10,
            sha256: "ab".repeat(32), exe_sha256: "cd".repeat(32), ..Default::default() }
    }
    fn manifest() -> Manifest {
        Manifest { schema: 1, project: PROJECT.into(), channel: "stable".into(), serial: 5, expires: 2000, engines: vec![release("v1.0.0")], ..Manifest::default() }
    }
    /// A throwaway key of the test's own.
    fn key(n: u8) -> SigningKey {
        SigningKey::from_bytes(&[n; 32])
    }
    fn check(m: &Manifest, signer: &SigningKey, now: u64, last: u64) -> Result<Manifest, String> {
        let bytes = serde_json::to_vec(m).unwrap();
        verify(&bytes, &hex::encode(signer.sign(&bytes).to_bytes()), &[key(1).verifying_key()], "stable", now, last, RELEASES)
    }

    #[test]
    fn embedded_engine_is_optional_and_must_be_a_pinned_component() {
        let v: serde_json::Value = serde_json::from_str(ENGINE).unwrap();
        if v.is_null() || v.as_object().is_some_and(|o| o.is_empty()) {
            assert!(own_engine().is_none());
        } else {
            assert!(own_engine().is_some(), "embedded release must be a GitHub engine asset");
        }
    }

    #[test]
    fn only_a_named_component_can_be_downloaded() {
        let mut r = release("v1.2.0");
        assert!(release_address(&r, RELEASES, true));
        assert!(!release_address(&r, RELEASES, false));
        for other in ["VIctory-Suspect-v1.2.0.zip", "Source.zip", "nested/x.zip", "../other.zip",
                      "VIctory-Suspect-Engine-1.2.1.zip", "VIctory-Suspect-Engine-1.2.0.zip?token=other"] {
            r.url = format!("{RELEASES}v1.2.0/{other}");
            assert!(!release_address(&r, RELEASES, true));
        }
        r.url = format!("{RELEASES}v1.2.0/VIctory-Suspect-Launcher.exe");
        assert!(release_address(&r, RELEASES, false));
        assert!(!release_address(&r, RELEASES, true));
        r.url = r.url.replace("DKSus17/Suspect", "other/other");
        assert!(!release_address(&r, RELEASES, false));
    }

    #[test]
    fn latest_redirects_only_to_the_same_manifest_or_the_release_cdn() {
        let url = |v: &str| reqwest::Url::parse(v).unwrap();
        let latest = url(&format!("{BASE}stable.json.sig"));
        let tagged = url(&format!("{RELEASES}v1.2.0/stable.json.sig"));
        let cdn = url("https://release-assets.githubusercontent.com/github-production-release-asset/1/x?sig=test");
        assert!(redirect_allowed(std::slice::from_ref(&latest), &tagged));
        assert!(redirect_allowed(&[latest.clone(), tagged.clone()], &cdn));
        assert!(redirect_allowed(std::slice::from_ref(&tagged), &cdn));
        for other in [
            &format!("{RELEASES}v1.2.0/stable.json"),
            "https://github.com/other/other/releases/download/v1/stable.json.sig",
            "https://release-assets.githubusercontent.com.example.org/github-production-release-asset/x",
            "https://release-assets.githubusercontent.com:9443/github-production-release-asset/x",
            "http://objects.githubusercontent.com/github-production-release-asset/x",
            "https://user@objects.githubusercontent.com/github-production-release-asset/x",
        ] {
            assert!(!redirect_allowed(std::slice::from_ref(&latest), &url(other)));
        }
        assert!(!redirect_allowed(&[latest, tagged, cdn.clone()], &cdn));
    }

    #[test]
    fn independent_engine_recommendation_uses_versions_not_manifest_order() {
        let mut m = manifest();
        m.engines = vec![release("v1.10.0"), release("v1.9.9"), release("v1.10.0-beta")];
        assert_eq!(recommended(&m, None).unwrap().tag, "v1.10.0");
        let mut installed = Installed { version: "1.10.0-beta".into(), ..Default::default() };
        assert_eq!(recommended(&m, Some(&installed)).unwrap().tag, "v1.10.0");
        installed.version = "1.10.0".into();
        assert!(recommended(&m, Some(&installed)).is_none());
    }

    #[test]
    fn check_cached_download_again_before_applying() {
        let s = Scratch::new("cached-manifest");
        let mut m = manifest();
        m.expires = home::now() + 120;
        let mut seen = Seen::default();
        seen.serials.insert(m.channel.clone(), m.serial);
        home::write_atomic(&seen_file(&s.0), &serde_json::to_vec(&seen).unwrap()).unwrap();
        assert!(current(&s.0, &m, "stable").is_ok());
        assert_eq!(current(&s.0, &m, "experimental").unwrap_err(), "manifest_changed");
        m.serial -= 1;
        assert_eq!(current(&s.0, &m, "stable").unwrap_err(), "manifest_changed");
        m.expires = 0;
        assert_eq!(current(&s.0, &m, "stable").unwrap_err(), "manifest_expired");
    }

    #[test]
    fn should_take_only_a_fresh_manifest_signed_by_our_key() {
        assert_eq!(check(&manifest(), &key(1), 1000, 5).unwrap(), manifest());
        assert_eq!(check(&manifest(), &key(2), 1000, 0).unwrap_err(), "manifest_signature");
        assert_eq!(check(&manifest(), &key(1), 2000, 0).unwrap_err(), "manifest_expired");
        assert_eq!(check(&manifest(), &key(1), 1000, 6).unwrap_err(), "manifest_older");
        let bytes = serde_json::to_vec(&manifest()).unwrap();
        let sig = hex::encode(key(1).sign(&bytes).to_bytes());
        let mut changed = bytes.clone();
        *changed.last_mut().unwrap() = b' ';
        assert_eq!(verify(&changed, &sig, &[key(1).verifying_key()], "stable", 1, 0, BASE).unwrap_err(), "manifest_signature");
        assert_eq!(verify(&bytes, &sig, &[], "stable", 1, 0, BASE).unwrap_err(), "manifest_signature");
    }

    #[test]
    fn should_refuse_another_project_channel_or_address() {
        for change in [
            (|m: &mut Manifest| m.project = "victory-bogdy".into()) as fn(&mut Manifest),
            |m| m.channel = "experimental".into(),
            |m| m.engines[0].url = "https://download.victorybogdy.com/bogdy/v2.5.0/x.zip".into(),
            |m| m.engines[0].url = format!("{RELEASES}../other/x.zip"),
            |m| m.engines[0].url = format!("{RELEASES}v1.0.0/x.zip?y=1"),
            |m| m.engines.push(m.engines[0].clone()),
            |m| m.engines[0].tag = r"v1\..\..".into(),
            |m| m.engines[0].sha256 = "00".into(),
            |m| m.launcher = Some(Release { url: "https://example.com/a.exe".into(), ..release("launcher-v1.0") }),
        ] {
            let mut m = manifest();
            change(&mut m);
            assert_eq!(check(&m, &key(1), 1, 0).unwrap_err(), "manifest_wrong", "{m:?}");
        }
    }

    #[test]
    fn should_go_on_only_from_the_byte_it_asked_for() {
        assert_eq!(resumes(206, 100, Some("bytes 100-999/1000"), 1000), Ok(true));
        assert_eq!(resumes(206, 100, Some("bytes 0-999/1000"), 1000), Err("range".into()));
        assert_eq!(resumes(200, 100, None, 1000), Ok(false));
        assert_eq!(resumes(416, 100, None, 1000), Err("range".into()));
        assert_eq!(resumes(404, 0, None, 1000), Err("server:404".into()));
    }

    fn package(path: &Path, entries: &[(&str, &[u8])]) {
        let mut z = zip::ZipWriter::new(std::fs::File::create(path).unwrap());
        for (name, bytes) in entries {
            z.start_file(*name, zip::write::SimpleFileOptions::default()).unwrap();
            z.write_all(bytes).unwrap();
        }
        z.finish().unwrap();
    }

    #[test]
    fn should_install_beside_the_others_and_never_over_one() {
        let s = Scratch::new("install");
        let zip = s.0.root.join("a.zip");
        let sha = hex::encode(Sha256::digest(b"program"));
        package(&zip, &[(ENGINE_EXE, b"program"), ("D3D12/D3D12Core.dll", b"x")]);
        let i = install_engine(&s.0, &zip, "v1.0.0", "1.0.0", &sha, "signed").unwrap();
        assert_eq!((i.exe_sha256, engine::installed(&s.0).len()), (sha.clone(), 1));
        assert_eq!(install_engine(&s.0, &zip, "v1.0.0", "1.0.0", &sha, "signed").unwrap_err(), "version_there");
        assert_eq!(install_engine(&s.0, &zip, "v1.0.1", "1.0.1", &"0".repeat(64), "signed").unwrap_err(), "download_wrong");
        package(&zip, &[("readme.txt", b"x")]);
        assert_eq!(install_engine(&s.0, &zip, "v1.0.2", "1.0.2", "", "signed").unwrap_err(), "not_engine");
        package(&zip, &[("../out.txt", b"x"), (ENGINE_EXE, b"program")]);
        assert!(install_engine(&s.0, &zip, "v1.0.3", "1.0.3", "", "signed").is_err());
        assert!(!s.0.versions().join("out.txt").exists());
        assert_eq!(std::fs::read_dir(s.0.versions()).unwrap().count(), 1, "nothing half made is left");
        remove_engine(&s.0, "v1.0.0").unwrap();
        assert!(remove_engine(&s.0, r"..\data").is_err());
    }

    #[test]
    fn should_add_a_local_build_under_a_name_of_its_own() {
        let s = Scratch::new("local");
        let zip = s.0.root.join("a.zip");
        let sha = hex::encode(Sha256::digest(b"program"));
        let info = format!("{{\"project\":\"{PROJECT}\",\"version\":\"1.0.0-alpha.1\",\"sha256\":\"{sha}\"}}");
        package(&zip, &[(ENGINE_EXE, b"program"), ("build-info.json", info.as_bytes())]);
        let i = install_local(&s.0, &zip).unwrap();
        assert_eq!((i.tag.as_str(), i.source.as_str()), (format!("v1.0.0-alpha.1-local-{}", &sha[..8]).as_str(), "local"));
        // A finished release: its plain name once, and never in place of another program.
        let release = |program: &[u8]| {
            let sha = hex::encode(Sha256::digest(program));
            package(&zip, &[(ENGINE_EXE, program), ("build-info.json", format!("{{\"project\":\"{PROJECT}\",\"version\":\"1.0.0\",\"dirty\":false,\"sha256\":\"{sha}\"}}").as_bytes())]);
            install_local(&s.0, &zip).map(|i| i.tag)
        };
        assert_eq!(release(b"one").unwrap(), "v1.0.0");
        assert_eq!(release(b"one").unwrap_err(), "version_there");
        assert!(release(b"two").unwrap().starts_with("v1.0.0-local-"));
        let other = info.replace(PROJECT, "victory-bogdy");
        package(&zip, &[(ENGINE_EXE, b"program"), ("build-info.json", other.as_bytes())]);
        assert_eq!(install_local(&s.0, &zip).unwrap_err(), "not_engine");
    }

    /// A package made again around the same program, now with Bogdy Menu in `mods` (package-engine.ps1).
    #[test]
    fn should_add_the_menu_of_a_package_made_again_to_the_version_of_its_program() {
        const MENU: &str = "mods/BogdyMenu-1.0.0-suspect.zip";
        const SIDE: &str = "mods/BogdyMenu-1.0.0-suspect.zip.sha256";
        let s = Scratch::new("menu-again");
        let zip = s.0.root.join("a.zip");
        let program: &[u8] = b"program";
        let sha = hex::encode(Sha256::digest(program));
        let menu = {
            let mut z = zip::ZipWriter::new(std::io::Cursor::new(Vec::new()));
            for name in ["BogdyMenu.asi", "ViceHook.dll"] {
                z.start_file(name, zip::write::SimpleFileOptions::default()).unwrap();
                z.write_all(b"x").unwrap();
            }
            z.finish().unwrap().into_inner()
        };
        let good = format!("{}  BogdyMenu-1.0.0-suspect.zip\n", hex::encode(Sha256::digest(&menu)));
        let bad = format!("{}  BogdyMenu-1.0.0-suspect.zip\n", "ab".repeat(32));
        let info = format!("{{\"project\":\"{PROJECT}\",\"version\":\"1.1.0-beta\",\"sha256\":\"{sha}\"}}");
        let available = |tag: &str| crate::mods::state(&s.0, &crate::home::Config { selected: tag.into(), mod_menu: true, ..crate::home::Config::default() }).available;

        // A beta added by hand, first without the menu.
        package(&zip, &[(ENGINE_EXE, program), ("build-info.json", info.as_bytes())]);
        let tag = install_local(&s.0, &zip).unwrap().tag;
        let dir = s.0.versions().join(&tag);
        assert!(!available(&tag));
        // Again with the menu: a .sha256 of other bytes adds nothing.
        package(&zip, &[(ENGINE_EXE, program), ("build-info.json", info.as_bytes()), (MENU, &menu), (SIDE, bad.as_bytes()), ("readme.txt", b"new")]);
        assert_eq!(install_local(&s.0, &zip).unwrap_err(), "version_there");
        assert!(!dir.join("mods").exists() && !available(&tag));
        // Its own .sha256 around a program that is not the one its build-info names: refused as a whole
        // install of it would be.
        package(&zip, &[(ENGINE_EXE, b"another program"), ("build-info.json", info.as_bytes()), (MENU, &menu), (SIDE, good.as_bytes())]);
        assert_eq!(install_local(&s.0, &zip).unwrap_err(), "download_wrong");
        assert!(!dir.join("mods").exists() && !available(&tag));
        // The right one: the menu is added under the same name, and nothing else of the package.
        package(&zip, &[(ENGINE_EXE, program), ("build-info.json", info.as_bytes()), (MENU, &menu), (SIDE, good.as_bytes()), ("readme.txt", b"new")]);
        assert_eq!(install_local(&s.0, &zip).unwrap().tag, tag);
        assert!(available(&tag) && !dir.join("readme.txt").exists());
        assert_eq!(std::fs::read_dir(s.0.versions()).unwrap().count(), 1, "nothing half made is left");
        assert_eq!(install_local(&s.0, &zip).unwrap_err(), "version_there", "nothing more to add");

        // A signed version: only with the program it was installed with.
        package(&zip, &[(ENGINE_EXE, program)]);
        install_engine(&s.0, &zip, "v1.1.0", "1.1.0", &sha, "signed").unwrap();
        package(&zip, &[(ENGINE_EXE, program), (MENU, &menu), (SIDE, good.as_bytes())]);
        for other in ["", "0".repeat(64).as_str()] {
            assert_eq!(install_engine(&s.0, &zip, "v1.1.0", "1.1.0", other, "signed").unwrap_err(), "version_there");
        }
        assert!(!s.0.versions().join("v1.1.0").join("mods").exists());
        assert_eq!(install_engine(&s.0, &zip, "v1.1.0", "1.1.0", &sha.to_uppercase(), "signed").unwrap().tag, "v1.1.0");
        assert!(s.0.versions().join("v1.1.0").join(MENU).is_file());

        // A release's unpacked folder, under its plain name.
        let folder = s.0.root.join("package");
        std::fs::create_dir_all(&folder).unwrap();
        let program: &[u8] = b"release";
        let sha = hex::encode(Sha256::digest(program));
        std::fs::write(folder.join(ENGINE_EXE), program).unwrap();
        std::fs::write(folder.join("build-info.json"), format!("{{\"project\":\"{PROJECT}\",\"version\":\"1.2.0\",\"dirty\":false,\"sha256\":\"{sha}\"}}")).unwrap();
        assert_eq!(install_local(&s.0, &folder).unwrap().tag, "v1.2.0");
        assert_eq!(install_local(&s.0, &folder).unwrap_err(), "version_there");
        std::fs::create_dir_all(folder.join("mods")).unwrap();
        std::fs::write(folder.join(MENU), &menu).unwrap();
        std::fs::write(folder.join(SIDE), &good).unwrap();
        assert_eq!(install_local(&s.0, &folder).unwrap().tag, "v1.2.0");
        assert!(s.0.versions().join("v1.2.0").join(SIDE).is_file());
    }

    /// With a real engine package (SUSPECT_TEST_ENGINE_ZIP names one that package-engine.ps1 made with the
    /// menu): installed, its version left without the menu as a package made before would have left it,
    /// and installed again, the menu comes back to that version and its program is not written again.
    #[test]
    fn should_bring_the_menu_of_a_real_package_to_the_version_of_its_program() {
        let Some(real) = std::env::var_os("SUSPECT_TEST_ENGINE_ZIP").filter(|v| !v.is_empty()) else { return };
        let real = Path::new(&real);
        let s = Scratch::new("real-package");
        let i = install_local(&s.0, real).unwrap();
        let dir = s.0.versions().join(&i.tag);
        let cfg = crate::home::Config { selected: i.tag.clone(), mod_menu: true, ..crate::home::Config::default() };
        assert!(crate::mods::state(&s.0, &cfg).available, "the package brings the menu");
        std::fs::remove_dir_all(dir.join("mods")).unwrap();
        assert!(!crate::mods::state(&s.0, &cfg).available);
        let written = std::fs::metadata(dir.join(ENGINE_EXE)).unwrap().modified().unwrap();
        assert_eq!(install_local(&s.0, real).unwrap().tag, i.tag);
        assert!(crate::mods::state(&s.0, &cfg).available, "{}", i.tag);
        assert_eq!(std::fs::metadata(dir.join(ENGINE_EXE)).unwrap().modified().unwrap(), written);
        assert_eq!(install_local(&s.0, real).unwrap_err(), "version_there");
        assert_eq!(std::fs::read_dir(s.0.versions()).unwrap().count(), 1, "nothing half made is left");
    }

    #[test]
    fn should_read_the_key_file() {
        let k = hex::encode(key(1).verifying_key().to_bytes());
        assert_eq!(keys(&format!("# ours\n{k}\nnot a key\n")).len(), 1);
        assert!(keys("# none yet\n").is_empty());
    }
}
