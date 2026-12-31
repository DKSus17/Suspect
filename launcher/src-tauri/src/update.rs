// SPDX-License-Identifier: GPL-3.0-or-later
// Signed release metadata is loaded from the latest GitHub release. Only this
// project's pinned components may be installed. See redirect_allowed for the
// strictly limited handoff to GitHub's release CDN.
//!
//! A manifest counts only when its signature is of a key built into the launcher, it has not
//! expired and it is not older than the last one seen (so an old one cannot be served again). A
//! download continues where it was cut and is used only with the signed size and SHA-256. An
//! engine is unpacked beside the others and never over one; the launcher steps aside for its new
//! file and comes back if that one does not start.

use crate::dialect::{self, Dialect};
use crate::engine::{self, Installed};
use crate::home::{self, Home};
use ed25519_dalek::{Signature, VerifyingKey};
use serde::{Deserialize, Serialize};
use sha2::{Digest, Sha256};
use std::collections::BTreeMap;
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicBool, Ordering};

#[path = "component_runtime.rs"]
mod runtime;
pub use runtime::Runtime;
pub(crate) use runtime::{beside_launcher, engine_package, install_package, runtime_bytes, runtime_installed};

pub const BASE: &str = "https://github.com/DKSus17/Suspect/releases/latest/download/";
pub const PROJECT: &str = "victory-suspect";
/// Where the project publishes its releases.
pub const RELEASES: &str = "https://github.com/DKSus17/Suspect/releases/download/";
/// The engine this launcher came out with. It needs no manifest: its size and SHA-256 are in the program.
const ENGINE: &str = include_str!("../engine-release.json");
/// The same for Suspect Native.
const NATIVE: &str = include_str!("../native-release.json");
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
    /// An engine's [`Installed::shaders`].
    #[serde(default, skip_serializing_if = "String::is_empty")]
    pub shaders: String,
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
    /// Classic from 3.0.0 on, whose package has another name (`Suspect-Classic-<version>.zip`): a launcher before
    /// 3.0.0 refuses the whole list for one such name in `engines`, and does not read this. [`verify`] puts both
    /// in `engines`, so it is empty everywhere else.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub classic: Vec<Release>,
    /// Suspect Native's program (`native.rs`), with releases of its own. An earlier launcher does not read it.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub native: Option<Release>,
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
    release_address(&r, RELEASES, true).then_some(r)
}

/// Suspect Native as this launcher can download it by itself.
pub fn own_native() -> Option<Release> {
    let r: Release = serde_json::from_str(NATIVE).ok()?;
    native_address(&r, RELEASES).then_some(r)
}

/// Suspect Native's program: one file of ours, `Suspect-Native-<version>.exe`, whose SHA-256 is the program's.
fn native_address(r: &Release, base: &str) -> bool {
    let version = r.version.strip_prefix('v').unwrap_or(&r.version);
    let as_launcher = |before: &str| Release { url: format!("{before}/{}", home::LAUNCHER_NAMES[0]), ..r.clone() };
    engine::tag_ok(&r.tag) && r.url.strip_suffix(&format!("/Suspect-Native-{version}.exe")).is_some_and(|before| release_address(&as_launcher(before), base, false))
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
            && (file == format!("Suspect-Classic-{version}.zip") || file == format!("VIctory-Suspect-Engine-{version}.zip"))
            && r.runtime.as_ref().is_none_or(|rt| rt.valid(r, base))
    } else {
        home::LAUNCHER_NAMES.contains(&file) && r.runtime.is_none()
    }
}

pub fn recommended<'a>(m: &'a Manifest, selected: Option<&Installed>) -> Option<&'a Release> {
    // From an engine with `suspect.toml` never back to one without, which a build's number may hide.
    let onward = |r: &Release, i: &Installed| dialect::of(i) != Dialect::Toml || dialect::later(&r.version);
    m.engines.iter()
        .filter(|r| selected.is_none_or(|i| engine::version_key(&r.version) > engine::version_key(&i.version) && onward(r, i)))
        .max_by_key(|r| engine::version_key(&r.version))
}

/// The engine the channel offers: not one older than the launcher's own (`own`), installed or not. The
/// channel may still name the release before this launcher's, and then the newest is the launcher's own.
pub fn offered<'a>(m: &'a Manifest, selected: Option<&Installed>, own: Option<&Release>) -> Option<&'a Release> {
    recommended(m, selected).filter(|r| own.is_none_or(|o| engine::version_key(&r.version) >= engine::version_key(&o.version)))
}

/// Whether `r` goes on with the shaders in `cache`, the one of every engine with `suspect.toml`: what is there
/// counts, not which engine is chosen now. `None` when it cannot be told: `r` has no word, or none of the engines
/// that made what is there had one.
pub fn keeps_shaders(r: &Release, cache: &Path) -> Option<bool> {
    if !dialect::later(&r.version) {
        return None;
    }
    if !cache.join("shaders").is_dir() {
        return Some(false);
    }
    let made = engine::shaders_made(cache);
    (hex64(&r.shaders) && !made.is_empty()).then(|| made.iter().any(|word| word.eq_ignore_ascii_case(&r.shaders)))
}

/// A SHA-256 that an engine says of itself in its `build-info.json`; "" when it does not.
fn said(info: &[u8], word: &str) -> String {
    let info: Option<serde_json::Value> = serde_json::from_slice(info.strip_prefix(b"\xEF\xBB\xBF").unwrap_or(info)).ok();
    info.as_ref().and_then(|v| v.get(word)?.as_str()).filter(|s| hex64(s)).unwrap_or_default().to_ascii_lowercase()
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
    } else if !own_address(url, RELEASES) && url != crate::virage::URL {
        // (VIrage's package: one fixed address, and its SHA-256 is in the program.)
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
    let mut m: Manifest = serde_json::from_slice(bytes).map_err(|e| format!("manifest_format: {e}"))?;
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
    if m.engines.iter().chain(&m.classic).any(|r| !release_address(r, base, true) || !tags.insert(r.tag.to_ascii_lowercase()))
        || m.launcher.as_ref().is_some_and(|r| !release_address(r, base, false))
        || m.native.as_ref().is_some_and(|r| !native_address(r, base))
    {
        return Err("manifest_wrong".into());
    }
    m.engines.append(&mut m.classic);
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
        .user_agent(concat!("Suspect-Launcher/", env!("CARGO_PKG_VERSION")))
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

/// How long a file that another program holds is waited for.
pub(crate) const HELD_MOST: std::time::Duration = std::time::Duration::from_secs(8);

/// `act` again while another program (an antivirus that looks at what was just written, a sync program) holds the file:
/// Windows' errors 5, 32 and 33 only, until `end`. Any other error, and the last of those, is given back as it is.
pub(crate) fn while_held<T>(end: std::time::Instant, mut act: impl FnMut() -> std::io::Result<T>) -> std::io::Result<T> {
    let mut wait = std::time::Duration::from_millis(25);
    loop {
        match act() {
            Err(e) if matches!(e.raw_os_error(), Some(5 | 32 | 33)) => {
                let left = end.saturating_duration_since(std::time::Instant::now());
                if left.is_zero() {
                    return Err(e);
                }
                std::thread::sleep(wait.min(left));
                wait = (wait * 2).min(std::time::Duration::from_millis(400));
            }
            other => return other,
        }
    }
}

/// [`while_held`] for [`HELD_MOST`] from now. Blocking.
pub(crate) fn patiently<T>(act: impl FnMut() -> std::io::Result<T>) -> std::io::Result<T> {
    while_held(std::time::Instant::now() + HELD_MOST, act)
}

/// Takes away what an earlier try left in `part`: nothing of it may end up among the files of this one.
fn clear(part: &Path) -> Result<(), String> {
    match patiently(|| std::fs::remove_dir_all(part)) {
        Err(e) if e.kind() != std::io::ErrorKind::NotFound => Err(e.to_string()),
        _ => Ok(()),
    }
}

static CANCEL: AtomicBool = AtomicBool::new(false);

pub fn cancel() {
    CANCEL.store(true, Ordering::SeqCst);
}

pub fn sha256_file(path: &Path) -> Result<String, String> {
    use std::io::Read;
    let mut from = std::fs::File::open(path).map_err(|e| e.to_string())?;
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

/// A refusal that is only for now: asked again, where any other is the answer.
fn passing(status: u16) -> bool {
    matches!(status, 408 | 429 | 500..=599)
}

/// The tries in a row that may bring nothing. One that brought something begins the count again: a line that drops every
/// few minutes gets there all the same, each time from where it was.
const TRIES: u32 = 5;

/// What `work` gives, or `None` at the player's Cancel, which does not wait for a server that says nothing
/// ([`client`] gives it half a minute).
async fn unless<T>(stop: &AtomicBool, work: impl std::future::Future<Output = T>) -> Option<T> {
    let mut work = std::pin::pin!(work);
    loop {
        if stop.swap(false, Ordering::SeqCst) {
            return None;
        }
        if let Ok(done) = tokio::time::timeout(std::time::Duration::from_millis(100), work.as_mut()).await {
            return Some(done);
        }
    }
}

/// Downloads `r` into the downloads folder, going on from a part left by an earlier try, and
/// returns the file once its size and SHA-256 are the signed ones.
pub async fn download(home: &Home, r: &Release, say: &(dyn Fn(u64, u64) + Sync)) -> Result<PathBuf, String> {
    CANCEL.store(false, Ordering::SeqCst);
    download_blob(home, r, say).await
}

async fn download_blob(home: &Home, r: &Release, say: &(dyn Fn(u64, u64) + Sync)) -> Result<PathBuf, String> {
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
    let (mut most, mut tries, mut why) = (0, 0, String::from("offline"));
    while tries < TRIES {
        if tries > 0 && unless(&CANCEL, tokio::time::sleep(std::time::Duration::from_secs(1 << (tries - 1)))).await.is_none() {
            return Err("cancelled".into());
        }
        tries += 1;
        let mut have = std::fs::metadata(&part).map_or(0, |m| m.len());
        if have > r.size {
            let _ = std::fs::remove_file(&part);
            have = 0;
        }
        most = have.max(most);
        if have < r.size {
            let mut ask = c.get(&r.url);
            if have > 0 {
                ask = ask.header("Range", format!("bytes={have}-"));
            }
            why = "offline".into();
            let mut answer = match unless(&CANCEL, ask.send()).await.ok_or("cancelled")? {
                Ok(a) => a,
                Err(_) => continue,
            };
            let status = answer.status().as_u16();
            let range = answer.headers().get("Content-Range").and_then(|v| v.to_str().ok()).map(str::to_string);
            let resume = match resumes(status, have, range.as_deref(), r.size) {
                Ok(v) => v,
                Err(e) if e == "range" => {
                    let _ = std::fs::remove_file(&part);
                    continue;
                }
                Err(e) if passing(status) => {
                    why = e;
                    continue;
                }
                Err(e) => return Err(e),
            };
            let mut file = tokio::fs::OpenOptions::new().create(true).write(true).append(resume).truncate(!resume).open(&part).await.map_err(|e| e.to_string())?;
            have = if resume { have } else { 0 };
            loop {
                match unless(&CANCEL, answer.chunk()).await {
                    Some(Ok(Some(bytes))) => {
                        have += bytes.len() as u64;
                        if have > r.size {
                            drop(file);
                            let _ = std::fs::remove_file(&part);
                            return Err("download_wrong".into());
                        }
                        file.write_all(&bytes).await.map_err(|e| e.to_string())?;
                        say(have, r.size);
                    }
                    Some(Ok(None) | Err(_)) => break,
                    None => {
                        let _ = file.flush().await;
                        return Err("cancelled".into());
                    }
                }
            }
            file.flush().await.map_err(|e| e.to_string())?;
            file.sync_all().await.map_err(|e| e.to_string())?;
            // (Not from nothing: a server that cuts after every word is given a second.)
            if have > most {
                tries = 1;
            }
        }
        if CANCEL.swap(false, Ordering::SeqCst) { return Err("cancelled".into()); }
        if have == r.size {
            let p = part.clone();
            let sha = tokio::task::spawn_blocking(move || sha256_file(&p)).await.map_err(|e| e.to_string())??;
            if sha != r.sha256.to_ascii_lowercase() {
                let _ = std::fs::remove_file(&part);
                return Err("download_wrong".into());
            }
            // The whole download stays in `part` when this fails: the next try only checks it again.
            let (from, to) = (part.clone(), done.clone());
            tokio::task::spawn_blocking(move || patiently(|| std::fs::rename(&from, &to))).await.map_err(|e| e.to_string())?.map_err(|e| e.to_string())?;
            return Ok(done);
        }
    }
    Err(why)
}

/// Unpacks an engine ZIP into `versions\<tag>`: complete and checked beside it first, never over
/// a version that is there. `exe_sha256`: the signed one ("" for a local build). What was unpacked goes only when it is
/// not right: when another program holds it up (its note, its last step) it stays for the next try, which takes it if it
/// is the ZIP's, file by file.
pub fn install_engine(home: &Home, zip: &Path, tag: &str, version: &str, exe_sha256: &str, source: &str) -> Result<Installed, String> {
    if !engine::tag_ok(tag) {
        return Err("tag".into());
    }
    let dir = home.versions().join(tag);
    if dir.exists() {
        return Err("version_there".into());
    }
    let part = home.versions().join(format!("{tag}{}", engine::UNPACKING));
    let mut wrong = false;
    let done = (|| {
        if !unpacked(zip, &part).map_err(|e| e.to_string())? {
            clear(&part)?;
            std::fs::create_dir_all(&part).map_err(|e| e.to_string())?;
            unpack(zip, &part).inspect_err(|_| wrong = true)?;
        }
        finish_install(&part, tag, version, exe_sha256, source).inspect_err(|e| wrong = matches!(e.as_str(), "not_engine" | "download_wrong"))
    })();
    if wrong {
        let _ = std::fs::remove_dir_all(&part);
    }
    let mut i = done?;
    patiently(|| std::fs::rename(&part, &dir)).map_err(|e| e.to_string())?;
    i.missing = engine::missing(&dir);
    sweep(home, std::time::SystemTime::now());
    Ok(i)
}

/// Takes away, as far as it can, what installs of other versions left unpacked and nobody came back for: the window does
/// not show it. One touched in the last hour stays, for another launcher may be at it (`--cli add-engine` holds no lock).
fn sweep(home: &Home, now: std::time::SystemTime) {
    let old = |m: std::fs::Metadata| m.is_dir() && m.modified().is_ok_and(|at| now.duration_since(at).is_ok_and(|d| d.as_secs() > 3600));
    for e in std::fs::read_dir(home.versions()).into_iter().flatten().flatten() {
        if e.file_name().to_string_lossy().ends_with(engine::UNPACKING) && std::fs::symlink_metadata(e.path()).is_ok_and(old) {
            let _ = std::fs::remove_dir_all(e.path());
        }
    }
}

/// Whether `part` has every file of the ZIP as it is in it, and nothing else but the note of the install: what an
/// earlier try unpacked and could not put in its place. An error: another program still holds a file, so it is not known.
fn unpacked(zip: &Path, part: &Path) -> std::io::Result<bool> {
    fn count(dir: &Path) -> Option<usize> {
        let mut files = 0;
        for e in std::fs::read_dir(dir).ok()? {
            let e = e.ok()?;
            let kind = e.file_type().ok()?;
            files += if kind.is_dir() { count(&e.path())? } else if kind.is_file() { 1 } else { return None };
        }
        Some(files)
    }
    if !std::fs::symlink_metadata(part).is_ok_and(|m| m.is_dir()) {
        return Ok(false);
    }
    let mut held = None;
    let mut open = |file: &Path| patiently(|| std::fs::File::open(file)).map_err(|e| held = Some(e).filter(|e| matches!(e.raw_os_error(), Some(32 | 33)))).ok();
    let mut same = || -> Option<bool> {
        let mut z = zip::ZipArchive::new(open(zip)?).ok()?;
        let note = PathBuf::from(engine::NOTE);
        let mut names = std::collections::BTreeSet::new();
        for i in 0..z.len() {
            let mut f = z.by_index(i).ok()?;
            let name = f.enclosed_name().filter(|_| !f.is_symlink())?;
            if f.is_dir() {
                continue;
            }
            let file = part.join(&name);
            // The same name twice, or the note's: not told apart here.
            if name == note || !names.insert(name) || std::fs::symlink_metadata(&file).ok()?.len() != f.size() {
                return Some(false);
            }
            // (open from here on, so that nobody shuts it before it is read)
            let _open = open(&file)?;
            let mut h = Sha256::new();
            std::io::copy(&mut f, &mut h).ok()?;
            if sha256_file(&file).ok()? != hex::encode(h.finalize()) {
                return Some(false);
            }
        }
        // The note may not have come to be written.
        Some(count(part)? == names.len() + usize::from(part.join(note).is_file()))
    };
    let same = same() == Some(true);
    held.map_or(Ok(same), Err)
}

fn finish_install(part: &Path, tag: &str, version: &str, exe_sha256: &str, source: &str) -> Result<Installed, String> {
    let exe = home::engine_exe(part);
    if !exe.is_file() {
        return Err("not_engine".into());
    }
    // Each is held open while it is looked at: from then on no other program can shut it.
    let open = |file: &Path| patiently(|| std::fs::File::open(file)).map_err(|e| e.to_string());
    let _exe = open(&exe)?;
    let sha = sha256_file(&exe)?;
    if !exe_sha256.is_empty() && sha != exe_sha256.to_ascii_lowercase() {
        return Err("download_wrong".into());
    }
    // The one for Zen 5 is the one its package names, or it is not played.
    let info = match patiently(|| std::fs::read(part.join("build-info.json"))) {
        Err(e) if e.kind() != std::io::ErrorKind::NotFound => return Err(e.to_string()),
        info => info.unwrap_or_default(),
    };
    if let Some(zen5) = home::engine_zen5(part) {
        let _zen5 = open(&zen5)?;
        if sha256_file(&zen5)? != said(&info, "znver5_sha256") {
            return Err("download_wrong".into());
        }
    }
    let i = Installed { tag: tag.into(), version: version.into(), source: source.into(), exe_sha256: sha, installed: home::now(), settings: dialect::read_from(&exe).into(), shaders: said(&info, "shaders"), missing: Vec::new() };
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
        return Err("version_there".into());
    }
    let release = !version.contains('-') && value.get("dirty").and_then(|v| v.as_bool()) == Some(false);
    let base = if release && there.is_none() && !home.versions().join(&plain).exists() { plain } else { format!("v{version}-local-{}", &sha[..8]) };
    let tag = if engine::tag_ok(&base) { base } else { return Err("tag".into()) };
    if from.is_file() {
        return install_engine(home, from, &tag, &version, &sha, source);
    }
    let dir = home.versions().join(&tag);
    if dir.exists() {
        return Err("version_there".into());
    }
    let part = home.versions().join(format!("{tag}{}", engine::UNPACKING));
    clear(&part)?;
    let done = copy_tree(from, &part).and_then(|()| finish_install(&part, &tag, &version, &sha, source));
    // (when this fails only the copy goes: the player's own folder is as it was)
    match done.and_then(|i| patiently(|| std::fs::rename(&part, &dir)).map(|()| i).map_err(|e| e.to_string())) {
        Ok(mut i) => {
            i.missing = engine::missing(&dir);
            sweep(home, std::time::SystemTime::now());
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

/// The files of the ZIP, below `to`; a name that would leave it, a link or a huge archive is refused.
fn unpack(zip: &Path, to: &Path) -> Result<(), String> {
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

/// The first file below `dir` that another program has open in a way that it cannot be deleted. Only asks: no file is
/// changed, and a link is not followed.
fn in_use(dir: &Path) -> Option<String> {
    use std::os::windows::fs::OpenOptionsExt;
    // DELETE, and FILE_WRITE_DATA: Windows refuses the last one of a library that a program has loaded.
    const ASKED: u32 = 0x0001_0000 | 0x0002;
    std::fs::read_dir(dir).ok()?.flatten().find_map(|e| match e.file_type() {
        Ok(kind) if kind.is_dir() => in_use(&e.path()),
        Ok(kind) if kind.is_file() => {
            let asked = patiently(|| match std::fs::OpenOptions::new().access_mode(ASKED).share_mode(7).open(e.path()) {
                Err(e) if e.raw_os_error() == Some(32) => Err(e),
                _ => Ok(()),
            });
            asked.err().map(|why| format!("{}: {why}", e.file_name().to_string_lossy()))
        }
        _ => None,
    })
}

/// Deletes a version's own folder (the caches and saved games are elsewhere, and the mods in it go to the backups first).
/// All of it or nothing: with a file in use nothing is moved, and the version stays whole and in the list.
pub fn remove_engine(home: &Home, tag: &str) -> Result<(), String> {
    let dir = home.versions().join(tag);
    if !engine::tag_ok(tag) || !std::fs::symlink_metadata(&dir).is_ok_and(|m| m.is_dir()) {
        return Err("tag".into());
    }
    if let Some(file) = in_use(&dir) {
        return Err(format!("mods:{file}"));
    }
    crate::mods::keep(home, tag)?;
    std::fs::remove_dir_all(dir).map_err(|e| e.to_string())
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::home::scratch::Scratch;
    use crate::home::{ENGINE_EXE, ENGINE_ZEN5};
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
        // The package and the launcher under their names from 3.0.0 on, and under the ones before.
        for (file, engine) in [("Suspect-Classic-1.2.0.zip", true), ("VIctory-Suspect-Engine-1.2.0.zip", true), ("Suspect-Launcher.exe", false), ("VIctory-Suspect-Launcher.exe", false)] {
            r.url = format!("{RELEASES}v1.2.0/{file}");
            assert_eq!((release_address(&r, RELEASES, true), release_address(&r, RELEASES, false)), (engine, !engine), "{file}");
        }
        for other in ["Suspect-Classic-1.2.1.zip", "Suspect-Engine-1.2.0.zip", "VIctory-Suspect-Classic-1.2.0.zip", "suspect-launcher.exe", "Suspect-Launcher (1).exe"] {
            r.url = format!("{RELEASES}v1.2.0/{other}");
            assert!(!release_address(&r, RELEASES, true) && !release_address(&r, RELEASES, false), "{other}");
        }
        r.url = format!("{RELEASES}v1.2.0/VIctory-Suspect-Launcher.exe").replace("DKSus17/Suspect", "other/other");
        assert!(!release_address(&r, RELEASES, false));
        // Native is one file of its own name, and of no other.
        let native = |file: &str| native_address(&Release { url: format!("{RELEASES}v3.0.0/{file}"), version: "3.0.0".into(), tag: "v3.0.0".into(), ..release("v3.0.0") }, RELEASES);
        assert!(native("Suspect-Native-3.0.0.exe"));
        for other in ["VIctory-Suspect-Native-3.0.0.exe", "Suspect-Native-3.0.1.exe", "suspect-native.exe", "Suspect-Native-3.0.0.exe.zip"] {
            assert!(!native(other), "{other}");
        }
    }

    /// What `verify` asks of each release in every published launcher from 1.2.0 to 2.4.0, copied from the source of
    /// 2.4.0 (`update.rs:115-137` and `:235-236` of its tag): they all still read the same `stable.json`.
    fn the_rule_of_2_4_0(m: &Manifest) -> bool {
        let address = |r: &Release, engine_package: bool| {
            if !own_address(&r.url, RELEASES) || !hex64(&r.sha256) || !(1..=DOWNLOAD_MOST).contains(&r.size) {
                return false;
            }
            let Some((release, file)) = r.url[RELEASES.len()..].split_once('/') else { return false };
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
                    && r.runtime.as_ref().is_none_or(|rt| rt.valid(r, RELEASES))
            } else {
                file == "VIctory-Suspect-Launcher.exe" && r.runtime.is_none()
            }
        };
        let mut tags = std::collections::BTreeSet::new();
        !(m.engines.iter().any(|r| !address(r, true) || !tags.insert(r.tag.to_ascii_lowercase())) || m.launcher.as_ref().is_some_and(|r| !address(r, false)))
    }

    /// The list of 3.0.0 as it is published: the launcher under the name the earlier ones ask for, their engines
    /// where they look for them, and Classic 3.0.0 and Native where only this launcher looks.
    fn list_of_3_0_0() -> Manifest {
        let classic = Release { url: format!("{RELEASES}v3.0.0/Suspect-Classic-3.0.0.zip"), min_launcher: "3.0.0".into(), ..release("v3.0.0") };
        let launcher = Release { url: format!("{RELEASES}v3.0.0/VIctory-Suspect-Launcher.exe"), exe_sha256: String::new(), ..release("v3.0.0") };
        let native = Release { url: format!("{RELEASES}v3.0.0/Suspect-Native-3.0.0.exe"), version: "3.0.0".into(), ..release("v3.0.0") };
        Manifest { engines: vec![release("v2.4.0"), release("v2.3.0")], classic: vec![classic], launcher: Some(launcher), native: Some(native), ..manifest() }
    }

    #[test]
    fn the_list_of_3_0_0_is_read_by_this_launcher_and_by_the_ones_before() {
        let m = list_of_3_0_0();
        // What a launcher before 3.0.0 reads of it: the two keys it does not know are not there for it.
        let text = serde_json::to_string(&m).unwrap();
        assert!(text.contains("\"classic\":[") && text.contains("\"native\":{"), "{text}");
        let as_before = |m: &Manifest| -> Manifest {
            let mut read: Manifest = serde_json::from_str(&serde_json::to_string(m).unwrap()).unwrap();
            (read.classic, read.native) = (Vec::new(), None);
            read
        };
        assert!(the_rule_of_2_4_0(&as_before(&m)), "an earlier launcher takes the list, and sees the launcher of 3.0.0");
        assert_eq!(as_before(&m).engines.iter().map(|r| r.tag.as_str()).collect::<Vec<_>>(), ["v2.4.0", "v2.3.0"]);
        // This one has every engine in one list, the new one among them, and writes them back as one.
        let read = check(&m, &key(1), 100, 0).unwrap();
        assert_eq!(read.engines.iter().map(|r| r.tag.as_str()).collect::<Vec<_>>(), ["v2.4.0", "v2.3.0", "v3.0.0"]);
        assert!(read.classic.is_empty() && !serde_json::to_string(&read).unwrap().contains("classic"));
        assert_eq!(recommended(&read, None).map(|r| r.url.as_str()), Some(format!("{RELEASES}v3.0.0/Suspect-Classic-3.0.0.zip").as_str()));
        // One new name among the engines of the earlier launchers, and every one of them refuses the whole list.
        let mut wrong = m.clone();
        wrong.engines.push(wrong.classic.remove(0));
        assert!(!the_rule_of_2_4_0(&as_before(&wrong)) && check(&wrong, &key(1), 100, 0).is_ok());
        let mut wrong = m.clone();
        wrong.launcher.as_mut().unwrap().url = format!("{RELEASES}v3.0.0/Suspect-Launcher.exe");
        assert!(!the_rule_of_2_4_0(&as_before(&wrong)) && check(&wrong, &key(1), 100, 0).is_ok());
        // A version named in both lists is one too many, and the new list is checked as the other is.
        let mut twice = m.clone();
        twice.classic[0].tag = "v2.4.0".into();
        assert!(twice.classic.iter().all(|r| release_address(r, RELEASES, true)), "nothing else is wrong with it");
        assert_eq!(check(&twice, &key(1), 100, 0).unwrap_err(), "manifest_wrong");
        for spoil in [(|r: &mut Release| r.url = "https://example.com/other/v3.0.0/Suspect-Classic-3.0.0.zip".into()) as fn(&mut Release), |r| r.sha256 = "00".into(), |r| r.exe_sha256.clear()] {
            let mut bad = m.clone();
            spoil(&mut bad.classic[0]);
            assert_eq!(check(&bad, &key(1), 100, 0).unwrap_err(), "manifest_wrong");
        }
    }

    /// The scripts that make a release give the engine's ZIP the name it is downloaded by, and look for that one.
    #[test]
    fn the_release_scripts_name_the_engine_as_it_is_downloaded() {
        let named = |file: &str, version: &str| {
            let text = std::fs::read_to_string(Path::new(env!("CARGO_MANIFEST_DIR")).join("../..").join(file)).unwrap_or_else(|e| panic!("{file}: {e}"));
            // Under the name of 3.0.0 or the one before, whichever the file has. (Suspect Native's source is not the engine's package.)
            let pieces: Vec<&str> = text.split("Suspect-").collect();
            let names: Vec<String> = pieces.windows(2).filter_map(|w| Some(format!("{}Suspect-{}.zip", if w[0].ends_with("VIctory-") { "VIctory-" } else { "" }, w[1].split_once(".zip")?.0)))
                .filter(|n| n.contains(version) && !n.contains("-Native-") && !n.contains(char::is_whitespace)).collect();
            assert!(!names.is_empty(), "{file} names no package");
            for name in names {
                let mut r = release("v2.0.0");
                r.url = format!("{RELEASES}v2.0.0/{}", name.replace(version, "2.0.0"));
                assert!(release_address(&r, RELEASES, true), "{file}: {name}");
            }
        };
        named("scripts/package-engine.ps1", "$($info.version)");
        named("scripts/package-engine.ps1", "<version>");
        named("scripts/package-release.ps1", "$($info.version)");
        named("launcher/NOTICE.md", "<version>");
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
        // Nothing of others is fetched: their releases do not lead there.
        assert!(!redirect_allowed(&[url("https://github.com/other/other/releases/download/v1/other.zip")], &cdn));
        // But VIrage's one package.
        assert!(redirect_allowed(&[url(crate::virage::URL)], &cdn));
        assert!(!redirect_allowed(&[url(&crate::virage::URL.replace("v1.1.2", "v1.0.1"))], &cdn));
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
        // A build of the later engines may have any number: an earlier one is no step forward from it.
        let build = Installed { version: "0.1.0".into(), settings: dialect::TOML.into(), ..Default::default() };
        assert!(recommended(&m, Some(&build)).is_none());
        m.engines.push(release("v2.0.0"));
        assert_eq!(recommended(&m, Some(&build)).unwrap().tag, "v2.0.0");
    }

    #[test]
    fn nobody_is_offered_an_engine_older_than_the_launchers_own() {
        let mut m = manifest();
        m.engines = vec![release("v1.2.0"), release("v1.1.0")];
        let own = release("v2.0.0");
        assert!(offered(&m, None, Some(&own)).is_none());
        assert_eq!(offered(&m, None, None).unwrap().tag, "v1.2.0");
        let installed = Installed { version: "1.1.0".into(), ..Default::default() };
        assert!(offered(&m, Some(&installed), Some(&own)).is_none(), "the launcher's own is newer than both");
        assert_eq!(offered(&m, Some(&installed), None).unwrap().tag, "v1.2.0");
        m.engines.push(release("v2.0.0"));
        assert_eq!(offered(&m, None, Some(&own)).unwrap().tag, "v2.0.0");
        assert_eq!(offered(&m, Some(&installed), Some(&own)).unwrap().tag, "v2.0.0");
        m.engines.push(release("v2.0.1"));
        for has in ["1.1.0", "1.2.0", "2.0.0"] {
            let i = Installed { version: has.into(), ..Default::default() };
            assert_eq!(offered(&m, Some(&i), Some(&own)).unwrap().tag, "v2.0.1", "{has}");
        }
        assert_eq!(offered(&m, None, Some(&own)).unwrap().tag, "v2.0.1");
        let last = Installed { version: "2.0.1".into(), ..Default::default() };
        assert!(offered(&m, Some(&last), Some(&own)).is_none());
    }

    /// What the players have when 2.1.0 comes out: 2.0.1, or its beta added by hand. Both go on to it, launcher and
    /// engine, and nobody who has it goes back to the beta.
    #[test]
    fn a_finished_version_follows_its_beta_and_the_one_before() {
        let has = |version: &str| Installed { version: version.into(), settings: dialect::TOML.into(), ..Default::default() };
        let mut m = manifest();
        m.engines = vec![release("v2.1.0")];
        for (version, own) in [("2.0.1", "v2.0.1"), ("2.1.0-beta", "v2.1.0-beta"), ("2.1.0-beta", "v2.0.1"), ("2.0.1", "v2.1.0")] {
            let tag = offered(&m, Some(&has(version)), Some(&release(own))).map(|r| r.tag.as_str());
            assert_eq!(tag, Some("v2.1.0"), "{version} with the launcher of {own}");
            // The launcher asks the same of its own number.
            assert!(engine::version_key("2.1.0") > engine::version_key(version), "{version}");
        }
        assert!(offered(&m, Some(&has("2.1.0")), Some(&release("v2.1.0"))).is_none());
        for older in ["v2.1.0-beta", "v2.0.1"] {
            m.engines = vec![release(older)];
            assert!(offered(&m, Some(&has("2.1.0")), Some(&release("v2.1.0"))).is_none(), "{older}");
            assert!(offered(&m, None, Some(&release("v2.1.0"))).is_none(), "{older}, and no engine yet");
        }
    }
    /// `mantenimiento/preparar_github.py` signs and checks the list of a release here, so that what a player's
    /// launcher will say of it is known before it is published. The key's 32 bytes come by the standard input
    /// and are never written or said.
    #[test]
    #[ignore = "run by mantenimiento/preparar_github.py"]
    fn publishers_list() {
        let of = |name: &str| std::env::var(name).unwrap_or_else(|_| panic!("{name} is not set"));
        let trusted = std::fs::read_to_string(of("SUSPECT_LIST_KEYS")).expect("LIST_KEYS_UNREADABLE");
        let trusted = keys(trusted.trim_start_matches('\u{feff}'));
        let list = PathBuf::from(of("SUSPECT_LIST"));
        let bytes = std::fs::read(&list).expect("LIST_UNREADABLE");
        let sig = PathBuf::from(format!("{}.sig", list.display()));
        // `0` for the list published before: only its signature and its addresses count, not its day.
        let now = if of("SUSPECT_LIST_DO") == "previous" { 0 } else { home::now() };
        let last = of("SUSPECT_LIST_LAST").parse().expect("LIST_LAST");
        if of("SUSPECT_LIST_DO") == "sign" {
            use std::io::Read;
            let mut seed = [0u8; 32];
            std::io::stdin().read_exact(&mut seed).expect("LIST_NO_KEY");
            let signer = SigningKey::from_bytes(&seed);
            seed.fill(0);
            assert!(trusted.contains(&signer.verifying_key()), "LIST_KEY_IS_NOT_THE_PAIR");
            let signature = hex::encode(signer.sign(&bytes).to_bytes());
            verify(&bytes, &signature, &trusted, "stable", now, last, RELEASES).expect("LIST_REFUSED");
            std::fs::write(&sig, signature + "\n").expect("LIST_NOT_WRITTEN");
        }
        let signature = std::fs::read_to_string(&sig).expect("LIST_UNSIGNED");
        let m = verify(&bytes, &signature, &trusted, "stable", now, last, RELEASES).expect("LIST_REFUSED");
        println!("LIST_ACCEPTED serial={} engines={}", m.serial, m.engines.len());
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
            (|m: &mut Manifest| m.project = "victory-other".into()) as fn(&mut Manifest),
            |m| m.channel = "experimental".into(),
            |m| m.engines[0].url = "https://example.com/other/v2.5.0/x.zip".into(),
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
        assert!([429, 500, 503].into_iter().all(passing) && ![200, 206, 403, 404, 416].into_iter().any(passing));
    }

    #[test]
    fn a_cancel_does_not_wait_for_the_server() {
        let runtime = tokio::runtime::Builder::new_current_thread().enable_all().build().unwrap();
        let stop = AtomicBool::new(false);
        assert_eq!(runtime.block_on(unless(&stop, async { 7 })), Some(7));
        let said = std::thread::scope(|s| {
            s.spawn(|| {
                std::thread::sleep(std::time::Duration::from_millis(150));
                stop.store(true, Ordering::SeqCst);
            });
            runtime.block_on(unless(&stop, std::future::pending::<()>()))
        });
        assert!(said.is_none() && !stop.load(Ordering::SeqCst), "and it is not left for the next download");
    }

    /// What a download is once it is whole, without asking the network for anything.
    #[test]
    fn a_whole_download_is_kept_only_when_it_is_the_one_asked_for() {
        let s = Scratch::new("download");
        let runtime = tokio::runtime::Builder::new_current_thread().enable_all().build().unwrap();
        let r = Release { url: "http://127.0.0.1/x.zip".into(), size: 4, sha256: hex::encode(Sha256::digest(b"good")), ..Default::default() };
        let done = s.0.downloads().join(format!("{}.bin", r.sha256));
        let part = done.with_extension("part");
        std::fs::create_dir_all(s.0.downloads()).unwrap();
        std::fs::write(&part, b"evil").unwrap();
        assert_eq!(runtime.block_on(download_blob(&s.0, &r, &|_, _| {})), Err("download_wrong".into()));
        assert!(!part.exists() && !done.exists());
        std::fs::write(&part, b"good").unwrap();
        assert_eq!(runtime.block_on(download_blob(&s.0, &r, &|_, _| {})), Ok(done.clone()));
        // One that was changed after it was kept is not taken for it, whatever the download beside it is.
        std::fs::write(&done, b"evil").unwrap();
        std::fs::write(&part, b"bad!").unwrap();
        assert_eq!(runtime.block_on(download_blob(&s.0, &r, &|_, _| {})), Err("download_wrong".into()));
    }
    fn package(path: &Path, entries: &[(&str, &[u8])]) {
        let mut z = zip::ZipWriter::new(std::fs::File::create(path).unwrap());
        for (name, bytes) in entries {
            z.start_file(*name, zip::write::SimpleFileOptions::default()).unwrap();
            z.write_all(bytes).unwrap();
        }
        z.finish().unwrap();
    }

    /// A package from before 3.0.0 has the engine under its name of then: it is installed, and found, as it is.
    #[test]
    fn a_package_is_installed_under_the_name_its_engine_has() {
        let s = Scratch::new("install-names");
        let sha = |bytes: &[u8]| hex::encode(Sha256::digest(bytes));
        let info = format!("{{\"znver5_sha256\":\"{}\"}}", sha(b"for zen 5"));
        for (tag, n) in [("v3.0.0", 0), ("v2.4.0", 1)] {
            let (zip, exe, zen5) = (s.0.root.join(format!("{tag}.zip")), home::ENGINE_NAMES[n], home::ENGINE_ZEN5_NAMES[n]);
            package(&zip, &[(exe, b"program"), (zen5, b"for zen 5"), ("build-info.json", info.as_bytes())]);
            let i = install_engine(&s.0, &zip, tag, &tag[1..], &sha(b"program"), "signed").unwrap();
            let dir = s.0.versions().join(tag);
            assert_eq!((i.exe_sha256, home::engine_exe(&dir), home::engine_zen5(&dir)), (sha(b"program"), dir.join(exe), Some(dir.join(zen5))), "{tag}");
        }
        assert_eq!(engine::installed(&s.0).len(), 2);
        // Its build for Zen 5 is still the one its package names, under the earlier name too.
        let zip = s.0.root.join("other.zip");
        package(&zip, &[(home::ENGINE_NAMES[1], b"program"), (home::ENGINE_ZEN5_NAMES[1], b"another"), ("build-info.json", info.as_bytes())]);
        assert_eq!(install_engine(&s.0, &zip, "v2.3.0", "2.3.0", &sha(b"program"), "signed").unwrap_err(), "download_wrong");
        // And a package with neither name is no engine.
        package(&zip, &[("suspect.exe", b"program")]);
        assert_eq!(install_engine(&s.0, &zip, "v2.2.0", "2.2.0", &sha(b"program"), "signed").unwrap_err(), "not_engine");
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

    /// As an antivirus or a sync program does: the file open, and nobody else let near it.
    fn hold(file: &Path) -> std::fs::File {
        use std::os::windows::fs::OpenOptionsExt;
        std::fs::OpenOptions::new().read(true).share_mode(0).open(file).unwrap()
    }

    #[test]
    fn a_file_held_for_a_moment_is_waited_for() {
        use std::time::{Duration, Instant};
        let s = Scratch::new("update-held");
        let (from, to) = (s.0.root.join("a"), s.0.root.join("b"));
        std::fs::write(&from, "x").unwrap();
        let (held, start) = (hold(&from), Instant::now());
        let other = std::thread::spawn(move || {
            std::thread::sleep(Duration::from_millis(1600));
            drop(held);
        });
        patiently(|| std::fs::rename(&from, &to)).unwrap();
        assert!(start.elapsed() >= Duration::from_millis(1500) && start.elapsed() < HELD_MOST, "{:?}", start.elapsed());
        other.join().unwrap();
        // Held all along: Windows' own error once the time is over, and the file is where it was.
        let (held, start) = (hold(&to), Instant::now());
        let e = while_held(start + Duration::from_millis(300), || std::fs::rename(&to, &from)).unwrap_err();
        assert!(e.raw_os_error() == Some(32) && start.elapsed() >= Duration::from_millis(300) && start.elapsed() < Duration::from_secs(3), "{e} {:?}", start.elapsed());
        drop(held);
        assert!(to.is_file() && !from.exists());
        // Any other error is no reason to wait.
        let start = Instant::now();
        assert_eq!(patiently(|| std::fs::rename(&from, &to)).unwrap_err().kind(), std::io::ErrorKind::NotFound);
        let mut tries = 0;
        assert!(patiently(|| -> std::io::Result<()> { tries += 1; Err(std::io::Error::from_raw_os_error(112)) }).is_err());
        assert!(tries == 1 && start.elapsed() < Duration::from_secs(1), "a full disk is said at once");
        for code in [5, 32, 33] {
            let mut tries = 0;
            patiently(|| { tries += 1; if tries < 3 { Err(std::io::Error::from_raw_os_error(code)) } else { Ok(()) } }).unwrap();
            assert_eq!(tries, 3, "{code}");
        }
    }

    #[test]
    fn an_install_waits_for_a_held_file_and_what_was_unpacked_is_not_lost() {
        use std::time::Duration;
        let s = Scratch::new("update-kept");
        let zip = s.0.root.join("e.zip");
        let sha = hex::encode(Sha256::digest(b"program"));
        package(&zip, &[(ENGINE_EXE, b"program"), ("D3D12/D3D12Core.dll", b"core"), ("SDL3.dll", b"sdl")]);
        let install = |tag: &str| install_engine(&s.0, &zip, tag, "1.0.0", &sha, "signed");
        install("v0.9.0").unwrap();
        // Unpacked by a try whose last step failed; a file of it is still held for a moment.
        let part = s.0.versions().join("v1.0.0.unpacking");
        let again = || {
            let _ = std::fs::remove_dir_all(&part);
            std::fs::create_dir_all(&part).unwrap();
            unpack(&zip, &part).unwrap();
            finish_install(&part, "v1.0.0", "1.0.0", &sha, "signed").unwrap();
        };
        again();
        assert!(unpacked(&zip, &part).unwrap());
        assert_eq!(engine::installed(&s.0).len(), 1, "not a version to play before it is in its place");
        use std::os::windows::fs::OpenOptionsExt;
        // (read by another, as a scanner does: it can be read here too, and its folder cannot be moved)
        let held = std::fs::OpenOptions::new().read(true).share_mode(1).open(part.join("D3D12").join("D3D12Core.dll")).unwrap();
        let other = std::thread::spawn(move || {
            std::thread::sleep(Duration::from_millis(1200));
            drop(held);
        });
        let made = std::fs::metadata(part.join("SDL3.dll")).unwrap().modified().unwrap();
        install("v1.0.0").unwrap();
        other.join().unwrap();
        let dir = s.0.versions().join("v1.0.0");
        assert_eq!(std::fs::metadata(dir.join("SDL3.dll")).unwrap().modified().unwrap(), made, "not unpacked again");
        assert!(!part.exists() && engine::installed(&s.0).len() == 2);

        // Held for as long as it is waited for: the error, what was unpacked, and the version before as it was.
        remove_engine(&s.0, "v1.0.0").unwrap();
        again();
        let held = std::fs::OpenOptions::new().read(true).share_mode(1).open(part.join("SDL3.dll")).unwrap();
        assert!(install("v1.0.0").is_err());
        assert!(!dir.exists() && unpacked(&zip, &part).unwrap());
        assert_eq!(engine::installed(&s.0).iter().map(|i| i.tag.as_str()).collect::<Vec<_>>(), ["v0.9.0"]);
        assert_eq!(std::fs::read(s.0.versions().join("v0.9.0").join(ENGINE_EXE)).unwrap(), b"program");
        drop(held);
        install("v1.0.0").unwrap();
        remove_engine(&s.0, "v1.0.0").unwrap();

        // Only the ZIP's own files are taken: one changed, added or missing and all is unpacked afresh.
        for spoil in [
            &(|| std::fs::write(part.join("SDL3.dll"), "bad").unwrap()) as &dyn Fn(),
            &|| std::fs::write(part.join("D3D12").join("more.dll"), "x").unwrap(),
            &|| std::fs::remove_file(part.join("SDL3.dll")).unwrap(),
        ] {
            again();
            spoil();
            assert!(!unpacked(&zip, &part).unwrap());
            install("v1.0.0").unwrap();
            assert!(std::fs::read(dir.join("SDL3.dll")).unwrap() == b"sdl" && !dir.join("D3D12").join("more.dll").exists());
            remove_engine(&s.0, "v1.0.0").unwrap();
        }
        // And the signed SHA-256 counts as before.
        again();
        assert_eq!(install_engine(&s.0, &zip, "v1.0.0", "1.0.0", &"0".repeat(64), "signed").unwrap_err(), "download_wrong");
        assert!(!part.exists() && !dir.exists());
    }

    /// The note is written last, just when a scanner looks at what is new.
    #[test]
    fn a_held_note_or_file_does_not_take_what_was_unpacked_with_it() {
        use std::time::{Duration, Instant};
        let s = Scratch::new("update-note");
        let zip = s.0.root.join("e.zip");
        let sha = hex::encode(Sha256::digest(b"program"));
        package(&zip, &[(ENGINE_EXE, b"program"), ("build-info.json", b"{}"), ("SDL3.dll", b"sdl")]);
        let install = || install_engine(&s.0, &zip, "v1.0.0", "1.0.0", &sha, "signed");
        let (part, dir) = (s.0.versions().join("v1.0.0.unpacking"), s.0.versions().join("v1.0.0"));
        std::fs::create_dir_all(&part).unwrap();
        unpack(&zip, &part).unwrap();
        assert!(unpacked(&zip, &part).unwrap(), "without a note yet");
        let made = std::fs::metadata(part.join("SDL3.dll")).unwrap().modified().unwrap();
        let there = || std::fs::metadata(part.join("SDL3.dll")).is_ok_and(|m| m.modified().unwrap() == made);
        std::fs::write(part.join(engine::NOTE), "half").unwrap();
        // The whole time: the error, and all of it stays. The program as much as the note.
        for name in [engine::NOTE, ENGINE_EXE] {
            let (held, start) = (hold(&part.join(name)), Instant::now());
            let e = install().unwrap_err();
            assert!(e.contains("32") && start.elapsed() < HELD_MOST + Duration::from_secs(4), "{name}: {e} {:?}", start.elapsed());
            drop(held);
            assert!(there() && !dir.exists(), "{name}");
        }
        // For a moment: waited for, and nothing is unpacked again.
        let held = hold(&part.join(engine::NOTE));
        let other = std::thread::spawn(move || {
            std::thread::sleep(Duration::from_millis(700));
            drop(held);
        });
        install().unwrap();
        other.join().unwrap();
        assert_eq!(std::fs::metadata(dir.join("SDL3.dll")).unwrap().modified().unwrap(), made);
        assert_eq!(engine::noted(&dir).exe_sha256, sha);
    }

    #[test]
    fn what_another_version_left_unpacked_goes_after_an_install() {
        use std::time::{Duration, SystemTime};
        let s = Scratch::new("update-sweep");
        let zip = s.0.root.join("e.zip");
        package(&zip, &[(ENGINE_EXE, b"program")]);
        let left = |tag: &str, ago: u64| {
            use std::os::windows::fs::OpenOptionsExt;
            let dir = s.0.versions().join(tag);
            std::fs::create_dir_all(dir.join("D3D12")).unwrap();
            std::fs::write(dir.join(ENGINE_EXE), "x").unwrap();
            // (FILE_FLAG_BACKUP_SEMANTICS: a folder can be opened)
            let open = std::fs::OpenOptions::new().write(true).custom_flags(0x0200_0000).open(&dir).unwrap();
            open.set_modified(SystemTime::now() - Duration::from_secs(ago)).unwrap();
            dir
        };
        let (old, recent, version) = (left("v0.9.0.unpacking", 7200), left("v0.9.1.unpacking", 60), left("v0.8.0", 7200));
        assert!(install_engine(&s.0, &zip, "v1.0.0", "1.0.0", &"0".repeat(64), "signed").is_err());
        assert!(old.exists(), "only after one that went well");
        install_engine(&s.0, &zip, "v1.0.0", "1.0.0", "", "signed").unwrap();
        assert!(!old.exists() && recent.exists() && version.join(ENGINE_EXE).is_file());
        assert_eq!(engine::installed(&s.0).len(), 2);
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
        let other = info.replace(PROJECT, "victory-other");
        package(&zip, &[(ENGINE_EXE, b"program"), ("build-info.json", other.as_bytes())]);
        assert_eq!(install_local(&s.0, &zip).unwrap_err(), "not_engine");
    }

    #[test]
    fn an_update_says_whether_the_shaders_serve_on() {
        let s = Scratch::new("update-words");
        let cache = s.0.root.join("suspect-cache-2");
        let (one, other) = ("ab".repeat(32), "cd".repeat(32));
        let release = |version: &str, shaders: &str| Release { version: version.into(), shaders: shaders.into(), ..Default::default() };
        let keeps = |version: &str, shaders: &str| keeps_shaders(&release(version, shaders), &cache);
        assert_eq!((keeps("2.0.0", &one), keeps("2.0.0", ""), keeps("1.2.1", &one)), (Some(false), Some(false), None), "nothing there yet");
        std::fs::create_dir_all(cache.join("shaders")).unwrap();
        assert_eq!(keeps("2.0.1", &one), None, "made by an engine without a word");
        engine::note_shaders(&cache, "");
        assert_eq!(keeps("2.0.1", &one), None);
        engine::note_shaders(&cache, &one);
        assert_eq!((keeps("2.0.1", &one.to_uppercase()), keeps("2.1.0", &other), keeps("1.2.1", &one)), (Some(true), Some(false), None));
        for unknown in ["", "ab", &"zz".repeat(32)] {
            assert_eq!(keeps("2.0.1", unknown), None, "{unknown}");
        }
        // Back from another one: what the first made is still there.
        engine::note_shaders(&cache, &other);
        assert_eq!((keeps("2.0.1", &one), keeps("2.1.0", &other)), (Some(true), Some(true)));
        // As `tools::shader_cache::clear` leaves it.
        std::fs::remove_file(cache.join(engine::MARKS)).unwrap();
        std::fs::remove_dir_all(cache.join("shaders")).unwrap();
        assert_eq!((keeps("2.0.1", &one), engine::shaders_made(&cache).len()), (Some(false), 0), "cleared");
        // A manifest without the word is read as before, and none is written into one.
        let old: Release = serde_json::from_str(r#"{"version":"1.2.0","tag":"v1.2.0","url":"","size":1,"sha256":""}"#).unwrap();
        assert!(old.shaders.is_empty() && !serde_json::to_string(&old).unwrap().contains("shaders"));
    }

    #[test]
    fn the_program_for_zen_5_has_to_be_the_one_its_package_names() {
        let s = Scratch::new("update-zen5");
        let (program, zen5) = (&b"MZ suspect.toml"[..], &b"MZ zen5"[..]);
        let sha = |b: &[u8]| hex::encode(Sha256::digest(b));
        let zip = |name: &str, word: &str| {
            let at = s.0.root.join(name);
            let info = format!("{{\"project\":\"{PROJECT}\",\"version\":\"2.0.1\",\"dirty\":false,\"sha256\":\"{}\"{word}}}", sha(program));
            package(&at, &[(ENGINE_EXE, program), (ENGINE_ZEN5, zen5), ("build-info.json", info.as_bytes())]);
            at
        };
        for (name, word) in [("without.zip", String::new()), ("other.zip", format!(",\"znver5_sha256\":\"{}\"", sha(b"another")))] {
            assert_eq!(install_local(&s.0, &zip(name, &word)).unwrap_err(), "download_wrong", "{name}");
            assert!(engine::installed(&s.0).is_empty(), "nothing of it stays");
        }
        let i = install_local(&s.0, &zip("right.zip", &format!(",\"znver5_sha256\":\"{}\"", sha(zen5)))).unwrap();
        assert!(s.0.versions().join(&i.tag).join(ENGINE_ZEN5).is_file() && i.exe_sha256 == sha(program));
    }

    #[test]
    fn an_installed_engine_keeps_what_its_package_says_of_the_shaders() {
        let s = Scratch::new("update-shaders");
        let (program, key) = (&b"MZ suspect.toml"[..], "AB".repeat(32));
        let sha = hex::encode(Sha256::digest(program));
        for (n, (word, noted)) in [(format!(",\"shaders\":\"{key}\""), key.to_lowercase()), (String::new(), String::new()), (",\"shaders\":\"no\"".into(), String::new())].into_iter().enumerate() {
            let zip = s.0.root.join(format!("{n}.zip"));
            let info = format!("{{\"project\":\"{PROJECT}\",\"version\":\"2.0.{n}\",\"dirty\":false,\"sha256\":\"{sha}\"{word}}}");
            package(&zip, &[(ENGINE_EXE, program), ("build-info.json", info.as_bytes()), ("SDL3.dll", b"x"), ("D3D12/D3D12Core.dll", b"x")]);
            let i = install_local(&s.0, &zip).unwrap();
            assert_eq!(i.shaders, noted, "{info}");
            assert_eq!(engine::noted(&s.0.versions().join(&i.tag)).shaders, noted, "in its folder too");
        }
    }

    /// A build of this repository, as a folder or its ZIP: flat, with its `build-info.json`; its program says that
    /// its settings are in `suspect.toml`, whatever its number.
    #[test]
    fn should_know_a_build_of_this_repository_by_its_program() {
        let s = Scratch::new("local-later");
        let program: &[u8] = b"MZ settings       suspect.toml: \0 settings.ini";
        let sha = hex::encode(Sha256::digest(program));
        let info = |version: &str| format!("{{\"project\":\"{PROJECT}\",\"version\":\"{version}\",\"commit\":\"12345678\",\"dirty\":true,\"sha256\":\"{sha}\"}}");
        let folder = s.0.root.join("build");
        std::fs::create_dir_all(folder.join("D3D12")).unwrap();
        for (name, bytes) in [(ENGINE_EXE, program), ("build-info.json", info("0.1.0").as_bytes()), ("SDL3.dll", b"x"), ("D3D12/D3D12Core.dll", b"x")] {
            std::fs::write(folder.join(name), bytes).unwrap();
        }
        let i = install_local(&s.0, &folder).unwrap();
        assert_eq!((i.tag.as_str(), i.settings.as_str()), (format!("v0.1.0-local-{}", &sha[..8]).as_str(), dialect::TOML));
        assert_eq!(install_local(&s.0, &folder).unwrap_err(), "version_there");
        let zip = s.0.root.join("a.zip");
        package(&zip, &[(ENGINE_EXE, program), ("build-info.json", info("2.0.0-beta").as_bytes())]);
        assert_eq!(dialect::of(&install_local(&s.0, &zip).unwrap()), Dialect::Toml);
        // An engine of before, with a higher number than the first of them.
        package(&zip, &[(ENGINE_EXE, b"MZ settings.ini"), ("build-info.json", info("1.2.0").replace(&sha, &hex::encode(Sha256::digest(b"MZ settings.ini"))).as_bytes())]);
        assert_eq!(dialect::of(&install_local(&s.0, &zip).unwrap()), Dialect::Switches);
        let all: Vec<String> = engine::installed(&s.0).into_iter().map(|i| i.version).collect();
        assert_eq!(all, ["2.0.0-beta", "0.1.0", "1.2.0"], "the later ones first");
        assert!(engine::installed(&s.0)[1].missing.iter().all(|m| m.ends_with("140.dll") || m.ends_with("140_1.dll")), "nothing of its own missing");
    }

    #[test]
    fn should_read_the_key_file() {
        let k = hex::encode(key(1).verifying_key().to_bytes());
        assert_eq!(keys(&format!("# ours\n{k}\nnot a key\n")).len(), 1);
        assert!(keys("# none yet\n").is_empty());
    }
}
