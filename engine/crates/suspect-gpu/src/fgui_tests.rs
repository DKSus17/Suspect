//! The interface motion pass on the card, with made-up planes: what is drawn for the frame half way is compared, pixel
//! by pixel, with the same plane drawn with its markers put half way by hand, or with the plane as it is.

use super::*;
use windows::Win32::System::Threading::{CreateEventW, INFINITE, WaitForSingleObject};
use windows::core::Interface;

const PLANE: [usize; 2] = [3840, 2160];
const RGBA: DXGI_FORMAT = DXGI_FORMAT_R8G8B8A8_UNORM;
type State = D3D12_RESOURCE_STATES;
const READ: State = D3D12_RESOURCE_STATE_NON_PIXEL_SHADER_RESOURCE;
const DRAWN: State = D3D12_RESOURCE_STATE_PIXEL_SHADER_RESOURCE;

/// A queue and a list of the test's own on the host's device.
struct Card {
    host: &'static crate::host::Host,
    queue: ID3D12CommandQueue,
    allocator: ID3D12CommandAllocator,
    list: ID3D12GraphicsCommandList,
    fence: ID3D12Fence,
    sent: u64,
    times: ID3D12QueryHeap,
    read: ID3D12Resource,
}

fn card() -> Option<Card> {
    let Some(host) = crate::host::host() else {
        assert!(std::env::var_os("SUSPECT_TEST_REQUIRE_GPU").is_none(), "no D3D12 device");
        eprintln!("skip: no D3D12 device (is D3D12\\D3D12Core.dll beside the test program?)");
        return None;
    };
    let device = &host.device;
    unsafe {
        let kind = D3D12_COMMAND_LIST_TYPE_DIRECT;
        let queue = device.CreateCommandQueue(&D3D12_COMMAND_QUEUE_DESC { Type: kind, ..Default::default() }).unwrap();
        let allocator: ID3D12CommandAllocator = device.CreateCommandAllocator(kind).unwrap();
        let list = device.CreateCommandList(0, kind, &allocator, None).unwrap();
        let mut times = None;
        device
            .CreateQueryHeap(
                &D3D12_QUERY_HEAP_DESC { Type: D3D12_QUERY_HEAP_TYPE_TIMESTAMP, Count: 6, NodeMask: 0 },
                &mut times,
            )
            .unwrap();
        let fence = device.CreateFence(0, D3D12_FENCE_FLAG_NONE).unwrap();
        let read = buffer(device, 256, D3D12_HEAP_TYPE_READBACK);
        Some(Card { host, queue, allocator, list, fence, sent: 0, times: times.unwrap(), read })
    }
}

fn buffer(device: &ID3D12Device, bytes: u64, heap: D3D12_HEAP_TYPE) -> ID3D12Resource {
    let desc = D3D12_RESOURCE_DESC {
        Dimension: D3D12_RESOURCE_DIMENSION_BUFFER,
        Width: bytes,
        Height: 1,
        DepthOrArraySize: 1,
        MipLevels: 1,
        SampleDesc: DXGI_SAMPLE_DESC { Count: 1, Quality: 0 },
        Layout: D3D12_TEXTURE_LAYOUT_ROW_MAJOR,
        ..Default::default()
    };
    let state = if heap == D3D12_HEAP_TYPE_UPLOAD { D3D12_RESOURCE_STATE_GENERIC_READ } else { D3D12_RESOURCE_STATE_COPY_DEST };
    let mut made = None;
    unsafe {
        device
            .CreateCommittedResource(
                &D3D12_HEAP_PROPERTIES { Type: heap, ..Default::default() },
                D3D12_HEAP_FLAG_NONE,
                &desc,
                state,
                None,
                &mut made,
            )
            .unwrap();
    }
    made.unwrap()
}

impl Card {
    fn texture(&self, size: [usize; 2], flags: D3D12_RESOURCE_FLAGS, state: State) -> ID3D12Resource {
        let desc = D3D12_RESOURCE_DESC {
            Dimension: D3D12_RESOURCE_DIMENSION_TEXTURE2D,
            Width: size[0] as u64,
            Height: size[1] as u32,
            DepthOrArraySize: 1,
            MipLevels: 1,
            Format: RGBA,
            SampleDesc: DXGI_SAMPLE_DESC { Count: 1, Quality: 0 },
            Flags: flags,
            ..Default::default()
        };
        let mut made = None;
        unsafe {
            self.host
                .device
                .CreateCommittedResource(
                    &D3D12_HEAP_PROPERTIES { Type: D3D12_HEAP_TYPE_DEFAULT, ..Default::default() },
                    D3D12_HEAP_FLAG_NONE,
                    &desc,
                    state,
                    None,
                    &mut made,
                )
                .unwrap();
        }
        made.unwrap()
    }

    fn go(&mut self) {
        unsafe {
            self.list.Close().unwrap();
            self.queue.ExecuteCommandLists(&[Some(self.list.cast().unwrap())]);
            self.sent += 1;
            self.queue.Signal(&self.fence, self.sent).unwrap();
            let done = CreateEventW(None, false, false, None).unwrap();
            self.fence.SetEventOnCompletion(self.sent, done).unwrap();
            WaitForSingleObject(done, INFINITE);
            assert_eq!(self.fence.GetCompletedValue(), self.sent, "the card stopped: {:?}", self.host.device.GetDeviceRemovedReason());
            self.allocator.Reset().unwrap();
            self.list.Reset(&self.allocator, None).unwrap();
        }
    }

    fn copy(&self, texture: &ID3D12Resource, linear: &ID3D12Resource, size: [usize; 2], pitch: usize, up: bool) {
        let whole = D3D12_TEXTURE_COPY_LOCATION {
            pResource: unsafe { std::mem::transmute_copy(texture) },
            Type: D3D12_TEXTURE_COPY_TYPE_SUBRESOURCE_INDEX,
            Anonymous: D3D12_TEXTURE_COPY_LOCATION_0 { SubresourceIndex: 0 },
        };
        let placed = D3D12_TEXTURE_COPY_LOCATION {
            pResource: unsafe { std::mem::transmute_copy(linear) },
            Type: D3D12_TEXTURE_COPY_TYPE_PLACED_FOOTPRINT,
            Anonymous: D3D12_TEXTURE_COPY_LOCATION_0 {
                PlacedFootprint: D3D12_PLACED_SUBRESOURCE_FOOTPRINT {
                    Offset: 0,
                    Footprint: D3D12_SUBRESOURCE_FOOTPRINT {
                        Format: RGBA,
                        Width: size[0] as u32,
                        Height: size[1] as u32,
                        Depth: 1,
                        RowPitch: pitch as u32,
                    },
                },
            },
        };
        let (to, from) = if up { (&whole, &placed) } else { (&placed, &whole) };
        unsafe { self.list.CopyTextureRegion(to, 0, 0, 0, from, None) };
    }

    fn upload(&mut self, picture: &Picture, rest: State) -> ID3D12Resource {
        let size = picture.size;
        let texture = self.texture(size, D3D12_RESOURCE_FLAG_NONE, D3D12_RESOURCE_STATE_COPY_DEST);
        let pitch = (size[0] * 4).next_multiple_of(256);
        let up = buffer(&self.host.device, (pitch * size[1]) as u64, D3D12_HEAP_TYPE_UPLOAD);
        unsafe {
            let mut at = std::ptr::null_mut();
            up.Map(0, None, Some(&mut at)).unwrap();
            for y in 0..size[1] {
                std::ptr::copy_nonoverlapping(
                    picture.texels[y * size[0]..].as_ptr().cast::<u8>(),
                    at.cast::<u8>().add(y * pitch),
                    size[0] * 4,
                );
            }
            up.Unmap(0, None);
        }
        self.copy(&texture, &up, size, pitch, true);
        unsafe { self.list.ResourceBarrier(&[transition(&texture, D3D12_RESOURCE_STATE_COPY_DEST, rest)]) };
        self.go();
        texture
    }

    fn download(&mut self, texture: &ID3D12Resource, state: State, size: [usize; 2]) -> Picture {
        let pitch = (size[0] * 4).next_multiple_of(256);
        let down = buffer(&self.host.device, (pitch * size[1]) as u64, D3D12_HEAP_TYPE_READBACK);
        unsafe { self.list.ResourceBarrier(&[transition(texture, state, D3D12_RESOURCE_STATE_COPY_SOURCE)]) };
        self.copy(texture, &down, size, pitch, false);
        unsafe { self.list.ResourceBarrier(&[transition(texture, D3D12_RESOURCE_STATE_COPY_SOURCE, state)]) };
        self.go();
        let mut picture = Picture::new(size);
        unsafe {
            let mut at = std::ptr::null_mut();
            down.Map(0, None, Some(&mut at)).unwrap();
            for y in 0..size[1] {
                std::ptr::copy_nonoverlapping(
                    at.cast::<u8>().add(y * pitch),
                    picture.texels[y * size[0]..].as_mut_ptr().cast::<u8>(),
                    size[0] * 4,
                );
            }
            down.Unmap(0, None);
        }
        picture
    }

    fn mark(&self, n: u32) {
        unsafe { self.list.EndQuery(&self.times, D3D12_QUERY_TYPE_TIMESTAMP, n) };
    }

    /// The moves a survey ended with: how many pieces, how many move, and each that does with its way in texels.
    fn moves(&mut self, survey: &Survey) -> (u32, Vec<[f32; 6]>, [f32; 2]) {
        let p = parts(survey.grid);
        let bytes = u64::from((MOST + 1) * MOVE) * 4;
        let down = buffer(&self.host.device, bytes, D3D12_HEAP_TYPE_READBACK);
        unsafe {
            self.list.ResourceBarrier(&[transition(&survey.buffer, D3D12_RESOURCE_STATE_COMMON, D3D12_RESOURCE_STATE_COPY_SOURCE)]);
            self.list.CopyBufferRegion(&down, 0, &survey.buffer, p.moves, bytes);
        }
        self.go();
        let words = unsafe {
            let mut at = std::ptr::null_mut();
            down.Map(0, None, Some(&mut at)).unwrap();
            let words = std::slice::from_raw_parts(at.cast::<u32>(), bytes as usize / 4).to_vec();
            down.Unmap(0, None);
            words
        };
        let cell = survey.cell as f32;
        for m in words[..(MOST * MOVE) as usize].chunks_exact(MOVE as usize).filter(|m| m[7] != 0) {
            println!("    a piece at ({} {}) would go by {:.1} {:.1} and stays", m[0] * survey.cell, m[1] * survey.cell, f32::from_bits(m[4]) * cell, f32::from_bits(m[5]) * cell);
        }
        let header = &words[(MOST * MOVE) as usize..];
        let moved = words[..(MOST * MOVE) as usize]
            .chunks_exact(MOVE as usize)
            .filter(|m| m[6] == 1)
            .map(|m| {
                [
                    m[0] as f32 * cell,
                    m[1] as f32 * cell,
                    (m[2] + 1) as f32 * cell,
                    (m[3] + 1) as f32 * cell,
                    f32::from_bits(m[4]) * cell,
                    f32::from_bits(m[5]) * cell,
                ]
            })
            .collect();
        (header[10], moved, [f32::from_bits(header[9]), header[6] as f32])
    }
}

#[derive(Clone)]
struct Picture {
    size: [usize; 2],
    texels: Vec<[u8; 4]>,
}

impl Picture {
    fn new(size: [usize; 2]) -> Picture {
        Picture { size, texels: vec![[0; 4]; size[0] * size[1]] }
    }

    /// `colour` with its alpha over a box, whose edges may lie between texels.
    fn fill(&mut self, x: f32, y: f32, w: f32, h: f32, colour: [u8; 4]) {
        let share = |lo: f32, hi: f32, at: usize| (hi.min(at as f32 + 1.0) - lo.max(at as f32)).clamp(0.0, 1.0);
        for yy in y.max(0.0) as usize..((y + h).ceil().max(0.0) as usize).min(self.size[1]) {
            for xx in x.max(0.0) as usize..((x + w).ceil().max(0.0) as usize).min(self.size[0]) {
                let a = share(x, x + w, xx) * share(y, y + h, yy) * f32::from(colour[3]) / 255.0;
                let under = &mut self.texels[yy * self.size[0] + xx];
                for (c, under) in under.iter_mut().enumerate() {
                    let over = if c == 3 { 255.0 } else { f32::from(colour[c]) };
                    *under = (over * a + f32::from(*under) * (1.0 - a)).round() as u8;
                }
            }
        }
    }

    /// Strokes that look like letters, `n` of them, `high` texels high, from (x, y).
    fn text(&mut self, x: f32, y: f32, high: f32, n: u32, seed: u32, colour: [u8; 4]) {
        let (w, s) = (high * 0.45, high * 0.13);
        for g in 0..n {
            let h = hash(g, seed) | 1 << (hash(seed, g) % 7);
            let left = x + g as f32 * high * 0.62;
            for (k, [sx, sy, sw, sh]) in [
                [0.0, 0.0, w, s],
                [0.0, 0.0, s, high * 0.5],
                [w - s, 0.0, s, high * 0.5],
                [0.0, high * 0.45, w, s],
                [0.0, high * 0.5, s, high * 0.5],
                [w - s, high * 0.5, s, high * 0.5],
                [0.0, high - s, w, s],
            ]
            .into_iter()
            .enumerate()
            {
                if h >> k & 1 == 1 {
                    self.fill(left + sx, y + sy, sw, sh, colour);
                }
            }
        }
    }

    /// A diamond with a soft edge, as a marker is.
    fn diamond(&mut self, x: f32, y: f32, radius: f32, colour: [u8; 4]) {
        for yy in (y - radius).max(0.0) as usize..((y + radius).max(0.0) as usize + 2).min(self.size[1]) {
            for xx in (x - radius).max(0.0) as usize..((x + radius).max(0.0) as usize + 2).min(self.size[0]) {
                let d = (xx as f32 + 0.5 - x).abs() + (yy as f32 + 0.5 - y).abs();
                let a = (radius - d + 0.5).clamp(0.0, 1.0) * f32::from(colour[3]) / 255.0;
                let hole = d < radius * 0.45;
                let under = &mut self.texels[yy * self.size[0] + xx];
                for (c, under) in under.iter_mut().enumerate() {
                    let over = if c == 3 { 255.0 } else if hole { 20.0 } else { f32::from(colour[c]) };
                    *under = (over * a + f32::from(*under) * (1.0 - a)).round() as u8;
                }
            }
        }
    }

    /// A map: an opaque round picture that turns by `angle`, in a ring that does not, with icons that turn with it.
    fn map(&mut self, angle: f32) {
        let (cx, cy, r) = (420.0f32, 1760.0f32, 260.0f32);
        let (sin, cos) = angle.sin_cos();
        for yy in (cy - r) as usize..(cy + r) as usize {
            for xx in (cx - r) as usize..(cx + r) as usize {
                let (dx, dy) = (xx as f32 + 0.5 - cx, yy as f32 + 0.5 - cy);
                let d = dx.hypot(dy);
                if d > r {
                    continue;
                }
                let (u, v) = (dx * cos - dy * sin, dx * sin + dy * cos);
                let road = (u / 90.0).fract().abs() < 0.12 || (v / 70.0).fract().abs() < 0.12;
                let blip = (u - 90.0).hypot(v - 40.0) < 16.0 || (u + 60.0).hypot(v + 110.0) < 16.0;
                self.texels[yy * self.size[0] + xx] = if d > r - 10.0 {
                    [230, 230, 230, 255]
                } else if blip {
                    [250, 200, 30, 255]
                } else if road {
                    [170, 170, 170, 255]
                } else {
                    [40, 60, 45, 255]
                };
            }
        }
    }

    fn save(&self, name: &str) {
        let Some(folder) = std::env::var_os("SUSPECT_TEST_PICTURES") else { return };
        let [w, h] = self.size;
        let mut out = Vec::with_capacity(54 + w * h * 4);
        out.extend(b"BM");
        out.extend(((54 + w * h * 4) as u32).to_le_bytes());
        out.extend([0; 4]);
        out.extend(54u32.to_le_bytes());
        out.extend(40u32.to_le_bytes());
        out.extend((w as i32).to_le_bytes());
        out.extend((-(h as i32)).to_le_bytes());
        out.extend(1u16.to_le_bytes());
        out.extend(32u16.to_le_bytes());
        out.extend([0; 24]);
        out.extend(self.texels.iter().flat_map(|t| [t[2], t[1], t[0], 255]));
        std::fs::write(std::path::Path::new(&folder).join(format!("{name}.bmp")), out).unwrap();
    }
}

fn hash(a: u32, b: u32) -> u32 {
    let mut h = a.wrapping_mul(0x9E37_79B1) ^ b.wrapping_mul(0x85EB_CA77);
    h ^= h >> 15;
    h = h.wrapping_mul(0x2C1B_3C6D);
    h ^= h >> 12;
    h = h.wrapping_mul(0x297A_2D39);
    h ^ (h >> 15)
}

const WHITE: [u8; 4] = [255, 255, 255, 255];
const CYAN: [u8; 4] = [40, 220, 255, 255];
const AMBER: [u8; 4] = [255, 180, 40, 255];

/// What does not move in any scene: ammunition, a name, a box with words in it, a bar, a crosshair.
fn furniture(p: &mut Picture) {
    p.text(3400.0, 1960.0, 72.0, 5, 11, WHITE);
    p.text(3440.0, 2050.0, 36.0, 6, 12, [200, 200, 200, 220]);
    p.fill(1500.0, 120.0, 840.0, 110.0, [0, 0, 0, 120]);
    p.text(1540.0, 150.0, 48.0, 22, 13, WHITE);
    p.fill(120.0, 2080.0, 600.0, 14.0, [60, 200, 90, 255]);
    p.fill(1918.0, 1060.0, 4.0, 40.0, [255, 255, 255, 180]);
    p.fill(1900.0, 1078.0, 40.0, 4.0, [255, 255, 255, 180]);
}

/// A marker with its distance under it.
fn marker(p: &mut Picture, at: [f32; 2], metres: u32, colour: [u8; 4]) {
    p.diamond(at[0], at[1], 34.0, colour);
    p.text(at[0] - 46.0, at[1] + 44.0, 34.0, 4, metres, colour);
}

struct Out {
    today: Picture,
    drawn: Picture,
    truth: Option<Picture>,
    moves: Vec<[f32; 6]>,
    /// The reading, and what the draw takes over the plane's own.
    read_ms: f64,
    draw_ms: f64,
}

/// Draws the interface of the frame half way between `before` and `now` over a grey ground: as it was drawn before,
/// with the pieces on their way, and from `truth`, the plane as it should be there.
fn half_way(card: &mut Card, output: [usize; 2], before: &Picture, now: &Picture, truth: Option<&Picture>, camera: Option<&[[f32; 4]; 4]>) -> Out {
    between(card, output, before, now, truth, camera, 1, 0)
}

fn between(
    card: &mut Card,
    output: [usize; 2],
    before: &Picture,
    now: &Picture,
    truth: Option<&Picture>,
    camera: Option<&[[f32; 4]; 4]>,
    steps: u32,
    step: u32,
) -> Out {
    let size = [now.size[0] as u32, now.size[1] as u32];
    let (a, b) = (card.upload(before, READ), card.upload(now, READ));
    let (was, is) = (Survey::new(size).unwrap(), Survey::new(size).unwrap());
    assert!(read(&card.host.device, &card.list, &a, RGBA, &was, None, steps, None), "the passes were made");
    card.go();
    card.mark(0);
    assert!(read(&card.host.device, &card.list, &b, RGBA, &is, Some(&was), steps, camera.map(|m| (m, true))));
    card.mark(1);
    unsafe { card.list.ResourceBarrier(&[transition(&b, READ, DRAWN)]) };
    card.go();
    let target = card.texture(output, D3D12_RESOURCE_FLAG_ALLOW_RENDER_TARGET, D3D12_RESOURCE_STATE_RENDER_TARGET);
    let draw = |card: &mut Card, plane: &ID3D12Resource, moved: Option<(&Survey, f32)>| {
        let first = if moved.is_some() { 2 } else { 4 };
        let view = card.host.rtv(0, Some(&target), None);
        let out = [output[0] as u32, output[1] as u32];
        unsafe { card.list.ClearRenderTargetView(view, &[0.25, 0.25, 0.25, 1.0], None) };
        card.mark(first);
        assert!(crate::planes::record_moved(card.host, &card.list, &target, out, RGBA, plane, RGBA, true, moved));
        card.mark(first + 1);
        card.download(&target, D3D12_RESOURCE_STATE_RENDER_TARGET, output)
    };
    let today = draw(card, &b, None);
    let drawn = draw(card, &b, Some((&is, 1.0 - (step + 1) as f32 / (steps + 1) as f32)));
    let times = card.times.clone();
    unsafe { card.list.ResolveQueryData(&times, D3D12_QUERY_TYPE_TIMESTAMP, 0, 6, &card.read, 0) };
    card.go();
    let ticks = unsafe {
        let mut at = std::ptr::null_mut();
        card.read.Map(0, None, Some(&mut at)).unwrap();
        let ticks = *at.cast::<[u64; 6]>();
        card.read.Unmap(0, None);
        ticks
    };
    let ms = |a: u64, b: u64| b.wrapping_sub(a) as f64 * 1000.0 / unsafe { card.queue.GetTimestampFrequency() }.unwrap() as f64;
    let (read_ms, draw_ms) = (ms(ticks[0], ticks[1]), ms(ticks[2], ticks[3]) - ms(ticks[4], ticks[5]));
    let truth = truth.map(|truth| {
        let texture = card.upload(truth, DRAWN);
        draw(card, &texture, None)
    });
    let (pieces, moves, header) = card.moves(&is);
    println!("  {pieces} pieces, {} move, {:.1} % covered; read {read_ms:.3} ms, draw {draw_ms:+.3} ms", moves.len(), header[0] * 100.0);
    for m in &moves {
        println!("    ({:.0} {:.0})-({:.0} {:.0}) by {:.1} {:.1} texels", m[0], m[1], m[2], m[3], m[4], m[5]);
    }
    Out { today, drawn, truth, moves, read_ms, draw_ms }
}

/// The pixels two pictures differ in by more than `by`, and the most they do.
fn differ(a: &Picture, b: &Picture, by: i32) -> (usize, i32) {
    let mut most = 0;
    let n = a
        .texels
        .iter()
        .zip(&b.texels)
        .filter(|(a, b)| {
            let d = (0..3).map(|c| (i32::from(a[c]) - i32::from(b[c])).abs()).max().unwrap();
            most = most.max(d);
            d > by
        })
        .count();
    (n, most)
}

fn same(name: &str, out: &Out) {
    out.today.save(&format!("{name}-today"));
    out.drawn.save(&format!("{name}-drawn"));
    let (n, most) = differ(&out.today, &out.drawn, 1);
    assert_eq!(n, 0, "{name}: {n} pixels are not as they were (by up to {most})");
}

fn right(name: &str, out: &Out, by: i32, few: usize) {
    out.today.save(&format!("{name}-today"));
    out.drawn.save(&format!("{name}-drawn"));
    let truth = out.truth.as_ref().unwrap();
    truth.save(&format!("{name}-truth"));
    let (n, most) = differ(truth, &out.drawn, by);
    let (today, _) = differ(truth, &out.today, by);
    println!("  {name}: {n} pixels off by more than {by} (most {most}); {today} as it was drawn before");
    assert!(n <= few, "{name}: {n} pixels off by more than {by} (most {most})");
}

const FULL_HD: [usize; 2] = [1920, 1080];

#[test]
fn the_passes_and_the_draw_compile() {
    for pass in 0..PASSES {
        let code = crate::host::compile(
            &format!("#define PASS {pass}\n{}", source()),
            windows::core::s!("main"),
            windows::core::s!("cs_5_1"),
        );
        assert!(!code.unwrap_or_else(|e| panic!("pass {pass}: {e}")).is_empty());
    }
}

#[test]
fn the_present_does_not_wait_for_the_compiler() {
    if card().is_none() {
        return;
    }
    let asked = std::time::Instant::now();
    ready(RGBA);
    let waited = asked.elapsed();
    while !ready(RGBA) {
        assert!(asked.elapsed().as_secs() < 60, "the passes were never made");
        std::thread::sleep(std::time::Duration::from_millis(5));
    }
    println!("the first present waited {waited:?}; the passes were there after {:?}", asked.elapsed());
    assert!(waited.as_millis() < 100, "the present waited {waited:?}");
}

#[test]
fn only_a_plain_no_turns_it_off() {
    for no in ["0", " off ", "False", "no"] {
        assert!(!asked(Some(no)), "{no}");
    }
    for yes in [None, Some(""), Some("1"), Some("on"), Some("maybe")] {
        assert!(asked(yes), "{yes:?}");
    }
}

#[test]
fn a_far_point_was_where_the_cameras_matrix_puts_it() {
    let mut m = [[1.0, 0.0, 0.0, 0.0], [0.0, 1.0, 0.0, 0.0], [0.5, 0.25, 1.0, 0.0], [0.125, -0.5, 0.0, 1.0f32]];
    // Far is 0 in an inverted depth, and 1 in the other.
    assert_eq!(far_way(&m, true)[2], [0.125, -0.5, 1.0]);
    assert_eq!(far_way(&m, false)[2], [0.625, -0.25, 1.0]);
    m[0][3] = 0.3;
    assert_eq!(far_way(&m, true)[0], [1.0, 0.0, 0.3]);
}

#[test]
fn a_plane_is_cut_into_about_270_rows_of_even_cells() {
    for (height, cell) in [(2160, 8), (1440, 6), (1080, 4), (1600, 6), (720, 4), (540, 2), (4320, 16)] {
        assert_eq!(cell_of(height), cell, "{height}");
        assert!(height.div_ceil(cell) <= 270);
    }
    let p = parts([480, 270]);
    for at in [p.label, p.map, p.pieces, p.moves] {
        assert_eq!(at % 768, 0);
    }
    assert!(p.end < 3 << 20, "{}", p.end);
}

#[test]
fn a_marker_is_half_way_and_everything_else_stays() {
    let Some(mut card) = card() else { return };
    // The camera turns 48 pixels of a 1920x1080 picture: 96 texels of the plane. The map turns, a counter changes, a
    // subtitle appears.
    let scene = |at: f32, k: u32| {
        let mut p = Picture::new(PLANE);
        furniture(&mut p);
        p.map(0.3 + 0.05 * k as f32);
        p.text(3400.0, 1860.0, 60.0, 3, 100 + k, WHITE);
        if k == 1 {
            p.text(1100.0, 1880.0, 56.0, 40, 21, WHITE);
        }
        marker(&mut p, [2700.0 - 96.0 * at, 900.0 + 7.0 * at], 412, CYAN);
        p
    };
    for output in [FULL_HD, [2560, 1440], [3440, 1440]] {
        let out = half_way(&mut card, output, &scene(0.0, 0), &scene(1.0, 1), Some(&scene(0.5, 1)), None);
        right(&format!("marker-{}", output[0]), &out, 64, 40);
        assert!(!out.moves.is_empty());
    }
}

#[test]
fn a_plane_of_another_size_and_more_frames_between_come_out_as_well() {
    let Some(mut card) = card() else { return };
    let scene = |at: f32| {
        let mut p = Picture::new([1920, 1080]);
        p.text(900.0, 60.0, 28.0, 20, 13, WHITE);
        p.diamond(1200.0 - 61.0 * at, 500.0 + 11.0 * at, 18.0, AMBER);
        p.text(1178.0 - 61.0 * at, 524.0 + 11.0 * at, 20.0, 4, 99, AMBER);
        p
    };
    for step in 0..3 {
        let t = (step + 1) as f32 / 4.0;
        let out = between(&mut card, FULL_HD, &scene(0.0), &scene(1.0), Some(&scene(t)), None, 3, step);
        right(&format!("four-{step}"), &out, 64, 60);
    }
}

#[test]
fn a_fast_turn_is_followed_with_the_cameras_movement() {
    let Some(mut card) = card() else { return };
    // 430 texels to the left in one frame: farther than a piece is looked for without the camera.
    let far = 430.0;
    let scene = |at: f32| {
        let mut p = Picture::new(PLANE);
        furniture(&mut p);
        marker(&mut p, [2700.0 - far * at, 900.0], 412, CYAN);
        marker(&mut p, [1500.0 - far * at, 700.0], 87, AMBER);
        p
    };
    let mut turn = [[1.0, 0.0, 0.0, 0.0], [0.0, 1.0, 0.0, 0.0], [0.0, 0.0, 1.0, 0.0], [0.0, 0.0, 0.0, 1.0f32]];
    turn[3][0] = far / PLANE[0] as f32 * 2.0;
    let out = half_way(&mut card, FULL_HD, &scene(0.0), &scene(1.0), Some(&scene(0.5)), Some(&turn));
    right("turn", &out, 40, 24);
    let out = half_way(&mut card, FULL_HD, &scene(0.0), &scene(1.0), None, None);
    same("turn-unknown", &out);
}

#[test]
fn a_menu_a_map_and_words_that_change_stay_as_they_are() {
    let Some(mut card) = card() else { return };
    let play = |k: u32| {
        let mut p = Picture::new(PLANE);
        furniture(&mut p);
        p.map(0.3 + 0.05 * k as f32);
        p
    };
    println!("nothing moves");
    same("still", &half_way(&mut card, FULL_HD, &play(0), &play(0), None, None));
    println!("the map turns");
    same("map", &half_way(&mut card, FULL_HD, &play(0), &play(1), None, None));

    println!("a menu opens");
    let menu = |shift: f32, scroll: f32| {
        let mut p = Picture::new(PLANE);
        p.fill(0.0, 0.0, 3840.0, 2160.0, [10, 12, 20, 200]);
        for row in 0..12 {
            p.fill(300.0 + shift, 300.0 + 120.0 * row as f32, 1100.0, 100.0, [40, 44, 60, 255]);
            p.text(340.0 + shift, 326.0 + 120.0 * row as f32 - scroll, 48.0, 14, 40 + row, WHITE);
        }
        p
    };
    same("menu-opens", &half_way(&mut card, FULL_HD, &play(0), &menu(0.0, 0.0), None, None));
    println!("a menu slides");
    same("menu-slides", &half_way(&mut card, FULL_HD, &menu(-90.0, 0.0), &menu(0.0, 0.0), None, None));
    println!("a menu closes");
    same("menu-closes", &half_way(&mut card, FULL_HD, &menu(0.0, 0.0), &play(0), None, None));

    println!("a list with no ground under it scrolls");
    let list = |up: f32| {
        let mut p = Picture::new(PLANE);
        for row in 0..40 {
            for column in 0..3 {
                p.text(300.0 + 1100.0 * column as f32, 40.0 + 110.0 * row as f32 - up, 52.0, 24, 300 + row * 3 + column, WHITE);
            }
        }
        p
    };
    same("list", &half_way(&mut card, FULL_HD, &list(0.0), &list(37.0), None, None));

    println!("a subtitle takes the place of another, with words of it elsewhere");
    let subtitle = |first: u32, x: f32| {
        let mut p = play(0);
        let mut x = x;
        for (word, letters) in [(first, 5), (7, 3), (first + 1, 8), (8, 4), (first + 2, 6)] {
            p.text(x, 1880.0, 56.0, letters, 500 + word, WHITE);
            x += letters as f32 * 56.0 * 0.62 + 26.0;
        }
        p
    };
    same("subtitle", &half_way(&mut card, FULL_HD, &subtitle(20, 1100.0), &subtitle(30, 1160.0), None, None));

    println!("ammunition counts down");
    let count = |n: u32| {
        let mut p = play(0);
        p.text(3300.0, 1700.0, 90.0, 2, 900 + n, WHITE);
        p
    };
    for n in 0..6 {
        same("count", &half_way(&mut card, FULL_HD, &count(n), &count(n + 1), None, None));
    }
}

#[test]
fn in_doubt_a_marker_stays() {
    let Some(mut card) = card() else { return };
    let play = |draw: &dyn Fn(&mut Picture)| {
        let mut p = Picture::new(PLANE);
        furniture(&mut p);
        draw(&mut p);
        p
    };
    println!("a marker comes to lie over words");
    let over = |x: f32| play(&|p| marker(p, [x, 190.0], 412, CYAN));
    same("over-words", &half_way(&mut card, FULL_HD, &over(2500.0), &over(2300.0), None, None));
    println!("a marker appears, and one goes");
    let some = |x: Option<f32>| play(&|p| if let Some(x) = x { marker(p, [x, 900.0], 412, CYAN) });
    same("appears", &half_way(&mut card, FULL_HD, &some(None), &some(Some(2500.0)), None, None));
    same("goes", &half_way(&mut card, FULL_HD, &some(Some(2500.0)), &some(None), None, None));
    println!("a marker turns into another");
    let kind = |x: f32, metres: u32, c: [u8; 4]| play(&|p| marker(p, [x, 900.0], metres, c));
    same("another", &half_way(&mut card, FULL_HD, &kind(2500.0, 412, CYAN), &kind(2450.0, 412, AMBER), None, None));
    println!("a marker would pass over words that stay");
    let pass = |x: f32| {
        play(&|p| {
            p.diamond(x, 900.0, 34.0, CYAN);
            p.text(1960.0, 880.0, 40.0, 2, 77, WHITE);
        })
    };
    same("passes", &half_way(&mut card, FULL_HD, &pass(1880.0), &pass(2100.0), None, None));
    println!("two alike, each as near to where the other was");
    let two = |x: f32| {
        play(&|p| {
            for k in 0..4 {
                p.diamond(1700.0 + 180.0 * k as f32 + x, 900.0, 34.0, CYAN);
            }
        })
    };
    same("alike", &half_way(&mut card, FULL_HD, &two(0.0), &two(90.0), None, None));
}

#[test]
fn a_marker_whose_distance_counts_or_that_grows_a_little_still_goes() {
    let Some(mut card) = card() else { return };
    let scene = |at: f32, metres: u32, radius: f32| {
        let mut p = Picture::new(PLANE);
        furniture(&mut p);
        let (x, y) = (2300.0 + 80.0 * at, 800.0 - 24.0 * at);
        p.diamond(x, y, radius, CYAN);
        p.text(x - 46.0, y + 44.0, 34.0, 3, 412, CYAN);
        p.text(x - 46.0 + 3.0 * 34.0 * 0.62, y + 44.0, 34.0, 1, metres, CYAN);
        p
    };
    let out = half_way(&mut card, FULL_HD, &scene(0.0, 1, 33.4), &scene(1.0, 2, 34.0), Some(&scene(0.5, 2, 34.0)), None);
    right("grows", &out, 40, 30);
}

/// Markers of many kinds, each on its own way: every one is drawn once, half way or where it was drawn before.
#[test]
fn many_markers_are_each_drawn_once() {
    let Some(mut card) = card() else { return };
    for seed in 0..12u32 {
        let marks: Vec<_> = (0..14u32)
            .map(|k| {
                let r = |i: u32| (hash(seed * 97 + k, i) % 1000) as f32 / 1000.0;
                let at = [200.0 + (k % 7) as f32 * 520.0 + r(1) * 160.0, 420.0 + (k / 7) as f32 * 620.0 + r(2) * 260.0];
                (at, [(r(3) - 0.5) * 220.0, (r(4) - 0.5) * 120.0], k, r(5) < 0.3)
            })
            .collect();
        let scene = |at: f32| {
            let mut p = Picture::new(PLANE);
            furniture(&mut p);
            for &(place, way, kind, still) in &marks {
                let at = if still { 1.0 } else { at };
                let place = [place[0] + way[0] * at, place[1] + way[1] * at];
                marker(&mut p, place, 700 + kind, if kind % 2 == 0 { CYAN } else { AMBER });
            }
            p
        };
        let out = half_way(&mut card, FULL_HD, &scene(0.0), &scene(1.0), Some(&scene(0.5)), None);
        out.drawn.save(&format!("many-{seed}"));
        let truth = out.truth.as_ref().unwrap();
        // Round each marker, half way or where it is drawn without the pass: one of the two and nothing else.
        for (k, &(place, way, _, still)) in marks.iter().enumerate() {
            let near = |picture: &Picture, by: f32| {
                let (cx, cy) = ((place[0] + way[0] * by) / 2.0, (place[1] + way[1] * by) / 2.0);
                let mut off = 0;
                for y in (cy - 20.0) as usize..(cy + 42.0) as usize {
                    for x in (cx - 26.0) as usize..(cx + 26.0) as usize {
                        let (a, b) = (picture.texels[y * 1920 + x], out.drawn.texels[y * 1920 + x]);
                        off += usize::from((0..3).any(|c| (i32::from(a[c]) - i32::from(b[c])).abs() > 40));
                    }
                }
                off
            };
            let half = near(truth, if still { 1.0 } else { 0.5 });
            let today = near(&out.today, 1.0);
            assert!(half <= 60 || today <= 12, "round {seed}, marker {k}: {half} pixels off half way, {today} where it was");
        }
        let (off, _) = differ(truth, &out.drawn, 40);
        println!("  round {seed}: {off} pixels off in all");
    }
}

#[test]
fn a_plane_full_of_words_costs_little() {
    let Some(mut card) = card() else { return };
    let scene = |up: f32| {
        let mut p = Picture::new(PLANE);
        for row in 0..60 {
            p.text(20.0 + hash(row, 1) as f32 % 60.0, 10.0 + 36.0 * row as f32 - up, 24.0, 240, row, WHITE);
        }
        p
    };
    // Two hundred and forty words apart, all of them on their way; and what play looks like.
    let words = |along: f32| {
        let mut p = Picture::new(PLANE);
        for k in 0..240u32 {
            p.text(30.0 + 310.0 * (k % 12) as f32 + along, 20.0 + 106.0 * (k / 12) as f32, 40.0, 7, k, WHITE);
        }
        p
    };
    let play = |k: f32| {
        let mut p = Picture::new(PLANE);
        furniture(&mut p);
        p.map(0.3 + 0.05 * k);
        for m in 0..8 {
            marker(&mut p, [400.0 + 400.0 * m as f32 + 60.0 * k, 700.0 + 50.0 * m as f32], 500 + m, CYAN);
        }
        p
    };
    for (name, a, b) in [
        ("one great text", scene(0.0), scene(9.0)),
        ("240 words", words(0.0), words(33.0)),
        ("play", play(0.0), play(1.0)),
    ] {
        println!("{name}");
        let mut all: Vec<_> = (0..5)
            .map(|_| {
                let out = half_way(&mut card, [2560, 1440], &a, &b, None, None);
                out.read_ms + out.draw_ms
            })
            .collect();
        all.sort_by(f64::total_cmp);
        println!("  {name}: read and drawn in {:.3} ms, at most {:.3}", all[2], all[4]);
    }
}

/// Two planes from files (raw RGBA, 3840x2160), drawn half way: `SUSPECT_TEST_PLANES` names the folder and
/// `SUSPECT_TEST_PICTURES` where the pictures go.
#[test]
#[ignore = "needs planes made beforehand"]
fn planes_from_files() {
    let Some(mut card) = card() else { return };
    let folder = std::path::PathBuf::from(std::env::var_os("SUSPECT_TEST_PLANES").expect("SUSPECT_TEST_PLANES"));
    let load = |name: String| {
        let bytes = std::fs::read(folder.join(name)).ok()?;
        Some(Picture { size: PLANE, texels: bytes.chunks_exact(4).map(|t| [t[0], t[1], t[2], t[3]]).collect() })
    };
    let mut names: Vec<_> = std::fs::read_dir(&folder)
        .unwrap()
        .filter_map(|f| f.ok()?.file_name().to_str()?.strip_suffix("-a.rgba").map(str::to_owned))
        .collect();
    names.sort();
    for name in names {
        println!("{name}");
        let (a, b) = (load(format!("{name}-a.rgba")).unwrap(), load(format!("{name}-b.rgba")).unwrap());
        let truth = load(format!("{name}-half.rgba"));
        let out = half_way(&mut card, [2560, 1440], &a, &b, truth.as_ref(), None);
        out.today.save(&format!("{name}-today"));
        out.drawn.save(&format!("{name}-drawn"));
        if let Some(truth) = &out.truth {
            truth.save(&format!("{name}-truth"));
            let (n, most) = differ(truth, &out.drawn, 32);
            let (today, _) = differ(truth, &out.today, 32);
            println!("  {n} pixels off by more than 32 (most {most}); {today} as it was drawn before");
        }
        let (n, most) = differ(&out.today, &out.drawn, 1);
        println!("  {n} pixels are not as they were drawn before (most {most})");
    }
}
