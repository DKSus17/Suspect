// SPDX-License-Identifier: GPL-3.0-or-later
//! What a session's log says, read a line at a time after the game closes: the five-second frame
//! lines, the card's memory against its budget, hitches, errors, and how a crash looks. Only what
//! the engine wrote: nothing is estimated here. The engines up to 2.0.0-beta and the later ones say
//! some things in other words: both are read.

use serde::{Deserialize, Serialize};

/// Below this many draws per frame a window is a loading screen or a menu.
const LOADING_DRAWS: f64 = 50.0;
/// Up to this many a window is cutscene-like; above it, the open world. A rough line.
const LIGHT_DRAWS: f64 = 2500.0;

#[derive(Serialize, Deserialize, Clone, Debug, Default, PartialEq)]
#[serde(default)]
pub struct Summary {
    /// Real frames a second: the median of the played five-second windows, of the open-world ones
    /// and of the cutscene-like ones.
    pub real_fps: Option<f64>,
    pub world_fps: Option<f64>,
    pub light_fps: Option<f64>,
    /// Frames a second shown, generated ones included; `None` when the log does not say.
    pub presented_fps: Option<f64>,
    pub windows: u32,
    pub minutes: f64,
    /// Medians in ms a frame; `None`: not measured. The processor's time preparing; the card with
    /// work of ours queued (by the engine's fences); the processor waiting for the card.
    pub prep_ms: Option<f64>,
    pub gpu_ms: Option<f64>,
    pub gpu_wait_ms: Option<f64>,
    pub draws: Option<f64>,
    pub hitches: u32,
    pub hitches_100: u32,
    pub worst_hitch_ms: f64,
    pub vram_peak_mb: u64,
    /// The budget at the moment of that peak.
    pub vram_budget_mb: u64,
    pub vram_over_budget: bool,
    pub shared_peak_mb: u64,
    pub errors: u32,
    pub warnings: u32,
    pub streamline_errors: u32,
    /// The device was removed or hung, and the DXGI name the log gives.
    pub device_lost: bool,
    pub device_error: String,
    /// The start had device-removed data on, and a command was named.
    pub dred: bool,
    pub panicked: bool,
    /// Where SUSPECT NATIVE stopped, in its log's own words ([`NATIVE_ENDS`]); empty where it does not say.
    pub ending: String,
    /// Why SUSPECT NATIVE ended, where its log says it ([`cause`]); empty where it does not.
    pub cause: String,
}

impl Summary {
    /// One frame that took too long; nothing where the line did not say how long.
    fn hitch(&mut self, ms: Option<f64>) {
        if let Some(ms) = ms {
            self.hitches += 1;
            self.hitches_100 += u32::from(ms > 100.0);
            self.worst_hitch_ms = self.worst_hitch_ms.max(ms);
        }
    }
}

#[derive(Debug, Clone, Default)]
struct Window {
    frames: u32,
    median_ms: f64,
    draws: Option<f64>,
    prep: Option<f64>,
    gpu: Option<f64>,
    wait: Option<f64>,
    presented: Option<f64>,
    seconds: Option<u32>,
}

fn seconds_of(line: &str) -> Option<u32> {
    let mut it = line.get(11..19)?.split(':').map(|p| p.parse::<u32>().ok());
    Some(it.next()?? * 3600 + it.next()?? * 60 + it.next()??)
}

/// The number after `key` (`median 16.7` with "median").
fn after(text: &str, key: &str) -> Option<f64> {
    let rest = text[text.find(key)? + key.len()..].trim_start();
    let end = rest.find(|c: char| !(c.is_ascii_digit() || c == '.')).unwrap_or(rest.len());
    rest[..end].trim_end_matches('.').parse().ok()
}

/// The number just before `suffix` (`1393 draws/frame` with " draws/frame").
fn before(text: &str, suffix: &str) -> Option<f64> {
    let head = text[..text.find(suffix)?].trim_end();
    let start = head.rfind(|c: char| !(c.is_ascii_digit() || c == '.')).map_or(0, |i| i + 1);
    head[start..].parse().ok()
}

/// The reasons Direct3D gives for a lost device, which the later engines write as Windows' own text and the number.
const LOST: [(&str, &str); 4] =
    [("0x887A0005", "DXGI_ERROR_DEVICE_REMOVED"), ("0x887A0006", "DXGI_ERROR_DEVICE_HUNG"), ("0x887A0007", "DXGI_ERROR_DEVICE_RESET"), ("0x887A0020", "DXGI_ERROR_DRIVER_INTERNAL_ERROR")];

/// How SUSPECT NATIVE says where it stopped: a crash, half a minute without progress and, of a lost card whose start
/// kept a record of it, the address it could not read and the command a list was at: the PC renderer's, or another's.
pub const NATIVE_ENDS: [&str; 5] = ["the game ends here: ", "the game has stood still for half a minute", "; it could not read 0x", "the PC renderer stopped at command ", "; another list ("];
/// The most of such a line that is kept: a lost card's goes on with all that lies near the address.
const ENDING_CHARS: usize = 600;

/// Why SUSPECT NATIVE did not start, or ended, in its own words: those of its start (`apps/suspect/src/native.rs`, `native/card.rs`, `native/parts.rs`,
/// `native/label.rs`), of its game (`KNOWN_ENDS` of `system/ending.rs`, `engine/kind_lookup.rs`), and the number Windows has for memory it can no longer
/// promise. The window says each in the player's words (`eng_fail_<cause>`). What is not here is said as not known, and never guessed.
const CAUSES: [(&str, &str); 20] = [
    ("the graphics card or its driver stopped answering", CARD_LOST),
    ("the card is gone: ", CARD_LOST),
    ("the picture needs more room at one time than there is", "picture_room"),
    ("a file of the game is damaged, or not the original one", "game_files"),
    ("the game found something wrong in its own data", "game_files"),
    ("what a file of the game holds could not be unpacked", "game_files"),
    ("a pack of the game's files has no type where it is listed", "game_files"),
    ("is another version of the game than the native program is for, or was changed", "other_build"),
    (", lacks ", "card_lacks"),
    ("makes no Direct3D 12 device", "card_lacks"),
    ("the graphics card could not be asked", "card_silent"),
    ("the graphics card did not say what it can do", "card_silent"),
    ("Microsoft's Visual C++ Redistributable", "cpp"),
    ("These are not Suspect Native's: ", "other_library"),
    ("for untrusted (its label is ", "untrusted"),
    ("it left no log: something ended it before it began", "no_log"),
    ("the game has stood still for half a minute", "stood_still"),
    // (ERROR_COMMITMENT_LIMIT, as its game writes it and as Rust does.)
    ("(0x800705AF)", MEMORY),
    ("(os error 1455)", MEMORY),
    ("(os error 112)", "no_room"),
];
const MEMORY: &str = "pc_memory";
const CARD_LOST: &str = "card_lost";

/// The lines of its game's log that tell of an end: the same words elsewhere (a file it could not write, and went on) are no cause.
const TELLS: [&str; 4] = ["the game ends here: ", "the game has stood still for half a minute", "type search: ", "memory: Windows gave none for "];

/// What [`CAUSES`] has for these words; "": nothing.
pub fn cause(said: &str) -> &'static str {
    CAUSES.iter().find(|(words, _)| said.contains(words)).map_or("", |(_, cause)| cause)
}

/// Those words alone. A library is named without the folders it lies in: the report is for others to read.
fn ending(said: &str) -> String {
    let mut said = said.trim_start_matches("; ").to_string();
    let drive = said.find(":\\").and_then(|at| said[..at].char_indices().next_back());
    if let (Some((from, _)), Some(to)) = (drive, said.rfind('\\')) {
        said.replace_range(from..=to, "");
    }
    said.chars().take(ENDING_CHARS).collect()
}

/// The card's memory in use, its budget and the PC's memory the card uses, of a later engine's lines: the one after
/// each frame line (`card_memory_line` of its `host.rs`) and the one it says at a moment (`log_video_memory`).
fn card_memory(line: &str) -> Option<[u64; 3]> {
    if let Some(at) = line.find("the card's own in use ") {
        let text = &line[at..];
        return Some([after(text, "own in use")?, after(text, "of a budget of")?, after(text, "shared with the card in use")?].map(|n| n as u64));
    }
    let own = &line[line.find("the card's own: budget ")?..];
    let shared = &own[own.find("shared with the card: budget ")?..];
    Some([after(own, "in use")?, after(own, "own: budget")?, after(shared, "in use")?].map(|n| n as u64))
}

/// Streamline's own errors, which the later engines log under its name, or a call to it that failed. That a feature
/// is not there on this card is said as a warning too, and is no error.
fn streamline_error(line: &str, level: Option<&str>) -> bool {
    // A part of its own in the engines up to 2.0.0-beta, whose crates had other names once.
    if line.contains("_gpu::streamline") {
        return matches!(level, Some("ERROR" | "WARN")) && line.contains("[error]");
    }
    let failed = |at: usize| ["failed", "slSet", "could not"].iter().any(|w| line[at..].contains(w));
    level == Some("ERROR") && line.contains(" streamline: ") || level == Some("WARN") && line.find("slfg: Streamline: ").is_some_and(failed)
}

/// The line without terminal colour codes (`ESC [ ... m`).
pub(crate) fn plain(line: &str) -> std::borrow::Cow<'_, str> {
    if !line.contains('\x1b') {
        return line.into();
    }
    let mut out = String::with_capacity(line.len());
    let mut chars = line.chars();
    while let Some(c) = chars.next() {
        if c != '\x1b' {
            out.push(c);
        } else if chars.clone().next() == Some('[') {
            chars.next();
            for d in chars.by_ref() {
                if ('@'..='~').contains(&d) {
                    break;
                }
            }
        }
    }
    out.into()
}

fn level_of(line: &str) -> Option<&str> {
    let mut words = line.split_ascii_whitespace();
    let stamp = words.next()?;
    (stamp.len() >= 20 && stamp.ends_with('Z') && stamp.as_bytes()[0].is_ascii_digit()).then(|| words.next()).flatten()
}

fn median(mut v: Vec<f64>) -> Option<f64> {
    if v.is_empty() {
        return None;
    }
    v.sort_by(f64::total_cmp);
    let m = v.len() / 2;
    let value = if v.len() % 2 == 1 { v[m] } else { (v[m - 1] + v[m]) / 2.0 };
    Some((value * 10.0).round() / 10.0)
}

#[derive(Default)]
pub struct Scanner {
    windows: Vec<Window>,
    s: Summary,
    /// Whose `dxgi.dll` told of the card, where it is not Windows' own, and whether the card's driver is of another maker than it says.
    whose: String,
    other_card: bool,
}

impl Scanner {
    pub fn line(&mut self, raw: &str) {
        let line = plain(raw);
        let line = line.as_ref();
        let level = level_of(line);
        let s = &mut self.s;
        match level {
            Some("ERROR") => s.errors += 1,
            Some("WARN") => s.warnings += 1,
            _ => {}
        }
        s.streamline_errors += u32::from(streamline_error(line, level));
        if let Some(at) = line.find("times between presents over ") {
            let text = &line[at..];
            if let (Some(frames), Some(median_ms)) = (after(text, "presents over"), after(text, "median")) {
                self.windows.push(Window { frames: frames as u32, median_ms, seconds: seconds_of(line), ..Window::default() });
            }
        } else if line.contains(" draws/frame") && line.contains(" ms/frame") {
            if let Some(w) = self.windows.last_mut().filter(|w| w.draws.is_none()) {
                w.draws = before(line, " draws/frame");
                w.prep = before(line, " ms preparing");
                // The engine's own words; the time is the processor's, waiting.
                w.wait = before(line, " ms on the GPU");
            }
        } else if let Some(at) = line.find("presented_fps=") {
            if let Some(w) = self.windows.last_mut().filter(|w| w.presented.is_none()) {
                w.presented = after(&line[at..], "presented_fps=");
                w.gpu = after(line, " card_busy_ms=").filter(|&v| v > 0.0);
            }
        } else if line.contains("hitch: frame interval exceeded") {
            s.hitch(after(line, "dt_ms="));
        } else if let Some((_, rest)) = line.split_once(": long frame ") {
            // Native's (`render/slow.rs`): once for each frame in the world of over 50 ms that is well over the usual one.
            s.hitch(after(rest, ": "));
        } else if line.contains("card memory summary") {
            let (used, budget) = (after(line, " card_mb=").unwrap_or(0.0) as u64, after(line, " budget_mb=").unwrap_or(0.0) as u64);
            if used > s.vram_peak_mb {
                (s.vram_peak_mb, s.vram_budget_mb) = (used, budget);
            }
            s.vram_over_budget |= budget > 0 && used > budget;
        } else if line.contains("shared memory in use") {
            // The engine says it on a line of its own beside each summary (NVIDIA cards only).
            s.shared_peak_mb = s.shared_peak_mb.max(after(line, " shared_mb=").unwrap_or(0.0) as u64);
        } else if let Some([used, budget, shared]) = card_memory(line) {
            if used > s.vram_peak_mb {
                (s.vram_peak_mb, s.vram_budget_mb) = (used, budget);
            }
            s.vram_over_budget |= budget > 0 && used > budget;
            s.shared_peak_mb = s.shared_peak_mb.max(shared);
        }
        // A question about the device after its loss, not a loss: "no breadcrumbs (0x887A0004)". (Native says "the card is gone" where the game stood still for it.)
        let code = LOST.iter().find(|(code, _)| (line.contains("device removed") || line.contains("the card is gone: ")) && line.contains(code));
        if line.contains("DXGI_ERROR_DEVICE_") || line.contains("host GPU device removed") || code.is_some() {
            s.device_lost = true;
            if let Some((_, name)) = code.filter(|_| s.device_error.is_empty() && !line.contains("DXGI_ERROR_")) {
                s.device_error = (*name).into();
            }
            if let Some(at) = line.find("DXGI_ERROR_") {
                let name: String = line[at..].chars().take_while(|c| c.is_ascii_uppercase() || *c == '_').collect();
                // The first name is the cause; a later "removed" is what every call answers after it.
                if s.device_error.is_empty() {
                    s.device_error = name;
                }
            }
        }
        // The last of them; but once a lost card's record is there, nothing said later tells more.
        if let Some(at) = NATIVE_ENDS.iter().filter_map(|words| line.find(words)).min().filter(|_| !s.dred) {
            s.ending = ending(&line[at..]);
        }
        if let Some(at) = line.find("another dxgi.dll than Windows'") {
            self.whose = ending(&line[at..]);
        }
        self.other_card |= line.contains("'s, but the driver in the game is ");
        // The last of these too. Memory that was refused may lie long before the end: any other cause goes before it.
        let cause = if TELLS.iter().any(|words| line.contains(words)) { cause(line) } else { "" };
        if !cause.is_empty() && (cause != MEMORY || s.cause.is_empty()) {
            s.cause = cause.into();
        }
        // The engine joins the device-removed data to the line of the loss itself.
        s.dred |= line.contains("device removed") && (line.contains("; page fault at") || line.contains("; breadcrumbs"));
        s.dred |= NATIVE_ENDS[2..].iter().any(|words| line.contains(words));
        s.panicked |= line.contains("panicked at") || line.contains("panic on thread");
    }

    pub fn finish(self) -> Summary {
        let Self { windows, mut s, whose, other_card } = self;
        if s.device_lost {
            s.cause = CARD_LOST.into();
        }
        // A card passed off as another maker's has none of the care its own need: what does that is the first thing to take away.
        if other_card && (s.cause.is_empty() || s.cause == CARD_LOST) {
            s.cause = "other_card".into();
            s.ending = [s.ending, whose].into_iter().filter(|said| !said.is_empty()).collect::<Vec<_>>().join("; ");
        }
        let played: Vec<&Window> = windows
            .iter()
            .filter(|w| w.frames >= 5 && w.median_ms > 0.0 && w.draws.map_or(w.median_ms >= 4.0, |d| d >= LOADING_DRAWS))
            .collect();
        let fps = |w: &&Window| 1000.0 / w.median_ms;
        s.real_fps = median(played.iter().map(fps).collect());
        s.world_fps = median(played.iter().filter(|w| w.draws.is_some_and(|d| d > LIGHT_DRAWS)).map(fps).collect());
        s.light_fps = median(played.iter().filter(|w| w.draws.is_some_and(|d| d <= LIGHT_DRAWS)).map(fps).collect());
        s.prep_ms = median(played.iter().filter_map(|w| w.prep).collect());
        s.gpu_ms = median(played.iter().filter_map(|w| w.gpu).collect());
        s.gpu_wait_ms = median(played.iter().filter_map(|w| w.wait).collect());
        s.draws = median(played.iter().filter_map(|w| w.draws).collect());
        s.presented_fps = median(played.iter().filter_map(|w| w.presented).collect());
        s.windows = played.len() as u32;
        if let (Some(a), Some(b)) = (windows.first().and_then(|w| w.seconds), windows.last().and_then(|w| w.seconds)) {
            s.minutes = (f64::from((b + 86_400 - a) % 86_400) / 6.0).round() / 10.0;
        }
        s
    }
}

/// Reads a log file, streamed (a line's rest past 64 KiB is skipped). Blocking.
pub fn scan_file(path: &std::path::Path) -> std::io::Result<Summary> {
    use std::io::{BufRead, Read};
    let mut from = std::io::BufReader::with_capacity(256 << 10, std::fs::File::open(path)?);
    let mut s = Scanner::default();
    let mut buf = Vec::with_capacity(1024);
    let mut whole = true;
    loop {
        buf.clear();
        if from.by_ref().take(64 << 10).read_until(b'\n', &mut buf)? == 0 {
            break;
        }
        let starts = std::mem::replace(&mut whole, buf.last() == Some(&b'\n'));
        if starts {
            s.line(String::from_utf8_lossy(&buf).trim_end_matches(['\r', '\n']));
        }
    }
    Ok(s.finish())
}

#[cfg(test)]
mod tests {
    use super::*;

    fn scan(log: &str) -> Summary {
        let mut s = Scanner::default();
        log.lines().for_each(|l| s.line(l));
        s.finish()
    }

    const LOG: &str = "2026-12-16T01:00:00.000000Z  INFO suspect_gpu::host: times between presents over 248 frames: shortest 1.0 ms, median 4.0, 95th percentile 17.2, 99th 17.6, longest 577.0; change\n\
2026-12-16T01:00:00.000000Z  INFO suspect_gpu::host: 250.0 fps, 4.0 ms/frame (0.3 ms preparing: copies 0.0 ms 0.0 MB; 0.0 ms on the GPU; 0.0 ms copying back 0.0 MB), 2 draws/frame; dropped per frame: 0\n\
2026-12-16T01:02:00.000000Z  INFO suspect_gpu::host: times between presents over 125 frames: shortest 34.4 ms, median 40.0, 95th percentile 49.7, 99th 50.0, longest 56.7; change\n\
\x1b[2m2026-12-16T01:02:00.000000Z\x1b[0m \x1b[32m INFO\x1b[0m suspect_gpu::host: 25.0 fps, 40.0 ms/frame (6.5 ms preparing: copies 0.4 ms 1.0 MB; 21.5 ms on the GPU; 0.0 ms copying back 0.0 MB), 6300 draws/frame; dropped per frame: 0\n\
2026-12-16T01:02:01.000000Z  WARN suspect_gpu::host: hitch: frame interval exceeded threshold dt_ms=179.5 present_ms=0.2\n\
2026-12-16T01:02:02.000000Z  INFO suspect_gpu::cardmem: card memory summary pools=Streamed 995 card_mb=2878 budget_mb=7250 target_mb=7023 pool_mb=0\n\
2026-12-16T01:02:02.000000Z  INFO suspect_gpu::cardmem: card memory: the PC's shared memory in use (NVIDIA) shared_mb=212 shared_budget_mb=15000\n\
2026-12-16T01:02:03.000000Z  INFO suspect_gpu::cardmem: card memory summary pools=Streamed 995 card_mb=5491 budget_mb=5155 target_mb=4995 pool_mb=0\n\
\x1b[2m2026-12-16T01:02:03.000000Z\x1b[0m \x1b[32m INFO\x1b[0m \x1b[2msuspect_gpu::cardmem\x1b[0m\x1b[2m:\x1b[0m card memory: the PC's shared memory in use (NVIDIA) \x1b[3mshared_mb\x1b[0m\x1b[2m=\x1b[0m900 \x1b[3mshared_budget_mb\x1b[0m\x1b[2m=\x1b[0m15000\n";

    #[test]
    fn should_read_the_played_windows_and_leave_menus_out() {
        let s = scan(LOG);
        assert_eq!((s.real_fps, s.world_fps, s.light_fps, s.windows), (Some(25.0), Some(25.0), None, 1));
        assert_eq!((s.prep_ms, s.gpu_ms, s.gpu_wait_ms, s.draws), (Some(6.5), None, Some(21.5), Some(6300.0)));
        let rates = scan(&format!("{LOG}2026-12-16T01:02:03.100000Z  INFO suspect_gpu::overlay::perf: frame rates: presented_fps=50.0 card_busy_pct=95 card_busy_ms=38.0\n"));
        assert_eq!((rates.presented_fps, rates.gpu_ms), (Some(50.0), Some(38.0)));
        assert_eq!((s.hitches, s.hitches_100, s.worst_hitch_ms, s.minutes), (1, 1, 179.5, 2.0));
        assert_eq!(s.presented_fps, None, "not said: not made up");
    }

    #[test]
    fn should_count_the_long_frames_of_native_once_each() {
        let s = scan("\
2026-12-29T10:58:02.653903Z  INFO suspect_pc::render::frames: long frame 21477: 159.1 ms, usual 48.9; the longest of each kind: waiting for graphics programs 117.8 ms (1), copying 3.0 ms (2)\n\
\x1b[2m2026-12-29T10:58:03.000000Z\x1b[0m \x1b[32m INFO\x1b[0m \x1b[2msuspect_pc::render::frames\x1b[0m\x1b[2m:\x1b[0m long frame 21490: 60.2 ms, usual 33.4; the longest of each kind: nothing\n\
2026-12-29T10:58:05.000000Z  INFO suspect_pc::render::frames: frame 21477 took 159.1 ms and was over at 10:58:02\n\
2026-12-29T10:58:05.000000Z  INFO suspect_pc::render::frames: the long frame 21477 after 30.2 ms: main thread\n");
        assert_eq!((s.hitches, s.hitches_100, s.worst_hitch_ms), (2, 1, 159.1));
    }

    #[test]
    fn should_keep_where_native_stopped() {
        let at = |said: &str| scan(&format!("2026-12-30T10:58:02.653903Z ERROR suspect_pc::system::ending: {said}\n"));
        for said in ["the game ends here: a crash at suspect-native.exe+0x4ffe63", "the game has stood still for half a minute"] {
            let s = at(said);
            assert_eq!((s.ending.as_str(), s.dred), (said, false));
        }
        // A library elsewhere goes by its name.
        assert_eq!(at("the game ends here: a crash at D:\\Some One\\mods\\other.dll+0x12").ending, "the game ends here: a crash at other.dll+0x12");
        // A lost card whose start kept a record, and one without: what comes after the record does not take its place.
        let lost = "2026-12-30T10:58:02.000000Z ERROR suspect_pc: host GPU device removed: a present; the card's device is gone: hung (0x887A0006)";
        let s = scan(&format!("{lost}; it could not read 0x12ab000; a list of the PC renderer stopped at command 12 of 40\n2026-12-30T10:58:03.000000Z ERROR suspect_pc: the game ends here: a crash at x.dll+0x1\n"));
        assert_eq!((s.ending.as_str(), s.dred, s.device_error.as_str()), ("it could not read 0x12ab000; a list of the PC renderer stopped at command 12 of 40", true, "DXGI_ERROR_DEVICE_HUNG"));
        assert!(scan(&format!("{lost}; a list of the PC renderer stopped at command 12 of 40\n")).dred);
        // The list that stopped was not the PC renderer's: as a player's log says it.
        let other = "another list (without a name, on the queue without a name) stopped at command 14 of 135; the ops there: 45, 45, 45, 45, 6 HERE, 45, 45, 45; 63 lists with no command done";
        let s = scan(&format!("{lost}; no address it could not read; {other}\n"));
        assert_eq!((s.ending.as_str(), s.dred), (other, true));
        let s = scan(&format!("{lost}; no address it could not read\n"));
        assert_eq!((s.ending.as_str(), s.dred, s.device_lost), ("", false, true));
        // A session noted before there was such a line is read as ever.
        let old: Summary = serde_json::from_str(r#"{"device_lost":true,"dred":false,"panicked":false}"#).unwrap();
        assert!(old.device_lost && old.ending.is_empty());
    }

    /// The words are Native's own, of its sources and of players' logs.
    #[test]
    fn should_know_why_native_ended_only_where_it_says_so() {
        let at = |said: &str| scan(&format!("2026-12-30T10:58:02.653903Z ERROR suspect_pc::system::ending: {said}\n"));
        for (said, cause) in [
            ("the game ends here: the picture needs more room at one time than there is; a lower DLSS mode or lower quality options need less (it stops itself at +2473e88)", "picture_room"),
            ("the game ends here: the game found something wrong in its own data; a file of it may be missing or damaged, or changed by a mod: check the game's files (it stops itself at +1dac734)", "game_files"),
            ("memory: Windows gave none for 0x10000 bytes at 0x12340000: El archivo de paginaci\u{f3}n es demasiado peque\u{f1}o. (0x800705AF)", "pc_memory"),
            ("the game ends here: a crash at suspect-native.exe+0x4ffe63", ""),
            ("the picture could not be kept: There is not enough space on the disk. (os error 112)", ""),
        ] {
            assert_eq!(at(said).cause, cause, "{said}");
        }
        let refused = "2026-12-30T10:00:00.000000Z ERROR suspect_pc::system::memory: memory: Windows gave none for 0x10000 bytes at 0x1: x (0x800705AF)\n";
        let still = "2026-12-30T10:58:02.000000Z ERROR suspect_pc::system::ending: the game has stood still for half a minute and ends itself; the card is there, and its queues have come to signal 1 of 2\n";
        assert_eq!((scan(&format!("{refused}{still}")).cause.as_str(), scan(&format!("{still}{refused}")).cause.as_str()), ("stood_still", "stood_still"));
        // It stood still because the card was gone: a lost card, not a crash.
        let s = at("the game has stood still for half a minute and ends itself; the card is gone: Die GPU antwortet nicht mehr. (0x887A0006), and its queues have come to signal 1 of 2");
        assert_eq!((s.device_lost, s.device_error.as_str(), s.cause.as_str()), (true, "DXGI_ERROR_DEVICE_HUNG", "card_lost"));
        assert!(!scan(still).device_lost);
        // A crash over a lost card is a lost card; one of which that could not be learned is not.
        let s = at("host GPU device removed: the card was lost before this crash, which may be for that alone; the card's device is gone: why");
        assert_eq!((s.device_lost, s.cause.as_str()), (true, "card_lost"));
        let s = at("whether the card was lost before this crash could not be learned in time");
        assert_eq!((s.device_lost, s.cause.as_str()), (false, ""));
        // A card under another maker's name: that is said, with the library that does it, also where the card was lost. Another cause goes before it.
        let whose = "2026-12-31T10:00:00.000000Z  INFO suspect_pc::render::strangers: PC renderer: the card is told of by another dxgi.dll than Windows': D:\\Some One\\native\\dxgi.dll\n";
        let named = "2026-12-31T10:00:00.000001Z  WARN suspect_pc::render::strangers: PC renderer: the card is said to be NVIDIA's, but the driver in the game is AMD's: something passes it off as another card.\n";
        let end = |said: &str| scan(&format!("{whose}{named}2026-12-31T10:58:02.000000Z ERROR suspect_pc::system::ending: {said}\n"));
        let s = end("the game ends here: a crash at amdxc64.dll+0x141c5a");
        assert_eq!((s.cause.as_str(), s.ending.as_str()), ("other_card", "the game ends here: a crash at amdxc64.dll+0x141c5a; another dxgi.dll than Windows': dxgi.dll"));
        assert_eq!(end("the game has stood still for half a minute and ends itself; the card is gone: x (0x887A0006)").cause, "other_card");
        assert_eq!(end("the game ends here: the picture needs more room at one time than there is").cause, "picture_room");
        // A start that did not come to the game says it in a sentence of the player's language, with its own words inside.
        for (said, is) in [
            ("The game cannot start: Some Card 580, driver 31.0.1.2, Windows' own Direct3D runtime, lacks mesh shaders, enhanced barriers", "card_lacks"),
            ("the game ended while starting: exit code: 0xc0000135 (Windows found a library it needs missing or damaged: install Microsoft's Visual C++ Redistributable for x64 again)", "cpp"),
            ("the game ended while starting: exit code: 1 (it left no log: something ended it before it began, or lets it write nowhere)", "no_log"),
            ("suspect-native.exe: Access is denied. (os error 5)", ""),
        ] {
            assert_eq!(cause(said), is, "{said}");
        }
    }

    #[test]
    fn should_tell_the_peak_of_the_card_memory_with_its_budget() {
        let s = scan(LOG);
        assert_eq!((s.vram_peak_mb, s.vram_budget_mb, s.vram_over_budget, s.shared_peak_mb), (5491, 5155, true, 900));
        assert!(!s.device_lost);
    }

    #[test]
    fn should_name_a_lost_device_and_streamline_errors() {
        let s = scan(
            "2026-12-16T01:00:00.000000Z  WARN suspect_gpu::streamline: Streamline: [01-43-20][streamline][error][tid:1912] slSetTag failed\n\
2026-12-16T01:00:01.000000Z ERROR suspect_gpu::host: host GPU device removed: DXGI_ERROR_DEVICE_HUNG (0x887A0006); page fault at GPU address 0x1\n\
2026-12-16T01:00:01.000000Z ERROR suspect_gpu::host: Present: DXGI_ERROR_DEVICE_REMOVED\n",
        );
        assert!(s.device_lost && s.dred && !s.panicked);
        assert_eq!((s.device_error.as_str(), s.streamline_errors, s.errors, s.warnings), ("DXGI_ERROR_DEVICE_HUNG", 1, 2, 1));
        let older = scan("2026-12-14T01:00:00.000000Z  WARN older_gpu::streamline: Streamline: [01-43-20][streamline][error][tid:1912] slSetTag failed\n");
        assert_eq!(older.streamline_errors, 1);
    }

    /// The words of the later engines, from their sources.
    #[test]
    fn should_read_the_lines_of_the_later_engines() {
        let s = scan(
            "2026-12-22T01:00:00.000000Z  INFO suspect_gpu::host: times between presents over 125 frames: shortest 34.4 ms, median 40.0, 95th percentile 49.7, 99th 50.0, longest 56.7; change\n\
2026-12-22T01:00:00.000000Z  INFO suspect_gpu::host: 25.0 fps, 40.0 ms/frame (6.5 ms preparing: copies 0.4 ms 1.0 MB; 21.5 ms on the GPU; 0.0 ms copying back 0.0 MB), 6300 draws/frame; dropped per frame: 0 without a host pipeline (0 being made), 0 indirect executions; card 95% busy\n  \
card memory, the system's count: the card's own in use 9012 MB of a budget of 10300 MB, the PC's shared with the card in use 312 MB of 15000 MB\n\
2026-12-22T01:00:05.000000Z  INFO suspect_gpu::host: video memory as the system counts it, at the end: the card's own: budget 8000 MB, in use 10400 MB, 100 MB could still be reserved, 0 MB reserved; the PC's shared with the card: budget 15000 MB, in use 700 MB, 7000 MB could still be reserved, 0 MB reserved\n\
2026-12-22T01:00:06.000000Z  WARN suspect_gpu::slfg: Streamline: DLSS-G is not supported here: the adapter is not supported (5)\n\
2026-12-22T01:00:06.000000Z  WARN suspect_gpu::slfg: Streamline: slSetD3DDevice failed: invalid state (12); frame generation through it stays off\n\
2026-12-22T01:00:06.000000Z ERROR streamline: [01-43-20][streamline][error] slSetTag failed\n",
        );
        assert_eq!((s.world_fps, s.draws, s.prep_ms, s.gpu_wait_ms, s.windows), (Some(25.0), Some(6300.0), Some(6.5), Some(21.5), 1));
        assert_eq!((s.vram_peak_mb, s.vram_budget_mb, s.vram_over_budget, s.shared_peak_mb), (10_400, 8000, true, 700));
        assert_eq!((s.streamline_errors, s.device_lost), (2, false), "a card without the feature is no error");
        let lost = scan(
            "2026-12-22T01:00:07.000000Z ERROR suspect_gpu::host: host GPU device removed after a submission of 3 lists; device removed: The GPU will not respond to more commands (0x887A0006); page fault at GPU address 0x1\n\
2026-12-22T01:00:07.000000Z ERROR suspect_gpu::host: CreateCommandList; device removed: The device was removed (0x887A0005); no breadcrumbs (0x887A0004)\n",
        );
        assert!(lost.device_lost && lost.dred);
        assert_eq!(lost.device_error, "DXGI_ERROR_DEVICE_HUNG", "the first one is the cause");
    }

    /// The lines above are the engine's: its sources still write them so.
    #[test]
    fn the_later_engines_still_write_those_lines() {
        let gpu = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../../engine/crates/suspect-gpu/src");
        let read = |name: &str| std::fs::read_to_string(gpu.join(name)).unwrap_or_else(|e| panic!("{name}: {e}"));
        let host = read("host.rs");
        for words in [
            "times between presents over {} frames",
            "the card's own in use {} MB of a budget of {} MB, the PC's shared with the",
            "the card's own: budget {} MB, in use {} MB",
            "the PC's shared with the card: budget {} MB, in use {} MB",
            "; device removed: {e}",
            "{:.0} draws/frame; dropped per frame",
            "ms preparing: copies",
        ] {
            assert!(host.contains(words), "{words}");
        }
        let slfg = read("slfg.rs");
        assert!(slfg.contains("tracing::error!(target: \"streamline\"") && slfg.contains("Streamline: slSetD3DDevice failed"));
        assert!(read("stall.rs").contains("\"stall: {why};") && read("stall.rs").contains("no frame begun for {s} s"));
    }

    /// Reads a real log (VICTORY_SUSPECT_TEST_LOG) and prints its numbers (run with --ignored).
    #[test]
    #[ignore]
    fn reads_a_real_log() {
        println!("{:#?}", scan_file(std::path::Path::new(&std::env::var("VICTORY_SUSPECT_TEST_LOG").unwrap())).unwrap());
    }
}
