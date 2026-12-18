//! What the monitor shows, gathered on its own thread from the engine's one
//! source of figures (`crate::metrics`, `crate::sensors`, `crate::cpuload`,
//! the memory accounts). What is not there is `None` and is shown as such.

use std::time::Instant;

use super::super::scene::Rgb;
use super::super::theme;
use super::alerts::{Alerts, Causes, Kind};
use super::{Mode, look};
use crate::hostmem::{Place, Pool};
use crate::metrics::{self, Limit, Second, Stats};

/// The frames the graph shows.
pub(super) const GRAPH: usize = 240;
/// The seconds the memory's history shows.
pub(super) const HISTORY: usize = metrics::MOMENTS;

/// What reaches the screen beside the title's own frames.
#[derive(Debug, Clone, Copy, Default, PartialEq)]
pub(super) enum Presented {
    /// Nothing is generated.
    #[default]
    Off,
    /// Generated frames with the title's own, a second, counted.
    Rate(f64),
    /// The generator does not say how many it shows.
    Unknown,
}

/// A pool's colour in the memory bar.
fn colour(pool: Pool) -> Rgb {
    match pool {
        Pool::Streamed => theme::POOL_STREAMED,
        Pool::Textures => theme::POOL_TEXTURES,
        Pool::Copies => theme::POOL_COPIES,
        Pool::FedHeap => theme::POOL_FED_HEAP,
        Pool::Geometry => theme::POOL_GEOMETRY,
        Pool::RayTracing => theme::POOL_RAY_TRACING,
        Pool::Bind => theme::POOL_BIND,
        Pool::FrameGen => theme::POOL_FRAME_GEN,
        Pool::Sharpen => theme::POOL_SHARPEN,
        Pool::RayReconstruction => theme::POOL_RAY_RECONSTRUCTION,
        Pool::Upload => theme::POOL_UPLOAD,
        Pool::ReadBack => theme::POOL_READ_BACK,
        Pool::Diagnostics => theme::POOL_DIAGNOSTICS,
        Pool::AliasPool => theme::POOL_ALIAS,
    }
}

/// A pool's name, bytes and colour.
pub(super) type PoolPart = (&'static str, u64, Rgb);

/// A pool with less than this on the card has no entry of its own.
const ROW_LEAST: u64 = 64 << 20;
/// Entries of the pool legend (two to a line).
const MOST_POOLS: usize = 8;

/// The pools of `used` bytes: the named ones of [`ROW_LEAST`] or more (with
/// the heaps' free space), what no pool names, and the rest as one.
fn pool_parts(mut parts: Vec<PoolPart>, used: u64) -> Vec<PoolPart> {
    let named: u64 = parts.iter().map(|p| p.1).sum();
    let unnamed = used.saturating_sub(named);
    if unnamed > 0 {
        parts.push((super::tr("perf.unnamed", "other"), unnamed, theme::POOL_OTHER));
    }
    parts.sort_by_key(|&(_, bytes, _)| std::cmp::Reverse(bytes));
    let mut small: u64 = parts.iter().filter(|p| p.1 < ROW_LEAST).map(|p| p.1).sum();
    parts.retain(|p| p.1 >= ROW_LEAST);
    if parts.len() >= MOST_POOLS {
        small += parts.split_off(MOST_POOLS - 1).iter().map(|p| p.1).sum::<u64>();
    }
    if small > 0 {
        parts.push((super::tr("perf.smaller", "smaller ones"), small, theme::POOL_SMALLER));
    }
    parts
}

fn pools(used: u64) -> Vec<PoolPart> {
    let a = crate::hostmem::now();
    let mut parts: Vec<PoolPart> =
        a.largest(Place::Card).into_iter().map(|(p, bytes)| (p.label(), bytes, colour(p))).collect();
    if a.free[Place::Card as usize] > 0 {
        parts.push((super::tr("perf.free", "free in heaps"), a.free[Place::Card as usize], theme::POOL_FREE));
    }
    pool_parts(parts, used)
}

/// What the developer's view adds.
#[derive(Debug, Clone, Default)]
pub(super) struct Inside {
    pub(super) pools: Vec<PoolPart>,
    /// What the layer aims to stay under.
    pub(super) target: Option<u64>,
    /// The title's streaming pool: used and its budget.
    pub(super) streaming: Option<(u64, u64)>,
    /// How far the far textures are thinned (0: as the title chooses).
    pub(super) thinned: u32,
    /// The memory zone's name, and whether its steps are taken.
    pub(super) zone: (&'static str, bool),
    /// Pipelines ready, being made, and queued behind those.
    pub(super) pipelines: [u64; 3],
    /// Made since play began, and those a title thread waited for.
    pub(super) in_play: Option<(u64, u64)>,
    /// Label, value and colour (Reflex 2 Frame Warp).
    pub(super) warp: Vec<(&'static str, String, Rgb)>,
}

/// Everything one drawing of the monitor shows.
#[derive(Debug, Clone, Default)]
pub(super) struct Readout {
    pub(super) mode: Mode,
    /// The groups the player leaves on ([`super::SHOW_GPU`] and the rest).
    pub(super) show: u32,
    /// The title's rate and frame time over the last second.
    pub(super) rate: Option<(f32, f32)>,
    pub(super) presented: Presented,
    /// The last minute's frames.
    pub(super) stats: Option<Stats>,
    /// The last frames' times, milliseconds, oldest first.
    pub(super) graph: Vec<f32>,
    pub(super) second: Option<Second>,
    pub(super) cpu: Option<crate::cpuload::CpuPercentages>,
    pub(super) limit: Option<(Limit, bool)>,
    pub(super) ram: u64,
    /// The card's own memory this process uses, and what Windows lets it use.
    pub(super) vram: Option<(u64, u64)>,
    /// The PC's memory the card works in: used and its budget.
    pub(super) shared: Option<(u64, u64)>,
    /// The share of the budget used, a second each, oldest first; `None` for
    /// a second without a figure.
    pub(super) history: Vec<Option<f32>>,
    pub(super) sensors: Option<crate::sensors::Reading>,
    /// Render width and height, then output width and height.
    pub(super) sizes: Option<[u32; 4]>,
    /// The modes in force, in words.
    pub(super) modes: Vec<String>,
    pub(super) inside: Option<Inside>,
    pub(super) alerts: Vec<Kind>,
}

/// What the monitor's thread keeps between two readings.
#[derive(Default)]
pub(super) struct Keeper {
    minute: Vec<f32>,
    /// The presents' count at the last readings, oldest first.
    presents: std::collections::VecDeque<(Instant, u64)>,
    alerts: Alerts,
}

/// The readings the presented rate is over.
const PRESENT_SAMPLES: usize = 5;

impl Keeper {
    /// A reading for `mode`: what it does not show is not asked for.
    pub(super) fn read(&mut self, mode: Mode) -> Readout {
        let now = Instant::now();
        metrics::copy_minute(&mut self.minute);
        self.presents.push_back((now, metrics::presents()));
        if self.presents.len() > PRESENT_SAMPLES {
            self.presents.pop_front();
        }
        let generated = crate::dlssfg::generated_each() > 0 || crate::xefg::status().is_some();
        let presented = match (generated, self.presents.front(), self.presents.back()) {
            (false, ..) => Presented::Off,
            (true, Some(&a), Some(&b)) if metrics::presents_counted() && b.0 > a.0 => Presented::Rate(metrics::rate(a, b)),
            (true, ..) if !metrics::presents_counted() => Presented::Unknown,
            _ => Presented::Off,
        };
        let second = metrics::last_second();
        let rate = metrics::last_rate(&self.minute);
        let cpu = crate::cpuload::percent();
        // The card's memory as the manager reads it, so that both say the same.
        let vram = crate::cardmem::figures().filter(|f| f.system != 0).map(|f| (f.used, f.system));
        let waiting = crate::pipeline::host_counts()[3];
        let sensors = (mode >= Mode::Advanced).then(crate::sensors::latest).flatten();
        let mut r = Readout {
            mode,
            show: look().show,
            rate,
            presented,
            stats: Stats::of(&self.minute),
            second,
            cpu,
            vram,
            sensors,
            alerts: self.alerts.step(
                Causes {
                    vram,
                    playing: second.is_some(),
                    heat: sensors.is_some_and(|s| s.held.heat),
                    no_upscaler: crate::dlss::asked_and_missing(),
                    waiting,
                },
                now,
            ),
            ..Readout::default()
        };
        if mode < Mode::Advanced {
            return r;
        }
        r.graph = self.minute[self.minute.len().saturating_sub(GRAPH)..].to_vec();
        r.limit = rate.map(|(fps, _)| {
            metrics::limit(second.map(|s| s.busy_pct), cpu.and_then(|c| c.2), f64::from(fps), crate::frame::limit_fps())
        });
        r.ram = crate::host::private_resident();
        r.shared = crate::host::host().and_then(|h| h.video_memory_groups()).map(|g| (g[1][1], g[1][0]));
        r.history = metrics::moments().iter().map(|m| m.vram.map(|(used, budget)| used as f32 / budget.max(1) as f32)).collect();
        r.sizes = crate::dlss::dispatch_sizes();
        r.modes = super::MODES.get().map(|modes| modes()).unwrap_or_default();
        if mode == Mode::Developer {
            let [made, loaded, making, waiting] = crate::pipeline::host_counts();
            let zone = crate::vramzones::now().name();
            r.inside = Some(Inside {
                pools: vram.map(|(used, _)| pools(used)).unwrap_or_default(),
                target: crate::cardmem::figures().map(|f| f.target()),
                streaming: crate::pager::pressure_sample().map(|(_, _, used, budget)| (used, budget)),
                thinned: crate::cardmem::pressure_level(),
                zone: (super::tr(zone.0, zone.1), crate::vramzones::active().is_some()),
                pipelines: [made + loaded, making, waiting.saturating_sub(making)],
                in_play: crate::pipeline::made_in_play(),
                warp: crate::framewarp::overlay_stats().map(warp_rows).unwrap_or_default(),
            });
        }
        r
    }
}

/// The Reflex 2 Frame Warp lines.
fn warp_rows(fw: crate::framewarp::OverlayStats) -> Vec<(&'static str, String, Rgb)> {
    use super::tr;
    use crate::framewarp::WarpState;
    let state = |text: &'static str, colour| (tr("perf.frame_warp", "Reflex 2 Frame Warp"), text.to_owned(), colour);
    let idle = match fw.state {
        WarpState::MissingDll => Some((tr("perf.warp_missing", "latewarp DLL missing"), theme::AMBER)),
        WarpState::NgxFailed => Some((tr("perf.warp_failed", "NGX failed"), theme::AMBER)),
        WarpState::BlockedByFg if !fw.with_fg => Some((tr("perf.warp_fg_off", "off with frame generation"), theme::DIM)),
        WarpState::BlockedByFg => Some((tr("perf.warp_fg_other", "DLSS frame generation only"), theme::AMBER)),
        WarpState::DriverSetting => Some((tr("perf.warp_driver", "driver setting missing"), theme::AMBER)),
        WarpState::FieldRefused => Some((tr("perf.warp_field", "field refused"), theme::AMBER)),
        WarpState::Stretched => Some((tr("perf.warp_stretched", "off: stretched picture"), theme::DIM)),
        WarpState::CalibratingMouse => Some((tr("perf.warp_calibrating", "calibrating"), theme::DIM)),
        WarpState::Ready => Some((tr("perf.warp_ready", "ready"), theme::DIM)),
        WarpState::Active => None,
    };
    if let Some((text, colour)) = idle {
        return vec![state(text, colour)];
    }
    let gpu_ms = fw.gpu_us as f64 / 1000.0;
    vec![
        state(tr("perf.warp_on", "on"), theme::BRIGHT),
        (tr("perf.input_age", "Input age"), format!("{:.1} ms", fw.age_ms), theme::WHITE),
        (tr("perf.warp_gpu", "Warp on the GPU"), format!("{gpu_ms:.2} ms   {:.1}\u{00B0}", fw.warp_deg), theme::WHITE),
    ]
}

#[cfg(test)]
pub(super) mod tests {
    use super::*;
    use crate::framewarp::OverlayStats;

    /// Made-up figures of a hard moment on an 8 GB card, for the drawings.
    pub(in crate::overlay::perf) fn simulated(mode: Mode) -> Readout {
        let graph: Vec<f32> = (0..GRAPH)
            .map(|i| if i % 83 == 60 { 61.0 } else { 23.0 + (i * 13 % 17) as f32 * 0.35 + (i as f32 / 22.0).sin() * 2.5 })
            .collect();
        let mut minute: Vec<f32> = graph.iter().copied().cycle().take(2400).collect();
        minute.extend([104.0, 25.0]);
        let gb = |v: f64| (v * f64::from(1u32 << 30)) as u64;
        Readout {
            mode,
            show: super::super::SHOW_ALL,
            rate: Some((41.3, 24.2)),
            presented: Presented::Rate(81.7),
            stats: Stats::of(&minute),
            graph,
            second: Some(Second { fps: 41.3, ms: 24.2, prepare_ms: 9.8, wait_ms: 6.1, busy_pct: 93.0, copied_mb: 12.0, draws: 6120.0 }),
            cpu: Some((41.0, 55.0, Some(88.0))),
            limit: Some((Limit::Card, false)),
            ram: gb(9.2),
            vram: Some((gb(6.62), gb(7.03))),
            shared: Some((gb(0.4), gb(7.9))),
            history: (0..HISTORY).map(|i| (i != 40).then_some(0.72 + i as f32 * 0.0018)).collect(),
            sensors: Some(crate::sensors::Reading {
                at: Instant::now(),
                temperature_c: Some(71),
                power_w: Some(204.0),
                power_limit_w: Some(220.0),
                core_mhz: Some(1890),
                memory_mhz: Some(7001),
                busy_pct: Some(97),
                held: crate::sensors::Held { heat: false, power: true },
            }),
            sizes: Some([1114, 626, 1920, 1080]),
            modes: ["DLSS Balanced", "DLSS FG 2x", "RT off", "Reflex on", "FPS mode on"].map(str::to_owned).to_vec(),
            inside: (mode == Mode::Developer).then(|| Inside {
                pools: pool_parts(
                    [Pool::Streamed, Pool::Textures, Pool::Geometry, Pool::RayTracing, Pool::Copies, Pool::FrameGen]
                        .into_iter()
                        .enumerate()
                        .map(|(i, p)| (p.label(), gb(2.9) >> i.min(4), colour(p)))
                        .collect(),
                    gb(6.62),
                ),
                target: Some(gb(6.18)),
                streaming: Some((gb(1.9), gb(2.4))),
                thinned: 1,
                zone: {
                    let name = crate::vramzones::Zone::Recycle.name();
                    (super::super::tr(name.0, name.1), true)
                },
                pipelines: [4821, 3, 41],
                in_play: Some((62, 4)),
                warp: warp_rows(OverlayStats {
                    state: crate::framewarp::WarpState::Active,
                    with_fg: true,
                    gpu_us: 120,
                    age_ms: 21.6,
                    warp_deg: 1.4,
                }),
            }),
            alerts: vec![Kind::Budget(94), Kind::Shaders(41)],
        }
    }

    #[test]
    fn pool_parts_keep_the_large_ones_and_add_up_the_rest() {
        let names = ["a", "b", "c", "d", "e", "f", "g", "h", "i"];
        let mut parts: Vec<PoolPart> = names.iter().map(|&n| (n, 1u64 << 30, theme::BRIGHT)).collect();
        parts.push(("tiny", 1 << 20, theme::BRIGHT));
        let used = (10u64 << 30) + (1 << 20);
        let out = pool_parts(parts, used);
        assert_eq!(out.len(), MOST_POOLS);
        assert_eq!(out.iter().map(|p| p.1).sum::<u64>(), used);
    }

    #[test]
    fn framewarp_rows_cover_every_state() {
        use crate::framewarp::WarpState;
        let stats = |state| OverlayStats { state, with_fg: true, gpu_us: 120, age_ms: 21.6, warp_deg: 1.4 };
        assert_eq!(warp_rows(stats(WarpState::MissingDll))[0].1, "latewarp DLL missing");
        assert_eq!(warp_rows(stats(WarpState::DriverSetting))[0].1, "driver setting missing");
        assert_eq!(warp_rows(stats(WarpState::CalibratingMouse))[0].1, "calibrating");
        for v in 0..=8 {
            let state = WarpState::from_u8(v);
            assert_eq!(warp_rows(stats(state)).len(), if state == WarpState::Active { 3 } else { 1 }, "{state:?}");
        }
    }

    /// With no game there is nothing to show, and nothing is made up.
    #[test]
    fn should_read_nothing_where_there_is_nothing() {
        let r = Keeper::default().read(Mode::Developer);
        assert!(r.rate.is_none() && r.stats.is_none() && r.second.is_none());
        assert_eq!(r.presented, Presented::Off);
        assert!(r.alerts.is_empty() && r.graph.is_empty());
    }
}
