// SPDX-License-Identifier: GPL-3.0-or-later
//! The graphics options as one short code, the same one that the F10 menu makes and reads
//! (`suspect_settings_core::share`): to give, to look at and to use.

use super::{at, edit, in_use, override_of, path, variables};
use crate::gpu::Pc;
use crate::home::Home;
use crate::tools::snapshots::{self, Difference};
use serde::Serialize;
use std::path::Path;
use suspect_settings_core::offered;
use suspect_settings_core::pipeline::SystemCaps;
use suspect_settings_core::share::{self, Bad, Code};
use suspect_settings_core::toml::UnifiedDoc;

#[derive(Serialize, Debug)]
pub struct Shared {
    pub code: String,
    /// Options whose value no code can hold: one written by hand that the menus do not offer.
    pub left: Vec<String>,
    /// Options that a start variable decides: the game does not use what the code says of them.
    pub fixed: Vec<String>,
}

#[derive(Serialize, Debug)]
pub struct Look {
    pub changes: Vec<Difference>,
    /// Options that stay as they are because of this card.
    pub kept: Vec<String>,
    /// How many options, or words of them, only a newer version knows.
    pub unknown: usize,
}

pub fn make(doc: &UnifiedDoc) -> Shared {
    let made = share::make(doc);
    let names = |of: &mut dyn Iterator<Item = &'static share::Row>| of.map(share::Row::name).collect();
    let fixed = |row: &&share::Row| offered::option(row.section, row.key) && at(row.section, row.key).is_some_and(|def| variables(def).iter().any(|name| override_of(doc, name).is_some()));
    Shared { code: made.code, left: names(&mut made.left.into_iter()), fixed: names(&mut share::ROWS.iter().filter(fixed)) }
}

fn read(text: &str) -> Result<Code, String> {
    match share::read(text) {
        Ok(code) => Ok(code),
        Err(Bad::None) => Err("share_none".into()),
        Err(Bad::Wrong) => Err("share_wrong".into()),
        Err(Bad::Newer) => Err("share_newer".into()),
    }
}

/// What the code in `text` would change in `doc`.
pub fn look(doc: &UnifiedDoc, text: &str, caps: &SystemCaps) -> Result<Look, String> {
    let code = read(text)?;
    let mut then = doc.clone();
    let kept = code.put(&mut then, caps);
    // One that is not offered does nothing by itself: it is written with the others, for the preset to be known by its
    // name, and not told.
    let told = share::changed(doc, &then).into_iter().filter(|(row, ..)| offered::option(row.section, row.key));
    let changes = told.map(|(row, now, then)| Difference { key: row.name(), now, then }).collect();
    Ok(Look { changes, kept: kept.into_iter().map(share::Row::name).collect(), unknown: code.unknown })
}

/// Puts the code in `text` in the file, which is copied first: without a copy nothing changes.
pub fn take(home: &Home, text: &str, caps: &SystemCaps) -> Result<(), String> {
    let code = read(text)?;
    if in_use(&path(home)) {
        return Err("settings_running".into());
    }
    if path(home).is_file() {
        snapshots::make(home, "settings", "")?;
    }
    edit(home, "share", |doc| {
        code.put(doc, caps);
        Ok(())
    })
}

/// What this PC can do. `pc.card` is only ever an NVIDIA one, and without a card the engine is asked as for the best:
/// here another maker's is that card.
pub fn caps(root: &Path, doc: &UnifiedDoc, pc: &Pc, unlocker: bool) -> SystemCaps {
    super::caps(root, doc, pc, unlocker, pc.card.as_ref().or(pc.others.first()))
}

#[cfg(test)]
mod tests {
    use super::super::{diff, fit, load, parse, undo, using, OVERRIDES, TITLE};
    use super::*;
    use crate::gpu::{features, Arch, Card, NVIDIA};
    use crate::home::scratch::Scratch;
    use suspect_settings_core::share::Needs;

    const FILE: &str = "# my notes\n[graphics]\nupscaler = \"dlss\"\nvram_limit = \"60%\"\n\n[suspect]\nmonitor = \"compact\"\n\n[controls.bindings]\nJump = \"Space\"\n\n[overrides]\nSUSPECT_UPSCALER = \"fsr\"\n";

    fn pc(vendor: u32, arch: Arch) -> Pc {
        let card = Card { vendor, arch, vram_mb: 8018, feature_level_12: true, mesh_shaders: true, ray_tracing: if arch.rtx() { 11 } else { 0 }, ..Card::default() };
        let of = |card: &Card| features(Some(card), Some(true));
        if vendor == NVIDIA { Pc { features: of(&card), card: Some(card), ..Pc::default() } } else { Pc { others: vec![card], ..Pc::default() } }
    }
    fn caps_of(pc: &Pc) -> SystemCaps {
        caps(Path::new("nowhere"), &UnifiedDoc::new(), pc, false)
    }
    fn put(home: &Home, text: &str) {
        std::fs::create_dir_all(home.data()).unwrap();
        std::fs::write(path(home), text).unwrap();
    }
    fn bytes(home: &Home) -> Vec<u8> {
        std::fs::read(path(home)).unwrap()
    }
    /// A code that changes this file: another player's options.
    fn code() -> String {
        make(&parse("[graphics]\nupscaler = \"fsr\"\nupscaler_mode = \"balanced\"\nvram_limit = \"80%\"\n[suspect]\ncrowd_density = \"50%\"\n[graphics.game]\nhud_scale = \"125%\"\n")).code
    }

    #[test]
    fn a_look_writes_nothing_and_says_every_change() {
        let doc = parse(FILE);
        let seen = look(&doc, &code(), &caps_of(&pc(NVIDIA, Arch::Ampere))).unwrap();
        let said: Vec<_> = seen.changes.iter().map(|c| (c.key.as_str(), c.now.as_str(), c.then.as_str())).collect();
        for change in [("graphics.upscaler", "dlss", "fsr"), ("graphics.upscaler_mode", "quality", "balanced"), ("suspect.crowd_density", "100%", "50%"), ("graphics.game.hud_scale", "default", "125%")] {
            assert!(said.contains(&change), "{change:?} in {said:?}");
        }
        assert_eq!((said.len(), seen.kept.len(), seen.unknown), (4, 0, 0), "{said:?}");
        assert_eq!(doc.to_toml(), parse(FILE).to_toml());
        assert_eq!(look(&doc, &make(&doc).code, &caps_of(&pc(NVIDIA, Arch::Ampere))).unwrap().changes, []);
    }

    /// A copy of the file as it was, one undo, and nothing else of the file touched.
    #[test]
    fn a_code_is_used_with_two_ways_back() {
        let s = Scratch::new("share");
        let (home, caps) = (&s.0, caps_of(&pc(NVIDIA, Arch::Ampere)));
        put(home, FILE);
        let (was, before) = (bytes(home), load(&path(home)).unwrap());
        take(home, &format!("mira: `{}`", code()), &caps).unwrap();
        let after = load(&path(home)).unwrap();
        assert_eq!(after.get("graphics", "upscaler_mode").and_then(|v| v.as_str()), Some("balanced"));
        assert_eq!(after.get("graphics", "vram_limit"), before.get("graphics", "vram_limit"), "of this PC");
        for section in [OVERRIDES, "controls.bindings"] {
            assert!(after.section(section).eq(before.section(section)), "{section}");
        }
        let copies = snapshots::list(home);
        assert_eq!((copies.len(), copies[0].kind.as_str()), (1, "settings"));
        undo(home).unwrap();
        assert!(diff(&load(&path(home)).unwrap(), &before).is_empty());
        snapshots::restore(home, &copies[0].id).unwrap();
        assert_eq!(bytes(home), was, "the player's comments too");
    }

    #[test]
    fn a_player_without_a_file_yet_can_use_one() {
        let s = Scratch::new("share-first");
        take(&s.0, &code(), &caps_of(&Pc::default())).unwrap();
        assert_eq!(make(&load(&path(&s.0)).unwrap()).code, code());
    }

    #[test]
    fn nothing_is_written_while_a_game_runs_nor_from_a_wrong_code_nor_without_a_copy() {
        let s = Scratch::new("share-refused");
        let (home, caps) = (&s.0, caps_of(&Pc::default()));
        put(home, FILE);
        let was = bytes(home);
        let guard = using(&path(home));
        assert_eq!(take(home, &code(), &caps).unwrap_err(), "settings_running");
        drop(guard);
        let cut = &code()[..code().len() - 1];
        for (text, why) in [("", "share_none"), ("hola", "share_none"), (cut, "share_wrong")] {
            assert_eq!(take(home, text, &caps).unwrap_err(), why, "{text}");
            assert_eq!(look(&parse(FILE), text, &caps).unwrap_err(), why, "{text}");
        }
        assert!(snapshots::list(home).is_empty());
        std::fs::create_dir_all(home.launcher()).unwrap();
        std::fs::write(home.launcher().join("settings-snapshots"), "in the way").unwrap();
        take(home, &code(), &caps).unwrap_err();
        assert_eq!(bytes(home), was);
    }

    /// The options a code leaves on a card are those the window says that card cannot use, by the names it knows.
    #[test]
    fn a_card_keeps_what_the_window_says_it_cannot_use() {
        for pc in [pc(NVIDIA, Arch::Ampere), pc(NVIDIA, Arch::TuringGtx), Pc::default()] {
            let gtx = pc.card.as_ref().is_some_and(|card| !card.arch.rtx());
            for row in share::ROWS {
                // This window's tables have none of the title's own options: only F10 and a code change them.
                if row.section == TITLE {
                    assert!(at(row.section, row.key).is_none(), "{} has its own card test now", row.name());
                    continue;
                }
                let id = row.name();
                assert_eq!(at(row.section, row.key).map(|d| d.id()).as_deref(), Some(id.as_str()), "the window's name for it");
                let lacks = match row.needs {
                    Needs::Rtx if gtx => "rtx",
                    Needs::Rays if gtx => "ray_tracing",
                    _ => "",
                };
                assert_eq!(fit::on_card(&id, &pc), lacks, "{id}");
            }
        }
    }

    /// Without NVIDIA the window has no card of its own to show, and yet the code must not bring DLSS.
    #[test]
    fn another_makers_card_gets_no_dlss() {
        const AMD: u32 = 0x1002;
        let sent = make(&parse("[graphics]\nupscaler = \"dlss\"\nray_reconstruction = true\n")).code;
        let mine = parse("[graphics]\nupscaler = \"xess\"\n");
        let seen = look(&mine, &sent, &caps_of(&pc(AMD, Arch::Unknown))).unwrap();
        assert_eq!((seen.changes, seen.kept), (vec![], vec!["graphics.ray_reconstruction".to_string()]));
    }

    /// The window tells the player who looks at a code that a variable wins over an option on the line of its change, by
    /// the row it has for it (`differences` in ui/settings.js): no option a variable can fix may be without one.
    #[test]
    fn every_option_that_a_variable_fixes_has_a_row_to_say_it() {
        let shown: Vec<String> = super::super::shown().map(|def| def.id()).collect();
        let fixable: Vec<String> = share::ROWS.iter().filter(|row| offered::option(row.section, row.key) && at(row.section, row.key).is_some_and(|def| !variables(def).is_empty())).map(share::Row::name).collect();
        assert!(fixable.len() > 30, "{fixable:?}");
        for name in fixable {
            assert!(shown.contains(&name), "{name}");
        }
        let doc = parse(FILE);
        let changes = look(&doc, &code(), &caps_of(&pc(NVIDIA, Arch::Ampere))).unwrap().changes;
        let by: Vec<_> = super::super::rows(&doc, &Pc::default()).into_iter().filter(|row| changes.iter().any(|change| change.key == row.id)).filter_map(|row| Some((row.id, row.overridden_by?))).collect();
        assert_eq!(by, [("graphics.upscaler".to_string(), "SUSPECT_UPSCALER".to_string())]);
    }

    #[test]
    fn options_that_the_code_cannot_say_are_named() {
        let made = make(&parse("[graphics]\nupscaler = \"dlss\"\n[suspect]\nmonitor_text_scale = \"107%\"\n[graphics.game]\nhud_scale = \"119%\"\n[overrides]\nsuspect_upscaler = \"fsr\"\nSUSPECT_NONE = \"1\"\n"));
        assert_eq!(made.fixed, ["graphics.upscaler", "graphics.ray_reconstruction"], "one variable for both, in any case");
        assert_eq!(made.left, ["graphics.game.hud_scale"]);
    }
}
