// SPDX-License-Identifier: GPL-3.0-or-later
//! What is looked at before PLAY, from facts read on this PC alone. Only what cannot work stops a
//! start: the game already runs, there is no card the engine that is to start can run on (the Classic
//! engine: one of NVIDIA's; Suspect Native: any card that can do what it asks), no engine, or the
//! game folder lacks a file the game cannot start without. The rest is said and the player decides.

use crate::engine::Installed;
use crate::gpu::{Arch, Pc};
use serde::Serialize;
use std::path::Path;

pub const LOW_FREE_RAM_MB: u64 = 6 * 1024;
/// What the game takes of RAM and page file together. With less left, Windows has to make the page file larger
/// while it plays, and where it may not the game ends (0x80000003). Measured with engine 2.0.0 on a PC with 16 GB,
/// the game alone in runs of two minutes and a half in the world: at most 17.4 to 18.3 GB in eight of them with
/// the memory mode on "auto", 17.8 to 18.9 GB in five with it "on". So the mode does not lower this limit: a single
/// earlier reading of 12.5 GB with it was not seen again.
pub const GAME_COMMIT_MB: u64 = 18 * 1024;
pub const LOW_DISK_GB: u64 = 10;
/// `data\ttdb\graphics\ttdb_graphics.ttpf` of the game build the engine runs (1.0.2.1).
pub const TTPF_BYTES: u64 = 34_411_776;
/// Beside the game's program: the libraries it imports that neither Windows nor the engine has, and
/// the manifest with its id. Without them it closes a few seconds after the start (0x80000003).
pub const GAME_FILES: [&str; 5] = ["Bink2Scarlett.dll", "libHttpClient.GDK.dll", "XboxBvhBuilder.dll", "amd_fidelityfx_loader_xbox.dll", "MicrosoftGame.Config"];

/// `level`: "ok", "info", "warn" or "block".
#[derive(Serialize, Clone, Debug, PartialEq)]
pub struct Check {
    pub code: &'static str,
    pub level: &'static str,
    /// What the text names: a number, or file names.
    pub value: String,
    /// The number that one is set against, where the text names both.
    pub of: String,
}

pub struct Facts<'a> {
    pub pc: &'a Pc,
    /// `engine::running_game`.
    pub running: &'static str,
    pub game_dir: &'a str,
    pub engine: Option<&'a Installed>,
    /// `None`: the engine has no preparation of its own, it makes its shaders as it starts.
    pub prepared: Option<bool>,
    pub free_disk_gb: Option<u64>,
    /// NVIDIA's files the version lacks.
    pub nvidia_missing: usize,
    /// The engine's value in NVIDIA's driver profile: there or not, None when it could not be read.
    pub driver_profile: Option<bool>,
}

/// The checks for a start with the Classic engine.
#[cfg(test)]
pub fn checks(f: &Facts) -> Vec<Check> {
    checks_for(f, false)
}

/// The checks for a start with one engine: Suspect Native (`native`) or the Classic one. Each is asked about its own
/// card ([`Pc::card_for`]) and stopped by its own answer alone ([`Pc::verdict_for`]): a PC without an NVIDIA card is
/// told so for the Classic engine, and nothing of the kind for Native.
///
/// The card's line for Native: "gpu" when it runs, else the reason as its code, with the card's name: `no_gpu`,
/// `no_dx12`, `no_mesh_shaders`, `gpu_old`, `sm_old`, `driver_old` (`gpu::native_verdict`). For the Classic engine
/// it is as before, "gpu", "no_nvidia" or "gpu_old"; `pc.features.classic` has its reason. A card Classic runs on
/// without the ray tracing its picture needs has "no_ray_tracing", with Native in use too: Classic may be got from there.
pub fn checks_for(f: &Facts, native: bool) -> Vec<Check> {
    let mut out = Vec::new();
    let mut say = |code, level, value: String| out.push(Check { code, level, value, of: String::new() });
    let none = String::new;
    match f.running {
        "suspect" => say("running", "block", none()),
        "other" => say("other_running", "warn", none()),
        _ => {}
    }
    let card = f.pc.card_for(native);
    let name = || card.map(|c| c.name.clone()).unwrap_or_default();
    match f.pc.verdict_for(native) {
        "ok" => say("gpu", "ok", name()),
        why if native => say(why, "block", name()),
        "no_nvidia" | "no_gpu" => say("no_nvidia", "block", none()),
        _ => say("gpu_old", "block", name()),
    }
    // Below DXR 1.1 (every GTX 16) Classic leaves out what its light indoors is made with, and no option brings it back
    // (`engine/crates/suspect-gpu/src/rt.rs`); Native runs there with ray tracing off. Advice, never a stop. Native is asked
    // about this very card: its own may be another one of the PC.
    if let Some(c) = f.pc.card.as_ref().filter(|c| f.pc.features.classic == "ok" && c.ray_tracing < 11 && crate::gpu::native_verdict(Some(*c)) == "ok") {
        say("no_ray_tracing", "warn", c.name.clone());
    }
    let dir = Path::new(f.game_dir);
    if crate::home::game_folder_ok(dir) {
        let ttpf = std::fs::metadata(dir.join("data").join("ttdb").join("graphics").join("ttdb_graphics.ttpf")).ok().map(|m| m.len());
        let lacking: Vec<&str> = GAME_FILES.into_iter().filter(|f| !dir.join(f).is_file()).collect();
        if !lacking.is_empty() {
            say("game_files", "block", lacking.join(", "));
        } else if ttpf != Some(TTPF_BYTES) {
            say("game_build", "warn", none());
        } else if !dir.join("appdata0.rpf").is_file() {
            say("game_files", "warn", "appdata0.rpf".into());
        } else {
            say("folder", "ok", none());
        }
    } else {
        say("folder", "block", none());
    }
    match f.engine {
        None => say("no_engine", "block", none()),
        Some(e) if !e.missing.is_empty() => say("engine_files", "warn", e.missing.join(", ")),
        Some(_) => match f.prepared {
            Some(true) => say("prepared", "ok", none()),
            Some(false) => say("will_prepare", "info", none()),
            None => {}
        },
    }
    if f.engine.is_some() && f.pc.features.dlss && f.nvidia_missing > 0 {
        say("nvidia_files", "info", f.nvidia_missing.to_string());
    }
    if let Some(set) = f.driver_profile {
        say("driver_profile", if set { "ok" } else { "warn" }, none());
    }
    if let Some(gb) = f.free_disk_gb {
        say("disk", if gb >= LOW_DISK_GB { "ok" } else { "warn" }, gb.to_string());
    }
    // One line for the memory: that there is not enough for the game says more than how much RAM is free.
    let short = f.pc.free_ram_mb > 0 && f.pc.commit_free_mb < GAME_COMMIT_MB;
    if f.pc.free_ram_mb > 0 && !short {
        say("ram", if f.pc.free_ram_mb < LOW_FREE_RAM_MB { "warn" } else { "ok" }, (f.pc.free_ram_mb / 1024).to_string());
    }
    if let Some(c) = card.filter(|c| c.budget_mb > 0 && c.budget_mb * 100 < c.vram_mb * 75) {
        say("vram_taken", "warn", c.budget_mb.to_string());
    }
    // What Suspect Native says of its card itself and goes on with. Never more than a warning.
    if let Some(c) = card.filter(|_| native && f.pc.features.native == "ok") {
        // It copies what the processor writes to the card instead, which is slower (Darner, `render/card.rs`, `make`).
        // (Before Windows 11 24H2 its Direct3D cannot say, and "no" there is not of the card's firmware.)
        let build = f.pc.windows.split('.').next().and_then(|b| b.parse::<u32>().ok()).unwrap_or(0);
        // Only who has it off, on a card that has it, is sent to the BIOS: NVIDIA's have it from RTX 30 on.
        let rebar = match c.window_mb {
            // (In the processor there is nothing to turn on: it shares the PC's memory.)
            _ if c.integrated => None,
            _ if c.rebar => Some(("rebar", "ok")),
            _ if build < crate::gpu::WINDOWS_24H2 => None,
            Some(mb) if mb > 256 => Some(("rebar_unoffered", "info")),
            _ if matches!(c.arch, Arch::TuringGtx | Arch::Turing) => Some(("rebar_none", "info")),
            Some(256) => Some(("no_rebar", "warn")),
            // (Less is another of the card's ranges: its window was not found among them.)
            _ => Some(("rebar_unknown", "info")),
        };
        if let Some((code, level)) = rebar {
            say(code, level, c.name.clone());
        }
        if let Some((floor, false)) = crate::gpu::driver_floor(c) {
            out.push(Check { code: "driver_old", level: "warn", value: c.driver.clone(), of: floor.into() });
        }
    }
    // A processor that fails by itself looks like a fault of the game. Never more than a warning.
    if crate::gpu::old_microcode(f.pc) {
        out.push(Check { code: "microcode", level: "warn", value: format!("0x{:X}", f.pc.microcode), of: format!("0x{:X}", crate::gpu::MICROCODE_FIXED) });
    }
    // Never more than a warning: a page file that Windows manages grows, and what is free changes until the start.
    if short {
        out.push(Check { code: "commit", level: "warn", value: (f.pc.commit_free_mb / 1024).to_string(), of: (GAME_COMMIT_MB / 1024).to_string() });
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::gpu::{features, verdicts, Card, AMD, NVIDIA};

    fn pc() -> Pc {
        let card = Card { name: "RTX".into(), vendor: NVIDIA, arch: Arch::Ampere, vram_mb: 8018, budget_mb: 7250, feature_level_12: true, mesh_shaders: true, ray_tracing: 11, ..Card::default() };
        Pc { features: features(Some(&card), Some(true)), card: Some(card), free_ram_mb: 16_000, commit_free_mb: 20_000, ..Pc::default() }
    }
    fn level(f: &Facts, code: &str) -> Option<&'static str> {
        checks(f).iter().find(|c| c.code == code).map(|c| c.level)
    }

    #[test]
    fn should_stop_only_for_what_cannot_work() {
        let (good, none) = (pc(), Pc { features: features(None, None), ..Pc::default() });
        let engine = Installed { tag: "v1".into(), ..Installed::default() };
        let base = Facts { pc: &good, running: "", game_dir: "", engine: Some(&engine), prepared: Some(false), free_disk_gb: Some(3), nvidia_missing: 10, driver_profile: None };
        assert_eq!((level(&base, "folder"), level(&base, "gpu"), level(&base, "disk")), (Some("block"), Some("ok"), Some("warn")));
        assert_eq!((level(&base, "will_prepare"), level(&base, "nvidia_files")), (Some("info"), Some("info")));
        assert_eq!(level(&Facts { running: "suspect", ..base }, "running"), Some("block"));
        let base = Facts { pc: &none, running: "other", game_dir: "", engine: None, prepared: Some(false), free_disk_gb: None, nvidia_missing: 0, driver_profile: None };
        assert_eq!((level(&base, "no_nvidia"), level(&base, "no_engine"), level(&base, "other_running")), (Some("block"), Some("block"), Some("warn")));
    }

    /// Each engine is asked about its own card. Simulated cards: no AMD or Intel one was read on a real PC.
    #[test]
    fn should_stop_native_only_for_what_native_lacks_and_classic_only_for_what_classic_lacks() {
        const CARD: [&str; 10] = ["gpu", "no_nvidia", "gpu_old", "no_gpu", "no_dx12", "no_mesh_shaders", "sm_old", "driver_old", "no_rebar", "vram_taken"];
        let name = "AMD Radeon RX 7800 XT";
        let amd = Card { name: name.into(), vendor: AMD, vram_mb: 16_384, budget_mb: 15_000, driver: "25.6.1".into(), driver_windows: "32.0.21013.1000".into(), feature_level_12: true, mesh_shaders: true, ray_tracing: 11, sm: 0x68, binding_tier: 3, tiled_tier: 3, enhanced_barriers: Some(true), rebar: true, ..Card::default() };
        let on = |card: Option<Card>| Pc { features: verdicts(None, card.as_ref(), None), others: card.iter().cloned().collect(), native_card: card, free_ram_mb: 16_000, commit_free_mb: 20_000, windows: "26100.1".into(), ..Pc::default() };
        fn facts(pc: &Pc) -> Facts<'_> {
            Facts { pc, running: "", game_dir: "", engine: None, prepared: None, free_disk_gb: None, nvidia_missing: 0, driver_profile: None }
        }
        let said = |p: &Pc, native: bool| checks_for(&facts(p), native).into_iter().filter(|c| CARD.contains(&c.code)).map(|c| (c.code, c.level, c.value, c.of)).collect::<Vec<_>>();
        let line = |code, level, value: &str, of: &str| (code, level, value.to_string(), of.to_string());

        // A PC with an AMD card alone: Native starts, the Classic engine says what it is for.
        let p = on(Some(amd.clone()));
        assert_eq!(said(&p, true), [line("gpu", "ok", name, "")]);
        assert_eq!(said(&p, false), [line("no_nvidia", "block", "", "")]);
        assert_eq!(checks(&facts(&p)), checks_for(&facts(&p), false));

        // What Native goes on without is said and stops nothing: Resizable BAR, a driver older than the one known, a card others hold.
        let p = on(Some(Card { rebar: false, window_mb: Some(256), driver: "25.5.1".into(), driver_windows: "32.0.21013.999".into(), budget_mb: 5000, ..amd.clone() }));
        assert_eq!(said(&p, true), [line("gpu", "ok", name, ""), line("vram_taken", "warn", "5000", ""), line("no_rebar", "warn", name, ""), line("driver_old", "warn", "25.5.1", "25.6.1 (32.0.21013.1000)")]);
        assert_eq!(said(&p, false), [line("no_nvidia", "block", "", "")], "none of it is the Classic engine's to say");

        // What Native cannot do without is its reason, by name.
        for (lacking, why) in [(Card { mesh_shaders: false, ..amd.clone() }, "no_mesh_shaders"), (Card { feature_level_12: false, ..amd.clone() }, "no_dx12"), (Card { binding_tier: 2, ..amd.clone() }, "gpu_old"), (Card { sm: 0x65, ..amd.clone() }, "sm_old"), (Card { enhanced_barriers: Some(false), rebar: false, ..amd.clone() }, "driver_old")] {
            assert_eq!(said(&on(Some(lacking)), true), [line(why, "block", name, "")], "{why}");
        }
        assert_eq!((said(&on(None), true), said(&on(None), false)), (vec![line("no_gpu", "block", "", "")], vec![line("no_nvidia", "block", "", "")]));

        // An NVIDIA card both run on: one line each, and what stops Native does not stop the Classic engine.
        let rtx = Card { name: "RTX".into(), vendor: NVIDIA, arch: Arch::Ampere, vram_mb: 8018, budget_mb: 7250, ..amd.clone() };
        let both = |card: &Card| Pc { features: features(Some(card), Some(true)), card: Some(card.clone()), native_card: Some(card.clone()), ..Pc::default() };
        assert_eq!((said(&both(&rtx), true), said(&both(&rtx), false)), (vec![line("gpu", "ok", "RTX", "")], vec![line("gpu", "ok", "RTX", "")]));
        let old_windows = Card { enhanced_barriers: Some(false), ..rtx.clone() };
        assert_eq!((said(&both(&old_windows), true), said(&both(&old_windows), false)), (vec![line("driver_old", "block", "RTX", "")], vec![line("gpu", "ok", "RTX", "")]));
        let gtx10 = Card { arch: Arch::Older, mesh_shaders: false, ..rtx };
        assert_eq!((said(&both(&gtx10), true), said(&both(&gtx10), false)), (vec![line("no_mesh_shaders", "block", "RTX", "")], vec![line("gpu_old", "block", "RTX", "")]));
    }

    /// Nobody is sent to the BIOS for what is on already, for what the card never had, or for what is not known.
    #[test]
    fn should_say_resizable_bar_is_off_only_where_it_is_known_to_be() {
        let said = |card: Card, windows: &str| {
            let card = Card { name: "Card".into(), feature_level_12: true, mesh_shaders: true, sm: 0x68, binding_tier: 3, tiled_tier: 3, enhanced_barriers: Some(true), ..card };
            let p = Pc { features: verdicts(None, Some(&card), None), native_card: Some(card), windows: windows.into(), ..Pc::default() };
            let f = Facts { pc: &p, running: "", game_dir: "", engine: None, prepared: None, free_disk_gb: None, nvidia_missing: 0, driver_profile: None };
            checks_for(&f, true).into_iter().find(|c| c.code.contains("rebar")).map(|c| (c.code, c.level, c.value))
        };
        let line = |code, level| Some((code, level, "Card".to_string()));
        let nvidia = |arch: Arch, window_mb: Option<u64>| Card { vendor: NVIDIA, arch, window_mb, ..Card::default() };
        let amd = |window_mb: Option<u64>| Card { vendor: AMD, window_mb, ..Card::default() };
        assert_eq!(said(Card { rebar: true, ..amd(None) }, "26100.1"), line("rebar", "ok"));
        for card in [nvidia(Arch::Ampere, Some(8192)), nvidia(Arch::Turing, Some(8192)), amd(Some(16_384))] {
            assert_eq!(said(card, "26100.1"), line("rebar_unoffered", "info"));
        }
        for card in [nvidia(Arch::Ampere, Some(256)), amd(Some(256))] {
            assert_eq!(said(card, "26100.1"), line("no_rebar", "warn"));
        }
        for card in [nvidia(Arch::TuringGtx, Some(256)), nvidia(Arch::Turing, None)] {
            assert_eq!(said(card, "26100.1"), line("rebar_none", "info"));
        }
        for card in [amd(None), amd(Some(32)), nvidia(Arch::Ampere, Some(16))] {
            assert_eq!(said(card, "26100.1"), line("rebar_unknown", "info"));
        }
        // Nothing to turn on inside the processor, and a Windows that cannot say what it offers is not asked.
        assert_eq!(said(Card { integrated: true, ..amd(Some(256)) }, "26100.1"), None);
        assert_eq!(said(amd(Some(256)), "22631.1"), None);
    }

    #[test]
    fn should_advise_native_on_a_gtx_16_and_stop_nothing() {
        let name = "NVIDIA GeForce GTX 1660";
        let said = |ray_tracing: u32, sm: u32, native: bool| {
            let card = Card { name: name.into(), arch: Arch::TuringGtx, ray_tracing, sm, binding_tier: 3, tiled_tier: 3, enhanced_barriers: Some(true), ..pc().card.unwrap() };
            let p = Pc { features: features(Some(&card), None), card: Some(card.clone()), native_card: Some(card), ..pc() };
            let f = Facts { pc: &p, running: "", game_dir: "", engine: None, prepared: None, free_disk_gb: None, nvidia_missing: 0, driver_profile: None };
            let all = checks_for(&f, native);
            assert_eq!(all[0].level, if native && sm < 0x66 { "block" } else { "ok" }, "the card's own line stays as it was");
            all.into_iter().find(|c| c.code == "no_ray_tracing").map(|c| (c.level, c.value))
        };
        // DXR 1.0 through its driver, or none at all.
        for ray_tracing in [10, 0] {
            for native in [false, true] {
                assert_eq!(said(ray_tracing, 0x66, native), Some(("warn", name.to_string())));
                assert_eq!(said(ray_tracing, 0x65, native), None, "a card Native does not run on");
            }
        }
        assert_eq!(said(11, 0x66, false), None);
        // Native would draw with another card of the PC: it is not what this one is told to use.
        let old = Card { name: name.into(), arch: Arch::TuringGtx, ray_tracing: 10, sm: 0x66, binding_tier: 3, tiled_tier: 3, enhanced_barriers: Some(false), ..pc().card.unwrap() };
        let other = Card { vendor: AMD, arch: Arch::Unknown, integrated: true, enhanced_barriers: Some(true), ..old.clone() };
        let p = Pc { features: verdicts(Some(&old), Some(&other), None), card: Some(old), native_card: Some(other), ..pc() };
        assert_eq!((p.features.classic, p.features.native), ("ok", "ok"));
        let f = Facts { pc: &p, running: "", game_dir: "", engine: None, prepared: None, free_disk_gb: None, nvidia_missing: 0, driver_profile: None };
        assert_eq!(level(&f, "no_ray_tracing"), None);
    }

    #[test]
    fn should_stop_a_start_whose_game_folder_lacks_what_the_game_imports() {
        let dir = std::env::temp_dir().join(format!("vs-checks-{}", std::process::id()));
        std::fs::create_dir_all(&dir).unwrap();
        std::fs::write(dir.join(crate::home::GAME_EXE), "x").unwrap();
        let (p, at) = (pc(), dir.display().to_string());
        let look = || {
            let f = Facts { pc: &p, running: "", game_dir: &at, engine: None, prepared: Some(false), free_disk_gb: None, nvidia_missing: 0, driver_profile: None };
            checks(&f).into_iter().find(|c| c.code == "game_files")
        };
        let all = look().unwrap();
        assert_eq!((all.level, all.value), ("block", GAME_FILES.join(", ")));
        for f in &GAME_FILES[1..] {
            std::fs::write(dir.join(f), "x").unwrap();
        }
        assert_eq!(look().unwrap().value, GAME_FILES[0], "only what is missing is named");
        std::fs::write(dir.join(GAME_FILES[0]), "x").unwrap();
        assert_eq!(look(), None);
        std::fs::remove_dir_all(&dir).unwrap();
    }

    #[test]
    fn should_warn_about_the_driver_profile_only_when_it_is_known_to_be_missing() {
        let p = pc();
        for (known, said) in [(None, None), (Some(true), Some("ok")), (Some(false), Some("warn"))] {
            let f = Facts { pc: &p, running: "", game_dir: "", engine: None, prepared: Some(false), free_disk_gb: None, nvidia_missing: 0, driver_profile: known };
            assert_eq!(level(&f, "driver_profile"), said);
        }
    }

    #[test]
    fn should_warn_when_other_programs_hold_the_card_and_when_ram_is_short() {
        let mut p = pc();
        p.card.as_mut().unwrap().budget_mb = 5000;
        p.free_ram_mb = 2000;
        let f = Facts { pc: &p, running: "", game_dir: "", engine: None, prepared: Some(false), free_disk_gb: None, nvidia_missing: 0, driver_profile: None };
        assert_eq!((level(&f, "vram_taken"), level(&f, "ram")), (Some("warn"), Some("warn")));
    }

    #[test]
    fn should_warn_about_an_intel_processor_that_needs_its_bios_update_and_stop_nothing() {
        let said = |cpu: &str, microcode: u32| {
            let p = Pc { cpu: cpu.into(), microcode, ..pc() };
            let f = Facts { pc: &p, running: "", game_dir: "", engine: None, prepared: None, free_disk_gb: None, nvidia_missing: 0, driver_profile: None };
            checks(&f).into_iter().find(|c| c.code == "microcode").map(|c| (c.level, c.value, c.of))
        };
        let core = "Intel(R) Core(TM) i7-14700K";
        assert_eq!(said(core, 0x129), Some(("warn", "0x129".into(), "0x12B".into())));
        assert_eq!(said(core, 0x2C), Some(("warn", "0x2C".into(), "0x12B".into())));
        for (cpu, microcode) in [(core, 0x12B), (core, 0), ("AMD Ryzen 5 5600X 6-Core Processor", 0x129)] {
            assert_eq!(said(cpu, microcode), None, "{cpu} {microcode:#x}");
        }
    }

    /// Set against what the game was measured to take; and never a stop.
    #[test]
    fn should_warn_when_ram_and_page_file_have_less_left_than_the_game_takes() {
        let said = |free_ram_mb: u64, commit_free_mb: u64| {
            let p = Pc { free_ram_mb, commit_free_mb, ..pc() };
            let f = Facts { pc: &p, running: "", game_dir: "", engine: None, prepared: None, free_disk_gb: None, nvidia_missing: 0, driver_profile: None };
            checks(&f).into_iter().filter(|c| ["ram", "commit"].contains(&c.code)).map(|c| (c.code, c.level, c.value, c.of)).collect::<Vec<_>>()
        };
        let line = |code, level, value: &str, of: &str| vec![(code, level, value.to_string(), of.to_string())];
        assert_eq!(said(12_000, 18 * 1024), line("ram", "ok", "11", ""));
        assert_eq!(said(12_000, 18 * 1024 - 1), line("commit", "warn", "17", "18"));
        // What the notice let pass before: 9 GB left for a game that takes 18.
        assert_eq!(said(12_000, 9 * 1024), line("commit", "warn", "9", "18"));
        // One line, also when both are short; little RAM with a page file that is large enough is still said.
        assert_eq!(said(2_000, 5_000), line("commit", "warn", "4", "18"));
        assert_eq!(said(2_000, 20_000), line("ram", "warn", "1", ""));
        assert_eq!(said(1, 0), line("commit", "warn", "0", "18"));
        // Not read: nothing is said.
        assert_eq!(said(0, 0), vec![]);
    }
}
