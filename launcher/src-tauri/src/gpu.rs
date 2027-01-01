// SPDX-License-Identifier: GPL-3.0-or-later
//! The PC's facts this edition decides by: its graphics cards of any maker (NVIDIA, AMD, Intel), which of them each
//! engine would draw with (on a laptop with two, never the processor's own graphics while the other can), what each
//! can really do as Direct3D 12 says it, its memory and the budget Windows gives, the driver, the screen, the
//! processor and the RAM. Read with Windows' own APIs, read-only; nothing is sent anywhere.
//!
//! Two engines, two answers ([`Features::classic`], [`Features::native`]): the Classic engine (`victory-suspect.exe`)
//! is for NVIDIA's cards, Suspect Native asks for what a card can do and not for who made it. Neither answer depends
//! on the other.

use serde::Serialize;
use windows::core::{s, w, Interface, HSTRING, PCWSTR};
use windows::Win32::Devices::DeviceAndDriverInstallation::{
    ALLOC_LOG_CONF, CM_Free_Log_Conf_Handle, CM_Free_Res_Des_Handle, CM_GETIDLIST_FILTER_CLASS, CM_GETIDLIST_FILTER_PRESENT, CM_Get_Device_ID_ListW, CM_Get_Device_ID_List_SizeW,
    CM_Get_First_Log_Conf, CM_Get_Next_Res_Des, CM_Get_Res_Des_Data, CM_Get_Res_Des_Data_Size, CM_LOCATE_DEVNODE_NORMAL, CM_Locate_DevNodeW, CR_NO_MORE_RES_DES, CR_SUCCESS, MEM_DES, ResType_Mem, ResType_MemLarge,
};
use windows::Win32::Foundation::ERROR_SUCCESS;
use windows::Win32::Graphics::Direct3D::{D3D_FEATURE_LEVEL_12_0, D3D_FEATURE_LEVEL_12_1, D3D_FEATURE_LEVEL_12_2};
use windows::Win32::Graphics::Direct3D12::*;
use windows::Win32::Graphics::Dxgi::*;
use windows::Win32::Graphics::Gdi::{EnumDisplaySettingsW, DEVMODEW, ENUM_CURRENT_SETTINGS};
use windows::Win32::Storage::FileSystem::GetDiskFreeSpaceExW;
use windows::Win32::System::LibraryLoader::{GetModuleHandleW, GetProcAddress};
use windows::Win32::System::Registry::{RegGetValueW, HKEY, HKEY_LOCAL_MACHINE, RRF_RT_REG_BINARY, RRF_RT_REG_DWORD, RRF_RT_REG_SZ};
use windows::Win32::System::SystemInformation::{
    GetLogicalProcessorInformation, GlobalMemoryStatusEx, RelationProcessorCore, MEMORYSTATUSEX, SYSTEM_LOGICAL_PROCESSOR_INFORMATION,
};

pub const NVIDIA: u32 = 0x10DE;
pub const AMD: u32 = 0x1002;
pub const INTEL: u32 = 0x8086;
const MICROSOFT: u32 = 0x1414;

/// The maker by its PCI number: "nvidia", "amd", "intel", or "" for another. (From Larp More Better v0.9.0,
/// `launcher/apps/larp-launcher/src/discover.rs`, `gpu_vendor_name`; GPL-3.0.)
pub fn maker(vendor: u32) -> &'static str {
    match vendor {
        NVIDIA => "nvidia",
        AMD => "amd",
        INTEL => "intel",
        _ => "",
    }
}

/// AMD's and Intel's generation, "" for one not known: AMD's by the card's number and then by its name, Intel's by
/// its name. Said to the player, and by it an RX 6000 is known ([`Card::is_rdna2`]). AMD's numbers are Darner's (v2026.12.25.01,
/// `native/crates/darner-pc/src/render/card.rs`, `Radeon::of`; GPL-3.0-or-later), the names Larp More Better's
/// (v0.9.0, `launcher/apps/larp-launcher/src/discover.rs`, `detect_gpu_arch`; GPL-3.0).
pub fn family_of(vendor: u32, device: u32, name: &str) -> &'static str {
    let n = name.to_ascii_uppercase();
    match (vendor, device) {
        (AMD, 0x744c | 0x747e | 0x73f0 | 0x7480 | 0x7483 | 0x7499 | 0x749f) => "RDNA 3",
        (AMD, 0x73a0..=0x73ff | 0x7420..=0x743f | 0x163f | 0x1435 | 0x1681 | 0x164e | 0x13c0 | 0x1506) => "RDNA 2",
        (AMD, _) if n.contains("RX 90") => "RDNA 4",
        (AMD, _) if n.contains("RX 7") => "RDNA 3",
        (AMD, _) if n.contains("RX 6") => "RDNA 2",
        // "Intel(R) Arc(TM) A770 Graphics", "Intel(R) Arc(TM) B580 Graphics"; "Intel(R) Arc(TM) Graphics" inside a processor.
        (INTEL, _) => match n.split_once("ARC").map(|(_, model)| model.trim_start_matches("(TM)").trim_start()) {
            Some(model) if model.starts_with('A') => "Arc A",
            Some(model) if model.starts_with('B') => "Arc B",
            Some(_) => "Arc",
            None => "",
        },
        _ => "",
    }
}

/// An NVIDIA architecture, as far as the features here depend on it.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, PartialOrd, Ord, Serialize)]
pub enum Arch {
    #[default]
    Unknown,
    /// Before Turing (GTX 10 and older): no mesh shaders, the engine does not run.
    Older,
    /// GTX 16: mesh shaders, no RTX features.
    TuringGtx,
    Turing,
    Ampere,
    Ada,
    Blackwell,
}

impl Arch {
    pub fn name(self) -> &'static str {
        match self {
            Arch::Unknown => "",
            Arch::Older => "Pascal / Maxwell",
            Arch::TuringGtx => "Turing (GTX)",
            Arch::Turing => "Turing",
            Arch::Ampere => "Ampere",
            Arch::Ada => "Ada Lovelace",
            Arch::Blackwell => "Blackwell",
        }
    }
    /// DLSS Super Resolution, DLAA and Ray Reconstruction: every RTX card.
    pub fn rtx(self) -> bool {
        self >= Arch::Turing
    }
    /// The most pictures NVIDIA's own frame generation (DLSS-G) makes a frame into on this card:
    /// none before RTX 40, 2x on RTX 40, up to 6x (Multi Frame Generation) on RTX 50 where the
    /// driver offers it; the engine steps down where it refuses (`MOST_GENERATED_NVIDIA` of
    /// its `dlssfg.rs`).
    pub fn frame_generation(self) -> u32 {
        match self {
            Arch::Ada => 2,
            Arch::Blackwell => 6,
            _ => 1,
        }
    }
    /// DLSS 5: "native" where NVIDIA's driver makes it today (RTX 50), "driver" on the other RTX
    /// cards (an engine up to 2.0.0-beta asks the driver for it at the start on any card; a later one
    /// has it there through the openNR build, `nvfiles::OPENNR_FOLDER`), "" without RTX.
    pub fn neural_rendering(self) -> &'static str {
        match self {
            Arch::Blackwell => "native",
            a if a.rtx() => "driver",
            _ => "",
        }
    }
}

/// The architecture by PCI device id (the maker's blocks) with the name for what the ids leave open.
pub fn arch_of(device_id: u32, name: &str) -> Arch {
    let by_id = match device_id {
        0x2B00..=0x2FFF => Arch::Blackwell,
        0x2600..=0x28FF => Arch::Ada,
        0x2200..=0x25FF => Arch::Ampere,
        0x2180..=0x21FF => Arch::TuringGtx,
        0x1E00..=0x1FFF => Arch::Turing,
        1..=0x1DFF => Arch::Older,
        _ => Arch::Unknown,
    };
    let n = name.to_ascii_uppercase();
    // GTX 16 and T-series boards have ids inside the RTX block: only the name tells them apart.
    if by_id == Arch::Turing && !n.contains("RTX") {
        return Arch::TuringGtx;
    }
    if by_id != Arch::Unknown {
        return by_id;
    }
    let Some(at) = n.find("RTX ") else {
        return if n.contains("GTX 16") { Arch::TuringGtx } else if n.contains("GTX ") { Arch::Older } else { Arch::Unknown };
    };
    let digits: String = n[at + 4..].chars().take_while(char::is_ascii_digit).collect();
    match digits.get(..2).filter(|_| digits.len() == 4) {
        Some("50") => Arch::Blackwell,
        Some("40") => Arch::Ada,
        Some("30") => Arch::Ampere,
        Some("20") => Arch::Turing,
        _ => Arch::Unknown,
    }
}

/// `32.0.16.2147` as NVIDIA writes it: the last five digits, `621.47`.
pub fn nvidia_driver(version: [u16; 4]) -> String {
    let five = u32::from(version[2] % 10) * 10_000 + u32::from(version[3]);
    format!("{}.{:02}", five / 100, five % 100)
}

/// One graphics card of the PC.
#[derive(Clone, Debug, Default, PartialEq, Serialize)]
pub struct Card {
    pub index: u32,
    /// Its number in Windows until the PC or its driver starts again, high and low half: its counters go by it (`boost`).
    #[serde(skip)]
    pub luid: (i32, u32),
    pub name: String,
    pub vendor: u32,
    pub device: u32,
    pub vram_mb: u64,
    pub shared_mb: u64,
    /// What Windows lets a program use of the card now (0: not known).
    pub budget_mb: u64,
    /// As its maker writes it: `621.47` on NVIDIA, `25.6.1` on AMD where its driver says so, the long Windows
    /// number elsewhere.
    pub driver: String,
    /// The long Windows number of the driver, `32.0.16.2147`, whoever made the card ("": not known).
    pub driver_windows: String,
    /// NVIDIA's architecture; `Unknown` on every other maker's card.
    pub arch: Arch,
    /// The generation in words: NVIDIA's architecture, or [`family_of`] for AMD and Intel.
    pub arch_name: &'static str,
    /// [`maker`]: "nvidia", "amd", "intel" or "".
    pub maker: &'static str,
    /// Its place in the order Windows gives a game its cards in (DXGI's high-performance preference, which
    /// follows the player's choice in Windows' graphics settings): 0 is the first.
    pub preference: u32,
    /// Inside the processor, sharing the PC's memory (Direct3D 12's UMA). Known only where a device was made.
    pub integrated: bool,
    /// A Direct3D 12 device of feature level 12_0 could be made: what both engines ask for first.
    pub feature_level_12: bool,
    /// The highest feature level: "12_2", "12_1", "12_0", or "" without a device.
    pub feature_level: &'static str,
    pub mesh_shaders: bool,
    /// 10, 11 or 12 for DXR 1.0, 1.1 or 1.2; 0 without ray tracing.
    pub ray_tracing: u32,
    pub shader_model: String,
    /// The same as a number, `0x66` for 6.6 (0: not known). Windows' own Direct3D answers here, and on Windows 10
    /// it knows fewer models than the one an engine brings: see `enhanced_barriers`.
    pub sm: u32,
    /// `D3D12_RESOURCE_BINDING_TIER` (1 to 3) and `D3D12_TILED_RESOURCES_TIER` (0 to 4).
    pub binding_tier: u32,
    pub tiled_tier: u32,
    /// Enhanced barriers. `None`: Windows' own Direct3D is too old to be asked (Windows 10), so neither this nor
    /// the highest shader model is the card's last word: an engine brings a newer Direct3D of its own.
    pub enhanced_barriers: Option<bool>,
    /// The processor writes the card's memory in place (GPU upload heaps, which need Resizable BAR). Suspect Native
    /// runs without, by copies: never a reason to stop.
    pub rebar: bool,
    /// How much of the card's memory the processor sees at once ([`window_mb`]): 256 without Resizable BAR. Asked only
    /// where Windows can say `rebar` and says no, which has other reasons too (the card, its driver). `None`: not known.
    pub window_mb: Option<u64>,
}

/// What the player can be offered: only what this card and this system really do.
#[derive(Clone, Debug, Default, PartialEq, Serialize)]
pub struct Features {
    /// The Classic engine's answer in three words, as before 3.0.0: "ok", "no_nvidia" or "unsupported" (an NVIDIA
    /// card it cannot run on). `classic` says the same with its reason.
    pub verdict: &'static str,
    /// Whether the Classic engine runs here: "ok", or why not ([`classic_verdict`]).
    pub classic: &'static str,
    /// Whether Suspect Native runs here: "ok", or why not ([`native_verdict`]).
    pub native: &'static str,
    /// What each engine does on the card it would draw with ([`classic_can`], [`native_can`]); empty where it
    /// does not run. Ids: "dlss_sr", "dlaa", "ray_reconstruction", "reflex", "dlss_fg", "dlss_mfg", "fsr_sr",
    /// "fsr_fg", "xess_sr", "xess_fg", "ray_tracing".
    pub classic_can: Vec<&'static str>,
    pub native_can: Vec<&'static str>,
    pub dlss: bool,
    pub dlaa: bool,
    pub ray_reconstruction: bool,
    pub reflex: bool,
    /// NVIDIA's own frame generation (DLSS-G): 1 none; 2 Frame Generation; 6 Multi Frame
    /// Generation up to 6x. Where it is 1 on an RTX card the engine generates with FSR at 2x
    /// instead (`options::generation`).
    pub frame_generation: u32,
    /// Why NVIDIA's frame generation is not there: "" (it is), "card" or "hags".
    pub frame_generation_why: &'static str,
    pub ray_tracing: bool,
    /// DLSS 5 (neural rendering): "native" (RTX 50), "driver" (RTX 20 to 40: the driver decides at
    /// the start, and today makes it only on RTX 50) or "" (`Arch::neural_rendering`). Whether it
    /// runs is the driver's answer, said in F9/F10.
    pub neural_rendering: &'static str,
}

#[derive(Clone, Debug, Default, PartialEq, Serialize)]
pub struct Pc {
    /// The card the Classic engine will use: the dedicated NVIDIA one with the most memory. Only ever NVIDIA's.
    pub card: Option<Card>,
    /// The card Suspect Native would draw with, of any maker ([`pick_native`]): the same as `card` on most PCs with
    /// an NVIDIA card, and there on a PC without one. It stays among `others` when it is not `card`.
    pub native_card: Option<Card>,
    pub others: Vec<Card>,
    pub hybrid: bool,
    pub features: Features,
    pub width: u32,
    pub height: u32,
    pub refresh: u32,
    /// Hardware-accelerated GPU scheduling (Frame Generation needs it).
    pub hags: Option<bool>,
    pub cpu: String,
    /// The microcode the processor runs with now (0: not known).
    pub microcode: u32,
    pub cores: u32,
    pub threads: u32,
    pub ram_mb: u64,
    pub free_ram_mb: u64,
    pub commit_free_mb: u64,
    pub windows: String,
}

impl Card {
    pub fn is_rdna2(&self) -> bool {
        self.vendor == AMD && family_of(self.vendor, self.device, &self.name) == "RDNA 2"
    }
}

impl Pc {
    /// The card an engine draws with: Suspect Native's (`native`) or the Classic engine's.
    pub fn card_for(&self, native: bool) -> Option<&Card> {
        if native { self.native_card.as_ref() } else { self.card.as_ref() }
    }

    /// Whether an engine runs on this PC: "ok", or why not ([`native_verdict`], [`classic_verdict`]).
    pub fn verdict_for(&self, native: bool) -> &'static str {
        if native { self.features.native } else { self.features.classic }
    }
}

/// The card the Classic engine runs on: NVIDIA's, with the most memory of its own.
pub fn pick(cards: &[Card]) -> Option<usize> {
    cards.iter().enumerate().filter(|(_, c)| c.vendor == NVIDIA).max_by_key(|(i, c)| (c.vram_mb, std::cmp::Reverse(*i))).map(|(i, _)| i)
}

/// The card Suspect Native would draw with, as it chooses itself (Darner v2026.12.25.01,
/// `native/crates/darner-pc/src/render/card.rs`, `cards` and `make`): the first that can do all it asks, in the
/// order Windows gives a game its cards in, whoever made it. Where none can, the first of that order, so that what
/// it lacks can be said. A card the player chose inside Darner (`SUSPECT_NATIVE_ADAPTER`) is not known here.
pub fn pick_native(cards: &[Card]) -> Option<usize> {
    cards.iter().enumerate().min_by_key(|(i, c)| (native_verdict(Some(*c)) != "ok", c.preference, *i)).map(|(i, _)| i)
}

/// Whether the Classic engine is kept to NVIDIA's cards. Its source asks no maker: it makes its device on the first
/// card of Windows' order with enhanced barriers (`engine/crates/suspect-gpu/src/host.rs`, `create_host_device`),
/// and carries workarounds for AMD's driver (`pipeline/make.rs`, `AMD_GLASS_PREPASS`). That is code that lets
/// another card through, not a renderer shown to run on one, and this edition has said "NVIDIA cards only" so far:
/// it stays so until one is seen running.
const CLASSIC_NVIDIA_ONLY: bool = true;

/// An NVIDIA card. (A simulated one is told by its architecture, which only NVIDIA's have.)
fn nvidias(c: &Card) -> bool {
    c.vendor == NVIDIA || c.arch != Arch::Unknown
}

/// Whether the Classic engine runs on its card: "ok", or the first reason it does not. `any`: the PC has a card
/// at all.
///
/// - `no_gpu`: no graphics card. `no_nvidia`: none of NVIDIA's ([`CLASSIC_NVIDIA_ONLY`]).
/// - `no_dx12`: no Direct3D 12 device of feature level 12_0. `no_mesh_shaders`: before GTX 16 / RTX 20.
pub fn classic_verdict(card: Option<&Card>, any: bool) -> &'static str {
    match card {
        None if any => "no_nvidia",
        None => "no_gpu",
        Some(c) if CLASSIC_NVIDIA_ONLY && !nvidias(c) => "no_nvidia",
        Some(c) if !c.feature_level_12 => "no_dx12",
        Some(c) if !c.mesh_shaders => "no_mesh_shaders",
        Some(_) => "ok",
    }
}

/// Whether Suspect Native runs on a card: "ok", or the first reason it does not. These are its own five questions
/// (Darner v2026.12.25.01, `native/crates/darner-pc/src/render/card.rs`, `Can::lacks`, and the same in
/// `apps/darner/src/native/card.rs`), asked of a device of feature level 12_0, with no maker named anywhere:
///
/// - `no_gpu`: no card. `no_dx12`: no such device.
/// - `no_mesh_shaders`: mesh shader tier 1. `gpu_old`: resource binding tier 3 or tiled resources tier 2.
/// - `sm_old`: shader model 6.6. `driver_old`: enhanced barriers, which a card that has the rest gets from its
///   driver and from Windows.
///
/// Ray tracing is not among them (below DXR 1.1 it runs with ray tracing off) and neither is Resizable BAR (it
/// copies instead). Windows' own Direct3D answers here, Darner brings a newer one: where Windows' is too old to
/// know enhanced barriers (`None`), a low shader model is not held against the card, and Darner's own question
/// (`darner native-card`) is the last word.
pub fn native_verdict(card: Option<&Card>) -> &'static str {
    match card {
        None => "no_gpu",
        Some(c) if !c.feature_level_12 => "no_dx12",
        Some(c) if !c.mesh_shaders => "no_mesh_shaders",
        Some(c) if c.binding_tier < 3 || c.tiled_tier < 2 => "gpu_old",
        Some(c) if c.sm < 0x66 && c.enhanced_barriers.is_some() => "sm_old",
        Some(c) if c.enhanced_barriers == Some(false) => "driver_old",
        Some(_) => "ok",
    }
}

/// NVIDIA's DLSS on an RTX card, by its generation: upscaling and DLAA on all of them, frame generation from RTX 40
/// on, several pictures to a frame on RTX 50. Frame generation needs Windows' GPU scheduling (`hags`).
fn dlss_can(c: &Card, hags: Option<bool>) -> Vec<&'static str> {
    let mut can = Vec::new();
    if c.arch.rtx() {
        can.extend(["dlss_sr", "dlaa"]);
        let most = if hags == Some(false) { 1 } else { c.arch.frame_generation() };
        if most >= 2 {
            can.push("dlss_fg");
        }
        if most > 2 {
            can.push("dlss_mfg");
        }
    }
    can
}

/// What the Classic engine does on a card it runs on, as this launcher has offered it so far (`options.rs`, `ROWS`
/// and `has`): NVIDIA's own by generation, AMD's FSR and Intel's XeSS as upscalers on any card (`suspect-gpu`'s
/// `fsr.rs`, `xess.rs`), and their frame generation (`fsrfg.rs`, `xefg.rs`) where the frame generation rows are
/// shown, which is on RTX cards. XeSS needs Intel's libraries beside the engine.
pub fn classic_can(c: &Card, hags: Option<bool>) -> Vec<&'static str> {
    let (rtx, mut can) = (c.arch.rtx(), dlss_can(c, hags));
    if rtx {
        can.push("ray_reconstruction");
    }
    if rtx && c.ray_tracing >= 10 {
        can.push("ray_tracing");
    }
    if c.arch != Arch::Unknown {
        can.push("reflex");
    }
    can.extend(["fsr_sr", "xess_sr"]);
    if rtx {
        can.extend(["fsr_fg", "xess_fg"]);
    }
    can
}

/// What Suspect Native does on a card it runs on (Darner v2026.12.25.01, `native/crates/darner-pc/src`): DLSS on
/// RTX cards and FSR on any card as upscalers (`panels/f1/base/settings.rs`, `upscaler`), DLSS's frame generation
/// on RTX 40 and 50 and FSR's at 2x on any card (`frame_generator`, `render/generate.rs`), Reflex on NVIDIA's
/// alone (`render/reflex.rs`), ray tracing from DXR 1.1 on (`render/card.rs`, `traces`) and Ray Reconstruction
/// with DLSS and ray tracing. It has no XeSS ("XeSS does nothing in this program"): an Arc card gets FSR. More
/// than 2x on an RTX 40 is its MFG unlocker's, off unless the player asks, and not said here.
pub fn native_can(c: &Card, hags: Option<bool>) -> Vec<&'static str> {
    let mut can = dlss_can(c, hags);
    if c.ray_tracing >= 11 {
        if c.arch.rtx() {
            can.push("ray_reconstruction");
        }
        can.push("ray_tracing");
    }
    if nvidias(c) {
        can.push("reflex");
    }
    can.extend(["fsr_sr", "fsr_fg"]);
    can
}

/// The same card for both engines: what a PC with one card has. (The tests' way in; [`read`] gives each its own.)
#[cfg_attr(not(test), allow(dead_code))]
pub fn features(card: Option<&Card>, hags: Option<bool>) -> Features {
    verdicts(card, card, hags)
}

/// `classic`: the Classic engine's card ([`pick`]); `native`: Suspect Native's ([`pick_native`]). The fields from
/// before 3.0.0 (`dlss` to `neural_rendering`) are the Classic engine's on its card, as they were.
pub fn verdicts(classic: Option<&Card>, native: Option<&Card>, hags: Option<bool>) -> Features {
    let (runs, runs_native) = (classic_verdict(classic, native.is_some()), native_verdict(native));
    let said = Features {
        verdict: match runs {
            "ok" => "ok",
            "no_gpu" | "no_nvidia" => "no_nvidia",
            _ => "unsupported",
        },
        classic: runs,
        native: runs_native,
        native_can: native.filter(|_| runs_native == "ok").map(|c| native_can(c, hags)).unwrap_or_default(),
        frame_generation: 1,
        frame_generation_why: "card",
        ..Features::default()
    };
    let Some(c) = classic else { return said };
    let rtx = c.arch.rtx();
    let most = c.arch.frame_generation();
    let (frame_generation, why) = if most < 2 {
        (1, "card")
    } else if hags == Some(false) {
        (1, "hags")
    } else {
        (most, "")
    };
    Features {
        classic_can: if runs == "ok" { classic_can(c, hags) } else { Vec::new() },
        dlss: rtx,
        dlaa: rtx,
        ray_reconstruction: rtx,
        reflex: c.arch != Arch::Unknown,
        frame_generation,
        frame_generation_why: why,
        ray_tracing: rtx && c.ray_tracing >= 10,
        neural_rendering: c.arch.neural_rendering(),
        ..said
    }
}

/// The oldest driver a maker's card is known to run a renderer of this kind with, and whether this one is at least
/// that: AMD Adrenalin 25.6.1, Intel 32.0.101.6877. `None`: no such number for the maker (NVIDIA's is looked at
/// elsewhere, `tools/notices.rs`), or the driver's version is not known. Never a reason to stop: these are the
/// numbers of Larp More Better's check before its native start (v0.9.0,
/// `launcher/apps/larp-launcher/src/native_preflight.rs`, `driver_check`; GPL-3.0), which warns and goes on. Darner
/// names no oldest driver.
pub fn driver_floor(c: &Card) -> Option<(&'static str, bool)> {
    let (floor, least): (&str, [u32; 4]) = match c.vendor {
        AMD => ("25.6.1 (32.0.21013.1000)", [32, 0, 21013, 1000]),
        INTEL => ("32.0.101.6877", [32, 0, 101, 6877]),
        _ => return None,
    };
    let parts: Vec<u32> = c.driver_windows.split('.').map(|p| p.parse().ok()).collect::<Option<_>>()?;
    Some((floor, parts.len() == 4 && parts[..] >= least[..]))
}

/// Windows' class of the graphics cards.
const DISPLAY: &str = "{4d36e968-e325-11ce-bfc1-08002be10318}";

/// The largest range of addresses Windows gave a card, in MB, as Device Manager lists them among its resources: the
/// window through which the processor sees the card's memory. It is 256 without Resizable BAR and more with it, whoever
/// made the card. Read-only; `None` when Windows does not say, or not all of it: the range left out may be that window.
fn window_mb(vendor: u32, device: u32) -> Option<u64> {
    const PRESENT: u32 = CM_GETIDLIST_FILTER_CLASS | CM_GETIDLIST_FILTER_PRESENT;
    let (class, card) = (HSTRING::from(DISPLAY), format!("VEN_{vendor:04X}&DEV_{device:04X}"));
    let (mut len, mut node, mut conf) = (0u32, 0u32, 0usize);
    let (mut most, mut whole): (Option<u64>, bool) = (None, true);
    // SAFETY: the buffers and their sizes are ours and live through each call; each handle is Windows' own and freed once.
    unsafe {
        if CM_Get_Device_ID_List_SizeW(&mut len, &class, PRESENT) != CR_SUCCESS {
            return None;
        }
        let mut ids = vec![0u16; len as usize];
        if CM_Get_Device_ID_ListW(&class, &mut ids, PRESENT) != CR_SUCCESS {
            return None;
        }
        let id = ids.split(|&c| c == 0).map(String::from_utf16_lossy).find(|id| id.to_ascii_uppercase().contains(&card))?;
        if CM_Locate_DevNodeW(&mut node, &HSTRING::from(id), CM_LOCATE_DEVNODE_NORMAL) != CR_SUCCESS || CM_Get_First_Log_Conf(Some(&mut conf), node, ALLOC_LOG_CONF) != CR_SUCCESS {
            return None;
        }
        // A range of 4 GB or more is of a kind of its own; what both say begins alike.
        for kind in [ResType_Mem, ResType_MemLarge] {
            let mut at = conf;
            loop {
                let (mut next, mut size) = (0usize, 0u32);
                let found = CM_Get_Next_Res_Des(&mut next, at, kind, None, 0);
                if at != conf {
                    CM_Free_Res_Des_Handle(at);
                }
                if found != CR_SUCCESS {
                    whole &= found == CR_NO_MORE_RES_DES;
                    break;
                }
                at = next;
                let sized = CM_Get_Res_Des_Data_Size(&mut size, at, 0) == CR_SUCCESS;
                let mut data = vec![0u8; (size as usize).max(std::mem::size_of::<MEM_DES>())];
                if sized && CM_Get_Res_Des_Data(at, data.as_mut_ptr().cast(), data.len() as u32, 0) == CR_SUCCESS {
                    let range = data.as_ptr().cast::<MEM_DES>().read_unaligned();
                    let (first, last) = (range.MD_Alloc_Base, range.MD_Alloc_End);
                    most = most.max(Some((last.saturating_sub(first) >> 20) + 1));
                } else {
                    whole = false;
                }
            }
        }
        CM_Free_Log_Conf_Handle(conf);
    }
    most.filter(|_| whole)
}

/// AMD's own name for its driver, `25.6.1`, as the driver leaves it in the card's entry of Windows' display class.
fn amd_driver(device: u32) -> Option<String> {
    let card = format!("ven_1002&dev_{device:04x}");
    (0..16).map(|i| format!(r"SYSTEM\CurrentControlSet\Control\Class\{DISPLAY}\{i:04}")).find_map(|entry| {
        let of = reg_string(HKEY_LOCAL_MACHINE, &entry, "MatchingDeviceId")?.to_ascii_lowercase();
        of.contains(&card).then(|| reg_string(HKEY_LOCAL_MACHINE, &entry, "RadeonSoftwareVersion")).flatten().filter(|v| !v.is_empty())
    })
}

pub(crate) fn reg_string(key: HKEY, sub: &str, value: &str) -> Option<String> {
    let (sub, value) = (HSTRING::from(sub), HSTRING::from(value));
    let mut buf = [0u16; 512];
    let mut size = (buf.len() * 2) as u32;
    // SAFETY: the buffer and its size in bytes are ours and live through the call.
    let r = unsafe { RegGetValueW(key, &sub, &value, RRF_RT_REG_SZ, None, Some(buf.as_mut_ptr().cast()), Some(&mut size)) };
    if r != ERROR_SUCCESS {
        return None;
    }
    let len = (size as usize / 2).min(buf.len());
    Some(String::from_utf16_lossy(&buf[..len]).trim_end_matches('\0').trim().to_string())
}

pub(crate) fn reg_dword(key: HKEY, sub: &str, value: &str) -> Option<u32> {
    let (sub, value) = (HSTRING::from(sub), HSTRING::from(value));
    let (mut v, mut size) = (0u32, 4u32);
    // SAFETY: a u32 and its size in bytes, ours for the call.
    let r = unsafe { RegGetValueW(key, &sub, &value, RRF_RT_REG_DWORD, None, Some((&mut v as *mut u32).cast()), Some(&mut size)) };
    (r == ERROR_SUCCESS).then_some(v)
}

/// The number in Windows' "Update Revision": four bytes, or eight with the number in the last four. 0 for anything else.
fn microcode_of(value: &[u8]) -> u32 {
    match value.len() {
        4 | 8 => value.last_chunk().map_or(0, |b| u32::from_le_bytes(*b)),
        _ => 0,
    }
}

/// The processor's microcode as Windows keeps it in the registry, 0 when it cannot be read.
fn microcode() -> u32 {
    let (sub, value) = (HSTRING::from(r"HARDWARE\DESCRIPTION\System\CentralProcessor\0"), HSTRING::from("Update Revision"));
    let mut buf = [0u8; 16];
    let mut size = buf.len() as u32;
    // SAFETY: the buffer and its size in bytes are ours and live through the call.
    let r = unsafe { RegGetValueW(HKEY_LOCAL_MACHINE, &sub, &value, RRF_RT_REG_BINARY, None, Some(buf.as_mut_ptr().cast()), Some(&mut size)) };
    if r == ERROR_SUCCESS { microcode_of(&buf[..(size as usize).min(buf.len())]) } else { 0 }
}

/// The microcode in which Intel corrected the instability of the Core desktop processors of [`unstable_intel`].
pub const MICROCODE_FIXED: u32 = 0x12B;

/// Whether `cpu` is one of the 24 Core desktop models of the 13th and 14th generations that Intel lists as unstable
/// until their microcode is [`MICROCODE_FIXED`]. The laptop ones (HX, H) and the smaller ones (T, i5-13600) are not.
fn unstable_intel(cpu: &str) -> bool {
    cpu.contains("Intel") && cpu.split(|c: char| !c.is_ascii_alphanumeric() && c != '-').any(|word| {
        let Some((family, model)) = word.split_once('-') else { return false };
        let Some(rest) = model.strip_prefix("13").or_else(|| model.strip_prefix("14")) else { return false };
        match family {
            "i9" => matches!(rest, "900" | "900F" | "900K" | "900KF" | "900KS"),
            "i7" => matches!(rest, "700" | "700F" | "700K" | "700KF" | "790F"),
            "i5" => matches!(rest, "600K" | "600KF"),
            _ => false,
        }
    })
}

/// Whether the processor needs its BIOS update. A microcode that could not be read is not taken for an old one.
pub fn old_microcode(pc: &Pc) -> bool {
    (1..MICROCODE_FIXED).contains(&pc.microcode) && unstable_intel(&pc.cpu)
}

/// Asks a D3D12 device for one feature structure.
///
/// # Safety
/// `T` is the structure `feature` documents.
unsafe fn ask<T: Copy>(device: &ID3D12Device, feature: D3D12_FEATURE, mut data: T) -> Option<T> {
    // SAFETY: the caller's contract; the structure and its size are ours.
    unsafe { device.CheckFeatureSupport(feature, (&mut data as *mut T).cast(), std::mem::size_of::<T>() as u32) }.ok().map(|()| data)
}

/// Fills in what Direct3D 12 says of the card (a device is made and dropped at once).
const WINDOWS_NT: &str = r"SOFTWARE\Microsoft\Windows NT\CurrentVersion";
/// The first Windows whose own Direct3D 12 answers for what Suspect Native asks of a card.
pub const WINDOWS_24H2: u32 = 26100;

fn windows_build() -> u32 {
    reg_string(HKEY_LOCAL_MACHINE, WINDOWS_NT, "CurrentBuild").and_then(|b| b.parse().ok()).unwrap_or(0)
}

/// Not Windows but Wine (Proton, Bottles), told by the function its ntdll has of its own.
fn wine() -> bool {
    // SAFETY: names of ours, and a library that is always there; the function is only looked for.
    unsafe { GetModuleHandleW(w!("ntdll.dll")).is_ok_and(|ntdll| GetProcAddress(ntdll, s!("wine_get_version")).is_some()) }
}

fn capabilities(adapter: &IDXGIAdapter1, card: &mut Card) {
    let mut device: Option<ID3D12Device> = None;
    // SAFETY: plain COM calls with owned results; each structure is the one its feature takes.
    unsafe {
        if D3D12CreateDevice(adapter, D3D_FEATURE_LEVEL_12_0, &mut device).is_err() {
            return;
        }
        let Some(device) = device else { return };
        card.feature_level_12 = true;
        card.feature_level = "12_0";
        // A runtime that does not know 12_2 refuses the whole question: asked again without it.
        let levels = [D3D_FEATURE_LEVEL_12_2, D3D_FEATURE_LEVEL_12_1, D3D_FEATURE_LEVEL_12_0];
        for known in [&levels[..], &levels[1..]] {
            let asked = D3D12_FEATURE_DATA_FEATURE_LEVELS { NumFeatureLevels: known.len() as u32, pFeatureLevelsRequested: known.as_ptr(), MaxSupportedFeatureLevel: D3D_FEATURE_LEVEL_12_0 };
            if let Some(l) = ask(&device, D3D12_FEATURE_FEATURE_LEVELS, asked) {
                card.feature_level = match l.MaxSupportedFeatureLevel {
                    D3D_FEATURE_LEVEL_12_2 => "12_2",
                    D3D_FEATURE_LEVEL_12_1 => "12_1",
                    _ => "12_0",
                };
                break;
            }
        }
        if let Some(o) = ask(&device, D3D12_FEATURE_D3D12_OPTIONS, D3D12_FEATURE_DATA_D3D12_OPTIONS::default()) {
            (card.binding_tier, card.tiled_tier) = (o.ResourceBindingTier.0 as u32, o.TiledResourcesTier.0 as u32);
        }
        // (What a Windows too old for the question says nothing about stays `None`.)
        // A "no" from before Windows 11 24H2 is of Windows' own Direct3D, which is older than the one Darner brings
        // with it (`native\D3D12`): it says nothing of the card either, and Darner asks again by itself.
        card.enhanced_barriers = ask(&device, D3D12_FEATURE_D3D12_OPTIONS12, D3D12_FEATURE_DATA_D3D12_OPTIONS12::default()).map(|o| o.EnhancedBarriersSupported.as_bool()).filter(|&has| has || windows_build() >= WINDOWS_24H2);
        if let Some(a) = ask(&device, D3D12_FEATURE_ARCHITECTURE1, D3D12_FEATURE_DATA_ARCHITECTURE1::default()) {
            card.integrated = a.UMA.as_bool();
        }
        if let Some(o) = ask(&device, D3D12_FEATURE_D3D12_OPTIONS7, D3D12_FEATURE_DATA_D3D12_OPTIONS7::default()) {
            card.mesh_shaders = o.MeshShaderTier != D3D12_MESH_SHADER_TIER_NOT_SUPPORTED;
        }
        if let Some(o) = ask(&device, D3D12_FEATURE_D3D12_OPTIONS5, D3D12_FEATURE_DATA_D3D12_OPTIONS5::default()) {
            card.ray_tracing = o.RaytracingTier.0 as u32;
        }
        if let Some(o) = ask(&device, D3D12_FEATURE_D3D12_OPTIONS16, D3D12_FEATURE_DATA_D3D12_OPTIONS16::default()) {
            card.rebar = o.GPUUploadHeapSupported.as_bool();
        }
        // (Wine lacks some of what `window_mb` calls, and ends a program that calls it.)
        if !card.rebar && !card.integrated && windows_build() >= WINDOWS_24H2 && !wine() {
            card.window_mb = window_mb(card.vendor, card.device);
        }
        // A runtime that does not know a model refuses the question: asked from the highest down.
        for model in [0x69, 0x68, 0x67, 0x66, 0x65, 0x60] {
            let asked = D3D12_FEATURE_DATA_SHADER_MODEL { HighestShaderModel: D3D_SHADER_MODEL(model) };
            if let Some(m) = ask(&device, D3D12_FEATURE_SHADER_MODEL, asked) {
                card.sm = m.HighestShaderModel.0 as u32;
                card.shader_model = format!("{}.{}", m.HighestShaderModel.0 >> 4, m.HighestShaderModel.0 & 0xf);
                break;
            }
        }
    }
}

/// Every graphics card with a driver of its own, in DXGI's order. `deep`: also ask Direct3D 12.
pub fn cards(deep: bool) -> Vec<Card> {
    let mut out: Vec<Card> = Vec::new();
    // SAFETY: plain COM calls on interfaces we own; descriptions are copied out.
    unsafe {
        let Ok(factory) = CreateDXGIFactory1::<IDXGIFactory1>() else { return out };
        // The order Windows gives a game its cards in: the dedicated one before the processor's own, or as the
        // player set it in Windows' graphics settings. Both engines take their card in it.
        let wanted: Vec<(u32, i32)> = factory.cast::<IDXGIFactory6>().map_or(Vec::new(), |f| {
            let all = (0..).map_while(|i| f.EnumAdapterByGpuPreference::<IDXGIAdapter1>(i, DXGI_GPU_PREFERENCE_HIGH_PERFORMANCE).ok());
            all.filter_map(|a| a.GetDesc1().ok()).map(|d| (d.AdapterLuid.LowPart, d.AdapterLuid.HighPart)).collect()
        });
        for i in 0.. {
            let Ok(adapter) = factory.EnumAdapters1(i) else { break };
            let Ok(desc) = adapter.GetDesc1() else { continue };
            if desc.Flags & (DXGI_ADAPTER_FLAG_SOFTWARE.0 as u32) != 0 || desc.VendorId == MICROSOFT {
                continue;
            }
            let end = desc.Description.iter().position(|&c| c == 0).unwrap_or(desc.Description.len());
            let mut card = Card {
                index: i,
                luid: (desc.AdapterLuid.HighPart, desc.AdapterLuid.LowPart),
                name: String::from_utf16_lossy(&desc.Description[..end]).trim().to_string(),
                vendor: desc.VendorId,
                device: desc.DeviceId,
                vram_mb: desc.DedicatedVideoMemory as u64 >> 20,
                shared_mb: desc.SharedSystemMemory as u64 >> 20,
                maker: maker(desc.VendorId),
                preference: wanted.iter().position(|&l| l == (desc.AdapterLuid.LowPart, desc.AdapterLuid.HighPart)).map_or(i, |at| at as u32),
                ..Card::default()
            };
            if out.iter().any(|o| o.vendor == card.vendor && o.device == card.device && o.name == card.name) {
                continue;
            }
            if let Ok(v) = adapter.CheckInterfaceSupport(&IDXGIDevice::IID) {
                let v = v as u64;
                let parts = [(v >> 48) as u16, (v >> 32) as u16, (v >> 16) as u16, v as u16];
                card.driver_windows = parts.map(|p| p.to_string()).join(".");
                card.driver = match card.vendor {
                    NVIDIA => nvidia_driver(parts),
                    AMD => amd_driver(card.device).unwrap_or_else(|| card.driver_windows.clone()),
                    _ => card.driver_windows.clone(),
                };
            }
            if card.vendor == NVIDIA {
                card.arch = arch_of(card.device, &card.name);
                card.arch_name = card.arch.name();
            } else {
                card.arch_name = family_of(card.vendor, card.device, &card.name);
            }
            if let Ok(a3) = adapter.cast::<IDXGIAdapter3>() {
                let mut info = DXGI_QUERY_VIDEO_MEMORY_INFO::default();
                if a3.QueryVideoMemoryInfo(0, DXGI_MEMORY_SEGMENT_GROUP_LOCAL, &mut info).is_ok() {
                    card.budget_mb = info.Budget >> 20;
                }
            }
            if deep {
                capabilities(&adapter, &mut card);
            }
            out.push(card);
        }
    }
    out
}

fn cores_threads() -> (u32, u32) {
    let threads = std::thread::available_parallelism().map_or(0, |n| n.get() as u32);
    let mut len = 0u32;
    // SAFETY: the first call only asks for the size.
    let _ = unsafe { GetLogicalProcessorInformation(None, &mut len) };
    let item = std::mem::size_of::<SYSTEM_LOGICAL_PROCESSOR_INFORMATION>() as u32;
    let mut items = vec![SYSTEM_LOGICAL_PROCESSOR_INFORMATION::default(); (len / item) as usize + 1];
    // SAFETY: `items` holds at least `len` bytes.
    if len == 0 || unsafe { GetLogicalProcessorInformation(Some(items.as_mut_ptr()), &mut len) }.is_err() {
        return (0, threads);
    }
    let used = ((len / item) as usize).min(items.len());
    (items[..used].iter().filter(|i| i.Relationship == RelationProcessorCore).count() as u32, threads)
}

/// Total RAM, free RAM and what the system still lets programs commit, in MiB.
pub fn memory_now() -> Option<(u64, u64, u64)> {
    let mut mem = MEMORYSTATUSEX { dwLength: std::mem::size_of::<MEMORYSTATUSEX>() as u32, ..Default::default() };
    // SAFETY: our structure with its length set.
    unsafe { GlobalMemoryStatusEx(&mut mem) }.ok()?;
    Some((mem.ullTotalPhys >> 20, mem.ullAvailPhys >> 20, mem.ullAvailPageFile >> 20))
}

pub fn free_gb(path: &std::path::Path) -> Option<u64> {
    let mut at = path;
    while !at.exists() {
        at = at.parent()?;
    }
    let p = HSTRING::from(at.as_os_str());
    let mut free = 0u64;
    // SAFETY: a path string and an out value, ours for the call.
    unsafe { GetDiskFreeSpaceExW(&p, Some(&mut free), None, None) }.ok()?;
    Some(free >> 30)
}

pub fn read() -> Pc {
    let mut cards = cards(true);
    let mut pc = Pc::default();
    pc.native_card = pick_native(&cards).map(|i| cards[i].clone());
    let picked = pick(&cards).map(|i| cards.remove(i));
    pc.hybrid = picked.is_some() && !cards.is_empty();
    pc.others = cards;
    // HwSchMode: 2 on, 1 off; missing: the driver's choice, not known here.
    pc.hags = reg_dword(HKEY_LOCAL_MACHINE, r"SYSTEM\CurrentControlSet\Control\GraphicsDrivers", "HwSchMode").map(|v| v == 2);
    pc.features = verdicts(picked.as_ref(), pc.native_card.as_ref(), pc.hags);
    pc.card = picked;
    let mut mode = DEVMODEW { dmSize: std::mem::size_of::<DEVMODEW>() as u16, ..Default::default() };
    // SAFETY: the primary display's current mode into our structure.
    if unsafe { EnumDisplaySettingsW(PCWSTR::null(), ENUM_CURRENT_SETTINGS, &mut mode) }.as_bool() {
        (pc.width, pc.height, pc.refresh) = (mode.dmPelsWidth, mode.dmPelsHeight, mode.dmDisplayFrequency);
    }
    pc.cpu = reg_string(HKEY_LOCAL_MACHINE, r"HARDWARE\DESCRIPTION\System\CentralProcessor\0", "ProcessorNameString").unwrap_or_default();
    pc.microcode = microcode();
    (pc.cores, pc.threads) = cores_threads();
    if let Some((total, free, commit)) = memory_now() {
        (pc.ram_mb, pc.free_ram_mb, pc.commit_free_mb) = (total, free, commit);
    }
    let nt = WINDOWS_NT;
    let build = reg_string(HKEY_LOCAL_MACHINE, nt, "CurrentBuild").unwrap_or_default();
    pc.windows = match reg_dword(HKEY_LOCAL_MACHINE, nt, "UBR") {
        Some(ubr) if !build.is_empty() => format!("{build}.{ubr}"),
        _ => build,
    };
    pc
}

#[cfg(test)]
mod tests {
    use super::*;

    fn card(name: &str, vendor: u32, device: u32, vram_mb: u64) -> Card {
        let arch = if vendor == NVIDIA { arch_of(device, name) } else { Arch::Unknown };
        Card { name: name.into(), vendor, device, vram_mb, arch, feature_level_12: true, mesh_shaders: arch >= Arch::TuringGtx, ray_tracing: if arch.rtx() { 11 } else { 0 }, ..Card::default() }
    }

    #[test]
    fn should_tell_the_architecture_by_device_id_and_then_by_name() {
        assert_eq!(arch_of(0x2484, "NVIDIA GeForce RTX 3070"), Arch::Ampere);
        assert_eq!(arch_of(0x2520, "NVIDIA GeForce RTX 3060 Laptop GPU"), Arch::Ampere);
        assert_eq!(arch_of(0x2702, "NVIDIA GeForce RTX 4080 SUPER"), Arch::Ada);
        assert_eq!(arch_of(0x2B85, "NVIDIA GeForce RTX 5090"), Arch::Blackwell);
        assert_eq!(arch_of(0x1F82, "NVIDIA GeForce GTX 1650"), Arch::TuringGtx);
        assert_eq!(arch_of(0x2184, "NVIDIA GeForce GTX 1660"), Arch::TuringGtx);
        assert_eq!(arch_of(0x1B80, "NVIDIA GeForce GTX 1080"), Arch::Older);
        assert_eq!(arch_of(0x9999, "NVIDIA GeForce RTX 5070"), Arch::Blackwell);
        assert_eq!(arch_of(0x9999, "NVIDIA something new"), Arch::Unknown);
    }

    #[test]
    fn should_write_the_driver_as_nvidia_does() {
        assert_eq!(nvidia_driver([32, 0, 16, 2147]), "621.47");
        assert_eq!(nvidia_driver([32, 0, 16, 2140]), "621.40");
        assert_eq!(nvidia_driver([31, 0, 15, 5]), "500.05");
    }

    #[test]
    fn should_take_the_dedicated_nvidia_card_of_a_laptop_with_two() {
        let cards = [card("AMD Radeon(TM) Graphics", 0x1002, 0x1638, 512), card("NVIDIA GeForce RTX 3060 Laptop GPU", NVIDIA, 0x2520, 6144)];
        assert_eq!(pick(&cards), Some(1));
        let two = [card("NVIDIA T400", NVIDIA, 0x1FB2, 2048), card("NVIDIA GeForce RTX 3070", NVIDIA, 0x2484, 8192)];
        assert_eq!(pick(&two), Some(1));
        assert_eq!(pick(&[card("AMD Radeon RX 7800 XT", 0x1002, 0x747E, 16384)]), None);
        assert_eq!(features(None, None).verdict, "no_nvidia");
    }

    #[test]
    fn should_offer_only_what_the_card_does() {
        let f = |name: &str, id: u32, hags| features(Some(&card(name, NVIDIA, id, 8192)), hags);
        let rtx30 = f("NVIDIA GeForce RTX 3070", 0x2484, Some(true));
        assert!(rtx30.dlss && rtx30.dlaa && rtx30.reflex && rtx30.ray_tracing && rtx30.verdict == "ok");
        assert_eq!((rtx30.frame_generation, rtx30.frame_generation_why), (1, "card"));
        let rtx40 = f("NVIDIA GeForce RTX 4080 SUPER", 0x2702, Some(true));
        assert_eq!((rtx40.frame_generation, rtx40.frame_generation_why), (2, ""));
        assert_eq!(f("NVIDIA GeForce RTX 4080 SUPER", 0x2702, Some(false)).frame_generation_why, "hags");
        assert_eq!(f("NVIDIA GeForce RTX 5080", 0x2C02, None).frame_generation, 6);
        assert_eq!(f("NVIDIA GeForce RTX 5080", 0x2C02, None).neural_rendering, "native", "DLSS 5 as NVIDIA's driver makes it today");
        let rtx20 = f("NVIDIA GeForce RTX 2070", 0x1F07, Some(true));
        for older in [&rtx20, &rtx30, &rtx40] {
            assert_eq!(older.neural_rendering, "driver", "DLSS 5 asked of the driver on every RTX card");
        }
        let gtx16 = f("NVIDIA GeForce GTX 1660", 0x2184, None);
        assert!(!gtx16.dlss && !gtx16.ray_tracing && gtx16.reflex && gtx16.verdict == "ok" && gtx16.neural_rendering.is_empty());
        assert_eq!(f("NVIDIA GeForce GTX 1080", 0x1B80, None).verdict, "unsupported");
    }

    /// A card as a current driver answers Direct3D 12 for it. Simulated: no AMD or Intel card was asked on a real PC.
    fn sim(name: &str, vendor: u32, device: u32, vram_mb: u64, mesh: bool, rays: u32) -> Card {
        Card { mesh_shaders: mesh, ray_tracing: rays, sm: 0x68, binding_tier: 3, tiled_tier: 3, enhanced_barriers: Some(true), rebar: true, ..card(name, vendor, device, vram_mb) }
    }
    fn both(c: &Card) -> (&'static str, &'static str, &'static str) {
        let f = features(Some(c), Some(true));
        (f.classic, f.native, f.verdict)
    }

    const NATIVE_RTX: [&str; 7] = ["dlss_sr", "dlaa", "ray_reconstruction", "ray_tracing", "reflex", "fsr_sr", "fsr_fg"];
    const CLASSIC_RTX: [&str; 9] = ["dlss_sr", "dlaa", "ray_reconstruction", "ray_tracing", "reflex", "fsr_sr", "xess_sr", "fsr_fg", "xess_fg"];

    #[test]
    fn should_run_both_engines_on_nvidia_cards_and_offer_each_what_its_generation_has() {
        let rtx3070 = sim("NVIDIA GeForce RTX 3070", NVIDIA, 0x2484, 8192, true, 11);
        let f = features(Some(&rtx3070), Some(true));
        assert_eq!((f.classic, f.native, f.verdict), ("ok", "ok", "ok"));
        assert_eq!((f.native_can, f.classic_can), (NATIVE_RTX.to_vec(), CLASSIC_RTX.to_vec()), "no frame generation of NVIDIA's on an RTX 30");

        // DXR 1.0 through its driver: no engine traces rays with it.
        let gtx1660 = sim("NVIDIA GeForce GTX 1660", NVIDIA, 0x2184, 6144, true, 10);
        let f = features(Some(&gtx1660), Some(true));
        assert_eq!((f.classic, f.native, f.verdict), ("ok", "ok", "ok"));
        assert_eq!((f.native_can, f.classic_can), (vec!["reflex", "fsr_sr", "fsr_fg"], vec!["reflex", "fsr_sr", "xess_sr"]));

        let rtx5070 = sim("NVIDIA GeForce RTX 5070", NVIDIA, 0x2F04, 12288, true, 11);
        let f = features(Some(&rtx5070), Some(true));
        assert_eq!((f.classic, f.native, f.frame_generation), ("ok", "ok", 6));
        assert_eq!(f.native_can, ["dlss_sr", "dlaa", "dlss_fg", "dlss_mfg", "ray_reconstruction", "ray_tracing", "reflex", "fsr_sr", "fsr_fg"]);
        assert_eq!(f.classic_can, ["dlss_sr", "dlaa", "dlss_fg", "dlss_mfg", "ray_reconstruction", "ray_tracing", "reflex", "fsr_sr", "xess_sr", "fsr_fg", "xess_fg"]);
        // Without Windows' GPU scheduling NVIDIA generates nothing, in either engine; FSR still does.
        let f = features(Some(&rtx5070), Some(false));
        assert_eq!((f.native_can, f.classic_can), (NATIVE_RTX.to_vec(), CLASSIC_RTX.to_vec()));

        let rtx4070 = features(Some(&sim("NVIDIA GeForce RTX 4070", NVIDIA, 0x2786, 12288, true, 11)), None);
        assert!(rtx4070.native_can.contains(&"dlss_fg") && !rtx4070.native_can.contains(&"dlss_mfg"), "2x on an RTX 40");
    }

    #[test]
    fn should_run_native_on_amd_and_intel_cards_whatever_classic_says() {
        for (name, vendor, device, vram_mb, family) in [
            ("AMD Radeon RX 6700 XT", AMD, 0x73DF, 12288, "RDNA 2"),
            ("AMD Radeon RX 6800 XT", AMD, 0x73BF, 16384, "RDNA 2"),
            ("AMD Radeon RX 7800 XT", AMD, 0x747E, 16384, "RDNA 3"),
            ("AMD Radeon RX 9070 XT", AMD, 0x7550, 16384, "RDNA 4"),
            ("Intel(R) Arc(TM) A770 Graphics", INTEL, 0x56A0, 16384, "Arc A"),
            ("Intel(R) Arc(TM) B580 Graphics", INTEL, 0xE20B, 12288, "Arc B"),
        ] {
            let c = sim(name, vendor, device, vram_mb, true, 11);
            assert_eq!(c.is_rdna2(), family == "RDNA 2", "{name}");
            let f = features(Some(&c), Some(true));
            assert_eq!((f.classic, f.native, f.verdict), ("no_nvidia", "ok", "no_nvidia"), "{name}");
            // FSR is what Darner has for them: no DLSS, no Reflex, and no XeSS on an Arc either.
            assert_eq!(f.native_can, ["ray_tracing", "fsr_sr", "fsr_fg"], "{name}");
            assert!(f.classic_can.is_empty() && !f.dlss && !f.reflex && !f.ray_tracing && f.frame_generation == 1, "{name}");
            assert_eq!(family_of(vendor, device, name), family, "{name}");
            // Neither Resizable BAR nor ray tracing is asked for.
            assert_eq!(native_verdict(Some(&Card { rebar: false, ray_tracing: 0, ..c.clone() })), "ok", "{name}");
            assert_eq!(native_can(&Card { ray_tracing: 10, ..c }, None), ["fsr_sr", "fsr_fg"], "{name}: DXR 1.0 traces nothing");
        }
        assert_eq!((maker(NVIDIA), maker(AMD), maker(INTEL), maker(0x1414)), ("nvidia", "amd", "intel", ""));
        assert_eq!((family_of(INTEL, 0x7D55, "Intel(R) Arc(TM) Graphics"), family_of(INTEL, 0x9A49, "Intel(R) Iris(R) Xe Graphics"), family_of(AMD, 0x67DF, "Radeon RX 580 Series")), ("Arc", "", ""));
    }

    #[test]
    fn should_say_why_a_card_is_not_enough_for_each_engine() {
        assert_eq!(both(&card("NVIDIA GeForce GTX 1080", NVIDIA, 0x1B80, 8192)), ("no_mesh_shaders", "no_mesh_shaders", "unsupported"));
        let rx580 = Card { sm: 0x67, binding_tier: 3, tiled_tier: 3, enhanced_barriers: Some(true), ..card("Radeon RX 580 Series", AMD, 0x67DF, 8192) };
        assert_eq!(both(&rx580), ("no_nvidia", "no_mesh_shaders", "no_nvidia"));
        let no_device = Card { feature_level_12: false, ..card("Intel(R) HD Graphics 4000", INTEL, 0x0166, 0) };
        assert_eq!(both(&no_device), ("no_nvidia", "no_dx12", "no_nvidia"));
        assert_eq!(both(&Card { feature_level_12: false, ..card("NVIDIA GeForce GTX 680", NVIDIA, 0x1180, 2048) }), ("no_dx12", "no_dx12", "unsupported"));
        let none = features(None, None);
        assert_eq!((none.classic, none.native, none.verdict), ("no_gpu", "no_gpu", "no_nvidia"));
        assert_eq!(classic_verdict(None, true), "no_nvidia", "cards, and none of NVIDIA's");

        // Darner's own questions, one at a time, on a card that has the rest.
        let enough = sim("AMD Radeon RX 7800 XT", AMD, 0x747E, 16384, true, 11);
        let lacks = |c: Card| native_verdict(Some(&c));
        assert_eq!(lacks(Card { binding_tier: 2, ..enough.clone() }), "gpu_old");
        assert_eq!(lacks(Card { tiled_tier: 1, ..enough.clone() }), "gpu_old");
        assert_eq!(lacks(Card { sm: 0x65, ..enough.clone() }), "sm_old");
        assert_eq!(lacks(Card { enhanced_barriers: Some(false), ..enough.clone() }), "driver_old");
        // Windows 10's own Direct3D knows neither: Darner brings a newer one, so this is not held against the card.
        assert_eq!(lacks(Card { sm: 0x65, enhanced_barriers: None, ..enough.clone() }), "ok");
        // What stops the Classic engine never stops Native, and the other way round.
        let rtx_old_driver = Card { enhanced_barriers: Some(false), ..sim("NVIDIA GeForce RTX 3070", NVIDIA, 0x2484, 8192, true, 11) };
        assert_eq!(both(&rtx_old_driver), ("ok", "driver_old", "ok"));
        let f = features(Some(&rtx_old_driver), Some(true));
        assert!(f.native_can.is_empty() && f.classic_can == CLASSIC_RTX, "nothing is offered for an engine that does not run");
    }

    #[test]
    fn should_take_for_native_the_first_card_of_windows_order_that_can_run_it() {
        let at = |preference: u32, c: Card| Card { preference, ..c };
        // A laptop: the processor's graphics listed first, the dedicated card first in the order for games.
        let intel_nvidia = [
            at(1, Card { integrated: true, ..sim("Intel(R) UHD Graphics", INTEL, 0x9BC4, 128, false, 0) }),
            at(0, sim("NVIDIA GeForce RTX 3060 Laptop GPU", NVIDIA, 0x2520, 6144, true, 11)),
        ];
        assert_eq!((pick(&intel_nvidia), pick_native(&intel_nvidia)), (Some(1), Some(1)));
        // An AMD laptop: both can, the dedicated one draws; the Classic engine has no card.
        let amd_amd = [
            at(1, Card { integrated: true, ..sim("AMD Radeon(TM) 680M", AMD, 0x1681, 512, true, 11) }),
            at(0, sim("AMD Radeon RX 6700M", AMD, 0x73DF, 10240, true, 11)),
        ];
        assert_eq!((pick(&amd_amd), pick_native(&amd_amd)), (None, Some(1)));
        let f = verdicts(None, Some(&amd_amd[1]), Some(true));
        assert_eq!((f.classic, f.native, f.verdict), ("no_nvidia", "ok", "no_nvidia"));
        assert_eq!(f.native_can, ["ray_tracing", "fsr_sr", "fsr_fg"]);
        // Each engine by its own card: an NVIDIA card too old for both, beside graphics in the processor that Native runs on.
        let old_nvidia = [
            at(0, card("NVIDIA GeForce GTX 1050", NVIDIA, 0x1C8D, 4096)),
            at(1, Card { integrated: true, ..sim("Intel(R) Arc(TM) Graphics", INTEL, 0x7D55, 128, true, 11) }),
        ];
        assert_eq!((pick(&old_nvidia), pick_native(&old_nvidia)), (Some(0), Some(1)));
        let f = verdicts(Some(&old_nvidia[0]), Some(&old_nvidia[1]), None);
        assert_eq!((f.classic, f.native, f.verdict), ("no_mesh_shaders", "ok", "unsupported"));
        // None can: the first of the order, so that what it lacks is said. No card: none.
        let neither = [at(1, card("Intel(R) HD Graphics 630", INTEL, 0x5912, 128)), at(0, card("Radeon RX 580 Series", AMD, 0x67DF, 8192))];
        assert_eq!((pick_native(&neither), pick_native(&[])), (Some(1), None));
        let pc = Pc { card: Some(intel_nvidia[1].clone()), native_card: Some(amd_amd[1].clone()), features: verdicts(Some(&intel_nvidia[1]), Some(&amd_amd[1]), None), ..Pc::default() };
        assert_eq!((pc.card_for(false).map(|c| c.vendor), pc.card_for(true).map(|c| c.vendor), pc.verdict_for(false), pc.verdict_for(true)), (Some(NVIDIA), Some(AMD), "ok", "ok"));
    }

    #[test]
    fn should_know_the_oldest_driver_of_amd_and_intel_and_none_for_others() {
        let with = |vendor: u32, driver: &str| driver_floor(&Card { vendor, driver_windows: driver.into(), ..Card::default() }).map(|f| f.1);
        assert_eq!((with(AMD, "32.0.21013.1000"), with(AMD, "32.0.21013.999"), with(AMD, "32.0.21025.1")), (Some(true), Some(false), Some(true)));
        assert_eq!((with(INTEL, "32.0.101.6877"), with(INTEL, "32.0.101.6876"), with(INTEL, "31.0.101.9999")), (Some(true), Some(false), Some(false)));
        assert_eq!((with(NVIDIA, "32.0.16.2147"), with(AMD, ""), with(AMD, "32.0.x.1"), with(0x1414, "10.0.1.1")), (None, None, None, None));
    }

    #[test]
    fn should_read_the_microcode_as_windows_keeps_it() {
        assert_eq!(microcode_of(&[0, 0, 0, 0, 0x2B, 1, 0, 0]), 0x12B);
        assert_eq!(microcode_of(&[0x1D, 1, 0, 0]), 0x11D);
        for other in [&[][..], &[1, 2, 3], &[1; 5], &[1; 16]] {
            assert_eq!(microcode_of(other), 0, "{other:?}");
        }
    }

    #[test]
    fn should_know_the_intel_processors_that_need_their_bios_update() {
        let old = |cpu: &str, microcode: u32| old_microcode(&Pc { cpu: cpu.into(), microcode, ..Pc::default() });
        let mut listed = 0;
        for (family, models) in [("i9", &["900", "900F", "900K", "900KF", "900KS"][..]), ("i7", &["700", "700F", "700K", "700KF", "790F"]), ("i5", &["600K", "600KF"])] {
            for (model, name) in models.iter().flat_map(|m| [(m, "13th Gen Intel(R) Core(TM)"), (m, "Intel(R) Core(TM)")]) {
                let cpu = format!("{name} {family}-{}{model}", if name.starts_with("13") { 13 } else { 14 });
                assert!(old(&cpu, 1) && old(&cpu, 0x11D) && old(&cpu, 0x129) && old(&cpu, 0x12A), "{cpu}");
                assert!(!old(&cpu, 0x12B) && !old(&cpu, 0x12F) && !old(&cpu, u32::MAX), "{cpu}: corrected");
                assert!(!old(&cpu, 0), "{cpu}: not read");
                listed += 1;
            }
        }
        assert_eq!(listed, 24);
        assert!(old("13th Gen Intel(R) Core(TM) i9-13900K @ 3.00GHz", 0x129), "with its speed after it");
        for cpu in [
            "13th Gen Intel(R) Core(TM) i9-13980HX", "13th Gen Intel(R) Core(TM) i9-13900HX", "Intel(R) Core(TM) i9-14900HX", "13th Gen Intel(R) Core(TM) i9-13900T",
            "13th Gen Intel(R) Core(TM) i7-13700H", "13th Gen Intel(R) Core(TM) i7-13700T", "13th Gen Intel(R) Core(TM) i5-13600", "13th Gen Intel(R) Core(TM) i5-13400F",
            "12th Gen Intel(R) Core(TM) i9-12900K", "Intel(R) Core(TM) i7-1370P", "Intel(R) Core(TM) Ultra 9 285K", "AMD Ryzen 9 7950X 16-Core Processor", "",
        ] {
            assert!(!old(cpu, 0x11D), "{cpu}");
        }
    }

    /// Reads this PC (run with --ignored).
    #[test]
    #[ignore]
    fn reads_this_pc() {
        println!("{:#?}", read());
    }
}
