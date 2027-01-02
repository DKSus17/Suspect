// SPDX-License-Identifier: GPL-3.0-or-later
//! What follows "Prepare now": nothing, a notice, or the PC turned off. It is asked each time and kept nowhere: this
//! file has no setting, and what was chosen goes with the preparation it was chosen for.
//!
//! The PC is turned off only when that preparation ended whole, with every file on the disk; after a countdown of
//! [`SECONDS`] that the window shows and that anyone can stop; and only if nothing else of this launcher or of the game
//! is under way, looked at each second and once more at the very end. The window asks for the countdown when its
//! notice is on the page, so without a notice there is none, and it is over the other windows meanwhile, without
//! taking the focus ([`Shown`]). A Cancel at any moment from the first one on leaves the PC on ([`leave_on`]), and so
//! does a PC that slept meanwhile: whoever woke it is there.
//!
//! [`turn_off`] is the only call that does it. It stands behind [`Seam`], and a test build does not have it.

use crate::toml_start::ready::{self, clock_ms, Awake, Lapse, Made};
use crate::{dialect::Dialect, engine, home::Home, native, Answer};
use serde::Serialize;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::Mutex;
use std::time::Duration;
use tauri::{AppHandle, Emitter, Manager};

pub const SECONDS: u32 = 60;
/// How long work that is ending may still take once the count is over.
const PATIENCE: u32 = 5;
/// More than this between two seconds of the count, and the PC slept.
const ASLEEP: Duration = Duration::from_secs(5);

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize)]
#[serde(rename_all = "lowercase")]
pub enum After {
    Nothing,
    Tell,
    Off,
}

impl After {
    fn of(word: &str) -> Self {
        match word {
            "tell" => After::Tell,
            "off" => After::Off,
            _ => After::Nothing,
        }
    }
}

/// What the preparation going on is to be followed by.
static AFTER: Mutex<After> = Mutex::new(After::Nothing);
/// A preparation ended whole and its player had asked for the PC to be turned off: good for one countdown.
static ARMED: AtomicBool = AtomicBool::new(false);
static STOP: AtomicBool = AtomicBool::new(false);

/// Whether the PC may be turned off after this: only when it was asked for, and nothing failed, was cancelled or is
/// not on the disk. An engine that does not say so does not count as whole.
fn may(after: After, end: &Result<Made, String>) -> bool {
    after == After::Off && matches!(end, Ok(Made { made: 1.., missing: Some(0) }))
}

/// What the window is told at the end of a preparation.
#[derive(Clone, Serialize, Debug, PartialEq)]
struct Prepared {
    after: After,
    made: u64,
    missing: Option<u64>,
    /// Native made all that is known, and the game has yet to show whether it uses more (`native::prepared_of`).
    first: bool,
    /// "" when it ended well.
    error: String,
    /// The window is to show the countdown and ask for it.
    off: bool,
}

fn prepared(after: After, end: &Result<Made, String>) -> Prepared {
    let (made, missing) = end.as_ref().map_or((0, None), |m| (m.made, m.missing));
    Prepared { after, made, missing, first: false, error: end.as_ref().err().cloned().unwrap_or_default(), off: may(after, end) }
}

/// Makes the shaders of the engine chosen and does what was asked for afterwards. An engine from before
/// `suspect.toml` has its own preparation, which is followed by nothing.
#[tauri::command]
pub fn prepare(app: AppHandle, after: String) -> Answer<()> {
    let home = Home::find()?;
    if engine::busy() {
        return Err("busy".into());
    }
    begin(After::of(&after));
    let to = app.clone();
    crate::start_thread(app, move |say| {
        let (cfg, pc) = (crate::agree::settled(&home), crate::pc(true));
        let slept = || {
            if leave_on() {
                let _ = to.emit("poweroff", None::<u32>);
            }
        };
        let mut first = false;
        let end = if native::active(&home, &cfg, &pc) == native::NATIVE {
            native::prepare(&home, &cfg, &pc, say, &slept).map(|(made, only)| {
                first = only;
                made
            })
        } else {
            let plain = crate::planned(&home, &cfg, &pc, &engine::Extra::default());
            if let Some(plain) = plain.as_ref().ok().filter(|p| p.dialect != Dialect::Toml) {
                return engine::prepare(&home, plain, say).map(|()| None);
            }
            plain
                .and_then(|_| crate::card_ok(&pc))
                .and_then(|()| crate::planned(&home, &cfg, &pc, &ready::extra(&home, &cfg)?))
                .and_then(|start| ready::prepare(&home, &cfg, &start, say, &slept))
        };
        let told = Prepared { first, ..ended(&end) };
        // The window's own button blinks in the taskbar. The focus stays where it is.
        if let Some(w) = to.get_webview_window("main").filter(|_| told.after != After::Nothing) {
            let _ = w.request_user_attention(Some(tauri::UserAttentionType::Informational));
        }
        let _ = to.emit("prepared", &told);
        end.map(|_| None)
    });
    Ok(())
}

/// A preparation begins. Every cancel of an earlier one is over with it; one that comes from now on is this one's, and
/// nothing on the way to its end forgets it.
fn begin(after: After) {
    let mut now = crate::held(&AFTER);
    engine::cancelled();
    ARMED.store(false, Ordering::SeqCst);
    STOP.store(false, Ordering::SeqCst);
    *now = after;
}

/// What the window is told of a preparation that came to `end`. Under the same lock as [`leave_on`]: a Cancel comes
/// before this and the PC stays on, or after it and stops the countdown.
fn ended(end: &Result<Made, String>) -> Prepared {
    let after = crate::held(&AFTER);
    let told = prepared(*after, end);
    ARMED.store(told.off, Ordering::SeqCst);
    told
}

/// The PC stays on, whatever was asked for: while the shaders are being made, once they are, or during the countdown.
/// Answers whether it was to be turned off after the preparation that is going on.
pub(crate) fn leave_on() -> bool {
    let mut after = crate::held(&AFTER);
    STOP.store(true, Ordering::SeqCst);
    ARMED.store(false, Ordering::SeqCst);
    let was = *after == After::Off;
    if was {
        *after = After::Tell;
    }
    was
}

/// The window's Cancel under the progress of a preparation. The PC stays on even if the preparation has just ended.
#[tauri::command]
pub fn cancel_prepare() {
    engine::cancel();
    leave_on();
}

/// The window's other two: "Leave the PC on" while the shaders are being made, and the large one of the countdown.
#[tauri::command]
pub fn poweroff_cancel() {
    leave_on();
}

/// Takes the one countdown that a preparation left. `false`: it was stopped before it began.
fn armed() -> Answer<bool> {
    if ARMED.swap(false, Ordering::SeqCst) {
        Ok(true)
    } else if STOP.load(Ordering::SeqCst) {
        Ok(false)
    } else {
        Err("poweroff_not_asked".into())
    }
}

/// The countdown, once the window shows it. Answers how it ended; "off" when Windows was told to turn off.
#[tauri::command]
pub async fn poweroff_count(app: AppHandle) -> Answer<&'static str> {
    if !armed()? {
        return Ok("cancelled");
    }
    // Not through `off`: that one is counted as work under way.
    tauri::async_runtime::spawn_blocking(move || {
        let _shown = Shown::over_the_others(&app);
        // On this thread, which counts. A PC that went to sleep now would go on counting when it is woken.
        let _awake = Awake::hold();
        count(&Seam {
            clock: &clock_ms,
            stopped: &|| STOP.load(Ordering::SeqCst),
            in_the_way: &in_the_way,
            say: &|left| drop(app.emit("poweroff", left)),
            second: &|| std::thread::sleep(Duration::from_secs(1)),
            turn_off: &|| {
                // Nothing of this launcher can begin between this last look and the end.
                let _busy = engine::Busy::take().map_err(|_| "start")?;
                let _update = crate::UPDATE_ACTION.try_lock().map_err(|_| "download")?;
                turn_off()
            },
        })
    })
    .await
    .map_err(|e| e.to_string())
}

/// The window over the others for as long as it counts, brought back if it was minimized: whoever is at the PC has to
/// see it. What they are typing in keeps the focus.
struct Shown(Option<tauri::WebviewWindow>);

impl Shown {
    fn over_the_others(app: &AppHandle) -> Shown {
        use windows::Win32::UI::WindowsAndMessaging::{IsIconic, ShowWindow, SW_SHOWNOACTIVATE};
        let window = app.get_webview_window("main");
        if let Some(w) = &window {
            if let Ok(handle) = w.hwnd() {
                // SAFETY: the window of this process, which lives as long as it runs.
                unsafe {
                    if IsIconic(handle).as_bool() {
                        let _ = ShowWindow(handle, SW_SHOWNOACTIVATE);
                    }
                }
            }
            let _ = w.set_always_on_top(true);
        }
        Shown(window)
    }
}

impl Drop for Shown {
    fn drop(&mut self) {
        if let Some(w) = &self.0 {
            let _ = w.set_always_on_top(false);
        }
    }
}

/// Everything the countdown touches outside itself.
struct Seam<'a> {
    /// Milliseconds, those asleep among them.
    clock: &'a dyn Fn() -> u64,
    stopped: &'a dyn Fn() -> bool,
    in_the_way: &'a dyn Fn() -> Option<&'static str>,
    /// The seconds left, for the window.
    say: &'a dyn Fn(u32),
    second: &'a dyn Fn(),
    turn_off: &'a dyn Fn() -> Result<(), &'static str>,
}

/// Counts down and turns the PC off, unless it is stopped or something is under way. Work that is about to end gets a
/// moment at the end; a start, a game or a download ends the countdown at once.
fn count(seam: &Seam) -> &'static str {
    let mut lapse = Lapse::from((seam.clock)(), ASLEEP);
    let mut stopped = || lapse.passed((seam.clock)()) || (seam.stopped)();
    for left in (1..=SECONDS).rev() {
        if stopped() {
            return "cancelled";
        }
        if let Some(what) = (seam.in_the_way)().filter(|what| *what != WORK) {
            return what;
        }
        (seam.say)(left);
        (seam.second)();
    }
    (seam.say)(0);
    for patience in (0..=PATIENCE).rev() {
        if stopped() {
            return "cancelled";
        }
        match (seam.in_the_way)() {
            None => break,
            Some(WORK) if patience > 0 => (seam.second)(),
            Some(what) => return what,
        }
    }
    if stopped() {
        return "cancelled";
    }
    (seam.turn_off)().err().unwrap_or("off")
}

const WORK: &str = "work";

/// What of this launcher or of the game is under way: a start or a preparation, a game that is open, a download or an
/// installation, another window of the launcher, which may be at any of these, or anything else that was asked of this
/// window and has not ended (a cache being moved, a copy).
fn in_the_way() -> Option<&'static str> {
    if engine::busy() {
        Some("start")
    } else if !engine::running_game().is_empty() {
        Some("game")
    } else if crate::UPDATE_ACTION.try_lock().is_err() {
        Some("download")
    } else if engine::another_launcher() {
        Some("launcher")
    } else if crate::WORKING.load(Ordering::SeqCst) != 0 {
        Some(WORK)
    } else {
        None
    }
}

/// Asks Windows to turn off, as its own menu does: nothing is forced, so a program with something unsaved can still
/// hold it.
#[cfg(not(test))]
fn turn_off() -> Result<(), &'static str> {
    use std::os::windows::process::CommandExt;
    const CREATE_NO_WINDOW: u32 = 0x0800_0000;
    let program = std::env::var_os("SystemRoot").map(std::path::PathBuf::from).unwrap_or_else(|| r"C:\Windows".into()).join("System32").join("shutdown.exe");
    let said = std::process::Command::new(program).args(["/s", "/t", "0"]).creation_flags(CREATE_NO_WINDOW).status();
    if said.is_ok_and(|s| s.success()) { Ok(()) } else { Err("refused") }
}

#[cfg(test)]
fn turn_off() -> Result<(), &'static str> {
    panic!("a test asked for the PC to be turned off");
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::cell::{Cell, RefCell};

    /// The tests that touch what is kept between a preparation and its countdown.
    static KEPT: Mutex<()> = Mutex::new(());

    /// A countdown in no time. `at(seconds gone)` says whether it is stopped and what is in the way.
    fn run(at: impl Fn(u32) -> (bool, Option<&'static str>), answer: Result<(), &'static str>) -> (&'static str, u32, Vec<u32>) {
        run_by(at, answer, |gone| u64::from(gone) * 1_000)
    }

    /// The same, with what the clock says after so many seconds of the count.
    fn run_by(at: impl Fn(u32) -> (bool, Option<&'static str>), answer: Result<(), &'static str>, clock: impl Fn(u32) -> u64) -> (&'static str, u32, Vec<u32>) {
        let (gone, asked, said) = (Cell::new(0), Cell::new(0), RefCell::new(Vec::new()));
        let end = count(&Seam {
            clock: &|| clock(gone.get()),
            stopped: &|| at(gone.get()).0,
            in_the_way: &|| at(gone.get()).1,
            say: &|left| said.borrow_mut().push(left),
            second: &|| gone.set(gone.get() + 1),
            turn_off: &|| {
                asked.set(asked.get() + 1);
                answer
            },
        });
        (end, asked.get(), said.into_inner())
    }

    #[test]
    fn sixty_seconds_are_counted_and_then_it_is_asked_for_once() {
        let (end, asked, said) = run(|_| (false, None), Ok(()));
        assert_eq!((end, asked), ("off", 1));
        assert_eq!(said, (0..=SECONDS).rev().collect::<Vec<_>>());
        assert_eq!(SECONDS, 60);
        assert_eq!(run(|_| (false, None), Err("refused")).0, "refused");
    }

    #[test]
    fn cancel_stops_it_in_any_second_even_the_last() {
        for second in 0..=SECONDS {
            let (end, asked, _) = run(|gone| (gone >= second, None), Ok(()));
            assert_eq!((end, asked), ("cancelled", 0), "in second {second}");
        }
    }

    /// Whoever wakes the PC finds it on: not one more second is counted, let alone the last three.
    #[test]
    fn a_pc_that_slept_during_the_countdown_stays_on() {
        const NIGHT: u64 = 8 * 3_600_000;
        for second in 1..=SECONDS {
            let (end, asked, said) = run_by(|_| (false, None), Ok(()), |gone| u64::from(gone) * 1_000 + if gone >= second { NIGHT } else { 0 });
            assert_eq!((end, asked, said.len() as u32), ("cancelled", 0, second + u32::from(second == SECONDS)), "in second {second}");
        }
        let (end, asked, _) = run_by(|_| (false, Some(WORK)), Ok(()), |gone| u64::from(gone) * 1_000 + if gone > SECONDS { NIGHT } else { 0 });
        assert_eq!((end, asked), ("cancelled", 0), "while it waits for work that ends");
        assert_eq!(run_by(|_| (false, None), Ok(()), |gone| u64::from(gone) * 3_000).0, "off", "a slow PC is no sleeping one");
    }

    #[test]
    fn a_start_a_game_or_a_download_in_any_second_leaves_the_pc_on() {
        for what in ["start", "game", "download", "launcher"] {
            for second in 0..=SECONDS {
                // For that second alone: it may be over by the next one, and the player is there all the same.
                let (end, asked, _) = run(|gone| (false, (gone == second).then_some(what)), Ok(()));
                assert_eq!((end, asked), (what, 0), "{what} in second {second}");
            }
        }
    }

    #[test]
    fn work_that_ends_in_time_does_not_stop_it_and_work_that_does_not_end_does() {
        assert_eq!(run(|gone| (false, (gone < 20).then_some(WORK)), Ok(())).0, "off", "the window reads something now and then");
        assert_eq!(run(|gone| (false, (gone < SECONDS + 3).then_some(WORK)), Ok(())).0, "off");
        let (end, asked, _) = run(|_| (false, Some(WORK)), Ok(()));
        assert_eq!((end, asked), (WORK, 0));
        assert_eq!(run(|gone| (gone > SECONDS, Some(WORK)), Ok(())).0, "cancelled", "while it waits for that work");
    }

    #[test]
    fn only_a_whole_preparation_that_asked_for_it_may_turn_the_pc_off() {
        let made = |made, missing| Ok(Made { made, missing });
        let whole = made(60_619, Some(0));
        assert!(may(After::Off, &whole));
        for after in [After::Nothing, After::Tell] {
            assert!(!may(after, &whole), "{after:?}");
        }
        for end in [made(60_619, Some(1)), made(60_619, None), made(0, Some(0)), Err("cancelled".into()), Err("not_started".into()), Err("prepare_failed:0x00000001".into())] {
            assert!(!may(After::Off, &end), "{end:?}");
            assert!(!prepared(After::Off, &end).off);
        }
        let told = serde_json::to_value(prepared(After::Off, &made(9, Some(2)))).unwrap();
        assert_eq!(told, serde_json::json!({ "after": "off", "made": 9, "missing": 2, "first": false, "error": "", "off": false }));
    }

    /// Never remembered: a word that is not one of the three is none of them, and no setting has it.
    #[test]
    fn what_follows_is_asked_each_time_and_kept_in_no_setting() {
        assert_eq!(["nothing", "tell", "off", "", "OFF", "shutdown"].map(After::of), [After::Nothing, After::Tell, After::Off, After::Nothing, After::Nothing, After::Nothing]);
        let settings = serde_json::to_string(&crate::home::Config::default()).unwrap().to_ascii_lowercase();
        assert!(!settings.contains("poweroff") && !settings.contains("after") && !settings.contains("shutdown"), "{settings}");
        let window = [include_str!("../../ui/prepare.js"), include_str!("../../ui/app.js")].concat();
        assert!(!window.lines().any(|l| l.contains("localStorage") && l.contains("after")));
    }

    #[test]
    fn a_countdown_that_no_preparation_asked_for_is_refused() {
        let _alone = (crate::held(&KEPT), crate::held(&engine::CANCEL_TESTS));
        begin(After::Nothing);
        assert!(armed().is_err());
        begin(After::Off);
        assert!(armed().is_err(), "it has not ended");
        poweroff_cancel();
        assert_eq!(*crate::held(&AFTER), After::Tell, "still told when it ends");
        begin(After::Nothing);
    }

    /// Whichever of the window's three buttons is pressed, and whenever.
    #[test]
    fn a_cancel_at_any_moment_leaves_the_pc_on() {
        let _alone = (crate::held(&KEPT), crate::held(&engine::CANCEL_TESTS));
        let whole = Ok(Made { made: 60_619, missing: Some(0) });
        for cancel in [cancel_prepare as fn(), poweroff_cancel] {
            // Before the engine is there: the preparation finds it when it looks (`ready.rs`), and it is not lost.
            begin(After::Off);
            cancel();
            assert!(!ended(&whole).off, "before it began");
            assert_eq!(armed(), Ok(false));
            // It has ended, and the window has not asked for the countdown yet.
            begin(After::Off);
            assert!(ended(&whole).off);
            cancel();
            assert_eq!(armed(), Ok(false), "between the end and the countdown");
            // During the countdown.
            begin(After::Off);
            assert!(ended(&whole).off);
            assert_eq!(armed(), Ok(true));
            assert!(!STOP.load(Ordering::SeqCst));
            cancel();
            assert!(STOP.load(Ordering::SeqCst), "the countdown looks at it each second");
        }
        begin(After::Off);
        cancel_prepare();
        assert!(engine::cancelled(), "the preparation finds it");
        cancel_prepare();
        begin(After::Off);
        assert!(!engine::cancelled(), "one of an earlier preparation does not end the next");
        assert!(ended(&whole).off);
        assert_eq!((armed(), armed().is_err()), (Ok(true), true), "one countdown for each");
        begin(After::Nothing);
    }

    /// The one call is in one place, and what a test build has in its stead does nothing but fail.
    #[test]
    fn the_call_that_turns_the_pc_off_is_in_one_place_and_not_in_a_test_build() {
        assert!(std::panic::catch_unwind(turn_off).is_err());
        let source = include_str!("poweroff.rs").split("#[cfg(test)]").next().unwrap();
        assert_eq!(source.matches("shutdown.exe").count(), 1);
        assert_eq!(source.matches("#[cfg(not(test))]\nfn turn_off()").count() + source.matches("#[cfg(not(test))]\r\nfn turn_off()").count(), 1);
    }
}
