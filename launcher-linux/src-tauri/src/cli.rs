// SPDX-License-Identifier: GPL-3.0-or-later
//! The launcher without its window, for scripts (`bench/`) and support. Each command prints JSON
//! (or goes to `--out <file>`) and ends with 0 when it worked.
//!
//! - `--gpu`: this PC's facts and the memory class.
//! - `--doctor` (Linux): what a start through Proton lacks here and the command that gets it (`doctor.rs`).
//! - `--play [--safe] [--set SUSPECT_X=1]... [--label text] [--real-frames]`: one run; waits for it.
//!   Without a console (a desktop shortcut, Steam's launch options) see [`quick`].
//! - `--prepare`: the preparation alone.
//! - `--bench <id>`: the next run of a plan; `--bench-new <plan.json> [--rounds n]`: makes one.
//! - `--analyze <log> [--frames <file>]`: a log's numbers.
//! - `--add-engine <zip or folder>`: adds a local build.
//! - `--add-nvidia <zip or folder>`: NVIDIA's pinned files (and the DLSS 5 model) into every installed version.
//! - `--get-engine`: downloads and installs the engine this launcher came out with (Classic, NVIDIA cards only).
//! - `--get-native`: the same with Suspect Native, for NVIDIA, Radeon and Intel cards.
//! - `--report [--dump]`: the report ZIP.

use crate::engine::{self, Extra, Progress};
use crate::home::Home;
use crate::sessions::Session;
use crate::Going;
use serde_json::{json, Value};
use std::path::{Path, PathBuf};
use std::sync::mpsc::Receiver;
use std::thread::JoinHandle;

#[derive(Debug, Default, PartialEq)]
struct Asked {
    command: String,
    value: String,
    safe: bool,
    dump: bool,
    real_frames: bool,
    label: String,
    rounds: usize,
    frames: Option<PathBuf>,
    out: Option<PathBuf>,
    set: Vec<(String, String)>,
}

/// `None`: no command, the window opens.
fn parse(args: &[String]) -> Option<Result<Asked, String>> {
    let first = args.first()?;
    let takes = ["--bench", "--bench-new", "--analyze", "--add-engine", "--add-nvidia"].contains(&first.as_str());
    if !takes && !["--gpu", "--doctor", "--play", "--prepare", "--report", "--get-engine", "--get-native", "--version"].contains(&first.as_str()) {
        return None;
    }
    let mut a = Asked { command: first[2..].into(), rounds: 1, ..Asked::default() };
    let mut rest = args[1..].iter();
    let mut read = || -> Result<(), String> {
        if takes {
            a.value = rest.next().ok_or_else(|| format!("{first} needs a value"))?.clone();
        }
        while let Some(word) = rest.next() {
            let mut value = || rest.next().cloned().ok_or_else(|| format!("{word} needs a value"));
            match word.as_str() {
                "--safe" => a.safe = true,
                "--dump" => a.dump = true,
                "--real-frames" => a.real_frames = true,
                "--label" => a.label = value()?,
                "--rounds" => a.rounds = value()?.parse().map_err(|_| "--rounds needs a number")?,
                "--frames" => a.frames = Some(value()?.into()),
                "--out" => a.out = Some(value()?.into()),
                "--set" => {
                    let v = value()?;
                    let (k, v) = v.split_once('=').filter(|(k, _)| k.starts_with("SUSPECT_")).ok_or("--set needs SUSPECT_NAME=value")?;
                    a.set.push((k.into(), v.into()));
                }
                other => return Err(format!("unknown: {other}")),
            }
        }
        Ok(())
    };
    Some(match read() {
        Ok(()) => Ok(a),
        Err(e) => Err(e),
    })
}

fn act(a: &Asked) -> Result<Value, String> {
    let home = Home::find()?;
    let cfg = crate::agree::settled(&home);
    let say = |p: Progress| eprintln!("{} {} {}/{} {}", p.state, p.stage, p.done, p.total, p.message);
    let value = |v| serde_json::to_value(v).map_err(|e: serde_json::Error| e.to_string());
    match a.command.as_str() {
        "version" => Ok(json!({ "launcher": crate::VERSION })),
        "gpu" => {
            let pc = crate::pc(true);
            let c = pc.card.clone().unwrap_or_default();
            Ok(json!({ "tier": crate::vram::tier(c.vram_mb), "effective_tier": crate::vram::effective_tier(c.vram_mb, c.budget_mb), "pc": pc }))
        }
        #[cfg(target_os = "linux")]
        "doctor" => Ok(crate::linux::doctor_report(&home, &cfg, &crate::pc(true))),
        "play" => {
            let extra = Extra { safe: a.safe, real_frames: a.real_frames, label: a.label.clone(), set: a.set.iter().cloned().collect(), ..Extra::default() };
            value(crate::run_once(&home, &cfg, &extra, &say)?)
        }
        "prepare" => {
            let extra = Extra { set: a.set.iter().cloned().collect(), ..Extra::default() };
            let start = crate::planned(&home, &cfg, &crate::pc(true), &extra, &say)?;
            engine::prepare(&home, &start, &say)?;
            Ok(json!({ "prepared": true }))
        }
        "bench" => value(crate::run_bench(&home, &cfg, a.value.parse().map_err(|_| "a plan's number")?, &say)?),
        "bench-new" => {
            let text = std::fs::read_to_string(&a.value).map_err(|e| e.to_string())?;
            let mut plan = crate::bench::make(serde_json::from_str(text.trim_start_matches('\u{feff}')).map_err(|e| e.to_string())?, a.rounds)?;
            crate::bench::pin(&home, &cfg, &mut plan)?;
            crate::bench::save(&home, &plan)?;
            serde_json::to_value(plan).map_err(|e| e.to_string())
        }
        "analyze" => {
            let summary = crate::logscan::scan_file(Path::new(&a.value)).map_err(|e| e.to_string())?;
            // (Both engines' logs have the same names here: the note of the start says whose it is.)
            let note = std::fs::read(engine::with_end(Path::new(&a.value), ".launch.json")).ok().and_then(|b| serde_json::from_slice::<Value>(&b).ok());
            let native = note.is_some_and(|n| n["Engine"] == crate::native::NATIVE);
            let advice = crate::vram::advice(summary.vram_peak_mb, summary.vram_budget_mb, summary.shared_peak_mb, summary.device_lost, summary.streamline_errors, true, native);
            Ok(json!({ "memory": crate::vram::state(summary.vram_peak_mb, summary.vram_budget_mb), "advice": advice, "summary": summary, "stats": a.frames.as_ref().and_then(|f| crate::frametimes::of_file(f, 0.0, 0.0)) }))
        }
        "add-engine" => {
            let i = crate::update::install_local(&home, Path::new(&a.value))?;
            crate::nvfiles::share(&home, &home.versions().join(&i.tag));
            value_of(i)
        }
        "add-nvidia" => {
            let from = PathBuf::from(&a.value);
            let from = if from.is_dir() {
                crate::nvfiles::From::Folders(vec![from.clone(), from.join("bin").join("x64")])
            } else if from.is_file() {
                crate::nvfiles::From::Zip(from)
            } else {
                return Err(format!("not found: {}", a.value));
            };
            let versions: Vec<PathBuf> = std::fs::read_dir(home.versions()).map_err(|e| e.to_string())?.flatten().map(|e| e.path()).filter(|p| p.is_dir()).collect();
            if versions.is_empty() {
                return Err("no_engine".into());
            }
            let each: Vec<Value> = versions
                .iter()
                .map(|v| {
                    let name = v.file_name().map(|n| n.to_string_lossy().into_owned()).unwrap_or_default();
                    match crate::nvfiles::put(v, &from) {
                        Ok(state) => json!({ "version": name, "state": state }),
                        Err(error) => json!({ "version": name, "error": error, "state": crate::nvfiles::state(v) }),
                    }
                })
                .collect();
            Ok(json!({ "versions": each }))
        }
        "get-engine" => value_of(tauri::async_runtime::block_on(crate::get_own_engine(&home, &|_, _| ()))?),
        "get-native" => serde_json::to_value(tauri::async_runtime::block_on(crate::get_native(&home, &|_, _| ()))?).map_err(|e| e.to_string()),
        "report" => crate::make_report(&home, a.dump).map(|(p, d)| json!({ "report": p, "dump": d.code() })),
        _ => Err("unknown".into()),
    }
}

fn value_of(i: engine::Installed) -> Result<Value, String> {
    serde_json::to_value(i).map_err(|e| e.to_string())
}

/// `--play` from a desktop shortcut or Steam: no console shows anything. A ready start plays
/// without the window, as VODKA's quick play, and this waits for the game (Steam follows this
/// program). One that first needs the shader preparation, or that cannot start, opens the window
/// instead (`None`): it shows the preparation and its progress, or what stopped the start. So does one
/// in which Suspect Native says that it is making something ([`shown`]).
fn quick(asked: Result<Asked, String>) -> Option<Result<Value, String>> {
    let a = match asked {
        Ok(a) => a,
        Err(e) => return crate::quick_window(e, None),
    };
    let extra = Extra { safe: a.safe, real_frames: a.real_frames, label: a.label.clone(), set: a.set.iter().cloned().collect(), ..Extra::default() };
    let (tell, said) = std::sync::mpsc::channel();
    let end = std::thread::spawn(move || {
        let home = Home::find()?;
        let cfg = crate::agree::settled(&home);
        if crate::needs_preparation(&home, &cfg, &extra)? {
            return Err("prepare_first".into());
        }
        crate::run_once(&home, &cfg, &extra, &|p| drop(tell.send(p)))
    });
    shown(said, end)
}

/// Stays with a start that nobody sees until its game is closed, or (`None`) until there is something to see: what
/// Native makes before the game may take minutes. The window opens over that same start, which goes on.
fn shown(said: Receiver<Progress>, end: JoinHandle<Result<Session, String>>) -> Option<Result<Value, String>> {
    let mut ran = false;
    while let Ok(p) = said.recv() {
        if ["native_programs", "native_pipelines"].contains(&p.stage) {
            return crate::quick_window("prepare_first".into(), Some(Going { said: vec![p], more: said, end }));
        }
        ran |= p.state == "running";
    }
    match end.join().unwrap_or_else(|_| Err("start_failed".into())) {
        Ok(s) => Some(serde_json::to_value(s).map_err(|e| e.to_string())),
        Err(why) if !ran => crate::quick_window(why, None),
        Err(e) => Some(Err(e)),
    }
}

/// Does what the arguments ask; the exit code, or `None` to open the window.
pub fn run(args: Vec<String>) -> Option<i32> {
    let asked = parse(&args)?;
    // The program has no console of its own: the one it was called from.
    // SAFETY: no arguments but a constant; failing (no parent console) changes nothing.
    #[cfg(windows)]
    let console = unsafe { windows::Win32::System::Console::AttachConsole(windows::Win32::System::Console::ATTACH_PARENT_PROCESS).is_ok() };
    // On Linux a controlling terminal stands for the parent console.
    #[cfg(target_os = "linux")]
    let console = std::fs::File::open("/dev/tty").is_ok();
    let out = asked.as_ref().ok().and_then(|a| a.out.clone());
    let done = if !console && args[0] == "--play" { quick(asked)? } else { asked.and_then(|a| act(&a)) };
    let (result, code) = match done {
        Ok(v) => (v, 0),
        Err(e) => (json!({ "error": e }), 1),
    };
    let text = serde_json::to_string_pretty(&result).unwrap_or_default();
    match out {
        Some(file) => {
            if let Err(e) = std::fs::write(file, &text) {
                eprintln!("{e}");
                return Some(2);
            }
        }
        None => println!("{text}"),
    }
    Some(code)
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::sync::mpsc::channel;

    fn of(line: &str) -> Option<Result<Asked, String>> {
        parse(&line.split(' ').filter(|w| !w.is_empty()).map(str::to_string).collect::<Vec<_>>())
    }

    #[test]
    fn should_open_the_window_over_a_quick_start_that_has_something_to_show() {
        let step = |state, stage| Progress { state, stage, ..Progress::default() };
        // Nothing to prepare: it stays without the window, and ends as the game did.
        let (tell, said) = channel();
        tell.send(step("preparing", "proton")).unwrap();
        tell.send(step("running", "")).unwrap();
        drop(tell);
        assert!(shown(said, std::thread::spawn(|| Err("x".into()))).is_some_and(|end| end.is_err()));
        // A step of Native's: the window opens over the same start, which goes on.
        let (tell, said) = channel();
        tell.send(step("preparing", "native_pipelines")).unwrap();
        assert!(shown(said, std::thread::spawn(|| Err("x".into()))).is_none());
        assert!(tell.send(step("running", "")).is_ok());
    }

    #[test]
    fn should_open_the_window_without_a_command() {
        assert_eq!(of(""), None);
        assert_eq!(of("something"), None);
    }

    #[test]
    fn should_read_a_run_and_refuse_what_it_does_not_know() {
        let a = of("--play --safe --set SUSPECT_X=1 --label t --out o.json").unwrap().unwrap();
        assert_eq!((a.command.as_str(), a.safe, a.label.as_str()), ("play", true, "t"));
        assert_eq!(a.set, [("SUSPECT_X".to_string(), "1".to_string())]);
        assert!(of("--play --set PATH=x").unwrap().is_err());
        assert!(of("--play --nope").unwrap().is_err());
        assert!(of("--bench").unwrap().is_err());
        assert_eq!(of("--bench 12").unwrap().unwrap().value, "12");
        assert!(of("--add-nvidia").unwrap().is_err());
        assert_eq!(of("--add-nvidia D:/sdk").unwrap().unwrap().command, "add-nvidia");
        assert_eq!(of("--doctor").unwrap().unwrap().command, "doctor");
        assert_eq!(of("--get-native").unwrap().unwrap().command, "get-native");
        // The A/B runs of a tester on Linux.
        let a = of("--play --set SUSPECT_RT_KEEP_WHOLE=0 --set SUSPECT_RT_COPY_BARRIER=0 --label B").unwrap().unwrap();
        assert_eq!(a.set.len(), 2);
    }
}
