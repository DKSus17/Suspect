// SPDX-License-Identifier: GPL-3.0-or-later
//! Suspect Native: Darner's native program (git.gtahub.st/TrustNo1/Darner, GPL-3.0-or-later; its port of the game is
//! from Hustler by CoinTosser), started and followed from this launcher.
//!
//! `suspect-native.exe run <game> [--console <which>]` makes what is missing from the player's own copy of the game (in
//! `native\` beside itself), starts the game's own program `native\suspect-native.exe` without pipes and ends some ten seconds
//! after the game began. The game may start itself again from its menu, and what was not compiled before play is made
//! by `suspect-native.exe native-later` once the game is closed. So a session here lasts while a program runs from
//! `native\suspect-native.exe` that no helper of its own started, and not while the program we started does.
//!
//! With `--prepare` behind it the same command does all that comes before the game and ends without one ([`prepare`]).
//!
//! Everything of Native lies in `<home>\native`: the program, what it makes, and its own data, cache and logs
//! (`home\`, given as `SUSPECT_NATIVE_HOME`), apart from Classic's. Its switches are `SUSPECT_NATIVE_*`; none is taken from the PC's
//! own environment. The way a launcher hands a start on and tells how far it is was first done for this engine by
//! Polka (`native/apps/game/src/polka_core.rs`).

use crate::engine::{self, Ended, Progress, Running, Start};
use crate::gpu::{Arch, Pc};
use crate::home::{self, Config, Home, GAME_EXE};
use crate::rate::Rate;
use crate::toml_start::ready::{clock_ms, Awake, Lapse, Made, ASLEEP};
use crate::update::Release;
use serde::{Deserialize, Serialize};
use std::collections::BTreeMap;
use std::path::{Path, PathBuf};
use std::process::{Child, Command, Stdio};
use std::sync::atomic::{AtomicBool, Ordering};
use std::time::{Duration, Instant};
use suspect_settings_core::toml::{UnifiedDoc, UnifiedValue};

pub const NATIVE: &str = "native";
pub const CLASSIC: &str = "classic";
/// Native's program, and the name of the game's program it makes (its `PROGRAM`).
const STARTER: &str = "suspect-native.exe";
/// What both were called before: in the builds of 3.0.0 before it had this name, and its own. An install of
/// then is one to replace, not none.
const STARTER_BEFORE: [&str; 2] = ["victory-suspect-native.exe", "darner.exe"];
/// The first with the switches a start gives (`plan`): one before it would not find its own folders by them.
const FIRST: &str = "v3.0.1";
/// The first that does its work before the game without one behind it, when asked (`run <game> --prepare`).
const PREPARES: &str = "v3.3.0";
/// How the log of such a run is called, behind its time. Beside it lies the note of the card it was for, once it came to its end.
const PREPARE_LOG: &str = "native-prepare.log";
/// Two of the files one before it made beside the game's program, which have other names now.
const PARTS_BEFORE: [&str; 2] = ["darner_native.dll", "darner-native.exe"];
const NOTE: &str = "suspect-native.json";
/// The one program kept of those [`install`] replaced, the last one, for [`back`]. It is not called a program: nothing is to start it from here.
const BEFORE: &str = "suspect-native.before";
const CREATE_NO_WINDOW: u32 = 0x0800_0000;
/// How long a game that started itself again (F1's restart) may take to be there once the one before is gone.
const AGAIN: Duration = Duration::from_secs(3);

pub fn dir(home: &Home) -> PathBuf {
    home.root.join(NATIVE)
}

fn starter(home: &Home) -> PathBuf {
    dir(home).join(STARTER)
}

/// The game's own program, which Native makes from the player's copy.
fn program(home: &Home) -> PathBuf {
    dir(home).join(NATIVE).join(STARTER)
}

/// Native's folder: its data (saved games, settings), cache and logs.
pub fn native_home(home: &Home) -> PathBuf {
    dir(home).join("home")
}

/// What the launcher wrote beside Native's program when it put it there.
#[derive(Serialize, Deserialize, Clone, Debug, Default, PartialEq)]
#[serde(default)]
pub struct Note {
    /// Suspect's own number for it (`v3.0.0`).
    pub version: String,
    pub exe_sha256: String,
    pub installed: u64,
    /// Which one lies in [`BEFORE`].
    #[serde(skip_serializing_if = "Option::is_none")]
    pub before: Option<Before>,
    /// The program there is from before [`FIRST`]: no start runs it, and [`install`] replaces it.
    /// Never written down.
    #[serde(skip)]
    pub old: bool,
}

#[derive(Serialize, Deserialize, Clone, Debug, Default, PartialEq)]
#[serde(default)]
pub struct Before {
    pub version: String,
    pub exe_sha256: String,
}

pub fn installed(home: &Home) -> Option<Note> {
    let ours = starter(home).is_file();
    (ours || STARTER_BEFORE.iter().any(|before| dir(home).join(before).is_file())).then(|| {
        let note: Note = std::fs::read(dir(home).join(NOTE)).ok().and_then(|b| serde_json::from_slice(&b).ok()).unwrap_or_default();
        Note { old: !ours || too_old(&note.version), before: note.before.filter(|_| dir(home).join(BEFORE).is_file()), ..note }
    })
}

/// Whether the release `tag` is from before [`FIRST`].
pub fn too_old(tag: &str) -> bool {
    let key = engine::version_key(tag);
    key.0 >= 2000 || key < engine::version_key(FIRST)
}

/// Whether an install noted as `noted` is no later than the release `tag`. The builds of 3.0.0 before it had a number of
/// ours were noted by the date of the Native they are made from (`v2026.12.25.01`): earlier than any number.
pub fn no_later_than(noted: &str, tag: &str) -> bool {
    let noted = engine::version_key(noted);
    noted.0 >= 2000 || noted <= engine::version_key(tag)
}

/// The release to fetch over `have`: the signed list's (`listed`), or the launcher's own (`own`) while the list still
/// names an earlier one. Never one earlier than the install, and none when that very program is there. (An install too
/// old to start is replaced whichever release it was, and never by another such.)
pub fn offer(listed: Option<Release>, own: Option<Release>, have: Option<&Note>) -> Option<Release> {
    let r = listed.filter(|r| !too_old(&r.tag) && own.as_ref().is_none_or(|o| no_later_than(&o.tag, &r.tag))).or(own)?;
    have.is_none_or(|n| n.old || no_later_than(&n.version, &r.tag) && !n.exe_sha256.eq_ignore_ascii_case(&r.sha256)).then_some(r)
}

/// The program a start runs: [`FIRST`] or a later one.
fn usable(home: &Home) -> Result<Note, String> {
    match installed(home) {
        Some(note) if note.old => Err("native:old_engine".into()),
        Some(note) => Ok(note),
        None => Err("native:no_engine".into()),
    }
}

/// Puts a `suspect-native.exe` in Native's place, whole or not at all, and notes which it is. What Native made beside the one
/// before stays: it makes again only what another version needs. So does all of `home\` (saved games, settings, cache
/// and logs), also of an install from before the program had our name. The program that was there is kept for [`back`], in the place of any kept
/// before it, if it is the one that was noted; if it cannot be kept, the new one is put there all the same.
pub fn install(home: &Home, from: &Path, version: &str) -> Result<Note, String> {
    use sha2::Digest;
    // its own helper may still run from this very file, making pipelines behind a closed game: it is told to
    // stop, and a file that is still in use is not written over.
    stop_later(home);
    if running() || compiling(home) {
        return Err("running".into());
    }
    let bytes = std::fs::read(from).map_err(|e| format!("{}: {e}", from.display()))?;
    if !bytes.starts_with(b"MZ") {
        return Err("native:not_a_program".into());
    }
    std::fs::create_dir_all(dir(home)).map_err(|e| e.to_string())?;
    let exe_sha256 = hex::encode(sha2::Sha256::digest(&bytes));
    let is = |file: &Path, sha256: &str| crate::update::sha256_file(file).is_ok_and(|s| s.eq_ignore_ascii_case(sha256));
    let (now, kept, aside) = (installed(home), dir(home).join(BEFORE), dir(home).join(format!("{BEFORE}.part")));
    let replaced = now.as_ref().filter(|n| !n.old && !n.exe_sha256.eq_ignore_ascii_case(&exe_sha256) && is(&starter(home), &n.exe_sha256) && std::fs::copy(starter(home), &aside).is_ok());
    // (The one kept until now makes room only once the new one is in its place.)
    let put = home::write_atomic(&starter(home), &bytes);
    let before = match replaced {
        Some(n) if put.is_ok() && std::fs::rename(&aside, &kept).is_ok() => Some(Before { version: n.version.clone(), exe_sha256: n.exe_sha256.clone() }),
        _ => now.and_then(|n| n.before).filter(|b| !b.exe_sha256.eq_ignore_ascii_case(&exe_sha256)),
    };
    let _ = std::fs::remove_file(&aside);
    put?;
    if before.is_none() {
        let _ = std::fs::remove_file(&kept);
    }
    // (Before it had this name, both programs were called so.)
    for old in STARTER_BEFORE.iter().flat_map(|before| [dir(home).join(before), dir(home).join(NATIVE).join(before)]).chain(PARTS_BEFORE.map(|part| dir(home).join(NATIVE).join(part))) {
        let _ = std::fs::remove_file(old);
    }
    choices_of_before(home);
    let note = Note { version: version.into(), exe_sha256, installed: home::now(), before, old: false };
    home::write_atomic(&dir(home).join(NOTE), serde_json::to_string(&note).map_err(|e| e.to_string())?.as_bytes())?;
    Ok(note)
}

/// Puts the program the last [`install`] replaced in its place again, as an install of it does. The one that was there is then the one kept: doing
/// this twice changes nothing. One that is not what was noted is thrown away, and the program there stays.
pub fn back(home: &Home) -> Result<Note, String> {
    let before = installed(home).and_then(|n| n.before).ok_or("native:no_before")?;
    let kept = dir(home).join(BEFORE);
    if !crate::update::sha256_file(&kept)?.eq_ignore_ascii_case(&before.exe_sha256) {
        let _ = std::fs::remove_file(&kept);
        return Err("native:before_damaged".into());
    }
    install(home, &kept, &before.version)
}

/// Whether the program [`back`] would put there is the one with this SHA-256.
pub fn keeps(home: &Home, sha256: &str) -> bool {
    installed(home).and_then(|n| n.before).is_some_and(|b| b.exe_sha256.eq_ignore_ascii_case(sha256))
}

/// What was chosen by the name a choice had before [`FIRST`] (`fg_backend = darner`) stays chosen by the one it has now.
fn choices_of_before(home: &Home) {
    let own = native_home(home);
    for folder in [own.join("data").join(engine::TITLE), own.join("data"), own] {
        for file in std::fs::read_dir(folder).into_iter().flatten().flatten().map(|e| e.path()).filter(|p| p.extension().is_some_and(|e| e == "ini")) {
            let Ok(text) = std::fs::read_to_string(&file) else { continue };
            let now: String = text.split_inclusive('\n').map(|line| match line.split_once('=') {
                Some((key, value)) if value.trim() == "darner" => format!("{key}={}", value.replace("darner", "suspect")),
                _ => line.to_string(),
            }).collect();
            if now != text {
                let _ = home::write_atomic(&file, now.as_bytes());
            }
        }
    }
}

// ---- which engine ----

#[derive(Serialize, Clone, Debug, Default, PartialEq)]
pub struct Info {
    pub installed: bool,
    pub version: String,
    /// "ok", or why this PC does not run it.
    pub verdict: String,
    /// What the card says alone, also of an engine that is not installed.
    pub gpu: String,
    /// A release to install, or a newer one than the one here, is known (lib.rs says).
    pub offered: bool,
    /// Installed, but from before [`FIRST`]: to be replaced before it plays (`native_update`).
    pub old: bool,
    /// The version [`back`] would put there; "": none is kept, or it is the one offered (lib.rs says).
    pub before: String,
}

#[derive(Serialize, Clone, Debug, Default, PartialEq)]
pub struct Engines {
    pub active: &'static str,
    pub native: Info,
    pub classic: Info,
}

/// Whether this PC's card runs Native, by what the card itself answers and no maker's name.
pub fn verdict(pc: &Pc) -> &'static str {
    pc.features.native
}

pub fn engines(home: &Home, cfg: &Config, pc: &Pc) -> Engines {
    let native = installed(home);
    let classic = engine::chosen(home, cfg);
    let info = |there: bool, version: String, verdict: &str| Info { installed: there, version, verdict: if there { verdict.into() } else { "no_engine".into() }, gpu: verdict.into(), ..Info::default() };
    let old = native.as_ref().is_some_and(|n| n.old);
    let before = native.as_ref().and_then(|n| n.before.as_ref()).map(|b| b.version.clone()).unwrap_or_default();
    let native = Info { old, before, ..info(native.is_some(), native.map(|n| n.version).unwrap_or_default(), verdict(pc)) };
    let classic = info(classic.is_some(), classic.map(|c| c.version).unwrap_or_default(), pc.features.classic);
    Engines { active: pick(&cfg.engine, &native, &classic), native, classic }
}

/// The engine a start takes: the last one chosen while it is installed; Classic, the safe one, for a player who never
/// chose and has it; with neither installed, Classic unless only Native runs on the card. The card decides before the
/// choice does: Classic chosen on a card of NVIDIA's is not taken on the card of another maker that came after it, where Native is installed and runs.
fn pick(chosen: &str, native: &Info, classic: &Info) -> &'static str {
    match chosen {
        NATIVE if native.installed => NATIVE,
        _ if native.installed && native.verdict == "ok" && classic.verdict != "ok" => NATIVE,
        _ if classic.installed => CLASSIC,
        _ if native.installed => NATIVE,
        _ if classic.gpu != "ok" && native.gpu == "ok" => NATIVE,
        _ => CLASSIC,
    }
}

pub fn active(home: &Home, cfg: &Config, pc: &Pc) -> &'static str {
    engines(home, cfg, pc).active
}

// ---- a start ----

/// What its own fetch leaves, all of which have to be there for Native to take the folder (`nvidia_files.rs` and
/// `fsr_files.rs` of its `render`, `FETCHED`): a fetch that was cut leaves some, and is asked for again.
/// (Ray Reconstruction's is ours to ask for: a fetch from before Native fetched it lacks it.)
const FETCHED_NVIDIA: [&str; 9] = ["sl.interposer.dll", "sl.common.dll", "sl.dlss.dll", "sl.dlss_g.dll", "sl.reflex.dll", "sl.pcl.dll", "nvngx_dlss.dll", "nvngx_dlssg.dll", "nvngx_dlssd.dll"];
const FETCHED_AMD: [&str; 3] = ["amd_fidelityfx_loader_dx12.dll", "amd_fidelityfx_upscaler_dx12.dll", "amd_fidelityfx_framegeneration_dx12.dll"];
const FETCHED_INTEL: [&str; 2] = ["libxess_fg.dll", "libxell.dll"];

fn whole(folder: &Path, files: &[&str]) -> bool {
    files.iter().all(|f| folder.join(f).is_file())
}

/// Where the launcher puts NVIDIA's files of the Classic versions for Native (`nvfiles::lend`), apart from any the player
/// put beside it.
fn lent(home: &Home) -> PathBuf {
    dir(home).join("nvidia")
}

/// Whose DLSS 5 model goes with them: of two NVIDIA cards, the one Native draws with; one that is second to another maker's
/// has its own, for the day it draws.
pub(crate) fn lent_arch(pc: &Pc) -> Option<Arch> {
    pc.card_for(true).filter(|c| c.vendor == crate::gpu::NVIDIA).or(pc.card.as_ref()).map(|c| c.arch)
}

/// Has them there before a start and before a Classic version is removed.
pub fn lend(home: &Home, pc: &Pc) {
    if let Some(arch) = lent_arch(pc).filter(|_| installed(home).is_some()) {
        crate::nvfiles::lend(home, &lent(home), arch);
    }
}

/// Ray Reconstruction is on in a new install on an RTX card that has its file, as in Classic: the one line of Native's own
/// settings, while there is no such file. What it lacks Native has at its default, and the player's file is never touched.
pub(crate) fn first_settings(home: &Home, pc: &Pc) {
    let file = saves(home).saves.with_file_name("settings.ini");
    if pc.card_for(true).is_some_and(|c| c.arch.rtx()) && lent(home).join("dlss").join("nvngx_dlssd.dll").is_file() && !file.exists() {
        let _ = home::write_atomic(&file, b"[picture]\nray_reconstruction = on\n");
    }
}

/// The DLSS models and Streamline (2.14.16, the release Native fetches itself), lent, in a Classic version or
/// beside Native. Its own pacing also looks in the named Streamline folder for nvngx_dlssg.dll.
pub(crate) fn nvidia_files(home: &Home) -> Option<(PathBuf, Option<PathBuf>)> {
    std::iter::once(lent(home)).chain(engine::installed(home).into_iter().map(|i| home.versions().join(i.tag))).chain([dir(home)]).find(|v| v.join("dlss").join("nvngx_dlss.dll").is_file()).map(|v| {
        let streamline = v.join("streamline");
        // Native takes a named folder only whole (`render/streamline.rs`): one with a part missing turns frame
        // generation off instead of looking further.
        let whole = ["sl.interposer.dll", "sl.common.dll", "sl.dlss_g.dll", "sl.reflex.dll", "sl.pcl.dll", "nvngx_dlssg.dll"].iter().all(|f| streamline.join(f).is_file());
        (v.join("dlss"), whole.then_some(streamline))
    })
}

/// The add-ons (`addons.rs`) that are on for Native: as said for it, or else as Classic has them, where one whose package is in
/// the player's game files is on by itself. Never one neither found nor turned on.
pub fn addons_on(home: &Home, cfg: &Config) -> Vec<&'static str> {
    addons_in(&crate::carry::addons_said(home, cfg), cfg)
}

fn addons_in(doc: &UnifiedDoc, cfg: &Config) -> Vec<&'static str> {
    let classic = |key: &str| crate::carry::addon_key(key).and_then(|k| doc.get("addons", k)?.as_bool()).unwrap_or(false);
    crate::addons::KNOWN.iter().map(|k| k.0).filter(|key| cfg.native_addons.get(*key).copied().unwrap_or_else(|| classic(key))).collect()
}

/// Their store ids, and those of others the player gave Classic (`extra_ids`).
fn owned_addons(home: &Home, cfg: &Config) -> Vec<String> {
    let doc = crate::carry::addons_said(home, cfg);
    let on = addons_in(&doc, cfg);
    let mut ids: Vec<String> = crate::addons::KNOWN.iter().filter(|k| on.contains(&k.0)).filter_map(|k| k.1.map(str::to_string)).collect();
    if let Some(UnifiedValue::Array(more)) = doc.get("addons", "extra_ids") {
        ids.extend(more.iter().filter_map(|id| id.as_str()).map(str::trim).filter(|id| !id.is_empty()).map(str::to_string));
    }
    ids
}
/// Whether Discord is told of Native: as said for it, or else as Classic has it (on, until it is turned off there).
pub fn discord_on(home: &Home, cfg: &Config) -> bool {
    cfg.native_discord.unwrap_or_else(|| crate::carry::document(home, cfg).ok().and_then(|doc| doc.get("suspect", "discord_presence").map(|v| v.as_bool() != Some(false) && v.as_str() != Some("off"))).unwrap_or(true))
}

/// Whether the Native here is of the release `tag` or a later one; what is tried before a release counts as that release.
pub(crate) fn since(home: &Home, tag: &str) -> bool {
    installed(home).is_some_and(|n| engine::version_key(n.version.split('-').next().unwrap_or_default()) >= engine::version_key(tag))
}

/// The MFG Unlocker the player chose (`unlocker.rs`) and did not turn off, where Native has a use for it: on an RTX 20 or 30. (An
/// RTX 40 has the engine's own way, and an RTX 50 needs none.) It is the card Native draws with that counts, which may be another than
/// Classic's. One before 3.2.0 goes on as it was, with FSR's frames: DLSS may not
/// start beside this file, and only a later one gets over that.
pub(crate) fn unlocker(home: &Home, cfg: &Config, pc: &Pc) -> Option<PathBuf> {
    pc.card_for(true).filter(|c| matches!(c.arch, Arch::Turing | Arch::Ampere) && since(home, "v3.2.0") && !crate::native_settings::unlocker_off(home, cfg))?;
    crate::unlocker::usable(&cfg.mfg_unlocker).ok()
}

/// The start of Native with the player's choices. A start without a console cannot be asked whether NVIDIA's files
/// may be fetched, so Native only says that they are missing: it is given those this launcher has.
pub fn plan(home: &Home, cfg: &Config, pc: &Pc) -> Result<Start, String> {
    let note = usable(home)?;
    let game = Path::new(&cfg.game_dir).join(GAME_EXE);
    if !home::game_folder_ok(Path::new(&cfg.game_dir)) {
        return Err("native:no_game".into());
    }
    let console = engine::picture_of(&cfg.picture).map_or("", |p| p.0);
    let mut args = vec!["run".to_string(), game.display().to_string()];
    if !console.is_empty() {
        args.extend(["--console".to_string(), console.to_string()]);
    }
    let dhome = native_home(home);
    let mut env = BTreeMap::new();
    env.insert("SUSPECT_NATIVE_HOME".to_string(), dhome.display().to_string());
    env.insert("SUSPECT_NATIVE_GAME_DIR".to_string(), cfg.game_dir.clone());
    // Named, so that what another install of it chose for this PC is not taken for ours.
    let cache = home.native_cache();
    env.insert("SUSPECT_NATIVE_CACHE_DIR".to_string(), cache.display().to_string());
    // This launcher says when there is a newer one.
    env.insert("SUSPECT_NATIVE_UPDATE_CHECK".to_string(), "0".to_string());
    // And shows the work before the game itself: Native opens no window of its own for it, and takes "play now" and
    // "leave" by two files instead of its buttons (`play`).
    env.insert("SUSPECT_NATIVE_PRELOAD_WINDOW".to_string(), "0".to_string());
    // The folder of the Mods page, and no other.
    env.insert("SUSPECT_NATIVE_MODS_DIR".to_string(), home.mods().display().to_string());
    if !cfg.lang.is_empty() {
        env.insert("SUSPECT_NATIVE_LANGUAGE".to_string(), cfg.lang.clone());
    }
    // Without a choice nothing is said, and Native's own menu decides. Both are said with one: what that menu kept would be
    // added to a choice said by half, and leave neither the keyboard nor the controller.
    let (keys, no_pads) = match cfg.native_controls.as_str() { "keys" => ("1", "1"), "pad" => ("0", "0"), _ => ("", "") };
    if !keys.is_empty() {
        env.insert("SUSPECT_NATIVE_MNK".to_string(), keys.to_string());
        env.insert("SUSPECT_NATIVE_NO_PADS".to_string(), no_pads.to_string());
    }
    // Added to what the player turned on in Native's own menu. (Its `DLC_OWNED` would be in the place of that.)
    let owned = owned_addons(home, cfg);
    if !owned.is_empty() {
        env.insert("SUSPECT_NATIVE_OWNED".to_string(), owned.join(","));
    }
    let fetched = whole(&dhome.join("nvidia-sdk").join("Streamline").join("bin").join("x64"), &FETCHED_NVIDIA);
    if pc.card.as_ref().is_some_and(|c| c.vendor == crate::gpu::NVIDIA) {
        // (Those lent go before a fetch: they have the DLSS 5 model too.)
        if let Some((models, streamline)) = nvidia_files(home).filter(|(models, _)| !fetched || models.starts_with(lent(home))) {
            env.insert("SUSPECT_NATIVE_DLSS_PATH".to_string(), models.display().to_string());
            if let Some(streamline) = streamline {
                env.insert("SUSPECT_NATIVE_STREAMLINE_DIR".to_string(), streamline.display().to_string());
            }
        }
    }
    // (It works through Streamline alone, which needs Windows' GPU scheduling: without that it would be loaded for nothing.)
    if let Some(dll) = unlocker(home, cfg, pc).filter(|_| pc.hags != Some(false)) {
        env.insert("SUSPECT_NATIVE_MFG_UNLOCKER_DLL".to_string(), dll.display().to_string());
    }
    let mut settings = BTreeMap::new();
    settings.insert("engine".to_string(), NATIVE.to_string());
    if !console.is_empty() {
        settings.insert("console".to_string(), console.to_string());
    }
    Ok(Start {
        root: dir(home),
        exe: starter(home),
        tag: format!("native-{}", if note.version.is_empty() { "local" } else { &note.version }),
        exe_sha256: note.exe_sha256,
        console,
        picture: cfg.picture.clone(),
        env,
        args,
        cache,
        settings,
        ..Start::default()
    })
}

/// Microsoft's Direct3D runtime beside Native's program, where its build carries none and none is there: the one a
/// Classic version has (Native takes it only if it is the version its game's program asks Windows for).
pub(crate) fn runtime(home: &Home) {
    let to = dir(home).join("D3D12").join("D3D12Core.dll");
    let from = || engine::installed(home).into_iter().map(|i| home.versions().join(i.tag).join("D3D12").join("D3D12Core.dll")).find(|f| f.is_file());
    if let Some(from) = from().filter(|_| !to.is_file()) {
        let _ = std::fs::create_dir_all(dir(home).join("D3D12")).and_then(|()| std::fs::copy(from, &to));
    }
}

/// Whether a start would first make the game's programs from the player's files (the long work of a first start).
pub fn first_start(home: &Home) -> bool {
    let made = dir(home).join(NATIVE);
    // (A pack Native found damaged is made again.)
    !made.join("render.pack").is_file() || made.join("render.pack.damaged").is_file()
}

/// Whether this start is to write the game's own program (not signed: antivirus programs may ask about it): there is none, or Native was brought up
/// to date since and has neither been started nor done its work ahead of a start yet.
fn writes_program(home: &Home) -> bool {
    let at = |p: PathBuf| p.metadata().and_then(|m| m.modified()).ok();
    let (engine, made) = (at(starter(home)), at(program(home)));
    let ends = ["native.log".to_string(), format!("{PREPARE_LOG}.launch.json")];
    let started = || std::fs::read_dir(home.logs()).into_iter().flatten().flatten().any(|e| ends.iter().any(|end| e.file_name().to_string_lossy().ends_with(end.as_str())) && at(e.path()) > engine);
    made.is_none() || made < engine && !started()
}

/// The card and its driver as a start notes them; "": not known.
fn card_of(pc: &Pc) -> String {
    pc.card_for(true).filter(|c| !c.driver.is_empty()).map(|c| format!("{} {}", c.name, c.driver)).unwrap_or_default()
}

/// Why a start takes longer, where that is certain; "": nothing is said. "native_new": a first start. "native_update": Native was brought up to date
/// and has not been started since. "native_card": the start before this one was on another card or driver (`card`, [`card_of`]), for which nothing
/// compiled counts. What else is still to be made only Native knows, and says as it makes it ([`step_of`]).
fn waits(home: &Home, card: &str) -> &'static str {
    // (Every start notes its card beside its log: `play`; and so does `prepare` at its end.)
    let last = || {
        let ends = ["-native.log.launch.json".to_string(), format!("-{PREPARE_LOG}.launch.json")];
        let notes = std::fs::read_dir(home.logs()).ok()?.flatten().map(|e| e.path()).filter(|p| ends.iter().any(|end| p.to_string_lossy().ends_with(end.as_str())));
        serde_json::from_slice::<serde_json::Value>(&std::fs::read(notes.max()?).ok()?).ok()?["Card"].as_str().map(str::to_string)
    };
    if first_start(home) || !program(home).is_file() {
        "native_new"
    } else if writes_program(home) {
        "native_update"
    } else if !card.is_empty() && last().is_some_and(|last| !last.is_empty() && last != card) {
        "native_card"
    } else {
        ""
    }
}

/// The list of the game's pipelines, by the name Classic writes it under. Native takes one of that name beside its own (`LISTS` in its
/// `apps/suspect/src/native/prepare.rs`): the format is the same, and an entry it has no use for it leaves out.
const LIST: &str = "created-pipelines.bin";
/// What such a list begins with: with nothing behind it, it is empty.
const LIST_TAG: &[u8] = b"VICPSOS1";

fn bytes(file: &Path) -> u64 {
    file.metadata().map_or(0, |m| m.len())
}

/// Classic's list; the longer one, where versions of before and after `suspect.toml` have left one each.
fn classics_list(home: &Home) -> PathBuf {
    let [now, before] = [crate::cachesize::toml_cache_in(&home.root), home.cache()].map(|cache| cache.join("pipelines").join(LIST));
    if bytes(&before) > bytes(&now) { before } else { now }
}

/// So much more has Classic's list to have than Native knows (some nine hundred pipelines; Native's own measure, `LITTLE` in the same file). For less it
/// would only look through everything again before play. And a list that is no longer than this is of a Classic that was closed at once: Native has more to
/// make without any.
const LITTLE: u64 = 512 << 10;

/// Classic's list, if there is that much in it for Native. (One before [`PREPARES`] is left as it was.)
fn news(home: &Home) -> Option<PathBuf> {
    let (from, there) = (classics_list(home), home.native_cache().join("pipelines"));
    // (Native's own has only what the other has not.)
    let known = bytes(&there.join(LIST)) + bytes(&there.join("pc").join("created.bin"));
    let ours = || {
        use std::io::Read;
        let mut tag = [0u8; LIST_TAG.len()];
        std::fs::File::open(&from).and_then(|mut list| list.read_exact(&mut tag)).is_ok() && tag.as_slice() == LIST_TAG
    };
    (since(home, PREPARES) && bytes(&from) > known + LITTLE && ours()).then_some(from)
}

/// Gives Native what Classic knows of the game's pipelines, where that is more than Native does. The game says which it uses only while it runs, so
/// a first session of Native makes them in front of the player; one who has played with Classic has them made before that too.
fn hand_list(home: &Home) {
    if let Some(list) = news(home).and_then(|from| std::fs::read(from).ok()) {
        let _ = home::write_atomic(&home.native_cache().join("pipelines").join(LIST), &list);
    }
}

/// What the window says of Native's preparation before it is asked for (`prepare.js`).
#[derive(Serialize, Clone, Copy, Debug, PartialEq)]
pub struct Standing {
    /// "none": nothing was made yet. "again": Native was brought up to date, or the card or its driver is another one. "partly": it never came to its
    /// end. "": nothing says that something is missing.
    pub shaders: &'static str,
    /// Native's game has run here and shown which pipelines it uses. Else there may be more than can be made until its world was entered once, also with
    /// a list of Classic's: that may be from its menu alone.
    pub listed: bool,
}

/// `None`: the Native here is from before [`PREPARES`], or there is none.
pub fn standing(home: &Home, pc: &Pc) -> Option<Standing> {
    if !since(home, PREPARES) {
        return None;
    }
    let pipelines = home.native_cache().join("pipelines");
    let (own, news) = (pipelines.join("pc"), news(home).is_some());
    let lists = [dir(home).join(NATIVE).join("render.pipelines"), own.join("created.bin"), pipelines.join(LIST)];
    let known = news || lists.iter().any(|list| bytes(list) > LIST_TAG.len() as u64);
    let shaders = match waits(home, &card_of(pc)) {
        "native_new" => "none",
        // (The cache was emptied.)
        _ if bytes(&own.join("pipelines.list")) == 0 => "none",
        "native_update" | "native_card" => "again",
        // (Written once nothing is missing: `DONE` in its `prepare.rs`.)
        _ if news || known && !own.join("prepared.txt").is_file() => "partly",
        _ => "",
    };
    // (`is_new` there: its program begins a list of its own whatever others there are.)
    Some(Standing { shaders, listed: known && own.join("created.bin").is_file() })
}

pub(crate) fn spawn(start: &Start, log: &Path) -> Result<Child, String> {
    use std::os::windows::process::CommandExt;
    let file = |p: PathBuf| std::fs::File::create(p).map_err(|e| format!("log: {e}"));
    let mut c = Command::new(&start.exe);
    for (k, _) in std::env::vars_os() {
        if engine::not_inherited(&k.to_string_lossy()) {
            c.env_remove(&k);
        }
    }
    c.args(&start.args)
        .current_dir(&start.root)
        .envs(&start.env)
        .stdin(Stdio::null())
        .stdout(file(engine::with_end(log, ".stdout.log"))?)
        .stderr(file(log.to_path_buf())?)
        .creation_flags(CREATE_NO_WINDOW);
    c.spawn().map_err(|e| format!("native:start_failed:{STARTER}: {e}"))
}

/// How far the work before the game is, in a line Native prints for its own window:
/// `step <step> <steps> <label> <done> <total>[ <made> <of>]` (`apps/suspect/src/preload_ui.rs`, `step_line`). `done` of
/// `total` is by what the work costs; the pipelines made and to make follow where it compiles some. The second answer
/// is that work by its cost, which the step's pace is measured by ([`Pace`]).
fn step_of(line: &str) -> Option<(Progress, (u64, u64))> {
    let words: Vec<&str> = line.trim().strip_prefix("step ")?.split(' ').collect();
    let number = |at: usize| words.get(at)?.parse::<u64>().ok();
    let (part, parts, done, total) = (number(0)?, number(1)?, number(3)?, number(4)?);
    let stage = match *words.get(2)? {
        "native.step.programs" => "native_programs",
        "preload.step.build" => "native_pipelines",
        _ => return None,
    };
    let percent = (total > 0).then(|| done.min(total) as f64 * 100.0 / total as f64);
    let (made, of) = number(5).zip(number(6)).filter(|(made, of)| made <= of).unwrap_or((0, 0));
    let small = |n: u64| n.min(255) as u8;
    Some((Progress { state: "preparing", stage, part: small(part), parts: small(parts), done: made, total: of, percent, engine: NATIVE, ..Progress::default() }, (done.min(total), total)))
}

/// What a preparation came to, by its last line: `prepared <all|first|part> <looked at> <still missing>` (`apps/suspect/src/native/prepare.rs`,
/// `prepared_line`). The second answer: all that is known was made, and the game has not run here yet, which may show more ("first").
fn prepared_of(line: &str) -> Option<(Made, bool)> {
    let words: Vec<&str> = line.trim().strip_prefix("prepared ")?.split(' ').collect();
    let [came @ ("all" | "first" | "part"), made, missing] = words[..] else { return None };
    let (made, missing) = (made.parse::<u64>().ok()?, missing.parse::<u64>().ok()?);
    // (One that was told to stop before it had looked has made nothing.)
    (made > 0).then_some((Made { made, missing: Some(missing) }, came == "first"))
}

/// What a line of Native's says will be missing while the game runs, which then stops to make it (`native` in its `apps/suspect/src/native.rs`):
/// nobody knows yet what the game creates here, the player did not wait, not all of it could be made (which only the next start goes on with), or the
/// disk has no room for it. "": it is made after all.
fn short_of(line: &str) -> Option<&'static str> {
    let said = [
        ("no list of the game's pipelines yet", "native_first"),
        ("the list of the game's pipelines is from elsewhere", "native_first"),
        ("the launcher asked: play now", "native_left"),
        ("not every pipeline was made before play", "native_next"),
        ("the file of the game's programs came to harm", ""),
        ("pipelines are not made before play", "native_room"),
    ];
    let line = ["native ", "preload "].iter().find_map(|who| line.strip_prefix(who))?.trim_start();
    said.iter().find(|(words, _)| line.starts_with(words)).map(|(_, short)| *short)
}

/// The pace of the step Native is at, measured by its own lines since it began (`rate.rs`): the work by what it costs
/// says how long the step still takes, the things it counts how many are made a second. Each step is timed alone and
/// from nothing: the next one is work of another kind, and its time is not this one's.
struct Pace {
    step: (u8, &'static str),
    cost: Rate,
    made: Rate,
}

impl Pace {
    fn new() -> Pace {
        let rate = || Rate::new(Duration::from_secs(60), Duration::from_secs(5));
        Pace { step: (0, ""), cost: rate(), made: rate() }
    }

    /// What a line said, with what was measured of its step up to `at`.
    fn of(&mut self, at: Duration, said: &Progress, cost: (u64, u64)) -> Progress {
        if self.step != (said.part, said.stage) {
            *self = Pace { step: (said.part, said.stage), ..Pace::new() };
        }
        self.cost.look(at, cost.0);
        self.made.look(at, said.done);
        Progress { eta_s: self.cost.left(cost.1), rate: self.made.per_second().filter(|_| said.total > 0), ..said.clone() }
    }
}

/// "Play now", asked by the window while Native compiles pipelines before the game.
static PLAY_NOW: AtomicBool = AtomicBool::new(false);

/// Has the start that is going on leave the rest of its pipelines for after the game and begin it ([`play`]).
pub fn play_now() {
    PLAY_NOW.store(true, Ordering::SeqCst);
}

/// Where Native's start says its own log is (`log            <file>`): the game's is beside it, `<name>-native.log`.
fn game_log_of(line: &str) -> Option<PathBuf> {
    let at = PathBuf::from(line.strip_prefix("log ")?.trim());
    let stem = at.file_stem()?.to_string_lossy().into_owned();
    (at.is_absolute() && at.extension().is_some_and(|e| e == "log")).then(|| at.with_file_name(format!("{stem}-native.log")))
}

/// Why a start did not come to the game: the last of what Native said, in its own words. During `run` it writes
/// everything to its standard output (`apps/suspect/src/play_log.rs`); a failed preparation says `failed: <why>`.
fn why(log: &Path) -> String {
    let read = |at: &Path| std::fs::read(at).map(|b| String::from_utf8_lossy(&b).into_owned()).unwrap_or_default();
    let text = format!("{}\n{}", read(log), read(&engine::with_end(log, ".stdout.log")));
    let failed = text.lines().rev().find_map(|l| l.trim().strip_prefix("failed: ")).map(str::to_string);
    let mut last: Vec<&str> = text.lines().rev().map(str::trim).filter(|l| !l.is_empty()).take(4).collect();
    last.reverse();
    let mut said = failed.unwrap_or_else(|| last.join(" "));
    if let Some((at, _)) = said.char_indices().nth(600) {
        said.truncate(at);
    }
    said
}

/// [`why`] as the window is told it: by the name of its cause where these words or the `log`, the game's own in it, give one
/// ([`crate::logscan::cause`]), else by `code`. Before Native says that its game ended it may have said what it went on without: that is no cause.
fn failed(code: &str, said: &str, log: &Path) -> String {
    let read = || crate::logscan::scan_file(log).unwrap_or_default().cause;
    let last = said.rsplit_once("the game ended while starting: ").map_or(said, |(_, why)| why);
    let cause = Some(crate::logscan::cause(last).to_owned()).filter(|c| !c.is_empty()).unwrap_or_else(read);
    format!("native:{}:{said}", if cause.is_empty() { code } else { &cause })
}

/// The game among the running programs: one from the game's program that no helper of Native's started. `has` says
/// whether a process is from a file. `starter` is the start we follow, whose own child the game is; the pipelines are
/// compiled by that same program of the game, started by a helper (`suspect-native.exe native-prepare` before the game,
/// `native-later` behind it), and a game that starts itself again is its own child. One of an install from before
/// the programs had this name is told the same way, by the name it has in the same folders.
fn game_among(all: &[Running], has: &dyn Fn(u32, &Path) -> bool, program: &Path, helper: &Path, starter: Option<u32>) -> Option<u32> {
    let from = |p: &Running, file: &Path| named(p) && has(p.id, &file.with_file_name(&p.name));
    all.iter()
        .filter(|p| from(p, program))
        .find(|p| Some(p.parent) == starter || !all.iter().any(|q| q.id == p.parent && from(q, helper)))
        .map(|p| p.id)
}

/// A running program with a name Native's programs have, or had.
fn named(p: &Running) -> bool {
    p.name == STARTER || STARTER_BEFORE.contains(&p.name.as_str())
}

fn same_file(a: &Path, b: &Path) -> bool {
    // Windows names a running program by its real place, behind any junction on the way to our folder.
    let real = |p: &Path| std::fs::canonicalize(p).unwrap_or_else(|_| p.to_path_buf()).to_string_lossy().trim_start_matches(r"\\?\").replace('/', "\\").to_ascii_lowercase();
    real(a) == real(b)
}

/// A hold of a running process that is not our child: until it ends, and its exit code.
struct Held(windows::Win32::Foundation::HANDLE);

impl Held {
    fn of(id: u32) -> Option<Held> {
        use windows::Win32::System::Threading::{OpenProcess, PROCESS_QUERY_LIMITED_INFORMATION, PROCESS_SYNCHRONIZE};
        // SAFETY: a plain call; the handle is closed when this is dropped.
        unsafe { OpenProcess(PROCESS_QUERY_LIMITED_INFORMATION | PROCESS_SYNCHRONIZE, false, id) }.ok().map(Held)
    }

    fn id(&self) -> u32 {
        // SAFETY: our handle.
        unsafe { windows::Win32::System::Threading::GetProcessId(self.0) }
    }

    fn file(&self) -> Option<PathBuf> {
        use windows::Win32::System::Threading::{QueryFullProcessImageNameW, PROCESS_NAME_WIN32};
        let (mut name, mut len) = ([0u16; 1024], 1024u32);
        // SAFETY: our handle, and a buffer as long as said.
        unsafe { QueryFullProcessImageNameW(self.0, PROCESS_NAME_WIN32, windows::core::PWSTR(name.as_mut_ptr()), &mut len) }.ok()?;
        Some(PathBuf::from(String::from_utf16_lossy(&name[..len as usize])))
    }

    fn ended(&self, wait_ms: u32) -> Option<u32> {
        use windows::Win32::Foundation::WAIT_OBJECT_0;
        use windows::Win32::System::Threading::{GetExitCodeProcess, WaitForSingleObject};
        let mut code = 0u32;
        // SAFETY: our handle, and a number to write to.
        unsafe { (WaitForSingleObject(self.0, wait_ms) == WAIT_OBJECT_0).then(|| GetExitCodeProcess(self.0, &mut code).map(|()| code).unwrap_or(u32::MAX)) }
    }
}

impl Drop for Held {
    fn drop(&mut self) {
        // SAFETY: ours, once.
        unsafe {
            let _ = windows::Win32::Foundation::CloseHandle(self.0);
        }
    }
}

fn has_file(id: u32, file: &Path) -> bool {
    Held::of(id).and_then(|p| p.file()).is_some_and(|f| same_file(&f, file))
}

/// The running game of Native, held: it may end between the look and the hold, and then it is not there.
fn game(home: &Home, starter_id: Option<u32>) -> Option<Held> {
    let (program, helper) = (program(home), starter(home));
    let id = game_among(&engine::processes(), &has_file, &program, &helper, starter_id)?;
    Held::of(id).filter(|held| held.file().is_some_and(|f| same_file(&f, &program)))
}

/// Whether Native's game is open (this launcher may have been closed and opened again meanwhile).
pub fn running() -> bool {
    Home::find().is_ok_and(|home| running_among(&home, &engine::processes()))
}

pub(crate) fn running_among(home: &Home, all: &[Running]) -> bool {
    all.iter().any(named) && game_among(all, &has_file, &program(home), &starter(home), None).is_some()
}

/// Whether Native is making pipelines behind a game that was closed: its helper (`suspect-native.exe native-later`) is still
/// there while no start of ours is. The next start stops it itself. (Its lock file is not tried: a hold of ours, however
/// short, would make a helper that starts just then believe another one has the work.)
pub fn compiling(home: &Home) -> bool {
    // (Also the helper of a program from before it had this name, which holds that file until it ends.)
    engine::processes().iter().any(|p| named(p) && has_file(p.id, &dir(home).join(&p.name)))
}

/// Has that work behind a closed game stop, before the other engine's game starts on the same card: by its own
/// sign for it (`native\preparing.stop`, `apps/suspect/src/native/prepare.rs`), which ends its compiler within seconds.
/// What is made is kept, and the next start of Native goes on from there.
pub fn stop_later(home: &Home) {
    if !compiling(home) {
        return;
    }
    let stop = dir(home).join(NATIVE).join("preparing.stop");
    if std::fs::write(&stop, b"").is_ok() {
        let began = Instant::now();
        while compiling(home) && began.elapsed() < Duration::from_secs(20) {
            std::thread::sleep(Duration::from_millis(250));
        }
        let _ = std::fs::remove_file(&stop);
    }
}

/// NVIDIA's, AMD's and Intel's own files, which are no part of Native: whether each is where a start finds it.
#[derive(Serialize, Clone, Debug, Default, PartialEq)]
pub struct Files {
    pub dlss: bool,
    pub fsr: bool,
    /// Frame generation by XeSS, which Native has since 3.2.0.
    pub xess: bool,
    /// The DLSS 5 model, which no fetch brings: here, or in a Classic version that lends it at the next start.
    pub model: bool,
}

pub fn files(home: &Home, arch: Arch) -> Files {
    let dhome = native_home(home);
    let beside = |folder: &str, file: &str| dir(home).join(folder).join(file).is_file();
    Files {
        dlss: whole(&dhome.join("nvidia-sdk").join("Streamline").join("bin").join("x64"), &FETCHED_NVIDIA) || beside("dlss", "nvngx_dlss.dll") || nvidia_files(home).is_some(),
        fsr: whole(&dhome.join("amd-fidelityfx"), &FETCHED_AMD) || beside("fsr", FETCHED_AMD[0]),
        xess: [dhome.join("intel-xess"), dir(home).join("xess")].iter().any(|d| whole(d, &FETCHED_INTEL)),
        model: [dir(home), lent(home)].iter().any(|d| d.join("dlss").join(crate::nvfiles::NEURAL_MODEL).is_file()) || engine::installed(home).iter().any(|i| crate::nvfiles::has_model_for(&home.versions().join(&i.tag), arch)),
    }
}

/// Has Native fetch NVIDIA's ("dlss"), AMD's ("fsr") or Intel's ("xess") files from their makers' own GitHub, with its checks
/// (NVIDIA's signature, the SHA-256 of the others' tested copies): `suspect-native.exe get-dlss` / `get-fsr` / `get-xess`. A
/// start from a launcher cannot ask for them itself. Blocking; Cancel ends it.
pub fn fetch(home: &Home, what: &str, arch: Arch) -> Result<Files, String> {
    let command = match what {
        "dlss" => "get-dlss",
        "fsr" => "get-fsr",
        "xess" => "get-xess",
        _ => return Err("native:unknown_files".into()),
    };
    let _busy = engine::Busy::take()?;
    let _ = engine::cancelled();
    let note = usable(home)?;
    for folder in [home.logs(), native_home(home)] {
        std::fs::create_dir_all(folder).map_err(|e| e.to_string())?;
    }
    let log = home.logs().join(engine::log_name("native-files.log"));
    let env = BTreeMap::from([("SUSPECT_NATIVE_HOME".to_string(), native_home(home).display().to_string())]);
    let start = Start { root: dir(home), exe: starter(home), exe_sha256: note.exe_sha256, env, args: vec![command.to_string()], ..Start::default() };
    let mut child = spawn(&start, &log)?;
    let status = loop {
        std::thread::sleep(Duration::from_millis(300));
        if engine::cancelled() {
            end_tree(child.id());
            let _ = child.kill();
            let _ = child.wait();
            return Err("cancelled".into());
        }
        if let Some(status) = child.try_wait().map_err(|e| e.to_string())? {
            break status;
        }
    };
    if !status.success() {
        return Err(format!("native:fetch_failed:{}", why(&log)));
    }
    Ok(files(home, arch))
}

// ---- the saved games ----

/// Native's saved games and their copies. Both engines keep the title's own save container in the same layout
/// (`<data>\<title>\saves`): `native/crates/suspect-pc/src/system/saves.rs`.
pub fn saves(home: &Home) -> crate::saves::Places {
    crate::saves::Places { saves: native_home(home).join("data").join(engine::TITLE).join("saves"), library: home.root.join("launcher").join("saves-native") }
}

pub(crate) fn end_tree(id: u32) {
    use std::os::windows::process::CommandExt;
    let _ = Command::new("taskkill").args(["/PID", &id.to_string(), "/T", "/F"]).stdin(Stdio::null()).stdout(Stdio::null()).stderr(Stdio::null()).creation_flags(CREATE_NO_WINDOW).status();
}

/// Starts Native and stays until the game is closed. Blocking. Cancel ends the work before the game (what was made is
/// kept, and the next start goes on there), never the game. `discord`: the language Discord is told of the game in, or that
/// it is not told. `card`: what it runs on ([`card_of`]). `waits`: why it takes long ([`waits`]).
pub fn play(home: &Home, start: &Start, card: &str, waits: &str, discord: Option<&str>, say: &dyn Fn(Progress)) -> Result<(Ended, Duration), String> {
    let _mods = crate::mods::hold(home, false)?;
    let _busy = engine::Busy::take()?;
    if !engine::running_game().is_empty() {
        return Err("running".into());
    }
    // (A cancel asked of something before this start is not for it.)
    let _ = engine::cancelled();
    // As Classic does (`engine::play`): what a session left that ended while this launcher was closed.
    let (saves, in_use) = (saves(home), || engine::running_game() == "suspect");
    let _ = crate::saves::keep_missed(&saves, home::now(), crate::storage::local_offset_s(), &in_use);
    for folder in [home.logs(), native_home(home)] {
        std::fs::create_dir_all(folder).map_err(|e| e.to_string())?;
    }
    runtime(home);
    let log = home.logs().join(engine::log_name("native.log"));
    let launch = serde_json::json!({ "Engine": NATIVE, "Version": start.tag, "Console": start.console, "Picture": start.picture, "Card": card, "Settings": start.settings });
    home::write_atomic(&engine::with_end(&log, ".launch.json"), launch.to_string().as_bytes())?;
    // (Another card is a reason only once its pipelines are made: with no room on the disk none are.)
    let message = |stage: &str| if waits == "native_card" && stage != "native_pipelines" { String::new() } else { waits.into() };
    say(Progress { state: "preparing", stage: "native_files", message: message("native_files"), engine: NATIVE, ..Progress::default() });
    let mut child = spawn(start, &log)?;
    let out = engine::with_end(&log, ".stdout.log");
    let (mut read, mut held, mut game_log, mut began, mut last) = (0u64, None::<Held>, None::<PathBuf>, None::<Instant>, None::<Progress>);
    // The step Native is at by its last line, and that step's pace since this start follows it.
    let (since, mut step, mut pace) = (Instant::now(), None::<(Progress, (u64, u64))>, Pace::new());
    let mut short = "";
    // Native shows no window of its own (`plan`): its two buttons are these files, which it reads while a step works.
    let sign = |name: &str| dir(home).join(NATIVE).join(name);
    PLAY_NOW.store(false, Ordering::SeqCst);
    let status = loop {
        std::thread::sleep(Duration::from_millis(300));
        for line in engine::new_lines(&out, &mut read) {
            game_log = game_log.or_else(|| game_log_of(&line));
            short = short_of(&line).unwrap_or(short);
            // (`steps done`: the work is over and the game on its way.)
            step = if line.trim() == "steps done" { None } else { step_of(&line).or(step) };
        }
        // At every look while a step works, new line or not: one that stands still loses its pace.
        let now = step.as_ref().filter(|_| held.is_none()).map(|(said, cost)| Progress { message: message(said.stage), short, ..pace.of(since.elapsed(), said, *cost) });
        if let Some(now) = now.filter(|now| last.as_ref() != Some(now)) {
            last = Some(now.clone());
            say(now);
        }
        if held.is_none() {
            held = game(home, Some(child.id()));
            if held.is_some() {
                began = Some(Instant::now());
                say(Progress { state: "running", short, engine: NATIVE, ..Progress::default() });
            }
        }
        // "Play now": Native takes it while it compiles pipelines, once it has said a line of that step, and at no other time.
        if PLAY_NOW.swap(false, Ordering::SeqCst) && held.is_none() && step.as_ref().is_some_and(|(said, _)| said.stage == "native_pipelines") {
            let _ = std::fs::write(sign("preload.play"), b"");
        }
        if engine::cancelled() && held.is_none() {
            leave(home, &mut child, step.is_some());
            return Err("cancelled".into());
        }
        if let Some(status) = child.try_wait().map_err(|e| e.to_string())? {
            break status;
        }
    };
    // (It may have come and gone between two looks.)
    let held = held.or_else(|| game(home, None));
    let Some(mut held) = held else {
        // Native ended well without a game: the player closed its window or said no to its question.
        if status.success() {
            return Err("cancelled".into());
        }
        // (The game's own log says more than Native does of it: it goes into this one, for the cause and for the report.)
        let why = why(&log);
        take_log(&log, game_log);
        return Err(failed("start_failed", &why, &log));
    };
    if began.is_none() {
        say(Progress { state: "running", short, engine: NATIVE, ..Progress::default() });
    }
    let began = began.unwrap_or_else(Instant::now);
    let shown = discord.map(|lang| crate::discord::Shown::new(held.id(), start.tag.strip_prefix("native-").filter(|v| *v != "local").unwrap_or_default(), lang));
    let code = loop {
        let code = held.ended(u32::MAX).unwrap_or(u32::MAX);
        let since = Instant::now();
        let again = std::iter::from_fn(|| (since.elapsed() < AGAIN).then(|| std::thread::sleep(Duration::from_millis(250)))).find_map(|()| game(home, None));
        match again {
            Some(next) => {
                held = next;
                shown.iter().for_each(|shown| shown.game(held.id()));
            }
            None => break code,
        }
    };
    drop(shown);
    let played = began.elapsed();
    // The player's way back to this session, after a crash too.
    let _ = crate::saves::keep_played(&saves, home::now(), crate::storage::local_offset_s(), &in_use);
    // (By what Native itself said: the game's log goes into the same file below.)
    let early = (!status.success() && played < Duration::from_secs(20)).then(|| why(&log));
    take_log(&log, game_log);
    // One that ended at once has its log too: the Mods page says from it which mod loaded and which did not.
    if let Some(why) = early {
        return Err(failed("ended_early", &why, &log));
    }
    let note = serde_json::json!({ "ExitCode": code as i32, "ExitCodeHex": format!("0x{code:08X}"), "Ended": home::now() });
    let _ = home::write_atomic(&engine::with_end(&log, ".exit.json"), note.to_string().as_bytes());
    Ok((Ended { log, code, frames: None, dred: false }, played))
}

/// Ends Native before there is a game: its own way out first, which it takes within moments while a step works (`works`); then the end of its tree, as
/// ever, between two steps or before the first. What was made is kept either way.
fn leave(home: &Home, child: &mut Child, works: bool) {
    let quit = dir(home).join(NATIVE).join("preload.quit");
    let asked = works && std::fs::write(&quit, b"").is_ok();
    let until = Instant::now() + Duration::from_secs(3);
    while asked && Instant::now() < until && child.try_wait().is_ok_and(|ended| ended.is_none()) {
        std::thread::sleep(Duration::from_millis(100));
    }
    end_tree(child.id());
    let _ = child.kill();
    let _ = child.wait();
    let _ = std::fs::remove_file(quit);
}

/// "Prepare now" with Native (`poweroff.rs`): what a start makes before the game, and no game. Blocking; `say` gets the progress, and `slept` is called
/// if the PC went to sleep meanwhile. What it came to is as in [`prepared_of`]. As with Classic's (`ready::prepare`), a cancel that is there already
/// was meant for this run.
pub fn prepare(home: &Home, cfg: &Config, pc: &Pc, say: &dyn Fn(Progress), slept: &dyn Fn()) -> Result<(Made, bool), String> {
    let fits = verdict(pc);
    if fits != "ok" {
        return Err(format!("native:gpu:{fits}"));
    }
    let _mods = crate::mods::hold(home, false)?;
    let _busy = engine::Busy::take()?;
    if !engine::running_game().is_empty() {
        return Err("running".into());
    }
    // (One before it would not know the word, and end without having done anything.)
    if !since(home, PREPARES) {
        return Err("native:old_engine".into());
    }
    // The files of what is kept have one writer: what goes on behind the last game, or in a window that was closed, stops first.
    stop_later(home);
    if compiling(home) {
        return Err("busy".into());
    }
    lend(home, pc);
    first_settings(home, pc);
    hand_list(home);
    let mut start = plan(home, cfg, pc)?;
    start.args.push("--prepare".into());
    for folder in [home.logs(), native_home(home)] {
        std::fs::create_dir_all(folder).map_err(|e| e.to_string())?;
    }
    runtime(home);
    let _awake = Awake::hold();
    let log = home.logs().join(engine::log_name(PREPARE_LOG));
    if engine::cancelled() {
        return Err("cancelled".into());
    }
    let child = spawn(&start, &log)?;
    let came = ready(home, child, &log, say, slept)?;
    // The next start has nothing of that to wait for, and does not say so (`waits`).
    if came.0.missing == Some(0) {
        let note = serde_json::json!({ "Engine": NATIVE, "Version": start.tag, "Card": card_of(pc) });
        let _ = home::write_atomic(&engine::with_end(&log, ".launch.json"), note.to_string().as_bytes());
    }
    Ok(came)
}

/// Follows a preparation to its end. The player may stop it at any moment.
fn ready(home: &Home, mut child: Child, log: &Path, say: &dyn Fn(Progress), slept: &dyn Fn()) -> Result<(Made, bool), String> {
    say(Progress { state: "preparing", stage: "native_files", engine: NATIVE, ..Progress::default() });
    let out = engine::with_end(log, ".stdout.log");
    let (mut read, mut came, mut step, mut last) = (0u64, None, None::<(Progress, (u64, u64))>, None::<Progress>);
    let (since, mut pace, mut lapse) = (Instant::now(), Pace::new(), Lapse::from(clock_ms(), ASLEEP));
    loop {
        if lapse.passed(clock_ms()) {
            slept();
        }
        // Seen before its lines are read, so that the last one is never missed.
        let ended = child.try_wait().map_err(|e| e.to_string())?;
        for line in engine::new_lines(&out, &mut read) {
            came = prepared_of(&line).or(came);
            step = step_of(&line).or(step);
        }
        let now = step.as_ref().map(|(said, cost)| pace.of(since.elapsed(), said, *cost));
        if let Some(now) = now.filter(|now| last.as_ref() != Some(now)) {
            last = Some(now.clone());
            say(now);
        }
        if engine::cancelled() {
            leave(home, &mut child, step.is_some());
            return Err("cancelled".into());
        }
        if let Some(status) = ended {
            return match came {
                Some(came) if status.success() => Ok(came),
                // It was told to stop, and not by us.
                None if status.success() => Err("prepare_closed".into()),
                _ => Err(failed("prepare_failed", &why(log), log)),
            };
        }
        std::thread::sleep(Duration::from_millis(300));
    }
}

/// The game's own log, beside ours: the reports and the session read it there.
/// (A game that started itself again wrote `<name>-again<N>.log` beside it.)
fn take_log(log: &Path, game_log: Option<PathBuf>) {
    let logs = game_log.into_iter().flat_map(|at| {
        // (`<its log's name>-again<N>.log`: `native/.../system/ending.rs`, `next_log`.)
        let stem = at.file_stem().map(|s| s.to_string_lossy().into_owned()).unwrap_or_default();
        let again = (2..=9).map(|n| at.with_file_name(format!("{stem}-again{n}.log"))).take_while(|f| f.is_file()).collect::<Vec<_>>();
        std::iter::once(at).chain(again)
    });
    for text in logs.filter_map(|at| std::fs::read(at).ok()) {
        let _ = std::fs::OpenOptions::new().append(true).open(log).and_then(|mut f| std::io::Write::write_all(&mut f, &text));
    }
}

/// Stays with a benchmark's start (`virage_run.rs`) until its game is closed: the game's exit code, `None` when Cancel
/// ended it. Unlike in [`play`], Cancel ends the game too; of the player's nothing is looked at or kept.
pub(crate) fn follow(home: &Home, mut child: Child, log: &Path, say: &dyn Fn(Progress)) -> Result<Option<u32>, String> {
    let out = engine::with_end(log, ".stdout.log");
    let (mut read, mut game_log, mut held, mut status) = (0u64, None::<PathBuf>, None::<Held>, None);
    let (since, mut pace) = (Instant::now(), Pace::new());
    let code = loop {
        std::thread::sleep(Duration::from_millis(300));
        for line in engine::new_lines(&out, &mut read) {
            game_log = game_log.or_else(|| game_log_of(&line));
            if let Some((said, cost)) = step_of(&line).filter(|_| held.is_none()) {
                say(pace.of(since.elapsed(), &said, cost));
            }
        }
        if status.is_none() {
            status = child.try_wait().map_err(|e| e.to_string())?;
        }
        if held.is_none() {
            held = game(home, Some(child.id()));
            if held.is_some() {
                say(Progress { state: "running", engine: NATIVE, ..Progress::default() });
            }
        }
        if engine::cancelled() {
            // The program we started may have ended long before its game: each goes by its own number.
            if status.is_none() {
                end_tree(child.id());
                let _ = child.kill();
                let _ = child.wait();
            }
            // (The game may have come up between the last look and this.)
            let held = held.or_else(|| game(home, None));
            if let Some(game) = &held {
                end_tree(game.id());
                let _ = game.ended(10_000);
            }
            // As at the end below: what was left compiling behind would go on filling this run's cache.
            stop_later(home);
            take_log(log, game_log);
            return if held.is_some() { Ok(None) } else { Err("cancelled".into()) };
        }
        match &held {
            Some(game) => {
                if let Some(code) = game.ended(0) {
                    break Some(code);
                }
            }
            // It never came, or came and went between two looks.
            None if status.is_some() => break None,
            None => {}
        }
    };
    // The program we started ends some seconds after the game began. What it leaves for after the game would go on behind
    // it, with this run's folders.
    let until = Instant::now() + Duration::from_secs(20);
    while child.try_wait().is_ok_and(|ended| ended.is_none()) {
        if Instant::now() > until {
            end_tree(child.id());
        }
        std::thread::sleep(Duration::from_millis(200));
    }
    stop_later(home);
    // (Somebody's F1 can start the game again: the run is over, and nobody would follow that one.)
    if let Some(next) = game(home, None) {
        end_tree(next.id());
    }
    take_log(log, game_log);
    code.map(Some).ok_or_else(|| format!("native:start_failed:{}", why(log)))
}

/// For this run alone: none of the folders of mods is read.
fn without_mods(start: &mut Start) {
    start.env.insert("SUSPECT_NATIVE_NO_MODS".into(), "1".into());
    start.env.remove("SUSPECT_NATIVE_MFG_UNLOCKER_DLL");
    start.settings.insert("clean".into(), "1".into());
}

/// Where the saved games are and the language are this launcher's to say also in a start that gives neither.
const NOT_FOR_SET: [&str; 2] = ["SUSPECT_NATIVE_DATA_DIR", "SUSPECT_NATIVE_LANGUAGE"];

/// For this run alone, what `--set` asks for, and noted so. Nothing starts with a name that is not Native's, or with one
/// this launcher gives itself. (Windows takes a variable's name in any case.)
fn with_switches(start: &mut Start, set: &BTreeMap<String, String>) -> Result<(), String> {
    for k in set.keys() {
        if !k.starts_with("SUSPECT_NATIVE_") {
            return Err(format!("--set {k}: Suspect Native takes only names that start with SUSPECT_NATIVE_"));
        }
        if start.env.keys().map(String::as_str).chain(NOT_FOR_SET).any(|own| own.eq_ignore_ascii_case(k)) {
            return Err(format!("--set {k}: the launcher sets this one itself"));
        }
    }
    start.env.extend(set.clone());
    start.settings.extend(set.clone());
    Ok(())
}

/// One whole run of Native: start, wait and note.
pub fn run(home: &Home, cfg: &Config, pc: &Pc, extra: &engine::Extra, say: &dyn Fn(Progress)) -> Result<crate::sessions::Session, String> {
    let fits = verdict(pc);
    if fits != "ok" {
        return Err(format!("native:gpu:{fits}"));
    }
    lend(home, pc);
    first_settings(home, pc);
    hand_list(home);
    let mut start = plan(home, cfg, pc)?;
    with_switches(&mut start, &extra.set)?;
    if extra.clean || extra.safe {
        without_mods(&mut start);
    }
    let card = card_of(pc);
    let waits = waits(home, &card);
    let (ended, played) = play(home, &start, &card, waits, discord_on(home, cfg).then(|| if cfg.lang.is_empty() { crate::windows_lang() } else { cfg.lang.as_str() }), say)?;
    let mut summary = crate::logscan::scan_file(&ended.log).unwrap_or_default();
    if summary.minutes == 0.0 {
        summary.minutes = (played.as_secs_f64() / 6.0).round() / 10.0;
    }
    let card = pc.card_for(true).cloned().unwrap_or_default();
    crate::sessions::add(
        home,
        crate::sessions::Session {
            id: home::now(),
            engine: start.tag.clone(),
            exe_sha256: start.exe_sha256.clone(),
            gpu: card.name,
            driver: card.driver,
            log: ended.log.file_name().unwrap_or_default().to_string_lossy().into_owned(),
            outcome: engine::outcome(ended.code, summary.device_lost).into(),
            exit_code: ended.code,
            settings: start.settings.clone(),
            summary,
            ..Default::default()
        },
    )
}

#[cfg(test)]
mod tests {
    use super::*;

    fn run(name: &str, id: u32, parent: u32) -> Running {
        Running { name: name.into(), id, parent }
    }

    #[test]
    fn the_steps_native_prints_are_the_progress() {
        let (p, cost) = step_of("step 2 2 preload.step.build 250 1000 40 160").unwrap();
        assert_eq!((p.state, p.stage, p.done, p.total, p.percent, p.engine), ("preparing", "native_pipelines", 40, 160, Some(25.0), NATIVE));
        assert_eq!((p.part, p.parts, cost, p.eta_s, p.rate), (2, 2, (250, 1000), None, None), "a line alone says no pace");
        let (p, cost) = step_of("step 1 2 native.step.programs 3 4\r").unwrap();
        assert_eq!((p.stage, p.part, p.parts, p.done, p.total, p.percent, cost), ("native_programs", 1, 2, 0, 0, Some(75.0), (3, 4)));
        assert_eq!(step_of("step 1 1 preload.step.build 0 0").unwrap().0.percent, None);
        assert_eq!(step_of("step 1 1 something.else 1 2"), None);
        assert_eq!(step_of("native         wrote suspect_native.dll"), None);
        assert_eq!(step_of("steps done"), None);
    }

    /// What the game will stop for, in the words of Native's own program.
    #[test]
    fn what_was_not_made_before_play_is_known_by_natives_lines() {
        for (line, short) in [
            ("native         no list of the game's pipelines yet: those of compute are made before play, the rest when the game is closed; this first session may stutter", Some("native_first")),
            ("native         the list of the game's pipelines is from elsewhere: what this first session has besides is made when the game is closed", Some("native_first")),
            ("native         pipelines are not made before play: that takes 7.0 GB on the disk of C:\\x, and 3.1 GB are free", Some("native_room")),
            ("native         not every pipeline was made before play: exit code: 3", Some("native_next")),
            ("native         the file of the game's programs came to harm on the disk since it was made", Some("")),
            ("preload        the launcher asked: play now", Some("native_left")),
            ("preload        the launcher asked: quit", None),
            ("native         workers before play: auto asked for by the default, 10 threads", None),
            ("step 1 1 preload.step.build 1 2 1 2", None),
        ] {
            assert_eq!(short_of(line), short, "{line}");
        }
    }

    /// (`suspect-native run --prepare` prints them: `prepared_line` in its `apps/suspect/src/native/prepare.rs`.)
    #[test]
    fn the_last_line_of_a_preparation_says_what_came_of_it() {
        let made = |made, missing| Made { made, missing: Some(missing) };
        assert_eq!(prepared_of("prepared all 84177 0\r"), Some((made(84_177, 0), false)));
        assert_eq!(prepared_of("prepared first 2682 0"), Some((made(2682, 0), true)));
        assert_eq!(prepared_of("prepared part 84177 100"), Some((made(84_177, 100), false)));
        for no in ["prepared part 0 1", "prepared all 84177", "prepared some 1 0", "prepared all x 0", "steps done", "native         prepared all 1 0"] {
            assert_eq!(prepared_of(no), None, "{no}");
        }
    }

    #[test]
    fn a_preparation_is_followed_to_its_last_line_and_can_be_stopped() {
        let _one = engine::CANCEL_TESTS.lock().unwrap_or_else(|e| e.into_inner());
        engine::cancelled();
        let s = crate::home::scratch::Scratch::new("native-ready");
        let home = &s.0;
        std::fs::create_dir_all(dir(home).join(NATIVE)).unwrap();
        std::fs::create_dir_all(home.logs()).unwrap();
        // Windows' own command line in the place of Native's program, which says what it is told to.
        std::fs::copy(Path::new(&std::env::var_os("SystemRoot").unwrap()).join("System32").join("cmd.exe"), starter(home)).unwrap();
        let run = |does: &str, say: &dyn Fn(Progress)| {
            let log = home.logs().join(engine::log_name(PREPARE_LOG));
            let start = Start { root: dir(home), exe: starter(home), args: ["/d", "/c", does].map(String::from).into(), ..Start::default() };
            ready(home, spawn(&start, &log).unwrap(), &log, say, &|| panic!("the PC did not sleep"))
        };
        let said = std::cell::RefCell::new(Vec::new());
        let hears = |p: Progress| said.borrow_mut().push((p.state, p.stage, p.done, p.total));
        assert_eq!(run("echo step 1 1 preload.step.build 5 9 1 2& echo steps done& echo prepared all 9 0", &hears), Ok((Made { made: 9, missing: Some(0) }, false)));
        assert_eq!(*said.borrow(), [("preparing", "native_files", 0, 0), ("preparing", "native_pipelines", 1, 2)], "never \"running\"");
        let quiet = |_: Progress| {};
        assert_eq!(run("echo step 1 1 preload.step.build 5 9 1 2", &quiet), Err("prepare_closed".into()), "another start had it stop");
        assert_eq!(run("echo failed: the disk is full& exit 1", &quiet), Err("native:prepare_failed:the disk is full".into()));
        let stops = |p: Progress| if p.stage == "native_pipelines" { engine::cancel() };
        assert_eq!(run("echo step 1 1 preload.step.build 5 9 1 2& ping -n 60 127.0.0.1 >nul", &stops), Err("cancelled".into()));
        assert!(!dir(home).join(NATIVE).join("preload.quit").exists(), "what was asked of this one is not for the next");
    }

    #[test]
    fn who_has_played_with_classic_has_its_list_with_native_too() {
        let s = crate::home::scratch::Scratch::new("native-list");
        let home = &s.0;
        let classic = crate::cachesize::toml_cache_in(&home.root).join("pipelines").join(LIST);
        let (there, built) = (home.native_cache().join("pipelines"), home.root.join("built.exe"));
        std::fs::create_dir_all(classic.parent().unwrap()).unwrap();
        std::fs::write(&built, b"MZ").unwrap();
        // (So many times what is worth the while, and a little.)
        let list = |tag: &[u8], times: u64| [tag, &vec![b'x'; (times * LITTLE) as usize + 9]].concat();
        let handed = || {
            hand_list(home);
            std::fs::read(there.join(LIST)).ok().map(|list| list.len() as u64 / LITTLE)
        };
        install(home, &built, "v3.2.2").unwrap();
        std::fs::write(&classic, list(LIST_TAG, 2)).unwrap();
        assert_eq!(handed(), None, "one from before this stays as it was");
        install(home, &built, "v3.3.0").unwrap();
        for no in [list(LIST_TAG, 0), list(b"no list!", 2)] {
            std::fs::write(&classic, no).unwrap();
            assert_eq!(handed(), None);
        }
        std::fs::remove_file(&classic).unwrap();
        assert_eq!(handed(), None, "Classic never played");
        std::fs::write(&classic, list(LIST_TAG, 2)).unwrap();
        assert_eq!(handed(), Some(2));
        // A few more are not worth looking through all of them again, a good part is.
        std::fs::write(&classic, list(LIST_TAG, 3)).unwrap();
        assert_eq!(handed(), Some(2));
        std::fs::write(&classic, list(LIST_TAG, 4)).unwrap();
        assert_eq!(handed(), Some(4));
        // What Native has met by itself counts too.
        std::fs::create_dir_all(there.join("pc")).unwrap();
        std::fs::write(there.join("pc").join("created.bin"), list(LIST_TAG, 2)).unwrap();
        std::fs::write(&classic, list(LIST_TAG, 6)).unwrap();
        assert_eq!(handed(), Some(4));
    }

    #[test]
    fn the_window_knows_what_there_is_to_prepare() {
        let s = crate::home::scratch::Scratch::new("native-standing");
        let (home, pc) = (&s.0, Pc::default());
        let built = home.root.join("built.exe");
        std::fs::write(&built, b"MZ").unwrap();
        let says = |shaders, listed| Some(Standing { shaders, listed });
        assert_eq!(standing(home, &pc), None, "there is none");
        install(home, &built, "v3.2.2").unwrap();
        assert_eq!(standing(home, &pc), None, "one that cannot do it");
        install(home, &built, "v3.3.0-beta1").unwrap();
        assert_eq!(standing(home, &pc), says("none", false));
        let own = home.native_cache().join("pipelines").join("pc");
        let put = |at: PathBuf, text: &[u8]| {
            std::fs::create_dir_all(at.parent().unwrap()).unwrap();
            std::fs::write(at, text).unwrap();
        };
        put(dir(home).join(NATIVE).join("render.pack"), b"pack");
        put(program(home), b"MZ");
        assert_eq!(standing(home, &pc), says("none", false), "nothing is compiled, or no longer");
        put(own.join("pipelines.list"), b"x");
        assert_eq!(standing(home, &pc), says("", false), "all that can be made before its world was entered");
        // Classic's list says what else there is to make, and not that it is all.
        let classic = crate::cachesize::toml_cache_in(&home.root).join("pipelines").join(LIST);
        put(classic.clone(), &[LIST_TAG, &vec![b'x'; LITTLE as usize]].concat());
        assert_eq!(standing(home, &pc), says("partly", false));
        std::fs::remove_file(classic).unwrap();
        put(own.join("created.bin"), b"VICPSOS1 and more");
        assert_eq!(standing(home, &pc), says("partly", true));
        put(own.join("prepared.txt"), b"x 17");
        assert_eq!(standing(home, &pc), says("", true));
        // Brought up to date; and its work done since, ahead of a start.
        let at = |file: PathBuf, hours: u64| std::fs::File::options().write(true).open(file).unwrap().set_modified(std::time::SystemTime::now() + Duration::from_secs(hours * 3600)).unwrap();
        at(starter(home), 1);
        assert_eq!(standing(home, &pc), says("again", true));
        let note = home.logs().join(format!("1-{PREPARE_LOG}.launch.json"));
        put(note.clone(), b"{}");
        at(note, 2);
        assert_eq!(standing(home, &pc), says("", true));
    }

    /// The window says why a start takes longer only where that is certain, and of another card only while its pipelines are made.
    #[test]
    fn a_start_says_why_it_takes_longer_only_when_that_is_certain() {
        let _one = engine::CANCEL_TESTS.lock().unwrap_or_else(|e| e.into_inner());
        let s = crate::home::scratch::Scratch::new("native-waits");
        let home = &s.0;
        let at = |file: PathBuf, s: u64| std::fs::File::options().write(true).open(file).unwrap().set_modified(std::time::UNIX_EPOCH + Duration::from_secs(s)).unwrap();
        let made = dir(home).join(NATIVE);
        std::fs::create_dir_all(&made).unwrap();
        // Windows' own command line in the place of Native's program, which says what it is told to.
        std::fs::copy(Path::new(&std::env::var_os("SystemRoot").unwrap()).join("System32").join("cmd.exe"), starter(home)).unwrap();
        at(starter(home), 100);
        assert_eq!(waits(home, "A card 1"), "native_new");
        std::fs::write(made.join("render.pack"), "pack").unwrap();
        std::fs::write(program(home), "MZ").unwrap();
        assert_eq!(waits(home, "A card 1"), "", "no start before it is known");
        let starts = |card: &str, says: &str| {
            let start = Start { root: dir(home), exe: starter(home), args: ["/d", "/c", &format!("{says}& ping -n 2 127.0.0.1 >nul& exit 3")].map(String::from).into(), ..Start::default() };
            let said = std::cell::RefCell::new(Vec::new());
            let why = play(home, &start, card, waits(home, card), None, &|p| said.borrow_mut().push((p.stage, p.message))).map(drop).unwrap_err();
            assert!(why.starts_with("native:start_failed:"), "{why}");
            said.into_inner()
        };
        let pipelines = "echo step 1 1 preload.step.build 0 0";
        let quiet = |stage| (stage, String::new());
        assert_eq!(starts("A card 1", pipelines), [quiet("native_files"), quiet("native_pipelines")]);
        assert_eq!((waits(home, "A card 1"), waits(home, ""), waits(home, "A card 2")), ("", "", "native_card"));
        assert_eq!(starts("A card 2", "echo native         pipelines are not made before play"), [quiet("native_files")], "no room: nothing is made for it");
        assert_eq!(starts("A card 3", pipelines), [quiet("native_files"), ("native_pipelines", "native_card".to_string())]);
        assert_eq!(waits(home, "A card 3"), "", "said once: what is left of it is the rest of a start, not another card");
        // Brought up to date, and started since.
        at(program(home), 100);
        at(starter(home), u64::from(u32::MAX));
        assert_eq!(waits(home, "A card 4"), "native_update");
        at(starter(home), 200);
        assert_eq!(waits(home, "A card 3"), "");
    }

    /// The time left is of the step that is going on, by its own pace: nothing is said until that was measured, and
    /// nothing of one step is carried to the next, which is work of another kind.
    #[test]
    fn each_step_is_timed_alone_and_only_once_it_was_measured() {
        let at = |ms: u64| Duration::from_millis(ms);
        let mut pace = Pace::new();
        // The game's programs, ten of a thousand by cost each second: nothing in the first five seconds of it.
        let programs = |pace: &mut Pace, ms: u64| {
            let (said, cost) = step_of(&format!("step 1 2 native.step.programs {} 1000", ms / 100)).unwrap();
            pace.of(at(ms), &said, cost)
        };
        for ms in (0..4800).step_by(300) {
            let p = programs(&mut pace, ms);
            assert_eq!((p.eta_s, p.rate, p.part, p.parts), (None, None, 1, 2), "{ms} ms");
        }
        let p = (4800..=30_000).step_by(300).map(|ms| programs(&mut pace, ms)).last().unwrap();
        assert_eq!((p.percent, p.eta_s, p.rate), (Some(30.0), Some(70), None), "it counts nothing: no things a second");
        // The pipelines begin, ten times slower by cost: their time left starts from nothing, not from the pace before.
        let pipelines = |pace: &mut Pace, ms: u64| {
            let made = (ms - 30_300) / 250;
            let (said, cost) = step_of(&format!("step 2 2 preload.step.build {} 100000 {made} 2000", (ms - 30_300) / 10)).unwrap();
            pace.of(at(ms), &said, cost)
        };
        for ms in (30_300..35_100).step_by(300) {
            let p = pipelines(&mut pace, ms);
            assert_eq!((p.eta_s, p.rate, p.stage), (None, None, "native_pipelines"), "{ms} ms");
        }
        let p = (35_100..=60_300).step_by(300).map(|ms| pipelines(&mut pace, ms)).last().unwrap();
        assert_eq!((p.done, p.total, p.eta_s, p.rate), (120, 2000, Some(970), Some(4.0)));
        // It stands still for longer than what is measured over: no time left that grows by itself.
        let still = (60_600..=125_000).step_by(300).map(|ms| pace.of(at(ms), &p, (3000, 100_000))).last().unwrap();
        assert_eq!((still.eta_s, still.rate, still.done), (None, None, 120));
    }

    #[test]
    fn the_games_log_is_beside_natives() {
        assert_eq!(game_log_of(r"log            C:\d\logs\suspect-native-play-20261226-200000-12.log"), Some(PathBuf::from(r"C:\d\logs\suspect-native-play-20261226-200000-12-native.log")));
        assert_eq!(game_log_of("log            no play log: off (SUSPECT_NATIVE_PLAY_LOG=0)"), None);
        assert_eq!(game_log_of("native         C:\\d\\native\\suspect-native.exe"), None);
    }

    /// What is said of a start that failed: the reason Native gives, or else its last words, and no more than fits a window.
    #[test]
    fn a_failed_start_says_why() {
        let s = crate::home::scratch::Scratch::new("native-why");
        let log = s.0.root.join("1-native.log");
        let said = |err: &str, out: &str| {
            std::fs::write(&log, err).unwrap();
            std::fs::write(engine::with_end(&log, ".stdout.log"), out).unwrap();
            why(&log)
        };
        assert_eq!(said("", "log            C:\\d\\1.log\nstep 1 2 native.step.programs 1 4\nfailed: could not write suspect_native.dll\n"), "could not write suspect_native.dll");
        let last = said("thread 'main' panicked at main.rs:1\n", "Suspect Native 3.0.1\n");
        assert!(last.contains("panicked") && last.contains("3.0.1"), "{last}");
        assert_eq!(said("", &format!("failed: {}", "ñ ".repeat(700))).chars().count(), 600);
        // Under the name of its cause where that is known, with its words as they are.
        let known = "reading x: the graphics card could not be asked (exit code: 0xc0000005)";
        std::fs::write(&log, "").unwrap();
        assert_eq!(failed("start_failed", known, &log), format!("native:card_silent:{known}"));
        assert_eq!(failed("ended_early", "exit code: 1", &log), "native:ended_early:exit code: 1");
        let went_on = "native         not every pipeline was made before play: x (os error 112) the game ended while starting: a crash at suspect-native.exe+0x12 (its log: x)";
        assert_eq!(failed("start_failed", went_on, &log), format!("native:start_failed:{went_on}"));
        // Native has only the game's exit code there; the game's log, by then in ours, has the reason.
        std::fs::write(&log, "2026-12-30T10:58:02.653903Z ERROR suspect_pc::system::ending: the game ends here: a file of the game is damaged, or not the original one (it stops itself at +1ce6e13)\n").unwrap();
        assert_eq!(failed("ended_early", "exit code: 1", &log), "native:game_files:exit code: 1");
    }

    /// An install from before the program had our name is there, and old: no start runs it, the same download as any
    /// update replaces it, and what the player has in `home\` and what was made stay.
    #[test]
    fn an_install_from_before_our_name_is_replaced_and_keeps_the_players_own() {
        STARTER_BEFORE.iter().for_each(|before| replaced_from(before, "v2026.12.25.01"));
        // The published 3.0.0 has the program's name of now, and other names for its switches.
        for version in ["v3.0.0", ""] {
            replaced_from(STARTER, version);
        }
        assert!(!too_old(FIRST) && !too_old("v3.0.10") && !too_old("v3.1.0-beta.1"));
    }

    fn replaced_from(before: &str, version: &str) {
        let s = crate::home::scratch::Scratch::new(&format!("native-before-{}-{}", before.len(), version.len()));
        let home = &s.0;
        let game = home.root.join("game");
        std::fs::create_dir_all(&game).unwrap();
        std::fs::write(game.join(GAME_EXE), b"").unwrap();
        let cfg = Config { game_dir: game.display().to_string(), ..Config::default() };
        let (root, made, own) = (dir(home), dir(home).join(NATIVE), native_home(home));
        for folder in [&made, &own.join("data").join(engine::TITLE).join("saves"), &own.join("cache-next"), &own.join("logs")] {
            std::fs::create_dir_all(folder).unwrap();
        }
        let kept = [own.join("data").join(engine::TITLE).join("saves").join("manifest"), own.join("cache-next").join("pipelines.bin"), own.join("logs").join("play-1.log"), made.join("render.pack")];
        kept.iter().for_each(|file| std::fs::write(file, b"the player's").unwrap());
        std::fs::write(root.join(before), b"MZ before").unwrap();
        std::fs::write(made.join(before), b"MZ its game").unwrap();
        std::fs::write(root.join(NOTE), format!(r#"{{"version":"{version}","exe_sha256":"aa","installed":7}}"#)).unwrap();
        PARTS_BEFORE.iter().for_each(|part| std::fs::write(made.join(part), b"MZ a part").unwrap());
        // A choice is found again under its name of now, and the rest of the file is as it was.
        let choices = own.join("data").join(engine::TITLE).join("settings.ini");
        std::fs::write(&choices, "[picture]\r\nfg_backend = darner\r\nscreenshot_folder=darner\nnote = darner two\nvsync = on").unwrap();

        let there = installed(home).expect("installed, not absent");
        assert_eq!((there.version.as_str(), there.exe_sha256.as_str(), there.old), (version, "aa", true));
        let native = engines(home, &cfg, &Pc::default()).native;
        assert!(native.installed && native.old && native.version == version, "{native:?}");
        assert_eq!(plan(home, &cfg, &Pc::default()).unwrap_err(), "native:old_engine");
        assert!(!first_start(home), "what it made is still there");

        let from = home.root.join("built.exe");
        std::fs::write(&from, b"MZ ours").unwrap();
        let note = install(home, &from, "v3.0.1").unwrap();
        assert_eq!(std::fs::read_to_string(&choices).unwrap(), "[picture]\r\nfg_backend = suspect\r\nscreenshot_folder=suspect\nnote = darner two\nvsync = on");
        assert_eq!(installed(home), Some(note.clone()));
        assert!(!note.old && !engines(home, &cfg, &Pc::default()).native.old);
        assert!(!serde_json::to_string(&note).unwrap().contains("old"), "never written down");
        assert!((before == STARTER || !root.join(before).exists() && !made.join(before).exists()) && PARTS_BEFORE.iter().all(|part| !made.join(part).exists()), "the programs of before are gone");
        let programs = |dir: &Path| std::fs::read_dir(dir).unwrap().flatten().map(|e| e.file_name().to_string_lossy().into_owned()).filter(|n| n.ends_with(".exe")).collect::<Vec<_>>();
        assert_eq!((programs(&root), programs(&made)), (vec![STARTER.to_string()], if before == STARTER { vec![STARTER.to_string()] } else { Vec::new() }), "and only the one with our name is left");
        assert_eq!(std::fs::read(starter(home)).unwrap(), b"MZ ours");
        for file in &kept {
            assert_eq!(std::fs::read(file).unwrap(), b"the player's", "{}", file.display());
        }
        assert_eq!(plan(home, &cfg, &Pc::default()).unwrap().exe, starter(home));
    }

    /// The program an update replaced is kept, that one alone, and the player goes back to it and forth again. What Native made and the player's own
    /// files stay as they are, and a program that is not the one noted is never put there.
    #[test]
    fn the_program_before_an_update_can_be_put_back_and_the_newer_one_again() {
        let s = crate::home::scratch::Scratch::new("native-back");
        let home = &s.0;
        let built = home.root.join("built.exe");
        let put = |bytes: &str, version: &str| {
            std::fs::write(&built, bytes).unwrap();
            install(home, &built, version).unwrap()
        };
        let now = || (std::fs::read_to_string(starter(home)).unwrap(), installed(home).unwrap().version, engines(home, &Config::default(), &Pc::default()).native.before);
        let is = |bytes: &str, version: &str, before: &str| assert_eq!(now(), (bytes.to_string(), version.to_string(), before.to_string()));
        put("MZ one", "v3.2.2");
        is("MZ one", "v3.2.2", "");
        assert_eq!(back(home).unwrap_err(), "native:no_before");
        let own = [native_home(home).join("data").join(engine::TITLE).join("settings.ini"), native_home(home).join("cache-next").join("pipelines.bin"), dir(home).join(NATIVE).join("render.pack")];
        own.iter().for_each(|file| home::write_atomic(file, b"the player's").unwrap());
        put("MZ two", "v3.3.0");
        is("MZ two", "v3.3.0", "v3.2.2");
        // The same one again is no other: what was kept stays.
        put("MZ two", "v3.3.0");
        is("MZ two", "v3.3.0", "v3.2.2");
        let one = back(home).unwrap();
        is("MZ one", "v3.2.2", "v3.3.0");
        assert_eq!(installed(home), Some(one));
        assert!(keeps(home, &hex::encode(<sha2::Sha256 as sha2::Digest>::digest(b"MZ two"))) && !keeps(home, "aa"));
        back(home).unwrap();
        is("MZ two", "v3.3.0", "v3.2.2");
        // One alone is kept: the last one.
        put("MZ three", "v3.3.1");
        is("MZ three", "v3.3.1", "v3.3.0");
        let files = std::fs::read_dir(dir(home)).unwrap().flatten().filter(|e| e.path().is_file()).count();
        assert_eq!(files, 3, "the program, its note and the one before");
        // Damaged: said, thrown away, and nothing else changes.
        std::fs::write(dir(home).join(BEFORE), b"MZ tw").unwrap();
        assert_eq!(back(home).unwrap_err(), "native:before_damaged");
        is("MZ three", "v3.3.1", "");
        // A program that is not the one that was noted is not one to go back to.
        std::fs::write(starter(home), b"MZ thr").unwrap();
        put("MZ four", "v3.4.1");
        is("MZ four", "v3.4.1", "");
        assert!(!dir(home).join(BEFORE).exists());
        own.iter().for_each(|file| assert_eq!(std::fs::read(file).unwrap(), b"the player's", "{}", file.display()));
    }

    /// An install noted by a date gets the first one with a number of ours; one of a later number is not taken back.
    #[test]
    fn an_install_noted_by_its_date_is_earlier_than_any_number() {
        for (noted, tag, gets) in [("v2026.12.25.01", "v3.0.0", true), ("", "v3.0.0", true), ("v3.0.0", "v3.0.0", true), ("v3.0.0", "v3.0.1", true), ("v3.0.1", "v3.0.0", false), ("v3.0.10", "v3.0.9", false)] {
            assert_eq!(no_later_than(noted, tag), gets, "{noted} {tag}");
        }
    }

    /// A window opened before a release is out keeps the list of the one before it: 3.1.0 was told to update to 3.0.1.
    #[test]
    fn a_list_that_is_behind_takes_nobody_back() {
        let of = |v: &str| Release { version: v.into(), tag: format!("v{v}"), sha256: v.into(), ..Release::default() };
        let note = |v: &str| Note { version: format!("v{v}"), exe_sha256: v.into(), old: too_old(v), ..Note::default() };
        for (listed, own, have, gets) in [
            ("3.0.1", "3.1.0", "3.1.0", ""),
            ("3.0.1", "3.1.0", "3.0.1", "3.1.0"),
            ("3.0.1", "3.1.0", "", "3.1.0"),
            ("3.1.0", "3.1.0", "3.1.0", ""),
            ("3.2.0", "3.1.0", "3.1.0", "3.2.0"),
            ("3.1.0", "3.1.0", "3.2.0", ""),
            ("3.0.0", "3.1.0", "3.0.0", "3.1.0"),
            ("", "3.1.0", "3.0.1", "3.1.0"),
            ("", "3.1.0", "3.1.0", ""),
            ("3.0.0", "", "3.0.0", ""),
        ] {
            let some = |v: &str| (!v.is_empty()).then(|| of(v));
            let have = (!have.is_empty()).then(|| note(have));
            assert_eq!(offer(some(listed), some(own), have.as_ref()), some(gets), "{listed} {own} {have:?}");
        }
        // Another build of the same number is one to fetch, as before.
        assert_eq!(offer(Some(of("3.1.0")), None, Some(&Note { exe_sha256: "local".into(), ..note("3.1.0") })), Some(of("3.1.0")));
    }

    /// The process we start ends ten seconds into the game, the game may start itself again, and the same program
    /// compiles pipelines before and behind it: only the game is a session.
    #[test]
    fn the_game_is_the_program_no_helper_started() {
        // Under the name the programs have, and under each they had: a game of an install of then is a game too.
        std::iter::once(STARTER).chain(STARTER_BEFORE).for_each(the_game_under);
        // A program of another name in the same place is not it, nor one of ours by the name alone.
        let (program, helper) = (Path::new(r"C:\n\native\suspect-native.exe"), Path::new(r"C:\n\suspect-native.exe"));
        let has = |id: u32, file: &Path| id == 20 && same_file(file, Path::new(r"C:\n\native\darner.exe"));
        assert_eq!(game_among(&[run("darner.exe", 20, 1)], &has, program, helper, None), Some(20));
        assert_eq!(game_among(&[run("suspect-native.exe", 20, 1)], &has, program, helper, None), None, "it runs from another file");
        assert_eq!(game_among(&[run("other.exe", 20, 1)], &has, program, helper, None), None);
    }

    fn the_game_under(name: &str) {
        let (at, beside) = (PathBuf::from(r"C:\n\native").join(name), PathBuf::from(r"C:\n").join(name));
        let other = PathBuf::from(r"D:\other").join(name);
        let files: &[(u32, &Path)] = &[(10, &beside), (11, &beside), (12, &beside), (20, &at), (21, &at), (22, &at), (30, &other)];
        let has = |id: u32, file: &Path| files.iter().any(|(i, f)| *i == id && same_file(f, file));
        // (What is looked for is always asked by the name of now.)
        let (program, helper) = (Path::new(r"C:\n\native").join(STARTER), Path::new(r"C:\n").join(STARTER));
        let among = |all: &[Running], starter| game_among(all, &has, &program, &helper, starter);
        // Our start (10) with its helper that compiles before play (11 -> 21): no game yet.
        let preparing = [run(name, 10, 1), run(name, 11, 10), run(name, 21, 11), run(name, 30, 1)];
        assert_eq!(among(&preparing, Some(10)), None);
        // The game (20) is our start's own child; the start then ends and the game is still it.
        assert_eq!(among(&[run(name, 10, 1), run(name, 20, 10)], Some(10)), Some(20));
        assert_eq!(among(&[run(name, 20, 10)], None), Some(20));
        // It started itself again (22, child of 20), with the helper waiting behind it (12).
        assert_eq!(among(&[run(name, 12, 10), run(name, 22, 20)], None), Some(22));
        // The game is closed, and the helper compiles the rest with the game's program (12 -> 21): no game.
        assert_eq!(among(&[run(name, 12, 10), run(name, 21, 12)], None), None);
        // Another install on this PC is not ours.
        assert_eq!(among(&[run(name, 30, 1)], None), None);
        assert_eq!(among(&[run("explorer.exe", 20, 1)], None), None);
    }

    /// The program that is started ends with 0 at once: what counts is the game it left, by its own code and its own number.
    #[test]
    fn a_followed_run_ends_with_the_games_own_code_or_by_cancel() {
        use std::os::windows::process::CommandExt;
        let _one = engine::CANCEL_TESTS.lock().unwrap_or_else(|e| e.into_inner());
        let s = crate::home::scratch::Scratch::new("native-follow");
        let home = &s.0;
        std::fs::create_dir_all(dir(home).join(NATIVE)).unwrap();
        // Windows' own command line, under the names of both programs.
        let cmd = Path::new(&std::env::var_os("SystemRoot").unwrap()).join("System32").join("cmd.exe");
        for to in [starter(home), program(home)] {
            std::fs::copy(&cmd, to).unwrap();
        }
        let log = home.root.join("run.log");
        let start = |line: String| Command::new(starter(home)).raw_arg("/d /c").raw_arg(line).stdin(Stdio::null()).stdout(Stdio::null()).stderr(Stdio::null()).creation_flags(CREATE_NO_WINDOW).spawn().unwrap();
        let plays = |seconds: u32, code: i32| format!(r#"start "" /b "{}" /d /c "ping -n {} 127.0.0.1 >nul & exit {code}""#, program(home).display(), seconds + 1);
        let _ = engine::cancelled();
        for code in [0u32, 21, 22, 0xC000_0005] {
            let said = std::cell::RefCell::new(Vec::new());
            assert_eq!(follow(home, start(plays(2, code as i32)), &log, &|p| said.borrow_mut().push(p.state)), Ok(Some(code)));
            assert_eq!(*said.borrow(), ["running"]);
        }
        let never = follow(home, start("exit 3".into()), &log, &|_| {}).unwrap_err();
        assert!(never.starts_with("native:start_failed:"), "{never}");
        for (line, came) in [("ping -n 60 127.0.0.1 >nul".to_string(), Err("cancelled".to_string())), (plays(60, 0), Ok(None))] {
            let starts = start(line);
            // (Until its game is there, where it has one.)
            std::thread::sleep(Duration::from_millis(1500));
            engine::cancel();
            assert_eq!(follow(home, starts, &log, &|_| {}), came);
            assert!(!engine::processes().iter().any(|p| has_file(p.id, &starter(home)) || has_file(p.id, &program(home))), "one of ours is still there");
        }
    }

    #[test]
    fn the_engine_of_a_start_is_the_last_one_chosen_while_it_is_there() {
        let info = |installed: bool, verdict: &str| Info { installed, verdict: verdict.into(), ..Info::default() };
        let (yes, no, old) = (info(true, "ok"), info(false, "no_engine"), info(true, "no_mesh_shaders"));
        assert_eq!(pick("", &yes, &yes), CLASSIC, "never chose: the one there was");
        assert_eq!(pick(NATIVE, &yes, &yes), NATIVE);
        assert_eq!(pick(CLASSIC, &yes, &yes), CLASSIC);
        assert_eq!(pick("", &yes, &no), NATIVE, "a new install without Classic");
        assert_eq!(pick(NATIVE, &no, &yes), CLASSIC, "Native was taken away");
        assert_eq!(pick(CLASSIC, &yes, &no), NATIVE);
        assert_eq!(pick("", &old, &yes), CLASSIC, "a card Native does not run");
        assert_eq!(pick("", &no, &no), CLASSIC);
    }

    /// One launcher for every maker's card: which engines a PC is offered (`gpu` "ok") and which one a new install
    /// starts with are the card's own answers. Classic is for NVIDIA's cards alone; Native for any card that does what
    /// it asks. Simulated cards, as a current driver answers Direct3D 12 for them: only an RTX 3070 was at hand.
    #[test]
    fn the_card_says_which_engines_a_pc_is_offered_and_which_one_it_starts_with() {
        use crate::gpu::{verdicts, Card, AMD, INTEL, NVIDIA};
        let card = |vendor, mesh_shaders| Card { vendor, feature_level_12: true, mesh_shaders, sm: 0x68, binding_tier: 3, tiled_tier: 3, enhanced_barriers: Some(true), ..Card::default() };
        let pc = |vendor, mesh_shaders| {
            let card = card(vendor, mesh_shaders);
            // (As `gpu::read` does: Classic is asked about NVIDIA's card alone, Native about the one it would draw with.)
            Pc { features: verdicts((vendor == NVIDIA).then_some(&card), Some(&card), None), ..Pc::default() }
        };
        let s = crate::home::scratch::Scratch::new("native-cards");
        let home = &s.0;
        let look = |chosen: &str, pc: &Pc| {
            let e = engines(home, &Config { engine: chosen.into(), ..Config::default() }, pc);
            (e.active, e.native.gpu == "ok", e.classic.gpu == "ok")
        };
        let (geforce, radeon, arc, too_old) = (pc(NVIDIA, true), pc(AMD, true), pc(INTEL, true), pc(AMD, false));
        // A new install, nothing there yet: what is offered and what is first.
        assert_eq!(look("", &geforce), (CLASSIC, true, true), "both, and the one this edition has always run on it");
        assert_eq!(look("", &radeon), (NATIVE, true, false), "Native alone");
        assert_eq!(look("", &arc), (NATIVE, true, false));
        assert_eq!(look("", &too_old), (CLASSIC, false, false), "neither is offered");
        // Both installed.
        let from = home.root.join("built.exe");
        std::fs::write(&from, b"MZ ours").unwrap();
        install(home, &from, "v3.0.1").unwrap();
        let version = home.versions().join("v3.0.0");
        std::fs::create_dir_all(&version).unwrap();
        std::fs::write(version.join(crate::home::ENGINE_EXE), b"x").unwrap();
        assert_eq!((look("", &geforce), look(NATIVE, &geforce), look(CLASSIC, &geforce)), ((CLASSIC, true, true), (NATIVE, true, true), (CLASSIC, true, true)));
        // The card was changed for another maker's, or the folder came from another PC: the choice made on NVIDIA's
        // card does not send this one to an engine it cannot run.
        for other in [&radeon, &arc] {
            assert_eq!((look("", other), look(CLASSIC, other), look(NATIVE, other)), ((NATIVE, true, false), (NATIVE, true, false), (NATIVE, true, false)));
        }
        assert_eq!(look(CLASSIC, &too_old), (CLASSIC, false, false), "nothing runs: the choice stays, and the window says why");
    }

    #[test]
    fn a_command_can_set_natives_switches_for_one_run_and_not_what_the_launcher_gives() {
        let given = || Start { env: BTreeMap::from([("SUSPECT_NATIVE_HOME".to_string(), "ours".to_string())]), ..Start::default() };
        let set = |names: &[&str]| names.iter().map(|k| (k.to_string(), "1".to_string())).collect::<BTreeMap<_, _>>();
        let mut start = given();
        with_switches(&mut start, &set(&["SUSPECT_NATIVE_TRIED"])).unwrap();
        assert_eq!((start.env["SUSPECT_NATIVE_TRIED"].as_str(), start.settings["SUSPECT_NATIVE_TRIED"].as_str()), ("1", "1"), "it arrives, and is noted");
        for no in ["SUSPECT_ASYNC_COMPUTE", "SUSPECT_NATIVE_HOME", "SUSPECT_NATIVE_home", "SUSPECT_NATIVE_DATA_DIR", "SUSPECT_NATIVE_LANGUAGE"] {
            let mut start = given();
            let why = with_switches(&mut start, &set(&["SUSPECT_NATIVE_A_GOOD_ONE", no])).unwrap_err();
            assert!(why.contains(no), "{why}");
            assert!(start.env == given().env && start.settings.is_empty(), "{no}: nothing of a refused command stays");
        }
    }

    #[test]
    fn a_start_is_natives_own_command_with_its_folders_apart() {
        let s = crate::home::scratch::Scratch::new("native-plan");
        let home = &s.0;
        let game = home.root.join("game");
        std::fs::create_dir_all(&game).unwrap();
        let mut cfg = Config { game_dir: game.display().to_string(), picture: "series-s".into(), lang: "es".into(), ..Config::default() };
        let pc = Pc::default();
        assert_eq!(plan(home, &cfg, &pc).unwrap_err(), "native:no_engine");
        let from = home.root.join("built.exe");
        std::fs::write(&from, b"not a program").unwrap();
        assert_eq!(install(home, &from, "v1").unwrap_err(), "native:not_a_program");
        std::fs::write(&from, b"MZ program").unwrap();
        let note = install(home, &from, "v3.0.1").unwrap();
        assert_eq!(installed(home), Some(note.clone()));
        assert_eq!(plan(home, &cfg, &pc).unwrap_err(), "native:no_game");
        std::fs::write(game.join(GAME_EXE), b"").unwrap();
        let mut start = plan(home, &cfg, &pc).unwrap();
        assert!(!start.env.contains_key("SUSPECT_NATIVE_NO_MODS"));
        assert_eq!(start.env["SUSPECT_NATIVE_MODS_DIR"], home.mods().display().to_string(), "the folder of the Mods page");
        without_mods(&mut start);
        assert_eq!((start.env["SUSPECT_NATIVE_NO_MODS"].as_str(), start.settings["clean"].as_str()), ("1", "1"), "once without mods, and noted so");
        assert_eq!(start.args, ["run", &game.join(GAME_EXE).display().to_string(), "--console", "series-s"]);
        assert_eq!((start.tag.as_str(), start.exe_sha256.as_str()), ("native-v3.0.1", note.exe_sha256.as_str()));
        assert_eq!(start.env["SUSPECT_NATIVE_HOME"], home.root.join("native").join("home").display().to_string());
        assert_eq!((start.env["SUSPECT_NATIVE_UPDATE_CHECK"].as_str(), start.env["SUSPECT_NATIVE_LANGUAGE"].as_str()), ("0", "es"));
        assert_eq!(start.env["SUSPECT_NATIVE_PRELOAD_WINDOW"], "0", "the work before the game is shown by this launcher alone");
        assert!(!start.env.contains_key("SUSPECT_NATIVE_DLSS_PATH"), "no NVIDIA card, none of its files");
        for (choice, want) in [("", None), ("keys", Some(("1", "1"))), ("pad", Some(("0", "0"))), ("other", None)] {
            cfg.native_controls = choice.into();
            let env = plan(home, &cfg, &pc).unwrap().env;
            assert_eq!(env.get("SUSPECT_NATIVE_MNK").map(String::as_str).zip(env.get("SUSPECT_NATIVE_NO_PADS").map(String::as_str)), want, "{choice}");
        }
        assert!(start.root.starts_with(&home.root) && !start.root.starts_with(home.versions()), "apart from Classic's versions");
        // Its cache is in its own folder, or in the one the player chose for the engines' caches.
        let cache = |start: &Start| (start.env["SUSPECT_NATIVE_CACHE_DIR"].clone(), start.cache.clone());
        let own = native_home(home).join("cache-next");
        assert_eq!(cache(&plan(home, &cfg, &pc).unwrap()), (own.display().to_string(), own));
        let drive = home.root.join("other drive");
        std::fs::create_dir_all(&drive).unwrap();
        crate::cachesize::choose_cache(&home.root, Some(&drive)).unwrap();
        let there = drive.join(crate::home::NATIVE_CACHE_FOLDER);
        assert_eq!(cache(&plan(home, &cfg, &pc).unwrap()), (there.display().to_string(), there));
        crate::cachesize::choose_cache(&home.root, None).unwrap();
        cfg.picture.clear();
        assert_eq!(plan(home, &cfg, &pc).unwrap().args.len(), 2, "the console of the game's own menu");
        assert!(first_start(home) && !compiling(home));
        // The word about antivirus programs: until the game's program is there, and once after Native was brought up to date.
        let put = |at: PathBuf, s: u64| {
            std::fs::create_dir_all(at.parent().unwrap()).unwrap();
            std::fs::File::create(at).unwrap().set_modified(std::time::UNIX_EPOCH + Duration::from_secs(s)).unwrap();
        };
        let made = home.root.join("native").join("native").join("suspect-native.exe");
        assert!(writes_program(home));
        put(starter(home), 100);
        put(made.clone(), 200);
        assert!(!writes_program(home));
        put(starter(home), 300);
        put(home.logs().join("1-native.log"), 250);
        assert!(writes_program(home), "brought up to date since");
        put(home.logs().join("2-native.log"), 400);
        assert!(!writes_program(home), "started since: what it makes is the same");
        std::fs::remove_file(&made).unwrap();
        assert!(writes_program(home), "taken away, by an antivirus program for one");
        // Discord: on, as Classic has it, or as said here.
        assert!(discord_on(home, &cfg));
        let file = crate::settings::path(home);
        std::fs::create_dir_all(file.parent().unwrap()).unwrap();
        for off in ["false", "\"off\""] {
            std::fs::write(&file, format!("[suspect]\ndiscord_presence = {off}\n")).unwrap();
            assert!(!discord_on(home, &cfg), "{off}");
        }
        cfg.native_discord = Some(true);
        assert!(discord_on(home, &cfg));
    }

    #[test]
    fn a_start_says_the_add_ons_found_or_turned_on_and_no_others() {
        let s = crate::home::scratch::Scratch::new("native-addons");
        let home = &s.0;
        let game = home.root.join("Games").join("game");
        std::fs::create_dir_all(&game).unwrap();
        std::fs::write(game.join(GAME_EXE), b"").unwrap();
        std::fs::write(home.root.join("built.exe"), b"MZ").unwrap();
        install(home, &home.root.join("built.exe"), "v3.0.1").unwrap();
        let mut cfg = Config { game_dir: game.display().to_string(), ..Config::default() };
        let said = |cfg: &Config| plan(home, cfg, &Pc::default()).unwrap().env.get("SUSPECT_NATIVE_OWNED").cloned();
        assert_eq!(said(&cfg), None, "nothing found, nothing turned on");
        cfg.native_addons.insert("vice_city".into(), true);
        assert_eq!(said(&cfg).as_deref(), Some("9PLVSSH8849X"), "turned on here, without Classic on this PC");
        std::fs::create_dir_all(game.join("DLC")).unwrap();
        std::fs::write(game.join("DLC").join("MicrosoftGame.config"), "<Game><StoreId>9PN4LLBR8RCH</StoreId></Game>").unwrap();
        assert_eq!(said(&cfg).as_deref(), Some("9PN4LLBR8RCH,9PLVSSH8849X"), "the package that is there is on by itself");
        cfg.native_addons.insert("ultimate".into(), false);
        assert_eq!(said(&cfg).as_deref(), Some("9PLVSSH8849X"), "until it is turned off");
        // What Classic's file says holds for one that was not said here, and its other ids go along.
        cfg.native_addons.clear();
        let file = crate::settings::path(home);
        std::fs::create_dir_all(file.parent().unwrap()).unwrap();
        std::fs::write(&file, "[addons]\nultimate_edition = false\nvice_city_pack = true\nextra_ids = [\"9NEXAMPLE001\", \" \"]\n").unwrap();
        assert_eq!(said(&cfg).as_deref(), Some("9PLVSSH8849X,9NEXAMPLE001"));
        assert!(!plan(home, &cfg, &Pc::default()).unwrap().env.contains_key("SUSPECT_NATIVE_DLC_OWNED"), "Native's own menu keeps its say");
    }

    /// A program of this test's own in the place of Native's: it writes down the variables it was given.
    #[test]
    fn native_is_given_its_switches_and_none_of_the_pcs() {
        let s = crate::home::scratch::Scratch::new("native-names");
        let root = s.0.root.clone();
        std::fs::create_dir_all(&root).unwrap();
        let start = Start { root: root.clone(), exe: PathBuf::from(std::env::var("ComSpec").unwrap()), args: vec!["/c".into(), "set".into()], env: BTreeMap::from([("SUSPECT_NATIVE_OWNED".to_string(), "A,B".to_string())]), ..Start::default() };
        std::env::set_var("SUSPECT_NATIVE_TEST_LEFT", "1");
        let log = root.join("names.log");
        spawn(&start, &log).unwrap().wait().unwrap();
        std::env::remove_var("SUSPECT_NATIVE_TEST_LEFT");
        let said = std::fs::read_to_string(engine::with_end(&log, ".stdout.log")).unwrap();
        assert!(said.lines().any(|l| l == "SUSPECT_NATIVE_OWNED=A,B") && !said.contains("TEST_LEFT"));
    }

    /// The player's own MFG Unlocker goes to an RTX 20 or 30 alone, while its file is there, and not in a start without mods.
    #[test]
    fn a_start_is_given_the_mfg_unlocker_on_an_rtx_20_or_30() {
        use crate::gpu::{Card, AMD, NVIDIA};
        let s = crate::home::scratch::Scratch::new("native-unlocker");
        let home = &s.0;
        let (game, dll) = (home.root.join("game"), home.root.join("MFGUnlocker.dll"));
        std::fs::create_dir_all(&game).unwrap();
        for at in [game.join(GAME_EXE), home.root.join("built.exe"), dll.clone()] {
            std::fs::write(at, b"MZ").unwrap();
        }
        install(home, &home.root.join("built.exe"), "v3.2.0").unwrap();
        let mut cfg = Config { game_dir: game.display().to_string(), mfg_unlocker: dll.display().to_string(), ..Config::default() };
        let card = |vendor, arch| Some(Card { vendor, arch, ..Card::default() });
        let both = |arch| Pc { card: card(NVIDIA, arch), native_card: card(NVIDIA, arch), ..Pc::default() };
        let start = |cfg: &Config, arch| plan(home, cfg, &both(arch)).unwrap();
        let given = |start: &Start| start.env.get("SUSPECT_NATIVE_MFG_UNLOCKER_DLL").cloned();
        for (arch, gets) in [(Arch::Turing, true), (Arch::Ampere, true), (Arch::Ada, false), (Arch::Blackwell, false)] {
            assert_eq!(given(&start(&cfg, arch)), gets.then(|| dll.display().to_string()), "{arch:?}");
        }
        // Of two cards, the one Native draws with counts, not Classic's.
        for (classic, native, gets) in [
            (card(NVIDIA, Arch::Ampere), card(AMD, Arch::Unknown), false),
            (card(NVIDIA, Arch::Ampere), card(NVIDIA, Arch::Ada), false),
            (card(NVIDIA, Arch::Ampere), card(NVIDIA, Arch::Blackwell), false),
            (card(NVIDIA, Arch::Ada), card(NVIDIA, Arch::Ampere), true),
        ] {
            let name = format!("{:?} beside {:?}", native, classic);
            let mixed = plan(home, &cfg, &Pc { card: classic, native_card: native, ..Pc::default() }).unwrap();
            assert_eq!(given(&mixed).is_some(), gets, "{name}");
        }
        let mut clean = start(&cfg, Arch::Ampere);
        without_mods(&mut clean);
        assert_eq!(given(&clean), None);
        // One before 3.2.0 gets none; what is tried before that release does.
        for (version, gets) in [("v3.1.1", false), ("v3.2.0-beta1", true), ("v3.10.0", true), ("v3.2.0", true)] {
            install(home, &home.root.join("built.exe"), version).unwrap();
            assert_eq!(given(&start(&cfg, Arch::Ampere)).is_some(), gets, "{version}");
        }
        let no_hags = plan(home, &cfg, &Pc { hags: Some(false), ..both(Arch::Ampere) }).unwrap();
        assert_eq!(given(&no_hags), None, "without Windows' GPU scheduling");
        // Turned off in Native's own menu, or in Classic's options while that menu says nothing.
        let menu = saves(home).saves.with_file_name("menu_style.ini");
        std::fs::create_dir_all(menu.parent().unwrap()).unwrap();
        for (says, gets) in [("0", false), ("Off", false), ("auto", true), ("1", true)] {
            std::fs::write(&menu, format!("aniso = 8\nmfg_unlocker = {says}\n")).unwrap();
            assert_eq!(given(&start(&cfg, Arch::Ampere)).is_some(), gets, "{says}");
        }
        let classic = crate::settings::path(home);
        std::fs::create_dir_all(classic.parent().unwrap()).unwrap();
        std::fs::write(&classic, "[graphics]\nmfg_unlocker = \"off\"\n").unwrap();
        assert!(given(&start(&cfg, Arch::Ampere)).is_some(), "Native's own menu says yes");
        std::fs::remove_file(&menu).unwrap();
        assert_eq!(given(&start(&cfg, Arch::Ampere)), None);
        std::fs::remove_file(&classic).unwrap();
        assert!(given(&start(&cfg, Arch::Ampere)).is_some());
        std::fs::remove_file(&dll).unwrap();
        assert_eq!(given(&start(&cfg, Arch::Ampere)), None, "its file is gone");
        cfg.mfg_unlocker.clear();
        assert_eq!(given(&start(&cfg, Arch::Ampere)), None, "none chosen");
    }

    #[test]
    fn intels_files_count_only_together() {
        let s = crate::home::scratch::Scratch::new("native-xess");
        let home = &s.0;
        for folder in [native_home(home).join("intel-xess"), dir(home).join("xess")] {
            std::fs::create_dir_all(&folder).unwrap();
            for (name, there) in FETCHED_INTEL.iter().zip([false, true]) {
                std::fs::write(folder.join(name), b"MZ").unwrap();
                assert_eq!(files(home, Arch::Ampere).xess, there, "{}", folder.display());
            }
            std::fs::remove_dir_all(&folder).unwrap();
        }
    }

    #[test]
    fn a_start_is_given_the_files_lent_and_ray_reconstruction_once() {
        use crate::gpu::{Card, NVIDIA};
        let s = crate::home::scratch::Scratch::new("native-lent");
        let home = &s.0;
        let game = home.root.join("game");
        let file = |at: PathBuf| {
            std::fs::create_dir_all(at.parent().unwrap()).unwrap();
            std::fs::write(at, b"MZ").unwrap();
        };
        file(game.join(GAME_EXE));
        file(home.root.join("built.exe"));
        install(home, &home.root.join("built.exe"), "v3.0.1").unwrap();
        let cfg = Config { game_dir: game.display().to_string(), ..Config::default() };
        let card = Some(Card { vendor: NVIDIA, arch: Arch::Ampere, ..Card::default() });
        let pc = Pc { card: card.clone(), native_card: card.clone(), ..Pc::default() };
        // The DLSS 5 model lent, and the one the window looks for, are of the card that draws while it is NVIDIA's.
        let with = |vendor, arch| lent_arch(&Pc { native_card: Some(Card { vendor, arch, ..Card::default() }), ..pc.clone() });
        assert_eq!((with(NVIDIA, Arch::Blackwell), with(crate::gpu::AMD, Arch::Unknown), lent_arch(&Pc::default())), (Some(Arch::Blackwell), Some(Arch::Ampere), None));
        let given = || plan(home, &cfg, &pc).unwrap().env.get("SUSPECT_NATIVE_DLSS_PATH").cloned();
        let settings = saves(home).saves.with_file_name("settings.ini");
        first_settings(home, &pc);
        assert!(given().is_none() && !settings.exists() && files(home, Arch::Ampere) == Files::default(), "nothing to give");
        // A whole fetch counts by itself; one from before it had Ray Reconstruction is to be asked for again.
        let sdk = native_home(home).join("nvidia-sdk").join("Streamline").join("bin").join("x64");
        for name in &FETCHED_NVIDIA[..8] {
            file(sdk.join(name));
        }
        assert!(!files(home, Arch::Ampere).dlss);
        // A split installation beside Native. Its own pacing needs to find DLSS-G in streamline too.
        let beside = dir(home);
        let streamline = beside.join("streamline");
        file(beside.join("dlss/nvngx_dlss.dll"));
        for dll in ["sl.interposer.dll", "sl.common.dll", "sl.dlss_g.dll", "sl.reflex.dll", "sl.pcl.dll"] {
            file(streamline.join(dll));
        }
        let named = || plan(home, &cfg, &pc).unwrap().env.get("SUSPECT_NATIVE_STREAMLINE_DIR").cloned();
        assert_eq!(named(), None, "never name an incomplete folder");
        file(streamline.join("nvngx_dlssg.dll"));
        assert_eq!(named(), Some(streamline.display().to_string()), "direct NGX also needs the frame generator beside Native");
        file(sdk.join(FETCHED_NVIDIA[8]));
        assert!(files(home, Arch::Ampere).dlss && given().is_none());
        let models = lent(home).join("dlss");
        for name in ["nvngx_dlss.dll", "nvngx_dlssd.dll", "nvngx_dlssnr.dll"] {
            file(models.join(name));
        }
        assert_eq!(given(), Some(models.display().to_string()), "they go before the fetch");
        assert!(files(home, Arch::Ampere).model);
        first_settings(home, &Pc { card, native_card: Some(Card { vendor: crate::gpu::AMD, ..Card::default() }), ..Pc::default() });
        assert!(!settings.exists(), "a Radeon draws, with an NVIDIA card second");
        first_settings(home, &pc);
        assert_eq!(std::fs::read_to_string(&settings).unwrap(), "[picture]\nray_reconstruction = on\n");
        std::fs::write(&settings, "ray_reconstruction = off\n").unwrap();
        first_settings(home, &pc);
        assert_eq!(std::fs::read_to_string(&settings).unwrap(), "ray_reconstruction = off\n", "the player's own stays");
    }
}
