// SPDX-License-Identifier: GPL-3.0-or-later
//! "Prepare now" for an engine that makes its shaders itself: a run of it that only makes them
//! (`SUSPECT_PRELOAD=1`), saves them and closes. It is the player's own start in everything but the mods: the same
//! settings, folders and cache, because what is made has to be what the game asks for later.
//!
//! The engine closes with code 0 even when something did not reach the disk, so its last word in the progress file
//! decides (`suspect-gpu` `progress.rs`, `emit_preload_done`). An engine that does not write it is not known to have
//! finished: the shaders are there, and nothing that depends on it may follow (`poweroff.rs`).

use super::{build, override_of, said, word, Build, Pace};
use crate::engine::{self, Extra, Progress, Start};
use crate::home::{Config, Home};
use std::path::PathBuf;
use std::process::Child;
use std::time::Duration;

const DONE: &str = "preload_done";

/// The switches of that run. A player who makes their shaders only when they are drawn would otherwise wait for ever.
const SWITCHES: [(&str, &str); 2] = [("SUSPECT_PRELOAD", "1"), ("SUSPECT_PIPELINE_DEMAND_ONLY", "")];
const TIER: &str = "SUSPECT_PREWARM_TIER";

/// What a preparation came to.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Made {
    pub made: u64,
    /// How many of them are not on the disk. `None`: the engine did not say.
    pub missing: Option<u64>,
}

/// What the start differs in.
pub fn extra(home: &Home, cfg: &Config) -> Result<Extra, String> {
    let doc = crate::carry::document(home, cfg)?;
    let asked = override_of(&doc, TIER).unwrap_or_else(|| word(&doc, "graphics.prewarm_tier"));
    let tier = tier(&asked, &word(&doc, "graphics.low_memory")).map(|t| (TIER, t));
    let set = SWITCHES.into_iter().chain(tier).map(|(k, v)| (k.to_string(), v.to_string())).collect();
    // Without mods: none of them is needed to make shaders, and theirs open windows of their own.
    Ok(Extra { clean: true, set, ..Extra::default() })
}

/// How much is made: what the player's own start makes before play, so a PC with little memory is not asked for more
/// here than there. Only who makes nothing beforehand gets something else, or there would be nothing to prepare.
fn tier(asked: &str, low_memory: &str) -> Option<&'static str> {
    match asked.trim().to_ascii_lowercase().as_str() {
        "off" | "none" | "0" if low_memory == "on" => Some("essential"),
        "off" | "none" | "0" => Some("full"),
        _ => None,
    }
}

/// Whether an engine, by its version or its tag, writes [`DONE`]: 2.1.0 and later, its betas among them. The window offers to turn the PC off only
/// with one that does; with another it would stay on all night with nobody told.
pub fn says_whole(version: &str) -> bool {
    let (major, minor, patch, ..) = engine::version_key(version);
    (major, minor, patch) >= (2, 1, 0)
}

/// How far a cache is: "none" with nothing prepared yet, "partly" while the first start left some to be made
/// (`suspect-gpu` `first_start.rs`), "" for a cache like any other.
pub fn standing(start: &Start) -> &'static str {
    let dir = start.env.get("SUSPECT_PIPELINE_CACHE_DIR").map_or_else(|| start.cache.join("pipelines"), PathBuf::from);
    if dir.join("first-start.txt").is_file() {
        "partly"
    } else if dir.join("created-pipelines.bin").metadata().is_ok_and(|m| m.len() > 8) {
        ""
    } else {
        "none"
    }
}

/// Makes the shaders. Blocking; `say` gets the progress, and `slept` is called if the PC went to sleep meanwhile.
/// Whoever calls this has let go of an earlier [`engine::cancel`]: one that is there now was meant for this run.
pub fn prepare(home: &Home, cfg: &Config, start: &Start, say: &dyn Fn(Progress), slept: &dyn Fn()) -> Result<Made, String> {
    let _busy = engine::Busy::take()?;
    if !engine::running_game().is_empty() {
        return Err("running".into());
    }
    not_cancelled()?;
    let _running = super::before(home, cfg, start)?;
    let (active, _fsr_session) = crate::fsr4xyz::activate(home, start);
    let start = &active;
    std::fs::create_dir_all(home.logs()).map_err(|e| e.to_string())?;
    let _awake = Awake::hold();
    let log = home.logs().join(engine::log_name("prepare.log"));
    not_cancelled()?;
    let mut child = engine::spawn(start, &start.args, &log, &[])?;
    let made = wait(&mut child, start, say, slept)?;
    engine::note_shaders(&start.cache, &start.shaders);
    Ok(made)
}

fn not_cancelled() -> Result<(), String> {
    if engine::cancelled() { Err("cancelled".into()) } else { Ok(()) }
}

/// Keeps the PC from going to sleep on its own while this thread prepares or counts down (`poweroff.rs`): nobody is
/// at it, and the work would stop with it. The screen may turn off as always, and no setting of Windows is touched.
pub(crate) struct Awake;

impl Awake {
    pub(crate) fn hold() -> Awake {
        use windows::Win32::System::Power::{SetThreadExecutionState, ES_CONTINUOUS, ES_SYSTEM_REQUIRED};
        // SAFETY: it takes flags alone, and they are this thread's.
        unsafe { SetThreadExecutionState(ES_CONTINUOUS | ES_SYSTEM_REQUIRED) };
        Awake
    }
}

impl Drop for Awake {
    fn drop(&mut self) {
        use windows::Win32::System::Power::{SetThreadExecutionState, ES_CONTINUOUS};
        // SAFETY: as above; this lets go of it.
        unsafe { SetThreadExecutionState(ES_CONTINUOUS) };
    }
}

/// Tells that the PC slept between two looks: more went by than whoever looks had waited. Someone put it to sleep and
/// someone woke it, so what was asked for with nobody at it no longer goes ahead by itself.
pub(crate) struct Lapse {
    last: u64,
    most_ms: u64,
}

impl Lapse {
    pub(crate) fn from(now_ms: u64, most: Duration) -> Lapse {
        Lapse { last: now_ms, most_ms: most.as_millis() as u64 }
    }

    pub(crate) fn passed(&mut self, now_ms: u64) -> bool {
        now_ms.saturating_sub(std::mem::replace(&mut self.last, now_ms)) > self.most_ms
    }
}

/// Milliseconds since Windows started, the time asleep among them (`Instant` does not promise that).
pub(crate) fn clock_ms() -> u64 {
    // SAFETY: it takes nothing and only reads a counter.
    unsafe { windows::Win32::System::SystemInformation::GetTickCount64() }
}

/// A look each 300 ms can be late on a PC that is short of memory; this long it is only when it slept.
pub(crate) const ASLEEP: Duration = Duration::from_secs(30);

/// Waits for the end of that run and says how far it is. The player may stop it at any moment: what was made stays.
fn wait(child: &mut Child, start: &Start, say: &dyn Fn(Progress), slept: &dyn Fn()) -> Result<Made, String> {
    say(Progress { state: "preparing", ..Progress::default() });
    let (mut last, mut pace) = (Build::default(), Pace::default());
    let mut lapse = Lapse::from(clock_ms(), ASLEEP);
    loop {
        if lapse.passed(clock_ms()) {
            slept();
        }
        // Seen before the file is read, so that the last word is never missed.
        let ended = child.try_wait().map_err(|e| e.to_string())?;
        if let Some(now) = build(&start.progress).filter(|b| *b != last) {
            last = now;
            if last.phase != DONE {
                // How long the rest takes is not said: at this pace it would be a guess, and it is taken for a promise.
                say(Progress { eta_s: None, ..said(&last, &mut pace) });
            }
        }
        if engine::cancelled() {
            if ended.is_none() {
                let _ = child.kill();
                let _ = child.wait();
                crate::settings::end_engine(last.pid, &start.root);
            }
            return Err("cancelled".into());
        }
        if let Some(status) = ended {
            return outcome(status.code(), &last, says_whole(&start.tag));
        }
        std::thread::sleep(Duration::from_millis(300));
    }
}

/// What the run came to, by its exit code and its last word. `says`: the engine is one that says when it is done.
fn outcome(code: Option<i32>, last: &Build, says: bool) -> Result<Made, String> {
    match (code, last.phase.as_str()) {
        (Some(0), DONE) => Ok(Made { made: last.total, missing: Some(last.not_written) }),
        // The player said no to the engine's own question, or it closed before it began.
        (Some(0), "" | "starting") => Err("not_started".into()),
        // Its window was closed while it made them: that ends with code 0 too.
        (Some(0), _) if says => Err("prepare_closed".into()),
        (Some(0), _) => Ok(Made { made: last.done, missing: None }),
        (code, _) => Err(format!("prepare_failed:{:#010x}", code.unwrap_or(-1))),
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::home::{self, scratch::Scratch};
    use std::path::Path;

    #[test]
    fn only_the_engines_own_last_word_says_that_everything_is_on_the_disk() {
        let last = |phase: &str, done, total, not_written| Build { phase: phase.into(), done, total, not_written, ..Build::default() };
        assert_eq!(outcome(Some(0), &last(DONE, 60_619, 60_619, 0), true), Ok(Made { made: 60_619, missing: Some(0) }));
        assert_eq!(outcome(Some(0), &last(DONE, 54_897, 60_619, 5_722), true), Ok(Made { made: 60_619, missing: Some(5_722) }));
        for phase in ["window_ready", "prewarm", "loading_cache"] {
            // The window of the game was closed halfway.
            assert_eq!(outcome(Some(0), &last(phase, 1_200, 60_619, 0), true), Err("prepare_closed".into()), "{phase}");
            // An engine from before that word: ended, but not known to be whole.
            assert_eq!(outcome(Some(0), &last(phase, 7, 9, 0), false).unwrap().missing, None, "{phase}");
        }
        for (phase, says) in [("", true), ("starting", true), ("", false), ("starting", false)] {
            assert_eq!(outcome(Some(0), &last(phase, 0, 0, 0), says), Err("not_started".into()));
        }
        // Whatever it had said, a run that crashed did not finish.
        for code in [Some(1), Some(-1_073_741_819), None] {
            assert!(outcome(code, &last(DONE, 9, 9, 0), true).unwrap_err().starts_with("prepare_failed:"));
        }
    }

    #[test]
    fn the_window_follows_a_preparation_to_its_last_word_and_never_takes_it_for_a_game() {
        let _alone = crate::held(&engine::CANCEL_TESTS);
        engine::cancelled();
        let s = Scratch::new("ready-wait");
        let progress = s.0.root.join("first-build.json");
        let run = Start { progress: progress.clone(), root: s.0.root.clone(), ..Start::default() };
        let waits = |seconds: u32| {
            let ping = Path::new(&std::env::var("SystemRoot").unwrap()).join("System32").join("ping.exe");
            std::process::Command::new(ping).args(["-n", &seconds.to_string(), "127.0.0.1"]).stdout(std::process::Stdio::null()).spawn().unwrap()
        };
        let tell = |text: &str| home::write_atomic(&progress, text.as_bytes()).unwrap();
        let said = std::cell::RefCell::new(Vec::new());
        let awake = || panic!("the PC did not sleep");
        let say = |p: Progress| {
            said.borrow_mut().push((p.state, p.stage, p.step, p.done, p.total, p.eta_s));
            match said.borrow().len() {
                1 => tell(r#"{"phase":"prewarm","done":10,"total":400,"message":"","pid":1}"#),
                2 => tell(r#"{"phase":"preload_done","done":398,"total":400,"message":"","pid":1,"not_written":2}"#),
                _ => {}
            }
        };
        assert_eq!(wait(&mut waits(3), &run, &say, &awake), Ok(Made { made: 400, missing: Some(2) }));
        assert_eq!(*said.borrow(), [("preparing", "", 0, 0, 0, None), ("preparing", "making", 0, 10, 400, None)], "never \"running\"");

        // Stopped before there was anything to wait for: the window has its Cancel from the first moment.
        engine::cancel();
        let mut child = waits(60);
        assert_eq!(wait(&mut child, &run, &|_| {}, &awake), Err("cancelled".into()));
        // Stopped while it makes them, and stopped in the moment it ends: neither is a finished one.
        let mut child = waits(60);
        assert_eq!(wait(&mut child, &run, &|_| engine::cancel(), &awake), Err("cancelled".into()));
        assert!(child.try_wait().unwrap().is_some());
        let mut child = waits(1);
        child.wait().unwrap();
        assert_eq!(wait(&mut child, &run, &|_| engine::cancel(), &awake), Err("cancelled".into()));
    }

    #[test]
    fn a_cache_says_whether_there_is_something_left_to_prepare() {
        let s = Scratch::new("ready-standing");
        let mut start = Start { cache: s.0.root.join("cache"), ..Start::default() };
        let dir = start.cache.join("pipelines");
        assert_eq!(standing(&start), "none");
        std::fs::create_dir_all(&dir).unwrap();
        std::fs::write(dir.join("created-pipelines.bin"), b"VICPSOS1").unwrap();
        assert_eq!(standing(&start), "none", "its tag alone");
        std::fs::write(dir.join("created-pipelines.bin"), b"VICPSOS1 and more").unwrap();
        assert_eq!(standing(&start), "");
        std::fs::write(dir.join("first-start.txt"), b"x").unwrap();
        assert_eq!(standing(&start), "partly");
        // The player's own folder for them.
        let other = s.0.root.join("elsewhere");
        start.env.insert("SUSPECT_PIPELINE_CACHE_DIR".into(), other.display().to_string());
        assert_eq!(standing(&start), "none");
    }

    #[test]
    fn a_pc_that_slept_is_told_from_one_that_is_slow() {
        let mut lapse = Lapse::from(1_000, Duration::from_secs(5));
        assert!(!lapse.passed(2_000));
        assert!(!lapse.passed(7_000), "five seconds late, no more");
        assert!(lapse.passed(8 * 3_600_000));
        assert!(!lapse.passed(8 * 3_600_000 + 1_000), "said once");
        assert!(clock_ms() > 0);
    }

    /// Whoever chose a shorter start, or has little memory, is prepared as much as their own start makes before play.
    #[test]
    fn a_preparation_makes_no_more_than_the_players_own_start() {
        for asked in ["", "full", "essential", " Fast ", "lazy"] {
            assert_eq!((tier(asked, "auto"), tier(asked, "on")), (None, None), "{asked:?}");
        }
        for nothing in ["off", "None", " 0 "] {
            assert_eq!((tier(nothing, "auto"), tier(nothing, "on")), (Some("full"), Some("essential")), "{nothing:?}");
        }
    }

    #[test]
    fn the_pc_is_turned_off_only_after_an_engine_that_says_that_all_was_saved() {
        for one in ["2.1.0", "2.1.0-beta", "2.1.0-beta.2", "v2.1.0", "v2.1.0-beta-local-283ec7ed", "2.2.0", "3.0.0"] {
            assert!(says_whole(one), "{one}");
        }
        for before in ["2.0.0", "2.0.0-beta", "v2.0.1", "1.2.0", "", "local"] {
            assert!(!says_whole(before), "{before}");
        }
        // The engine beside this launcher is one of them.
        let engine = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../engine/Cargo.toml");
        if let Ok(text) = std::fs::read_to_string(engine) {
            let version = text.lines().find_map(|l| l.trim().strip_prefix("version = \"")?.strip_suffix('"')).unwrap();
            assert!(says_whole(version), "{version}");
        }
    }

    /// The names this file goes by are the engine's.
    #[test]
    fn the_engine_beside_this_launcher_knows_the_switches_the_files_and_the_last_word() {
        let engine = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../engine/crates/suspect-gpu/src");
        let Ok(progress) = std::fs::read_to_string(engine.join("progress.rs")) else { return };
        assert!(progress.contains(&format!("\"{DONE}\"")) && progress.contains("\"not_written\"") && progress.contains("\"step\""));
        let pipeline = ["make.rs", "created.rs", "first_start.rs"].map(|f| std::fs::read_to_string(engine.join("pipeline").join(f)).unwrap()).concat();
        for name in SWITCHES.map(|(name, _)| name).into_iter().chain([TIER, "first-start.txt", "created-pipelines.bin"]) {
            assert!(pipeline.contains(&format!("\"{name}\"")), "{name}");
        }
    }
}
