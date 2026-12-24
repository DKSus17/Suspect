// SPDX-License-Identifier: GPL-3.0-or-later
//! What each picture mode does with the size of the output: its card says it before it is picked.

use serde::Serialize;
use suspect_settings_core::presets::{apply_picture_mode, size, PICTURE_MODES};
use suspect_settings_core::toml::UnifiedDoc;

#[derive(Serialize, Debug)]
pub struct ModeSize {
    pub mode: &'static str,
    /// The words of `display.resolution`, as it is and with the mode.
    pub now: String,
    pub then: String,
    /// The player chose it, and the mode leaves it.
    pub kept: bool,
}

/// One for each mode that has something to do with the size.
pub fn sizes(doc: &UnifiedDoc) -> Vec<ModeSize> {
    let of = |mode: &'static str| size::size_with(doc, mode).map(|s| ModeSize { mode, now: s.now, then: s.then, kept: s.kept });
    PICTURE_MODES.iter().filter_map(|mode| of(mode.key)).collect()
}

/// The mode picked in F10 during a run with a file of its own, for the player's. A size that the mode only may take away
/// stays: where that run lost it, it is one of the run's changes, which are put in after this.
pub fn apply_from_a_run(doc: &mut UnifiedDoc, mode: &str) {
    let kept: Vec<_> = size::may_take_out(mode).iter().map(|&(section, key)| (section, key, doc.get(section, key).cloned())).collect();
    apply_picture_mode(doc, mode);
    for (section, key, value) in kept {
        super::put(doc, section, key, value.as_ref());
    }
}

#[cfg(test)]
mod tests {
    use super::super::{change, load, path, take_changes, Change};
    use super::*;
    use crate::home::scratch::Scratch;

    /// What the card of a mode says is what picking it does, whatever was picked before.
    #[test]
    fn a_picture_mode_does_with_the_size_what_its_card_says() {
        let s = Scratch::new("settings-picture-size");
        let home = &s.0;
        let doc = || load(&path(home)).unwrap();
        let size = || super::super::find("display.resolution").unwrap().read(&doc());
        let pick = |id: &str, word: &str| change(home, &[Change { id: id.into(), value: Some(word.into()) }]).unwrap();
        for own in ["1920x1080", "3440x1440"] {
            for mode in PICTURE_MODES.iter().map(|m| m.key) {
                pick("suspect.picture_mode", "custom");
                pick("display.resolution", own);
                let said = sizes(&doc()).into_iter().find(|s| s.mode == mode);
                pick("suspect.picture_mode", mode);
                let Some(said) = said else {
                    assert_eq!((mode, size().as_str()), ("ps5-pro", own));
                    continue;
                };
                assert_eq!((said.now.as_str(), said.then, said.kept), (own, size(), size() == own), "{mode}");
                assert_eq!(size(), if mode.contains("1080p") || mode.contains("1440p") { "2560x1440" } else { own }, "{mode}");
                assert_eq!(super::super::find("suspect.picture_mode").unwrap().read(&doc()), mode);
            }
        }
    }

    /// A gentle run has a file of its own: the mode picked in its F10 comes to the player's with the size it had there.
    #[test]
    fn a_mode_picked_in_a_run_of_its_own_brings_the_size_it_had_there() {
        let s = Scratch::new("settings-picture-run");
        let home = &s.0;
        let doc = || load(&path(home)).unwrap();
        let words = || ["suspect.picture_mode", "display.resolution"].map(|id| super::super::find(id).unwrap().read(&doc()));
        let run = |mode: &str, size: &str, f10: &dyn Fn(&mut UnifiedDoc)| {
            let pick = |id: &str, word: &str| Change { id: id.into(), value: Some(word.into()) };
            change(home, &[pick("suspect.picture_mode", mode), pick("display.resolution", size)]).unwrap();
            let before = doc();
            let mut after = before.clone();
            f10(&mut after);
            take_changes(home, &before, &after).unwrap();
            words()
        };
        let series_x = |doc: &mut UnifiedDoc| assert!(suspect_settings_core::presets::apply_picture_mode(doc, "series-x"));
        assert_eq!(run("native-1440p", "2560x1440", &series_x), ["series-x", "match_monitor"], "the size of the mode before goes");
        let and_the_same_size = |doc: &mut UnifiedDoc| {
            series_x(doc);
            doc.set("display", "resolution", "2560x1440");
        };
        assert_eq!(run("native-1440p", "2560x1440", &and_the_same_size), ["series-x", "2560x1440"], "chosen there");
        assert_eq!(run("custom", "1920x1080", &series_x), ["series-x", "1920x1080"]);
        assert_eq!(run("series-s", "3440x1440", &|doc| assert!(suspect_settings_core::presets::apply_picture_mode(doc, "native-1440p"))), ["native-1440p", "2560x1440"]);
    }
}
