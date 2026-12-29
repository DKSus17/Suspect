//! `SUSPECT_RADEON_WAIT` (`1`: behind every eighth draw; `<n>`: behind every n-th; unset or `0`: off), for AMD's cards alone: the draws of the power
//! lines wait for each other, and those of the plants a car throws up behind each. Players' RX 7000 cards stopped at them. The lines are the title's
//! one pipeline with conservative rasterization. The picture stays as it is. To leave such programs out: `SUSPECT_LEAVE_OUT`.
//!
//! After `meshdrain.rs` of larp-amd (BoogieWoogie23), Sauce and RYUKI, and Hustler-AMD's `created.rs` (notpyrodonkey), GPL-3.0-or-later. By them a wait
//! behind each draw cost 7 % of the frames on an RX 7900 XT, behind every eighth less than 1 %.
use std::cell::Cell;
use std::sync::OnceLock;

/// The mesh programs of the power lines, in the picture and in the shadows of lamps, and of the plants.
const LINES: [&str; 2] = ["38ad582f523fd7cf", "32c5e0e62380b489"];
const PLANTS: &str = "b09233175cb86373";

fn every(amd: bool, asked: Option<&str>) -> u32 {
    match asked.and_then(|a| a.trim().parse().ok()) {
        Some(1) if amd => 8,
        Some(n) if amd => n,
        _ => 0,
    }
}

/// Whether the draw with the mesh program `mesh` waits, of which `drawn` went since the last wait.
fn waits(every: u32, mesh: &str, drawn: u32) -> bool {
    every != 0 && (mesh == PLANTS || LINES.contains(&mesh) && drawn.is_multiple_of(every))
}

/// Right before a mesh draw with the pipeline `p`, everything for it set.
pub(crate) fn before(list: &crate::host::HostList, p: Option<&crate::pipeline::host::HostPipeline>) {
    static EVERY: OnceLock<u32> = OnceLock::new();
    thread_local! {
        static DRAWN: Cell<u32> = const { Cell::new(0) };
    }
    let every = *EVERY.get_or_init(|| {
        let Ok(asked) = std::env::var("SUSPECT_RADEON_WAIT") else { return 0 };
        let every = every(crate::host::host().is_some_and(|h| h.is_amd()), Some(&asked));
        tracing::info!(every, "SUSPECT_RADEON_WAIT: the draws of the power lines and plants wait for each other");
        every
    });
    if every == 0 {
        return;
    }
    let mut hashes = p.into_iter().flat_map(|p| &p.stages).map(|s| s.shader.hash.as_str());
    let Some(mesh) = hashes.find(|m| *m == PLANTS || LINES.contains(m)) else { return };
    if waits(every, mesh, DRAWN.get()) {
        crate::barriers::shaders_wait(list);
        DRAWN.set(0);
    }
    DRAWN.set(DRAWN.get().wrapping_add(1));
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_lines_and_plants_wait_on_a_radeon_that_is_asked_to() {
        assert_eq!([None, Some("0"), Some("1"), Some("3"), Some("x")].map(|a| every(true, a)), [0, 0, 8, 3, 0]);
        assert_eq!(every(false, Some("1")), 0);
        assert_eq!([0, 1, 2, 3].map(|drawn| waits(3, LINES[1], drawn)), [true, false, false, true]);
        assert!(waits(3, PLANTS, 1) && !waits(3, "b5640b1075483a54", 0) && !waits(0, PLANTS, 0));
    }
}
