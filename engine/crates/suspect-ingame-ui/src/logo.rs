//! The SUSPECT mark, the two-piece S of the web's `assets/s.svg`, drawn with the painter's rectangles: the painter has
//! no picture and no free shape. Each pixel row of the output is worked out from the mark's outline, so its edges are
//! as fine as the screen's pixels at any size. Nothing is allocated.

use suspect_ui::primitives::Rect;
use suspect_ui::theme::Rgba;
use suspect_ui::views::Painter;

/// Cold white: the mark's one colour up to 24 units tall.
pub const INK: Rgba = Rgba::hex(0xF8FAFF);
/// The mark's silver from 32 units up, along its diagonal: white, ice blue, cold white. [`paint_silver`] draws it.
pub const SILVER: [Rgba; 3] = [Rgba::hex(0xFFFFFF), Rgba::hex(0xC1D5EF), INK];
/// The drawing's own size, the SVG's view box; [`paint`] scales it.
pub const WIDE: f32 = 42.0;
pub const HIGH: f32 = 46.0;

/// The upper piece of the S, its curves flattened (`flatten_s.py` over the SVG's path).
const UPPER: [(f32, f32); 41] = [
    (41.00, 4.00), (39.52, 3.01), (37.70, 2.18), (35.58, 1.52), (33.21, 1.06), (30.64, 0.78), (27.93, 0.72),
    (25.12, 0.88), (22.27, 1.26), (19.42, 1.88), (16.63, 2.76), (13.94, 3.90), (11.40, 5.31), (9.07, 7.01),
    (7.00, 9.00), (5.22, 11.31), (4.06, 13.44), (3.48, 15.39), (3.43, 17.16), (3.88, 18.75), (4.77, 20.16),
    (6.07, 21.39), (7.74, 22.44), (9.73, 23.31), (12.00, 24.00), (30.00, 19.00), (20.00, 16.00), (18.82, 15.32),
    (18.25, 14.53), (18.24, 13.66), (18.75, 12.78), (19.73, 11.92), (21.12, 11.13), (22.90, 10.48), (25.00, 10.00),
    (27.00, 9.58), (29.04, 9.33), (31.12, 9.25), (33.30, 9.33), (35.58, 9.58), (38.00, 10.00),
];

/// The lower piece: the same turned half round.
const LOWER: [(f32, f32); UPPER.len()] = {
    let mut turned = UPPER;
    let mut i = 0;
    while i < turned.len() {
        turned[i] = (WIDE - UPPER[i].0, HIGH - UPPER[i].1);
        i += 1;
    }
    turned
};

/// The two pieces, in the drawing's units.
pub const OUTLINES: [&[(f32, f32)]; 2] = [&UPPER, &LOWER];

/// The most pixels a row may have.
const MOST: usize = 640;
/// The lines each pixel row is measured on, and the steps its edges fade in.
const LINES: usize = 4;
const STEPS: f32 = 16.0;

/// Adds the part of each pixel that `from..to` covers, times `share`.
fn cover(row: &mut [f32; MOST], from: f32, to: f32, share: f32) {
    let (from, to) = (from.clamp(0.0, MOST as f32), to.clamp(0.0, MOST as f32));
    let mut x = from;
    while x < to {
        let pixel = x as usize;
        let end = to.min((pixel + 1) as f32);
        if let Some(c) = row.get_mut(pixel) {
            *c += (end - x) * share;
        }
        x = end;
    }
}

/// The spans of the line `y` inside an outline, in the drawing's units.
fn spans(outline: &[(f32, f32)], y: f32, mut span: impl FnMut(f32, f32)) {
    let mut at = [0.0f32; 8];
    let mut n = 0;
    for (i, &(x0, y0)) in outline.iter().enumerate() {
        let (x1, y1) = outline[(i + 1) % outline.len()];
        if (y0 <= y) != (y1 <= y) && n < at.len() {
            at[n] = x0 + (y - y0) / (y1 - y0) * (x1 - x0);
            n += 1;
        }
    }
    at[..n].sort_unstable_by(f32::total_cmp);
    for pair in at[..n].chunks_exact(2) {
        span(pair[0], pair[1]);
    }
}

/// The colour `t` of the way along `stops`.
fn along(stops: [Rgba; 3], t: f32) -> Rgba {
    if t < 0.5 { stops[0].mix_srgb(stops[1], t * 2.0) } else { stops[1].mix_srgb(stops[2], t * 2.0 - 1.0) }
}

/// The logo `high` tall, its left top corner at `x`, `y`.
pub fn paint(p: &mut Painter, x: f32, y: f32, high: f32, color: Rgba) {
    draw(p, x, y, high, [color; 3]);
}

/// The logo in its silver, for 32 units of height and up.
pub fn paint_silver(p: &mut Painter, x: f32, y: f32, high: f32) {
    draw(p, x, y, high, SILVER);
}

/// The logo in `stops`, from its left top corner to its right bottom one.
fn draw(p: &mut Painter, x: f32, y: f32, high: f32, stops: [Rgba; 3]) {
    let s = p.s;
    let (left, top) = ((x * s).round(), (y * s).round());
    let scale = (high * s / HIGH).min(MOST as f32 / WIDE);
    if scale <= 0.0 {
        return;
    }
    let flat = stops[0] == stops[1] && stops[1] == stops[2];
    let (wide, tall) = (WIDE * scale, HIGH * scale);
    let step = STEPS as u8;
    for line in 0..tall.ceil() as usize {
        let mut row = [0.0f32; MOST];
        for k in 0..LINES {
            let y = (line as f32 + (k as f32 + 0.5) / LINES as f32) / scale;
            for outline in OUTLINES {
                spans(outline, y, |a, b| cover(&mut row, a * scale, b * scale, 1.0 / LINES as f32));
            }
        }
        let level = |x: usize| row.get(x).map_or(0, |c| (c * STEPS).round().min(STEPS) as u8);
        let mut start = 0;
        while start < MOST {
            let l = level(start);
            let mut end = start + 1;
            while end < MOST && level(end) == l {
                end += 1;
            }
            if l > 0 {
                let r = Rect::new((left + start as f32) / s, (top + line as f32) / s, (end - start) as f32 / s, 1.0 / s);
                let ink = |at: f32| {
                    let c = along(stops, ((at / wide + line as f32 / tall) * 0.5).clamp(0.0, 1.0));
                    c.with_alpha((u16::from(c.a) * u16::from(l) / u16::from(step)) as u8)
                };
                if flat {
                    p.rect(r, ink(0.0), 0.0);
                } else {
                    let (a, b) = (start as f32, end as f32);
                    p.gradient(r, [ink(a), ink((a + b) * 0.5), ink(b)], 90.0, 0.0);
                }
            }
            start = end;
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn area(outline: &[(f32, f32)]) -> f32 {
        let twice: f32 = (0..outline.len())
            .map(|i| {
                let ((x0, y0), (x1, y1)) = (outline[i], outline[(i + 1) % outline.len()]);
                x0 * y1 - x1 * y0
            })
            .sum();
        twice.abs() * 0.5
    }

    #[test]
    fn the_rows_cover_the_area_of_the_outline() {
        for outline in OUTLINES {
            let (scale, mut sum) = (2.0, 0.0);
            for line in 0..(HIGH * scale).ceil() as usize {
                let mut row = [0.0f32; MOST];
                for k in 0..LINES {
                    let y = (line as f32 + (k as f32 + 0.5) / LINES as f32) / scale;
                    spans(outline, y, |a, b| cover(&mut row, a * scale, b * scale, 1.0 / LINES as f32));
                }
                assert!(row.iter().all(|&c| c <= 1.001));
                sum += row.iter().sum::<f32>() / (scale * scale);
            }
            assert!((sum - area(outline)).abs() < area(outline) * 0.01, "{sum} for {}", area(outline));
        }
    }

    #[test]
    fn the_outlines_stay_inside_the_drawing() {
        for &(x, y) in OUTLINES.into_iter().flatten() {
            assert!((0.0..=WIDE).contains(&x) && (0.0..=HIGH).contains(&y), "{x}, {y}");
        }
    }

    /// The two pieces of the web's S: each as the SVG's path encloses, the lower one the upper turned half round.
    #[test]
    fn the_mark_is_the_two_piece_s_of_the_web() {
        assert_eq!((WIDE, HIGH), (42.0, 46.0));
        for outline in OUTLINES {
            assert!((area(outline) - 462.7).abs() < 1.0, "{}", area(outline));
        }
        for (&(x, y), &(a, b)) in OUTLINES[0].iter().zip(OUTLINES[1]) {
            assert_eq!((WIDE - x, HIGH - y), (a, b));
        }
        assert_eq!(OUTLINES[0][0], (41.0, 4.0));
        assert_eq!(along(SILVER, 0.0), SILVER[0]);
        assert_eq!(along(SILVER, 0.5), SILVER[1]);
        assert_eq!(along(SILVER, 1.0), SILVER[2]);
    }
}
