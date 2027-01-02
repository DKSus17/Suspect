// SPDX-License-Identifier: GPL-3.0-or-later
//! What is looked at before PLAY, from facts read on this PC alone. Only what cannot work stops a
//! start: the game already runs, there is no card the engine can run on (Classic asks for one of
//! NVIDIA's), no engine, or the game folder lacks a file the game cannot start without. The rest is
//! said and the player decides.

use crate::doctor::{self, Distro, Driver};
use crate::engine::Installed;
use crate::gpu::Pc;
use serde::Serialize;
use std::path::Path;

pub const LOW_FREE_RAM_MB: u64 = 6 * 1024;
/// Free RAM and swap. On Windows the game takes about 18 GB of RAM and page file together, but Linux counts memory
/// when it is used and not when it is asked for: that figure is no limit here, and the one that is was not measured.
pub const LOW_COMMIT_MB: u64 = 8 * 1024;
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
    /// Linux: the command or the address that puts it right, the same in every language ("": none).
    pub fix: &'static str,
}

pub struct Facts<'a> {
    pub pc: &'a Pc,
    /// `engine::running_game`.
    pub running: &'static str,
    pub game_dir: &'a str,
    /// Native, where it is the engine PLAY starts. What follows is Classic's, and then says nothing.
    pub native: Option<&'a crate::native::State>,
    pub engine: Option<&'a Installed>,
    pub prepared: bool,
    pub free_disk_gb: Option<u64>,
    /// NVIDIA's files the version lacks.
    pub nvidia_missing: usize,
    /// The engine's value in NVIDIA's driver profile: there or not, None when it could not be read.
    pub driver_profile: Option<bool>,
    /// The mod menu goes into the game.
    pub menu: bool,
}

/// What a start through Proton needs on Linux.
#[cfg_attr(not(target_os = "linux"), allow(dead_code))]
pub struct LinuxFacts {
    /// PLAY starts Native, which needs no shader compiler of Microsoft's.
    pub native: bool,
    pub distro: Distro,
    pub umu: bool,
    pub proton: Option<crate::platform::ProtonPick>,
    /// Microsoft's shader compiler is kept, checked by its hash.
    pub compiler: bool,
    pub cabextract: bool,
    /// The launcher can write in its data folder.
    pub writable: bool,
    pub driver: Driver,
}

#[cfg_attr(not(target_os = "linux"), allow(dead_code))]
pub fn linux_checks(f: &LinuxFacts) -> Vec<Check> {
    let mut out = Vec::new();
    let mut say = |code, level, value: String| out.push(Check { code, level, value, fix: if level == "ok" { "" } else { doctor::fix(f.distro, code) } });
    if !f.writable {
        say("data_folder", "block", String::new());
    }
    if let Some((code, level)) = doctor::driver_problem(&f.driver) {
        say(code, level, String::new());
    }
    if !f.umu {
        say("umu", "block", String::new());
    }
    match &f.proton {
        // Only one the player chose or `PROTONPATH` names: it is never found by itself.
        Some(p) if crate::platform::ge_version(&p.name).is_some_and(|v| crate::platform::GE_WITHDRAWN.contains(&v)) => say("proton_withdrawn", "warn", p.name.clone()),
        Some(p) => say("proton", if p.old { "warn" } else { "ok" }, p.name.clone()),
        None => say("proton", "block", String::new()),
    }
    if f.native {
        return out;
    }
    say("compiler", if f.compiler { "ok" } else { "info" }, String::new());
    if !f.compiler && !f.cabextract {
        say("cabextract", "block", String::new());
    }
    out
}

pub fn checks(f: &Facts) -> Vec<Check> {
    let mut out = Vec::new();
    let mut say = |code, level, value: String| out.push(Check { code, level, value, fix: "" });
    let none = String::new;
    match f.running {
        "suspect" => say("running", "block", none()),
        "other" => say("other_running", "warn", none()),
        _ => {}
    }
    let card = if f.native.is_some() { f.pc.native_card.as_ref() } else { f.pc.card.as_ref() };
    let name = || card.map(|c| c.name.clone()).unwrap_or_default();
    match f.native.map_or(f.pc.features.verdict, |n| n.verdict) {
        "ok" => say("gpu", "ok", name()),
        "no_nvidia" => say("no_nvidia", "block", none()),
        "no_gpu" => say("no_gpu", "block", none()),
        "no_mesh_shaders" => say("no_mesh_shaders", "block", name()),
        _ => say("gpu_old", "block", name()),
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
        None if f.native.is_some_and(|n| n.installed) => {
            if f.native.is_some_and(|n| n.first_start) {
                say("native_first", "info", none());
            }
        }
        None => say("no_engine", "block", none()),
        Some(e) if !e.missing.is_empty() => say("engine_files", "warn", e.missing.join(", ")),
        // There is nothing to prepare before the start, and "ready" would be wrong on a first one.
        Some(e) if crate::toml_start::takes_toml(&e.version) => say("own_shaders", "info", none()),
        Some(_) => say(if f.prepared { "prepared" } else { "will_prepare" }, if f.prepared { "ok" } else { "info" }, none()),
    }
    if f.engine.is_some() && f.pc.features.dlss && f.nvidia_missing > 0 {
        say("nvidia_files", "info", f.nvidia_missing.to_string());
    }
    if let Some(set) = f.driver_profile {
        say("driver_profile", if set { "ok" } else { "warn" }, none());
    }
    if f.menu {
        say("menu", "info", none());
    }
    if let Some(gb) = f.free_disk_gb {
        say("disk", if gb >= LOW_DISK_GB { "ok" } else { "warn" }, gb.to_string());
    }
    if f.pc.free_ram_mb > 0 {
        let low = f.pc.free_ram_mb < LOW_FREE_RAM_MB || f.pc.commit_free_mb < LOW_COMMIT_MB;
        say("ram", if low { "warn" } else { "ok" }, (f.pc.free_ram_mb / 1024).to_string());
    }
    if let Some(c) = card.filter(|c| c.budget_mb > 0 && c.budget_mb * 100 < c.vram_mb * 75) {
        say("vram_taken", "warn", c.budget_mb.to_string());
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::gpu::{features, Arch, Card, NVIDIA};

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
        let base = Facts { pc: &good, running: "", game_dir: "", native: None, engine: Some(&engine), prepared: false, free_disk_gb: Some(3), nvidia_missing: 10, driver_profile: None, menu: true };
        assert_eq!((level(&base, "folder"), level(&base, "gpu"), level(&base, "disk")), (Some("block"), Some("ok"), Some("warn")));
        assert_eq!((level(&base, "will_prepare"), level(&base, "nvidia_files"), level(&base, "menu")), (Some("info"), Some("info"), Some("info")));
        let later = Installed { tag: "v2.1.0".into(), version: "2.1.0".into(), ..Installed::default() };
        let start = Facts { engine: Some(&later), prepared: true, ..base };
        assert_eq!((level(&start, "own_shaders"), level(&start, "prepared"), level(&start, "will_prepare")), (Some("info"), None, None));
        let base = Facts { engine: Some(&engine), prepared: false, ..start };
        assert_eq!(level(&Facts { running: "suspect", ..base }, "running"), Some("block"));
        let base = Facts { pc: &none, running: "other", game_dir: "", native: None, engine: None, prepared: false, free_disk_gb: None, nvidia_missing: 0, driver_profile: None, menu: false };
        assert_eq!((level(&base, "no_nvidia"), level(&base, "no_engine"), level(&base, "other_running")), (Some("block"), Some("block"), Some("warn")));
    }

    #[test]
    fn should_look_at_natives_card_and_program_when_play_starts_native() {
        use crate::native::State;
        let radeon = Card { name: "Radeon RX 7800 XT".into(), vendor: crate::gpu::AMD, vram_mb: 16_368, budget_mb: 8000, mesh_shaders: true, ..Card::default() };
        let p = Pc { native_card: Some(radeon), features: features(None, None), ..Pc::default() };
        let state = State { active: "native", verdict: "ok", first_start: true, ..State::default() };
        let look = |n: &State| {
            let f = Facts { pc: &p, running: "", game_dir: "", native: Some(n), engine: None, prepared: false, free_disk_gb: None, nvidia_missing: 0, driver_profile: None, menu: false };
            checks(&f).into_iter().map(|c| (c.code, c.level)).filter(|(code, _)| *code != "folder").collect::<Vec<_>>()
        };
        assert_eq!(look(&state), [("gpu", "ok"), ("no_engine", "block"), ("vram_taken", "warn")]);
        assert_eq!(look(&State { installed: true, ..state.clone() }), [("gpu", "ok"), ("native_first", "info"), ("vram_taken", "warn")]);
        assert_eq!(look(&State { installed: true, first_start: false, verdict: "no_mesh_shaders", ..state }), [("no_mesh_shaders", "block"), ("vram_taken", "warn")]);
    }

    #[test]
    fn should_stop_a_start_whose_game_folder_lacks_what_the_game_imports() {
        let dir = std::env::temp_dir().join(format!("vs-checks-{}", std::process::id()));
        std::fs::create_dir_all(&dir).unwrap();
        std::fs::write(dir.join(crate::home::GAME_EXE), "x").unwrap();
        let (p, at) = (pc(), dir.display().to_string());
        let look = || {
            let f = Facts { pc: &p, running: "", game_dir: &at, native: None, engine: None, prepared: false, free_disk_gb: None, nvidia_missing: 0, driver_profile: None, menu: false };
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
            let f = Facts { pc: &p, running: "", game_dir: "", native: None, engine: None, prepared: false, free_disk_gb: None, nvidia_missing: 0, driver_profile: known, menu: false };
            assert_eq!(level(&f, "driver_profile"), said);
        }
    }

    #[test]
    fn should_warn_when_other_programs_hold_the_card_and_when_ram_is_short() {
        let mut p = pc();
        p.card.as_mut().unwrap().budget_mb = 5000;
        p.free_ram_mb = 2000;
        let f = Facts { pc: &p, running: "", game_dir: "", native: None, engine: None, prepared: false, free_disk_gb: None, nvidia_missing: 0, driver_profile: None, menu: false };
        assert_eq!((level(&f, "vram_taken"), level(&f, "ram")), (Some("warn"), Some("warn")));
    }

    #[test]
    fn should_say_what_the_linux_start_lacks() {
        use crate::platform::ProtonPick;
        let ge = ProtonPick { path: "/s/GE-Proton11-19-x86_64".into(), name: "GE-Proton11-19-x86_64".into(), old: false };
        let all = |f: &LinuxFacts| linux_checks(f).into_iter().map(|c| (c.code, c.level, c.value)).collect::<Vec<_>>();
        let s = |v: &str| v.to_string();
        let driver = Driver { module: Some("620.85.02".into()), open_module: true, card: true, smi: Some(true), vulkan: Some(true) };
        let good = LinuxFacts { native: false, distro: Distro::Arch, umu: true, proton: Some(ge.clone()), compiler: true, cabextract: false, writable: true, driver: driver.clone() };
        assert_eq!(all(&good), [("proton", "ok", s("GE-Proton11-19-x86_64")), ("compiler", "ok", s(""))]);
        let none = LinuxFacts { native: false, distro: Distro::Cachyos, umu: false, proton: None, compiler: false, cabextract: false, writable: false, driver: Driver { vulkan: Some(false), ..driver.clone() } };
        assert_eq!(all(&none), [("data_folder", "block", s("")), ("no_vulkan", "warn", s("")), ("umu", "block", s("")), ("proton", "block", s("")), ("compiler", "info", s("")), ("cabextract", "block", s(""))]);
        let fixes: Vec<_> = linux_checks(&none).into_iter().map(|c| c.fix).filter(|f| !f.is_empty()).collect();
        assert_eq!(fixes, ["sudo pacman -Syu --needed umu-launcher", "sudo pacman -Syu --needed proton-cachyos-slr", "sudo pacman -Syu --needed cabextract"]);
        assert!(linux_checks(&good).iter().all(|c| c.fix.is_empty()), "nothing to put right");
        let native = LinuxFacts { native: true, driver: Driver::default(), ..none };
        assert_eq!(all(&native), [("data_folder", "block", s("")), ("umu", "block", s("")), ("proton", "block", s(""))], "no compiler, and nothing of NVIDIA's driver without its card");
        let old = LinuxFacts { proton: Some(ProtonPick { old: true, ..ge.clone() }), compiler: false, cabextract: true, ..good };
        assert_eq!(all(&old), [("proton", "warn", s("GE-Proton11-19-x86_64")), ("compiler", "info", s(""))]);
        let withdrawn = LinuxFacts { proton: Some(ProtonPick { name: "GE-Proton11-18".into(), ..ge }), compiler: true, ..old };
        assert_eq!(all(&withdrawn), [("proton_withdrawn", "warn", s("GE-Proton11-18")), ("compiler", "ok", s(""))]);
    }
}
