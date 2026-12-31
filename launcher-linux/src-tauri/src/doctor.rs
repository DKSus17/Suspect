// SPDX-License-Identifier: GPL-3.0-or-later
//! What a Linux PC lacks for a start through Proton and what puts it right, for the checks before PLAY and
//! for `--doctor`. Compiled on every system so its tests run on Windows too; `linux.rs` reads the facts.
//!
//! The packages are those of `launcher/linux/README.md`. What `--doctor` prints is made to be pasted in a
//! public report: no folder, no name of the user or of the computer, no serial number.
#![cfg_attr(not(target_os = "linux"), allow(dead_code))]

use crate::checks::{linux_checks, Check, LinuxFacts};
use crate::engine::Installed;
use serde::Serialize;
use serde_json::{json, Value};

/// A value of `/etc/os-release`.
pub fn os_release(text: &str, key: &str) -> Option<String> {
    let value = text.lines().find_map(|l| l.trim().strip_prefix(key)?.strip_prefix('='))?;
    Some(value.trim().trim_matches(['"', '\'']).to_string()).filter(|v| !v.is_empty())
}

/// The families of distributions whose package names are known here.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub enum Distro {
    Cachyos,
    Arch,
    Fedora,
    Debian,
    #[default]
    Other,
}

/// By its own name, else by the one it says it is like: Manjaro and EndeavourOS are like Arch, Nobara like Fedora.
pub fn distro(os: &str) -> Distro {
    let names = ["ID", "ID_LIKE"].map(|k| os_release(os, k).unwrap_or_default().to_ascii_lowercase()).join(" ");
    let is = |name: &str| names.split_whitespace().any(|n| n == name);
    if is("cachyos") {
        Distro::Cachyos
    } else if is("arch") {
        Distro::Arch
    } else if is("fedora") {
        Distro::Fedora
    } else if is("debian") || is("ubuntu") {
        Distro::Debian
    } else {
        Distro::Other
    }
}

/// What puts the check `code` right: a command for the terminal, or the address where the program is. "" when
/// there is no one answer for this distribution.
pub fn fix(distro: Distro, code: &str) -> &'static str {
    use Distro::*;
    match (code, distro) {
        ("umu", Cachyos | Arch) => "sudo pacman -Syu --needed umu-launcher",
        ("umu", _) => "https://github.com/Open-Wine-Components/umu-launcher/releases",
        ("proton" | "proton_withdrawn", Cachyos) => "sudo pacman -Syu --needed proton-cachyos-slr",
        ("proton" | "proton_withdrawn", Arch) => "https://aur.archlinux.org/packages/proton-ge-custom-bin",
        ("proton" | "proton_withdrawn", _) => "https://github.com/GloriousEggroll/proton-ge-custom/releases",
        ("cabextract", Cachyos | Arch) => "sudo pacman -Syu --needed cabextract",
        ("cabextract", Fedora) => "sudo dnf install cabextract",
        ("cabextract", Debian) => "sudo apt install cabextract",
        ("vulkan_tools", Cachyos | Arch) => "sudo pacman -Syu --needed vulkan-tools",
        ("vulkan_tools", Fedora) => "sudo dnf install vulkan-tools",
        ("vulkan_tools", Debian) => "sudo apt install vulkan-tools",
        ("no_vulkan", Arch) => "sudo pacman -Syu --needed nvidia-utils lib32-nvidia-utils",
        _ => "",
    }
}

/// What NVIDIA's driver answers on this PC.
#[derive(Serialize, Clone, Debug, Default, PartialEq)]
pub struct Driver {
    /// The version of NVIDIA's kernel module. None: it is not loaded.
    pub module: Option<String>,
    pub open_module: bool,
    /// The PC has an NVIDIA graphics card, whatever driver it runs with.
    pub card: bool,
    /// `nvidia-smi` names a card. None: it is not installed.
    pub smi: Option<bool>,
    /// Vulkan lists an NVIDIA card. None: `vulkaninfo` is not installed.
    pub vulkan: Option<bool>,
}

/// Whether a device of `/sys/bus/pci/devices` is an NVIDIA graphics card, by its `vendor` and `class` files.
pub fn nvidia_card(vendor: &str, class: &str) -> bool {
    vendor.trim().eq_ignore_ascii_case("0x10de") && class.trim().starts_with("0x03")
}

/// What is wrong with the driver, as a check's code and level. The first one found: the others follow from it.
pub fn driver_problem(d: &Driver) -> Option<(&'static str, &'static str)> {
    if d.module.is_none() {
        // Without a card there is nothing to load it for: the check of the card says so.
        return d.card.then_some(("driver_off", "warn"));
    }
    match (d.smi, d.vulkan) {
        (Some(false), _) => Some(("driver_restart", "warn")),
        (_, Some(false)) => Some(("no_vulkan", "warn")),
        (_, None) => Some(("vulkan_tools", "info")),
        _ => None,
    }
}

/// What `--doctor` looks at.
pub struct Found<'a> {
    pub start: &'a LinuxFacts,
    /// `/etc/os-release`.
    pub os: &'a str,
    pub kernel: &'a str,
    pub session: Option<String>,
    pub desktop: Option<String>,
    pub cards: Vec<String>,
    /// How Steam is installed: "native", "flatpak", "snap".
    pub steam: Vec<&'static str>,
    /// The Proton's own name, not its folder's.
    pub proton: Option<String>,
    /// Wine's NTSync is in the kernel.
    pub ntsync: bool,
    pub driver_dlss: bool,
    /// The version of Classic that PLAY starts, or none when it starts Native.
    pub engine: Option<&'a Installed>,
    /// The version of Native that PLAY starts.
    pub native: Option<String>,
    /// Whether the card runs that engine: `gpu::native_verdict` or Classic's.
    pub verdict: &'static str,
    /// NVIDIA's files the engine lacks.
    pub nvidia_missing: Option<usize>,
    pub game_ok: bool,
}

/// A check in English, for a report. None for one that is not a problem.
fn sentence(c: &Check) -> Option<String> {
    let text = match (c.code, c.level) {
        (_, "ok") | ("compiler", _) => return None,
        ("umu", _) => "umu-run is not installed (package umu-launcher; Arch has it in the multilib repository)",
        ("proton", "block") => "no Proton was found: GE-Proton 11-19, proton-cachyos-slr or Proton Experimental",
        ("proton", _) => "this GE-Proton is older than 11-16: the game may not start",
        ("proton_withdrawn", _) => "GE-Proton 11-18 was withdrawn by its author: choose another one",
        ("cabextract", _) => "cabextract is not installed: it unpacks Microsoft's shader compiler, once",
        ("data_folder", _) => "the launcher cannot write in its data folder (~/.local/share/Suspect, or VIctorySuspect from before 3.0.0)",
        ("driver_off", _) => "NVIDIA's own driver is not loaded: install it as your distribution says and restart the PC",
        ("driver_restart", _) => "NVIDIA's driver does not answer: after an update of the driver the PC has to be restarted",
        ("no_vulkan", _) => "Vulkan does not list the NVIDIA card: a part of the driver is missing",
        ("vulkan_tools", _) => "vulkaninfo is not installed: Vulkan could not be checked",
        (other, _) => other,
    };
    Some(if c.fix.is_empty() { text.to_string() } else { format!("{text}. Try: {}", c.fix) })
}

/// Why the engine PLAY starts does not run on this PC's card.
fn card_problem(verdict: &str) -> Option<&'static str> {
    match verdict {
        "ok" => None,
        "no_nvidia" => Some("Classic runs on NVIDIA cards only and there is none; Native also runs on Radeon and Intel cards with mesh shaders (RX 6000, Arc or later)"),
        "no_gpu" => Some("Vulkan lists no graphics card: a part of its driver is missing (for Radeon and Intel, Mesa's Vulkan driver)"),
        _ => Some("the graphics card has no mesh shaders, which the engine needs"),
    }
}

/// What this PC has and lacks for a start through Proton.
pub fn report(f: &Found) -> Value {
    let mut problems: Vec<String> = linux_checks(f.start).iter().filter_map(sentence).collect();
    problems.extend(card_problem(f.verdict).map(str::to_string));
    match f.engine {
        None if f.native.is_some() => {}
        None => problems.push("no engine is installed: choose Versions in the launcher, or run it with --get-native (any card with mesh shaders) or --get-engine (Classic, NVIDIA only)".into()),
        Some(e) if !e.missing.is_empty() => problems.push(format!("files are missing beside the engine: {}", e.missing.join(", "))),
        Some(_) => {}
    }
    if !f.game_ok {
        problems.push("the game folder is not chosen, or it is incomplete".into());
    }
    json!({
        "launcher": crate::VERSION,
        "engine": f.engine.map(|e| e.version.as_str()),
        "native": f.native,
        "distribution": os_release(f.os, "ID"),
        "distribution_version": os_release(f.os, "VERSION_ID"),
        "kernel": f.kernel.trim(),
        "session": f.session,
        "desktop": f.desktop,
        "steam": f.steam,
        "nvidia_driver": f.start.driver,
        "cards": f.cards,
        "umu_run": f.start.umu,
        "proton": f.proton,
        "ntsync": f.ntsync,
        "shader_compiler": f.start.compiler,
        "driver_has_dlss_for_wine": f.driver_dlss,
        "nvidia_files_missing": f.nvidia_missing,
        "problems": problems,
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::platform::ProtonPick;

    const CACHYOS: &str = "NAME=\"CachyOS Linux\"\nPRETTY_NAME=\"CachyOS\"\nID=cachyos\nID_LIKE=arch\nBUILD_ID=rolling\n";
    const UBUNTU: &str = "PRETTY_NAME=\"Ubuntu 24.04.3 LTS\"\nNAME=\"Ubuntu\"\nVERSION_ID=\"24.04\"\nID=ubuntu\nID_LIKE=debian\n";

    #[test]
    fn should_know_the_distribution_by_its_name_or_by_the_one_it_is_like() {
        assert_eq!((distro(CACHYOS), distro(UBUNTU)), (Distro::Cachyos, Distro::Debian));
        assert_eq!(distro("ID=arch\n"), Distro::Arch);
        assert_eq!(distro("ID='manjaro'\nID_LIKE='arch'\n"), Distro::Arch);
        assert_eq!(distro("ID=nobara\nID_LIKE=\"rhel centos fedora\"\n"), Distro::Fedora);
        assert_eq!((distro("ID=nixos\n"), distro("")), (Distro::Other, Distro::Other));
        assert_eq!(os_release(UBUNTU, "VERSION_ID").as_deref(), Some("24.04"));
        assert_eq!((os_release(UBUNTU, "VERSION"), os_release("ID=\n", "ID")), (None, None), "a key is a whole name");
    }

    /// Each command of the program is one the guide has too, so that both are corrected together.
    #[test]
    fn should_name_only_packages_of_the_guide() {
        let guide = std::fs::read_to_string(concat!(env!("CARGO_MANIFEST_DIR"), "/../../launcher/linux/README.md")).unwrap();
        for d in [Distro::Cachyos, Distro::Arch, Distro::Fedora, Distro::Debian, Distro::Other] {
            for code in ["umu", "proton", "proton_withdrawn", "cabextract", "vulkan_tools", "no_vulkan"] {
                let fix = fix(d, code);
                let known = match fix.split_once("install ").or(fix.split_once("--needed ")) {
                    Some((_, packages)) => packages.split(' ').all(|p| guide.contains(p)),
                    None => fix.is_empty() || guide.contains(fix),
                };
                assert!(known, "{d:?} {code}: {fix}");
            }
        }
        assert_eq!(fix(Distro::Fedora, "umu"), fix(Distro::Other, "umu"));
        assert_eq!(fix(Distro::Arch, "ok"), "");
    }

    #[test]
    fn should_say_the_first_thing_that_is_wrong_with_the_driver() {
        let good = Driver { module: Some("620.85.02".into()), open_module: true, card: true, smi: Some(true), vulkan: Some(true) };
        assert_eq!(driver_problem(&good), None);
        assert_eq!(driver_problem(&Driver { module: None, ..good.clone() }), Some(("driver_off", "warn")), "nouveau");
        assert_eq!(driver_problem(&Driver::default()), None, "another maker's card: the check of the card says it");
        assert_eq!(driver_problem(&Driver { smi: Some(false), vulkan: Some(false), ..good.clone() }), Some(("driver_restart", "warn")));
        assert_eq!(driver_problem(&Driver { vulkan: Some(false), ..good.clone() }), Some(("no_vulkan", "warn")));
        assert_eq!(driver_problem(&Driver { smi: None, vulkan: None, ..good }), Some(("vulkan_tools", "info")));
        assert!(nvidia_card("0x10de\n", "0x030000\n") && nvidia_card("0x10DE", "0x030200"));
        assert!(!nvidia_card("0x10de", "0x040300") && !nvidia_card("0x1002", "0x030000") && !nvidia_card("", ""), "its sound, another maker's card");
    }

    #[test]
    fn should_give_a_report_that_names_what_is_missing_and_how_to_get_it() {
        let nothing = LinuxFacts { native: false, distro: Distro::Arch, umu: false, proton: None, compiler: false, cabextract: false, writable: true, driver: Driver { card: true, ..Driver::default() } };
        let mut found = Found {
            start: &nothing,
            os: "ID=arch\n",
            kernel: "6.18.2-arch1-1\n",
            session: Some("wayland".into()),
            desktop: Some("KDE".into()),
            cards: Vec::new(),
            steam: vec!["native"],
            proton: None,
            ntsync: true,
            driver_dlss: false,
            engine: None,
            native: None,
            verdict: "ok",
            nvidia_missing: None,
            game_ok: false,
        };
        let r = report(&found);
        let problems = r["problems"].as_array().unwrap();
        let has = |text: &str| problems.iter().any(|p| p.as_str().unwrap().contains(text));
        assert_eq!(problems.len(), 6, "{r}");
        assert!(has("sudo pacman -Syu --needed umu-launcher") && has("proton-ge-custom-bin") && has("--needed cabextract"));
        assert!(has("driver is not loaded") && has("no engine is installed") && has("game folder"));
        assert_eq!((r["kernel"].as_str(), r["distribution"].as_str(), r["launcher"].as_str()), (Some("6.18.2-arch1-1"), Some("arch"), Some(crate::VERSION)));

        let driver = Driver { module: Some("620.85.02".into()), open_module: true, card: true, smi: Some(true), vulkan: Some(true) };
        let ge = ProtonPick { path: "/home/someone/GE-Proton11-19".into(), name: "GE-Proton11-19".into(), old: false };
        let all = LinuxFacts { umu: true, proton: Some(ge), compiler: true, cabextract: true, driver, ..nothing };
        let engine = Installed { version: "2.1.0".into(), ..Installed::default() };
        (found.start, found.engine, found.proton, found.game_ok) = (&all, Some(&engine), Some("GE-Proton11-19".into()), true);
        let r = report(&found);
        assert_eq!(r["problems"], json!([]), "{r}");
        assert_eq!((r["engine"].as_str(), r["proton"].as_str(), r["nvidia_driver"]["module"].as_str()), (Some("2.1.0"), Some("GE-Proton11-19"), Some("620.85.02")));
        assert!(!r.to_string().contains("someone") && !r.to_string().contains("/home"), "no folder: {r}");

        // Native on a Radeon: nothing of NVIDIA's is missed. And on a card for neither engine it is said why.
        let radeon = LinuxFacts { native: true, proton: all.proton.clone(), compiler: false, cabextract: false, driver: Driver::default(), ..all };
        (found.start, found.engine, found.native) = (&radeon, None, Some("v3.2.2".into()));
        let r = report(&found);
        assert_eq!((&r["problems"], r["native"].as_str()), (&json!([]), Some("v3.2.2")), "{r}");
        found.verdict = "no_nvidia";
        assert!(report(&found)["problems"][0].as_str().is_some_and(|p| p.contains("NVIDIA cards only") && p.contains("Radeon")));
    }

    /// Every check of the start has words of its own here, and no code is shown bare.
    #[test]
    fn should_have_a_sentence_for_every_check() {
        let bad = |code, level| Check { code, level, value: String::new(), fix: "" };
        for code in ["umu", "proton", "proton_withdrawn", "cabextract", "data_folder", "driver_off", "driver_restart", "no_vulkan", "vulkan_tools"] {
            assert!(sentence(&bad(code, "warn")).is_some_and(|s| s != code && s.contains(' ')), "{code}");
        }
        assert_eq!((sentence(&bad("proton", "ok")), sentence(&bad("compiler", "info"))), (None, None));
    }
}
