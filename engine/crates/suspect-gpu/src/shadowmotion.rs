// SPDX-License-Identifier: GPL-3.0-or-later
//! Frame generation's motion where a shadow moves over still ground.
//!
//! The title's motion vectors are those of the surfaces: a person's shadow on the road carries the road's motion, not the
//! person's. Frame generation moves each pixel by its vector, so in the pictures it makes the shadow stays with the ground
//! while the body goes on: half a shadow where it was and half where it will be, and none in between. With real pictures
//! between them the shadow goes in jumps, the more so the fewer real frames there are.
//!
//! Where the picture at the place a pixel's own vector points to in the last frame differs from it by much
//! ([`MISMATCH`]), the vectors of pixels around it ([`RADII`]) that move otherwise are tried, and the one whose place in
//! the last frame matches best is taken, if it matches well ([`MATCH`]) and much better than its own ([`BETTER`]). What
//! casts the shadow is near it and moves as it does, so its vector explains the shadow's edges; the ground inside the
//! shadow and around it keeps its own, as does anything its own vector explains. A pick stands only where most of the 3x3
//! around it ([`AGREE`]) picked the same move. The comparison is of 3x3 patches of the log luminance smoothed over 5x5, so
//! a change of light counts by its ratio and fine texture and noise hardly: the colour is the one before the upscaler, where
//! ray-traced light is still noisy. A shadow longer than the last ring reaches is followed from its near end ([`SPREAD`]).
//! Ground with strong texture hides a shadow's move: there the vectors stay the title's.
//!
//! Whose work this is: `fg_shadow_motion` of LarpCity (`b38c5ee2`, `2531ab36`, `2ea96304`), in the form Amelo32's larp gave
//! it (d3b3ea8c3f, 2026-12-18), GPL-3.0-or-later. Changed here by Suspect on 2026-12-23:
//!
//! - it runs with every upscaler the layer answers with (theirs with DLSS only) and reads the vectors from our copy, so it
//!   depends on the state of one texture of the title's, the colour;
//! - ground that shows again from behind the caster is left alone (the shader's last test): theirs dragged it after the body;
//! - DLSS 5 on the finished picture still reads the title's own vectors (`crate::dlssfg`'s `title_vectors`);
//! - the rings grow with a render height over 1080, a match that is already lost ends early, the textures are made once for
//!   the title's vector texture and not anew at each render size, and a texture of picks takes half the memory;
//! - the picks spread along the shadow, and the shaders are compiled on a thread of their own;
//! - the offset of the title's picture, which changes with every frame for the upscaler, is taken out of the comparison: it
//!   is as large as a slow shadow's move.
//!
//! Only frame generation's copy of the vectors is changed, never the title's own, which the upscaler and Ray
//! Reconstruction read. The last frame's luminance is kept in a texture of ours (two, in turn); after a cut, a change of
//! size or a frame without the pass, the first frame only fills it. Runs only while a generator is on ([`wanted`]). Root
//! signature, pipelines and the shader-visible heap are ours; the title's next draw or dispatch sets its own again
//! (`crate::draw::State::after_foreign`). What cannot be made is said once and leaves the title's vectors.

use std::sync::atomic::{AtomicBool, AtomicU32, AtomicU64, Ordering::Relaxed};
use std::sync::{Mutex, Once, OnceLock};

use windows::Win32::Graphics::Direct3D12::*;
use windows::Win32::Graphics::Dxgi::Common::*;

use crate::dlssfg::INPUT_REST;
use crate::host::{HostList, transition};

/// Whether it runs without `SUSPECT_FG_SHADOW_MOTION`. No: in the game, over paving, FSR drew the player's shadow as soft and
/// double with it as without it, and MVFG tore its arms and legs into specks that are not there without it.
const ON_BY_DEFAULT: bool = false;

/// Mean difference of the 3x3 patch, in log2 luminance (about a fifth brighter or darker), above which a pixel's own vector
/// is taken not to explain it.
const MISMATCH: f32 = 0.3;
/// The most a neighbour's vector may leave of that difference.
const MATCH: f32 = 0.15;
/// A neighbour's vector is taken only if it leaves at most this part of the pixel's own difference.
const BETTER: f32 = 0.5;
/// Render pixels: a neighbour moving by less than this against the pixel moves with it.
const DIFFERENT: f32 = 1.0;
/// Render pixels, up to a height of [`REACH_HEIGHT`], from the pixel to the neighbours tried.
const RADII: [f32; 5] = [3.0, 8.0, 20.0, 48.0, 112.0];
/// The render height above which the rings grow with it.
const REACH_HEIGHT: f32 = 1080.0;
/// From this ring on, sixteen directions are tried and not eight, so that a narrow caster is not missed between two.
const WIDE: f32 = 20.0;
/// Of the 3x3 around a pixel, how many must have picked the same move for its pick to stand (itself included).
const AGREE: u32 = 6;

/// Times the picks spread to pixels without one, each as far as the rings reach.
const SPREAD: usize = 2;

/// What a frame runs: the luminance, the picks, their spreading, and those that stand into the vectors.
const TABLES: usize = 3 + SPREAD;
/// The shader's passes, by `PASS`.
const SHADERS: usize = 4;
/// Views of one table: four a pass reads, one it writes.
const VIEWS: u32 = 5;
const FRAME_VIEWS: u32 = TABLES as u32 * VIEWS;
/// Frames whose views may be in flight at once.
const FRAMES: u32 = 32;
const GROUP: u32 = 8;
/// Our textures rest in this state between lists.
const REST: D3D12_RESOURCE_STATES = D3D12_RESOURCE_STATE_NON_PIXEL_SHADER_RESOURCE;
const LUMA_FORMAT: DXGI_FORMAT = DXGI_FORMAT_R16_FLOAT;
const PICKED_FORMAT: DXGI_FORMAT = DXGI_FORMAT_R16G16_FLOAT;

/// What the card's time in it goes under (`crate::cardzones`).
pub(crate) const CARD_NAME: &str = "layer: frame generation's motion of moving shadows";

const SOURCE: &str = include_str!("shadowmotion.hlsl");

/// The root constants, as the HLSL's `Constants`.
#[repr(C)]
#[derive(Clone, Copy)]
struct Constants {
    size: [i32; 2],
    texel: [f32; 2],
    scale: [f32; 2],
    reach: f32,
    pad: u32,
    offset: [f32; 2],
}
const CONSTANTS: u32 = (size_of::<Constants>() / 4) as u32;

static GIVEN_UP: OnceLock<String> = OnceLock::new();
// Since the last report.
static RAN: AtomicU64 = AtomicU64::new(0);
static FILLED: AtomicU64 = AtomicU64::new(0);
static SKIPPED: AtomicU64 = AtomicU64::new(0);

/// The words of `SUSPECT_FG_SHADOW_MOTION`; anything else is the default.
fn asked_from(word: Option<&str>) -> bool {
    match word.map(|w| w.trim().to_ascii_lowercase()).as_deref() {
        Some("0" | "off" | "false" | "no") => false,
        Some("1" | "on" | "true" | "yes") => true,
        _ => ON_BY_DEFAULT,
    }
}

fn asked() -> bool {
    static ASKED: OnceLock<bool> = OnceLock::new();
    *ASKED.get_or_init(|| {
        let on = asked_from(std::env::var("SUSPECT_FG_SHADOW_MOTION").ok().as_deref());
        tracing::info!(
            on,
            "frame generation: moving shadows get the motion of what casts them (SUSPECT_FG_SHADOW_MOTION: off unless 1)"
        );
        on
    })
}

/// Whether the generators' vectors are to be corrected: `generating` says one of them is on, and nothing else is asked
/// before it.
pub(crate) fn wanted(generating: bool) -> bool {
    generating && asked() && GIVEN_UP.get().is_none()
}

fn give_up(why: String) {
    if GIVEN_UP.set(why.clone()).is_ok() {
        tracing::warn!(
            "frame generation: the motion of moving shadows is off for this run: {why}; the generators get the title's vectors (said once)"
        );
    }
}

/// The format a motion vector texture of `format` is written through: two channels of floats, which the shader stores.
pub(crate) fn writable(format: DXGI_FORMAT) -> Option<DXGI_FORMAT> {
    match format {
        DXGI_FORMAT_R16G16_TYPELESS | DXGI_FORMAT_R16G16_FLOAT => Some(DXGI_FORMAT_R16G16_FLOAT),
        DXGI_FORMAT_R32G32_TYPELESS | DXGI_FORMAT_R32G32_FLOAT => Some(DXGI_FORMAT_R32G32_FLOAT),
        _ => None,
    }
}

/// The format the title's colour is read through: one of colours, whatever it holds.
fn color_format(format: DXGI_FORMAT) -> Option<DXGI_FORMAT> {
    let read = crate::mvfg::read_format(format);
    matches!(
        read,
        DXGI_FORMAT_R32G32B32A32_FLOAT
            | DXGI_FORMAT_R16G16B16A16_FLOAT
            | DXGI_FORMAT_R16G16B16A16_UNORM
            | DXGI_FORMAT_R11G11B10_FLOAT
            | DXGI_FORMAT_R9G9B9E5_SHAREDEXP
            | DXGI_FORMAT_R10G10B10A2_UNORM
            | DXGI_FORMAT_R8G8B8A8_UNORM
            | DXGI_FORMAT_R8G8B8A8_UNORM_SRGB
            | DXGI_FORMAT_B8G8R8A8_UNORM
            | DXGI_FORMAT_B8G8R8A8_UNORM_SRGB
    )
    .then_some(read)
}

/// Where in the title's run an upscaler dispatch stands.
#[derive(Clone, Copy, PartialEq, Eq)]
pub(crate) struct At {
    /// The dispatch's number among those a generator takes.
    pub(crate) dispatch: u64,
    /// The title's frame ([`crate::frame::current`]) and its presents ([`crate::queue::presented`]) as the dispatch is
    /// recorded. Both are counted on other threads than the one that records it, so of two dispatches in a row they may say
    /// the same or two apart.
    pub(crate) frame: u64,
    pub(crate) presented: u64,
}

/// The most the title's frame may have gone on between two dispatches in a row.
const NEXT_WITHIN: u64 = 2;

/// Whether the luminance kept can be compared with this frame's: it is the last dispatch's (`last`, against `now`), of this
/// render size and of a frame before this one, and the dispatch says no cut. The vectors lead to the frame the title
/// upscaled last, so its dispatches are counted; its frames only tell a second dispatch of one frame, and one long before.
fn history_holds(last: Option<(At, [u32; 2])>, now: At, render: [u32; 2], reset: bool) -> bool {
    !reset
        && last.is_some_and(|(at, size)| {
            size == render
                && at.dispatch.checked_add(1) == Some(now.dispatch)
                && now.frame.checked_sub(at.frame).is_some_and(|gone| gone <= NEXT_WITHIN)
                && (at.frame, at.presented) != (now.frame, now.presented)
        })
}

/// How much further on the last frame's picture has a thing than its vector says, by the offsets of the two pictures. None
/// where the title gives something else than parts of a pixel.
fn offset(last: f32, now: f32) -> f32 {
    let by = last - now;
    if by.abs() <= 2.0 { by } else { 0.0 }
}

/// How much the rings grow at a render height.
fn reach(height: u32) -> f32 {
    (height as f32 / REACH_HEIGHT).max(1.0)
}

/// The source of the shader's `PASS`: 0 the luminance, 1 the picks, 2 their spreading, 3 those that stand into the vectors.
fn source(pass: u32) -> String {
    let radii = RADII.map(|r| format!("{r:?}")).join(", ");
    format!(
        "#define PASS {pass}\n#define MISMATCH {MISMATCH:?}\n#define MATCH {MATCH:?}\n#define BETTER {BETTER:?}\n\
         #define DIFFERENT {DIFFERENT:?}\n#define WIDE {WIDE:?}\n#define AGREE {AGREE}u\n#define RADII_COUNT {}\n\
         #define RADII_LIST {{ {radii} }}\n{SOURCE}",
        RADII.len()
    )
}

struct Pass {
    root: ID3D12RootSignature,
    pipelines: [ID3D12PipelineState; SHADERS],
    views: ID3D12DescriptorHeap,
    cpu: usize,
    gpu: u64,
    step: u32,
    next: AtomicU32,
}

// SAFETY: D3D12 objects are free-threaded.
unsafe impl Send for Pass {}
// SAFETY: as above.
unsafe impl Sync for Pass {}

/// The pipelines; `None` while they are made, which takes the compiler too long for the title's recording thread.
fn pass() -> Option<&'static Pass> {
    static PASS: OnceLock<Option<Pass>> = OnceLock::new();
    static STARTED: Once = Once::new();
    let make = || {
        let made = crate::host::host().ok_or_else(|| "no device".to_owned()).and_then(|host| Pass::new(&host.device, source));
        let _ = PASS.set(made.map_err(give_up).ok());
    };
    STARTED.call_once(|| {
        if cfg!(test) {
            make();
        } else if let Err(e) = std::thread::Builder::new().name("fg shadow motion".to_owned()).spawn(make) {
            give_up(format!("no thread to make its pipelines ({e})"));
        }
    });
    PASS.get()?.as_ref()
}

impl Pass {
    fn new(device: &ID3D12Device, source: impl Fn(u32) -> String) -> Result<Pass, String> {
        let mut codes = Vec::new();
        for pass in 0..SHADERS as u32 {
            codes.push(
                crate::host::compile(&source(pass), windows::core::s!("main"), windows::core::s!("cs_5_1"))
                    .map_err(|e| format!("its pass {pass} did not compile ({e})"))?,
            );
        }
        let kind = D3D12_DESCRIPTOR_HEAP_TYPE_CBV_SRV_UAV;
        // SAFETY: compiled blobs that carry the same root signature; the descriptions point at live code and root signature
        // through each call; plain heap creation and queries.
        unsafe {
            let root: ID3D12RootSignature =
                device.CreateRootSignature(0, &codes[0]).map_err(|e| format!("its root signature ({e})"))?;
            let pipeline = |code: &[u8]| {
                device
                    .CreateComputePipelineState::<ID3D12PipelineState>(&D3D12_COMPUTE_PIPELINE_STATE_DESC {
                        pRootSignature: std::mem::transmute_copy(&root),
                        CS: D3D12_SHADER_BYTECODE { pShaderBytecode: code.as_ptr().cast(), BytecodeLength: code.len() },
                        ..Default::default()
                    })
                    .map_err(|e| format!("a pipeline of its ({e})"))
            };
            let pipelines = [pipeline(&codes[0])?, pipeline(&codes[1])?, pipeline(&codes[2])?, pipeline(&codes[3])?];
            let views: ID3D12DescriptorHeap = device
                .CreateDescriptorHeap(&D3D12_DESCRIPTOR_HEAP_DESC {
                    Type: kind,
                    NumDescriptors: FRAME_VIEWS * FRAMES,
                    Flags: D3D12_DESCRIPTOR_HEAP_FLAG_SHADER_VISIBLE,
                    NodeMask: 0,
                })
                .map_err(|e| format!("its descriptor heap ({e})"))?;
            Ok(Pass {
                cpu: views.GetCPUDescriptorHandleForHeapStart().ptr,
                gpu: views.GetGPUDescriptorHandleForHeapStart().ptr,
                step: device.GetDescriptorHandleIncrementSize(kind),
                views,
                next: AtomicU32::new(0),
                root,
                pipelines,
            })
        }
    }
}

/// The luminance of the last frame and this one, written in turn, and this frame's picks: textures as large as the title's
/// vectors, of which a frame uses its render size.
struct History {
    size: [u32; 2],
    luma: [ID3D12Resource; 2],
    /// The pass that spreads them reads one and writes the other.
    picks: [ID3D12Resource; 2],
    /// The one this frame writes.
    write: usize,
    /// The dispatch that wrote one last, and its render size.
    last: Option<(At, [u32; 2])>,
    /// The picture's offset in that dispatch.
    jitter: [f32; 2],
}

// SAFETY: D3D12 objects are free-threaded.
unsafe impl Send for History {}

static HISTORY: Mutex<Option<History>> = Mutex::new(None);
/// Whether [`HISTORY`] holds any: asked at each present without a generator.
static MADE: AtomicBool = AtomicBool::new(false);

/// Lets our textures go: no generator is on. Lists that name them hold them until they have run.
pub(crate) fn release() {
    if !MADE.swap(false, Relaxed) {
        return;
    }
    if let Some(h) = HISTORY.lock().unwrap_or_else(|e| e.into_inner()).take() {
        crate::host::retire(h);
    }
}

fn history(slot: &mut Option<History>, size: [u32; 2]) -> Option<&mut History> {
    if slot.as_ref().is_none_or(|h| h.size != size) {
        let like = |format| D3D12_RESOURCE_DESC {
            Dimension: D3D12_RESOURCE_DIMENSION_TEXTURE2D,
            Width: u64::from(size[0]),
            Height: size[1],
            DepthOrArraySize: 1,
            MipLevels: 1,
            Format: format,
            SampleDesc: DXGI_SAMPLE_DESC { Count: 1, Quality: 0 },
            Flags: D3D12_RESOURCE_FLAG_ALLOW_UNORDERED_ACCESS,
            ..Default::default()
        };
        let make = |format| crate::dlssfg::texture(&like(format), REST);
        let (Some(a), Some(b), Some(c), Some(d)) = (make(LUMA_FORMAT), make(LUMA_FORMAT), make(PICKED_FORMAT), make(PICKED_FORMAT)) else {
            give_up(format!("its textures ({}x{})", size[0], size[1]));
            return None;
        };
        tracing::info!(
            size = format_args!("{}x{}", size[0], size[1]),
            mib = u64::from(size[0]) * u64::from(size[1]) * 12 / (1 << 20),
            "frame generation: textures for the motion of moving shadows made"
        );
        MADE.store(true, Relaxed);
        *slot = Some(History { size, luma: [a, b], picks: [c, d], write: 0, last: None, jitter: [0.0; 2] });
    }
    slot.as_mut()
}

/// What [`record`] takes of the title's upscaler dispatch.
pub(crate) struct Frame<'a> {
    /// The colour the upscaler read, as it read it: readable by shaders outside the pixel stage. `None` where the
    /// upscaler's answer left it in another state.
    pub(crate) color: Option<&'a ID3D12Resource>,
    /// The generators' copy of the vectors, written before in this list, in [`INPUT_REST`], with unordered access.
    pub(crate) vectors: &'a ID3D12Resource,
    pub(crate) vectors_scale: [f32; 2],
    pub(crate) vectors_at_output: bool,
    pub(crate) render: [u32; 2],
    pub(crate) reset: bool,
    /// How far the picture lies off its place, in render pixels to the right and down, as the title tells its upscaler; none
    /// where the vectors have it in them.
    pub(crate) jitter: [f32; 2],
    pub(crate) now: At,
}

/// Records the passes into `list`, where the title's upscaler dispatch stands: `f.vectors` gets a moving shadow's motion.
/// Says whether it did (not on a first frame, nor where something is missing).
pub(crate) fn record(list: &HostList, state: &mut crate::draw::State, f: &Frame) -> bool {
    let skip = || {
        SKIPPED.fetch_add(1, Relaxed);
        false
    };
    let Some(color) = f.color.filter(|_| !f.vectors_at_output && f.render[0] > 0 && f.render[1] > 0) else {
        return skip();
    };
    let Some(host) = crate::host::host() else { return false };
    // SAFETY: live resources.
    let (color_desc, vectors_desc) = unsafe { (color.GetDesc(), f.vectors.GetDesc()) };
    let Some(color_view) = color_format(color_desc.Format).filter(|_| color_desc.SampleDesc.Count == 1 && color_desc.DepthOrArraySize == 1)
    else {
        give_up(format!("the title's colour is of a kind it does not read (format {})", color_desc.Format.0));
        return false;
    };
    let Some(vectors_view) = writable(vectors_desc.Format) else {
        give_up(format!("the title's vectors are of a format it does not write ({})", vectors_desc.Format.0));
        return false;
    };
    let size = [vectors_desc.Width as u32, vectors_desc.Height];
    let fits = |w: u64, h: u32| u64::from(f.render[0]) <= w && f.render[1] <= h;
    if !fits(vectors_desc.Width, vectors_desc.Height) || !fits(color_desc.Width, color_desc.Height) {
        return skip();
    }
    let Some(pass) = pass() else { return skip() };
    let mut slot = HISTORY.lock().unwrap_or_else(|e| e.into_inner());
    let Some(h) = history(&mut slot, size) else { return false };
    let compare = history_holds(h.last, f.now, f.render, f.reset);
    let (write, read) = (&h.luma[h.write], &h.luma[1 - h.write]);
    for ours in [write, read, &h.picks[0], &h.picks[1]] {
        list.keep(ours);
    }
    let first = pass.next.fetch_add(1, Relaxed) % FRAMES * FRAME_VIEWS;
    let cpu = |at: u32| D3D12_CPU_DESCRIPTOR_HANDLE { ptr: pass.cpu + ((first + at) * pass.step) as usize };
    let srv = |texture: &ID3D12Resource, format: DXGI_FORMAT, at: u32, by: &'static str| {
        let view = D3D12_SHADER_RESOURCE_VIEW_DESC {
            Format: format,
            ViewDimension: D3D12_SRV_DIMENSION_TEXTURE2D,
            Shader4ComponentMapping: D3D12_DEFAULT_SHADER_4_COMPONENT_MAPPING,
            Anonymous: D3D12_SHADER_RESOURCE_VIEW_DESC_0 {
                Texture2D: D3D12_TEX2D_SRV { MipLevels: 1, ..Default::default() },
            },
        };
        // SAFETY: a live texture and a slot of our heap, which a frame uses again only FRAMES frames later.
        unsafe { host.device.CreateShaderResourceView(texture, Some(&view), cpu(at)) };
        crate::shows::wrote(cpu(at), Some(texture), by);
    };
    let uav = |texture: &ID3D12Resource, format: DXGI_FORMAT, at: u32, by: &'static str| {
        let view = D3D12_UNORDERED_ACCESS_VIEW_DESC {
            Format: format,
            ViewDimension: D3D12_UAV_DIMENSION_TEXTURE2D,
            Anonymous: D3D12_UNORDERED_ACCESS_VIEW_DESC_0 { Texture2D: D3D12_TEX2D_UAV::default() },
        };
        // SAFETY: as above.
        unsafe { host.device.CreateUnorderedAccessView(texture, None::<&ID3D12Resource>, Some(&view), cpu(at)) };
        crate::shows::wrote(cpu(at), Some(texture), by);
    };
    // The pass of each table, what it writes, the state that rests in, and what it reads; a read it does not make is one it
    // does.
    let luma = "as shadow motion's view of the luminance";
    let picks = "as shadow motion's view of its picks";
    let vectors = "as shadow motion's view of frame generation's vectors";
    let table = |i: usize, reads: [(&ID3D12Resource, DXGI_FORMAT, &'static str); 4], write: (&ID3D12Resource, DXGI_FORMAT, &'static str)| {
        let at = i as u32 * VIEWS;
        for (slot, (texture, format, by)) in reads.into_iter().enumerate() {
            srv(texture, format, at + slot as u32, by);
        }
        uav(write.0, write.1, at + 4, write.2);
    };
    table(0, [(color, color_view, "as shadow motion's view of the title's colour"); 4], (write, LUMA_FORMAT, luma));
    let mut runs = vec![(0, write, REST)];
    if compare {
        for i in 0..=SPREAD {
            let (from, to) = (&h.picks[1 - i % 2], &h.picks[i % 2]);
            table(
                1 + i,
                [(write, LUMA_FORMAT, luma), (read, LUMA_FORMAT, luma), (f.vectors, vectors_view, vectors), (from, PICKED_FORMAT, picks)],
                (to, PICKED_FORMAT, picks),
            );
            runs.push((if i == 0 { 1 } else { 2 }, to, REST));
        }
        table(TABLES - 1, [(&h.picks[SPREAD % 2], PICKED_FORMAT, picks); 4], (f.vectors, vectors_view, vectors));
        runs.push((3, f.vectors, INPUT_REST));
    }
    let constants = Constants {
        size: f.render.map(|v| v as i32),
        texel: size.map(|v| 1.0 / v as f32),
        scale: f.vectors_scale,
        reach: reach(f.render[1]),
        pad: 0,
        offset: [0, 1].map(|i| offset(h.jitter[i], f.jitter[i])),
    };
    crate::cardzones::own(list, CARD_NAME);
    list.mark_work();
    #[cfg(feature = "diagnostics")]
    list.note_op(|| format!("frame generation's shadow motion (ours): vectors corrected {compare}"));
    let l = &list.list;
    // SAFETY: an open list; the title's colour, readable by shaders; our textures and frame generation's copy, which the
    // list keeps, each taken from its state of rest to the one its pass writes in and back; our heap, root signature and
    // pipelines, live as long as the process; constants of the root signature's count.
    list.foreign(|| unsafe {
        l.SetDescriptorHeaps(&[Some(pass.views.clone())]);
        l.SetComputeRootSignature(&pass.root);
        l.SetComputeRoot32BitConstants(0, CONSTANTS, (&raw const constants).cast(), 0);
        for (i, &(shader, target, rest)) in runs.iter().enumerate() {
            let table = pass.gpu + u64::from((first + i as u32 * VIEWS) * pass.step);
            l.ResourceBarrier(&[transition(target, rest, D3D12_RESOURCE_STATE_UNORDERED_ACCESS)]);
            l.SetPipelineState(&pass.pipelines[shader]);
            l.SetComputeRootDescriptorTable(1, D3D12_GPU_DESCRIPTOR_HANDLE { ptr: table });
            l.Dispatch(f.render[0].div_ceil(GROUP), f.render[1].div_ceil(GROUP), 1);
            l.ResourceBarrier(&[transition(target, D3D12_RESOURCE_STATE_UNORDERED_ACCESS, rest)]);
        }
    });
    h.write = 1 - h.write;
    h.last = Some((f.now, f.render));
    h.jitter = f.jitter;
    drop(slot);
    state.after_foreign(list);
    if compare { &RAN } else { &FILLED }.fetch_add(1, Relaxed);
    compare
}

/// The report's line (diagnostics builds): what ran since the last; none while no frame asked for it.
#[cfg(feature = "diagnostics")]
pub(crate) fn report(frames: f64) {
    let [ran, filled, skipped] = [&RAN, &FILLED, &SKIPPED].map(|n| n.swap(0, Relaxed) as f64);
    if ran + filled + skipped == 0.0 && GIVEN_UP.get().is_none() {
        return;
    }
    tracing::debug!(
        "  frame generation's shadow motion per frame of the title: {:.2} corrected, {:.2} that only kept the luminance (first \
         frame, cut or new size), {:.2} without it (no colour to read, or vectors at the output size){}",
        ran / frames,
        filled / frames,
        skipped / frames,
        GIVEN_UP.get().map_or(String::new(), |why| format!("; given up: {why}")),
    );
}

#[cfg(test)]
mod tests;
