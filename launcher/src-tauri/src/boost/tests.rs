use super::*;
use crate::home::scratch::Scratch;

fn proc(pid: u32, parent: u32, path: &str) -> Proc {
    Proc { pid, parent, born: u64::from(pid), name: path.rsplit('\\').next().unwrap().to_lowercase(), path: path.into(), ram: 100 * MB, ..Proc::default() }
}

fn around() -> Around {
    Around { me: 50, ours: vec![r"c:\users\x\appdata\local\suspect\".into(), r"d:\games\rdr\".into()] }
}

fn app<'a>(apps: &'a [App], name: &str) -> &'a App {
    apps.iter().find(|a| a.name == name).unwrap_or_else(|| panic!("no {name} in {apps:#?}"))
}

#[test]
fn a_program_is_all_its_processes_and_none_of_those_it_opened() {
    let mut all = vec![
        proc(10, 1, r"C:\Windows\explorer.exe"),
        proc(20, 10, r"C:\Users\x\AppData\Local\Chat\app-1.0.9035\Chat.exe"),
        proc(21, 20, r"C:\Users\x\AppData\Local\Chat\app-1.0.9035\Chat.exe"),
        proc(22, 20, r"C:\Users\x\AppData\Local\Chat\app-1.0.9035\modules\helper.exe"),
        proc(30, 10, r"C:\Program Files (x86)\Steam\steam.exe"),
        proc(31, 30, r"C:\Program Files (x86)\Steam\bin\cef\steamwebhelper.exe"),
        proc(32, 30, r"C:\Program Files (x86)\Steam\steamapps\common\Other\other.exe"),
        proc(40, 10, r"C:\Apps\Notes\notes.exe"),
        proc(41, 40, r"C:\Program Files (x86)\Microsoft\EdgeWebView\Application\131.0.1\msedgewebview2.exe"),
        proc(42, 41, r"C:\Program Files (x86)\Microsoft\EdgeWebView\Application\131.0.1\msedgewebview2.exe"),
        proc(43, 40, r"C:\Apps\Paint\paint.exe"),
    ];
    for p in &mut all {
        p.in_windows = p.path.starts_with(r"C:\Windows\");
    }
    let apps = group(&all, &around());
    for (name, count) in [("chat", 3), ("steam", 2), ("other", 1), ("notes", 3), ("paint", 1), ("explorer", 1)] {
        assert_eq!((app(&apps, name).count, app(&apps, name).ram_mb), (count, count as u64 * 100), "{name}");
    }
    assert_eq!(app(&apps, "chat").key, r"c:\users\x\appdata\local\chat\*\chat.exe", "the next version is the same program");
    // A parent's number that Windows gave to a later program is nobody's parent.
    let late = Proc { born: 99, ..proc(20, 10, r"C:\Apps\Late\late.exe") };
    assert_eq!(group(&[late, proc(21, 20, r"C:\Apps\Late\sub\old.exe")], &around()).len(), 2);
}

#[test]
fn many_small_processes_add_up() {
    let small: Vec<Proc> = (1..=8).map(|n| Proc { ram: MB / 2, ..proc(100 + n, 100, r"C:\Apps\A\a.exe") }).collect();
    assert_eq!(group(&small, &around())[0].ram_mb, 4);
}

#[test]
fn what_the_pc_or_the_game_needs_is_never_offered() {
    let of = |p: Proc| shield(&p, &around());
    let by = |company: &str| of(Proc { company: company.into(), ..proc(9, 1, r"C:\Program Files\X\x.exe") });
    assert_eq!(by("Some Editor Ltd"), "");
    for (company, why) in [
        ("NVIDIA Corporation", "driver"), ("Advanced Micro Devices, Inc.", "driver"), ("Intel Corporation", "driver"), ("Realtek Semiconductor", "driver"),
        ("AVAST Software", "antivirus"), ("ESET", "antivirus"), ("Malwarebytes Inc.", "antivirus"),
        ("TeamViewer Germany GmbH", "remote"), ("AnyDesk Software GmbH", "remote"),
        ("Logitech Inc.", "input"), ("NV Access", "input"), ("VB-AUDIO Software", "input"), ("BattlEye Innovations e.K.", "anticheat"),
    ] {
        assert_eq!(by(company), why, "{company}");
    }
    // A maker's name inside another word is no maker.
    assert_eq!(by("Researchcorsairs"), "");
    for (path, why) in [
        (r"C:\Users\x\AppData\Local\Suspect\versions\3\suspect-classic.exe", "game"),
        (r"C:\Users\x\AppData\Local\Suspect\native\tool.exe", "game"),
        (r"D:\Games\RDR\Anything.exe", "game"),
        (r"E:\else\game_scarlett_master.exe", "game"),
        (r"E:\else\Suspect-Launcher.exe", "launcher"),
        (r"C:\Program Files\PowerShell\7\pwsh.exe", "terminal"),
        (r"C:\Tools\mstsc.exe", "remote"),
        (r"C:\Program Files (x86)\Steam\steam.exe", "store"),
        (r"C:\Program Files\Java\bin\javaw.exe", "host"),
        (r"C:\Program Files (x86)\Microsoft\EdgeWebView\Application\1.2\msedgewebview2.exe", "unknown"),
    ] {
        assert_eq!(of(proc(9, 1, path)), why, "{path}");
    }
    let x = || proc(9, 1, r"C:\Program Files\X\x.exe");
    assert_eq!(of(Proc { born: 0, ..x() }), "unknown");
    assert_eq!(of(Proc { in_windows: true, ..x() }), "windows");
    assert_eq!(of(Proc { critical: true, ..x() }), "windows");
    assert_eq!(of(Proc { service: true, ..x() }), "service");
    assert_eq!(of(Proc { console: true, ..x() }), "terminal", "closing a console ends what runs in it");
    assert_eq!(of(Proc { above: true, ..x() }), "admin");
    assert_eq!(of(Proc { above: true, company: "NVIDIA Corporation".into(), ..x() }), "driver", "the reason that says most");
}

#[test]
fn one_protected_process_protects_its_program_and_so_does_having_opened_the_launcher() {
    let all = [
        proc(40, 1, r"C:\Apps\Shop\shop.exe"),
        proc(50, 40, r"E:\Suspect-Launcher.exe"),
        proc(51, 50, r"C:\Program Files (x86)\Microsoft\EdgeWebView\Application\1.2\msedgewebview2.exe"),
        proc(60, 1, r"C:\Apps\Two\two.exe"),
        Proc { service: true, ..proc(61, 60, r"C:\Apps\Two\part\agent.exe") },
        // Opened again by this launcher after the last game: another program, free to close.
        proc(70, 50, r"C:\Apps\Notes\notes.exe"),
    ];
    let apps = group(&all, &around());
    for (name, why) in [("shop", "launcher"), ("suspect-launcher", "launcher"), ("two", "service"), ("notes", "")] {
        assert_eq!(app(&apps, name).shield, why, "{name}");
    }
    assert_eq!(app(&apps, "suspect-launcher").count, 2);
}

/// A program kept in another's folder and opened by it is named by itself: ticking one never closes the other.
#[test]
fn one_that_another_opened_is_never_closed_in_its_name() {
    let open = |pid, parent, path| Proc { window: true, ..proc(pid, parent, path) };
    let all = [
        open(60, 1, r"D:\Suite\Suite.exe"),
        proc(61, 60, r"D:\Suite\bin\helper.exe"),
        open(62, 60, r"D:\Suite\Apps\Editor\editor.exe"),
        proc(63, 62, r"D:\Suite\Apps\Editor\worker.exe"),
        open(64, 60, r"D:\Suite\Suite.exe"),
        // The windows of a protected program are often another file of its own: protected as well.
        proc(70, 1, r"C:\Program Files (x86)\Steam\steam.exe"),
        open(71, 70, r"C:\Program Files (x86)\Steam\bin\cef\steamwebhelper.exe"),
    ];
    let apps = group(&all, &around());
    let pids = |name: &str| app(&apps, name).members.iter().map(|(pid, ..)| *pid).collect::<Vec<_>>();
    assert_eq!((pids("suite"), pids("editor")), (vec![60, 61, 64], vec![62, 63]));
    let set = Settings { apps: [(r"d:\suite\suite.exe".into(), "Suite".into())].into(), ..Settings::default() };
    assert_eq!(picked(&apps, &set, None).iter().map(|a| a.name.as_str()).collect::<Vec<_>>(), ["suite"], "only what was named");
    assert_eq!((app(&apps, "steam").shield, app(&apps, "steamwebhelper").shield, app(&apps, "editor").shield), ("store", "store", ""));
}

#[test]
fn what_is_short_by_the_size_of_the_card() {
    let no = |_: u64| false;
    let card = |total: u64, used| Vram { total_mb: total, used_mb: used, ..Vram::default() };
    // (card, taken by others): right under and right over what is let be.
    for (total, fine, short) in [(6144, 768, 769), (8192, 1024, 1025), (12288, 2048, 2049), (24576, 14336, 14337)] {
        assert!(short_of(None, Some(&card(total, Some(fine))), no).is_empty(), "{total} with {fine}");
        assert_eq!(short_of(None, Some(&card(total, Some(short))), no), ["vram"], "{total} with {short}");
    }
    // No number is not a full card, nor an empty one; and one without memory of its own is not looked at.
    assert!(short_of(None, Some(&card(8192, None)), no).is_empty() && short_of(None, None, no).is_empty());
    assert!(short_of(None, Some(&Vram { integrated: true, ..card(512, Some(500)) }), no).is_empty());
    let ram = |free_mb, commit_mb| Some(Ram { total_mb: 16384, free_mb, commit_mb });
    assert!(short_of(ram(6144, 18432), None, no).is_empty());
    assert_eq!(short_of(ram(6143, 18431), Some(&card(8192, Some(4000))), no), ["ram", "commit", "vram"]);
    // A page file that Windows makes larger by itself is no shortage: it is asked for what is missing, and no more.
    assert!(short_of(ram(12000, 14432), None, |mb| mb == 4000).is_empty());
}

#[test]
fn what_is_said_to_be_given_back_is_never_more_than_it_was_nor_less_than_nothing() {
    assert_eq!((gained(4000, 4700, 900), gained(4000, 9000, 900), gained(4000, 3500, 900)), (700, 900, 0));
}

#[test]
fn only_what_the_player_named_and_only_what_helps() {
    let of = |key: &str, ram_mb, vram_mb| App { key: key.into(), ram_mb, vram_mb, commit_mb: ram_mb, ..App::default() };
    let list = [of("both", 500, 400), of("ram", 500, 0), of("vram", 10, 400), App { commit_mb: 900, ..of("asleep", 2, 0) }, of("other", 9000, 4000), App { cannot: "away", ..of("away", 0, 0) }];
    let mut set = Settings::default();
    assert!(picked(&list, &set, None).is_empty(), "nothing is named for the player");
    set.apps = ["both", "ram", "vram", "asleep", "away"].map(|k| (k.to_string(), k.to_string())).into();
    let names = |short: Option<&[&str]>| picked(&list, &set, short).iter().map(|a| a.key.clone()).collect::<Vec<_>>();
    assert_eq!(names(None), ["both", "ram", "vram", "asleep"]);
    assert_eq!(names(Some(&["ram"])), ["both", "ram"]);
    assert_eq!(names(Some(&["commit"])), ["both", "ram", "asleep"], "what it has committed, in RAM or not");
    assert_eq!(names(Some(&["vram"])), ["both", "vram"]);
    assert!(names(Some(&[])).is_empty());
}

#[test]
fn it_is_off_until_turned_on_and_a_broken_file_is_off() {
    let s = Scratch::new("boost-set");
    assert_eq!(load(&s.0), Settings { mode: OFF.into(), before_play: true, reopen: false, apps: BTreeMap::new() });
    std::fs::create_dir_all(s.0.launcher()).unwrap();
    for text in ["{", r#"{"mode":"all","apps":{"a":"A"}}"#] {
        std::fs::write(file(&s.0), text).unwrap();
        assert_eq!(load(&s.0).mode, OFF, "{text}");
    }
    let set = Settings { mode: SMART.into(), before_play: false, reopen: true, apps: [("k".into(), "K".into())].into() };
    save(&s.0, &set).unwrap();
    assert_eq!(load(&s.0), set);
    assert!(save(&s.0, &Settings { mode: "all".into(), ..set }).is_err());
}

#[test]
fn off_the_game_starts_as_if_it_were_not_there() {
    let s = Scratch::new("boost-off");
    let said = std::cell::Cell::new(0);
    let done = super::around(&s.0, &Config::default(), &Pc::default(), || panic!("not asked"), &|_| said.set(1), &|_| said.set(1), || Ok(7));
    assert_eq!((done, said.get()), (Ok(7), 0));
}

#[test]
fn a_note_is_used_once_and_only_in_the_same_sitting() {
    let s = Scratch::new("boost-note");
    std::fs::create_dir_all(s.0.launcher()).unwrap();
    // (A file that is not there: nothing is opened by this test.)
    let again = || Again { path: r"C:\not\there.exe".into(), ..Again::default() };
    let write = |note: Note| note.write(&s.0).unwrap();
    write(Note::now([again()].into_iter()));
    let read = Note::read(&s.0).unwrap();
    assert!(read.of_this_sitting() && read.pid == std::process::id() && pc::alive(read.pid, read.born) && !pc::alive(read.pid, read.born + 1));
    assert_eq!(give_back(&s.0, Duration::ZERO), 0);
    assert!(Note::read(&s.0).is_none(), "gone with its first use");
    let old = Note { boot: read.boot - 100_000, ..Note::now([again()].into_iter()) };
    assert!(!old.of_this_sitting());
    // Nothing to open is no note.
    write(Note::now(std::iter::empty()));
    assert!(Note::read(&s.0).is_none());
}

/// The player cancelled: the window that is left is not asked, however the wait goes on.
#[test]
fn nothing_more_is_asked_once_the_player_cancelled() {
    let (me, app) = (std::process::id(), App::default());
    let held = pc::Held::hold(me, pc::own_birth(), &std::env::current_exe().unwrap().to_string_lossy()).unwrap();
    let mut asked = Asked { app: &app, held: vec![held], last: None, bare: None, state: "open" };
    let (one, two) = ([pc::Window::nowhere(me, 0x7ABC_0001)], [pc::Window::nowhere(me, 0x7ABC_0002)]);
    asked.step(&one, true);
    assert_eq!(asked.last, Some(one[0].id()));
    asked.step(&two, false);
    assert_eq!((asked.last, asked.state), (Some(one[0].id()), "open"), "looked at, and not asked");
    asked.step(&two, true);
    assert_eq!(asked.last, Some(two[0].id()));
}

/// A cancel while it is looked at whether the game can start is this start's, and nothing is closed for it.
#[test]
fn a_cancel_before_the_first_program_is_not_lost() {
    let _alone = engine::CANCEL_TESTS.lock().unwrap_or_else(|e| e.into_inner());
    let s = Scratch::new("boost-cancel");
    save(&s.0, &Settings { mode: CUSTOM.into(), apps: [("k".into(), "K".into())].into(), ..Settings::default() }).unwrap();
    let told = std::cell::Cell::new(false);
    let ready = || {
        engine::cancel();
        true
    };
    let end = super::around(&s.0, &Config::default(), &Pc::default(), ready, &|_| (), &|_| told.set(true), || Ok("the game"));
    assert_eq!((end, told.get()), (Err("cancelled".into()), false));
}

#[test]
fn what_an_earlier_launcher_owes_is_not_forgotten() {
    let s = Scratch::new("boost-owed");
    std::fs::create_dir_all(s.0.launcher()).unwrap();
    let of = |path: &str| Again { path: path.into(), ..Again::default() };
    let old = Note { pid: 4, born: 1, ..Note::now([of(r"C:\not\one.exe"), of(r"C:\not\two.exe")].into_iter()) };
    old.write(&s.0).unwrap();
    Note::now([of(r"c:\NOT\two.exe"), of(r"C:\not\three.exe")].into_iter()).write(&s.0).unwrap();
    let now = Note::read(&s.0).unwrap();
    assert_eq!((now.pid, now.apps.iter().map(|a| a.path.as_str()).collect::<Vec<_>>()), (std::process::id(), vec![r"c:\NOT\two.exe", r"C:\not\three.exe", r"C:\not\one.exe"]));
}

/// A start that ends at once leaves another launcher's note alone: that one's game may be open.
#[test]
fn a_note_is_only_used_by_the_launcher_that_wrote_it() {
    let s = Scratch::new("boost-other");
    save(&s.0, &Settings { mode: CUSTOM.into(), ..Settings::default() }).unwrap();
    let theirs = Note { born: 1, ..Note::now([Again { path: r"C:\not\there.exe".into(), ..Again::default() }].into_iter()) };
    theirs.write(&s.0).unwrap();
    let end: Result<(), String> = super::around(&s.0, &Config::default(), &Pc::default(), || false, &|_| (), &|_| (), || Err("running".into()));
    assert_eq!(end, Err("running".into()));
    assert_eq!(Note::read(&s.0).unwrap().born, 1);
}

#[test]
fn the_players_programs_stay_out_of_the_report() {
    use std::io::Read;
    let s = Scratch::new("boost-report");
    std::fs::create_dir_all(s.0.launcher()).unwrap();
    Config::default().save(&s.0).unwrap();
    save(&s.0, &Settings { mode: SMART.into(), apps: [(r"c:\secretprogram\a.exe".into(), "SecretProgram".into())].into(), ..Settings::default() }).unwrap();
    Note::now([Again { path: r"C:\SecretProgram\a.exe".into(), ..Again::default() }].into_iter()).write(&s.0).unwrap();
    let (path, _) = crate::make_report(&s.0, false).unwrap();
    let mut zip = zip::ZipArchive::new(std::fs::File::open(path).unwrap()).unwrap();
    assert!(!zip.is_empty());
    for i in 0..zip.len() {
        let mut part = zip.by_index(i).unwrap();
        let (name, mut text) = (part.name().to_string(), Vec::new());
        part.read_to_end(&mut text).unwrap();
        assert!(!name.contains("boost") && !String::from_utf8_lossy(&text).to_lowercase().contains("secretprogram"), "{name}");
    }
}

/// This PC as it is: only reads.
#[test]
fn a_look_at_this_pc_reads_and_protects() {
    let s = Scratch::new("boost-look");
    let pc = crate::gpu::read();
    let began = Instant::now();
    let first = look(&s.0, &Config::default(), &pc);
    let (cold, began) = (began.elapsed(), Instant::now());
    let _ = look(&s.0, &Config::default(), &pc);
    println!("first look {cold:?}, the next {:?}; card {:?}; ram {:?}; short {:?}", began.elapsed(), first.card, first.ram, first.short);
    for a in &first.list {
        println!("{:>6} {:>6} {:>3} {:<10} {:<8} {:<6} {}", a.ram_mb, a.vram_mb, a.count, a.shield, a.note, a.cannot, a.name);
    }
    assert!(first.list.iter().all(|a| !a.chosen));
    assert!(first.list.iter().filter(|a| a.key.contains(r"\windows\")).all(|a| !a.shield.is_empty()));
}

mod real;
