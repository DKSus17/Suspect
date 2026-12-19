//! Reflex (NVIDIA's low latency mode): the driver holds the title's update
//! thread at the start of a game tick until the card can take the frame that
//! tick makes, so the frame's input is read as late as it can be and no
//! frame waits in the queue behind another.
//!
//! The driver needs two things from an application: a call in which it may
//! sleep, just before a frame's simulation reads its input, and markers that
//! say where a frame's simulation, its submission and its present begin and
//! end, each with the frame's number. The title has neither (a console has
//! no such driver), so the layer gives both from what it knows of the
//! title's frame:
//!
//! - The sleep and the simulation's markers stand around the title's
//!   in-game tick (`bogdy_game::hooks::Hooks::ingame_tick`), on its update
//!   thread: the tick runs the job graph that reads the pads, updates the
//!   game, then waits for the render thread and builds the frame's draws.
//! - The submission begins where the title's submit thread begins a frame
//!   (the origin event, [`crate::frame`]) and ends at its present; the
//!   present's markers stand around the layer's present of it. With frame
//!   generation that is where the frame is handed over: the driver puts the
//!   number on the swap chain's next present, whichever picture that shows.
//!
//! A frame's number is given at its tick and has to stand on its present,
//! which another thread makes a tick or two later. It goes there with the
//! frame, by the three places where the title hands a frame on:
//!
//! - The update thread flips the frame heaps once in the tick, when the
//!   render thread has finished the frame before and before it is let into
//!   this one ([`frame_built`]): the tick's number waits there for the
//!   render thread. A number still waiting from an earlier flip is of a
//!   frame the render thread never began.
//! - The render thread begins a frame by posting its token item to the
//!   submit thread ([`frame_posted`], `Hooks::post_frame_token`): the
//!   number joins a queue in the items' order, or with no number waiting
//!   (a frame no tick built: the loading screen) a new one does.
//! - The submit thread runs that item as the origin event and takes the
//!   queue's oldest number; the present that follows carries it.
//!
//! A tick that builds no frame (a change of the game's state) marks a
//! simulation whose number no present takes.
//!
//! The calls are NVAPI's (`nvapi64.dll`): the driver's own on Windows, and
//! under Proton dxvk-nvapi's, which hands them to vkd3d-proton's low latency
//! device (`VK_NV_low_latency2`). dxvk-nvapi numbers the frames anew in the
//! order it first sees each; vkd3d-proton takes the number 0 as none,
//! expects the presents' numbers to rise, and gives each submission the
//! lowest number of a simulation start above the last present's end. Numbers
//! from one counter, first marked at their ticks and presented in the ticks'
//! order, meet all of it; where frames of ticks and frames of none mix (into
//! and out of the loading screen) a present can come out of order, and
//! vkd3d-proton then leaves it without a number.
//!
//! `SUSPECT_REFLEX_MARKERS=work` (read once; `legacy`, the default, as above)
//! moves the markers (ported code: see NOTICE.md): without Streamline a
//! tick's number is drawn behind the driver's sleep and only ticks draw
//! numbers, so a frame no tick built (the loading screen) goes without
//! markers; the submission starts with the frame's first work sent to the
//! card behind the waits for the flights ahead of it ([`StartPending`],
//! [`queue_turn`]), which the driver would otherwise count as the
//! application's submitting time, and ends once the present's copy is sent
//! ([`submitted`]); the present's markers stand around the swap chain's call
//! ([`around_present`]), with frame generation around the first picture the
//! presenting thread sends, none on the pacer's thread, and a frame whose
//! swap chain call this thread does not make is given the markers it owes at
//! the title's present's return.
//!
//! `SUSPECT_REFLEX_FG_OPTIMIZE=0` (on by default) has Streamline's Reflex not
//! use the markers to optimise while DLSS frame generation is asked for
//! (ported code: see NOTICE.md); given again when that changes.
//!
//! The mode is asked for ([`set`]: off, on, or on with boost, which also
//! holds the card at its highest clock whatever the load) by the layer's
//! settings, at the start and from its menu while the title runs. What is
//! asked for is given to the driver by the title's thread that next comes
//! to a tick, an origin event or a present, so these calls are first made
//! where the host device is sure to be there. Under Proton NVAPI is not
//! loaded at all while the mode stays off; on Windows the driver profile
//! has loaded it before the device (`crate::nvprofile`).

use std::cell::Cell;
use std::collections::VecDeque;
use std::ffi::c_void;
use std::sync::atomic::{AtomicBool, AtomicU8, AtomicU64, Ordering::Relaxed};
use std::sync::{Mutex, OnceLock, PoisonError};
use std::time::Instant;

use windows::core::Interface;

/// NVAPI's functions, by their numbers for `nvapi_QueryInterface`.
const INITIALIZE: u32 = 0x0150_E828;
const SET_SLEEP_MODE: u32 = 0xAC1C_A9E0;
const SLEEP: u32 = 0x852C_D1D2;
const SET_LATENCY_MARKER: u32 = 0xD998_4C05;

/// `NV_SET_SLEEP_MODE_PARAMS_V1`.
#[repr(C)]
struct SleepMode {
    version: u32,
    low_latency: u8,
    boost: u8,
    /// The shortest frame the driver's sleep allows, 0 for no limit.
    minimum_interval_us: u32,
    use_markers: u8,
    use_min_queue_time: u8,
    reserved: [u8; 30],
}

/// `NV_LATENCY_MARKER_PARAMS_V1`.
#[repr(C)]
struct Marker {
    version: u32,
    frame: u64,
    kind: u32,
    reserved0: u64,
    reserved: [u8; 56],
}

const _: () = assert!(size_of::<SleepMode>() == 44 && size_of::<Marker>() == 88);

/// A structure's version word: its size, and version 1 above it.
pub(crate) const fn version<T>() -> u32 {
    size_of::<T>() as u32 | 1 << 16
}

/// `NV_LATENCY_MARKER_TYPE`.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[repr(u32)]
enum Kind {
    SimulationStart = 0,
    SimulationEnd = 1,
    SubmitStart = 2,
    SubmitEnd = 3,
    PresentStart = 4,
    PresentEnd = 5,
}

struct Api {
    /// The host device (it lives as long as the process), as NVAPI takes it.
    device: usize,
    set_sleep_mode: unsafe extern "C" fn(*mut c_void, *mut SleepMode) -> i32,
    sleep: unsafe extern "C" fn(*mut c_void) -> i32,
    marker: unsafe extern "C" fn(*mut c_void, *mut Marker) -> i32,
}

/// What the driver's low latency mode is asked to be.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
#[repr(u8)]
pub enum Mode {
    Off = 0,
    On = 1,
    /// On, and the card held at its highest clock.
    Boost = 2,
}

/// NVAPI's calls, or why there are none; looked for when the mode is first
/// asked to be on.
static API: OnceLock<Result<Api, String>> = OnceLock::new();
/// The mode asked for, the one last given to the driver (`NONE` before the
/// first), and whether the driver has the mode on.
static WANTED: AtomicU8 = AtomicU8::new(Mode::On as u8);
static GIVEN: AtomicU8 = AtomicU8::new(NONE);
static ACTIVE: AtomicBool = AtomicBool::new(false);
const NONE: u8 = u8::MAX;

/// Asks for `mode`, from any thread at any time.
pub fn set(mode: Mode) {
    WANTED.store(mode as u8, Relaxed);
}

/// For the settings menu: how the mode stands now.
pub fn status() -> String {
    use bogdy_core::i18n::{format, known, text};
    let (wanted, paused) = effective_now();
    let off = wanted == Mode::Off as u8;
    if paused {
        return if WANTED.load(Relaxed) != Mode::Off as u8 { text("status.reflex_paused").to_owned() } else { String::new() };
    }
    if GIVEN.load(Relaxed) != wanted {
        return text("status.reflex_next_frame").to_owned();
    }
    match API.get() {
        Some(Err(why)) if !off => format("status.not_there", &[&known("status.why", why)]),
        _ if !off && !ACTIVE.load(Relaxed) => text("status.reflex_refused").to_owned(),
        _ => String::new(),
    }
}

/// How Reflex stands this moment ([`crate::running`]): the mode the driver
/// took, which DLSS frame generation turns on where it was asked off.
pub(crate) fn standing() -> crate::running::State {
    use crate::running::State;
    use bogdy_core::i18n::{format, text};
    let wanted = WANTED.load(Relaxed);
    let off = wanted == Mode::Off as u8;
    if effective_now().1 {
        return if off { State::Off } else { State::Held(text("running.why.reflex_xess").to_owned()) };
    }
    let given = GIVEN.load(Relaxed);
    if given == NONE || given == Mode::Off as u8 {
        return match API.get() {
            _ if off => State::Off,
            Some(Err(_)) if !crate::streamline::active() => State::Held(text("running.why.reflex_missing").to_owned()),
            _ => State::Held(text("running.why.starting").to_owned()),
        };
    }
    if !ACTIVE.load(Relaxed) {
        return State::Held(text("running.why.reflex_refused").to_owned());
    }
    let mode = text(if given == Mode::Boost as u8 { "menu.choice.boost" } else { "menu.choice.on" });
    State::On(if off { format("running.reflex_for_fg", &[&mode]) } else { mode.to_owned() })
}

/// `SUSPECT_REFLEX_WITH_XEFG=1` overrides the automatic pause of NVAPI Reflex while
/// Intel XeSS Frame Generation (which runs its own XeLL pacer and doubles DXGI
/// presents) is active.
fn reflex_with_xefg() -> bool {
    static ON: OnceLock<bool> = OnceLock::new();
    *ON.get_or_init(|| std::env::var_os("SUSPECT_REFLEX_WITH_XEFG").is_some_and(|v| v == "1"))
}

/// Where the calls go: Streamline's where it is set up
/// (`crate::streamline`: DLSS frame generation needs Reflex to go through
/// it), else NVAPI's.
#[derive(Clone, Copy)]
enum Backend {
    Nvapi(&'static Api),
    Streamline,
}

/// Effective Reflex mode:
/// - While Intel XeSS FG is active (running its own XeLL pacer on a proxy swap
///   chain), pause raw NVAPI Reflex so the two sleepers do not fight over
///   mismatched DXGI present counts (#224).
/// - While NVIDIA DLSS Frame Generation through Streamline is enabled, promote
///   `Off` to `On` because DLSS-G requires Reflex.
fn effective(wanted: u8, reserved: bool, force: bool, dlss: bool) -> (u8, bool) {
    if reserved && !force {
        (Mode::Off as u8, true)
    } else if wanted == Mode::Off as u8 && dlss {
        (Mode::On as u8, false)
    } else {
        (wanted, false)
    }
}

/// `SUSPECT_REFLEX_FG_OPTIMIZE`, read once: on unless `0`, `off`, `false` or `no`.
fn optimize_with_fg_asked() -> bool {
    static ON: OnceLock<bool> = OnceLock::new();
    *ON.get_or_init(|| parse_optimize(bogdy_core::switches::var("SUSPECT_REFLEX_FG_OPTIMIZE").as_deref()))
}

fn parse_optimize(value: Option<&str>) -> bool {
    !value.is_some_and(|v| matches!(v.trim().to_ascii_lowercase().as_str(), "0" | "off" | "false" | "no"))
}

/// Whether Streamline's Reflex uses the markers to optimise: always as
/// before, unless the switch says otherwise (`asked` false) while DLSS frame
/// generation is asked for (`fg`).
fn optimize(asked: bool, fg: bool) -> bool {
    asked || !fg
}

/// [`optimize`] now. (With the switch on, nothing else is looked at.)
fn optimize_now() -> bool {
    optimize_with_fg_asked() || optimize(false, crate::streamline::active() && crate::dlssfg::dlss_wanted())
}

/// [`optimize`] as last given through Streamline ([`NONE`] before the first).
static GIVEN_OPTIMIZE: AtomicU8 = AtomicU8::new(NONE);

fn effective_now() -> (u8, bool) {
    let wanted = WANTED.load(Relaxed);
    effective(wanted, crate::xefg::reserves_latency(), reflex_with_xefg(),
        wanted == Mode::Off as u8 && crate::streamline::active() && crate::dlssfg::dlss_wanted())
}

fn wanted_now() -> u8 {
    effective_now().0
}

/// The calls while the mode is on. A change of what is asked for is given
/// to the driver first.
fn api() -> Option<Backend> {
    let wanted = wanted_now();
    if GIVEN.load(Relaxed) != wanted
        || (!optimize_with_fg_asked()
            && crate::streamline::active()
            && GIVEN_OPTIMIZE.load(Relaxed) != u8::from(optimize_now()))
    {
        give(wanted);
    }
    if !ACTIVE.load(Relaxed) {
        return None;
    }
    if crate::streamline::active() {
        return Some(Backend::Streamline);
    }
    API.get()?.as_ref().ok().map(Backend::Nvapi)
}

/// Whether the driver is given Reflex's markers now (the mode on, or DLSS
/// frame generation's through Streamline): what its latency reports need
/// (`crate::drivertimes`).
pub(crate) fn markers_given() -> bool {
    ACTIVE.load(Relaxed)
}

/// Whether Reflex goes through Streamline (DLSS frame generation set up).
pub(crate) fn through_streamline() -> bool {
    crate::streamline::active()
}

/// The frame the present being made carries (0: none), for its constants
/// (`crate::dlssfg`, with Streamline).
static PRESENTING: AtomicU64 = AtomicU64::new(0);

pub(crate) fn presenting_frame() -> u64 {
    PRESENTING.load(Relaxed)
}

/// Gives the mode asked for to the driver: one thread at a time.
#[cold]
fn give(wanted: u8) {
    static GIVING: Mutex<()> = Mutex::new(());
    let _one = GIVING.lock().unwrap_or_else(PoisonError::into_inner);
    let streamline = crate::streamline::active();
    let optimize = optimize_now();
    // (With `SUSPECT_REFLEX_FG_OPTIMIZE` on, the default, as before.)
    if GIVEN.load(Relaxed) == wanted
        && (optimize_with_fg_asked() || !streamline || GIVEN_OPTIMIZE.load(Relaxed) == u8::from(optimize))
    {
        return;
    }
    let on = wanted != Mode::Off as u8;
    if streamline {
        // Through Streamline, whose markers DLSS-G needs whatever the mode:
        // they are given with the mode off too.
        let given = crate::streamline::reflex_mode(u32::from(wanted), optimize);
        if given {
            tracing::info!(
                mode = ?[Mode::Off, Mode::On, Mode::Boost][usize::from(wanted.min(2))],
                markers_optimize = optimize,
                "Reflex: through Streamline; the update thread sleeps before each game tick as it says"
            );
        } else {
            tracing::warn!("Reflex: Streamline refused the mode; no sleep and no markers");
        }
        ACTIVE.store(given, Relaxed);
        GIVEN_OPTIMIZE.store(u8::from(optimize), Relaxed);
        GIVEN.store(wanted, Relaxed);
        return;
    }
    // Off with NVAPI never loaded: nothing to tell the driver.
    let api = if on { Some(API.get_or_init(load)) } else { API.get() };
    let active = match api {
        None => false,
        Some(Err(why)) => {
            if on {
                tracing::info!("Reflex: not available: {why}");
            }
            false
        }
        Some(Ok(api)) => {
            let boost = wanted == Mode::Boost as u8;
            let mut mode = SleepMode {
                version: version::<SleepMode>(),
                low_latency: u8::from(on),
                boost: u8::from(boost),
                minimum_interval_us: 0,
                use_markers: 1,
                use_min_queue_time: 0,
                reserved: [0; 30],
            };
            // SAFETY: the host device and a structure of the version it
            // names. The mode is the device's: a swap chain made later
            // takes it.
            let status = unsafe { (api.set_sleep_mode)(api.device as *mut c_void, &mut mode) };
            if status != 0 {
                tracing::warn!(status, "Reflex: NvAPI_D3D_SetSleepMode refused the low latency mode (status -3: the driver has none)");
                false
            } else if on {
                tracing::info!(
                    boost,
                    "Reflex: low latency mode on; the update thread sleeps before each game tick for as long as the driver says"
                );
                true
            } else {
                tracing::info!("Reflex: low latency mode off");
                false
            }
        }
    };
    ACTIVE.store(active, Relaxed);
    GIVEN.store(wanted, Relaxed);
}

/// NVAPI's one export, which takes a function's number and returns the
/// function or null.
pub(crate) type Query = unsafe extern "C" fn(u32) -> *mut c_void;

/// NVAPI (`nvapi64.dll`), loaded and initialised: its export, for this
/// module's calls and the driver profile's (`crate::nvprofile`). `Err`
/// where the library or its driver is not there.
pub(crate) fn interface() -> Result<Query, String> {
    static QUERY: OnceLock<Result<Query, String>> = OnceLock::new();
    QUERY
        .get_or_init(|| {
            use windows_sys::Win32::System::LibraryLoader::{GetProcAddress, LoadLibraryW};
            let name: Vec<u16> = "nvapi64.dll\0".encode_utf16().collect();
            // SAFETY: a terminated name.
            let module = unsafe { LoadLibraryW(name.as_ptr()) };
            if module.is_null() {
                return Err("no nvapi64.dll: the card's driver is not NVIDIA's".into());
            }
            // SAFETY: a loaded module and a terminated name.
            let query = unsafe { GetProcAddress(module, c"nvapi_QueryInterface".as_ptr().cast()) }
                .ok_or("nvapi64.dll has no nvapi_QueryInterface")?;
            // SAFETY: the export is of that signature.
            let query: Query = unsafe { std::mem::transmute(query) };
            // SAFETY: as above.
            let initialize = unsafe { query(INITIALIZE) };
            if initialize.is_null() {
                return Err("NVAPI has no NvAPI_Initialize".into());
            }
            // SAFETY: NVAPI's initialisation, which takes nothing.
            let status = unsafe { std::mem::transmute::<*mut c_void, unsafe extern "C" fn() -> i32>(initialize)() };
            if status != 0 {
                return Err(format!("NvAPI_Initialize: status {status}"));
            }
            Ok(query)
        })
        .clone()
}

fn load() -> Result<Api, String> {
    let host = crate::host::host().ok_or("no host device")?;
    if crate::vendor::policy().vendor != crate::vendor::Vendor::Nvidia {
        return Err("Reflex requires an NVIDIA adapter".to_owned());
    }
    let query = interface()?;
    let find = |id: u32, name: &str| {
        // SAFETY: NVAPI's export ([`Query`]).
        let f = unsafe { query(id) };
        if f.is_null() { Err(format!("NVAPI has no {name}")) } else { Ok(f) }
    };
    // SAFETY: each is NVAPI's function of that number, with its signature
    // from NVAPI's header.
    let (set_sleep_mode, sleep, marker) = unsafe {
        (
            std::mem::transmute::<*mut c_void, unsafe extern "C" fn(*mut c_void, *mut SleepMode) -> i32>(find(
                SET_SLEEP_MODE,
                "NvAPI_D3D_SetSleepMode",
            )?),
            std::mem::transmute::<*mut c_void, unsafe extern "C" fn(*mut c_void) -> i32>(find(SLEEP, "NvAPI_D3D_Sleep")?),
            std::mem::transmute::<*mut c_void, unsafe extern "C" fn(*mut c_void, *mut Marker) -> i32>(find(
                SET_LATENCY_MARKER,
                "NvAPI_D3D_SetLatencyMarker",
            )?),
        )
    };
    Ok(Api { device: host.device.as_raw() as usize, set_sleep_mode, sleep, marker })
}

/// Where the submission's and the present's markers go
/// (`SUSPECT_REFLEX_MARKERS`, read once).
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
enum Placement {
    /// The default, as before: every number drawn before the sleep, every
    /// frame numbered, the submission from the origin event to the title's
    /// present, the present's markers around the layer's present.
    Legacy,
    /// `work`: a tick's number drawn behind the driver's sleep (through
    /// Streamline before it), frames no tick built without markers (through
    /// Streamline with a number of their own), the submission from the
    /// frame's first work to the present's copy sent, the present's markers
    /// around the swap chain's call.
    Work,
}

fn parse_placement(value: Option<&str>) -> Placement {
    if value.is_some_and(|v| v.trim().eq_ignore_ascii_case("work")) { Placement::Work } else { Placement::Legacy }
}

/// Set once the placement is read as [`Placement::Work`]: the queue calls'
/// path ([`queue_turn`]) looks at nothing else before.
static WORK: AtomicBool = AtomicBool::new(false);

fn placement() -> Placement {
    static PLACEMENT: OnceLock<Placement> = OnceLock::new();
    *PLACEMENT.get_or_init(|| {
        let placement = parse_placement(bogdy_core::switches::var("SUSPECT_REFLEX_MARKERS").as_deref());
        WORK.store(placement == Placement::Work, Relaxed);
        placement
    })
}

/// The new switches' values as this run has them, for the line at the swap
/// chain's making (`crate::show_queue::swap_chain_made`).
pub(crate) fn switches_said() -> String {
    format!(
        "SUSPECT_REFLEX_MARKERS={} SUSPECT_REFLEX_FG_OPTIMIZE={}",
        match placement() {
            Placement::Legacy => "legacy",
            Placement::Work => "work",
        },
        if optimize_with_fg_asked() { "on" } else { "off" }
    )
}

/// Whether every frame takes a number, a frame no tick built too, and a
/// tick's number is drawn before the driver's sleep: through Streamline,
/// whose frame generation needs a number on every present and whose sleep
/// takes the tick's, and with the legacy placement. Otherwise only ticks
/// draw numbers, behind the sleep, so the ticks' numbers have no gaps and no
/// present of a frame without a tick passes one.
fn every_frame(placement: Placement, streamline: bool) -> bool {
    placement == Placement::Legacy || streamline
}

/// The counter the frames' numbers come from (the first is 1).
static LAST: AtomicU64 = AtomicU64::new(0);

fn number() -> u64 {
    LAST.fetch_add(1, Relaxed) + 1
}

/// The number of a frame no tick built: a new one, or 0 (no markers).
fn own_frame(placement: Placement, streamline: bool) -> Frame {
    (if every_frame(placement, streamline) { number() } else { 0 }, false)
}

/// The frame of the tick being run (only the update thread ticks), and the
/// last one whose heaps flipped.
static TICK: AtomicU64 = AtomicU64::new(0);
static FLIPPED: AtomicU64 = AtomicU64::new(0);

/// The frame the update thread has built and the render thread has not
/// begun, 0 for none.
static BUILT: AtomicU64 = AtomicU64::new(0);

/// A frame's number (0: none, the frame goes without markers), and whether
/// a tick gave it.
type Frame = (u64, bool);

/// Frames whose token item the render thread has posted and the submit
/// thread has not run, oldest first, and the frame the submit thread is in.
#[derive(Default)]
struct Submitting {
    posted: VecDeque<Frame>,
    current: Option<Frame>,
    /// The frame the submit thread began whose submission has not started
    /// (no work of it sent to the card yet); 0: none.
    unstarted: u64,
}

impl Submitting {
    /// The submit thread begins a frame: the oldest posted, else `own`.
    fn begin(&mut self, placement: Placement, own: impl FnOnce() -> Frame) -> Frame {
        let frame = self.posted.pop_front().unwrap_or_else(own);
        self.current = Some(frame);
        self.unstarted = if placement == Placement::Work { frame.0 } else { 0 };
        frame
    }

    /// The frame whose submission starts now, 0 for none (started already).
    fn start(&mut self) -> u64 {
        std::mem::take(&mut self.unstarted)
    }

    /// Whether `frame`'s submission starts now: it had sent nothing yet.
    fn start_of(&mut self, frame: u64) -> bool {
        frame != 0 && self.unstarted == frame && self.start() == frame
    }

    /// The title's present of `frame` has returned: whether its submission
    /// had started. A frame that sent nothing starts no more.
    fn close(&mut self, frame: u64) -> bool {
        !self.start_of(frame)
    }
}

/// The render thread ends a frame only when the submit thread has made the
/// present before last (one present is in flight), so more posted frames
/// than this are of items that did not come to the origin event.
const POSTED: usize = 4;

fn submitting() -> std::sync::MutexGuard<'static, Submitting> {
    static SUBMITTING: OnceLock<Mutex<Submitting>> = OnceLock::new();
    SUBMITTING.get_or_init(Mutex::default).lock().unwrap_or_else(PoisonError::into_inner)
}

/// Since the last line: sleeps, their microseconds and the longest; presents
/// that carried a tick's number and those that carried their own; built
/// frames the render thread did not begin and posted ones the submit thread
/// did not; calls NVAPI refused.
static SLEEPS: AtomicU64 = AtomicU64::new(0);
static SLEPT_US: AtomicU64 = AtomicU64::new(0);
static LONGEST_US: AtomicU64 = AtomicU64::new(0);
static OF_A_TICK: AtomicU64 = AtomicU64::new(0);
static OF_THEIR_OWN: AtomicU64 = AtomicU64::new(0);
static NOT_BEGUN: AtomicU64 = AtomicU64::new(0);
static NOT_RUN: AtomicU64 = AtomicU64::new(0);
static REFUSED: AtomicU64 = AtomicU64::new(0);

fn mark(api: Backend, frame: u64, kind: Kind) {
    let given = match api {
        Backend::Streamline => crate::streamline::marker(kind as u32, frame),
        Backend::Nvapi(api) => {
            let mut marker = Marker { version: version::<Marker>(), frame, kind: kind as u32, reserved0: 0, reserved: [0; 56] };
            // SAFETY: the host device and a structure of the version it names.
            unsafe { (api.marker)(api.device as *mut c_void, &mut marker) == 0 }
        }
    };
    if !given {
        REFUSED.fetch_add(1, Relaxed);
    }
}

/// The calls while the mode is on, without giving the driver a change of
/// what is asked for (the queue calls' path: [`queue_turn`]).
fn active_api() -> Option<Backend> {
    if !ACTIVE.load(Relaxed) {
        return None;
    }
    if crate::streamline::active() {
        return Some(Backend::Streamline);
    }
    API.get()?.as_ref().ok().map(Backend::Nvapi)
}

/// The title's update thread is about to run a game tick: the driver's
/// sleep, then the simulation of a new frame begins.
pub fn tick_begin() {
    let Some(api) = api() else { return };
    // Numbered first: Streamline's sleep is for the frame about to begin.
    // (`SUSPECT_REFLEX_MARKERS=work` without Streamline: behind the sleep.)
    let early = every_frame(placement(), matches!(api, Backend::Streamline));
    let mut frame = if early { number() } else { 0 };
    {
        let _zone = bogdy_tracy::zone!("Reflex: the driver's sleep before the game tick");
        let before = Instant::now();
        let slept_ok = match api {
            Backend::Streamline => crate::streamline::reflex_sleep(frame),
            // SAFETY: the host device.
            Backend::Nvapi(api) => unsafe { (api.sleep)(api.device as *mut c_void) == 0 },
        };
        if !slept_ok {
            REFUSED.fetch_add(1, Relaxed);
        }
        let slept = before.elapsed().as_micros() as u64;
        crate::host::note_hitch_us(crate::host::HITCH_REFLEX, slept);
        SLEEPS.fetch_add(1, Relaxed);
        SLEPT_US.fetch_add(slept, Relaxed);
        LONGEST_US.fetch_max(slept, Relaxed);
    }
    if frame == 0 {
        frame = number();
    }
    TICK.store(frame, Relaxed);
    mark(api, frame, Kind::SimulationStart);
}

/// The game tick [`tick_begin`] opened has returned.
pub fn tick_end() {
    let frame = TICK.swap(0, Relaxed);
    if frame != 0
        && let Some(api) = api()
    {
        mark(api, frame, Kind::SimulationEnd);
    }
}

/// The update thread flips the frame heaps: the tick it is in has a frame
/// for the render thread. Outside a tick (the title's start and end) and at
/// a tick's second flip, nothing.
pub fn frame_built() {
    let frame = TICK.load(Relaxed);
    if frame != 0 {
        if FLIPPED.swap(frame, Relaxed) != frame && BUILT.swap(frame, Relaxed) != 0 {
            NOT_BEGUN.fetch_add(1, Relaxed);
        }
    }
}

/// The render thread posts a frame's token item, with the token the frame's
/// record has: 0 for a new frame, whose item the submit thread runs as the
/// origin event. A record that has its token is shown again with no origin
/// event; its present takes a number of its own.
pub fn frame_posted(token: u64) {
    let built = BUILT.swap(0, Relaxed);
    if token != 0 {
        NOT_BEGUN.fetch_add(u64::from(built != 0), Relaxed);
        return;
    }
    if !ACTIVE.load(Relaxed) {
        return;
    }
    // (A frame without a number joins the queue too: it has an item.)
    let frame = if built != 0 { (built, true) } else { own_frame(placement(), crate::streamline::active()) };
    let mut submitting = submitting();
    submitting.posted.push_back(frame);
    while submitting.posted.len() > POSTED {
        submitting.posted.pop_front();
        NOT_RUN.fetch_add(1, Relaxed);
    }
}

/// The title's submit thread begins a frame at the origin event: the oldest
/// posted one, or with none posted one of its own. (`SUSPECT_REFLEX_MARKERS=work`:
/// its submission starts with its first work sent to the card, [`StartPending`].)
pub(crate) fn submit_begin() {
    let Some(api) = api() else { return };
    let placement = placement();
    let streamline = matches!(api, Backend::Streamline);
    let frame = submitting().begin(placement, || own_frame(placement, streamline)).0;
    if placement == Placement::Legacy && frame != 0 {
        mark(api, frame, Kind::SubmitStart);
    }
}

thread_local! {
    /// Submissions of this thread whose first queue call starts the frame
    /// the submit thread is in ([`StartPending`]); plain data.
    static PENDING: Cell<u32> = const { Cell::new(0) };
    /// The frame this thread presents ([`present_begin`] to [`present_end`]),
    /// 0 for none, and the steps of it marked so far; plain data.
    static SHOWING: Cell<(u64, Steps)> = const { Cell::new((0, Steps::new())) };
}

/// While it lives, the next queue call of this thread ([`queue_turn`]) starts
/// the submission of the frame not started yet (`SUSPECT_REFLEX_MARKERS=work`):
/// taken by a submission behind its waits for the flights ahead of it.
pub(crate) struct StartPending(bool);

impl StartPending {
    /// A submission (`Host::submit`, the present's copy too).
    pub(crate) fn enter() -> Self {
        let on = placement() == Placement::Work;
        if on {
            PENDING.with(|p| p.set(p.get() + 1));
        }
        StartPending(on)
    }

    /// A list of frame generation's (`Host::run_own`): only on the thread
    /// that presents a frame, not the pacer's, whose pictures are of frames
    /// gone by.
    pub(crate) fn own() -> Option<Self> {
        (WORK.load(Relaxed) && SHOWING.with(Cell::get).0 != 0).then(Self::enter)
    }
}

impl Drop for StartPending {
    fn drop(&mut self) {
        if self.0 {
            PENDING.with(|p| p.set(p.get().saturating_sub(1)));
        }
    }
}

/// A host queue is about to be sent lists (`crate::residency::execute`): with
/// a [`StartPending`] of this thread, the frame not started yet starts.
#[inline]
pub(crate) fn queue_turn() {
    if WORK.load(Relaxed) && PENDING.with(|p| p.replace(0)) != 0 {
        submit_started();
    }
}

#[cold]
fn submit_started() {
    let Some(api) = active_api() else { return };
    // (The marker under the frames' lock: no end of the frame overtakes it.)
    let mut frames = submitting();
    let frame = frames.start();
    if frame != 0 {
        mark(api, frame, Kind::SubmitStart);
    }
}

/// The steps of the frame a thread presents that are marked.
#[derive(Clone, Copy, Default, PartialEq, Eq, Debug)]
struct Steps {
    ended: bool,
    presented: bool,
}

impl Steps {
    const fn new() -> Self {
        Self { ended: false, presented: false }
    }

    /// Whether the submission's end is to be marked now (the first time).
    fn end(&mut self) -> bool {
        !std::mem::replace(&mut self.ended, true)
    }

    /// A swap chain call: None if one was bracketed already (a later
    /// picture of frame generation's), else whether the submission's end
    /// goes before its present's start.
    fn present(&mut self) -> Option<bool> {
        if std::mem::replace(&mut self.presented, true) { None } else { Some(self.end()) }
    }

    /// At the title's present's return, the markers still owed by a frame
    /// whose swap chain call was not seen (the pacer presents it, or
    /// Streamline does) and whose submission `started`. A frame that sent
    /// nothing, or failed before its picture, goes without.
    fn owed(self, started: bool) -> &'static [Kind] {
        match (self.presented, started, self.ended) {
            (true, _, _) | (_, false, _) => &[],
            (false, true, true) => &[Kind::PresentStart, Kind::PresentEnd],
            (false, true, false) => &[Kind::SubmitEnd, Kind::PresentStart, Kind::PresentEnd],
        }
    }
}

/// The submission of `frame` ends: started first if nothing else started it.
fn end_submission(api: Backend, frame: u64) {
    let mut frames = submitting();
    if frames.start_of(frame) {
        mark(api, frame, Kind::SubmitStart);
    }
    mark(api, frame, Kind::SubmitEnd);
}

/// The title presents: the frame its present carries, for [`present_end`];
/// 0 without the mode, or for a frame without markers.
pub(crate) fn present_begin() -> u64 {
    let Some(api) = api() else { return 0 };
    let placement = placement();
    let streamline = matches!(api, Backend::Streamline);
    let (frame, ticked) = submitting().current.take().unwrap_or_else(|| own_frame(placement, streamline));
    if frame == 0 {
        return 0;
    }
    if ticked { &OF_A_TICK } else { &OF_THEIR_OWN }.fetch_add(1, Relaxed);
    if placement == Placement::Legacy {
        mark(api, frame, Kind::SubmitEnd);
        mark(api, frame, Kind::PresentStart);
    } else {
        SHOWING.with(|s| s.set((frame, Steps::new())));
    }
    PRESENTING.store(frame, Relaxed);
    frame
}

/// The final list of the frame this thread presents has been sent (the
/// present's copy): its submission ends (`SUSPECT_REFLEX_MARKERS=work`).
pub(crate) fn submitted() {
    let (frame, mut steps) = SHOWING.with(Cell::get);
    if frame == 0 || !steps.end() {
        return;
    }
    SHOWING.with(|s| s.set((frame, steps)));
    if let Some(api) = active_api() {
        end_submission(api, frame);
    }
}

/// Runs `call`, a swap chain's present: the first of the frame this thread
/// presents goes between its present's markers, behind its submission's end
/// (`SUSPECT_REFLEX_MARKERS=work`). Others (no frame, a later picture, the
/// pacer's thread) go unmarked.
pub(crate) fn around_present<R>(call: impl FnOnce() -> R) -> R {
    let (frame, mut steps) = SHOWING.with(Cell::get);
    let Some(end_first) = (frame != 0).then(|| steps.present()).flatten() else { return call() };
    SHOWING.with(|s| s.set((frame, steps)));
    let Some(api) = active_api() else { return call() };
    if end_first {
        end_submission(api, frame);
    }
    mark(api, frame, Kind::PresentStart);
    let result = call();
    mark(api, frame, Kind::PresentEnd);
    result
}

/// The present [`present_begin`] opened has been made.
pub(crate) fn present_end(frame: u64) {
    PRESENTING.store(0, Relaxed);
    if frame == 0 {
        return;
    }
    let (shown, steps) = SHOWING.with(|s| s.replace((0, Steps::new())));
    let Some(api) = api() else {
        // (Off meanwhile: a frame that sent nothing starts no more.)
        submitting().close(frame);
        return;
    };
    if placement() == Placement::Legacy {
        mark(api, frame, Kind::PresentEnd);
        return;
    }
    if shown != frame {
        return;
    }
    let started = submitting().close(frame);
    for &kind in steps.owed(started) {
        mark(api, frame, kind);
    }
}

/// The log's line of what was counted since the last, while the mode is on.
pub(crate) fn line() {
    if !ACTIVE.load(Relaxed) {
        return;
    }
    let sleeps = SLEEPS.swap(0, Relaxed);
    let slept = SLEPT_US.swap(0, Relaxed);
    tracing::debug!(
        "Reflex since the last line: {} sleeps before a game tick, {:.1} ms on average, the longest {:.1} ms; presents with a tick's frame number {} and with one of their own {}; built frames the render thread did not begin {} and posted ones the submit thread did not {}; calls refused {}",
        sleeps,
        slept as f64 / 1e3 / sleeps.max(1) as f64,
        LONGEST_US.swap(0, Relaxed) as f64 / 1e3,
        OF_A_TICK.swap(0, Relaxed),
        OF_THEIR_OWN.swap(0, Relaxed),
        NOT_BEGUN.swap(0, Relaxed),
        NOT_RUN.swap(0, Relaxed),
        REFUSED.swap(0, Relaxed),
    );
}

#[cfg(test)]
mod tests {
    use super::{
        Kind, Mode, Placement, Steps, Submitting, effective, every_frame, optimize, parse_optimize, parse_placement,
    };

    #[test]
    fn reflex_markers_stay_where_they_were_unless_work_is_asked() {
        assert_eq!(parse_placement(None), Placement::Legacy);
        assert_eq!(parse_placement(Some("")), Placement::Legacy);
        assert_eq!(parse_placement(Some("legacy")), Placement::Legacy);
        assert_eq!(parse_placement(Some("1")), Placement::Legacy);
        assert_eq!(parse_placement(Some("work")), Placement::Work);
        assert_eq!(parse_placement(Some(" WORK ")), Placement::Work);
    }

    #[test]
    fn reflex_markers_optimise_as_before_unless_turned_off_with_frame_generation() {
        assert!(parse_optimize(None));
        assert!(parse_optimize(Some("1")));
        assert!(parse_optimize(Some("on")));
        for v in ["0", " off ", "FALSE", "no"] {
            assert!(!parse_optimize(Some(v)), "{v}");
        }
        // The switch on (the default): always, as before.
        assert!(optimize(true, true));
        assert!(optimize(true, false));
        // Off: only while DLSS frame generation is asked for.
        assert!(!optimize(false, true));
        assert!(optimize(false, false));
    }

    /// Only ticks draw numbers, behind the sleep, except through Streamline
    /// (its sleep takes the number, its generation needs one on every
    /// present) and with the legacy placement.
    #[test]
    fn reflex_only_ticks_number_frames_without_streamline_with_work() {
        assert!(!every_frame(Placement::Work, false));
        assert!(every_frame(Placement::Work, true));
        assert!(every_frame(Placement::Legacy, false));
        assert!(every_frame(Placement::Legacy, true));
    }

    /// A frame's submission starts once: at the first queue call behind its
    /// waits, else right before its end; a frame without a number never.
    #[test]
    fn reflex_submission_starts_at_first_work_once() {
        let mut frames = Submitting::default();
        frames.posted.extend([(7, true), (0, false)]);
        assert_eq!(frames.begin(Placement::Work, || unreachable!()), (7, true));
        assert_eq!(frames.unstarted, 7, "not started at the origin event");
        assert_eq!(frames.start(), 7, "first queue call");
        assert_eq!(frames.start(), 0, "later queue calls");
        assert!(!frames.start_of(7), "already started before its end");
        assert!(frames.close(7));
        // A loading frame: number 0, nothing to start.
        assert_eq!(frames.begin(Placement::Work, || unreachable!()), (0, false));
        assert_eq!(frames.start(), 0);
        // Only the present's copy: started right before the end.
        assert_eq!(frames.begin(Placement::Work, || (9, false)), (9, false));
        assert!(frames.start_of(9));
        assert!(!frames.start_of(9));
        // A frame that sent nothing: its stale start is dropped at close.
        assert_eq!(frames.begin(Placement::Work, || (10, false)), (10, false));
        assert!(!frames.close(10));
        assert_eq!(frames.start(), 0);
        // Legacy: marked at the origin event, nothing left pending.
        assert_eq!(frames.begin(Placement::Legacy, || (11, false)), (11, false));
        assert_eq!(frames.start(), 0);
    }

    /// The submission ends once, before the first swap chain call's markers;
    /// a later picture goes unmarked; a frame whose present this thread did
    /// not make owes what it has not marked, if it started.
    #[test]
    fn reflex_submit_end_precedes_one_bracketed_present() {
        let mut steps = Steps::new();
        assert!(steps.end(), "after the copy is sent");
        assert!(!steps.end());
        assert_eq!(steps.present(), Some(false), "end already marked");
        assert_eq!(steps.present(), None, "a later picture");
        assert_eq!(steps.owed(true), &[] as &[Kind]);

        let mut steps = Steps::new();
        assert_eq!(steps.present(), Some(true), "no copy: end right before the present");
        assert!(!steps.end());

        let mut steps = Steps::new();
        assert_eq!(steps.owed(false), &[] as &[Kind], "sent nothing");
        assert_eq!(steps.owed(true), &[Kind::SubmitEnd, Kind::PresentStart, Kind::PresentEnd]);
        steps.end();
        assert_eq!(steps.owed(true), &[Kind::PresentStart, Kind::PresentEnd]);
    }

    #[test]
    fn fallback_applies_latest_request_and_keeps_streamline_promotion() {
        for mode in [Mode::Off, Mode::On, Mode::Boost] {
            let wanted = mode as u8;
            assert_eq!(effective(wanted, true, false, false), (Mode::Off as u8, true));
            assert_eq!(effective(wanted, true, true, false), (wanted, false));
            for force in [false, true] {
                assert_eq!(effective(wanted, false, force, false), (wanted, false));
                assert_eq!(effective(wanted, false, force, true), (wanted.max(Mode::On as u8), false));
            }
        }
    }
}
