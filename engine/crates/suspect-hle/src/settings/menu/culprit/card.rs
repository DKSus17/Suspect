//! The card at the foot of the picture: what is asked, the buttons that answer and the keys. Cut on the drawer's slant,
//! small enough to leave the picture to be looked at, and without glass, which would soften it.

use suspect_gpu::overlay::suspect::scene::{Align, Area, Block, Fill, LEAN, Part, Scene, Veil, Weight, area};
use suspect_gpu::overlay::suspect::theme;

use super::super::view::{button, heading, lines};

const WIDTH: f32 = 800.0;
/// Where the words start and end: clear of the slanted sides at every height the card may have.
const WORDS: [f32; 2] = [112.0, 700.0];
const TITLE: f32 = 56.0;
const ABOUT: f32 = 76.0;
const PITCH: f32 = 20.0;
const SIZE: f32 = 14.5;
const MOST_LINES: usize = 5;
const BUTTON: f32 = 38.0;
/// The keys' line and what is under it.
const FOOT: f32 = 40.0;

#[derive(Default)]
pub(super) struct Card {
    pub heading: &'static str,
    /// Which question it is.
    pub count: String,
    pub title: String,
    pub about: String,
    pub buttons: Vec<&'static str>,
    pub at: usize,
    pub hints: Vec<(&'static str, &'static str)>,
}

/// The card, and where its buttons are on it.
pub(super) fn draw(c: &Card) -> (Scene, Vec<Area>) {
    let [from, to] = WORDS;
    let said = lines(&c.about, to - from, SIZE).clamp(1, MOST_LINES) as f32 * PITCH;
    let buttons = ABOUT + said + 12.0;
    let foot = if c.buttons.is_empty() { ABOUT + said } else { buttons + BUTTON };
    let high = foot + if c.hints.is_empty() { 14.0 } else { FOOT };

    let mut s = Scene::new(WIDTH, high);
    s.at = Some([0.5, 0.95]);
    let lean = LEAN * high;
    let side = |x: f32, y: f32| [x + lean * (1.0 - y / high), y];
    let (left, right) = (0.0, WIDTH - lean);
    let corners = vec![side(left, 0.0), side(right, 0.0), side(right, high), side(left, high)];
    s.outline = corners.clone();
    s.veil = Some(Veil { x: [0.0, WIDTH], opacity: [0.94, 0.90] });
    s.line(corners.iter().copied().chain([corners[0]]).collect(), 1.0, theme::RIM);
    s.shape(vec![side(left, 0.0), side(left + 4.0, 0.0), side(left + 4.0, high), side(left, high)], Fill::falling(theme::GREEN, 1.0, 0.35));

    heading(&mut s, from, 24.0, c.heading);
    s.text(to, 24.0, c.count.as_str(), 13.0, Weight::Semibold, theme::DIM, Align::Right);
    s.text_max(from, TITLE, c.title.as_str(), 23.0, Weight::Display, theme::WHITE, to - from);
    let about = Block::Words { text: c.about.clone(), size: SIZE, weight: Weight::Regular, colour: theme::TEXT, lines: MOST_LINES };
    s.stack(area(from, ABOUT, to - from, said), PITCH, vec![about]);

    let areas = areas(buttons, c.buttons.len());
    for (i, (text, &a)) in c.buttons.iter().zip(&areas).enumerate() {
        button(&mut s, a, text, c.at == i, true, false);
    }
    let run = |&(key, what): &(&'static str, &'static str)| {
        vec![Part::Key { text: key.into(), size: 12.0 }, Part::Text { text: what.into(), size: 12.5, weight: Weight::Regular, colour: theme::TEXT, spacing: 0.0 }]
    };
    if !c.hints.is_empty() {
        s.stack(area(from, high - 30.0, to - from, 26.0), 22.0, vec![Block::Runs { runs: c.hints.iter().map(run).collect(), gap: 16.0 }]);
    }
    (s, areas)
}

/// `of` buttons side by side at `y`.
fn areas(y: f32, of: usize) -> Vec<Area> {
    const GAP: f32 = 12.0;
    let [from, to] = WORDS;
    let wide = (to - from - GAP * (of.max(1) - 1) as f32) / of.max(1) as f32;
    (0..of).map(|i| area(from + (wide + GAP) * i as f32, y, wide, BUTTON)).collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Whatever it says, everything stays between the two slanted sides.
    #[test]
    fn the_words_and_the_buttons_stay_on_the_card() {
        for (about, buttons) in [("Short.".to_owned(), 0), ("words and ".repeat(12), 3), ("words and ".repeat(80), 2)] {
            let card = Card { about, buttons: vec!["Yes"; buttons], hints: vec![("Esc", "stop")], ..Card::default() };
            let (scene, areas) = draw(&card);
            let lean = LEAN * scene.height;
            let left = |y: f32| lean * (1.0 - y / scene.height);
            let right = |y: f32| scene.width - lean + left(y);
            assert!(left(0.0) + 6.0 < WORDS[0] && WORDS[1] < right(scene.height), "{}", scene.height);
            assert_eq!(areas.len(), buttons);
            for a in &areas {
                assert!(a.x > left(a.y) && a.x + a.w < right(a.y + a.h) && a.y + a.h + 24.0 < scene.height, "{a:?}");
            }
            assert!(areas.windows(2).all(|a| a[0].x + a[0].w < a[1].x));
            assert!(scene.height < 270.0, "it leaves the picture to be seen: {}", scene.height);
        }
    }
}
