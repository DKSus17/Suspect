// SPDX-License-Identifier: GPL-3.0-or-later
//! Suspect Native through Proton: its program, which engine PLAY starts, and one whole start of it. The folders, the
//! note and the choice are those of the Windows launcher's `native.rs`.
//!
//! Native is one file, `native\suspect-native.exe`. Its start makes the game's own program from the player's copy
//! (`native\native\suspect-native.exe`), compiles pipelines for the card, starts the game and ends some seconds into it.
//! What was left is compiled behind the closed game, by that same program of the game. Under Wine no process has the
//! parent it has on Windows, so a start is followed by what Native writes: the lines of its standard output, and the
//! game's own log, which is there from the moment the game is.
#![cfg_attr(not(target_os = "linux"), allow(dead_code))]

use crate::engine::{self, Extra, Progress, Start};
use crate::gpu::{self, Pc};
use crate::home::{self, Config, Home, GAME_EXE};
#[cfg(target_os = "linux")]
use crate::linux::{native_pids as running, native_starts as starting};
use crate::platform;
use crate::update::Release;
use serde::{Deserialize, Serialize};
use std::collections::BTreeMap;
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicBool, Ordering};
use std::time::{Duration, Instant};

pub const NATIVE: &str = "native";
pub const CLASSIC: &str = "classic";
const PROGRAM: &str = "suspect-native.exe";
const NOTE: &str = "suspect-native.json";
/// The first release of Native whose program has this name.
const FIRST: &str = "v3.0.1";
/// How long after the game is gone it may still start itself again.
const AGAIN: Duration = Duration::from_secs(3);

fn dir(home: &Home) -> PathBuf {
    home.root.join(NATIVE)
}

fn starter(home: &Home) -> PathBuf {
    dir(home).join(PROGRAM)
}

/// What Native makes on this PC, and where it reads the signs of a launcher: empty files it deletes as it takes them.
fn made(home: &Home) -> PathBuf {
    dir(home).join(NATIVE)
}

/// Native's saved games, of the same form as Classic's and apart from them, and their copies.
pub fn saves(home: &Home) -> crate::saves::Places {
    crate::saves::Places { saves: dir(home).join("home").join("data").join(engine::TITLE).join("saves"), library: home.launcher().join("saves-native") }
}

// ---- its program ----

/// What the launcher wrote beside Native's program when it put it there.
#[derive(Serialize, Deserialize, Clone, Debug, Default, PartialEq)]
#[serde(default)]
pub struct Note {
    pub version: String,
    pub exe_sha256: String,
    pub installed: u64,
}

pub fn installed(home: &Home) -> Option<Note> {
    let note = || std::fs::read(dir(home).join(NOTE)).ok().and_then(|b| serde_json::from_slice(&b).ok()).unwrap_or_default();
    starter(home).is_file().then(note)
}

pub fn too_old(tag: &str) -> bool {
    engine::version_key(tag) < engine::version_key(FIRST)
}

/// The release to fetch over `have`: the signed list's (`listed`), or the launcher's own (`own`) while the list still
/// names an earlier one. Never one earlier than the install, and none when that very program is there.
pub fn offer(listed: Option<Release>, own: Option<Release>, have: Option<&Note>) -> Option<Release> {
    let no_later = |a: &str, b: &str| engine::version_key(a) <= engine::version_key(b);
    let r = listed.filter(|r| !too_old(&r.tag) && own.as_ref().is_none_or(|o| no_later(&o.tag, &r.tag))).or(own)?;
    have.is_none_or(|n| no_later(&n.version, &r.tag) && !n.exe_sha256.eq_ignore_ascii_case(&r.sha256)).then_some(r)
}

/// Puts a downloaded program in Native's place, whole or not at all, and notes which it is. What Native made, the
/// saved games and the settings stay.
pub fn install(home: &Home, from: &Path, r: &Release) -> Result<Note, String> {
    stop_later(home);
    let bytes = std::fs::read(from).map_err(|e| e.to_string())?;
    if !bytes.starts_with(b"MZ") {
        return Err("not_engine".into());
    }
    home::write_atomic(&starter(home), &bytes)?;
    let note = Note { version: r.tag.clone(), exe_sha256: r.sha256.to_ascii_lowercase(), installed: home::now() };
    home::write_atomic(&dir(home).join(NOTE), serde_json::to_string(&note).map_err(|e| e.to_string())?.as_bytes())?;
    Ok(note)
}

// ---- which engine ----

/// What the window shows of Native.
#[derive(Serialize, Clone, Debug, Default, PartialEq)]
pub struct State {
    /// The engine PLAY starts: [`NATIVE`] or [`CLASSIC`].
    pub active: &'static str,
    pub installed: bool,
    pub version: String,
    /// `gpu::native_verdict` of the card it is given.
    pub verdict: &'static str,
    /// The release to install, or the newer one.
    pub offered: Option<Release>,
    /// Its next start makes the game's programs first, which takes long.
    pub first_start: bool,
}

pub fn state(home: &Home, cfg: &Config, pc: &Pc, listed: Option<Release>) -> State {
    let note = installed(home);
    State {
        active: active(home, cfg, pc),
        installed: note.is_some(),
        verdict: gpu::native_verdict(pc.native_card.as_ref()),
        offered: offer(listed, crate::update::own_native(), note.as_ref()),
        first_start: first_start(home),
        version: note.map(|n| n.version).unwrap_or_default(),
    }
}

/// The engine a start takes.
pub fn active(home: &Home, cfg: &Config, pc: &Pc) -> &'static str {
    let native = (starter(home).is_file(), gpu::native_verdict(pc.native_card.as_ref()) == "ok");
    pick(&cfg.engine, native, (engine::chosen(home, cfg).is_some(), pc.features.verdict == "ok"))
}

/// `native` and `classic`: whether each is installed, and runs on this PC's card. Classic, the one tried here for longer,
/// unless the player chose Native; and Native wherever Classic cannot be: its card is NVIDIA's alone.
fn pick(chosen: &str, native: (bool, bool), classic: (bool, bool)) -> &'static str {
    if chosen == NATIVE && native.0 || native.1 && !classic.1 || native.0 && !classic.0 { NATIVE } else { CLASSIC }
}

// ---- a start ----

/// Whether a start would first make the game's programs from the player's files.
pub fn first_start(home: &Home) -> bool {
    !made(home).join("render.pack").is_file()
}

/// On Windows this edition does not start Native.
#[cfg(windows)]
fn running(_: &str) -> Vec<u32> {
    Vec::new()
}

#[cfg(windows)]
fn starting() -> bool {
    false
}

/// Whether Native's game is open or on its way, whichever launcher started it. The same program also compiles pipelines,
/// behind a closed game or before one: the log written last is then the one of the pipelines.
pub fn game_open() -> bool {
    let compiles = |home: Home| {
        let logs = std::fs::read_dir(dir(&home).join("home").join("logs")).into_iter().flatten().flatten();
        let newest = logs.filter_map(|e| Some((e.metadata().ok()?.modified().ok()?, e.file_name()))).max();
        newest.is_some_and(|(_, name)| name.to_string_lossy().ends_with("-pipelines.log"))
    };
    starting() || !running(platform::NATIVE_GAME).is_empty() && !Home::find().is_ok_and(compiles)
}

/// Has what Native still compiles behind a closed game stop, before another start on the same card and in the same
/// prefix. What is made is kept, and Native's next start goes on from there.
pub fn stop_later(home: &Home) {
    let left = || !running(platform::NATIVE_ANY).is_empty();
    let stop = made(home).join("preparing.stop");
    if !left() || game_open() || std::fs::write(&stop, b"").is_err() {
        return;
    }
    let began = Instant::now();
    while left() && began.elapsed() < Duration::from_secs(20) {
        std::thread::sleep(Duration::from_millis(250));
    }
    let _ = std::fs::remove_file(stop);
}

/// The start of Native with the player's choices, in the paths Wine knows.
fn plan(home: &Home, cfg: &Config, extra: &Extra) -> Result<Start, String> {
    let note = installed(home).ok_or("no_engine")?;
    if !cfg.game_ok() {
        return Err("no_game".into());
    }
    let game = Path::new(&cfg.game_dir);
    let cache = dir(home).join("cache");
    let console = engine::picture_of(&cfg.picture).map_or("", |p| p.0);
    let mut args = vec!["run".to_string(), home::engine_path(&game.join(GAME_EXE))];
    let mut settings: BTreeMap<String, String> = [("engine".to_string(), NATIVE.to_string())].into();
    if !console.is_empty() {
        args.extend(["--console".to_string(), console.to_string()]);
        settings.insert("console".into(), console.into());
    }
    let mut env: BTreeMap<String, String> = [
        ("SUSPECT_NATIVE_HOME", home::engine_path(&dir(home).join("home"))),
        ("SUSPECT_NATIVE_GAME_DIR", home::engine_path(game)),
        ("SUSPECT_NATIVE_CACHE_DIR", home::engine_path(&cache)),
        // The launcher says when there is a newer one, and shows the work before the game itself.
        ("SUSPECT_NATIVE_UPDATE_CHECK", "0".into()),
        ("SUSPECT_NATIVE_PRELOAD_WINDOW", "0".into()),
    ]
    .map(|(k, v)| (k.to_string(), v))
    .into();
    if !cfg.lang.is_empty() {
        env.insert("SUSPECT_NATIVE_LANGUAGE".into(), cfg.lang.clone());
    }
    if extra.safe {
        env.insert("SUSPECT_NATIVE_NO_MODS".into(), "1".into());
        settings.insert("safe".into(), "1".into());
    }
    for (k, v) in &extra.set {
        env.insert(k.clone(), v.clone());
        settings.insert(k.clone(), v.clone());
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
        native: true,
        ..Start::default()
    })
}

/// How far the work before the game is, in a line Native prints for a launcher:
/// `step <step> <steps> <label> <done> <total>[ <made> <of>]`. `done` of `total` is by what the work costs.
fn step_of(line: &str) -> Option<Progress> {
    let words: Vec<&str> = line.trim().strip_prefix("step ")?.split(' ').collect();
    let number = |at: usize| words.get(at)?.parse::<u64>().ok();
    let stage = match *words.get(2)? {
        "native.step.programs" => "native_programs",
        "preload.step.build" => "native_pipelines",
        _ => return None,
    };
    let (cost, all) = (number(3)?, number(4)?);
    let (done, total) = number(5).zip(number(6)).filter(|(made, of)| made <= of).unwrap_or((0, 0));
    let percent = (all > 0).then(|| cost.min(all) as f64 * 100.0 / all as f64);
    Some(Progress { state: "preparing", stage, done, total, percent, ..Progress::default() })
}

/// The game's own log, beside the one Native's start says is its own (`log            <file>`): `<name>-native.log`.
fn game_log_of(line: &str) -> Option<PathBuf> {
    let at = platform::unix_path(line.strip_prefix("log ")?.trim())?;
    let stem = at.file_stem()?.to_str()?.to_string();
    at.extension().is_some_and(|e| e == "log").then(|| at.with_file_name(format!("{stem}-native.log")))
}

/// The log of a game that started itself again, for the `n`th time.
fn again_log(game: &Path, n: u32) -> PathBuf {
    game.with_file_name(format!("{}-again{n}.log", game.file_stem().unwrap_or_default().to_string_lossy()))
}

/// Why a start did not come to the game: the reason Native gives (`failed: <why>`), else the last words of it or of Proton.
fn why(log: &Path) -> String {
    let read = |end: &str| std::fs::read(engine::with_end(log, end)).map(|b| String::from_utf8_lossy(&b).into_owned()).unwrap_or_default();
    let said = read(".stdout.log");
    let last = |text: &str| {
        let mut lines: Vec<&str> = text.lines().rev().map(str::trim).filter(|l| !l.is_empty()).take(4).collect();
        lines.reverse();
        lines.join(" ")
    };
    let why = failed(&said).or_else(|| Some(last(&said)).filter(|l| !l.is_empty())).unwrap_or_else(|| last(&read(".proton.log")));
    why.chars().take(600).collect()
}

fn failed(said: &str) -> Option<String> {
    said.lines().rev().find_map(|l| l.trim().strip_prefix("failed: ")).map(str::to_string)
}

/// The code the game ended with, which nobody outside of Wine is told, by the last words of its log (`end`) and by what it
/// wrote into `crashes.log` as it ended (`report`): the exception it met, the one it ends with once the card is lost, or
/// Rust's `abort` for one that gave up, which may be in that file alone.
fn code_of(end: &str, report: &str) -> u32 {
    const REMOVED: u32 = 0x887A_0005;
    const ABORTED: u32 = 0xC000_0409;
    let exception = |text: &str| {
        text.lines().rev().find_map(|l| {
            let digits: String = l.split_once("unhandled exception 0x")?.1.chars().take_while(char::is_ascii_hexdigit).collect();
            u32::from_str_radix(&digits, 16).ok()
        })
    };
    if let Some(code) = exception(report).or_else(|| exception(end)) {
        code
    } else if end.contains("host GPU device removed") || report.contains("host GPU failure") {
        REMOVED
    } else if !report.is_empty() || end.contains("the game ends here: ") {
        ABORTED
    } else {
        0
    }
}

/// What the game wrote into its `crashes.log` from second `since` on: entries that begin with `unix time <seconds>, process <id>`.
fn reported(crashes: &str, since: u64) -> &str {
    const ENTRY: &str = "unix time ";
    let late = |at: usize| {
        let time = crashes[at + ENTRY.len()..].split(',').next().and_then(|t| t.parse::<u64>().ok());
        (at == 0 || crashes[..at].ends_with('\n')) && time.is_some_and(|t| t >= since)
    };
    crashes.match_indices(ENTRY).map(|(at, _)| at).find(|&at| late(at)).map_or("", |at| &crashes[at..])
}

/// "Play now", asked by the window while Native compiles pipelines before the game.
static PLAY_NOW: AtomicBool = AtomicBool::new(false);

/// Has the start that is going on leave the rest of its pipelines for after the game.
pub fn play_now() {
    PLAY_NOW.store(true, Ordering::SeqCst);
}

/// One whole start of Native: the work before the game, the game until it is closed, and the session noted. Blocking.
/// Cancel ends that work (what was made is kept, and the next start goes on there), never the game.
#[cfg(target_os = "linux")]
pub fn run(home: &Home, cfg: &Config, pc: &Pc, extra: &Extra, say: &dyn Fn(Progress)) -> Result<crate::sessions::Session, String> {
    match gpu::native_verdict(pc.native_card.as_ref()) {
        "ok" => {}
        lacks => return Err(lacks.into()),
    }
    let mut start = plan(home, cfg, extra)?;
    // One start at a time, whichever launcher makes it: until Proton runs Native's program no other launcher sees this one.
    let one = std::fs::File::create(home.launcher().join("native.lock")).ok();
    if one.as_ref().is_some_and(|f| matches!(f.try_lock(), Err(std::fs::TryLockError::WouldBlock))) {
        return Err("running".into());
    }
    stop_later(home);
    crate::linux::ready(home, cfg, pc, &mut start, say)?;
    let ended = play(home, &start, say)?;
    crate::sessions::record(home, &start, &ended, pc, &extra.label)
}

#[cfg(windows)]
pub fn run(_: &Home, _: &Config, _: &Pc, _: &Extra, _: &dyn Fn(Progress)) -> Result<crate::sessions::Session, String> {
    Err("native_linux_only".into())
}

#[cfg(target_os = "linux")]
fn play(home: &Home, start: &Start, say: &dyn Fn(Progress)) -> Result<engine::Ended, String> {
    let _busy = engine::Busy::take()?;
    if engine::running_game() == "suspect" {
        return Err("running".into());
    }
    crate::sessions::prune_logs(home);
    let _saves = crate::saves::hold(home)?;
    crate::saves::backup_before_version(&saves(home), &start.tag, home::now())?;
    std::fs::create_dir_all(home.logs()).map_err(|e| e.to_string())?;
    // (What was asked of something before this start is not for it.)
    let _ = engine::cancelled();
    PLAY_NOW.store(false, Ordering::SeqCst);
    let log = home.logs().join(engine::log_name("runtime.log"));
    home::write_atomic(&engine::with_end(&log, ".launch.json"), engine::launch_note(start).to_string().as_bytes())?;
    say(Progress { state: "preparing", stage: "proton", ..Progress::default() });
    let mut child = engine::spawn(start, &start.args, &log, &[])?;

    let out = engine::with_end(&log, ".stdout.log");
    let (mut read, mut game_log, mut origin) = (0u64, None::<PathBuf>, None::<(&str, f64, Instant)>);
    let game_log = loop {
        std::thread::sleep(Duration::from_millis(300));
        for line in engine::new_lines(&out, &mut read) {
            game_log = game_log.or_else(|| game_log_of(&line));
            if line.trim() == "steps done" {
                // The work is over and the game on its way: nothing is left to play before.
                origin = None;
                say(Progress { state: "preparing", ..Progress::default() });
            }
            let Some(mut now) = step_of(&line) else { continue };
            let at = now.percent.unwrap_or(0.0);
            let (stage, first, since) = *origin.get_or_insert((now.stage, at, Instant::now()));
            let spent = since.elapsed().as_secs_f64();
            if stage != now.stage {
                // Work of another kind: its time is measured from here.
                origin = Some((now.stage, at, Instant::now()));
            } else if at > first && spent > 5.0 {
                now.eta_s = Some((spent / (at - first) * (100.0 - at)) as u64);
            }
            say(now);
        }
        if let Some(log) = game_log.take_if(|log| log.is_file()) {
            break log;
        }
        let compiles = origin.is_some_and(|(stage, _, _)| stage == "native_pipelines");
        if PLAY_NOW.swap(false, Ordering::SeqCst) && compiles {
            let _ = std::fs::write(made(home).join("preload.play"), b"");
            // Asked once: the button goes with the step.
            origin = None;
            say(Progress { state: "preparing", ..Progress::default() });
        }
        if engine::cancelled() {
            // Its own way out first, which it takes within moments while a step works; then the end of all it started.
            let quit = made(home).join("preload.quit");
            let until = Instant::now() + Duration::from_secs(3);
            let asked = origin.is_some() && std::fs::write(&quit, b"").is_ok();
            while asked && Instant::now() < until && child.try_wait().is_ok_and(|ended| ended.is_none()) {
                std::thread::sleep(Duration::from_millis(100));
            }
            crate::linux::stop_prepare(&mut child);
            let _ = std::fs::remove_file(quit);
            return Err("cancelled".into());
        }
        if let Some(status) = child.try_wait().map_err(|e| e.to_string())? {
            // Ended well without a game: the player said no to a question of Native's.
            return Err(if status.success() { "cancelled".into() } else { format!("native_failed:{}", why(&log)) });
        }
    };

    say(Progress { state: "running", ..Progress::default() });
    let (started, began) = (home::now(), Instant::now());
    let mut game = running(platform::NATIVE_GAME);
    // (Were it not found by its name, what we started says when all is over.)
    let known = !game.is_empty();
    let (mut again, mut gone) = (2, None::<Instant>);
    loop {
        std::thread::sleep(Duration::from_millis(500));
        let now = running(platform::NATIVE_GAME);
        game.retain(|id| now.contains(id));
        if !game.is_empty() {
            gone = None;
        } else if again_log(&game_log, again).is_file() {
            // It started itself again, as its own menu does. What compiles behind a closed game has no such log.
            again += 1;
            (game, gone) = (now, None);
        } else if known {
            // What we started says why a game ended in its first seconds, and then goes: it is waited for, but not for ever.
            let waited = gone.get_or_insert_with(Instant::now).elapsed();
            if waited > AGAIN && (!starting() || waited > Duration::from_secs(20)) {
                break;
            }
        } else if child.try_wait().map_err(|e| e.to_string())?.is_some() {
            break;
        }
    }
    // (An end by a crash takes the game up to twenty seconds. What it wrote there earlier is something it got over.)
    let waited = gone.map_or(0, |at| at.elapsed().as_secs());
    let since = started.max(home::now().saturating_sub(waited + 30));
    // What we started may stay for the pipelines Native goes on with: nobody waits for that but this.
    std::thread::spawn(move || child.wait());
    take_logs(&log, &game_log);
    // (Native watches the first seconds of the game, and says so when it ends in them.)
    let said = std::fs::read(&out).unwrap_or_default();
    if let Some(why) = failed(&String::from_utf8_lossy(&said)).filter(|_| began.elapsed() < Duration::from_secs(30)) {
        return Err(format!("native_failed:{why}"));
    }
    let crashes = crate::report::end_of(&saves(home).saves.with_file_name("crashes.log")).unwrap_or_default();
    let code = code_of(&crate::report::end_of(&log).unwrap_or_default(), reported(&crashes, since));
    let note = serde_json::json!({ "ExitCode": code as i32, "ExitCodeHex": format!("0x{code:08X}"), "Ended": home::now() });
    let _ = home::write_atomic(&engine::with_end(&log, ".exit.json"), note.to_string().as_bytes());
    Ok(engine::Ended { log, code, frames: None, dred: false, started })
}

/// The game's own logs go into the start's, where the sessions and the reports read them.
fn take_logs(log: &Path, game: &Path) {
    let Ok(mut to) = std::fs::OpenOptions::new().append(true).open(log) else { return };
    for from in std::iter::once(game.to_path_buf()).chain((2..=9).map(|n| again_log(game, n))) {
        if let Ok(mut from) = std::fs::File::open(from) {
            let _ = std::io::copy(&mut from, &mut to);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::home::scratch::Scratch;

    #[test]
    fn should_play_classic_unless_native_is_chosen_or_classic_cannot_be() {
        // Each is (installed, runs on the card).
        for (chosen, native, classic, want) in [
            ("", (false, true), (false, true), CLASSIC),
            ("", (true, true), (true, true), CLASSIC),
            ("", (true, true), (false, true), NATIVE),
            (NATIVE, (true, true), (true, true), NATIVE),
            (NATIVE, (false, true), (true, true), CLASSIC),
            (CLASSIC, (true, true), (true, true), CLASSIC),
            // A Radeon or an Intel card: also with nothing installed yet, or with a Classic that came with the disk.
            ("", (false, true), (false, false), NATIVE),
            (CLASSIC, (false, true), (true, false), NATIVE),
            // A card for neither.
            ("", (false, false), (true, false), CLASSIC),
        ] {
            assert_eq!(pick(chosen, native, classic), want, "{chosen:?} {native:?} {classic:?}");
        }
    }

    #[test]
    fn should_offer_the_newer_release_and_never_an_earlier_one() {
        let of = |v: &str| (!v.is_empty()).then(|| Release { version: v.into(), tag: format!("v{v}"), sha256: v.into(), ..Release::default() });
        for (listed, own, have, gets) in [
            ("", "3.2.2", "", "3.2.2"),
            ("3.2.1", "3.2.2", "3.2.1", "3.2.2"),
            ("3.3.0", "3.2.2", "3.2.2", "3.3.0"),
            ("3.2.2", "3.2.2", "3.2.2", ""),
            ("3.2.2", "3.2.2", "3.3.0", ""),
            ("3.0.0", "", "", ""),
        ] {
            let have = of(have).map(|r| Note { version: r.tag, exe_sha256: r.sha256, installed: 0 });
            assert_eq!(offer(of(listed), of(own), have.as_ref()), of(gets), "{listed} {own} {have:?}");
        }
    }

    #[test]
    fn should_install_the_program_whole_and_keep_what_the_player_has() {
        let s = Scratch::new("native-install");
        let (home, r) = (&s.0, Release { version: "3.2.2".into(), tag: "v3.2.2".into(), sha256: "AB".repeat(32), ..Release::default() });
        let from = home.root.join("a.bin");
        std::fs::write(&from, "not a program").unwrap();
        assert_eq!((install(home, &from, &r), installed(home)), (Err("not_engine".into()), None));
        std::fs::write(&from, "MZ program").unwrap();
        std::fs::create_dir_all(saves(home).saves).unwrap();
        let note = install(home, &from, &r).unwrap();
        assert_eq!((note.version.as_str(), note.exe_sha256.clone(), installed(home)), ("v3.2.2", "ab".repeat(32), Some(note.clone())));
        assert!(saves(home).saves.is_dir() && first_start(home));
        assert_ne!(saves(home).saves, crate::saves::places(&home.root).saves, "each engine has its own");
    }

    #[test]
    fn should_start_native_with_the_players_choices() {
        let s = Scratch::new("native-plan");
        let game = s.0.root.join("game");
        std::fs::create_dir_all(&game).unwrap();
        std::fs::create_dir_all(dir(&s.0)).unwrap();
        let cfg = Config { game_dir: game.display().to_string(), lang: "es".into(), picture: "series-x".into(), ..Config::default() };
        let extra = Extra { safe: true, set: [("SUSPECT_NATIVE_BUILDS_AT_ONCE".to_string(), "32".to_string())].into(), ..Extra::default() };
        assert_eq!(plan(&s.0, &cfg, &extra).unwrap_err(), "no_engine");
        std::fs::write(starter(&s.0), "MZ").unwrap();
        assert_eq!(plan(&s.0, &cfg, &extra).unwrap_err(), "no_game");
        std::fs::write(game.join(GAME_EXE), "x").unwrap();
        let start = plan(&s.0, &cfg, &extra).unwrap();
        assert_eq!(start.args, ["run", &home::engine_path(&game.join(GAME_EXE)), "--console", "series-x"]);
        let env = |k: &str| start.env.get(k).map(String::as_str);
        assert_eq!((env("SUSPECT_NATIVE_LANGUAGE"), env("SUSPECT_NATIVE_NO_MODS"), env("SUSPECT_NATIVE_BUILDS_AT_ONCE")), (Some("es"), Some("1"), Some("32")));
        assert_eq!(env("SUSPECT_NATIVE_HOME"), Some(home::engine_path(&dir(&s.0).join("home")).as_str()));
        assert!(start.native && start.tag == "native-local" && !start.settings.values().any(|v| v.contains("game")), "no folders in what a session is noted with");
    }

    #[test]
    fn should_read_how_far_native_is_and_where_the_games_log_is() {
        let p = step_of("step 2 2 preload.step.build 250 1000 40 160\r").unwrap();
        assert_eq!((p.state, p.stage, p.done, p.total, p.percent), ("preparing", "native_pipelines", 40, 160, Some(25.0)));
        let p = step_of("step 1 2 native.step.programs 3 4").unwrap();
        assert_eq!((p.stage, p.done, p.total, p.percent), ("native_programs", 0, 0, Some(75.0)));
        for other in ["steps done", "step 1 1 something.else 1 2", "native         wrote suspect_native.dll", ""] {
            assert_eq!(step_of(other), None, "{other}");
        }
        let log = game_log_of(r"log            Z:\home\a b\native\home\logs\suspect-native-play-1.log").unwrap();
        assert_eq!(log, Path::new("/home/a b/native/home/logs/suspect-native-play-1-native.log"));
        assert_eq!(again_log(&log, 2), Path::new("/home/a b/native/home/logs/suspect-native-play-1-native-again2.log"));
        assert_eq!(game_log_of("log            no play log: off"), None);
    }

    #[test]
    fn should_say_why_a_start_failed_and_how_the_game_ended() {
        let s = Scratch::new("native-why");
        let log = s.0.root.join("a-runtime.log");
        let said = |out: &str, proton: &str| {
            std::fs::write(engine::with_end(&log, ".stdout.log"), out).unwrap();
            std::fs::write(engine::with_end(&log, ".proton.log"), proton).unwrap();
            why(&log)
        };
        assert_eq!(said("step 1 2 native.step.programs 1 4\nfailed: this card has no mesh shaders\n", "umu"), "this card has no mesh shaders");
        assert_eq!(said("Suspect Native 3.2.2\n", "umu"), "Suspect Native 3.2.2");
        assert_eq!(said("", "ERROR: no network\n"), "ERROR: no network");
        assert_eq!(code_of("INFO a\nsuspect-native: unhandled exception 0xc0000005 at 0x0 in x\n", ""), 0xC000_0005);
        assert_eq!(engine::outcome(code_of("ERROR host GPU device removed: a present\n", ""), true), "gpu");
        assert_eq!(code_of("INFO the last line\n", ""), 0);
        // An end its own log says nothing of is in the game's `crashes.log`; so is what it got over long before.
        let crashes = "unix time 100, process 32\nsuspect-native: panic on thread \"a\": its making panicked\n  title said: unix time 950, process 1\n\nunix time 990, process 32\nsuspect-native: panic on thread \"main\": gone\n\n";
        assert!(reported(crashes, 960).starts_with("unix time 990, ") && reported(crashes, 100).starts_with("unix time 100, "));
        assert_eq!(reported(crashes, 991), "");
        assert_eq!(engine::outcome(code_of("INFO the last line\n", reported(crashes, 960)), false), "crash");
        assert_eq!(engine::outcome(code_of("ERROR the game ends here: a file of the game is missing or damaged\n", ""), false), "crash");
        assert_eq!(code_of("INFO a\n", "unix time 990, process 32\nsuspect-native: unhandled exception 0xc0000005 at 0x0\n"), 0xC000_0005);
        // What the game wrote is read where every session's log is.
        let game = s.0.root.join("p-native.log");
        std::fs::write(&log, "").unwrap();
        std::fs::write(&game, "one\n").unwrap();
        std::fs::write(again_log(&game, 2), "two\n").unwrap();
        take_logs(&log, &game);
        assert_eq!(std::fs::read_to_string(&log).unwrap(), "one\ntwo\n");
    }
}
