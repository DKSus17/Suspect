//! The one source of the engine's figures: the F9 monitor, the F10 menu, the
//! 60 second benchmark and the support report all read them here, so that no
//! two of them can say different things of the same run.
//!
//! What is kept apart, because it is not the same thing:
//!
//! - the title's frames (`frame`): the time between two presents of the
//!   title's own. This is the real frame rate;
//! - the swap chain's presents (`presented`): the title's frames and those
//!   frame generation adds, counted as they are shown. Never the title's rate
//!   times a factor: where a runtime does not tell how many it showed, there
//!   is no figure;
//! - the processor's time preparing a frame's submissions and the card's time
//!   with work of ours queued (`second`), by the layer's own clocks.
//!
//! Every time is monotonic (`Instant`). The windows are bounded. The thread
//! that presents reads one atomic while nobody asks for frame times; the rest
//! (statistics, sensors, files) is done by the threads that show them. One
//! record a second is always kept for the last two minutes ([`Moment`]): what
//! led to a failure, at the cost of one short lock a second.
//!
//! A figure that is not there is `None`, never zero.

use std::collections::VecDeque;
use std::sync::atomic::{AtomicU32, AtomicU64, Ordering};
use std::sync::{Mutex, MutexGuard};
use std::time::Instant;

// ---- Who asks --------------------------------------------------------------

/// The F9 monitor shows.
pub const MONITOR: u32 = 1;
/// The F10 menu shows.
pub const MENU: u32 = 2;
/// The benchmark counts down or records.
pub const BENCHMARK: u32 = 4;

static WANTED: AtomicU32 = AtomicU32::new(0);

/// `who` starts or stops asking for frame times. With nobody left, the frame
/// times kept are dropped.
pub fn want(who: u32, on: bool) {
    let before = if on { WANTED.fetch_or(who, Ordering::AcqRel) } else { WANTED.fetch_and(!who, Ordering::AcqRel) };
    let now = if on { before | who } else { before & !who };
    if now == 0 && before != 0 {
        let mut w = window();
        w.minute = VecDeque::new();
        (w.minute_ms, w.gap) = (0.0, true);
    }
}

/// Whether anybody asks for frame times.
pub fn wanted() -> u32 {
    WANTED.load(Ordering::Acquire)
}

// ---- The title's frames ----------------------------------------------------

/// The frame times kept for the monitor: the last minute's.
const WINDOW_MS: f64 = 60_000.0;
/// The most frame times kept, whatever the rate (a minute at 1000 FPS).
const WINDOW_MOST: usize = 60_000;
/// The most frame times one recording keeps (its minute, at 4000 FPS).
const RECORD_MOST: usize = 240_000;

struct Window {
    /// Milliseconds, oldest first.
    minute: VecDeque<f32>,
    minute_ms: f64,
    /// The next interval began before anybody asked: not kept.
    gap: bool,
    record: Option<Recording>,
}

/// The frame times of a benchmark, from the first whole frame on.
struct Recording {
    times: Vec<f32>,
    ms: f64,
    presents: (Instant, u64),
    /// Frames past [`RECORD_MOST`], not kept.
    dropped: u64,
}

static WINDOW: Mutex<Window> =
    Mutex::new(Window { minute: VecDeque::new(), minute_ms: 0.0, gap: true, record: None });

fn window() -> MutexGuard<'static, Window> {
    WINDOW.lock().unwrap_or_else(|e| e.into_inner())
}

/// One of the title's frames was presented `us` microseconds after the one
/// before it. On the thread that presents: one atomic read while nobody asks.
pub(crate) fn frame(us: u32) {
    if wanted() != 0 {
        window().push(us as f32 / 1000.0);
    }
}

impl Window {
    fn push(&mut self, ms: f32) {
        if std::mem::take(&mut self.gap) {
            return;
        }
        self.minute.push_back(ms);
        self.minute_ms += f64::from(ms);
        while self.minute.len() > 1
            && (self.minute_ms - f64::from(self.minute[0]) >= WINDOW_MS || self.minute.len() > WINDOW_MOST)
        {
            self.minute_ms -= f64::from(self.minute.pop_front().unwrap_or(0.0));
        }
        if let Some(r) = &mut self.record {
            if r.times.len() < RECORD_MOST {
                r.times.push(ms);
                r.ms += f64::from(ms);
            } else {
                r.dropped += 1;
            }
        }
    }
}

/// The last minute's frame times in `into` (its room is used again), oldest first.
pub fn copy_minute(into: &mut Vec<f32>) {
    let w = window();
    into.clear();
    let (a, b) = w.minute.as_slices();
    into.extend_from_slice(a);
    into.extend_from_slice(b);
}

/// Starts a recording at the next whole frame.
pub fn start_recording() {
    let mut w = window();
    w.gap = true;
    w.record = Some(Recording {
        times: Vec::with_capacity(16_384),
        ms: 0.0,
        presents: (Instant::now(), presents()),
        dropped: 0,
    });
}

/// How much of the recording there is, in milliseconds of the title's frames.
pub fn recorded_ms() -> Option<f64> {
    window().record.as_ref().map(|r| r.ms)
}

/// What a recording holds.
#[derive(Debug, Clone, PartialEq)]
pub struct Recorded {
    /// The title's frame times, milliseconds, in order.
    pub times: Vec<f32>,
    /// What the swap chain was given a second over the same stretch, with
    /// frame generation's frames; `None` where its runtime does not say.
    pub presented_fps: Option<f64>,
    /// Frames that did not fit (0 under 4000 FPS).
    pub dropped: u64,
}

/// Ends the recording and takes it.
pub fn take_recording() -> Option<Recorded> {
    let r = window().record.take()?;
    let now = (Instant::now(), presents());
    Some(Recorded { times: r.times, presented_fps: presents_counted().then(|| rate(r.presents, now)), dropped: r.dropped })
}

/// Drops the recording (cancelled).
pub fn cancel_recording() {
    window().record = None;
}

// ---- What reaches the screen -----------------------------------------------

/// Swap chain presents so far, on either path.
static PRESENTS: AtomicU64 = AtomicU64::new(0);

/// `n` more frames were handed to the screen.
pub(crate) fn presented(n: u64) {
    PRESENTS.fetch_add(n, Ordering::Relaxed);
}

pub fn presents() -> u64 {
    PRESENTS.load(Ordering::Relaxed)
}

/// Whether [`presents`] counts every frame shown. XeSS's frame generation
/// presents its own frames inside its runtime and does not say how many.
pub fn presents_counted() -> bool {
    crate::xefg::status().is_none()
}

/// Presents a second between two counts.
pub fn rate(before: (Instant, u64), now: (Instant, u64)) -> f64 {
    let seconds = now.0.saturating_duration_since(before.0).as_secs_f64();
    if seconds > 0.0 { now.1.saturating_sub(before.1) as f64 / seconds } else { 0.0 }
}

/// The rates' line of the log (every five seconds): what reaches the screen, generated frames
/// with the title's own, and the share of the last second in which the card had work of ours
/// queued (counted by the fences: a count, not the card's own clock).
pub(crate) fn rates_line() {
    static LAST: Mutex<Option<(Instant, u64)>> = Mutex::new(None);
    let now = (Instant::now(), presents());
    let Some(before) = LAST.lock().unwrap_or_else(|e| e.into_inner()).replace(now) else { return };
    let presented = rate(before, now);
    match last_second() {
        Some(s) => tracing::info!(
            "frame rates: presented_fps={presented:.1} card_busy_pct={:.0} card_busy_ms={:.1}",
            s.busy_pct,
            s.card_ms()
        ),
        None => tracing::info!("frame rates: presented_fps={presented:.1}"),
    }
}

// ---- The last second -------------------------------------------------------

/// The frame line's figures of one second, a frame's share of each.
#[derive(Debug, Clone, Copy, Default, PartialEq)]
pub struct Second {
    pub fps: f64,
    /// The mean interval between the title's presents.
    pub ms: f64,
    /// The processor preparing the frame's submissions (the layer's part; the
    /// title's own threads are not in it).
    pub prepare_ms: f64,
    /// The submitting thread waiting for the card.
    pub wait_ms: f64,
    /// The share of the second in which the card had work of ours queued, by
    /// the fences. Not the card's own clock.
    pub busy_pct: f64,
    /// Title memory copied.
    pub copied_mb: f64,
    pub draws: f64,
}

impl Second {
    /// The card's time a frame, by [`Second::busy_pct`].
    pub fn card_ms(&self) -> f64 {
        self.ms * self.busy_pct / 100.0
    }
}

/// One second of the run, kept for the last [`MOMENTS`]: the memory's history
/// in the monitor, and what a failure's report shows of the time before it.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Moment {
    pub at: Instant,
    pub second: Second,
    /// The card's own memory this process uses and its budget, as DXGI counts
    /// them, bytes; `None` without a usable budget.
    pub vram: Option<(u64, u64)>,
    /// Pipelines being made or waiting.
    pub making: u64,
    /// The memory manager's zone ([`crate::vramzones`]).
    pub zone: u8,
}

/// Two minutes.
pub const MOMENTS: usize = 120;

static HISTORY: Mutex<VecDeque<Moment>> = Mutex::new(VecDeque::new());

fn history() -> MutexGuard<'static, VecDeque<Moment>> {
    HISTORY.lock().unwrap_or_else(|e| e.into_inner())
}

/// A second of the run was counted (`host`'s meter).
pub(crate) fn second(second: Second) {
    let vram = crate::cardmem::figures().filter(|f| f.system != 0).map(|f| (f.used, f.system));
    let moment = Moment {
        at: Instant::now(),
        second,
        vram,
        making: crate::pipeline::host_counts()[3] as u64,
        zone: crate::vramzones::now() as u8,
    };
    let mut h = history();
    if h.len() >= MOMENTS {
        h.pop_front();
    }
    h.push_back(moment);
}

/// The last second counted, if it is of the last three (a load presents
/// nothing for longer than that: an old figure is not a live one).
pub fn last_second() -> Option<Second> {
    history().back().filter(|m| m.at.elapsed().as_secs_f32() < 3.0).map(|m| m.second)
}

/// The last two minutes, one a second, oldest first.
pub fn moments() -> Vec<Moment> {
    history().iter().copied().collect()
}

/// The last `seconds` before now as lines of text, for a failure's report:
/// bounded, with nothing of the player's in it.
pub fn last_moments(seconds: usize) -> String {
    let h = history();
    let mut out = String::new();
    for m in h.iter().skip(h.len().saturating_sub(seconds)) {
        use std::fmt::Write;
        let _ = write!(
            out,
            "\n  -{:.0} s: {:.1} fps, {:.1} ms a frame, card busy {:.0}%, waiting for it {:.1} ms",
            m.at.elapsed().as_secs_f32(),
            m.second.fps,
            m.second.ms,
            m.second.busy_pct,
            m.second.wait_ms,
        );
        match m.vram {
            Some((used, budget)) => {
                let _ = write!(out, ", card memory {} of {} MB (zone {})", used >> 20, budget >> 20, m.zone);
            }
            None => out.push_str(", no card memory budget reported"),
        }
        if m.making > 0 {
            let _ = write!(out, ", {} pipelines being made", m.making);
        }
    }
    out
}

// ---- Everything now --------------------------------------------------------

/// The figures of this moment, each from its one source: what the menu's
/// header shows and the benchmark samples. Not for the thread that presents.
#[derive(Debug, Clone, Copy, Default)]
pub struct Now {
    pub second: Option<Second>,
    /// The card's own memory this process uses and its budget, bytes.
    pub vram: Option<(u64, u64)>,
    /// This process's memory, bytes.
    pub ram: u64,
    /// In percent: this process and the whole PC, of all processors; the
    /// busiest thread, of one.
    pub cpu: Option<(f32, f32, Option<f32>)>,
    pub sensors: Option<crate::sensors::Reading>,
}

pub fn now() -> Now {
    Now {
        second: last_second(),
        vram: crate::cardmem::figures().filter(|f| f.system != 0).map(|f| (f.used, f.system)),
        ram: crate::host::private_resident(),
        cpu: crate::cpuload::percent(),
        sensors: crate::sensors::latest(),
    }
}

/// The card's memory alone (the menu's header asks it every second).
pub fn vram() -> Option<(u64, u64)> {
    crate::cardmem::figures().filter(|f| f.system != 0).map(|f| (f.used, f.system))
}

// ---- Statistics ------------------------------------------------------------

/// A frame at 60 a second.
pub const BUDGET_60_MS: f32 = 1000.0 / 60.0;

/// The statistics of a stretch of the title's frames. The formulas are the
/// launcher's (`launcher/src-tauri/src/frametimes.rs`):
///
/// - average FPS: frames over time, not the mean of the rates;
/// - minimum FPS: the slowest whole second, frames over time;
/// - 1% and 0.1% low: the rate of the slowest 1% and 0.1% of the frames,
///   counted by frames (that many frames over their time). Not said under 100
///   and 1000 frames: there would be less than one frame;
/// - P95 and P99: the time 95% and 99% of the frames do not pass;
/// - the counts over a time are cumulative: a frame of 120 ms is in all.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct Stats {
    pub frames: u64,
    pub seconds: f64,
    pub avg_fps: f64,
    pub min_fps: Option<f64>,
    pub low1_fps: Option<f64>,
    pub low01_fps: Option<f64>,
    pub mean_ms: f64,
    pub median_ms: f64,
    pub p95_ms: f64,
    pub p99_ms: f64,
    pub longest_ms: f64,
    /// Frames over 16.67 ms (the time of one at 60 FPS), 33.3, 50 and 100 ms.
    pub over_16: u64,
    pub over_33: u64,
    pub over_50: u64,
    pub over_100: u64,
    pub stutters: u64,
}

/// A hundredth of a millisecond past the mark, so that a frame held at
/// exactly 60 or 30 FPS is not one over it.
const SLACK_MS: f32 = 0.01;

impl Stats {
    /// Of `times`, milliseconds in order; `None` of none.
    pub fn of(times: &[f32]) -> Option<Stats> {
        let n = times.len();
        if n == 0 {
            return None;
        }
        let mut sorted = times.to_vec();
        sorted.sort_unstable_by(f32::total_cmp);
        let total: f64 = sorted.iter().map(|&t| f64::from(t)).sum();
        if total <= 0.0 {
            return None;
        }
        let at = |share: f64| f64::from(sorted[((n - 1) as f64 * share).round() as usize]);
        let low = |one_in: usize| {
            (n >= one_in).then(|| {
                let count = n.div_ceil(one_in);
                count as f64 * 1000.0 / sorted[n - count..].iter().map(|&t| f64::from(t)).sum::<f64>()
            })
        };
        let over = |ms: f32| (n - sorted.partition_point(|&t| t <= ms + SLACK_MS)) as u64;
        Some(Stats {
            frames: n as u64,
            seconds: total / 1000.0,
            avg_fps: n as f64 * 1000.0 / total,
            min_fps: slowest_second(times),
            low1_fps: low(100),
            low01_fps: low(1000),
            mean_ms: total / n as f64,
            median_ms: at(0.5),
            p95_ms: at(0.95),
            p99_ms: at(0.99),
            longest_ms: at(1.0),
            over_16: over(BUDGET_60_MS),
            over_33: over(1000.0 / 30.0),
            over_50: over(50.0),
            over_100: over(100.0),
            stutters: stutters(times),
        })
    }

    /// The share of frames over the time of one at 60 FPS, in percent.
    pub fn over_budget_pct(&self) -> f64 {
        if self.frames == 0 { 0.0 } else { self.over_16 as f64 * 100.0 / self.frames as f64 }
    }
}

/// The lowest rate of a whole second: the stretch is cut into pieces of a
/// second or more, each of whole frames; the last, cut short, does not count.
fn slowest_second(times: &[f32]) -> Option<f64> {
    let (mut least, mut n, mut ms) = (None::<f64>, 0u32, 0.0f64);
    for &t in times {
        (n, ms) = (n + 1, ms + f64::from(t));
        if ms >= 1000.0 {
            let rate = f64::from(n) * 1000.0 / ms;
            least = Some(least.map_or(rate, |l| l.min(rate)));
            (n, ms) = (0, 0.0);
        }
    }
    least
}

/// A frame is a stutter when it took half again as long as the frames before
/// it usually took (the median of the last 64) and 8 ms more than that: at a
/// high rate a short wobble is not seen, at a low one every frame is long.
pub fn is_stutter(ms: f32, usual: f32) -> bool {
    ms > 1.5 * usual && ms - usual > 8.0
}

/// How many of `times` are stutters ([`is_stutter`]). The median is taken
/// anew every 16 frames.
pub fn stutters(times: &[f32]) -> u64 {
    const BEFORE: usize = 64;
    const EVERY: usize = 16;
    let mut sorted = Vec::with_capacity(BEFORE);
    let (mut count, mut usual) = (0, 0.0);
    for (i, &ms) in times.iter().enumerate() {
        if i < EVERY {
            continue;
        }
        if i.is_multiple_of(EVERY) {
            sorted.clear();
            sorted.extend_from_slice(&times[i.saturating_sub(BEFORE)..i]);
            sorted.sort_unstable_by(f32::total_cmp);
            usual = sorted[sorted.len() / 2];
        }
        count += u64::from(is_stutter(ms, usual));
    }
    count
}

/// The rate and the mean time of the last second of `times`.
pub fn last_rate(times: &[f32]) -> Option<(f32, f32)> {
    let (mut n, mut sum) = (0u32, 0.0f32);
    for &ms in times.iter().rev() {
        if sum >= 1000.0 {
            break;
        }
        (n, sum) = (n + 1, sum + ms);
    }
    (n > 0 && sum > 0.0).then(|| (n as f32 * 1000.0 / sum, sum / n as f32))
}

// ---- What holds the rate back ----------------------------------------------

/// What probably holds the frame rate back.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Limit {
    Card,
    /// One thread of the processor.
    Thread,
    /// The frame rate limit or V-Sync.
    Capped,
    /// The figures do not say.
    Unclear,
}

/// An estimate of what holds the rate back, and whether the figures are clear
/// about it. It goes by counts (work queued on the card, the busiest thread's
/// time), not by the card's own clock: the monitor says "probably".
pub fn limit(busy_pct: Option<f64>, thread_pct: Option<f32>, fps: f64, cap: Option<f64>) -> (Limit, bool) {
    let Some(busy) = busy_pct else { return (Limit::Unclear, false) };
    if cap.is_some_and(|c| c > 0.0 && fps >= 0.97 * c) && busy < 92.0 {
        return (Limit::Capped, true);
    }
    let thread = thread_pct.unwrap_or(0.0);
    match (busy, thread) {
        (b, _) if b >= 95.0 => (Limit::Card, true),
        (b, t) if t >= 90.0 && b < 80.0 => (Limit::Thread, true),
        (b, t) if b >= 88.0 && t < 90.0 => (Limit::Card, false),
        (b, t) if t >= 75.0 && b < 88.0 => (Limit::Thread, false),
        _ => (Limit::Unclear, false),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// What a present costs the thread that makes it, with nobody asking and
    /// with the monitor on, a minute's frame times kept (`--ignored`, alone).
    #[test]
    #[ignore = "a measurement"]
    fn cost_of_a_frame() {
        const FRAMES: u32 = 1_000_000;
        for (name, on) in [("hidden", false), ("shown", true)] {
            want(MONITOR, on);
            let t = Instant::now();
            for _ in 0..FRAMES {
                frame(std::hint::black_box(16_667));
            }
            println!("{name}: {:.1} ns a frame", t.elapsed().as_nanos() as f64 / f64::from(FRAMES));
        }
        want(MONITOR, false);
    }

    fn near(a: f64, b: f64) -> bool {
        (a - b).abs() < 0.05
    }

    /// The launcher's own examples (`frametimes.rs`) give the same figures here.
    #[test]
    fn should_agree_with_the_launchers_statistics() {
        let s = Stats::of(&[10.0, 10.0, 10.0, 110.0]).unwrap();
        assert!(near(s.avg_fps, 28.57) && s.longest_ms == 110.0 && (s.over_50, s.over_100) == (1, 1));
        assert_eq!((s.low1_fps, s.low01_fps, s.min_fps), (None, None, None));
        let mut times = vec![10.0f32; 990];
        times.extend([20.0; 9]);
        times.push(100.0);
        let s = Stats::of(&times).unwrap();
        assert!(near(s.low1_fps.unwrap(), 35.71) && near(s.low01_fps.unwrap(), 10.0));
        assert_eq!((s.p95_ms, s.p99_ms), (10.0, 10.0));
    }

    #[test]
    fn should_count_the_frames_over_a_time_cumulatively() {
        let s = Stats::of(&[16.6, 16.666, 20.0, 33.333, 34.0, 60.0, 120.0]).unwrap();
        assert_eq!((s.over_16, s.over_33, s.over_50, s.over_100), (5, 3, 2, 1));
        assert!(near(s.over_budget_pct(), 71.43));
    }

    #[test]
    fn should_take_the_minimum_from_the_slowest_whole_second() {
        // Two seconds at 100 FPS, one at 20, half a second at 2 that is not a whole one.
        let mut times = vec![10.0f32; 200];
        times.extend([50.0; 20]);
        times.push(500.0);
        assert!(near(slowest_second(&times).unwrap(), 20.0));
        assert_eq!(slowest_second(&[10.0; 50]), None);
    }

    #[test]
    fn should_call_a_stutter_only_what_stands_out() {
        let mut times = vec![33.3f32; 100];
        assert_eq!(stutters(&times), 0, "a slow steady game has none");
        times.extend([60.0, 33.3, 33.3, 120.0]);
        assert_eq!(stutters(&times), 2);
        let mut fast = vec![4.0f32; 100];
        fast.push(9.0);
        assert_eq!(stutters(&fast), 0, "5 ms more at 250 FPS");
        assert_eq!(stutters(&[500.0, 10.0]), 0, "nothing to compare the first frames with");
    }

    #[test]
    fn should_have_no_figure_of_nothing() {
        assert_eq!(Stats::of(&[]), None);
        assert_eq!(Stats::of(&[0.0]), None);
        assert_eq!(last_rate(&[]), None);
    }

    #[test]
    fn should_rate_the_last_second_alone() {
        let mut times = vec![100.0f32];
        times.extend([10.0; 40]);
        times.extend([5.0; 120]);
        let (rate, ms) = last_rate(&times).unwrap();
        assert_eq!((format!("{rate:.0}"), format!("{ms:.1}")), ("160".into(), "6.2".into()));
        assert_eq!(last_rate(&[20.0, 30.0]).unwrap().0.round(), 40.0);
    }

    #[test]
    fn should_keep_a_minute_and_record_from_the_next_whole_frame() {
        let mut w = Window { minute: VecDeque::new(), minute_ms: 0.0, gap: true, record: None };
        w.push(5000.0);
        assert!(w.minute.is_empty(), "an interval begun before anybody asked");
        for _ in 0..7000 {
            w.push(10.0);
        }
        assert_eq!(w.minute.len(), 6000);
        w.record = Some(Recording { times: Vec::new(), ms: 0.0, presents: (Instant::now(), 0), dropped: 0 });
        w.gap = true;
        w.push(999.0);
        w.push(10.0);
        assert_eq!(w.record.as_ref().unwrap().times, [10.0]);
    }

    #[test]
    fn should_bound_the_window_at_any_rate() {
        let mut w = Window { minute: VecDeque::new(), minute_ms: 0.0, gap: false, record: None };
        for _ in 0..WINDOW_MOST + 50 {
            w.push(0.1);
        }
        assert_eq!(w.minute.len(), WINDOW_MOST);
    }

    #[test]
    fn should_count_presents_a_second() {
        let start = Instant::now();
        assert_eq!(rate((start, 100), (start + std::time::Duration::from_secs(5), 400)), 60.0);
        assert_eq!(rate((start, 100), (start, 400)), 0.0);
    }

    #[test]
    fn should_say_what_holds_the_rate_back_only_as_far_as_the_figures_go() {
        assert_eq!(limit(None, Some(99.0), 30.0, None), (Limit::Unclear, false));
        assert_eq!(limit(Some(97.0), Some(99.0), 30.0, None), (Limit::Card, true));
        assert_eq!(limit(Some(60.0), Some(96.0), 30.0, None), (Limit::Thread, true));
        assert_eq!(limit(Some(82.0), Some(80.0), 30.0, None), (Limit::Thread, false));
        assert_eq!(limit(Some(90.0), Some(40.0), 30.0, None), (Limit::Card, false));
        assert_eq!(limit(Some(60.0), Some(40.0), 60.0, Some(60.0)), (Limit::Capped, true));
        assert_eq!(limit(Some(50.0), Some(40.0), 30.0, Some(60.0)), (Limit::Unclear, false));
    }
}
