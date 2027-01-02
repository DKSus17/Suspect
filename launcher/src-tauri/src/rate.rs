// SPDX-License-Identifier: GPL-3.0-or-later
//! How fast a counter goes and how long the rest takes, by what was measured and nothing else: the mean over the
//! last looks at it (a moving window). Nothing is said before there are enough looks, nor while it stands still:
//! a guess is taken for a promise.

use std::collections::VecDeque;
use std::time::Duration;

/// How many times the counter has to have moved inside the window before its pace says anything.
const MOVES: usize = 3;

pub struct Rate {
    /// Looks older than this are forgotten.
    window: Duration,
    /// The shortest stretch of looks that says anything.
    least: Duration,
    looks: VecDeque<(Duration, u64)>,
}

impl Rate {
    pub fn new(window: Duration, least: Duration) -> Rate {
        Rate { window, least, looks: VecDeque::new() }
    }

    /// A look at the counter, `at` so long after the work began. A counter that went back is another piece of work
    /// and begins anew; what a download already had on disk is where its first look starts, and no speed.
    pub fn look(&mut self, at: Duration, done: u64) {
        if self.looks.back().is_some_and(|&(_, last)| done < last) {
            self.looks.clear();
        }
        self.looks.push_back((at, done));
        while self.looks.front().is_some_and(|&(first, _)| at.saturating_sub(first) > self.window) {
            self.looks.pop_front();
        }
    }

    /// Units a second over the window; `None`: not enough was seen yet, or it stands still.
    pub fn per_second(&self) -> Option<f64> {
        let (&(from, first), &(to, last)) = (self.looks.front()?, self.looks.back()?);
        let moves = self.looks.iter().zip(self.looks.iter().skip(1)).filter(|(a, b)| b.1 > a.1).count();
        let spent = to.saturating_sub(from);
        (moves >= MOVES && spent >= self.least && !spent.is_zero()).then(|| (last - first) as f64 / spent.as_secs_f64())
    }

    /// The seconds the rest of `total` takes at that pace, by the last look.
    pub fn left(&self, total: u64) -> Option<u64> {
        let done = self.looks.back()?.1;
        let pace = self.per_second()?;
        (total >= done).then(|| ((total - done) as f64 / pace).ceil() as u64)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn at(ms: u64) -> Duration {
        Duration::from_millis(ms)
    }

    fn download() -> Rate {
        Rate::new(Duration::from_secs(5), Duration::from_secs(1))
    }

    #[test]
    fn nothing_is_said_before_enough_was_measured() {
        let mut r = download();
        assert_eq!((r.per_second(), r.left(1000)), (None, None), "no look at all");
        r.look(at(0), 0);
        r.look(at(400), 100);
        r.look(at(800), 200);
        assert_eq!((r.per_second(), r.left(1000)), (None, None), "two moves in under a second");
        r.look(at(900), 300);
        assert_eq!(r.per_second(), None, "three moves, but not a second of them yet");
        r.look(at(2000), 500);
        assert_eq!(r.per_second(), Some(250.0));
        assert_eq!(r.left(1000), Some(2));
    }

    /// What a resumed download had on disk is no speed: the first look is where the measure starts.
    #[test]
    fn what_was_already_there_is_not_speed() {
        let mut r = download();
        for (ms, done) in [(100, 50_000_000u64), (600, 50_500_000), (1100, 51_000_000), (1600, 51_500_000)] {
            r.look(at(ms), done);
        }
        assert_eq!(r.per_second(), Some(1_000_000.0));
        assert_eq!(r.left(60_000_000), Some(9), "8.5 s, said as the whole second it ends in");
    }

    /// The mean is of the last five seconds, not of the whole download: a pace that changed is followed.
    #[test]
    fn the_pace_is_that_of_the_window() {
        let mut r = download();
        (0..=50u64).for_each(|n| r.look(at(n * 100), n * 1000));
        assert_eq!(r.per_second(), Some(10_000.0));
        // Ten times slower from now on: after the window has gone by, only the new pace counts.
        (1..=60u64).for_each(|n| r.look(at(5000 + n * 100), 50_000 + n * 100));
        assert_eq!(r.per_second().map(f64::round), Some(1000.0));
        assert_eq!(r.left(56_000 + 3000), Some(3));
    }

    #[test]
    fn a_counter_that_stands_still_says_nothing() {
        let mut r = Rate::new(Duration::from_secs(60), Duration::from_secs(5));
        (0..=20u64).for_each(|n| r.look(at(n * 300), n * 7));
        assert!(r.per_second().is_some() && r.left(1000).is_some());
        // The same number for longer than the window: no pace, and no time left that grows by itself.
        (0..=210u64).for_each(|n| r.look(at(6000 + n * 300), 140));
        assert_eq!((r.per_second(), r.left(1000)), (None, None));
        // It moves again: said once it has been seen to.
        (1..=30u64).for_each(|n| r.look(at(69_000 + n * 300), 140 + n));
        assert!(r.per_second().is_some());
    }

    #[test]
    fn a_counter_that_went_back_begins_anew() {
        let mut r = download();
        (0..=30u64).for_each(|n| r.look(at(n * 100), n * 500));
        assert!(r.per_second().is_some());
        // The next file of the same download.
        r.look(at(3100), 0);
        assert_eq!((r.per_second(), r.left(900)), (None, None));
        (1..=20u64).for_each(|n| r.look(at(3100 + n * 100), n * 300));
        assert_eq!(r.per_second().map(f64::round), Some(3000.0));
    }

    #[test]
    fn no_time_is_left_of_a_total_that_is_not_known() {
        let mut r = download();
        (0..=30u64).for_each(|n| r.look(at(n * 100), 1000 + n * 500));
        assert_eq!(r.left(0), None, "an unknown total");
        assert_eq!(r.left(16_000), Some(0), "all of it is there");
    }
}
