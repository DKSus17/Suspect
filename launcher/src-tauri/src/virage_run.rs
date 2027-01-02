// SPDX-License-Identifier: GPL-3.0-or-later
//! One run of VIrage (github.com/VIrage-bench/VIrage, GPL-3.0-or-later) in either engine: the start, the game's own
//! process and how it ended. What is measured, checked and shown is `virage.rs`'s.
//!
//! The run has data, settings and a cache of its own (`<home>\virage\<engine>`), so nothing of the player's is read,
//! imported or changed, and the engine loads one module alone: the one whose SHA-256 it is given. Of the player's
//! settings only the upscaler counts, where it draws the size that is measured.

use crate::dialect::Dialect;
use crate::engine::{self, Progress, Start};
use crate::gpu::Pc;
use crate::home::{self, Config, Home, GAME_EXE};
use crate::{native, settings, toml_start};
use std::collections::BTreeMap;
use std::path::{Path, PathBuf};
use suspect_settings_core::toml::UnifiedDoc;

/// What is run. The route is VIrage's own name for it, relative to its module.
#[derive(Clone, Debug, PartialEq)]
pub struct Request {
    /// `native::CLASSIC` or `native::NATIVE`; the engine chosen for Play is not touched.
    pub engine: &'static str,
    /// "series-s" (1280x720 to 1920x1080) or "series-x" (2560x1440 to 3840x2160).
    pub console: &'static str,
    pub route: &'static str,
    /// `VIRAGE_PRESET`: "custom", "1080p-standard", or "portwatch-series-s" and "portwatch-series-x".
    pub preset: &'static str,
    /// `VIRAGE_RUNS`, measured runs of every pass.
    pub runs: u32,
    /// `VIRAGE_WARMUP_RUNS`: "0", "1" or "auto".
    pub warmup: &'static str,
}

/// How the game's own process ended (Native's is not the one that was started).
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Finished {
    /// Of the game: 0, 21 and 22 are VIrage's; `None` when it was ended by Cancel.
    pub exit_code: Option<u32>,
    pub cancelled: bool,
    /// The engine's version and executable, as started.
    pub version: String,
    pub exe_sha256: String,
    /// The engine's log, in the launcher's folder of logs.
    pub log: PathBuf,
}

/// Runs `module` (VIrage.asi, already checked against `module_sha256`) and stays until the game is closed. `session` is
/// a new empty folder: `port.json`, `bench-state.json` and `virage-loaded.txt` go in it, and VIrage's own results in its
/// `series\`. Blocking. `engine::cancel` ends it at any moment, the game too: `Err("cancelled")` before there was one.
/// One asked before this is for this run: who calls does away with an older one first. It says "preparing" and "running"; how it all ended is for the caller to say.
pub fn run(home: &Home, cfg: &Config, pc: &Pc, request: &Request, module: &Path, module_sha256: &str, session: &Path, say: &dyn Fn(Progress)) -> Result<Finished, String> {
    let _mods = crate::mods::hold(home, false).map_err(|_| "busy")?;
    let _busy = engine::Busy::take()?;
    if !engine::running_game().is_empty() {
        return Err("running".into());
    }
    say(Progress { state: "preparing", engine: request.engine, ..Progress::default() });
    // Nothing of an earlier start is to work on the same card meanwhile.
    native::stop_later(home);
    let of_native = request.engine == native::NATIVE;
    if of_native {
        native::lend(home, pc);
        native::runtime(home);
    }
    let mut start = if of_native { native_start(home, cfg, pc, request)? } else { classic_start(home, cfg, pc, request)? };
    start.env.extend(variables(request, module, module_sha256, session));
    for folder in [session.join("series"), own(home, request.engine), home.logs()] {
        std::fs::create_dir_all(&folder).map_err(|e| e.to_string())?;
    }
    home::write_atomic(&start.config, start.config_text.as_deref().unwrap_or_default().as_bytes())?;
    if !start.progress.as_os_str().is_empty() {
        let _ = std::fs::remove_file(&start.progress);
    }
    // What is started and not what was noted of it: the note may have none, or be of another file.
    let exe_sha256 = crate::update::sha256_file(&start.exe)?;
    let log = home.logs().join(engine::log_name("virage.log"));
    if engine::cancelled() {
        return Err("cancelled".into());
    }
    let ended = if of_native { native::follow(home, native::spawn(&start, &log)?, &log, say) } else { toml_start::follow(engine::spawn(&start, &start.args, &log, &[])?, &start, say) };
    let exit_code = match ended {
        // An engine that will not go on with the module says why there and ends, sooner than its program was seen.
        Err(e) if e != "cancelled" && session.join("bench-state.json").is_file() => Some(1),
        ended => ended?,
    };
    let version = start.tag.strip_prefix("native-").unwrap_or(&start.tag).to_string();
    Ok(Finished { exit_code, cancelled: exit_code.is_none(), version, exe_sha256, log })
}

/// The data, settings and cache of this engine's runs.
fn own(home: &Home, engine: &str) -> PathBuf {
    home.root.join("virage").join(engine)
}

/// What VIrage and the engine are told of the run. The module's folder is where VIrage looks for its routes.
fn variables(request: &Request, module: &Path, module_sha256: &str, session: &Path) -> BTreeMap<String, String> {
    let text = |p: &Path| p.display().to_string();
    // (VIrage refuses a label with a space in it: letters, digits, ., _ and -.)
    let (engine, label) = if request.engine == native::NATIVE { ("SUSPECT_NATIVE_", "Suspect-Native") } else { ("SUSPECT_", "Suspect-Classic") };
    BTreeMap::from([
        (format!("{engine}BENCH_MODULE"), text(module)),
        (format!("{engine}BENCH_SHA256"), module_sha256.to_ascii_lowercase()),
        ("VIRAGE_AUTO".into(), "1".into()),
        ("VIRAGE_EXIT".into(), "1".into()),
        ("VIRAGE_ROUTE".into(), request.route.into()),
        ("VIRAGE_RUNS".into(), request.runs.to_string()),
        ("VIRAGE_WARMUP_RUNS".into(), request.warmup.into()),
        ("VIRAGE_PRESET".into(), request.preset.into()),
        ("VIRAGE_LABEL".into(), label.into()),
        ("VIRAGE_SERIES_DIR".into(), text(&session.join("series"))),
        ("BENCHMARK_RUN_DIR".into(), text(session)),
        ("BENCHMARK_PORT_MANIFEST".into(), text(&session.join("port.json"))),
    ])
}

/// The size of the picture; two thirds of it, "quality" in every upscaler here, are drawn: 1280x720 and 2560x1440.
fn output(console: &str) -> &'static str {
    if console == "series-s" { "1920x1080" } else { "3840x2160" }
}

/// The level PortWatch asks of the ray-traced shadows, the sun's and the lamps'. Of the other runs it is the engine's own.
fn traced_shadows(preset: &str) -> Option<&'static str> {
    match preset {
        "portwatch-series-x" | "portwatch-series-s" => Some("low"),
        _ => None,
    }
}

/// The start of Classic: the settings file is this run's alone, with everything it does not name at its default.
fn classic_start(home: &Home, cfg: &Config, pc: &Pc, request: &Request) -> Result<Start, String> {
    let version = engine::chosen(home, cfg).ok_or("no_engine")?;
    if !home::game_folder_ok(Path::new(&cfg.game_dir)) {
        return Err("no_game".into());
    }
    let (root, own) = (home.versions().join(&version.tag), own(home, native::CLASSIC));
    let player = crate::carry::document(home, cfg).ok().and_then(|doc| Some(settings::find("graphics.upscaler")?.read(&doc))).unwrap_or_default();
    // The player's upscaler, or the best this PC has: the first that would really come on.
    let mut all = ["dlss", "fsr"].map(str::to_string).to_vec();
    if ["dlss", "fsr", "dittosr", "xess"].contains(&player.as_str()) {
        all.insert(0, player);
    }
    let (doc, effective) = all
        .iter()
        .map(|upscaler| classic_settings(request, upscaler))
        .map(|doc| (settings::effective(&root, &doc, pc, false), doc))
        .zip(&all)
        .find(|((effective, _), upscaler)| effective.upscaler.effective == **upscaler)
        .map(|((effective, doc), _)| (doc, effective))
        .ok_or("virage:no_upscaler")?;
    let cache = own.join("cache");
    let mut env = toml_start::environment(&Home { root: own.clone() }, &cache, &doc, pc, &effective, false, &|name| std::env::var(name).ok());
    for (name, value) in engine::NO_MODS {
        env.insert(name.into(), value.into());
    }
    for (name, folder) in [("SUSPECT_SCREENSHOTS", "screenshots"), ("SUSPECT_BUG_REPORTS", "reports")] {
        env.insert(name.into(), own.join(folder).display().to_string());
    }
    if let Some(card) = pc.card.as_ref().filter(|_| pc.others.iter().any(|o| o.vendor == crate::gpu::NVIDIA)) {
        env.insert("SUSPECT_ADAPTER".into(), card.name.clone());
    }
    let (config, progress) = (own.join(crate::dialect::TOML), own.join("progress.json"));
    Ok(Start {
        exe: engine::program(&root, None),
        args: toml_start::arguments(&Path::new(&cfg.game_dir).join(GAME_EXE), request.console, &config, &progress, &doc),
        root,
        tag: version.tag,
        console: request.console,
        env,
        cache,
        dialect: Dialect::Toml,
        config,
        config_text: Some(doc.to_toml()),
        progress,
        ..Start::default()
    })
}

fn classic_settings(request: &Request, upscaler: &str) -> UnifiedDoc {
    let mut doc = UnifiedDoc::new();
    for (id, text) in [
        ("meta.console", request.console),
        ("display.resolution", output(request.console)),
        ("graphics.upscaler", upscaler),
        ("graphics.upscaler_mode", "quality"),
        ("graphics.ray_reconstruction", "off"),
        ("graphics.fg_multiplier", "off"),
        ("graphics.mfg_unlocker", "off"),
        ("graphics.dlss_nr", "off"),
        ("graphics.motion_blur", "off"),
        ("suspect.ray_tracing", "full"),
        // Neither a cap nor the screen's refresh between the frames that are counted, also behind another window.
        ("display.frame_rate", "0"),
        ("display.background_fps", "0"),
        ("display.vsync", "off"),
        ("suspect.discord_presence", "off"),
    ] {
        toml_start::set(&mut doc, id, text);
    }
    if let Some(level) = traced_shadows(request.preset) {
        // (PortWatch wants the port's own figures in VIrage's pictures.)
        for (id, text) in [("raw_block.rt_directional_shadows", level), ("raw_block.rt_local_shadows", level), ("suspect.monitor", "compact")] {
            toml_start::set(&mut doc, id, text);
        }
    }
    doc
}

/// The start of Native, with a home of its own for the run.
fn native_start(home: &Home, cfg: &Config, pc: &Pc, request: &Request) -> Result<Start, String> {
    let fits = native::verdict(pc);
    if fits != "ok" {
        return Err(format!("native:gpu:{fits}"));
    }
    let own = own(home, native::NATIVE);
    let mut start = native::plan(home, &Config { native_controls: String::new(), ..cfg.clone() }, pc)?;
    // Neither the player's add-ons nor their folder of mods: every run has the same game.
    for name in ["SUSPECT_NATIVE_OWNED", "SUSPECT_NATIVE_MODS_DIR"] {
        start.env.remove(name);
    }
    start.cache = own.join("cache-next");
    start.env.insert("SUSPECT_NATIVE_HOME".into(), own.display().to_string());
    start.env.insert("SUSPECT_NATIVE_CACHE_DIR".into(), start.cache.display().to_string());
    // What Native fetched for the player lies in the player's home, where this run does not look by itself.
    let of_player = native::native_home(home);
    let fetched = of_player.join("nvidia-sdk").join("Streamline").join("bin").join("x64");
    if !start.env.contains_key("SUSPECT_NATIVE_DLSS_PATH") && fetched.join("nvngx_dlss.dll").is_file() {
        for name in ["SUSPECT_NATIVE_DLSS_PATH", "SUSPECT_NATIVE_STREAMLINE_DIR"] {
            start.env.insert(name.into(), fetched.display().to_string());
        }
    }
    let amd = of_player.join("amd-fidelityfx");
    if amd.is_dir() {
        start.env.insert("SUSPECT_NATIVE_FSR_PATH".into(), amd.display().to_string());
    }
    start.console = request.console;
    start.args = vec!["run".into(), Path::new(&cfg.game_dir).join(GAME_EXE).display().to_string(), "--console".into(), request.console.into()];
    let dlss = start.env.contains_key("SUSPECT_NATIVE_DLSS_PATH") && pc.card_for(true).is_some_and(|c| c.arch.rtx());
    let chosen = std::fs::read_to_string(native::saves(home).saves.with_file_name("settings.ini")).unwrap_or_default();
    let fsr = chosen.lines().filter_map(|line| line.split_once('=')).any(|(key, value)| key.trim() == "upscaler" && value.trim() == "fsr");
    start.config = own.join("data").join(engine::TITLE).join("settings.ini");
    start.config_text = Some(native_settings(request, if dlss && !fsr { "dlss" } else { "fsr" }));
    if traced_shadows(request.preset).is_some() {
        start.env.insert("SUSPECT_NATIVE_PERF_OVERLAY".into(), "mini".into());
    }
    Ok(start)
}

fn native_settings(request: &Request, upscaler: &str) -> String {
    let all = [
        ("resolution", output(request.console)),
        ("display_mode", "borderless"),
        ("upscaler", upscaler),
        ("upscaler_mode", "quality"),
        ("ray_reconstruction", "off"),
        ("frame_generation", "off"),
        ("neural_rendering", "off"),
        ("motion_blur", "off"),
        ("ray_tracing", "hardware"),
        ("frame_rate", "unlimited"),
    ];
    let shadows = traced_shadows(request.preset).into_iter().flat_map(|level| [("rt_directional_shadows", level), ("rt_local_shadows", level)]);
    std::iter::once("[picture]\n".to_string()).chain(all.into_iter().chain(shadows).map(|(key, value)| format!("{key} = {value}\n"))).collect()
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::gpu::{features, Arch, Card, AMD, NVIDIA};
    use crate::home::scratch::Scratch;
    use std::process::{Child, Command, Stdio};

    fn request(engine: &'static str, console: &'static str) -> Request {
        Request { engine, console, route: "routes/city_60s.flight", preset: "custom", runs: 1, warmup: "1" }
    }

    fn pc() -> Pc {
        let card = Card { name: "NVIDIA GeForce".into(), vendor: NVIDIA, arch: Arch::Ampere, vram_mb: 8018, feature_level_12: true, mesh_shaders: true, binding_tier: 3, tiled_tier: 2, sm: 0x66, enhanced_barriers: Some(true), ray_tracing: 11, ..Card::default() };
        Pc { features: features(Some(&card), Some(true)), native_card: Some(card.clone()), card: Some(card), hags: Some(true), ram_mb: 16_384, height: 1080, ..Pc::default() }
    }

    /// Both engines installed, with NVIDIA's files, and a player who changed things in each.
    fn ready(name: &str) -> (Scratch, Config) {
        let s = Scratch::new(name);
        let home = &s.0;
        let (version, native, game) = (home.versions().join("v3.0.1"), native::dir(home), home.root.join("game"));
        for file in [version.join(crate::home::ENGINE_EXE), version.join("dlss").join("nvngx_dlss.dll"), native.join("suspect-native.exe"), native.join("nvidia").join("dlss").join("nvngx_dlss.dll"), game.join(GAME_EXE)] {
            std::fs::create_dir_all(file.parent().unwrap()).unwrap();
            std::fs::write(file, "x").unwrap();
        }
        home::write_atomic(&native.join("suspect-native.json"), br#"{"version":"v3.0.1","exe_sha256":"ab","installed":1}"#).unwrap();
        let cfg = Config { game_dir: game.display().to_string(), selected: "v3.0.1".into(), native_controls: "keys".into(), ..Config::default() };
        crate::carry::settle(home, &cfg, Arch::Unknown).unwrap();
        let changes = [("graphics.motion_blur", "on"), ("graphics.fg_multiplier", "2x"), ("suspect.ray_tracing", "off")].map(|(id, v)| settings::Change { id: id.into(), value: Some(v.into()) });
        settings::change(home, &changes).unwrap();
        (s, cfg)
    }

    #[test]
    fn a_run_is_told_one_module_and_where_its_results_go() {
        for (engine, prefix) in [(native::CLASSIC, "SUSPECT_BENCH_"), (native::NATIVE, "SUSPECT_NATIVE_BENCH_")] {
            let env = variables(&request(engine, "series-s"), Path::new(r"C:\p\VIrage.asi"), "AB12", Path::new(r"C:\s"));
            assert_eq!((env[&format!("{prefix}MODULE")].as_str(), env[&format!("{prefix}SHA256")].as_str()), (r"C:\p\VIrage.asi", "ab12"));
            assert_eq!(["VIRAGE_AUTO", "VIRAGE_EXIT", "VIRAGE_RUNS", "VIRAGE_WARMUP_RUNS"].map(|name| env[name].as_str()), ["1"; 4]);
            assert_eq!(["VIRAGE_ROUTE", "VIRAGE_PRESET"].map(|name| env[name].as_str()), ["routes/city_60s.flight", "custom"]);
            assert_eq!(["VIRAGE_SERIES_DIR", "BENCHMARK_RUN_DIR", "BENCHMARK_PORT_MANIFEST"].map(|name| env[name].as_str()), [r"C:\s\series", r"C:\s", r"C:\s\port.json"]);
            assert!(env["VIRAGE_LABEL"].starts_with("Suspect-") && env["VIRAGE_LABEL"].bytes().all(|b| b.is_ascii_alphanumeric() || b"._-".contains(&b)));
            assert_eq!(env.keys().filter(|name| name.starts_with("SUSPECT_")).count(), 2);
        }
    }

    #[test]
    fn a_run_of_classic_has_its_own_folders_and_settings() {
        let (s, cfg) = ready("virage-classic");
        for (console, size) in [("series-s", "1920x1080"), ("series-x", "3840x2160")] {
            let start = classic_start(&s.0, &cfg, &pc(), &request(native::CLASSIC, console)).unwrap();
            let doc = settings::parse(start.config_text.as_ref().unwrap());
            let read = |id: &str| settings::find(id).unwrap_or_else(|| panic!("no option {id}")).read(&doc);
            assert_eq!(["meta.console", "display.resolution", "graphics.upscaler", "graphics.upscaler_mode"].map(read), [console, size, "dlss", "quality"]);
            assert_eq!(["graphics.fg_multiplier", "graphics.motion_blur", "graphics.ray_reconstruction", "graphics.dlss_nr", "display.vsync"].map(read), ["off"; 5]);
            assert_eq!(["suspect.ray_tracing", "display.frame_rate", "display.background_fps", "suspect.discord_presence"].map(read), ["full", "0", "0", "off"]);
            let own = s.0.root.join("virage").join("classic");
            for folder in [&start.env["SUSPECT_DATA_DIR"], &start.env["SUSPECT_CACHE_DIR"], &start.args[6], &start.args[8]] {
                assert!(Path::new(folder).starts_with(&own), "{folder}");
            }
            assert_eq!(start.args[3..5], ["--console", console]);
            assert_eq!(start.env["SUSPECT_NO_MODS"], "1");
            assert!(!start.env.contains_key("SUSPECT_MODS_DIR"));
        }
    }

    #[test]
    fn a_run_of_native_has_its_own_home_and_settings() {
        let (s, cfg) = ready("virage-native");
        let own = s.0.root.join("virage").join("native");
        for (console, size) in [("series-s", "1920x1080"), ("series-x", "3840x2160")] {
            let start = native_start(&s.0, &cfg, &pc(), &request(native::NATIVE, console)).unwrap();
            assert_eq!((start.env["SUSPECT_NATIVE_HOME"].as_str(), start.args[2..].to_vec()), (own.to_str().unwrap(), vec!["--console".to_string(), console.into()]));
            assert_eq!(start.config, own.join("data").join("7952987A").join("settings.ini"));
            assert!(start.config_text.unwrap().starts_with(&format!("[picture]\nresolution = {size}\ndisplay_mode = borderless\nupscaler = dlss\nupscaler_mode = quality\n")));
            for name in ["SUSPECT_NATIVE_MODS_DIR", "SUSPECT_NATIVE_OWNED", "SUSPECT_NATIVE_MNK"] {
                assert!(!start.env.contains_key(name), "{name}");
            }
        }
        // A Radeon that draws beside this card has no DLSS.
        let radeon = Pc { native_card: Some(Card { vendor: AMD, arch: Arch::Unknown, ..pc().card.unwrap() }), ..pc() };
        assert!(native_start(&s.0, &cfg, &radeon, &request(native::NATIVE, "series-s")).unwrap().config_text.unwrap().contains("upscaler = fsr\n"));
        // The player's own upscaler draws the same size, so it is the one that is measured.
        home::write_atomic(&native::saves(&s.0).saves.with_file_name("settings.ini"), b"[picture]\nupscaler = fsr\n").unwrap();
        assert!(native_start(&s.0, &cfg, &pc(), &request(native::NATIVE, "series-s")).unwrap().config_text.unwrap().contains("upscaler = fsr\n"));
    }

    /// PortWatch's boards: both kinds of ray-traced shadows at Low, and the port's figures in sight.
    #[test]
    fn portwatch_gets_its_shadows_and_the_other_runs_do_not() {
        let (s, cfg) = ready("virage-portwatch");
        for (console, preset, level) in [("series-x", "portwatch-series-x", "low"), ("series-s", "portwatch-series-s", "low"), ("series-x", "custom", "")] {
            let classic = classic_start(&s.0, &cfg, &pc(), &Request { preset, ..request(native::CLASSIC, console) }).unwrap();
            let native = native_start(&s.0, &cfg, &pc(), &Request { preset, ..request(native::NATIVE, console) }).unwrap();
            let (doc, ini) = (settings::parse(classic.config_text.as_ref().unwrap()), native.config_text.unwrap());
            for key in ["rt_directional_shadows", "rt_local_shadows"] {
                assert_eq!(doc.get("raw_block", key).is_some(), !level.is_empty(), "{key}");
                assert!(level.is_empty() || settings::find(&format!("raw_block.{key}")).unwrap().read(&doc) == level, "{key}");
                assert_eq!(ini.contains(&format!("\n{key} = {level}\n")), !level.is_empty(), "{ini}");
            }
            assert_eq!(settings::find("suspect.monitor").unwrap().read(&doc) == "compact", !level.is_empty());
            assert_eq!(native.env.contains_key("SUSPECT_NATIVE_PERF_OVERLAY"), !level.is_empty());
            assert!(!classic.env.contains_key("SUSPECT_RT_SUN_ABOVE_LOW"));
        }
    }

    /// What the player starts with Play before a run and after it is the same, and has nothing of it.
    #[test]
    fn play_never_gets_what_a_run_was_given() {
        let (s, cfg) = ready("play-after");
        let starts = || {
            let classic = engine::plan(&s.0, &cfg, &pc(), &engine::Extra::default()).unwrap();
            let native = native::plan(&s.0, &cfg, &pc()).unwrap();
            [classic, native].map(|start| (start.env, start.args, std::fs::read_to_string(settings::path(&s.0)).unwrap()))
        };
        let before = starts();
        classic_start(&s.0, &cfg, &pc(), &request(native::CLASSIC, "series-s")).unwrap();
        native_start(&s.0, &cfg, &pc(), &request(native::NATIVE, "series-x")).unwrap();
        assert_eq!(starts(), before);
        for (env, args, _) in before {
            let all = env.iter().map(|(k, v)| format!("{k}={v}")).chain(args).collect::<Vec<_>>().join("\n");
            assert!(!["VIRAGE", "BENCHMARK_", "_BENCH_", "virage"].iter().any(|word| all.contains(word)), "{all}");
        }
        // Nor from this program's own environment.
        for name in ["VIRAGE_AUTO", "virage_exit", "BENCHMARK_RUN_DIR", "BENCHFLIGHT_AUTO", "SUSPECT_BENCH_MODULE", "SUSPECT_NATIVE_BENCH_SHA256"] {
            assert!(engine::not_inherited(name), "{name}");
        }
        assert!(!engine::not_inherited("PATH") && !engine::not_inherited("LOCALAPPDATA"));
    }

    fn quiet(program: &str, args: &[&str]) -> Child {
        Command::new(program).args(args).stdin(Stdio::null()).stdout(Stdio::null()).stderr(Stdio::null()).spawn().unwrap()
    }

    #[test]
    fn the_games_own_exit_code_comes_back() {
        let _one = engine::CANCEL_TESTS.lock().unwrap_or_else(|e| e.into_inner());
        let _ = engine::cancelled();
        for code in [0u32, 21, 22, 0xC000_0005] {
            let game = quiet("cmd.exe", &["/c", &format!("exit {}", code as i32)]);
            assert_eq!(toml_start::follow(game, &Start::default(), &|_| {}), Ok(Some(code)));
        }
    }

    /// `virage::run` gets the package first, and Cancel may be asked meanwhile.
    #[test]
    fn a_cancel_from_before_the_start_starts_nothing() {
        let _one = engine::CANCEL_TESTS.lock().unwrap_or_else(|e| e.into_inner());
        let (s, cfg) = ready("virage-cancelled");
        for engine in [native::CLASSIC, native::NATIVE] {
            engine::cancel();
            // (The programs here are no programs: a start would end in another error.)
            let came = run(&s.0, &cfg, &pc(), &request(engine, "series-s"), Path::new("VIrage.asi"), "ab", &s.0.root.join(engine), &|_| {});
            assert_eq!(came, Err("cancelled".into()));
            assert!(!engine::cancelled(), "it is not left for the next one");
        }
        assert_eq!(std::fs::read_dir(s.0.logs()).unwrap().count(), 0, "no log: nothing was started");
    }

    #[test]
    fn cancel_ends_the_game_too() {
        let _one = engine::CANCEL_TESTS.lock().unwrap_or_else(|e| e.into_inner());
        let s = Scratch::new("virage-cancel");
        let progress = s.0.root.join("progress.json");
        for (phase, came) in [("prewarm", Err("cancelled".to_string())), ("window_ready", Ok(None))] {
            let game = quiet("ping.exe", &["-n", "60", "127.0.0.1"]);
            let id = game.id();
            home::write_atomic(&progress, format!(r#"{{"phase":"{phase}","pid":0}}"#).as_bytes()).unwrap();
            let _ = engine::cancelled();
            engine::cancel();
            assert_eq!(toml_start::follow(game, &Start { progress: progress.clone(), ..Start::default() }, &|_| {}), came);
            assert!(!engine::processes().iter().any(|p| p.id == id && p.name == "ping.exe"));
        }
    }

    /// The real game, for whoever has it: `SUSPECT_TEST_VIRAGE` is `<engine>|<console>|<module>|<session>`, in the home of
    /// this environment's LOCALAPPDATA. `SUSPECT_TEST_VIRAGE_SHA256`: another hash than the module's. With `|<seconds>` after it, Cancel is asked so long after the game is there.
    #[test]
    #[ignore = "starts the game"]
    fn a_real_run() {
        let asked = std::env::var("SUSPECT_TEST_VIRAGE").unwrap();
        let word: Vec<&str> = asked.split('|').collect();
        let engine = if word[0] == native::NATIVE { native::NATIVE } else { native::CLASSIC };
        let console = if word[1] == "series-s" { "series-s" } else { "series-x" };
        let home = Home::find().unwrap();
        let (module, session) = (Path::new(word[2]), Path::new(word[3]));
        std::fs::create_dir_all(session).unwrap();
        let sum = std::env::var("SUSPECT_TEST_VIRAGE_SHA256").unwrap_or_else(|_| crate::update::sha256_file(module).unwrap());
        let cancel = word.get(4).map(|s| std::time::Duration::from_secs(s.parse().unwrap()));
        let say = |p: Progress| {
            println!("{} {} {} {}/{}", p.state, p.engine, p.stage, p.done, p.total);
            if let Some(after) = cancel.filter(|_| p.state == "running") {
                std::thread::spawn(move || {
                    std::thread::sleep(after);
                    engine::cancel();
                });
            }
        };
        println!("{:?}", run(&home, &Config::load(&home), &crate::gpu::read(), &request(engine, console), module, &sum, session, &say));
    }
}
