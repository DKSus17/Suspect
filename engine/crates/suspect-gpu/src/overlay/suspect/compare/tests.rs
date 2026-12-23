use super::*;

fn shot(width: u32, height: u32, pixel: impl Fn(u32, u32) -> Rgb) -> Shot {
    let rgb = (0..height).flat_map(|y| (0..width).map(move |x| (x, y))).flat_map(|(x, y)| pixel(x, y)).collect();
    Shot { width, height, rgb }
}

fn words(changes: usize) -> Words {
    let side = |name: &str, fps: &str| Side { name: name.into(), fps: fps.into(), card: format!("{fps} ms") };
    let change = |i| Change { name: format!("option {i}"), before: format!("old {i}"), after: format!("new {i}") };
    Words {
        sides: [side("Before", "71"), side("After", "58")],
        changed: "What changes".into(),
        changes: (0..changes).map(change).collect(),
        more: "+2 more".into(),
        place: "The same place".into(),
        foot: "Two seconds here".into(),
        edition: "Edition".into(),
    }
}

fn pixel(shot: &Shot, x: u32, y: u32) -> Rgb {
    let at = (y * shot.width + x) as usize * 3;
    [shot.rgb[at], shot.rgb[at + 1], shot.rgb[at + 2]]
}

const RED: Rgb = [200, 30, 30];
const BLUE: Rgb = [30, 30, 200];

/// The screens the game is played at: a deck's, the usual ones, wide and very wide.
const SCREENS: [(u32, u32); 7] = [(1280, 800), (1920, 1080), (2560, 1440), (3440, 1440), (3840, 2160), (5120, 1440), (1024, 768)];

#[test]
fn each_half_and_each_cut_out_is_from_its_own_frame() {
    for (width, height) in SCREENS {
        let made = compose(&shot(width, height, |_, _| RED), &shot(width, height, |_, _| BLUE), &words(2)).unwrap();
        let plan = Plan::of(width, height).unwrap();
        assert_eq!((made.width, made.height), (plan.width, plan.height));
        assert_eq!(made.rgb.len(), (made.width * made.height * 3) as usize);
        assert_eq!((made.width, plan.main), (width.min(1920), (height as f32 * width.min(1920) as f32 / width as f32) as u32));
        // Both sides of the line, at the top, the middle and the bottom of the large picture.
        for share in [0.3f32, 0.5, 0.95] {
            let y = plan.main as f32 * share;
            let line = plan.line_at(y);
            let away = 24.0 * plan.s;
            let sides = [(line - away, RED), (line + away, BLUE), (2.0, RED), (plan.width as f32 - 3.0, BLUE)];
            for (x, colour) in sides {
                assert_eq!(pixel(&made, x as u32, y as u32), colour, "{width}x{height} at {x}, {y}");
            }
        }
        for (at, colour) in plan.cuts.into_iter().zip([RED, BLUE]) {
            for (x, y) in [(plan.cut[0] / 2, plan.cut[1] / 2), (plan.cut[0] - 6, plan.cut[1] - 6), (6, plan.cut[1] - 6)] {
                assert_eq!(pixel(&made, at[0] + x, at[1] + y), colour, "{width}x{height}: the cut-out at {at:?}, {x} {y}");
            }
        }
    }
}

/// Nothing goes past the picture, and the two cut-outs neither touch nor leave their margins.
#[test]
fn everything_fits_at_every_size() {
    for (width, height) in SCREENS {
        let plan = Plan::of(width, height).unwrap();
        let [left, right] = plan.cuts;
        assert!(left[0] + plan.cut[0] < right[0], "{width}x{height}: the cut-outs touch");
        assert!(right[0] + plan.cut[0] < plan.width && left[1] + plan.cut[1] < plan.height);
        assert_eq!(plan.cut, plan.piece.map(|side| side * plan.zoom), "whole pixels only");
        assert!(plan.piece[0] <= width && plan.piece[1] <= height / 2);
        // The line leaves the picture neither to the left nor to the right.
        for y in [0.0, plan.main as f32] {
            assert!((0.0..plan.width as f32).contains(&plan.line_at(y)), "{width}x{height}");
        }
    }
}

#[test]
fn a_piece_of_the_frame_is_shown_pixel_for_pixel() {
    // A different colour for each pixel of a small area, so that a shift of one is seen.
    let fine = |x: u32, y: u32| [(x % 251) as u8, (y % 241) as u8, ((x * 7 + y * 13) % 239) as u8];
    for (width, height, zoom) in [(1920, 1080, 2), (2560, 1440, 2), (3840, 2160, 1)] {
        let frame = shot(width, height, fine);
        let plan = Plan::of(width, height).unwrap();
        assert_eq!((plan.zoom, zoom_of(width)), (zoom, zoom));
        let at = [100, 60];
        let mut pixels = vec![[0; 3]; (plan.width * plan.height) as usize];
        cut_out(&mut pixels, &plan, &frame, at, plan.cuts[1]);
        for (x, y) in [(0, 0), (1, 0), (plan.cut[0] - 1, plan.cut[1] - 1), (301, 77)] {
            let [left, top] = plan.cuts[1];
            let made = pixels[((top + y) * plan.width + left + x) as usize];
            assert_eq!(made, fine(at[0] + x / zoom, at[1] + y / zoom), "{width}x{height} at {x} {y}");
        }
        assert_eq!(pixels[((plan.cuts[1][1] - 1) * plan.width + plan.cuts[1][0]) as usize], [0; 3], "nothing over it");
    }
}

#[test]
fn a_smaller_picture_is_the_mean_of_what_it_covers() {
    // Columns of 0 and 200 become an even 100, at half the size; the size of the frame itself is a copy.
    let columns = shot(64, 32, |x, _| if x % 2 == 0 { [0; 3] } else { [200; 3] });
    assert!(shrunk(&columns, 32, 16).iter().all(|&p| p == [100; 3]));
    assert_eq!(shrunk(&columns, 64, 32).into_flattened(), columns.rgb);
    // Three to two: each takes one whole pixel and half of the middle one.
    let three = Shot { width: 3, height: 1, rgb: vec![0, 0, 0, 90, 90, 90, 240, 240, 240] };
    assert_eq!(shrunk(&three, 2, 1), [[30; 3], [190; 3]]);
    // An even colour stays what it is at any ratio.
    assert!(shrunk(&shot(997, 331, |_, _| RED), 640, 213).iter().all(|&p| p == RED));
}

/// The place with the most detail in both: what one frame alone has, such as a car that went by, does not count.
#[test]
fn the_piece_is_where_both_frames_have_detail() {
    let (width, height) = (1920, 1080);
    let within = |x: u32, y: u32, [left, top]: [u32; 2]| (left..left + 380).contains(&x) && (top..top + 220).contains(&y);
    let checks = |x: u32, y: u32| if (x / 2 + y / 2) % 2 == 0 { [20; 3] } else { [230; 3] };
    let (both, one) = ([1200, 500], [300, 300]);
    let frame = |places: Vec<[u32; 2]>| shot(width, height, move |x, y| if places.iter().any(|&p| within(x, y, p)) { checks(x, y) } else { [90; 3] });
    let piece = Plan::of(width, height).unwrap().piece;
    let at = busiest(&frame(vec![both]), &frame(vec![one, both]), piece);
    let covers = |at: [u32; 2], place: [u32; 2]| at[0] < place[0] + 380 && place[0] < at[0] + piece[0] && at[1] < place[1] + 220 && place[1] < at[1] + piece[1];
    assert!(covers(at, both) && !covers(at, one), "{at:?}");
    // With nothing to choose by, the middle; and always inside the frame.
    let even = shot(width, height, |_, _| RED);
    let at = busiest(&even, &even, piece);
    assert!(at[0].abs_diff((width - piece[0]) / 2) < 60 && at[1] < height - piece[1], "{at:?}");
}

#[test]
fn what_cannot_be_put_together_makes_no_picture() {
    let (small, large) = (shot(1280, 720, |_, _| RED), shot(1920, 1080, |_, _| BLUE));
    assert!(compose(&small, &large, &words(1)).is_none(), "two sizes");
    let mut short = large.clone();
    short.rgb.pop();
    assert!(compose(&large, &short, &words(1)).is_none(), "a buffer that is short");
    let tiny = shot(320, 180, |_, _| RED);
    assert!(compose(&tiny, &tiny, &words(1)).is_none(), "too small to be read");
    let none = Shot { width: 0, height: 0, rgb: Vec::new() };
    assert!(compose(&none, &none, &words(1)).is_none());
}

#[test]
fn both_sides_figures_and_every_change_are_named() {
    let plan = Plan::of(2560, 1440).unwrap();
    let said = |changes: usize| layout(&plan, [300, 300], 2560, &words(changes)).texts();
    let few = said(2);
    for text in ["BEFORE", "AFTER", "71", "58", "71 ms", "58 ms", "FPS", "WHAT CHANGES", "option 0", "old 0", "new 0", "option 1", "THE SAME PLACE", "Two seconds here", "VICTORY SUSPECT", "Edition"] {
        assert!(few.contains(text), "{text} is missing: {few}");
    }
    assert!(!few.contains("+2 more"));
    // Past four, the rest are counted.
    let many = said(MOST + 2);
    assert!(many.contains("option 3") && !many.contains("option 4") && many.contains("+2 more"), "{many}");
    // The card's time is left out where the card gave none.
    let mut quiet = words(1);
    quiet.sides[0].card.clear();
    assert!(!layout(&plan, [0, 0], 2560, &quiet).texts().contains("71 ms"));
}
