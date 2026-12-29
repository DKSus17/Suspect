//! With real programs: copies of this very test under other names, each with a window of its own out of the screen. Only
//! those are ever named to be closed.

use super::*;
use std::os::windows::process::CommandExt;
use std::path::Path;
use std::process::{Child, Command, Stdio};
use windows::Win32::Foundation::{HWND, LPARAM, LRESULT, WPARAM};
use windows::Win32::Graphics::Direct3D::D3D_FEATURE_LEVEL_11_0;
use windows::Win32::Graphics::Direct3D12::{D3D12CreateDevice, ID3D12Device, ID3D12Heap, D3D12_HEAP_DESC, D3D12_HEAP_FLAG_ALLOW_ONLY_BUFFERS, D3D12_HEAP_PROPERTIES, D3D12_HEAP_TYPE_DEFAULT};
use windows::Win32::UI::Input::KeyboardAndMouse::EnableWindow;
use windows::Win32::UI::WindowsAndMessaging::*;

const KIND: &str = "SUSPECT_TEST_BOOST_KIND";
const HOLDS_MB: usize = 400;
const CARD_MB: u64 = 300;

fn fill(data: &mut [u64]) {
    let mut x = 0x9E37_79B9_7F4A_7C15u64;
    for v in data {
        x ^= x << 13;
        x ^= x >> 7;
        x ^= x << 17;
        *v = x;
    }
}

unsafe extern "system" fn window(hwnd: HWND, message: u32, w: WPARAM, l: LPARAM) -> LRESULT {
    let kind = std::env::var(KIND).unwrap_or_default();
    // SAFETY: windows of this thread.
    unsafe {
        match (message, kind.as_str()) {
            (WM_CLOSE, "deaf") => LRESULT(0),
            (WM_CLOSE, "asks") => {
                // As a dialog does it: a window of its own over this one, which takes no input meanwhile.
                let _ = CreateWindowExW(WINDOW_EX_STYLE(0), windows::core::w!("SuspectBoostTest"), windows::core::w!("Save?"), WS_VISIBLE | WS_POPUP, -20000, -20000, 200, 100, Some(hwnd), None, None, None);
                let _ = EnableWindow(hwnd, false);
                LRESULT(0)
            }
            (WM_DESTROY, _) => {
                PostQuitMessage(0);
                LRESULT(0)
            }
            _ => DefWindowProcW(hwnd, message, w, l),
        }
    }
}

/// Not a test of its own: what the copies run.
#[test]
fn program() {
    let Ok(kind) = std::env::var(KIND) else { return };
    let note = std::path::PathBuf::from(std::env::var_os("SUSPECT_TEST_BOOST_NOTE").unwrap());
    // (`SUSPECT_TEST_BOOST_SIZE`: RAM and card in MB and its minutes, for the comparison of the game with it open and closed.)
    let size: Vec<u64> = std::env::var("SUSPECT_TEST_BOOST_SIZE").ok().map(|t| t.split(',').map(|n| n.parse().unwrap()).collect()).unwrap_or(vec![HOLDS_MB as u64, CARD_MB, 1]);
    let mut ram = vec![0u64; (size[0] * MB / 8) as usize];
    fill(&mut ram);
    let mut held: Option<ID3D12Heap> = None;
    // SAFETY: windows and a heap of this process, all gone with it.
    unsafe {
        let mut device: Option<ID3D12Device> = None;
        if kind == "big" && D3D12CreateDevice(None, D3D_FEATURE_LEVEL_11_0, &mut device).is_ok() {
            let desc = D3D12_HEAP_DESC { SizeInBytes: size[1] * MB, Properties: D3D12_HEAP_PROPERTIES { Type: D3D12_HEAP_TYPE_DEFAULT, ..Default::default() }, Flags: D3D12_HEAP_FLAG_ALLOW_ONLY_BUFFERS, ..Default::default() };
            let _ = device.as_ref().unwrap().CreateHeap(&desc, &mut held);
        }
        let class = WNDCLASSW { lpfnWndProc: Some(window), lpszClassName: windows::core::w!("SuspectBoostTest"), ..Default::default() };
        RegisterClassW(&class);
        let hwnd = CreateWindowExW(WS_EX_NOACTIVATE | WS_EX_APPWINDOW, class.lpszClassName, windows::core::w!("Suspect Boost test"), WS_OVERLAPPEDWINDOW, -20000, -20000, 300, 200, None, None, None, None).unwrap();
        if kind != "tray" {
            let _ = ShowWindow(hwnd, SW_SHOWNOACTIVATE);
        }
        std::fs::write(&note, "ready").unwrap();
        // (Never left behind, whatever becomes of the test that opened it.)
        SetTimer(Some(hwnd), 1, size[2] as u32 * 60_000, None);
        let mut m = MSG::default();
        while GetMessageW(&mut m, None, 0, 0).as_bool() {
            match m.message {
                // (Its own: Windows puts timers of others in this queue too, once a window of it is activated.)
                WM_TIMER if m.hwnd == hwnd && m.wParam.0 == 1 => break,
                // How long it takes to go through all its memory once.
                WM_APP => {
                    let began = Instant::now();
                    let sum = ram.iter().step_by(512).fold(0u64, |a, b| a ^ b);
                    std::fs::write(&note, format!("{:.2} {}", began.elapsed().as_secs_f64() * 1000.0, sum & 1)).unwrap();
                }
                _ => {
                    DispatchMessageW(&m);
                }
            }
        }
    }
    drop((held, ram));
}

struct Copy {
    child: Child,
    exe: PathBuf,
    note: PathBuf,
}
impl Copy {
    fn open(dir: &Path, kind: &str) -> Copy {
        let exe = dir.join(kind).join(format!("Boost-{kind}.exe"));
        std::fs::create_dir_all(exe.parent().unwrap()).unwrap();
        std::fs::copy(std::env::current_exe().unwrap(), &exe).unwrap();
        let note = dir.join(format!("{kind}.txt"));
        let child = Command::new(&exe)
            .args(["--exact", "boost::tests::real::program"])
            .env(KIND, kind)
            .env("SUSPECT_TEST_BOOST_NOTE", &note)
            .stdout(Stdio::null())
            .creation_flags(0x0800_0000)
            .spawn()
            .unwrap();
        for _ in 0..200 {
            if note.is_file() {
                break;
            }
            std::thread::sleep(Duration::from_millis(50));
        }
        assert!(note.is_file(), "{kind} did not open");
        Copy { child, exe, note }
    }
    fn key(&self) -> String {
        self.exe.to_string_lossy().to_lowercase()
    }
}
impl Drop for Copy {
    fn drop(&mut self) {
        // Ours alone, by the handle it was started with.
        let _ = self.child.kill();
        let _ = self.child.wait();
    }
}

fn job(home: &Home, copies: &[&Copy], again: bool) -> Job {
    let apps = copies.iter().map(|c| (c.key(), c.key())).collect();
    save(home, &Settings { mode: CUSTOM.into(), reopen: again, apps, ..Settings::default() }).unwrap();
    Job { home: home.clone(), cfg: Config::default(), pc: crate::gpu::read(), smart: false, again }
}

/// Needs a desktop, a card and some 1.5 GB: by hand, `cargo test --lib boost -- --ignored --nocapture --test-threads 1`.
#[test]
#[ignore]
fn real_programs_close_as_by_their_x_and_no_other_way() {
    let s = Scratch::new("boost-real");
    // (Not in the home of the test: what is there is the game's, and protected.)
    let far = Scratch::new("boost-programs");
    let dir = far.0.root.clone();
    let mut copies = ["big", "asks", "deaf", "tray"].map(|kind| Copy::open(&dir, kind));
    // One of the player's own, as it were: it is not named, so it must stay.
    let mut other = Copy::open(&dir, "other");
    let job = job(&s.0, &copies.iter().collect::<Vec<_>>(), true);
    let seen = look(&s.0, &job.cfg, &job.pc);
    let of = |c: &Copy| seen.list.iter().find(|a| a.key == c.key()).unwrap_or_else(|| panic!("{} is not listed", c.key())).clone();
    let big = of(&copies[0]);
    println!("seen: {big:?}");
    assert!((HOLDS_MB as u64..HOLDS_MB as u64 + 150).contains(&big.ram_mb), "{} MB of RAM", big.ram_mb);
    assert!(big.vram_mb >= CARD_MB, "{} MB of the card", big.vram_mb);
    assert_eq!((big.shield, big.cannot, of(&copies[3]).cannot, of(&other).chosen), ("", "", "tray", false));

    let out = free(&job, &AtomicBool::new(false), Instant::now() + TO_PLAY);
    println!("{out:?}");
    assert_eq!(out.closed, ["Boost-big".to_lowercase()]);
    let why = |kind: &str| out.left.iter().find(|l| l.name == format!("boost-{kind}")).map(|l| l.why);
    assert_eq!((why("asks"), why("deaf"), why("tray")), (Some("asks"), Some("open"), Some("tray")));
    assert!(out.took_ms < 7000, "{} ms", out.took_ms);
    // What Windows gives back is near what it held; other programs of this PC move the rest.
    assert!(out.ram_mb.unwrap() > HOLDS_MB as u64 / 2 && out.vram_mb.unwrap() > CARD_MB / 2, "{out:?}");
    assert!(copies[0].child.try_wait().unwrap().is_some());
    for c in copies[1..].iter_mut().chain([&mut other]) {
        assert!(c.child.try_wait().unwrap().is_none(), "{} is still open", c.key());
    }

    // The one with its question open is not asked twice, and is said. (As by the button of the page, which notes nothing.)
    let twice = free(&Job { again: false, ..job }, &AtomicBool::new(false), Instant::now() + TO_PLAY);
    assert!(twice.closed.is_empty() && twice.left.iter().any(|l| l.name == "boost-asks" && l.why == "asks"), "{twice:?}");

    // What was closed opens again, once. (Another program in its place: this one, told nothing, would run every test.)
    std::fs::copy(r"C:\Windows\System32\rundll32.exe", &copies[0].exe).unwrap();
    let note = Note::read(&s.0).unwrap();
    assert!(note.apps.iter().any(|a| a.path == copies[0].exe.to_string_lossy()));
    assert_eq!((give_back(&s.0, Duration::ZERO), give_back(&s.0, Duration::ZERO)), (1, 0));
}

/// "Play now", the player's cancel and the clock: the game never waits longer than it should.
#[test]
#[ignore]
fn the_game_does_not_wait_for_a_program_that_stays() {
    let _alone = engine::CANCEL_TESTS.lock().unwrap_or_else(|e| e.into_inner());
    let (s, far) = (Scratch::new("boost-wait"), Scratch::new("boost-waited"));
    let deaf = Copy::open(&far.0.root, "deaf");
    let job = job(&s.0, &[&deaf], false);
    let run = |then: fn()| {
        let told = std::cell::RefCell::new(None);
        let began = Instant::now();
        let say = |p: Progress| {
            assert_eq!((p.state, p.stage), ("preparing", "boost"));
            std::thread::spawn(move || {
                std::thread::sleep(Duration::from_millis(1200));
                then();
            });
        };
        let end = super::super::around(&s.0, &job.cfg, &job.pc, || true, &say, &|o| *told.borrow_mut() = Some(o.clone()), || {
            assert!(on() && !engine::busy(), "the start finds its place free");
            Ok(())
        });
        println!("{end:?} after {:?}: {:?}", began.elapsed(), told.borrow());
        assert!(!on() && !engine::busy());
        (end, told.into_inner().map(|o: Outcome| o.what), began.elapsed())
    };
    let (end, what, took) = run(|| ());
    assert!(end.is_ok() && what == Some("done") && took < TO_PLAY + Duration::from_millis(500));
    let (end, what, took) = run(play_now);
    assert!(end.is_ok() && what == Some("skipped") && took < Duration::from_millis(3500), "{took:?}");
    let (end, what, _) = run(engine::cancel);
    assert_eq!((end, what), (Err("cancelled".into()), None));
}

/// One that asks whether to save is left to the player, and the game starts at once all the same.
#[test]
#[ignore]
fn the_game_starts_with_a_question_open() {
    let _alone = engine::CANCEL_TESTS.lock().unwrap_or_else(|e| e.into_inner());
    let (s, far) = (Scratch::new("boost-question"), Scratch::new("boost-questioned"));
    let mut asks = Copy::open(&far.0.root, "asks");
    let job = job(&s.0, &[&asks], false);
    let (told, began) = (std::cell::RefCell::new(None), Instant::now());
    let end = super::super::around(&s.0, &job.cfg, &job.pc, || true, &|_| (), &|o| *told.borrow_mut() = Some(o.clone()), || Ok("the game"));
    let (told, took) = (told.into_inner().unwrap(), began.elapsed());
    println!("{end:?} after {took:?}: {told:?}");
    assert!(end == Ok("the game") && told.closed.is_empty() && told.left[0].why == "asks" && took < Duration::from_secs(4));
    assert!(asks.child.try_wait().unwrap().is_none(), "it is still open, with its question");
}

/// Why Suspect Boost does not empty other programs' working sets, in numbers: `--nocapture` shows them.
#[test]
#[ignore]
fn emptying_a_working_set_only_moves_the_memory() {
    use windows::Win32::System::ProcessStatus::{EmptyWorkingSet, GetProcessMemoryInfo, PROCESS_MEMORY_COUNTERS};
    use windows::Win32::System::Threading::{OpenProcess, PROCESS_QUERY_INFORMATION, PROCESS_SET_QUOTA, PROCESS_VM_READ};
    let s = Scratch::new("boost-empty");
    let copy = Copy::open(&s.0.root, "deaf");
    // SAFETY: a program of ours, and the window it has.
    unsafe {
        let process = OpenProcess(PROCESS_QUERY_INFORMATION | PROCESS_SET_QUOTA | PROCESS_VM_READ, false, copy.child.id()).unwrap();
        let hwnd = FindWindowW(windows::core::w!("SuspectBoostTest"), windows::core::w!("Suspect Boost test")).unwrap();
        let faults = || {
            let mut m = PROCESS_MEMORY_COUNTERS::default();
            GetProcessMemoryInfo(process, &mut m, std::mem::size_of_val(&m) as u32).unwrap();
            (m.PageFaultCount, m.WorkingSetSize as u64 / MB)
        };
        let through = || {
            let _ = std::fs::remove_file(&copy.note);
            let before = faults().0;
            PostMessageW(Some(hwnd), WM_APP, WPARAM(0), LPARAM(0)).unwrap();
            while !copy.note.is_file() {
                std::thread::sleep(Duration::from_millis(5));
            }
            std::thread::sleep(Duration::from_millis(50));
            (std::fs::read_to_string(&copy.note).unwrap(), faults().0 - before)
        };
        println!("in place: {:?}", through());
        for wait in [0, 2, 10] {
            let (was, set) = (ram_now().unwrap(), faults().1);
            EmptyWorkingSet(process).unwrap();
            std::thread::sleep(Duration::from_secs(wait));
            let now = ram_now().unwrap();
            println!(
                "emptied, {wait} s later: working set {set} -> {} MB; available {:+} MB; committable {:+} MB; its next pass (ms, faults): {:?}",
                faults().1, now.free_mb as i64 - was.free_mb as i64, now.commit_mb as i64 - was.commit_mb as i64, through()
            );
        }
        let _ = windows::Win32::Foundation::CloseHandle(process);
    }
}
