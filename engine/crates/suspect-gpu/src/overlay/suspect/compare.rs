//! The comparison picture: one frame with the settings as they were and one with the prepared ones, put together to be
//! shared. The large picture is cut by a slanted line, before on its left and after on its right; under it are what
//! changes with the figures of each side, and the same place of both frames, for the two halves show different parts
//! of the scene.
//!
//! All of it is a pure function of two pictures and their words: no card, no window and no file.

use super::scene::{self, Align, Area, Fill, LEAN, Part, Rgb, Scene, Weight, area};
use super::theme;

/// A picture as 8-bit RGB, rows top to bottom with nothing between them.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Shot {
    pub width: u32,
    pub height: u32,
    pub rgb: Vec<u8>,
}

/// One of the two sides: its name and its figures as they are read, none where there is none.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Side {
    pub name: String,
    pub fps: String,
    /// The card's time for a frame, with its unit and what it is.
    pub card: String,
}

/// An option that is not the same on both sides.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Change {
    pub name: String,
    pub before: String,
    pub after: String,
}

#[derive(Clone, Debug, Default, PartialEq)]
pub struct Words {
    pub sides: [Side; 2],
    /// Over the list of the changes, and what is said for those past [`MOST`].
    pub changed: String,
    pub changes: Vec<Change>,
    pub more: String,
    /// Over the two cut-outs, for the scale they are shown at ([`zoom_of`]).
    pub place: String,
    /// What the figures are.
    pub foot: String,
    /// Under the wordmark.
    pub edition: String,
}

/// The options named one by one.
pub const MOST: usize = 4;

/// The picture's width in units, which are its pixels unless the frame is narrower: one of this size is read on a
/// page and small enough to be shared, whatever the output's.
const WIDE: f32 = 1920.0;
const MARGIN: f32 = 40.0;
/// The band with the figures and what changes.
const BAND: f32 = 244.0;
/// Over the cut-outs, a cut-out's height, between the two, and under them.
const OVER: f32 = 58.0;
const CUT: f32 = 500.0;
const BETWEEN: f32 = 24.0;
const FOOT: f32 = 128.0;
/// The columns of the figures: where the strokes beside them stand.
const COLUMN: f32 = 430.0;
/// The line between before and after, across.
const LINE: f32 = 6.0;

/// How many times each pixel of the frame is drawn in the cut-outs: of a small frame a piece at its real size is
/// about what the large picture shows already.
pub fn zoom_of(width: u32) -> u32 {
    if width <= 2560 { 2 } else { 1 }
}

/// Where everything goes, in pixels of the picture.
#[derive(Clone, Copy, Debug, PartialEq)]
struct Plan {
    /// Pixels to a unit.
    s: f32,
    width: u32,
    height: u32,
    /// The large picture's height.
    main: u32,
    /// The left top corner of each cut-out, and the size of both.
    cuts: [[u32; 2]; 2],
    cut: [u32; 2],
    zoom: u32,
    /// The piece of the frame that they show, in its own pixels.
    piece: [u32; 2],
}

impl Plan {
    /// `None` for a frame too small or too long to be shown.
    fn of(width: u32, height: u32) -> Option<Plan> {
        const LEAST: u32 = 640;
        if width < LEAST || height < LEAST / 4 || height > width.saturating_mul(2) {
            return None;
        }
        let wide = width.min(WIDE as u32);
        let s = wide as f32 / WIDE;
        let px = |units: f32| (units * s).round() as u32;
        let main = (u64::from(height) * u64::from(wide) / u64::from(width)) as u32;
        let zoom = zoom_of(width);
        // Whole pixels of the frame, and no more of it than there is.
        let piece = [px((WIDE - 2.0 * MARGIN - BETWEEN) / 2.0) / zoom, (px(CUT) / zoom).min(height / 2)];
        let cut = piece.map(|side| side * zoom);
        let top = main + px(BAND) + px(OVER);
        let cuts = [[px(MARGIN), top], [wide - px(MARGIN) - cut[0], top]];
        Some(Plan { s, width: wide, height: top + cut[1] + px(FOOT), main, cuts, cut, zoom, piece })
    }

    /// Where the line between the halves is at row `y` of the large picture.
    fn line_at(&self, y: f32) -> f32 {
        self.width as f32 / 2.0 + LEAN * (self.main as f32 / 2.0 - y)
    }

    fn units(&self, pixels: u32) -> f32 {
        pixels as f32 / self.s
    }
}

/// `before` and `after` as one picture. `None` where their sizes differ, a buffer is short or they are too small.
pub fn compose(before: &Shot, after: &Shot, words: &Words) -> Option<Shot> {
    let whole = |shot: &Shot| shot.rgb.len() == shot.width as usize * shot.height as usize * 3;
    if (before.width, before.height) != (after.width, after.height) || !whole(before) || !whole(after) {
        return None;
    }
    let plan = Plan::of(before.width, before.height)?;
    let at = busiest(before, after, plan.piece);
    let mut pixels: Vec<Rgb> = vec![theme::GROUND; plan.width as usize * plan.height as usize];
    halves(&mut pixels, &plan, [before, after]);
    for (shot, to) in [before, after].into_iter().zip(plan.cuts) {
        cut_out(&mut pixels, &plan, shot, at, to);
    }
    let pixels = scene::over(&layout(&plan, at, before.width, words), plan.s, (plan.width, plan.height), pixels);
    Some(Shot { width: plan.width, height: plan.height, rgb: pixels.into_iter().flatten().collect() })
}

/// The large picture: each side's half of it.
fn halves(pixels: &mut [Rgb], plan: &Plan, shots: [&Shot; 2]) {
    let [before, after] = shots.map(|shot| shrunk(shot, plan.width, plan.main));
    let wide = plan.width as usize;
    for (y, row) in pixels.chunks_exact_mut(wide).take(plan.main as usize).enumerate() {
        let line = (plan.line_at(y as f32 + 0.5).round().max(0.0) as usize).min(wide);
        let from = y * wide;
        row[..line].copy_from_slice(&before[from..from + line]);
        row[line..].copy_from_slice(&after[from + line..from + wide]);
    }
}

/// The piece of `shot` at `at`, each of its pixels as it is and [`Plan::zoom`] times as large.
fn cut_out(pixels: &mut [Rgb], plan: &Plan, shot: &Shot, at: [u32; 2], to: [u32; 2]) {
    for y in 0..plan.cut[1] {
        for x in 0..plan.cut[0] {
            let from = ((at[1] + y / plan.zoom) * shot.width + at[0] + x / plan.zoom) as usize * 3;
            pixels[((to[1] + y) * plan.width + to[0] + x) as usize] = [shot.rgb[from], shot.rgb[from + 1], shot.rgb[from + 2]];
        }
    }
}

/// `shot` at a size no larger than its own: each pixel is the mean of those it covers.
fn shrunk(shot: &Shot, width: u32, height: u32) -> Vec<Rgb> {
    // For each pixel of a side, the first one it covers and the share it takes of each.
    fn shares(from: u32, to: u32) -> Vec<(usize, Vec<f32>)> {
        let by = f64::from(from) / f64::from(to);
        (0..to)
            .map(|i| {
                let (start, end) = (f64::from(i) * by, (f64::from(i + 1) * by).min(f64::from(from)));
                let first = start as u32;
                let last = (end.ceil() as u32).clamp(first + 1, from);
                let of = |at: u32| ((end.min(f64::from(at + 1)) - start.max(f64::from(at))).max(0.0) / (end - start)) as f32;
                (first as usize, (first..last).map(of).collect())
            })
            .collect()
    }
    let row = shot.width as usize * 3;
    if (shot.width, shot.height) == (width, height) {
        return shot.rgb.chunks_exact(3).map(|p| [p[0], p[1], p[2]]).collect();
    }
    let (across, down) = (shares(shot.width, width), shares(shot.height, height));
    let mut out = Vec::with_capacity(width as usize * height as usize);
    let mut sums = vec![0.0f32; row];
    for (first, parts) in &down {
        sums.fill(0.0);
        for (y, share) in parts.iter().enumerate() {
            let line = &shot.rgb[(first + y) * row..][..row];
            for (sum, &v) in sums.iter_mut().zip(line) {
                *sum += f32::from(v) * share;
            }
        }
        for (first, parts) in &across {
            let mut mean = [0.0f32; 3];
            for (x, share) in parts.iter().enumerate() {
                let pixel = &sums[(first + x) * 3..][..3];
                mean.iter_mut().zip(pixel).for_each(|(m, v)| *m += v * share);
            }
            out.push(mean.map(|m| m.round().clamp(0.0, 255.0) as u8));
        }
    }
    out
}

/// The left top corner of the piece with the most fine detail in both frames: there a change of the picture is seen,
/// and what went through one of them only does not count. Away from the edges, where the title's map and signs are.
fn busiest(before: &Shot, after: &Shot, piece: [u32; 2]) -> [u32; 2] {
    const ACROSS: u32 = 11;
    const DOWN: u32 = 7;
    let detail = |shot: &Shot, [left, top]: [u32; 2]| -> u64 {
        let row = shot.width as usize * 3;
        // The green of a pixel is most of its light. Every other row says as much as all of them.
        let mut sum = 0u64;
        for y in (top..top + piece[1] - 1).step_by(2) {
            let from = y as usize * row + left as usize * 3;
            let (line, under) = (&shot.rgb[from..from + piece[0] as usize * 3], &shot.rgb[from + row..][..piece[0] as usize * 3]);
            for (pixels, below) in line.windows(4).step_by(3).zip(under.chunks_exact(3)) {
                // (Windows of four: the green of this pixel is at 1; the red of the next one stands for its step.)
                sum += u64::from(pixels[1].abs_diff(below[1])) + u64::from(pixels[0].abs_diff(pixels[3]));
            }
        }
        sum
    };
    // The middle of the picture, sideways and down.
    let span = |size: u32, piece: u32, from: f32, to: f32| {
        let (from, to) = ((size as f32 * from) as u32, (size as f32 * to) as u32);
        let to = to.min(size).saturating_sub(piece);
        (from.min(to), to)
    };
    let (x, y) = (span(before.width, piece[0], 0.06, 0.94), span(before.height, piece[1], 0.10, 0.80));
    let place = |(from, to): (u32, u32), i: u32, of: u32| from + (to - from) * i / (of - 1);
    let places = (0..DOWN).flat_map(|j| (0..ACROSS).map(move |i| [place(x, i, ACROSS), place(y, j, DOWN)]));
    let middle = [place(x, ACROSS / 2, ACROSS), place(y, DOWN / 2, DOWN)];
    let away = |at: [u32; 2]| at[0].abs_diff(middle[0]) + at[1].abs_diff(middle[1]);
    // Between equals the one nearest to the middle.
    places.max_by_key(|&at| (detail(before, at).min(detail(after, at)), std::cmp::Reverse(away(at)))).unwrap_or(middle)
}

// ---- What is drawn over the frames -----------------------------------------------------

fn part(text: &str, size: f32, weight: Weight, colour: Rgb, spacing: f32) -> Part {
    Part::Text { text: text.into(), size, weight, colour, spacing }
}

/// A side's name on a slanted plate of `size`, from the edge `x` on: to its right, or to its left.
fn plate(s: &mut Scene, x: f32, y: f32, text: &str, size: f32, after: bool, leftwards: bool) {
    let text = text.to_uppercase();
    let (high, letters) = (size * 1.75, text.chars().count() as f32);
    let wide = letters * size * 0.78 + size * 2.0;
    let from = if leftwards { x - wide } else { x };
    let (fill, ink) = if after { (Fill::solid(theme::GREEN), theme::INK) } else { (Fill::veil(theme::EDGE, 0.86), theme::WHITE) };
    let lean = LEAN * high;
    // Square at the edge it stands on, slanted at the other.
    let points = if leftwards {
        vec![[from + lean, y], [x, y], [x, y + high], [from, y + high]]
    } else {
        vec![[x, y], [from + wide + lean, y], [from + wide, y + high], [x, y + high]]
    };
    s.shape(points, fill);
    let middle = if leftwards { from + (wide + lean) / 2.0 } else { x + (wide + lean / 2.0) / 2.0 };
    s.flow(middle, y + high / 2.0, Align::Center, 0.0, vec![part(&text, size, Weight::Display, ink, size * 0.06)]);
}

/// A side's figures from `x` on, or up to it.
fn figures(s: &mut Scene, x: f32, y: f32, side: &Side, after: bool) {
    let align = if after { Align::Right } else { Align::Left };
    let colour = if after { theme::GREEN } else { theme::WHITE };
    let name = if after { theme::GREEN } else { theme::DIM };
    s.flow(x, y + 38.0, align, 0.0, vec![part(&side.name.to_uppercase(), 25.0, Weight::Bold, name, 2.0)]);
    s.flow(x, y + 114.0, align, 12.0, vec![
        part(&side.fps, 96.0, Weight::Display, colour, 0.0),
        Part::Unit { text: "FPS".into(), size: 32.0, colour: theme::TEXT, beside: 96.0 },
    ]);
    if !side.card.is_empty() {
        s.text(x, y + 198.0, side.card.as_str(), 27.0, Weight::Semibold, theme::TEXT, align);
    }
}

fn heading(s: &mut Scene, x: f32, y: f32, text: &str) {
    s.flow(x, y, Align::Left, 14.0, vec![
        Part::Stroke { height: 24.0, colour: theme::GREEN },
        part(&text.to_uppercase(), 25.0, Weight::Bold, theme::GREEN, 2.0),
    ]);
}

/// What changes: a line each, the ones past [`MOST`] together.
fn changes(s: &mut Scene, y: f32, words: &Words) {
    const X: f32 = COLUMN + 46.0;
    const ROOM: f32 = WIDE - 2.0 * COLUMN - 92.0;
    const PITCH: f32 = 37.0;
    /// Where the values start, one under another.
    const VALUES: f32 = ROOM * 0.42;
    s.flow(X, y + 38.0, Align::Left, 0.0, vec![part(&words.changed.to_uppercase(), 25.0, Weight::Bold, theme::GREEN, 2.0)]);
    let more = words.changes.len() > MOST;
    if more {
        s.text(X + ROOM, y + 38.0, words.more.as_str(), 25.0, Weight::Semibold, theme::DIM, Align::Right);
    }
    // Few of them stand in the middle of the room for four.
    let shown = words.changes.len().min(MOST);
    let first = y + 88.0 + (MOST - shown) as f32 * PITCH * 0.3;
    for (i, change) in words.changes.iter().take(MOST).enumerate() {
        let cut = |text: &str, weight: Weight, colour: Rgb, share: f32| Part::Cut { text: text.into(), size: 27.0, weight, colour, max: ROOM * share };
        let y = first + PITCH * i as f32;
        s.text_max(X, y, change.name.as_str(), 27.0, Weight::Regular, theme::TEXT, VALUES - 24.0);
        s.flow(X + VALUES, y, Align::Left, 14.0, vec![
            cut(&change.before, Weight::Semibold, theme::WHITE, 0.26),
            part("\u{203A}", 30.0, Weight::Bold, theme::GREEN, 0.0),
            cut(&change.after, Weight::Semibold, theme::BRIGHT, 0.26),
        ]);
    }
}

/// Everything over the two frames, in units; `at` is the piece of a frame `wide` pixels across in the cut-outs.
fn layout(plan: &Plan, at: [u32; 2], wide: u32, words: &Words) -> Scene {
    let main = plan.units(plan.main);
    let mut s = Scene::new(WIDE, plan.units(plan.height));

    // The large picture: where the cut-outs are from, the line and the two names.
    let by = WIDE / wide as f32;
    let from: Area = area(at[0] as f32 * by, at[1] as f32 * by, plan.piece[0] as f32 * by, plan.piece[1] as f32 * by);
    s.border(area(from.x - 2.0, from.y - 2.0, from.w + 4.0, from.h + 4.0), 0.0, 6.0, theme::EDGE);
    s.border(from, 0.0, 3.0, theme::GREEN);
    let line = |y: f32, by: f32| [WIDE / 2.0 + LEAN * (main / 2.0 - y) + by, y];
    let stroke = |half: f32| vec![line(0.0, -half), line(0.0, half), line(main, half), line(main, -half)];
    s.shape(stroke(LINE / 2.0 + 2.0), Fill::veil(theme::EDGE, 0.7));
    s.shape(stroke(LINE / 2.0), Fill::solid(theme::GREEN));
    plate(&mut s, 0.0, 34.0, &words.sides[0].name, 40.0, false, false);
    plate(&mut s, WIDE, 34.0, &words.sides[1].name, 40.0, true, true);

    // The band.
    s.shape(vec![[0.0, main], [WIDE, main], [WIDE, main + 3.0], [0.0, main + 3.0]], Fill::solid(theme::GREEN));
    figures(&mut s, MARGIN, main, &words.sides[0], false);
    figures(&mut s, WIDE - MARGIN, main, &words.sides[1], true);
    for x in [COLUMN, WIDE - COLUMN] {
        s.slant(area(x - 1.5, main + 38.0, 3.0, BAND - 70.0), Fill::veil(theme::GREEN, 0.55));
    }
    changes(&mut s, main, words);

    // The cut-outs.
    let over = main + BAND;
    heading(&mut s, MARGIN, over + 24.0, &words.place);
    for (i, [x, y]) in plan.cuts.into_iter().enumerate() {
        let a = area(plan.units(x), plan.units(y), plan.units(plan.cut[0]), plan.units(plan.cut[1]));
        plate(&mut s, a.x, a.y, &words.sides[i].name, 25.0, i == 1, false);
        s.border(a, 0.0, 2.0, if i == 1 { theme::GREEN } else { theme::RIM });
    }

    // The foot.
    let middle = plan.units(plan.height) - FOOT / 2.0;
    s.logo(area(MARGIN, middle - 33.0, 116.0, 66.0));
    s.flow(MARGIN + 142.0, middle - 14.0, Align::Left, 0.0, vec![part("VICTORY SUSPECT", 38.0, Weight::Display, theme::WHITE, 2.0)]);
    s.text(MARGIN + 144.0, middle + 23.0, words.edition.as_str(), 22.0, Weight::Semibold, theme::GREEN, Align::Left);
    s.text(WIDE - MARGIN, middle, words.foot.as_str(), 25.0, Weight::Regular, theme::DIM, Align::Right);
    s
}

#[cfg(test)]
mod tests;
