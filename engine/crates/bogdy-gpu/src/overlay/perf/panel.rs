//! How the monitor looks: the drawing of a [`Readout`] in its three sizes.
//! Every figure has a place of its own that does not depend on the others or
//! on its length, so nothing moves as the figures change.

use super::super::scene::{Align, Part, Rgb, Scene, Weight, area};
use super::super::theme;
use super::alerts::Kind;
use super::readout::{GRAPH, HISTORY, Inside, Presented, Readout};
use super::{Mode, SHOW_CPU, SHOW_GPU, SHOW_GRAPH, SHOW_MEMORY, SHOW_MODES, SHOW_SENSORS, tr};
use crate::branding::{LABEL, PRODUCT_NAME};
use crate::metrics::{BUDGET_60_MS, Limit, is_stutter};

const PAD: f32 = 16.0;
const COMPACT: f32 = 404.0;
const ADVANCED: f32 = 440.0;
const DEVELOPER: f32 = 480.0;

const SMALL: f32 = 13.0;
const BODY: f32 = 14.0;

fn gb(bytes: u64) -> f64 {
    bytes as f64 / f64::from(1u32 << 30)
}

/// A size: GB with a decimal from 1 GB on, else MB.
fn size(bytes: u64) -> String {
    if bytes >= 1 << 30 { format!("{:.1} GB", gb(bytes)) } else { format!("{} MB", bytes >> 20) }
}

fn no_data() -> &'static str {
    tr("perf.no_data", "no data")
}

fn said(key: &str, figures: &[&dyn std::fmt::Display]) -> String {
    bogdy_core::i18n::format(key, figures)
}

/// The drawing's cursor: the scene and how far down it is.
struct Pen {
    s: Scene,
    y: f32,
}

impl Pen {
    fn width(&self) -> f32 {
        self.s.width
    }

    fn right(&self) -> f32 {
        self.s.width - PAD
    }

    fn inner(&self) -> f32 {
        self.s.width - 2.0 * PAD
    }

    fn rule(&mut self) {
        let w = self.width();
        self.s.rect(area(0.0, self.y, w, 1.0), 0.0, theme::LINE);
    }

    fn left(&mut self, dy: f32, text: &str, size: f32, weight: Weight, colour: Rgb) {
        self.s.text(PAD, self.y + dy, text, size, weight, colour, Align::Left);
    }

    fn at_right(&mut self, dy: f32, text: impl Into<String>, size: f32, weight: Weight, colour: Rgb) {
        let x = self.right();
        self.s.text(x, self.y + dy, text, size, weight, colour, Align::Right);
    }

    /// A label and its value at the two sides; the label is never cut by the value.
    fn row(&mut self, label: &str, value: impl Into<String>, colour: Rgb) {
        self.left(11.0, label, BODY, Weight::Regular, theme::TEXT);
        self.at_right(11.0, value, BODY, Weight::Semibold, colour);
        self.y += 22.0;
    }

    /// A share with its figure and bar.
    fn meter(&mut self, label: &str, value: String, share: f32, colour: Rgb) {
        self.left(10.0, label, BODY, Weight::Regular, theme::TEXT);
        self.at_right(10.0, value, BODY, Weight::Semibold, theme::WHITE);
        let (w, y) = (self.inner(), self.y + 21.0);
        self.s.rect(area(PAD, y, w, 4.0), 0.0, theme::TRACK);
        let done = w * share.clamp(0.0, 1.0);
        if done >= 1.0 {
            self.s.rect(area(PAD, y, done, 4.0), 0.0, colour);
        }
        self.y += 33.0;
    }
}

fn number(text: String, size: f32, colour: Rgb) -> Part {
    Part::Text { text, size, weight: Weight::Display, colour, spacing: 0.0 }
}

fn unit(text: impl Into<String>, size: f32, colour: Rgb) -> Part {
    Part::Text { text: text.into(), size, weight: Weight::Semibold, colour, spacing: 0.0 }
}

/// Green, amber from `from` on.
fn warn_from(value: f32, from: f32) -> Rgb {
    if value >= from { theme::AMBER } else { theme::GREEN }
}

/// The share of the budget in colour: what the memory manager's lines are.
fn budget_colour(share: f32) -> Rgb {
    match share {
        s if s >= 0.95 => theme::RED,
        s if s >= 0.85 => theme::AMBER,
        _ => theme::GREEN,
    }
}

/// The panel of `r`.
pub(super) fn draw(r: &Readout) -> Scene {
    let width = match r.mode {
        Mode::Developer => DEVELOPER,
        Mode::Advanced => ADVANCED,
        Mode::Hidden | Mode::Compact => COMPACT,
    };
    let mut p = Pen { s: Scene::new(width, 100.0), y: 0.0 };
    if r.mode < Mode::Advanced {
        compact(&mut p, r);
    } else {
        full(&mut p, r);
    }
    for &alert in &r.alerts {
        warning(&mut p, alert, r.mode >= Mode::Advanced);
    }
    framed(p)
}

/// The body on its ground, as high as it came out.
fn framed(p: Pen) -> Scene {
    let mut s = Scene::new(p.s.width, p.y.ceil());
    let all = area(0.0, 0.0, s.width, s.height);
    s.rect(all, 0.0, theme::GROUND);
    s.items.extend(p.s.items);
    s.border(all, 0.0, 1.0, theme::LINE);
    s
}

/// A warning: its mark, what it is and, with room, what to do.
fn warning(p: &mut Pen, alert: Kind, with_help: bool) {
    let colour = if alert.serious() { theme::RED } else { theme::AMBER };
    let (what, to_do) = alert.text();
    let h = if with_help { 44.0 } else { 26.0 };
    let w = p.width();
    p.s.rect(area(0.0, p.y, w, h), 0.0, theme::EDGE);
    p.s.rect(area(0.0, p.y, 4.0, h), 0.0, colour);
    p.s.text(PAD + 4.0, p.y + 13.0, "!", 17.0, Weight::Bold, colour, Align::Center);
    p.s.text_max(PAD + 16.0, p.y + 13.0, what, BODY, Weight::Semibold, colour, w - 2.0 * PAD - 16.0);
    if with_help {
        p.s.text_max(PAD + 16.0, p.y + 31.0, to_do, SMALL, Weight::Regular, theme::TEXT, w - 2.0 * PAD - 16.0);
    }
    p.y += h + 1.0;
}

/// Two lines: the rate, its time and the slow frames; the card, the
/// processors and the memory. A third with frame generation.
fn compact(p: &mut Pen, r: &Readout) {
    let dim = |t: &'static str| unit(t, SMALL, theme::DIM);
    match r.rate {
        Some((fps, ms)) => {
            p.s.flow(PAD, 25.0, Align::Left, 6.0, vec![number(format!("{fps:.0}"), 34.0, theme::WHITE), unit("FPS", SMALL, theme::TEXT)]);
            p.s.text(206.0, 27.0, format!("{ms:.1} ms"), 17.0, Weight::Semibold, theme::TEXT, Align::Right);
        }
        None => p.s.text(PAD, 25.0, no_data(), 17.0, Weight::Semibold, theme::DIM, Align::Left),
    }
    let low = r.stats.as_ref().and_then(|s| s.low1_fps);
    let low = low.map_or_else(|| "-".to_owned(), |v| format!("{v:.0}"));
    p.s.flow(p.right(), 27.0, Align::Right, 7.0, vec![dim(tr("perf.low1", "1% low")), unit(low, 17.0, theme::WHITE)]);
    p.y = 48.0;
    let mut cells = Vec::new();
    if r.show & SHOW_GPU != 0 {
        cells.push((PAD, "GPU", r.second.map(|s| format!("{:.0} %", s.busy_pct)), theme::WHITE));
    }
    if r.show & SHOW_CPU != 0 {
        cells.push((PAD + 100.0, "CPU", r.cpu.map(|c| format!("{:.0} %", c.1)), theme::WHITE));
    }
    if r.show & SHOW_MEMORY != 0 {
        let share = r.vram.map_or(0.0, |(used, budget)| used as f32 / budget.max(1) as f32);
        let colour = if share >= 0.85 { budget_colour(share) } else { theme::WHITE };
        cells.push((PAD + 200.0, "VRAM", r.vram.map(|(used, budget)| format!("{:.1} / {:.1} GB", gb(used), gb(budget))), colour));
    }
    if !cells.is_empty() {
        for (x, label, value, colour) in cells {
            let (value, colour) = value.map_or((no_data().to_owned(), theme::DIM), |v| (v, colour));
            p.s.flow(x, p.y + 10.0, Align::Left, 6.0, vec![dim(label), unit(value, BODY, colour)]);
        }
        p.y += 27.0;
    }
    if r.presented != Presented::Off {
        p.left(8.0, tr("perf.presented", "On screen, with generated frames"), SMALL, Weight::Regular, theme::DIM);
        let (text, colour) = presented(r.presented);
        p.at_right(8.0, text, BODY, Weight::Semibold, colour);
        p.y += 24.0;
    }
}

fn presented(p: Presented) -> (String, Rgb) {
    match p {
        Presented::Rate(v) => (format!("{v:.0} FPS"), theme::BRIGHT),
        _ => (no_data().to_owned(), theme::DIM),
    }
}

fn full(p: &mut Pen, r: &Readout) {
    let (w, right, inner) = (p.width(), p.right(), p.inner());
    // The brand.
    p.s.rect(area(0.0, 0.0, w, 38.0), 0.0, theme::EDGE);
    p.s.logo(area(PAD - 4.0, 5.0, 28.0, 28.0));
    p.s.flow(PAD + 31.0, 19.0, Align::Left, 0.0, vec![number(PRODUCT_NAME.into(), 15.0, theme::WHITE)]);
    p.s.text(right, 19.0, LABEL, SMALL, Weight::Semibold, theme::GREEN, Align::Right);
    p.y = 38.0;
    p.rule();
    // The rate, large, with the time of a frame.
    match r.rate {
        Some((fps, ms)) => {
            p.s.flow(PAD, p.y + 34.0, Align::Left, 8.0, vec![number(format!("{fps:.0}"), 50.0, theme::WHITE), unit("FPS", BODY, theme::TEXT)]);
            p.at_right(34.0, format!("{ms:.1} ms"), 20.0, Weight::Semibold, theme::WHITE);
        }
        None => p.left(34.0, no_data(), 24.0, Weight::Semibold, theme::DIM),
    }
    p.y += 64.0;
    if r.presented != Presented::Off {
        let (text, colour) = presented(r.presented);
        p.row(tr("perf.presented", "On screen, with generated frames"), text, colour);
    }
    if let Some([rw, rh, ow, oh]) = r.sizes {
        p.row(tr("perf.render", "Render"), format!("{rw}x{rh}  \u{2192}  {ow}x{oh}"), theme::WHITE);
    }
    p.y += 4.0;
    if r.show & SHOW_GRAPH != 0 {
        graph(p, &r.graph);
    }
    // The last minute.
    p.rule();
    let stats = r.stats.as_ref();
    let rate = |v: Option<f64>| v.map_or_else(|| "-".to_owned(), |v| format!("{v:.0}"));
    let cells = [
        (tr("perf.average", "Average"), rate(stats.map(|s| s.avg_fps)), theme::WHITE),
        (tr("perf.low1", "1% low"), rate(stats.and_then(|s| s.low1_fps)), theme::WHITE),
        (tr("perf.low01", "0.1% low"), rate(stats.and_then(|s| s.low01_fps)), theme::WHITE),
        (
            tr("perf.stutters", "Stutters"),
            stats.map_or_else(|| "-".to_owned(), |s| s.stutters.to_string()),
            if stats.is_some_and(|s| s.stutters > 0) { theme::AMBER } else { theme::WHITE },
        ),
    ];
    let cell = inner / 4.0;
    for (i, (label, value, colour)) in cells.into_iter().enumerate() {
        let x = PAD + cell * i as f32;
        p.s.text_max(x, p.y + 15.0, label, SMALL, Weight::Regular, theme::DIM, cell - 6.0);
        p.s.text(x, p.y + 35.0, value, 18.0, Weight::Semibold, colour, Align::Left);
    }
    p.y += 50.0;
    let window = match stats {
        Some(s) if s.seconds < 55.0 => said("perf.window_short", &[&format_args!("{:.0}", s.seconds), &s.frames]),
        Some(s) => said("perf.window", &[&s.frames]),
        None => tr("perf.window_none", "Waiting for the game's first frames.").to_owned(),
    };
    p.left(6.0, &window, 12.0, Weight::Regular, theme::DIM);
    p.y += 20.0;
    load(p, r);
    if r.show & SHOW_MEMORY != 0 {
        memory(p, r);
    }
    if r.show & SHOW_SENSORS != 0 {
        sensors(p, r);
    }
    if r.show & SHOW_MODES != 0 && !r.modes.is_empty() {
        p.rule();
        let text = r.modes.join("  \u{00B7}  ");
        let lines = if text.chars().count() as f32 * 7.2 > inner { 2 } else { 1 };
        p.s.paragraph(PAD, p.y + 16.0, inner, 18.0, lines, text, SMALL, theme::TEXT);
        p.y += 14.0 + 18.0 * lines as f32;
    }
    if let Some(inside) = &r.inside {
        developer(p, r, inside);
    }
}

/// The tops the graph goes by, in milliseconds: a few fixed ones, so that it
/// does not breathe with every frame.
const TOPS: [f32; 5] = [40.0, 66.7, 100.0, 200.0, 400.0];

/// The last frames' times as a thin line, with the times of 60 and 30 FPS; a
/// stutter has its point, the longest its figure.
fn graph(p: &mut Pen, times: &[f32]) {
    const HIGH: f32 = 74.0;
    let (inner, right) = (p.inner(), p.right());
    let longest = times.iter().copied().fold(0.0f32, f32::max);
    let top = TOPS.into_iter().find(|&t| longest <= t).unwrap_or(longest);
    let base = p.y + 8.0 + HIGH;
    let height = |ms: f32| base - (ms / top).min(1.0) * HIGH;
    // The figures of the two lines in a margin of their own, off the curve.
    let plot = inner - 34.0;
    for (ms, label) in [(BUDGET_60_MS, "16.7"), (1000.0 / 30.0, "33.3")] {
        let y = height(ms);
        p.s.rect(area(right - plot, y, plot, 1.0), 0.0, theme::LINE);
        p.s.text(PAD, y, label, 11.0, Weight::Regular, theme::DIM, Align::Left);
    }
    let step = plot / (GRAPH - 1) as f32;
    let x = |i: usize| right - step * (times.len() - 1 - i) as f32;
    if times.len() > 1 {
        p.s.line(times.iter().enumerate().map(|(i, &ms)| [x(i), height(ms)]).collect(), 1.5, theme::GREEN);
    }
    let mut sorted = times.to_vec();
    sorted.sort_unstable_by(f32::total_cmp);
    let usual = sorted.get(sorted.len() / 2).copied().unwrap_or(0.0);
    for (i, &ms) in times.iter().enumerate().filter(|&(_, &ms)| is_stutter(ms, usual)) {
        p.s.rect(area(x(i) - 2.5, height(ms) - 2.5, 5.0, 5.0), 2.5, theme::AMBER);
    }
    if longest > 0.0 {
        let text = format!("{} {longest:.1} ms", tr("perf.longest", "Longest"));
        p.s.text(right, p.y + 6.0, text, 12.0, Weight::Semibold, theme::TEXT, Align::Right);
    }
    p.y = base + 9.0;
}

fn load(p: &mut Pen, r: &Readout) {
    if r.show & (SHOW_GPU | SHOW_CPU) == 0 {
        return;
    }
    p.rule();
    p.y += 6.0;
    if r.show & SHOW_GPU != 0 {
        match r.second {
            Some(s) => p.meter("GPU", format!("{:.0} %    {:.1} ms", s.busy_pct, s.card_ms()), s.busy_pct as f32 / 100.0, theme::GREEN),
            None => p.row("GPU", no_data(), theme::DIM),
        }
    }
    if r.show & SHOW_CPU != 0 {
        match r.cpu {
            Some((own, pc, busiest)) => {
                p.meter("CPU", said("perf.cpu_detail", &[&format_args!("{own:.0}"), &format_args!("{pc:.0}")]), pc / 100.0, warn_from(pc, 90.0));
                if let Some(b) = busiest {
                    p.meter(tr("perf.busiest", "Busiest thread"), format!("{b:.0} %"), b / 100.0, warn_from(b, 90.0));
                }
            }
            None => p.row("CPU", no_data(), theme::DIM),
        }
    }
    if let Some((limit, sure)) = r.limit {
        let what = match limit {
            Limit::Card => tr("perf.limit.card", "the graphics card"),
            Limit::Thread => tr("perf.limit.thread", "one processor thread"),
            Limit::Capped => tr("perf.limit.capped", "the frame rate limit"),
            Limit::Unclear => tr("perf.limit.unclear", "not clear"),
        };
        let text = match (limit, sure) {
            (Limit::Unclear, _) => what.to_owned(),
            (_, true) => said("perf.limit.probably", &[&what]),
            (_, false) => said("perf.limit.maybe", &[&what]),
        };
        p.row(tr("perf.limit", "Held back by (estimate)"), text, theme::TEXT);
    }
    p.y += 4.0;
}

fn memory(p: &mut Pen, r: &Readout) {
    p.rule();
    p.y += 6.0;
    let inner = p.inner();
    match r.vram {
        Some((used, budget)) => {
            let share = used as f32 / budget.max(1) as f32;
            p.left(10.0, "VRAM", BODY, Weight::Semibold, theme::WHITE);
            let text = said("perf.vram_detail", &[&format_args!("{:.1}", gb(used)), &format_args!("{:.1}", gb(budget)), &format_args!("{:.0}", share * 100.0)]);
            let colour = if share >= 0.85 { budget_colour(share) } else { theme::WHITE };
            p.at_right(10.0, text, BODY, Weight::Semibold, colour);
            p.y += 22.0;
            let bar = area(PAD, p.y, inner, 10.0);
            p.s.rect(bar, 0.0, theme::TRACK);
            match r.inside.as_ref().filter(|i| !i.pools.is_empty()) {
                Some(inside) => pools_bar(p, inside, used, budget),
                None => p.s.rect(area(PAD, p.y, inner * share.min(1.0), 10.0), 0.0, budget_colour(share)),
            }
            p.y += 18.0;
            history(p, &r.history);
        }
        None => p.row("VRAM", no_data(), theme::DIM),
    }
    if let Some(inside) = &r.inside {
        legend(p, inside);
    }
    match r.ram {
        0 => p.row("RAM", no_data(), theme::DIM),
        ram => p.row("RAM", format!("{:.1} GB", gb(ram)), theme::WHITE),
    }
    p.y += 4.0;
}

/// The bar by pools: a pixel apart, so that neighbours never run together.
fn pools_bar(p: &mut Pen, inside: &Inside, used: u64, budget: u64) {
    let inner = p.inner();
    let scale = budget.max(used).max(1) as f32;
    let mut x = PAD;
    for &(_, bytes, c) in &inside.pools {
        let w = (bytes as f32 / scale * inner).min(PAD + inner - x);
        if w >= 2.0 {
            p.s.rect(area(x, p.y, w - 1.0, 10.0), 0.0, c);
            x += w;
        }
    }
    let mark = PAD + (budget as f32 / scale).min(1.0) * inner - 2.0;
    p.s.rect(area(mark, p.y - 2.0, 2.0, 14.0), 0.0, theme::WHITE);
}

fn legend(p: &mut Pen, inside: &Inside) {
    let half = p.inner() / 2.0;
    for (i, &(name, bytes, c)) in inside.pools.iter().enumerate() {
        let x = PAD + (i % 2) as f32 * (half + 6.0);
        let row = p.y + 10.0 + 20.0 * (i / 2) as f32;
        p.s.rect(area(x, row - 3.0, 8.0, 8.0), 0.0, c);
        p.s.text_max(x + 14.0, row, name, SMALL, Weight::Regular, theme::TEXT, half - 86.0);
        p.s.text(x + half - 6.0, row, size(bytes), SMALL, Weight::Semibold, theme::TEXT, Align::Right);
    }
    p.y += 20.0 * inside.pools.len().div_ceil(2) as f32 + 4.0;
}

/// The memory of the last two minutes, 50 to 100% of the budget; a second
/// with no figure is a gap.
fn history(p: &mut Pen, shares: &[Option<f32>]) {
    const HIGH: f32 = 26.0;
    let (inner, right) = (p.inner(), p.right());
    let base = p.y + HIGH;
    let height = |share: f32| base - ((share - 0.5) / 0.5).clamp(0.0, 1.0) * HIGH;
    p.s.rect(area(PAD, height(0.9), inner, 1.0), 0.0, theme::LINE);
    p.s.text(PAD, base + 9.0, tr("perf.history", "2 min, line at 90%"), 11.0, Weight::Regular, theme::DIM, Align::Left);
    let step = inner / (HISTORY - 1) as f32;
    let mut piece: Vec<[f32; 2]> = Vec::new();
    for (i, share) in shares.iter().enumerate() {
        match share {
            Some(v) => piece.push([right - step * (shares.len() - 1 - i) as f32, height(*v)]),
            None => {
                if piece.len() > 1 {
                    p.s.line(std::mem::take(&mut piece), 1.5, theme::BRIGHT);
                }
                piece.clear();
            }
        }
    }
    if piece.len() > 1 {
        p.s.line(piece, 1.5, theme::BRIGHT);
    }
    p.y = base + 20.0;
}

/// The card's own sensors: only what its driver gives.
fn sensors(p: &mut Pen, r: &Readout) {
    p.rule();
    p.y += 5.0;
    let label = tr("perf.sensors", "Card");
    let Some(s) = r.sensors else {
        p.row(label, no_data(), theme::DIM);
        p.y += 4.0;
        return;
    };
    let mut said_of = Vec::new();
    if let Some(c) = s.temperature_c {
        said_of.push(format!("{c} \u{00B0}C"));
    }
    match (s.power_w, s.power_limit_w) {
        (Some(w), Some(most)) => said_of.push(format!("{w:.0} / {most:.0} W")),
        (Some(w), None) => said_of.push(format!("{w:.0} W")),
        _ => {}
    }
    if let Some(mhz) = s.core_mhz {
        said_of.push(format!("{mhz} MHz"));
    }
    if said_of.is_empty() {
        p.row(label, no_data(), theme::DIM);
    } else {
        p.row(label, said_of.join("   "), if s.held.heat { theme::AMBER } else { theme::WHITE });
    }
    if s.held.heat || s.held.power {
        let why = if s.held.heat { tr("perf.held.heat", "its temperature") } else { tr("perf.held.power", "its power limit") };
        p.row(tr("perf.held", "Clocks held back by"), why, if s.held.heat { theme::AMBER } else { theme::TEXT });
    }
    p.y += 4.0;
}

/// What the layer does inside.
fn developer(p: &mut Pen, r: &Readout, i: &Inside) {
    p.rule();
    p.y += 5.0;
    if let Some(s) = r.second {
        p.row(tr("perf.prepare", "Preparing a frame, waiting for the card"), format!("{:.1} / {:.1} ms", s.prepare_ms, s.wait_ms), theme::WHITE);
        p.row(tr("perf.copied", "Copied, draws a frame"), format!("{:.1} MB / {:.0}", s.copied_mb, s.draws), theme::WHITE);
    }
    if let Some(target) = i.target {
        p.row(tr("perf.target", "The layer's VRAM target"), size(target), theme::WHITE);
    }
    let zone = if i.zone.1 { i.zone.0.to_owned() } else { said("perf.zone_told", &[&i.zone.0]) };
    p.row(tr("perf.zone", "Memory zone"), zone, theme::WHITE);
    if let Some((used, budget)) = i.streaming {
        p.row(tr("perf.streaming", "Texture streaming"), format!("{} / {}", size(used), size(budget)), theme::WHITE);
    }
    p.row(
        tr("perf.thinned", "Far textures thinned"),
        if i.thinned == 0 { tr("perf.thinned_no", "no").to_owned() } else { said("perf.thinned_level", &[&i.thinned]) },
        if i.thinned == 0 { theme::WHITE } else { theme::AMBER },
    );
    if let Some((used, budget)) = r.shared {
        let colour = if used > budget { theme::RED } else { theme::WHITE };
        p.row(tr("perf.shared", "PC memory lent to the card"), format!("{} / {}", size(used), size(budget)), colour);
    }
    let [ready, making, queued] = i.pipelines;
    p.row(tr("perf.pipelines", "Pipelines ready"), ready.to_string(), theme::WHITE);
    p.row(
        tr("perf.compiling", "Compiling now, queued"),
        format!("{making} / {queued}"),
        if making + queued > 0 { theme::AMBER } else { theme::WHITE },
    );
    if let Some((all, waited)) = i.in_play {
        p.row(tr("perf.in_play", "Made in play, waited for"), format!("{all} / {waited}"), if waited > 0 { theme::AMBER } else { theme::WHITE });
    }
    for (label, value, colour) in &i.warp {
        p.row(label, value.as_str(), *colour);
    }
    p.y += 4.0;
}

#[cfg(test)]
mod tests {
    use super::super::SHOW_ALL;
    use super::super::readout::tests::simulated;
    use super::*;

    const MODES: [Mode; 3] = [Mode::Compact, Mode::Advanced, Mode::Developer];

    fn written(name: &str, scene: &Scene, scale: f32) {
        if let Ok(dir) = std::env::var("BOGDY_UI_SNAPSHOT") {
            let path = std::path::Path::new(&dir).join(format!("f9-{name}-{}.png", bogdy_core::i18n::language()));
            std::fs::write(path, super::super::super::scene::snapshot(scene, scale)).unwrap();
        }
    }

    /// The panels with made-up figures; with `BOGDY_UI_SNAPSHOT` (a folder)
    /// also written there. They fit a 1080p screen at the usual size.
    #[test]
    fn snapshots_of_the_monitor_fit_the_screen() {
        // The language is the whole process's: only for a run of this test alone.
        if let Ok(language) = std::env::var("BOGDY_UI_SNAPSHOT_LANGUAGE") {
            bogdy_core::i18n::set_language(Some(&language));
        }
        for mode in MODES {
            let scene = draw(&simulated(mode));
            assert!(scene.height * 0.75 + 24.0 <= 1080.0, "{mode:?}: {}", scene.height);
            written(&format!("{mode:?}").to_lowercase(), &scene, 1.0);
        }
        let empty = Readout { mode: Mode::Advanced, show: SHOW_ALL, ..Readout::default() };
        written("no-data", &draw(&empty), 1.0);
        // The player chose DLSS and its files are not there.
        let mut missing = simulated(Mode::Advanced);
        missing.sizes = None;
        let words = |key| bogdy_core::i18n::text(key).replace("{0}", "DLSS");
        missing.modes = [words("perf.mode_missing"), words("perf.mode_own")].to_vec();
        missing.alerts = vec![Kind::NoUpscaler("DLSS")];
        written("no-upscaler", &draw(&missing), 1.0);
    }

    #[test]
    fn compact_is_two_lines_and_three_with_generated_frames() {
        let mut r = simulated(Mode::Compact);
        r.alerts.clear();
        let three = draw(&r).height;
        r.presented = Presented::Off;
        let two = draw(&r).height;
        assert!(two < 80.0 && three > two && three < 105.0, "{two} {three}");
    }

    /// A figure's length moves nothing: every text but the changed ones stays.
    #[test]
    fn should_not_move_as_the_figures_change() {
        use super::super::super::scene::Item;
        let places = |r: &Readout| -> Vec<(i32, i32)> {
            let mut all: Vec<_> = draw(r)
                .items
                .iter()
                .filter_map(|i| match i {
                    Item::Text { x, y, .. } | Item::Flow { x, y, .. } => Some((x.round() as i32, y.round() as i32)),
                    _ => None,
                })
                .collect();
            all.sort_unstable();
            all
        };
        for mode in MODES {
            let a = simulated(mode);
            let mut b = a.clone();
            b.rate = Some((240.0, 4.2));
            b.cpu = Some((100.0, 100.0, Some(100.0)));
            b.vram = Some((1 << 30, 12 << 30));
            assert_eq!(places(&a), places(&b), "{mode:?}");
        }
    }

    #[test]
    fn should_say_no_data_and_never_zero() {
        for mode in MODES {
            let text = draw(&Readout { mode, show: SHOW_ALL, ..Readout::default() }).texts();
            assert!(text.contains("no data"), "{text}");
            assert!(!text.contains("0 FPS") && !text.contains("0 \u{00B0}C") && !text.contains("0 %"), "{text}");
        }
        let mut r = simulated(Mode::Advanced);
        r.presented = Presented::Unknown;
        assert!(draw(&r).texts().contains("no data"), "a generator that does not say how much it shows");
    }

    #[test]
    fn should_leave_out_the_groups_the_player_turned_off() {
        let mut r = simulated(Mode::Advanced);
        assert!(["GPU", "CPU", "VRAM", "Card", "DLSS Balanced", "16.7"].iter().all(|w| draw(&r).texts().contains(w)));
        r.show = 0;
        r.alerts.clear();
        let text = draw(&r).texts();
        assert!(["GPU", "CPU", "VRAM", "Card", "DLSS Balanced", "16.7"].iter().all(|w| !text.contains(w)), "{text}");
        assert!(text.contains("FPS"), "the rate always stays");
    }
}
