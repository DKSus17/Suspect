// SPDX-License-Identifier: GPL-3.0-or-later
//! All the data here is synthetic, in the shape of VIrage 1.1.2's `run.v1` documents; VIrage's own tool is stood in
//! for by [`Fake`]. `with_viragesown_tool` runs the real one over documents VIrage's writer made (see its note).

use super::*;
use crate::home::scratch::Scratch;
use serde_json::json;
use std::io::Write;

const HASH: &str = "8bb86e64be52d571f7046cf4dd6a2768a941fc51b1c5cd8e7c871d387b84d2e4";

struct Fake {
    /// The pass folder the tool refuses ("" refuses the one folder of a quick run).
    refuses: Option<&'static str>,
}
impl Judge for Fake {
    fn expected(&self, route: &str) -> Result<Expected, String> {
        Ok(if route == TRACK {
            let names = ["abismo", "vice", "coast", "gellhorn", "house", "fast-150", "fast-220"].map(str::to_string);
            Expected { track: HASH.into(), names: names.to_vec(), ..Expected::default() }
        } else {
            Expected { names: vec!["city_60s".into()], route_sha256: "c".repeat(64), ..Expected::default() }
        })
    }
    fn verify(&self, folder: &Path) -> Result<(), String> {
        match self.refuses {
            Some(f) if folder.ends_with(f) => Err("csv_sha256 csv hash differs".into()),
            _ => Ok(()),
        }
    }
}
const GOOD: Fake = Fake { refuses: None };

fn folder(n: u32, name: &str) -> String {
    format!("pass_{n:02}_{name}")
}

/// A run document of pass `n` of 7 (0: the quick route), as an engine at Series S gives it.
fn doc(n: u32, name: &str, started: &str) -> Value {
    json!({
        "schema": "virage.run", "schema_version": 1, "valid": true, "invalid_reason": null,
        "run": { "index": 1, "started_utc": started },
        "route": { "name": name, "sha256": "c".repeat(64) },
        "notes": if n == 0 { vec![] } else { vec![format!("pass {n}/7 of track virage-reference (track_sha256 {HASH}): x/day-night (part_sha256 0)")] },
        "avg_fps": 61.5, "low_1pct_avg_fps": 44.0, "p99_ms": 21.25, "stutter_frames": 3, "hitches_50ms": 1,
        "frame_generation": { "status": "ok", "fg_detected": false },
        "settings": { "seal": "CUSTOM / UNRANKED", "start": { "applied": { "render": [1280, 720], "output": [1920, 1080] } } },
        "port_settings": { "settings": { "render_width": "1280", "render_height": "720", "output_width": "1920", "output_height": "1080", "frame_generation": "false" } },
        "integrity": { "report_sha256": format!("{n:064}") },
    })
}

fn port() -> Value {
    json!({ "schema_version": 1, "port": "suspect-classic", "settings": { "render_width": 1280, "render_height": 720, "output_width": 1920, "output_height": 1080,
        "upscaler": "dlss", "frame_generation": false, "motion_blur": false, "ray_tracing": true }, "info": {} })
}

fn put(file: &Path, v: &Value) {
    std::fs::create_dir_all(file.parent().unwrap()).unwrap();
    std::fs::write(file, serde_json::to_string_pretty(v).unwrap()).unwrap();
}

/// What the game leaves in a session folder after a good run of the reference.
fn play(dir: &Path, names: &[String]) {
    std::fs::write(dir.join("virage-loaded.txt"), "launcher\n").unwrap();
    put(&dir.join("bench-state.json"), &json!({ "schema": 1, "module_sha256": MODULE_SHA256, "loaded": true, "error": null }));
    put(&dir.join("port.json"), &port());
    let series = dir.join("series");
    let now = iso(home::now());
    if names.len() == 1 {
        put(&series.join("run_01.json"), &doc(0, "city_60s", &now));
        std::fs::write(series.join("report.html"), "<p>synthetic</p>").unwrap();
        return;
    }
    for (i, name) in names.iter().enumerate() {
        let n = i as u32 + 1;
        let at = series.join(folder(n, name));
        put(&at.join("run_01.json"), &doc(n, name, &now));
        put(&at.join("series_summary.json"), &json!({ "pass": n }));
        std::fs::write(at.join("run_01.csv"), "frame\n").unwrap();
        std::fs::write(at.join("report.html"), "<p>synthetic</p>").unwrap();
    }
}

fn finished(code: u32) -> Result<Finished, String> {
    Ok(Finished { exit_code: Some(code), version: "v3.1.0".into(), exe_sha256: "e".repeat(64), log: PathBuf::from(r"C:\Users\someone\logs\a.log"), ..Finished::default() })
}

/// A session of `kind` whose game `game` leaves what it does and ends as it says.
fn session(home: &Home, kind: &str, judge: &dyn Judge, game: impl FnOnce(&Path, &[String]) -> Result<Finished, String>) -> (Result<(), String>, Session, PathBuf) {
    let request = request("classic", "series-s", kind).unwrap();
    let names = judge.expected(request.route).unwrap().names;
    let before: Vec<_> = list_ids(home);
    let end = recorded(home, &request, kind, "v3.0.0".into(), judge, |dir| game(dir, &names));
    let id = list_ids(home).into_iter().find(|i| !before.contains(i)).unwrap();
    let dir = sessions(home).join(id);
    (end, load(&dir).unwrap(), dir)
}
fn list_ids(home: &Home) -> Vec<String> {
    std::fs::read_dir(sessions(home)).into_iter().flatten().flatten().map(|e| e.file_name().into_string().unwrap()).collect()
}
fn good(dir: &Path, names: &[String]) -> Result<Finished, String> {
    play(dir, names);
    finished(0)
}
fn edit(file: &Path, change: impl FnOnce(&mut Value)) {
    let mut v = json(file).unwrap();
    change(&mut v);
    put(file, &v);
}

#[test]
fn a_bad_zip_or_module_and_a_path_out_of_the_folder_are_refused() {
    let s = Scratch::new("virage-zip");
    let make = |file: &str, entries: &[(&str, &[u8])]| {
        let at = s.0.root.join(file);
        let mut z = zip::ZipWriter::new(std::fs::File::create(&at).unwrap());
        for (name, bytes) in entries {
            z.start_file(*name, zip::write::SimpleFileOptions::default()).unwrap();
            z.write_all(bytes).unwrap();
        }
        z.finish().unwrap();
        let hash = update::sha256_file(&at).unwrap();
        (at, hash)
    };
    let module = format!("{NAME}/mods/VIrage.asi");
    let app = format!("{NAME}/VIrage-App.exe");
    let (zip, hash) = make("good.zip", &[(&module, b"module"), (&app, b"app")]);
    let asi = hex::encode(<sha2::Sha256 as sha2::Digest>::digest(b"module"));
    let into = s.0.root.join("into");
    assert_eq!(unpack(&zip, &"0".repeat(64), &asi, &into).err().unwrap(), "virage:hash", "the ZIP is not the one");
    assert!(!into.exists(), "nothing of a ZIP with another hash is unpacked");
    assert_eq!(unpack(&zip, &hash, &"0".repeat(64), &into).err().unwrap(), "virage:hash", "the module is not the one");
    let package = unpack(&zip, &hash, &asi, &into).unwrap();
    // A module changed on disk comes back from the ZIP before the next run.
    std::fs::write(&package.module, "other").unwrap();
    assert_eq!(std::fs::read(unpack(&zip, &hash, &asi, &into).unwrap().module).unwrap(), b"module");
    for (i, bad) in [format!("{NAME}/../../out.txt"), "../out.txt".into(), format!("{NAME}/a/../../x"), "elsewhere/x".into(), format!("{NAME}/x.txt:stream"), r"C:\out.txt".into()].iter().enumerate() {
        let (zip, hash) = make(&format!("bad{i}.zip"), &[(&module, b"module"), (&app, b"app"), (bad, b"out")]);
        assert_eq!(unpack(&zip, &hash, &asi, &s.0.root.join(format!("bad{i}"))).err().unwrap(), "virage:download:unsafe_zip", "{bad}");
    }
    assert!(!s.0.root.join("out.txt").exists() && !s.0.root.parent().unwrap().join("out.txt").exists());
    let (zip, hash) = make("empty.zip", &[(&app, b"app")]);
    assert_eq!(unpack(&zip, &hash, &asi, &s.0.root.join("empty")).err().unwrap(), "virage:module_missing");
}

/// After a new VIrage the package of the one before goes, and a session that one flew is not held against the new one.
#[test]
fn an_earlier_version_leaves_no_package_and_its_cut_session_is_not_judged() {
    let s = Scratch::new("virage-earlier");
    let packages = root(&s.0).join("package");
    for file in [packages.join("v1.0.0").join("virage-v1.0.0").join("mods").join("VIrage.asi"), package_dir(&s.0).join("package.zip"), sessions(&s.0).join("a").join("session.json")] {
        std::fs::create_dir_all(file.parent().unwrap()).unwrap();
        std::fs::write(file, "x").unwrap();
    }
    drop_earlier(&s.0);
    assert!(!packages.join("v1.0.0").exists() && package_dir(&s.0).join("package.zip").is_file() && sessions(&s.0).join("a").join("session.json").is_file());
    let (_, _, dir) = session(&s.0, "quick", &GOOD, good);
    assert!(!of_another_version(&dir));
    edit(&dir.join("bench-state.json"), |v| v["module_sha256"] = json!("e".repeat(64)));
    assert!(of_another_version(&dir));
    std::fs::remove_file(dir.join("bench-state.json")).unwrap();
    assert!(!of_another_version(&dir), "cut before it was loaded");
}

#[test]
fn the_kinds_of_run_and_their_folders() {
    let of = |console, kind| {
        let r = request("native", console, kind).unwrap();
        (r.route, r.preset, r.runs, r.warmup)
    };
    assert_eq!(of("series-s", "quick"), ("routes/city_60s.flight", "custom", 1, "1"));
    assert_eq!(of("series-s", "reference"), (TRACK, "1080p-standard", 1, "1"));
    assert_eq!(of("series-x", "reference"), (TRACK, "custom", 1, "1"));
    assert_eq!(of("series-s", "portwatch"), (TRACK, "portwatch-series-s", 1, "1"));
    assert_eq!(of("series-x", "portwatch"), (TRACK, "portwatch-series-x", 1, "1"));
    assert!(request("other", "series-s", "quick").is_err() && request("classic", "ps5", "quick").is_err() && request("classic", "series-s", "x").is_err());
    let s = Scratch::new("virage-claim");
    assert_eq!(claim(&s.0.root, "a").unwrap().0, "a");
    assert_eq!(claim(&s.0.root, "a").unwrap().0, "a-2");
    assert_eq!(iso(0), "1970-01-01T00:00:00Z");
    assert!(session_dir(&s.0, "..").is_err() && session_dir(&s.0, r"a\b").is_err());
}

#[test]
fn seven_good_passes_are_completed_and_validated() {
    let s = Scratch::new("virage-seven");
    let (end, session, _) = session(&s.0, "reference", &GOOD, good);
    end.unwrap();
    let c = session.check.clone().unwrap();
    assert_eq!((c.completed, c.validated, c.reasons.as_slice(), c.fg.as_str()), (true, true, &[][..], "off"));
    assert_eq!((session.passes, c.passes.len(), session.version.as_str(), session.log.as_str()), (7, 7, "v3.1.0", "a.log"));
    let p = &c.passes[6];
    assert_eq!((p.number, p.dir.as_str(), p.verified, p.avg_fps, p.low1_fps, p.p99_ms, p.stutters, p.report), (7, "pass_07_fast-220", true, Some(61.5), Some(44.0), Some(21.25), Some(3), true));
    assert!(session.id.ends_with("-classic-series-s-reference"), "{}", session.id);
    let v = list(&s.0);
    assert_eq!((v.len(), v[0].state, v[0].port["upscaler"].as_str(), v[0].pass), (1, "ended", "dlss", 7));
    assert!(report(&s.0, &session.id, 7).unwrap().is_file() && report(&s.0, &session.id, 8).is_err());
}

#[test]
fn a_session_file_changed_by_hand_leads_nowhere_else() {
    let s = Scratch::new("virage-tampered");
    let (end, session, dir) = session(&s.0, "reference", &GOOD, good);
    end.unwrap();
    // A report that is not the session's.
    std::fs::write(s.0.root.join("report.html"), "<p>elsewhere</p>").unwrap();
    for away in [s.0.root.display().to_string(), r"..\..\..\..".into(), "../../../..".into(), "..".into(), r"\".into(), "C:".into(), r"pass_01_abismo\".into()] {
        edit(&dir.join("session.json"), |v| v["check"]["passes"][0]["dir"] = json!(away));
        assert!(report(&s.0, &session.id, 1).is_err(), "{away}");
    }
    edit(&dir.join("session.json"), |v| v["id"] = json!(r"..\..\..\.."));
    let listed = list(&s.0)[0].session.id.clone();
    assert_eq!(listed, session.id);
    let done = export(&s.0, &listed).unwrap();
    assert!(Path::new(&done.folder).ends_with(&session.id) && done.files.iter().all(|f| f.starts_with("pass_")), "{done:?}");
}

#[test]
fn the_players_cache_is_not_copied_beside_a_start_in_another_window() {
    let s = Scratch::new("virage-lock");
    // (A start, of any window, shares the mods' lock until its game is closed.)
    let _start = crate::mods::hold(&s.0, false).unwrap();
    assert_eq!(first_cache(&s.0, native::CLASSIC, &|_, _| {}), Err("busy".into()));
}

#[test]
fn a_quick_run_has_one_pass_in_the_series_itself() {
    let s = Scratch::new("virage-quick");
    let (end, session, _) = session(&s.0, "quick", &GOOD, good);
    end.unwrap();
    let c = session.check.unwrap();
    assert_eq!((c.completed, c.validated, c.passes.len(), c.passes[0].dir.as_str()), (true, true, 1, ""));
}

/// One thing wrong in a good run of the seven: the reason it is told, and that nothing else is validated.
fn spoiled(name: &str, judge: Fake, spoil: impl FnOnce(&Path), completed: bool, reason: &str) -> Check {
    let s = Scratch::new(name);
    let (_, session, _) = session(&s.0, "reference", &judge, |dir, names| {
        play(dir, names);
        spoil(&dir.join("series"));
        finished(0)
    });
    let c = session.check.unwrap();
    assert!(!c.validated && c.completed == completed && c.reasons.iter().any(|r| r.starts_with(reason)), "{name}: {c:?}");
    c
}

#[test]
fn a_missing_pass_or_another_order_is_not_the_reference() {
    spoiled("virage-missing", GOOD, |series| std::fs::remove_dir_all(series.join("pass_04_gellhorn")).unwrap(), false, "missing:4");
    spoiled("virage-swapped", GOOD, |series| {
        let (a, b) = (series.join("pass_01_abismo/run_01.json"), series.join("pass_02_vice/run_01.json"));
        let (x, y) = (std::fs::read(&a).unwrap(), std::fs::read(&b).unwrap());
        std::fs::write(&a, y).unwrap();
        std::fs::write(&b, x).unwrap();
    }, true, "order:1");
    // Flown in another order: the folders and names are right, the clock is not.
    spoiled("virage-late", GOOD, |series| edit(&series.join("pass_01_abismo/run_01.json"), |d| d["run"]["started_utc"] = json!("2099-01-01T00:00:00Z")), true, "order:2");
}

#[test]
fn another_track_or_route_is_told() {
    let c = spoiled("virage-track", GOOD, |series| edit(&series.join("pass_03_coast/run_01.json"), |d| {
        let note = d["notes"][0].as_str().unwrap().replace(HASH, &"0".repeat(64));
        d["notes"][0] = json!(note);
    }), true, "track:3");
    assert!(c.passes[2].verified, "the document itself is whole");
    let s = Scratch::new("virage-route");
    let (_, session, _) = session(&s.0, "quick", &GOOD, |dir, names| {
        play(dir, names);
        edit(&dir.join("series/run_01.json"), |d| d["route"]["sha256"] = json!("d".repeat(64)));
        finished(0)
    });
    assert!(session.check.unwrap().reasons.contains(&"route:1".to_string()));
}

#[test]
fn the_same_document_in_several_folders_counts_once() {
    spoiled("virage-copied", GOOD, |series| {
        let one = std::fs::read(series.join("pass_01_abismo/run_01.json")).unwrap();
        for name in ["pass_02_vice", "pass_03_coast"] {
            std::fs::write(series.join(name).join("run_01.json"), &one).unwrap();
        }
    }, true, "duplicate:2");
    spoiled("virage-more", GOOD, |series| {
        std::fs::copy(series.join("pass_01_abismo/run_01.json"), series.join("pass_01_abismo/run_02.json")).unwrap();
    }, true, "extra:1");
}

#[test]
fn a_result_of_before_the_session_is_not_its_own() {
    let c = spoiled("virage-old", GOOD, |series| edit(&series.join("pass_05_house/run_01.json"), |d| d["run"]["started_utc"] = json!("2026-01-01T00:00:00Z")), false, "old:5");
    assert_eq!((c.passes[4].verified, c.passes[4].avg_fps), (false, None));
}

#[test]
fn what_virage_refuses_shows_no_figures_and_other_settings_are_told() {
    let c = spoiled("virage-refused", Fake { refuses: Some("pass_02_vice") }, |_| {}, true, "verify:2:csv_sha256");
    assert_eq!((c.passes[1].verified, c.passes[1].avg_fps, c.passes[0].avg_fps), (false, None, Some(61.5)));
    spoiled("virage-invalid", GOOD, |series| edit(&series.join("pass_07_fast-220/run_01.json"), |d| {
        d["valid"] = json!(false);
        d["invalid_reason"] = json!("streaming_pause_too_long");
    }), true, "invalid:7:streaming_pause_too_long");
    spoiled("virage-size", GOOD, |series| edit(&series.join("pass_01_abismo/run_01.json"), |d| d["settings"]["start"]["applied"]["render"] = json!([960, 540])), true, "render:1:960x540");
    spoiled("virage-port", GOOD, |series| edit(&series.join("../port.json"), |d| d["settings"]["output_width"] = json!(3840)), true, "output:0:3840x1080");
    let c = spoiled("virage-fg", GOOD, |series| edit(&series.join("pass_01_abismo/run_01.json"), |d| d["frame_generation"]["fg_detected"] = json!(true)), true, "fg_on:1");
    assert_eq!(c.fg, "on");
    spoiled("virage-blur", GOOD, |series| edit(&series.join("../port.json"), |d| d["settings"]["motion_blur"] = json!(true)), true, "blur_on:0");
    // Without a size seen anywhere the profile is not proved.
    spoiled("virage-unseen", GOOD, |series| {
        edit(&series.join("../port.json"), |d| d["settings"] = json!({}));
        for e in std::fs::read_dir(series).unwrap().flatten() {
            edit(&e.path().join("run_01.json"), |d| {
                d["port_settings"] = Value::Null;
                d["settings"] = Value::Null;
            });
        }
    }, true, "render_unverified:0");
}

#[test]
fn frame_generation_that_was_not_checked_is_said_so() {
    let s = Scratch::new("virage-fg-unchecked");
    let (_, session, _) = session(&s.0, "quick", &GOOD, |dir, names| {
        play(dir, names);
        edit(&dir.join("series/run_01.json"), |d| d["frame_generation"] = json!({ "status": "unavailable: no ETW rights", "fg_detected": null }));
        finished(0)
    });
    let c = session.check.unwrap();
    assert_eq!((c.validated, c.fg.as_str()), (true, "unverified"));
}

#[test]
fn how_the_game_ended_is_told_by_its_code_and_its_files() {
    let s = Scratch::new("virage-ends");
    let ends = |game: &dyn Fn(&Path, &[String]) -> Result<Finished, String>| {
        let (end, session, _) = session(&s.0, "quick", &GOOD, |d, n| game(d, n));
        let c = session.check.clone().unwrap();
        assert_eq!(end.clone().err().unwrap_or_default(), session.error);
        (session.error, c.completed)
    };
    let with = |code| move |d: &Path, n: &[String]| {
        play(d, n);
        finished(code)
    };
    assert_eq!(ends(&with(0)), (String::new(), true));
    assert_eq!(ends(&with(21)), ("virage:run_invalid".into(), false));
    assert_eq!(ends(&with(22)), ("virage:setup_failed".into(), false));
    assert_eq!(ends(&with(3)), ("virage:crash:3".into(), false));
    assert_eq!(ends(&with(0xC000_0005)), ("virage:crash:0xC0000005".into(), false));
    assert_eq!(ends(&|_, _| Ok(Finished { cancelled: true, ..Finished::default() })), ("cancelled".into(), false));
    assert_eq!(ends(&|_, _| Err("cancelled".into())), ("cancelled".into(), false));
    assert_eq!(ends(&|_, _| Err("virage:other_module".into())), ("virage:other_module".into(), false));
    assert_eq!(ends(&|_, _| finished(0)), ("virage:not_loaded".into(), false));
    assert_eq!(ends(&|d, n| {
        play(d, n);
        put(&d.join("bench-state.json"), &json!({ "loaded": false, "error": "a mod folder is on" }));
        finished(1)
    }), ("virage:refused:a mod folder is on".into(), false));
}

#[test]
fn the_export_is_virage_s_documents_alone_byte_for_byte() {
    let s = Scratch::new("virage-export");
    let (_, session, dir) = session(&s.0, "portwatch", &GOOD, good);
    let done = export(&s.0, &session.id).unwrap();
    assert_eq!((done.files.len(), done.incomplete), (14, false));
    assert!(done.files.contains(&"pass_01_abismo/run_01.json".to_string()) && done.files.iter().filter(|f| f.ends_with("/run_01.json")).count() == 7);
    for f in &done.files {
        assert!(!["session.json", "port.json", "bench-state.json"].iter().any(|ours| f.ends_with(ours)), "{f}");
        assert_eq!(std::fs::read(Path::new(&done.folder).join(f)).unwrap(), std::fs::read(dir.join("series").join(f)).unwrap());
    }
    let mut all = Vec::new();
    documents(Path::new(&done.folder), "", &mut all).unwrap();
    assert_eq!(all.len(), 14, "nothing else is there");
    // Again: another folder, the first one untouched.
    std::fs::write(Path::new(&done.folder).join("mine.txt"), "x").unwrap();
    let again = export(&s.0, &session.id).unwrap();
    assert!(again.folder != done.folder && !Path::new(&again.folder).join("mine.txt").exists());
    // Of the pictures, the one VIrage marks to send; a name that leads elsewhere, or no such file, is none.
    let at = dir.join("series").join("pass_01_abismo");
    std::fs::write(at.join("run_01_snap_02.png"), "png").unwrap();
    for (file, more) in [("run_01_snap_02.png", 1), ("../pass_01_abismo/run_01_snap_02.png", 0), ("none.png", 0)] {
        edit(&at.join("run_01.json"), |d| d["snapshots"] = json!({ "items": [{ "file": "run_01_snap_01.png", "send_first": false }, { "file": file, "send_first": true }] }));
        let done = export(&s.0, &session.id).unwrap();
        assert_eq!((done.files.len(), done.files.contains(&"pass_01_abismo/run_01_snap_02.png".to_string())), (14 + more, more == 1), "{file}");
    }
}

/// The reference flies each pass twice: what the warm-up writes is no measured pass, and goes to PortWatch with it.
#[test]
fn the_warm_up_flight_is_not_a_pass_and_is_exported() {
    let s = Scratch::new("virage-prewarm");
    let seal = format!("CUSTOM (NON-COMPLIANT: {})", "frame generation not verified; ".repeat(10));
    let (end, session, _) = session(&s.0, "reference", &GOOD, |dir, names| {
        play(dir, names);
        for (i, name) in names.iter().enumerate() {
            let at = dir.join("series").join(folder(i as u32 + 1, name));
            edit(&at.join("run_01.json"), |d| d["settings"]["seal"] = json!(seal));
            put(&at.join("prewarm.json"), &json!({ "avg_fps": 1.0, "settings": { "seal": "NOT RATED (prewarm run)" } }));
            std::fs::write(at.join("prewarm.csv"), "frame\n").unwrap();
        }
        finished(0)
    });
    end.unwrap();
    let c = session.check.clone().unwrap();
    assert_eq!((c.completed, c.validated, c.passes.len()), (true, true, 7), "{c:?}");
    assert!(c.passes.iter().all(|p| p.avg_fps == Some(61.5) && p.seal == seal), "the measured flight's, the seal whole");
    assert_eq!(list(&s.0)[0].pass, 7);
    let done = export(&s.0, &session.id).unwrap();
    assert_eq!(done.files.len(), 21);
    assert!(done.files.contains(&"pass_07_fast-220/prewarm.json".to_string()));
}

#[test]
fn a_cut_session_keeps_its_data_and_can_be_exported_with_a_warning() {
    let s = Scratch::new("virage-cut");
    let (_, mut session, dir) = session(&s.0, "reference", &GOOD, good);
    // As the launcher leaves it when it is closed with three passes flown.
    session.ended = false;
    session.exit_code = None;
    session.check = None;
    save(&dir, &session).unwrap();
    for n in ["pass_04_gellhorn", "pass_05_house", "pass_06_fast-150", "pass_07_fast-220"] {
        std::fs::remove_dir_all(dir.join("series").join(n)).unwrap();
    }
    let c = check(&dir, &session, &GOOD);
    assert_eq!((c.completed, c.validated, c.passes.iter().filter(|p| p.verified).count()), (false, false, 3));
    assert!(c.reasons.contains(&"cut:0".to_string()) && c.reasons.contains(&"missing:4".to_string()));
    let v = list(&s.0);
    assert_eq!((v[0].state, v[0].pass), ("cut", 3));
    let done = export(&s.0, &session.id).unwrap();
    assert_eq!((done.files.len(), done.incomplete), (6, true));
    // A session with no document has nothing to export.
    let (_, empty, _) = super::tests::session(&s.0, "quick", &GOOD, |_, _| Err("cancelled".into()));
    assert_eq!(export(&s.0, &empty.id).unwrap_err(), "virage:no_results");
}

#[test]
fn an_engine_from_before_the_module_is_told_before_anything_is_fetched_or_copied() {
    // (`run` forgets a cancel that was asked before it)
    let _one = engine::CANCEL_TESTS.lock().unwrap_or_else(|e| e.into_inner());
    let installed = |engine: &str, version: &str| {
        let s = Scratch::new("virage-old-engine");
        if engine == native::NATIVE {
            let program = s.0.root.join("program.exe");
            std::fs::create_dir_all(&s.0.root).unwrap();
            std::fs::write(&program, "MZ").unwrap();
            native::install(&s.0, &program, version).unwrap();
        } else {
            let dir = s.0.versions().join(format!("v{version}"));
            std::fs::create_dir_all(&dir).unwrap();
            std::fs::write(dir.join(home::ENGINE_EXE), "MZ").unwrap();
            let note = engine::Installed { tag: format!("v{version}"), version: version.into(), installed: 1, ..Default::default() };
            engine::note_installed(&dir, &note).unwrap();
        }
        s
    };
    for engine in [native::CLASSIC, native::NATIVE] {
        for (version, old) in [("3.0.0", true), ("3.0.1", true), ("3.1.0-beta", false), ("3.1.0", false)] {
            let s = installed(engine, version);
            assert_eq!(version_of(&s.0, &Config::default(), engine).as_deref(), Some(version), "{engine}");
            assert_eq!(before_virage(version), old, "{engine} {version}");
            // (a new enough one would go on to fetch VIrage: only the old ones are run)
            if old {
                let end = run(&s.0, &Config::default(), &crate::gpu::Pc::default(), engine, "series-s", "quick", &|_| {});
                assert_eq!(end.unwrap_err(), "virage:old_engine", "{engine} {version}");
                assert!(!root(&s.0).exists(), "nothing was fetched, copied or noted");
            }
        }
    }
    // Native of before it had a number of ours, and what cannot be read.
    assert!(before_virage("v2026.12.25.01") && before_virage("v2.4.0") && !before_virage("v3.2.0") && !before_virage("") && !before_virage("local"));
}

/// Every file below `dir` with its hash, links not followed.
fn hashes(dir: &Path) -> Vec<(PathBuf, String)> {
    let mut files = Vec::new();
    cache_files(dir, Path::new(""), &mut files).unwrap();
    files.sort();
    files.into_iter().map(|(name, _)| (name.clone(), update::sha256_file(&dir.join(name)).unwrap())).collect()
}

#[test]
fn the_players_cache_is_copied_once_and_only_read() {
    let _one = engine::CANCEL_TESTS.lock().unwrap_or_else(|e| e.into_inner());
    let _ = engine::cancelled();
    let s = Scratch::new("virage-seed");
    let (from, to) = (s.0.root.join("suspect-cache-2"), storage::virage_cache(&s.0.root, native::CLASSIC));
    let part = to.with_extension("part");
    let put = |path: PathBuf, bytes: &[u8]| {
        std::fs::create_dir_all(path.parent().unwrap()).unwrap();
        std::fs::write(path, bytes).unwrap();
    };
    let quiet = |_: u64, _: u64| {};
    // No cache of the player's: cold.
    seed(&from, &to, Some(100), &quiet).unwrap();
    assert!(!to.exists() && !part.exists());
    // Two blocks and a half in all, a lock, and a junction to elsewhere.
    put(from.join("shaders").join("a.pack"), &vec![7; (8 << 20) + 5]);
    put(from.join("suspect-prepared.json"), b"{}");
    put(from.join("pipelines").join("writer.lock"), b"");
    let elsewhere = s.0.root.join("elsewhere");
    put(elsewhere.join("not-ours"), b"x");
    let linked = from.join("link");
    assert!(std::process::Command::new("cmd").args(["/c", "mklink", "/J"]).arg(&linked).arg(&elsewhere).output().unwrap().status.success());
    let before = hashes(&from);
    // Not 10 GB to spare after it: cold.
    seed(&from, &to, Some(10), &quiet).unwrap();
    assert!(!to.exists() && !part.exists());
    // Cancel between two blocks: nothing is left half done.
    let cut = seed(&from, &to, Some(11), &|_, _| engine::cancel());
    assert_eq!(cut.unwrap_err(), "cancelled");
    assert!(!to.exists() && !part.exists());
    // The copy of a cut run goes, the folders without a file the engine left give way, and the copy is whole.
    put(part.join("junk"), b"half");
    std::fs::create_dir_all(to.join("shaders")).unwrap();
    let last = std::cell::Cell::new((0, 0));
    seed(&from, &to, Some(11), &|done, total| last.set((done, total))).unwrap();
    assert_eq!((hashes(&to), hashes(&from)), (before.clone(), before.clone()));
    assert!(!part.exists() && !to.join("link").exists() && !to.join("pipelines").join("writer.lock").exists() && !to.join("junk").exists());
    assert_eq!(last.get(), ((8 << 20) + 7, (8 << 20) + 7));
    // A second run has its own cache and copies nothing, whatever the player's holds by then.
    put(from.join("shaders").join("b.pack"), b"new");
    seed(&from, &to, Some(100), &quiet).unwrap();
    assert_eq!(hashes(&to), before);
    // A cache that is a link is not read.
    std::fs::remove_dir(&linked).unwrap();
    let other = storage::virage_cache(&s.0.root, native::NATIVE);
    let link = s.0.root.join("linked cache");
    assert!(std::process::Command::new("cmd").args(["/c", "mklink", "/J"]).arg(&link).arg(&from).output().unwrap().status.success());
    seed(&link, &other, Some(100), &quiet).unwrap();
    assert!(!other.exists());
    std::fs::remove_dir(&link).unwrap();
}

/// VIrage's own `VIrage-App.exe` over synthetic series written by VIrage's own writer (the generator of the test
/// material, outside this repository). `SUSPECT_VIRAGE_PACKAGE`: the unpacked package's parent folder;
/// `SUSPECT_VIRAGE_SYNTH`: a folder of session folders, the good reference run in `reference`, a quick one in `quick`.
#[test]
#[ignore]
fn with_viragesown_tool() {
    let package = package_at(Path::new(&std::env::var("SUSPECT_VIRAGE_PACKAGE").unwrap()));
    let synth = PathBuf::from(std::env::var("SUSPECT_VIRAGE_SYNTH").unwrap());
    assert_eq!(update::sha256_file(&package.module).unwrap(), MODULE_SHA256);
    let reference = package.expected(TRACK).unwrap();
    assert_eq!((reference.track.as_str(), reference.names.len()), (HASH, 7));
    for (name, route) in [("reference", TRACK), ("quick", QUICK)] {
        let dir = synth.join(name);
        let s = Session { console: "series-s".into(), route: route.into(), ended: true, exit_code: Some(0), ..Session::default() };
        let c = check(&dir, &s, &package);
        println!("{name}: {c:?}");
        assert!(c.completed && c.validated && c.fg == "off", "{name}: {:?}", c.reasons);
    }
    // One digit of one frame time changed: VIrage refuses that pass and no other.
    let csv = synth.join("reference").join("series").join(format!("pass_03_{}", reference.names[2])).join("run_01.csv");
    let text = std::fs::read(&csv).unwrap();
    std::fs::write(&csv, [text.as_slice(), b"\n"].concat()).unwrap();
    let s = Session { console: "series-s".into(), route: TRACK.into(), ended: true, exit_code: Some(0), ..Session::default() };
    let c = check(&synth.join("reference"), &s, &package);
    std::fs::write(&csv, text).unwrap();
    println!("tampered: {:?}", c.reasons);
    assert!(!c.validated && c.reasons.len() == 1 && c.reasons[0].starts_with("verify:3:"), "{:?}", c.reasons);
}
