// SPDX-License-Identifier: GPL-3.0-or-later
//! What a session's log says, read a line at a time after the game closes: the five-second frame
//! lines, the card's memory against its budget, hitches, errors, and how a crash looks. Only what
//! the engine wrote: nothing is estimated here.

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

/// The line without terminal colour codes (`ESC [ ... m`).
fn plain(line: &str) -> std::borrow::Cow<'_, str> {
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
        if line.contains("bogdy_gpu::streamline") && matches!(level, Some("ERROR" | "WARN")) && line.contains("[error]") {
            s.streamline_errors += 1;
        }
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
            if let Some(ms) = after(line, "dt_ms=") {
                s.hitches += 1;
                s.hitches_100 += u32::from(ms > 100.0);
                s.worst_hitch_ms = s.worst_hitch_ms.max(ms);
            }
        } else if line.contains("card memory summary") {
            let (used, budget) = (after(line, " card_mb=").unwrap_or(0.0) as u64, after(line, " budget_mb=").unwrap_or(0.0) as u64);
            if used > s.vram_peak_mb {
                (s.vram_peak_mb, s.vram_budget_mb) = (used, budget);
            }
            s.vram_over_budget |= budget > 0 && used > budget;
        } else if line.contains("shared memory in use") {
            // The engine says it on a line of its own beside each summary (NVIDIA cards only).
            s.shared_peak_mb = s.shared_peak_mb.max(after(line, " shared_mb=").unwrap_or(0.0) as u64);
        }
        if line.contains("DXGI_ERROR_DEVICE_") || line.contains("host GPU device removed") {
            s.device_lost = true;
            if let Some(at) = line.find("DXGI_ERROR_") {
                let name: String = line[at..].chars().take_while(|c| c.is_ascii_uppercase() || *c == '_').collect();
                // The first name is the cause; a later "removed" is what every call answers after it.
                if s.device_error.is_empty() {
                    s.device_error = name;
                }
            }
        }
        // The engine joins the device-removed data to the line of the loss itself.
        s.dred |= line.contains("device removed") && (line.contains("; page fault at") || line.contains("; breadcrumbs"));
        s.panicked |= line.contains("panicked at") || line.contains("panic on thread");
    }

    pub fn finish(self) -> Summary {
        let Self { windows, mut s } = self;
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

    const LOG: &str = "2026-12-16T01:00:00.000000Z  INFO bogdy_gpu::host: times between presents over 248 frames: shortest 1.0 ms, median 4.0, 95th percentile 17.2, 99th 17.6, longest 577.0; change\n\
2026-12-16T01:00:00.000000Z  INFO bogdy_gpu::host: 250.0 fps, 4.0 ms/frame (0.3 ms preparing: copies 0.0 ms 0.0 MB; 0.0 ms on the GPU; 0.0 ms copying back 0.0 MB), 2 draws/frame; dropped per frame: 0\n\
2026-12-16T01:02:00.000000Z  INFO bogdy_gpu::host: times between presents over 125 frames: shortest 34.4 ms, median 40.0, 95th percentile 49.7, 99th 50.0, longest 56.7; change\n\
\x1b[2m2026-12-16T01:02:00.000000Z\x1b[0m \x1b[32m INFO\x1b[0m bogdy_gpu::host: 25.0 fps, 40.0 ms/frame (6.5 ms preparing: copies 0.4 ms 1.0 MB; 21.5 ms on the GPU; 0.0 ms copying back 0.0 MB), 6300 draws/frame; dropped per frame: 0\n\
2026-12-16T01:02:01.000000Z  WARN bogdy_gpu::host: hitch: frame interval exceeded threshold dt_ms=179.5 present_ms=0.2\n\
2026-12-16T01:02:02.000000Z  INFO bogdy_gpu::cardmem: card memory summary pools=Streamed 995 card_mb=2878 budget_mb=7250 target_mb=7023 pool_mb=0\n\
2026-12-16T01:02:02.000000Z  INFO bogdy_gpu::cardmem: card memory: the PC's shared memory in use (NVIDIA) shared_mb=212 shared_budget_mb=15000\n\
2026-12-16T01:02:03.000000Z  INFO bogdy_gpu::cardmem: card memory summary pools=Streamed 995 card_mb=5491 budget_mb=5155 target_mb=4995 pool_mb=0\n\
\x1b[2m2026-12-16T01:02:03.000000Z\x1b[0m \x1b[32m INFO\x1b[0m \x1b[2mbogdy_gpu::cardmem\x1b[0m\x1b[2m:\x1b[0m card memory: the PC's shared memory in use (NVIDIA) \x1b[3mshared_mb\x1b[0m\x1b[2m=\x1b[0m900 \x1b[3mshared_budget_mb\x1b[0m\x1b[2m=\x1b[0m15000\n";

    #[test]
    fn should_read_the_played_windows_and_leave_menus_out() {
        let s = scan(LOG);
        assert_eq!((s.real_fps, s.world_fps, s.light_fps, s.windows), (Some(25.0), Some(25.0), None, 1));
        assert_eq!((s.prep_ms, s.gpu_ms, s.gpu_wait_ms, s.draws), (Some(6.5), None, Some(21.5), Some(6300.0)));
        let rates = scan(&format!("{LOG}2026-12-16T01:02:03.100000Z  INFO bogdy_gpu::overlay::perf: frame rates: presented_fps=50.0 card_busy_pct=95 card_busy_ms=38.0\n"));
        assert_eq!((rates.presented_fps, rates.gpu_ms), (Some(50.0), Some(38.0)));
        assert_eq!((s.hitches, s.hitches_100, s.worst_hitch_ms, s.minutes), (1, 1, 179.5, 2.0));
        assert_eq!(s.presented_fps, None, "not said: not made up");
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
            "2026-12-16T01:00:00.000000Z  WARN bogdy_gpu::streamline: Streamline: [01-43-20][streamline][error][tid:1912] slSetTag failed\n\
2026-12-16T01:00:01.000000Z ERROR bogdy_gpu::host: host GPU device removed: DXGI_ERROR_DEVICE_HUNG (0x887A0006); page fault at GPU address 0x1\n\
2026-12-16T01:00:01.000000Z ERROR bogdy_gpu::host: Present: DXGI_ERROR_DEVICE_REMOVED\n",
        );
        assert!(s.device_lost && s.dred && !s.panicked);
        assert_eq!((s.device_error.as_str(), s.streamline_errors, s.errors, s.warnings), ("DXGI_ERROR_DEVICE_HUNG", 1, 2, 1));
    }

    /// Reads a real log (VICTORY_SUSPECT_TEST_LOG) and prints its numbers (run with --ignored).
    #[test]
    #[ignore]
    fn reads_a_real_log() {
        println!("{:#?}", scan_file(std::path::Path::new(&std::env::var("VICTORY_SUSPECT_TEST_LOG").unwrap())).unwrap());
    }
}
