//! The performance monitor, in a corner of the output or the middle of its
//! top ([`Look::corner`]): F9 goes from compact
//! to advanced, to developer, to hidden. Its figures come from the engine's
//! one source (`crate::metrics`), the same the benchmark and the support
//! report read.
//!
//! - compact: three lines, the title's rate, its P99 and its 1% low, the
//!   hitches a minute and the freezes, the card, the processors and the
//!   card's memory against its budget; a fourth while frames are generated,
//!   which names the generator ("DLSS-G 2x") beside the title's frames and
//!   those shown;
//! - advanced: the frames' times as a line, the last minute's statistics, the
//!   driver's own times of the card's work (Reflex's reports) or why there are
//!   none, what probably holds the rate back, the memory's history, the card's
//!   sensors, what runs;
//! - developer: also what the layer does inside (pools, streaming, pipelines).
//!
//! The statistics are of play alone (`crate::metrics::Play`): loads, menus
//! and the two seconds after them are left out, and the advanced view says so.
//! A freeze in play (a frame of 500 ms or more between frames of the world)
//! is play: in every figure, and counted apart too.
//!
//! A thread of its own gathers, draws and uploads it four times a second. The
//! thread that presents only notes each frame's time ([`crate::metrics`]) and
//! records the copy. Hidden, the thread sleeps, the sensors are not asked and
//! no frame time is kept.

mod alerts;
mod panel;
mod readout;

use std::sync::atomic::{AtomicU32, Ordering};
use std::sync::{Condvar, Mutex, MutexGuard, OnceLock};
use std::time::{Duration, Instant};

use super::{Corner, CornerOutput, Place, Prepared, Surfaces, hide_corner, mark_shown, prepare_corner};

/// The monitor's size, in the order F9 goes through them from hidden.
#[derive(Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Debug, Default)]
pub enum Mode {
    #[default]
    Hidden = 0,
    Compact = 1,
    Advanced = 2,
    Developer = 3,
}

impl Mode {
    pub const ALL: [Mode; 4] = [Mode::Hidden, Mode::Compact, Mode::Advanced, Mode::Developer];

    fn of(n: u32) -> Mode {
        Mode::ALL[(n % 4) as usize]
    }

    /// The word of the settings file and of `SUSPECT_PERF_OVERLAY`.
    pub fn word(self) -> &'static str {
        ["off", "compact", "advanced", "developer"][self as usize]
    }

    /// A word of the variable; the old ones (`1`, `full`, `simple`...) still work.
    pub fn parse(text: &str) -> Mode {
        match text.trim().to_ascii_lowercase().as_str() {
            "" | "0" | "off" | "hidden" => Mode::Hidden,
            "compact" | "mini" | "small" | "simple" => Mode::Compact,
            "developer" | "dev" => Mode::Developer,
            _ => Mode::Advanced,
        }
    }
}

// The groups of figures a player can turn off.
pub const SHOW_GPU: u32 = 1;
pub const SHOW_CPU: u32 = 2;
pub const SHOW_MEMORY: u32 = 4;
pub const SHOW_SENSORS: u32 = 8;
pub const SHOW_GRAPH: u32 = 16;
pub const SHOW_MODES: u32 = 32;
pub const SHOW_ALL: u32 = 63;

/// Where the monitor is and how it looks.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub struct Look {
    /// 0 top left, 1 top right, 2 bottom left, 3 bottom right, 4 top centre (below the
    /// pipelines' progress while that shows at the top: `overlay::monitor_at`).
    pub corner: u32,
    /// Of its ground, percent.
    pub opacity: u32,
    /// The groups shown ([`SHOW_GPU`] and the rest).
    pub show: u32,
}

static CORNER: AtomicU32 = AtomicU32::new(0);
static OPACITY: AtomicU32 = AtomicU32::new(DEFAULT_OPACITY);
static SHOW: AtomicU32 = AtomicU32::new(SHOW_ALL);
/// The ground lets a little of the game through; the figures stay opaque.
pub const DEFAULT_OPACITY: u32 = 85;

pub fn look() -> Look {
    Look { corner: CORNER.load(Ordering::Relaxed), opacity: OPACITY.load(Ordering::Relaxed), show: SHOW.load(Ordering::Relaxed) }
}

/// Puts the monitor at `corner` ([`Look::corner`]); a number past the places is the top centre.
pub fn ask_corner(corner: u32) {
    CORNER.store(corner.min(TOP_CENTRE), Ordering::Relaxed);
}

/// [`Look::corner`]'s top centre.
pub const TOP_CENTRE: u32 = 4;

pub fn ask_opacity(percent: u32) {
    OPACITY.store(percent.clamp(40, 100), Ordering::Relaxed);
    WAKE.notify_all();
}

pub fn ask_show(group: u32, on: bool) {
    if on {
        SHOW.fetch_or(group & SHOW_ALL, Ordering::Relaxed);
    } else {
        SHOW.fetch_and(!group, Ordering::Relaxed);
    }
    WAKE.notify_all();
}

/// The modes in force in words ("DLSS Balanced", "RT off"), from who knows
/// the settings (`bogdy_hle::settings`).
static MODES: OnceLock<fn() -> Vec<String>> = OnceLock::new();

pub fn on_modes(modes: fn() -> Vec<String>) {
    let _ = MODES.set(modes);
}

/// A label in the overlay's language (`locales/`), English without one.
fn tr(key: &str, en: &'static str) -> &'static str {
    bogdy_core::i18n::lookup(key).unwrap_or(en)
}

// ---- The mode ---------------------------------------------------------------

const UNREAD: u32 = u32::MAX;
static MODE: AtomicU32 = AtomicU32::new(UNREAD);

/// The mode now; before anybody asked for one, the environment's.
pub fn mode() -> Mode {
    match MODE.load(Ordering::Acquire) {
        UNREAD => Mode::parse(&bogdy_core::switches::var("SUSPECT_PERF_OVERLAY").unwrap_or_default()),
        n => Mode::of(n),
    }
}

/// Shows the monitor in `to` from now on.
pub fn ask(to: Mode) {
    {
        // Under the lock the thread publishes by: a panel being made as the
        // mode changes is not shown after.
        let mut work = work();
        MODE.store(to as u32, Ordering::Release);
        work.session = work.session.wrapping_add(1);
        if to == Mode::Hidden {
            (work.drawn, work.output) = (None, None);
        }
    }
    let shown = to != Mode::Hidden;
    crate::metrics::want(crate::metrics::MONITOR, shown);
    crate::sensors::want(crate::metrics::MONITOR, to >= Mode::Advanced);
    if shown && start() {
        mark_shown(Place::Corner);
        WAKE.notify_all();
    } else {
        hide_corner();
    }
}

/// F9: the next mode, shown at once.
pub fn toggle() -> Mode {
    let next = Mode::of(mode() as u32 + 1);
    ask(next);
    next
}

// ---- The thread -------------------------------------------------------------

/// How often the monitor is made anew.
const REFRESH: Duration = Duration::from_millis(250);

#[derive(Default)]
struct Work {
    /// Changes with the mode: what was made for another is not shown.
    session: u32,
    output: Option<CornerOutput>,
    drawn: Option<Prepared>,
}

static WORK: Mutex<Work> = Mutex::new(Work { session: 0, output: None, drawn: None });
static WAKE: Condvar = Condvar::new();

fn work() -> MutexGuard<'static, Work> {
    WORK.lock().unwrap_or_else(|e| e.into_inner())
}

fn start() -> bool {
    static THREAD: OnceLock<bool> = OnceLock::new();
    *THREAD.get_or_init(|| match std::thread::Builder::new().name("suspect-monitor".into()).spawn(run) {
        Ok(_) => true,
        Err(error) => {
            tracing::warn!(%error, "performance monitor: no thread to draw it, it is not shown");
            false
        }
    })
}

/// The panel drawn for `output`, if it is ready (the thread that presents).
pub(super) fn drawn(output: CornerOutput) -> Option<Prepared> {
    let mut work = work();
    if work.output == Some(output) {
        return work.drawn.clone();
    }
    let previous_output = work.output.replace(output);
    WAKE.notify_all();
    // A new HDR paper white alone keeps the last upload visible until the
    // thread has drawn the next one: no blink while it is adjusted.
    if previous_output.is_some_and(|old| old.only_white_changed(output)) {
        return work.drawn.clone();
    }
    let before = work.drawn.take();
    drop(work);
    drop(before);
    None
}

/// The refreshes since the last log line: whether the surfaces are used again
/// shows nowhere on the screen.
struct Refreshes {
    since: Instant,
    panels: u32,
    sets_made: u32,
    busy: u32,
}

impl Refreshes {
    const EVERY: Duration = Duration::from_secs(5);

    fn new(since: Instant) -> Self {
        Self { since, panels: 0, sets_made: 0, busy: 0 }
    }

    /// One refresh, which made this many sets.
    fn count<T>(&mut self, made: &Corner<T>, sets_made: u32) {
        self.sets_made += sets_made;
        match made {
            Corner::Ready(_) => self.panels += 1,
            Corner::Busy => self.busy += 1,
            Corner::Failed => {}
        }
    }

    /// The line for the log, once [`Self::EVERY`] has passed.
    fn line(&mut self, now: Instant) -> Option<String> {
        if now.saturating_duration_since(self.since) < Self::EVERY {
            return None;
        }
        let Self { panels, sets_made, busy, .. } = std::mem::replace(self, Self::new(now));
        Some(format!("performance monitor: panels={panels} sets_made={sets_made} busy={busy}"))
    }
}

/// The session and output to draw for, once `mode` is not hidden. While it is,
/// no surface is kept, and the refreshes are counted anew after it.
fn shown(mode: impl Fn() -> Mode, surfaces: &mut Surfaces, refreshes: &mut Refreshes) -> (u32, Option<CornerOutput>) {
    let mut hidden = false;
    let mut work = work();
    while mode() == Mode::Hidden {
        hidden = true;
        if !surfaces.is_empty() {
            drop(work);
            *surfaces = Surfaces::new();
            work = self::work();
            continue;
        }
        work = WAKE.wait(work).unwrap_or_else(|e| e.into_inner());
    }
    if hidden {
        *refreshes = Refreshes::new(Instant::now());
    }
    (work.session, work.output)
}

fn run() {
    let mut refreshes = Refreshes::new(Instant::now());
    let mut keeper = readout::Keeper::default();
    let mut surfaces = Surfaces::new();
    loop {
        let (session, output) = shown(mode, &mut surfaces, &mut refreshes);
        let made = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
            let scene = panel::draw(&keeper.read(mode()));
            output.map_or(Corner::Failed, |output| prepare_corner(&scene, output, &mut surfaces))
        }));
        let made = made.unwrap_or_else(|_| {
            tracing::warn!("performance monitor: drawing it panicked");
            keeper = readout::Keeper::default();
            Corner::Failed
        });
        refreshes.count(&made, surfaces.take_made());
        if let Some(line) = refreshes.line(Instant::now()) {
            tracing::info!("{line}");
        }
        let mut work = work();
        if work.session == session && work.output == output {
            made.show(&mut work.drawn);
            let (held, _) = WAKE.wait_timeout(work, REFRESH).unwrap_or_else(|e| e.into_inner());
            drop(held);
        }
    }
}

/// The time the monitor's own thread takes for one refresh in each mode,
/// milliseconds: gathering and drawing, without the upload (the tests' and the
/// report's figure; nothing is shown).
pub fn cost_of_a_refresh(rounds: u32) -> Vec<(Mode, f64)> {
    let mut keeper = readout::Keeper::default();
    [Mode::Compact, Mode::Advanced, Mode::Developer]
        .into_iter()
        .map(|mode| {
            let start = std::time::Instant::now();
            for _ in 0..rounds.max(1) {
                let scene = panel::draw(&keeper.read(mode));
                std::hint::black_box(super::scene::raster(&scene, 0.75, Some(look().opacity)));
            }
            (mode, start.elapsed().as_secs_f64() * 1000.0 / f64::from(rounds.max(1)))
        })
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn should_log_the_refreshes_every_five_seconds() {
        let start = Instant::now();
        let mut r = Refreshes { panels: 19, sets_made: 2, busy: 1, ..Refreshes::new(start) };
        assert_eq!(r.line(start + Duration::from_millis(4_999)), None);
        let line = r.line(start + Refreshes::EVERY);
        assert_eq!(line.as_deref(), Some("performance monitor: panels=19 sets_made=2 busy=1"));
        assert_eq!((r.panels, r.sets_made, r.busy), (0, 0, 0));
        assert_eq!(r.line(start + Duration::from_secs(9)), None);
        assert_eq!(r.line(start + Duration::from_secs(10)).as_deref(), Some("performance monitor: panels=0 sets_made=0 busy=0"));
    }

    #[test]
    fn should_count_what_each_refresh_did() {
        let mut r = Refreshes::new(Instant::now());
        let counts = |r: &Refreshes| (r.panels, r.sets_made, r.busy);
        r.count(&Corner::Ready(()), 1);
        assert_eq!(counts(&r), (1, 1, 0));
        r.count(&Corner::Ready(()), 0);
        assert_eq!(counts(&r), (2, 1, 0));
        r.count(&Corner::<()>::Busy, 0);
        assert_eq!(counts(&r), (2, 1, 1));
        r.count(&Corner::<()>::Failed, 1);
        assert_eq!(counts(&r), (2, 2, 1));
    }

    #[test]
    fn should_keep_nothing_from_before_it_was_hidden() {
        let long_ago = Instant::now();
        let mut surfaces = Surfaces::with_a_picture();
        let mut r = Refreshes { panels: 7, sets_made: 2, busy: 1, ..Refreshes::new(long_ago) };
        shown(|| Mode::Compact, &mut surfaces, &mut r);
        assert!(!surfaces.is_empty() && r.panels == 7, "it was not hidden");
        let asked = std::cell::Cell::new(0);
        let hidden_at_first = || {
            asked.set(asked.get() + 1);
            if asked.get() == 1 { Mode::Hidden } else { Mode::Compact }
        };
        std::thread::sleep(Duration::from_millis(20));
        shown(hidden_at_first, &mut surfaces, &mut r);
        assert!(surfaces.is_empty());
        assert_eq!((r.panels, r.sets_made, r.busy), (0, 0, 0));
        assert!(r.since > long_ago, "the first line covers no hidden time");
    }

    #[test]
    fn should_go_round_the_modes_in_order() {
        let mut m = Mode::Hidden;
        let mut seen = Vec::new();
        for _ in 0..4 {
            m = Mode::of(m as u32 + 1);
            seen.push(m);
        }
        assert_eq!(seen, [Mode::Compact, Mode::Advanced, Mode::Developer, Mode::Hidden]);
    }

    #[test]
    fn should_read_every_word_back_and_the_old_ones() {
        for m in Mode::ALL {
            assert_eq!(Mode::parse(m.word()), m);
        }
        assert_eq!(Mode::parse("1"), Mode::Advanced);
        assert_eq!(Mode::parse("simple"), Mode::Compact);
        assert_eq!(Mode::parse(" FULL "), Mode::Advanced);
        assert_eq!(Mode::parse("0"), Mode::Hidden);
    }

    /// `cargo test -- cost_of_the_monitor --ignored --nocapture`, in release:
    /// what one refresh costs its thread on this PC.
    #[test]
    #[ignore = "measures this PC"]
    fn cost_of_the_monitor() {
        for (mode, ms) in cost_of_a_refresh(200) {
            println!("{mode:?}: {ms:.3} ms a refresh, {:.2}% of one processor at 4 a second", ms * 4.0 / 10.0);
        }
    }
}
