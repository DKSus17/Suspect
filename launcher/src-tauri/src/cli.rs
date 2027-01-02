// SPDX-License-Identifier: GPL-3.0-or-later
//! The launcher without its window, for scripts (`bench/`) and support. Each command prints JSON
//! (or goes to `--out <file>`) and ends with 0 when it worked.
//!
//! - `--gpu`: this PC's facts and the memory class.
//! - `--play [--safe] [--no-mods] [--set SUSPECT_X=1]... [--label text] [--real-frames]`: one run; waits for it.
//!   Suspect Native takes names that start with `SUSPECT_NATIVE_` alone, and none that this launcher gives it: with any
//!   other nothing starts, and the error says which. Without a console (a desktop shortcut, Steam's launch options) see [`quick`].
//! - `--boost <look|off|smart|custom|free> [--app <key or name>]... [--reopen]`: Suspect Boost: what it sees, its mode with
//!   the programs named and no others (without any: the ones it had), or closing the allowed ones now.
//! - `--prepare`: the preparation alone.
//! - `--plan [--safe] [--no-mods] [--set SUSPECT_X=1]...`: the program, arguments and variables of the next start, without
//!   starting anything.
//! - `--settings [--option section.key=word]...`: the options of an engine with `suspect.toml`, after changing the
//!   ones named (an empty word: back to the default).
//! - `--bench <id>`: the next run of a plan; `--bench-new <plan.json> [--rounds n]`: makes one.
//! - `--analyze <log> [--frames <file>]`: a log's numbers.
//! - `--add-engine <zip or folder>`: adds a local build.
//! - `--add-nvidia <zip or folder>`: NVIDIA's pinned files (and the DLSS 5 model) into every installed version.
//! - `--get-engine`: downloads and installs the engine this launcher came out with.
//! - `--report [--dump]`: the report ZIP.

use crate::engine::{self, Extra, Progress};
use crate::home::Home;
use crate::sessions::Session;
use crate::{Going, Quick};
use serde_json::{json, Value};
use std::path::{Path, PathBuf};
use std::sync::mpsc::Receiver;
use std::thread::JoinHandle;

#[derive(Debug, Default, PartialEq)]
struct Asked {
    command: String,
    value: String,
    safe: bool,
    clean: bool,
    dump: bool,
    real_frames: bool,
    label: String,
    rounds: usize,
    frames: Option<PathBuf>,
    out: Option<PathBuf>,
    set: Vec<(String, String)>,
    options: Vec<(String, String)>,
    apps: Vec<String>,
    reopen: bool,
}

/// `None`: no command, the window opens.
fn parse(args: &[String]) -> Option<Result<Asked, String>> {
    let first = args.first()?;
    let takes = ["--bench", "--bench-new", "--analyze", "--add-engine", "--add-nvidia", "--add-native", "--engine", "--boost"].contains(&first.as_str());
    if !takes && !["--gpu", "--play", "--prepare", "--plan", "--settings", "--report", "--get-engine", "--version"].contains(&first.as_str()) {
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
                "--no-mods" => a.clean = true,
                "--dump" => a.dump = true,
                "--real-frames" => a.real_frames = true,
                "--reopen" => a.reopen = true,
                "--app" => a.apps.push(value()?),
                "--label" => a.label = value()?,
                "--rounds" => a.rounds = value()?.parse().map_err(|_| "--rounds needs a number")?,
                "--frames" => a.frames = Some(value()?.into()),
                "--out" => a.out = Some(value()?.into()),
                "--set" => {
                    let v = value()?;
                    let (k, v) = v.split_once('=').filter(|(k, _)| k.starts_with("SUSPECT_")).ok_or("--set needs SUSPECT_NAME=value")?;
                    a.set.push((k.into(), v.into()));
                }
                "--option" => {
                    let v = value()?;
                    let (id, word) = v.split_once('=').filter(|(id, _)| id.contains('.')).ok_or("--option needs section.key=word")?;
                    a.options.push((id.into(), word.into()));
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

/// Whether these arguments are a start of the player's own, the window or `--play`: no other may give the data
/// folder its new name (`home::start`). A command of a script, or the helper with administrator rights, only looks.
pub fn normal(args: &[String]) -> bool {
    use crate::tools::elevate::{LARGE_PAGES, PAGE_FILE};
    match args.first().map(String::as_str) {
        Some("--play") => true,
        Some(LARGE_PAGES | PAGE_FILE) => false,
        _ => parse(args).is_none(),
    }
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
        "play" => {
            let extra = Extra { safe: a.safe, clean: a.clean, real_frames: a.real_frames, label: a.label.clone(), set: a.set.iter().cloned().collect(), ..Extra::default() };
            let tell = |out: &crate::boost::Outcome| eprintln!("boost {}", serde_json::to_string(out).unwrap_or_default());
            value(crate::run_boosted(&home, &cfg, &extra, &say, &tell)?)
        }
        "boost" => boost(&home, &cfg, a),
        "prepare" => {
            let extra = Extra { set: a.set.iter().cloned().collect(), ..Extra::default() };
            let start = crate::planned(&home, &cfg, &crate::pc(true), &extra)?;
            engine::prepare(&home, &start, &say)?;
            Ok(json!({ "prepared": true }))
        }
        "plan" => {
            let extra = Extra { safe: a.safe, clean: a.clean, real_frames: a.real_frames, set: a.set.iter().cloned().collect(), ..Extra::default() };
            let start = engine::plan(&home, &cfg, &crate::pc(true), &extra)?;
            let env: std::collections::BTreeMap<String, &String> = start.env.iter().map(|(k, v)| (start.name_for_engine(k), v)).collect();
            Ok(json!({ "exe": start.exe, "args": start.args, "env": env, "settings_file": start.dialect.settings(), "settings": start.settings }))
        }
        "settings" => {
            let changes: Vec<crate::settings::Change> = a.options.iter().map(|(id, word)| crate::settings::Change { id: id.clone(), value: Some(word.clone()).filter(|w| !w.is_empty()) }).collect();
            serde_json::to_value(crate::settings_do(|home| crate::settings::change_on(home, &changes, crate::settings::card_memory(&crate::pc(false))))?).map_err(|e| e.to_string())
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
            let native = a.value.ends_with(crate::report::RUN_LOGS[1]);
            let advice = crate::vram::advice(&summary, true, native);
            Ok(json!({ "memory": crate::vram::state(summary.vram_peak_mb, summary.vram_budget_mb), "advice": advice, "summary": summary, "stats": a.frames.as_ref().and_then(|f| crate::frametimes::of_file(f, 0.0, 0.0)) }))
        }
        "add-engine" => {
            let i = crate::update::install_local(&home, Path::new(&a.value))?;
            crate::nvfiles::share(&home, &home.versions().join(&i.tag), crate::tools::arch());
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
        // Suspect Native's program, from a file (`--label` says which release it is), and the engine of the next starts.
        "add-native" => serde_json::to_value(crate::native::install(&home, Path::new(&a.value), &a.label)?).map_err(|e| e.to_string()),
        "engine" => {
            if ![crate::native::NATIVE, crate::native::CLASSIC].contains(&a.value.as_str()) {
                return Err("--engine needs native or classic".into());
            }
            // (As the window's own command: not under a game that is open.)
            if engine::busy() || !engine::running_game().is_empty() {
                return Err("running".into());
            }
            let mut cfg = crate::home::Config::load(&home);
            cfg.engine = a.value.clone();
            cfg.save(&home)?;
            serde_json::to_value(crate::native::engines(&home, &cfg, &crate::pc(true))).map_err(|e| e.to_string())
        }
        "get-engine" => value_of(tauri::async_runtime::block_on(crate::get_own_engine(&home, &|_, _| ()))?),
        "report" => crate::make_report(&home, a.dump).map(|(p, d)| json!({ "report": p, "dump": d.code() })),
        _ => Err("unknown".into()),
    }
}

fn boost(home: &Home, cfg: &crate::home::Config, a: &Asked) -> Result<Value, String> {
    use crate::boost;
    let pc = crate::pc(false);
    if a.value == "free" {
        return serde_json::to_value(boost::free_now(home, cfg, &pc)?).map_err(|e| e.to_string());
    }
    let seen = boost::look(home, cfg, &pc);
    if a.value == "look" {
        return serde_json::to_value(seen).map_err(|e| e.to_string());
    }
    let mut set = seen.set;
    set.mode = a.value.clone();
    if !a.apps.is_empty() {
        set.reopen = a.reopen;
        set.apps.clear();
        for want in &a.apps {
            let app = seen.list.iter().find(|app| app.key == want.to_lowercase() || app.name.eq_ignore_ascii_case(want)).ok_or_else(|| format!("not open: {want}"))?;
            set.apps.insert(app.key.clone(), app.name.clone());
        }
    }
    boost::save(home, &set)?;
    serde_json::to_value(set).map_err(|e| e.to_string())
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
        Err(e) => return crate::quick_window(Quick { why: e, ..Quick::default() }),
    };
    let extra = Extra { safe: a.safe, clean: a.clean, real_frames: a.real_frames, label: a.label.clone(), set: a.set.iter().cloned().collect(), ..Extra::default() };
    let (tell, said) = std::sync::mpsc::channel();
    let end = std::thread::spawn(move || {
        let home = Home::find()?;
        let cfg = crate::agree::settled(&home);
        if crate::needs_preparation(&home, &cfg, &extra)? {
            return Err("prepare_first".into());
        }
        crate::run_boosted(&home, &cfg, &extra, &|p| drop(tell.send(p)), &|_| ())
    });
    shown(a.safe, a.clean, said, end)
}

/// Stays with a start that nobody sees until its game is closed, or (`None`) until there is something to see: what
/// Native makes before the game may take minutes. The window opens over that same start, which goes on.
fn shown(safe: bool, clean: bool, said: Receiver<Progress>, end: JoinHandle<Result<Session, String>>) -> Option<Result<Value, String>> {
    let mut ran = false;
    while let Ok(p) = said.recv() {
        if ["native_programs", "native_pipelines"].contains(&p.stage) {
            return crate::quick_window(Quick { why: "prepare_first".into(), safe, clean, going: Some(Going { said: vec![p], more: said, end }) });
        }
        ran |= p.state == "running";
    }
    match end.join().unwrap_or_else(|_| Err("start_failed".into())) {
        Ok(s) => Some(serde_json::to_value(s).map_err(|e| e.to_string())),
        Err(why) if !ran => crate::quick_window(Quick { why, safe, clean, going: None }),
        Err(e) => Some(Err(e)),
    }
}

/// Does what the arguments ask; the exit code, or `None` to open the window.
pub fn run(args: Vec<String>) -> Option<i32> {
    let asked = parse(&args)?;
    // The program has no console of its own: the one it was called from.
    // SAFETY: no arguments but a constant; failing (no parent console) changes nothing.
    let console = unsafe { windows::Win32::System::Console::AttachConsole(windows::Win32::System::Console::ATTACH_PARENT_PROCESS).is_ok() };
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

    fn of(line: &str) -> Option<Result<Asked, String>> {
        parse(&line.split(' ').filter(|w| !w.is_empty()).map(str::to_string).collect::<Vec<_>>())
    }

    #[test]
    fn should_open_the_window_without_a_command() {
        assert_eq!(of(""), None);
        assert_eq!(of("something"), None);
    }

    /// A shortcut's start plays without the window unless there is something to wait for, by Native's own word: then the
    /// window opens over that start, which is not begun again, and hears all it says from there on.
    #[test]
    fn a_start_nobody_sees_opens_the_window_once_native_makes_something() {
        let start = |stages: &'static [&'static str], result: Result<Session, String>| {
            let (tell, said) = std::sync::mpsc::channel();
            let end = std::thread::spawn(move || {
                for stage in stages {
                    let state = if *stage == "running" { "running" } else { "preparing" };
                    tell.send(Progress { state, stage, ..Progress::default() }).unwrap();
                }
                result
            });
            let done = shown(false, true, said, end);
            (done.map(|d| d.map(drop)), crate::held(&crate::QUICK).take())
        };
        for stages in [&["native_files", "running"][..], &["boost", "native_files", "running"]] {
            let (done, window) = start(stages, Ok(Session::default()));
            assert!(done == Some(Ok(())) && window.is_none(), "{stages:?}: nothing to make, no window");
        }
        assert_eq!(start(&["running"], Err("native:ended_early:x".into())).0, Some(Err("native:ended_early:x".into())));
        let (done, window) = start(&["native_files"], Err("native:start_failed:x".into()));
        let window = window.unwrap();
        assert!(done.is_none() && window.going.is_none() && window.clean && !window.safe);
        assert_eq!(window.why, "native:start_failed:x");
        for stage in [&["native_files", "native_programs", "native_pipelines", "running"][..], &["native_files", "native_pipelines", "running"]] {
            let (done, window) = start(stage, Ok(Session { id: 7, ..Session::default() }));
            let Quick { why, clean, going: Some(Going { said, more, end }), .. } = window.unwrap() else { panic!("{stage:?}: the start is lost") };
            assert!(done.is_none() && clean && why == "prepare_first");
            assert_eq!(said.into_iter().chain(more).map(|p| p.stage).collect::<Vec<_>>(), stage[1..]);
            assert_eq!(end.join().unwrap().unwrap().id, 7);
        }
    }

    #[test]
    fn only_the_window_and_a_start_of_the_game_are_the_players_own_start() {
        let normal = |line: &str| normal(&line.split(' ').filter(|w| !w.is_empty()).map(str::to_string).collect::<Vec<_>>());
        for yes in ["", "something", "--play", "--play --safe", "--play --nope"] {
            assert!(normal(yes), "{yes}");
        }
        for no in ["--gpu", "--plan", "--prepare", "--settings", "--report", "--version", "--get-engine", "--bench 12", "--bench", "--engine v2.4.0", "--boost look", "--boost smart --app X", "--add-engine x.zip", "--grant-large-pages S-1-5-21", "--fix-pagefile", "--fix-pagefile more"] {
            assert!(!normal(no), "{no}");
        }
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
        let s = of("--settings --option graphics.upscaler=fsr --option suspect.fps_mode=").unwrap().unwrap();
        assert_eq!(s.options, [("graphics.upscaler".to_string(), "fsr".to_string()), ("suspect.fps_mode".to_string(), String::new())]);
        assert!(of("--settings --option upscaler=fsr").unwrap().is_err() && of("--plan --safe").unwrap().unwrap().safe && of("--plan --no-mods").unwrap().unwrap().clean);
        let b = of("--boost smart --app Notes --app chrome --reopen").unwrap().unwrap();
        assert_eq!((b.value.as_str(), b.reopen, b.apps.len()), ("smart", true, 2));
        assert_eq!(of("--add-nvidia D:/sdk").unwrap().unwrap().command, "add-nvidia");
    }
}
