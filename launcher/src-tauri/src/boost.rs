// SPDX-License-Identifier: GPL-3.0-or-later
//! Suspect Boost: gives the game the RAM and the card's memory that other programs hold, before it starts. The player
//! turns it on and names every program it may close; nothing is named for them.
//!
//! It closes programs as their own X does and takes no for an answer: one that asks about its changes, or that stays by
//! the clock, is left open and said. What it says it gave back is Windows' own number before and after, and never more than
//! what the programs that did close were holding.
//!
//! Three things others do are left out:
//! - Emptying Windows' standby list. Its pages already count as available, and Windows hands them out the moment a
//!   program asks ("Physical memory and the file cache", Microsoft Learn: `ullAvailPhys` is the sum of the standby, free
//!   and zero lists). Emptying it needs an administrator and makes the game read again from disk what was in memory.
//! - Emptying other programs' working sets (`EmptyWorkingSet`): see `emptying_a_working_set_only_moves_the_memory`.
//! - Anything at intervals while the game runs.

use crate::checks::{GAME_COMMIT_MB, LOW_FREE_RAM_MB};
use crate::engine::{self, Progress};
use crate::gpu::{Card, Pc};
use crate::home::{self, Config, Home};
use crate::native;
use serde::{Deserialize, Serialize};
use std::collections::{BTreeMap, HashMap, HashSet};
use std::path::PathBuf;
use std::sync::atomic::{AtomicBool, Ordering::SeqCst};
use std::sync::{mpsc, Arc};
use std::time::{Duration, Instant};

mod pc;

const MB: u64 = 1 << 20;
/// Under both a program is not worth a line of the list, nor closing.
const WORTH_RAM_MB: u64 = 50;
const WORTH_VRAM_MB: u64 = 30;
/// How long the programs have to close, and how long PLAY waits for all of this, whatever happens to it.
const TO_CLOSE: Duration = Duration::from_secs(5);
const TO_PLAY: Duration = Duration::from_secs(8);
/// What a program without a window left has to end, before it is said to go on in the background.
const TO_LEAVE: Duration = Duration::from_millis(1500);
/// Windows takes a program's memory back a moment after it ends.
const TO_SETTLE: Duration = Duration::from_millis(400);

pub const OFF: &str = "off";
pub const SMART: &str = "smart";
pub const CUSTOM: &str = "custom";

// ---- what the player chose ----

/// In a file of its own beside the launcher's settings: the names of the player's programs stay out of the reports,
/// which carry those.
#[derive(Serialize, Deserialize, Clone, Debug, PartialEq)]
#[serde(default)]
pub struct Settings {
    pub mode: String,
    /// PLAY frees memory first; without it only the page's own button does.
    pub before_play: bool,
    /// What PLAY closed is opened again after the game.
    pub reopen: bool,
    /// The programs it may close: their keys ([`key`]) and names.
    pub apps: BTreeMap<String, String>,
}

impl Default for Settings {
    fn default() -> Settings {
        Settings { mode: OFF.into(), before_play: true, reopen: false, apps: BTreeMap::new() }
    }
}

fn file(home: &Home) -> PathBuf {
    home.launcher().join("boost.json")
}

/// A file that cannot be read is the feature turned off.
pub fn load(home: &Home) -> Settings {
    let mut set: Settings = std::fs::read(file(home)).ok().and_then(|t| serde_json::from_slice(&t).ok()).unwrap_or_default();
    if ![SMART, CUSTOM].contains(&set.mode.as_str()) {
        set.mode = OFF.into();
    }
    set
}

pub fn save(home: &Home, set: &Settings) -> Result<(), String> {
    if ![OFF, SMART, CUSTOM].contains(&set.mode.as_str()) {
        return Err(format!("no such mode: {}", set.mode));
    }
    home::write_atomic(&file(home), &serde_json::to_vec_pretty(set).map_err(|e| e.to_string())?)
}

// ---- the programs ----

/// One running program, as `pc.rs` reads it. Memory in bytes.
#[derive(Clone, Debug, Default)]
struct Proc {
    pid: u32,
    parent: u32,
    /// When it started; 0: Windows does not let us look at it.
    born: u64,
    /// Its file's name in lower case, and the whole path.
    name: String,
    path: String,
    aumid: String,
    company: String,
    title: String,
    ram: u64,
    commit: u64,
    vram: u64,
    /// It has a window that its X would close, and whether that is a console's or a terminal's.
    window: bool,
    console: bool,
    in_windows: bool,
    service: bool,
    critical: bool,
    above: bool,
}

/// A program of the list: all its processes together.
#[derive(Serialize, Clone, Debug, Default, PartialEq)]
pub struct App {
    pub key: String,
    pub name: String,
    pub ram_mb: u64,
    pub vram_mb: u64,
    /// What it has committed: RAM, and what Windows keeps of it elsewhere.
    pub commit_mb: u64,
    pub count: usize,
    /// Why it is not offered ([`shield`]); "": it is.
    pub shield: &'static str,
    /// What to know before closing it: "voice", "record", "browser" or "".
    pub note: &'static str,
    /// Why it cannot be closed now: "asks" (a question of its own is open), "tray" (no window), "away" (not open) or "".
    pub cannot: &'static str,
    pub chosen: bool,
    /// Its processes, for the moment of closing, and the program to open again.
    #[serde(skip)]
    members: Vec<(u32, u64, String)>,
    #[serde(skip)]
    roots: Vec<u32>,
    #[serde(skip)]
    root: Again,
}

/// The same program in its next version: the numbers in its folders are left out (`app-1.0.9035`, `120.0.6099.71`).
fn key(p: &Proc) -> String {
    if !p.aumid.is_empty() {
        return format!("app:{}", p.aumid.to_lowercase());
    }
    let version = |part: &str| {
        let part = part.trim_start_matches("app-").trim_start_matches('v');
        part.contains('.') && part.chars().all(|c| c.is_ascii_digit() || c == '.') && part.starts_with(|c: char| c.is_ascii_digit())
    };
    p.path.to_lowercase().split('\\').map(|part| if version(part) { "*" } else { part }).collect::<Vec<_>>().join("\\")
}

const WEBVIEW: &str = "msedgewebview2.exe";

/// Whether `child` is a part of the program that started it, and not another that it opened.
fn part_of(parent: &Proc, child: &Proc) -> bool {
    if parent.born == 0 || parent.born > child.born || parent.path.is_empty() || child.path.is_empty() {
        return false;
    }
    let (over, under) = (parent.path.to_lowercase(), child.path.to_lowercase());
    let dir = pc::folder(&over);
    // A game that a shop opened is no part of the shop, wherever it is kept.
    let game = |path: &str| path.contains(r"\steamapps\common\");
    over == under
        || child.name == WEBVIEW
        || !parent.in_windows && dir.contains('\\') && under.strip_prefix(dir).is_some_and(|rest| rest.starts_with('\\')) && (game(&over) || !game(&under))
}

/// What the launcher itself stands on, and where the game's files are.
struct Around {
    me: u32,
    /// In lower case, ending in a backslash.
    ours: Vec<String>,
}

/// Makers whose programs run a part of the PC, protect it, or let somebody use it: by the name in their files, in lower case.
const MAKERS: [(&str, &[&str]); 5] = [
    ("driver", &["nvidia", "advanced micro devices", "intel corporation", "intel(r)", "realtek", "qualcomm", "mediatek", "micro-star", "guru3d", "unwinder", "asustek", "giga-byte", "gigabyte", "asrock", "lenovo", "dell inc", "hp inc", "acer inc", "nzxt", "cooler master", "lian li"]),
    ("antivirus", &["avast", "avg tech", "gen digital", "norton", "symantec", "broadcom", "kaspersky", "bitdefender", "eset", "mcafee", "malwarebytes", "sophos", "trend micro", "f-secure", "withsecure", "panda security", "avira", "crowdstrike", "sentinelone", "webroot", "comodo", "g data", "doctor web", "check point", "cylance", "fortinet", "palo alto", "qihoo", "huorong"]),
    ("remote", &["teamviewer", "anydesk", "rustdesk", "purslane", "parsec", "realvnc", "uvnc", "logmein", "goto group", "splashtop", "connectwise", "citrix", "lizardbyte", "moonlight", "wireguard", "openvpn", "tailscale", "zerotier", "nordvpn", "nord security", "proton ag", "mullvad", "expressvpn", "cloudflare"]),
    ("input", &["logitech", "razer", "corsair", "steelseries", "hyperx", "wooting", "elgato", "roccat", "glorious", "synaptics", "wacom", "8bitdo", "tobii", "nefarius", "autohotkey", "disc soft", "ds4windows", "nv access", "freedom scientific", "vispero", "vb-audio", "focusrite", "a-volute", "nahimic", "dolby", "dts,", "creative technology", "sonos"]),
    ("anticheat", &["easyanticheat", "easy anti-cheat", "battleye", "riot games", "faceit"]),
];

/// The same by the program's own file name, for those that sign with nothing or with a name that says little.
const NAMES: [(&str, &[&str]); 7] = [
    ("driver", &["msiafterburner.exe", "rtss.exe", "fancontrol.exe", "hwinfo64.exe", "openrgb.exe"]),
    ("antivirus", &["msmpeng.exe", "securityhealthsystray.exe"]),
    ("remote", &["remoting_host.exe", "sunshine.exe", "winvnc.exe", "tvnserver.exe", "mstsc.exe", "msrdc.exe", "quickassist.exe", "openvpn-gui.exe"]),
    ("input", &["ds4windows.exe", "joytokey.exe", "rewasd.exe", "x360ce.exe", "antimicrox.exe", "autohotkey64.exe", "autohotkey32.exe", "autohotkeyu64.exe", "nvda.exe", "jfw.exe", "voicemeeter.exe", "voicemeeterpro.exe", "voicemeeter8.exe"]),
    // The game may have come from one of them, and they keep its saves and its friends.
    ("store", &["steam.exe", "epicgameslauncher.exe", "rockstarservice.exe", "socialclubhelper.exe", "galaxyclient.exe", "eadesktop.exe", "ubisoftconnect.exe", "upc.exe", "battle.net.exe", "xboxpcapp.exe"]),
    // One file runs any number of programs: allowing it would allow them all.
    ("host", &["java.exe", "javaw.exe", "python.exe", "pythonw.exe", "node.exe", "dotnet.exe", "electron.exe", "wscript.exe", "mshta.exe"]),
    // They may have work going, and close with it without asking.
    ("terminal", &["windowsterminal.exe", "openconsole.exe", "conhost.exe", "cmd.exe", "powershell.exe", "pwsh.exe", "wezterm-gui.exe", "alacritty.exe", "mintty.exe", "conemu.exe", "conemu64.exe", "tabby.exe", "hyper.exe", "warp.exe"]),
];

/// Why a program is not offered to close, by the first sign that says so. In doubt it is not: "unknown".
fn shield(p: &Proc, around: &Around) -> &'static str {
    let own = p.path.to_lowercase();
    if p.pid == around.me || home::LAUNCHER_NAMES.iter().any(|n| n.eq_ignore_ascii_case(&p.name)) {
        return "launcher";
    }
    if home::is_engine_name(&p.name) || p.name == home::GAME_EXE || p.name == "victory-amd.exe" || p.name.contains("suspect-native") || around.ours.iter().any(|dir| own.starts_with(dir)) {
        return "game";
    }
    if p.born == 0 || own.is_empty() {
        return "unknown";
    }
    if p.in_windows || p.critical || ["microsoftwindows.", "microsoft.windows."].iter().any(|a| p.aumid.to_lowercase().starts_with(a)) {
        return "windows";
    }
    if p.service {
        return "service";
    }
    if p.console {
        return "terminal";
    }
    let company = p.company.to_lowercase();
    let named = NAMES.iter().find(|(_, names)| names.contains(&p.name.as_str())).map(|(why, _)| *why);
    let made = || MAKERS.iter().find(|(_, makers)| makers.iter().any(|m| company.starts_with(m) || company.contains(&format!(" {m}")))).map(|(why, _)| *why);
    if let Some(why) = named.or_else(made) {
        return why;
    }
    if p.above {
        return "admin";
    }
    // A web view whose program is not known.
    if p.name == WEBVIEW { "unknown" } else { "" }
}

/// What the player should know before closing it. None of these is protected, and none is ever chosen for them.
fn note(name: &str) -> &'static str {
    const NOTES: [(&str, &[&str]); 3] = [
        ("record", &["obs64.exe", "obs32.exe", "streamlabs obs.exe", "streamlabs desktop.exe", "xsplit.core.exe", "medal.exe", "outplayed.exe", "bdcam.exe", "action.exe", "sharex.exe"]),
        ("voice", &["discord.exe", "discordptb.exe", "discordcanary.exe", "ts3client_win64.exe", "teamspeak.exe", "mumble.exe", "ms-teams.exe", "teams.exe", "zoom.exe", "slack.exe", "skype.exe"]),
        ("browser", &["chrome.exe", "msedge.exe", "firefox.exe", "brave.exe", "opera.exe", "vivaldi.exe", "arc.exe", "zen.exe", "librewolf.exe"]),
    ];
    NOTES.iter().find(|(_, names)| names.contains(&name)).map_or("", |(what, _)| what)
}

/// Whether `child` is a program to the player's eyes, whoever opened it and wherever it is kept: another file with a
/// window of its own. It gets a line of its own, for nothing is closed that was not named.
fn stands_alone(parent: &Proc, child: &Proc) -> bool {
    child.window && child.name != WEBVIEW && !child.path.eq_ignore_ascii_case(&parent.path)
}

/// The programs by application, the largest first: every process with the one it is a part of. An application is
/// protected as soon as one of its processes is, or one of the program that opened it from its own folders.
fn group(all: &[Proc], around: &Around) -> Vec<App> {
    let by_pid: HashMap<u32, &Proc> = all.iter().map(|p| (p.pid, p)).collect();
    let up = |p: &Proc| by_pid.get(&p.parent).copied().filter(|up| up.pid != p.pid && up.born <= p.born);
    let root = |p: &Proc, whole: bool| {
        let mut at = by_pid[&p.pid];
        for _ in 0..64 {
            match up(at) {
                Some(over) if part_of(over, at) && (whole || !stands_alone(over, at)) => at = over,
                _ => break,
            }
        }
        at.pid
    };
    // The programs this launcher was opened from: closing one could take it along.
    let mut below: HashSet<u32> = HashSet::new();
    let mut at = by_pid.get(&around.me).copied();
    while let Some(p) = at.filter(|p| below.insert(p.pid)) {
        at = up(p);
    }
    let why = |p: &Proc| Some(shield(p, around)).filter(|why| !why.is_empty()).unwrap_or(if below.contains(&p.pid) { "launcher" } else { "" });
    let mut guarded: HashMap<u32, &'static str> = HashMap::new();
    for p in all {
        let own = guarded.entry(root(p, true)).or_default();
        if own.is_empty() {
            *own = why(p);
        }
    }
    let mut apps: BTreeMap<String, App> = BTreeMap::new();
    for p in all {
        let of = by_pid[&root(p, false)];
        let app = apps.entry(if of.path.is_empty() { format!("?{}", of.name) } else { key(of) }).or_insert_with_key(|key| App {
            key: key.clone(),
            name: if of.title.is_empty() { of.name.trim_end_matches(".exe").to_string() } else { of.title.clone() },
            root: Again { path: of.path.clone(), aumid: of.aumid.clone(), pid: of.pid, born: of.born },
            ..App::default()
        });
        app.ram_mb += p.ram;
        app.vram_mb += p.vram;
        app.commit_mb += p.commit;
        app.count += 1;
        if of.pid == p.pid {
            app.roots.push(p.pid);
        }
        app.members.push((p.pid, p.born, p.path.clone()));
        if app.shield.is_empty() {
            app.shield = Some(why(p)).filter(|why| !why.is_empty()).unwrap_or(guarded[&root(p, true)]);
        }
        if app.note.is_empty() {
            app.note = note(&p.name);
        }
    }
    let mut apps: Vec<App> = apps.into_values().collect();
    for app in &mut apps {
        // (Added up in bytes: many small processes are no zero.)
        for sum in [&mut app.ram_mb, &mut app.vram_mb, &mut app.commit_mb] {
            *sum /= MB;
        }
    }
    apps.sort_by_key(|a| std::cmp::Reverse(a.ram_mb + a.vram_mb));
    apps
}

// ---- the memory ----

/// What the PC has, in MiB.
#[derive(Serialize, Clone, Copy, Debug, Default, PartialEq)]
pub struct Ram {
    pub total_mb: u64,
    pub free_mb: u64,
    /// What Windows still lets programs commit: RAM and page file together.
    pub commit_mb: u64,
}

/// The card the game will run on, in MiB. `None`: Windows gives no number, which is not a zero.
#[derive(Serialize, Clone, Debug, Default, PartialEq)]
pub struct Vram {
    pub name: String,
    /// It has no memory of its own to speak of, it borrows the PC's.
    pub integrated: bool,
    pub total_mb: u64,
    pub used_mb: Option<u64>,
    pub shared_total_mb: u64,
    pub shared_mb: Option<u64>,
    /// Windows says how much of it each program holds. Without that nothing is said to be given back, not even a zero.
    pub by_program: bool,
}

/// The most of a card's memory that is asked to be free: from 10 GB on the engine no longer counts a card as tight (its
/// VRAM guard and its caches, `suspect-settings-core`), so a card of 24 GB with half of it taken has no problem.
const VRAM_ENOUGH_MB: u64 = 10 * 1024;

/// How much of a card should be free for the game. Windows lets one program use some seven eighths of a card with
/// nothing else on it (7,250 MB of a card of 8 GB, 9,285 of one of 10: the budgets `pipeline.rs` is tested with). With
/// less than that free, other programs have begun to take what the game would have had. On 6 and 8 GB it is almost
/// always so with a browser open; that is what those cards are like, and what is short is said by its name.
fn vram_wanted_mb(total: u64) -> u64 {
    (total * 7 / 8).min(VRAM_ENOUGH_MB)
}

/// What is short for the game: "ram", "commit" (Windows would have to make its page file larger while it plays) or
/// "vram". The first two are the limits the launcher already warns by before PLAY (`checks.rs`).
/// (With 16 GB of RAM and a page file at its smallest the second would always be so, and Windows makes that file larger
/// by itself: `grows` is whether it can, for what is missing.)
fn short_of(ram: Option<Ram>, card: Option<&Vram>, grows: impl FnOnce(u64) -> bool) -> Vec<&'static str> {
    let mut out = Vec::new();
    if let Some(ram) = ram {
        if ram.free_mb < LOW_FREE_RAM_MB {
            out.push("ram");
        }
        if ram.commit_mb < GAME_COMMIT_MB && !grows(GAME_COMMIT_MB - ram.commit_mb) {
            out.push("commit");
        }
    }
    if let Some(card) = card.filter(|c| !c.integrated && c.total_mb > 0) {
        if card.used_mb.is_some_and(|used| card.total_mb.saturating_sub(used) < vram_wanted_mb(card.total_mb)) {
            out.push("vram");
        }
    }
    out
}

fn ram_now() -> Option<Ram> {
    crate::gpu::memory_now().map(|(total_mb, free_mb, commit_mb)| Ram { total_mb, free_mb, commit_mb })
}

// ---- the page ----

#[derive(Serialize, Clone, Debug)]
pub struct View {
    #[serde(flatten)]
    pub set: Settings,
    /// "native" or "classic": the engine PLAY starts.
    pub engine: &'static str,
    pub ram: Option<Ram>,
    pub card: Option<Vram>,
    pub short: Vec<&'static str>,
    pub list: Vec<App>,
    /// The launcher runs as administrator: what it opened would too, so it opens nothing again.
    pub elevated: bool,
}

/// Which card, how full, and the programs. Read once each time it is asked, and nothing stays running behind it.
pub fn look(home: &Home, cfg: &Config, pc: &Pc) -> View {
    let set = load(home);
    let engine = native::active(home, cfg, pc);
    let card = pc.card_for(engine == native::NATIVE);
    let mut used = card.map(|c| pc::card_use(c.luid)).unwrap_or_default();
    if card.is_some_and(|c| c.integrated) {
        // Its memory is the PC's: said by program it would be counted twice.
        used.each.clear();
    }
    let vram = card.map(|c| vram_of(c, &used));
    let ram = ram_now();
    let windows = pc::main_windows();
    let mut list = group(&pc::programs(&used, &windows), &around_of(home, cfg));
    list.retain(|a| a.ram_mb >= WORTH_RAM_MB || a.vram_mb >= WORTH_VRAM_MB || set.apps.contains_key(&a.key));
    for app in &mut list {
        app.chosen = set.apps.contains_key(&app.key);
        app.cannot = reach(app, &windows);
    }
    // One that is not open now stays in the list: the player can take back what they allowed.
    for (key, name) in set.apps.iter().filter(|(key, _)| !list.iter().any(|a| a.key == **key)).collect::<Vec<_>>() {
        list.push(App { key: key.clone(), name: name.clone(), chosen: true, cannot: "away", ..App::default() });
    }
    View { engine, short: short_of(ram, vram.as_ref(), crate::tools::pagefile::grows_by), ram, card: vram, list, elevated: pc::elevated(), set }
}

fn vram_of(card: &Card, used: &pc::CardUse) -> Vram {
    Vram {
        name: card.name.clone(),
        integrated: card.integrated,
        total_mb: card.vram_mb,
        used_mb: used.dedicated.map(|b| b / MB),
        shared_total_mb: card.shared_mb,
        shared_mb: used.shared.map(|b| b / MB),
        by_program: !used.each.is_empty(),
    }
}

fn around_of(home: &Home, cfg: &Config) -> Around {
    let dir = |d: &str| (d.len() > 3).then(|| d.trim_end_matches('\\').to_lowercase() + "\\");
    Around { me: std::process::id(), ours: [dir(&home.root.to_string_lossy()), dir(&cfg.game_dir)].into_iter().flatten().collect() }
}

/// Whether an application can be asked to close now: it has a window, and none of them waits for an answer.
fn reach(app: &App, windows: &[pc::Window]) -> &'static str {
    let mut own = windows.iter().filter(|w| app.members.iter().any(|(pid, ..)| *pid == w.pid)).peekable();
    if own.peek().is_none() {
        "tray"
    } else if own.any(|w| !w.enabled) {
        "asks"
    } else {
        ""
    }
}

// ---- giving the memory back ----

#[derive(Serialize, Clone, Debug, Default, PartialEq)]
pub struct Left {
    pub name: String,
    /// "asks" (it waits for the player's answer), "tray" (no window to ask by), "hidden" (its windows closed and it goes on),
    /// "open" (it was asked and stays), "changed" (not the one that was looked at) or a [`shield`].
    pub why: &'static str,
}

/// What came of it.
#[derive(Serialize, Clone, Debug, Default, PartialEq)]
pub struct Outcome {
    /// "done", "enough" (nothing is short, nothing was closed), "nothing" (none of the chosen helps, or is open),
    /// "skipped" (the player would not wait) or "late".
    pub what: &'static str,
    pub short: Vec<&'static str>,
    pub closed: Vec<String>,
    pub left: Vec<Left>,
    /// What is free now less what was before, as Windows gives it, between nothing and what the closed ones held: the
    /// rest is other programs' doing. `None`: not measured.
    pub ram_mb: Option<u64>,
    pub commit_mb: Option<u64>,
    pub vram_mb: Option<u64>,
    pub took_ms: u64,
}

/// See [`Outcome::ram_mb`].
fn gained(was_free: u64, now_free: u64, held: u64) -> u64 {
    now_free.saturating_sub(was_free).min(held)
}

/// What would be closed: the ones the player chose that are not protected and, for "smart", that hold some of what is
/// short.
fn picked<'a>(list: &'a [App], set: &Settings, short: Option<&[&str]>) -> Vec<&'a App> {
    let helps = |a: &App| match short {
        None => true,
        Some(short) => {
            short.contains(&"ram") && a.ram_mb >= WORTH_RAM_MB || short.contains(&"commit") && a.commit_mb >= WORTH_RAM_MB || short.contains(&"vram") && a.vram_mb >= WORTH_VRAM_MB
        }
    };
    list.iter().filter(|a| set.apps.contains_key(&a.key) && a.cannot != "away" && helps(a)).collect()
}

struct Job {
    home: Home,
    cfg: Config,
    pc: Pc,
    /// Only what is short, and nothing without a shortage: PLAY in the "smart" mode.
    smart: bool,
    /// Notes what it closes for after the game.
    again: bool,
}

/// A program on its way out: its windows are asked one after another, for the first that says no keeps the rest.
struct Asked<'a> {
    app: &'a App,
    held: Vec<pc::Held>,
    /// The window asked last, and since when it has none.
    last: Option<isize>,
    bare: Option<Instant>,
    /// "closed", or why not yet ([`Left::why`]).
    state: &'static str,
}

impl Asked<'_> {
    /// `go`: false once the player cancelled or would not wait: what became of it is looked at, and nothing more is asked.
    fn step(&mut self, windows: &[pc::Window], go: bool) {
        if self.held.iter().all(pc::Held::gone) {
            self.state = "closed";
            return;
        }
        let own: Vec<&pc::Window> = windows.iter().filter(|w| self.held.iter().any(|h| h.pid == w.pid)).collect();
        if own.is_empty() {
            let since = *self.bare.get_or_insert_with(Instant::now);
            self.state = if since.elapsed() > TO_LEAVE { "hidden" } else { "open" };
            return;
        }
        self.bare = None;
        if own.iter().any(|w| !w.enabled) {
            self.state = "asks";
            return;
        }
        self.state = "open";
        if go && !own.iter().any(|w| self.last.is_some_and(|last| w.is(last))) {
            self.last = Some(own[0].id());
            for held in &self.held {
                held.ask_to_close(own[0]);
            }
        }
    }

    /// Nothing more to wait for: it ended, or it is the player's turn.
    fn over(&self) -> bool {
        matches!(self.state, "closed" | "asks" | "hidden")
    }
}

/// `by`: when whoever waits for this goes on without it. It asks nothing more of a program a second before, so that what
/// has closed by then can still be said.
fn free(job: &Job, stop: &AtomicBool, by: Instant) -> Outcome {
    let began = Instant::now();
    let before = look(&job.home, &job.cfg, &job.pc);
    let mut out = Outcome { short: before.short.clone(), what: "nothing", ..Outcome::default() };
    if job.smart && before.short.is_empty() {
        out.what = "enough";
        return out;
    }
    // `look` has just asked again of each what it is: what the page showed may be seconds old.
    let windows = pc::main_windows();
    let mut asked: Vec<Asked> = Vec::new();
    for app in picked(&before.list, &before.set, job.smart.then_some(before.short.as_slice())) {
        let cannot = if app.shield.is_empty() { reach(app, &windows) } else { app.shield };
        // Its own file and no other, also if one that it opened has got a window since the list was made.
        let part = |pid: &u32, path: &str| {
            app.roots.contains(pid) || windows.iter().any(|w| w.pid == *pid) && app.members.iter().any(|(root, _, own)| app.roots.contains(root) && own.eq_ignore_ascii_case(path))
        };
        let held: Vec<pc::Held> = match cannot {
            "" => app.members.iter().filter(|(pid, _, path)| part(pid, path)).filter_map(|(pid, born, path)| pc::Held::hold(*pid, *born, path)).collect(),
            _ => Vec::new(),
        };
        if held.is_empty() {
            out.left.push(Left { name: app.name.clone(), why: if cannot.is_empty() { "changed" } else { cannot } });
        } else {
            asked.push(Asked { app, held, last: None, bare: None, state: "open" });
        }
    }
    let until = (Instant::now() + TO_CLOSE).min(by.checked_sub(Duration::from_secs(1)).unwrap_or(by));
    if asked.is_empty() || stop.load(SeqCst) || Instant::now() >= until {
        return out;
    }
    // Before the first of them closes: if this launcher ends in the middle, the next one knows.
    if job.again && !before.elevated {
        let _ = Note::now(asked.iter().map(|a| a.app.root.clone())).write(&job.home);
    }
    loop {
        let windows = pc::main_windows();
        let go = Instant::now() < until && !stop.load(SeqCst);
        asked.iter_mut().for_each(|a| a.step(&windows, go));
        if asked.iter().all(Asked::over) || !go {
            break;
        }
        std::thread::sleep(Duration::from_millis(60));
    }
    let (mut ram, mut commit, mut vram) = (0, 0, 0);
    for Asked { app, state, .. } in &asked {
        if *state == "closed" {
            out.closed.push(app.name.clone());
            (ram, commit, vram) = (ram + app.ram_mb, commit + app.commit_mb, vram + app.vram_mb);
        } else {
            out.left.push(Left { name: app.name.clone(), why: *state });
        }
    }
    out.what = "done";
    if !out.closed.is_empty() {
        if !stop.load(SeqCst) {
            std::thread::sleep(TO_SETTLE);
        }
        if let (Some(was), Some(now)) = (before.ram, ram_now()) {
            out.ram_mb = Some(gained(was.free_mb, now.free_mb, ram));
            out.commit_mb = Some(gained(was.commit_mb, now.commit_mb, commit));
        }
        let card = job.pc.card_for(before.engine == native::NATIVE);
        let used = card.and_then(|c| pc::card_use(c.luid).dedicated).map(|b| b / MB);
        if let (Some(was), Some(now)) = (before.card.as_ref().filter(|c| c.by_program).and_then(|c| c.used_mb), used) {
            // (Used and not free: the other way round.)
            out.vram_mb = Some(gained(now, was, vram));
        }
    }
    out.took_ms = began.elapsed().as_millis() as u64;
    out
}

/// The page's own button: every chosen program, short of memory or not.
pub fn free_now(home: &Home, cfg: &Config, pc: &Pc) -> Result<Outcome, String> {
    if load(home).mode == OFF {
        return Err("off".into());
    }
    let _busy = engine::Busy::take()?;
    if !engine::running_game().is_empty() {
        return Err("running".into());
    }
    let job = Job { home: home.clone(), cfg: cfg.clone(), pc: pc.clone(), smart: false, again: false };
    Ok(free(&job, &AtomicBool::new(false), Instant::now() + 2 * TO_PLAY))
}

// ---- PLAY ----

static NOW: AtomicBool = AtomicBool::new(false);
static ON: AtomicBool = AtomicBool::new(false);

/// The player does not want to wait for it.
pub fn play_now() {
    NOW.store(true, SeqCst);
}

/// Whether a game that PLAY started with Boost on is being played: the launcher's own page rests meanwhile (`startup.rs`).
pub fn on() -> bool {
    ON.load(SeqCst)
}

/// Undoes what [`around`] did, however the start ended.
struct After<'a> {
    home: &'a Home,
    /// The player cancelled while programs were closing: those still on their way out are waited for a moment.
    cancelled: bool,
}
impl Drop for After<'_> {
    fn drop(&mut self) {
        ON.store(false, SeqCst);
        // Only what this start closed: a note of another launcher, whose game is open, is that one's to use.
        if !Note::read(self.home).is_some_and(|n| n.pid == std::process::id() && n.born == pc::own_birth()) {
            return;
        }
        // Beside this: a program that is slow to open does not hold the launcher's page up.
        let (home, patience, (done, wait)) = (self.home.clone(), if self.cancelled { TO_LEAVE } else { Duration::ZERO }, mpsc::channel());
        std::thread::spawn(move || {
            give_back(&home, patience);
            let _ = done.send(());
        });
        let _ = wait.recv_timeout(Duration::from_secs(5));
    }
}

/// A start of the player's own, with Boost around it where they turned it on: memory first, the game, and what was
/// closed open again. Nothing that happens to it stops the game: `run` always follows, and says itself what stops it,
/// unless the player cancels. `ready`: whether the start can go ahead; no program is closed for a game that will not open.
pub fn around<T>(home: &Home, cfg: &Config, pc: &Pc, ready: impl FnOnce() -> bool, say: &dyn Fn(Progress), tell: &dyn Fn(&Outcome), run: impl FnOnce() -> Result<T, String>) -> Result<T, String> {
    let set = load(home);
    if set.mode == OFF {
        return run();
    }
    let mut after = After { home, cancelled: false };
    if set.before_play && !set.apps.is_empty() {
        // Held from here on, so that nothing else starts meanwhile, and let go for the start, which takes it itself.
        if let Ok(_busy) = engine::Busy::take() {
            if engine::running_game().is_empty() && ready() {
                let job = Job { home: home.clone(), cfg: cfg.clone(), pc: pc.clone(), smart: set.mode == SMART, again: set.reopen };
                match before_play(job, say) {
                    Some(out) => tell(&out),
                    None => {
                        after.cancelled = true;
                        return Err("cancelled".into());
                    }
                }
            }
        }
    }
    ON.store(true, SeqCst);
    run()
}

/// `None`: the player cancelled the start.
fn before_play(job: Job, say: &dyn Fn(Progress)) -> Option<Outcome> {
    NOW.store(false, SeqCst);
    say(Progress { state: "preparing", stage: "boost", ..Progress::default() });
    // (A cancel from before, while it was looked at whether the game can start, counts too: `play` in `lib.rs` clears the
    // one of an earlier start.)
    if engine::cancelled() {
        return None;
    }
    let stop = Arc::new(AtomicBool::new(false));
    let (done, wait) = mpsc::channel();
    let theirs = stop.clone();
    let mut until = Instant::now() + TO_PLAY;
    let by = until;
    std::thread::spawn(move || {
        // What Native goes on making behind its last game is ours, and holds memory: the start would stop it in any case.
        native::stop_later(&job.home);
        done.send(free(&job, &theirs, by))
    });
    let (mut skipped, mut cancelled) = (false, false);
    let mut out = loop {
        match wait.recv_timeout(Duration::from_millis(50)) {
            Ok(out) => break out,
            // (A fault of its own ended it: there is nothing to say of the memory, and the game starts.)
            Err(mpsc::RecvTimeoutError::Disconnected) => break Outcome { what: "late", ..Outcome::default() },
            Err(mpsc::RecvTimeoutError::Timeout) => {}
        }
        if Instant::now() > until {
            stop.store(true, SeqCst);
            break Outcome { what: "late", ..Outcome::default() };
        }
        cancelled |= engine::cancelled();
        skipped |= NOW.swap(false, SeqCst);
        if (skipped || cancelled) && !stop.swap(true, SeqCst) {
            // What has closed by now is still counted, if it is quick.
            until = until.min(Instant::now() + Duration::from_secs(1));
        }
    };
    if cancelled || engine::cancelled() {
        return None;
    }
    if skipped && out.what != "late" {
        out.what = "skipped";
    }
    Some(out)
}

// ---- opening again ----

/// A program to open again: its file, or the Store's name of the app. Never the arguments it had.
#[derive(Serialize, Deserialize, Clone, Debug, Default, PartialEq)]
struct Again {
    path: String,
    aumid: String,
    /// The one that was asked to close: only what ended is opened again.
    pid: u32,
    born: u64,
}

impl Again {
    fn same(&self, other: &Again) -> bool {
        if self.aumid.is_empty() { other.aumid.is_empty() && self.path.eq_ignore_ascii_case(&other.path) } else { self.aumid == other.aumid }
    }
}

/// What PLAY closed, on disk until it is open again: it is done once, also when this launcher ends before the game.
#[derive(Serialize, Deserialize, Debug, Default)]
struct Note {
    /// The sign-in to Windows and the second the PC was turned on (`pc::sitting`): in another nobody expects them.
    sitting: String,
    boot: u64,
    /// The launcher that waits for the game.
    pid: u32,
    born: u64,
    apps: Vec<Again>,
}

impl Note {
    fn file(home: &Home) -> PathBuf {
        home.launcher().join("boost-reopen.json")
    }

    fn now(apps: impl Iterator<Item = Again>) -> Note {
        let (sitting, boot) = pc::sitting();
        Note { sitting, boot, pid: std::process::id(), born: pc::own_birth(), apps: apps.collect() }
    }

    fn write(&self, home: &Home) -> Result<(), String> {
        if self.apps.is_empty() {
            return Ok(());
        }
        // One of a launcher that ended before its game, not used yet: what it closed is owed as well.
        let mut apps = self.apps.clone();
        for old in Note::read(home).filter(|n| n.of_this_sitting() && !pc::alive(n.pid, n.born)).map(|n| n.apps).unwrap_or_default() {
            if !apps.iter().any(|a| a.same(&old)) {
                apps.push(old);
            }
        }
        let whole = Note { sitting: self.sitting.clone(), apps, ..*self };
        home::write_atomic(&Note::file(home), &serde_json::to_vec(&whole).map_err(|e| e.to_string())?)
    }

    fn read(home: &Home) -> Option<Note> {
        serde_json::from_slice(&std::fs::read(Note::file(home)).ok()?).ok()
    }

    /// (The clock may have been set meanwhile: some minutes either way.)
    fn of_this_sitting(&self) -> bool {
        let (sitting, boot) = pc::sitting();
        self.sitting == sitting && self.boot.abs_diff(boot) < 180
    }
}

/// Opens what the note names, has ended and is not open. Whoever deletes the note is the one that does, so nothing opens
/// twice. `patience`: how long the ones still closing are waited for.
fn give_back(home: &Home, patience: Duration) -> usize {
    let Some(note) = Note::read(home) else { return 0 };
    if std::fs::remove_file(Note::file(home)).is_err() || !note.of_this_sitting() || pc::elevated() {
        return 0;
    }
    let until = Instant::now() + patience;
    while Instant::now() < until && note.apps.iter().any(|a| pc::alive(a.pid, a.born)) {
        std::thread::sleep(Duration::from_millis(100));
    }
    let open = pc::programs(&pc::CardUse::default(), &[]);
    let there = |a: &Again| open.iter().any(|p| if a.aumid.is_empty() { p.path.eq_ignore_ascii_case(&a.path) } else { p.aumid == a.aumid });
    note.apps.iter().filter(|a| !pc::alive(a.pid, a.born) && !there(a) && (!a.aumid.is_empty() || std::path::Path::new(&a.path).is_file())).filter(|a| pc::open_again(&a.path, &a.aumid)).count()
}

/// At the launcher's own start: what one that ended before its game left closed, once that game is over.
pub fn recover(home: &Home) {
    let home = home.clone();
    if !Note::file(&home).is_file() {
        return;
    }
    std::thread::spawn(move || {
        while let Some(note) = Note::read(&home) {
            // A game started from this launcher meanwhile has a note of its own, and its own end.
            if note.pid == std::process::id() {
                return;
            }
            if note.of_this_sitting() && (pc::alive(note.pid, note.born) || engine::busy() || !engine::running_game().is_empty()) {
                std::thread::sleep(Duration::from_secs(10));
                continue;
            }
            give_back(&home, Duration::ZERO);
            return;
        }
        // (One that cannot be read is of no use to anybody.)
        let _ = std::fs::remove_file(Note::file(&home));
    });
}

#[cfg(test)]
mod tests;
