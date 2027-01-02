// SPDX-License-Identifier: GPL-3.0-or-later
//! VIctory Suspect's launcher: the window's commands. Each is a thin layer over
//! the modules; the same start is used by the window, by `--play` and by the benchmarks.

mod addons;
mod agree;
mod bench;
mod boost;
mod cachesize;
mod carry;
mod checks;
mod component;
mod cli;
mod dialect;
mod discord;
mod elsewhere;
mod engine;
mod frametimes;
mod fsr4xyz;
mod optiscaler;
mod gpu;
mod home;
mod logscan;
mod mods;
mod music;
mod native;
mod native_keys;
mod native_settings;
mod nvfiles;
mod old_keys;
mod options;
mod poweroff;
mod rate;
mod redact;
mod report;
mod saves;
mod screen;
mod selfupdate;
mod startup;
mod sessions;
mod settings;
mod shortcut;
mod storage;
mod toml_start;
mod tools;
#[cfg(test)]
mod uiacl;
mod unlocker;
mod update;
mod virage;
mod virage_run;
mod vram;

use dialect::Dialect;
use engine::{Extra, Progress};
use gpu::Pc;
use home::{Config, Home};
use serde::Serialize;
use std::path::{Path, PathBuf};
use std::sync::{Mutex, OnceLock};
use suspect_settings_core::pipeline::SystemCaps;
use suspect_settings_core::toml::UnifiedDoc;
use tauri::{AppHandle, Emitter, Manager};

pub const VERSION: &str = env!("CARGO_PKG_VERSION");
/// The version as it is shown: [`VERSION`] is the same one as tools order it.
pub const LABEL: &str = concat!("v", env!("CARGO_PKG_VERSION"));
const COFFEE: &str = "https://buymeacoffee.com/dksuspect";

type Answer<T> = Result<T, String>;

static PC: Mutex<Option<Pc>> = Mutex::new(None);
/// The last manifest that passed every check, in this run of the launcher.
static MANIFEST: Mutex<Option<update::Manifest>> = Mutex::new(None);
static UPDATE_ACTION: tokio::sync::Mutex<()> = tokio::sync::Mutex::const_new(());

fn held<T>(m: &Mutex<T>) -> std::sync::MutexGuard<'_, T> {
    m.lock().unwrap_or_else(|e| e.into_inner())
}

/// `engine::driver_profile_set`; once it is there it is not asked again in this run.
fn profile_set(exe: &Path) -> Option<bool> {
    static SET: Mutex<Option<PathBuf>> = Mutex::new(None);
    if held(&SET).as_deref() == Some(exe) {
        return Some(true);
    }
    let set = engine::driver_profile_set(exe);
    if set == Some(true) {
        *held(&SET) = Some(exe.to_path_buf());
    }
    set
}

/// The PC's facts; read once, and again when asked.
fn pc(again: bool) -> Pc {
    let mut kept = held(&PC);
    if again || kept.is_none() {
        *kept = Some(gpu::read());
    }
    kept.clone().unwrap_or_default()
}

/// How many of the window's requests are being worked on: the PC is not turned off in the middle of one (`poweroff.rs`).
static WORKING: std::sync::atomic::AtomicUsize = std::sync::atomic::AtomicUsize::new(0);

struct Working;
impl Working {
    fn begin() -> Working {
        WORKING.fetch_add(1, std::sync::atomic::Ordering::SeqCst);
        Working
    }
}
impl Drop for Working {
    fn drop(&mut self) {
        WORKING.fetch_sub(1, std::sync::atomic::Ordering::SeqCst);
    }
}

/// Runs blocking work off the window's thread.
async fn off<T: Send + 'static>(f: impl FnOnce() -> Answer<T> + Send + 'static) -> Answer<T> {
    let working = Working::begin();
    tauri::async_runtime::spawn_blocking(move || {
        let _working = working;
        f()
    })
    .await
    .map_err(|e| e.to_string())?
}

// ---- state ----

#[derive(Serialize)]
struct ExperimentRow {
    key: &'static str,
    values: &'static [&'static str],
    aim: &'static str,
    since: &'static str,
}

#[derive(Serialize)]
struct ProfileRow {
    key: &'static str,
    set: std::collections::BTreeMap<&'static str, &'static str>,
}

/// An earlier launcher under the other name beside this one (`selfupdate::twin`).
#[derive(Serialize)]
struct Twin {
    name: String,
    version: String,
}

#[derive(Serialize)]
struct Boot {
    version: &'static str,
    label: &'static str,
    home: String,
    /// Why the data folder in use is not `%LOCALAPPDATA%\Suspect`, for the Folders page: "" when it is, else "env",
    /// "chosen", "link", "radio", "other_launcher", "game_running", "launcher_inside", "locked:<Windows' error>", "both_exist",
    /// "both_data" or "look" (`home/place.rs`).
    home_why: String,
    /// What the window says of the data folder when it opens: "", "moved", "old_again", "old_other", "both_exist",
    /// "both_data", "launcher_inside" or "radio".
    home_notice: &'static str,
    /// The folder that notice is about (with "radio", the one with its installer), which `open_folder("home_other")` opens; "" without one.
    home_other: String,
    /// Nothing is in the data folder yet: the player may choose another one (`home_choose`).
    home_fresh: bool,
    /// This program's file name.
    launcher_file: String,
    /// It still has its name of before 3.0.0 and can be given the one a new install has (`launcher_rename`).
    launcher_rename: bool,
    /// Which `launcher_twin_replace` replaces with this version.
    launcher_twin: Option<Twin>,
    windows_lang: String,
    config: Config,
    pc: Pc,
    tier: u32,
    effective_tier: u32,
    suggestion: vram::Suggestion,
    options: Vec<options::Listed>,
    pictures: &'static [&'static str],
    experiments: Vec<ExperimentRow>,
    /// The performance profiles (`engine::PROFILES`): a name and the switches it sets, for the performance page
    /// and the benchmark page's sides.
    profiles: Vec<ProfileRow>,
    engines: Vec<engine::Installed>,
    /// The engine this launcher can download, while it is not installed.
    engine_online: Option<update::Release>,
    chosen: String,
    /// The settings file of the engine chosen: "suspect.toml" (the settings pages are `settings_view`), or
    /// "settings.ini" (`options`, `experiments`, `vram` and the rest of here), or "" without an engine.
    settings_file: &'static str,
    prepared: bool,
    /// How much of what a later engine makes at its first start is there (`toml_start::ready::standing`): "none",
    /// "partly" or "".
    shaders: &'static str,
    /// The same of Native, and whether it can make them without the game (`native::standing`); `None`: it cannot.
    native_prepare: Option<native::Standing>,
    /// Whether the engine chosen says at the end of a preparation that everything was saved
    /// (`toml_start::ready::says_whole`). The PC is turned off after no other.
    says_whole: bool,
    /// The automatic frame generator of the engine chosen is its own (MVFG) where NVIDIA's cannot run, not FSR
    /// (`settings::own_generator`).
    own_generator: bool,
    game_ok: bool,
    busy: bool,
    running: &'static str,
    nvidia_files: Option<nvfiles::State>,
    /// NVIDIA's DLSS 5 model is beside the engine chosen (its signature is the engine's to check).
    neural_model: bool,
    /// The openNR build of it, for RTX 20 to 40, is where a later engine looks.
    open_neural: bool,
    /// AMD's FidelityFX runtime (`fsr\`) is in the engine chosen: what generates the frames where
    /// NVIDIA's generation is not there.
    fsr_runtime: bool,
    xess_sr: bool,
    xess_fg: bool,
    fsr4xyz_available: bool,
    optiscaler: Option<optiscaler::Selection>,
    /// The player's own MFG Unlocker, when one is chosen (`unlocker.rs`).
    mfg_unlocker: Option<unlocker::Unlocker>,
    /// The screen's shape and what each Ultrawide choice does at the next start.
    screen: screen::Screen,
    /// What the game's own file holds for the rows left "as in the game".
    in_game: agree::InGame,
    /// The add-ons whose own package is in the game folder (no licence is checked).
    addons: Vec<addons::Found>,
    /// The ones on for Native.
    native_addons: Vec<&'static str>,
    /// Discord shows Native (`native::discord_on`).
    native_discord: bool,
    mods: mods::State,
    /// The last session ended in a crash or a lost device.
    last_bad: Option<sessions::Session>,
    /// When the engine last kept settings it played well with.
    stable: Option<u64>,
    updates_configured: bool,
    update_failed: Option<String>,
    cache: String,
    backups: String,
    /// What a desktop shortcut or Steam runs to start without the window (`shortcut.rs`).
    quick_command: String,
    /// The window draws its light alternative ([`ui_light`]).
    ui_light: bool,
}

/// Whether the window draws its light alternative: as the player chose (`Config::ui_quality`), else ("auto") on a PC
/// without a card of its own that Direct3D 12 runs on, where the graphics in the processor, or none, draw the window.
/// A guess by what the PC says of itself, measured on no such PC: the window still goes by its own frames.
fn ui_light(cfg: &Config, pc: &Pc) -> bool {
    match cfg.ui_quality.as_str() {
        "full" => false,
        "light" => true,
        _ => !pc.card.iter().chain(&pc.native_card).chain(&pc.others).any(|c| !c.integrated && c.feature_level_12),
    }
}

#[test]
fn the_window_draws_light_on_a_modest_pc_unless_the_player_says() {
    let card = |integrated, feature_level_12| gpu::Card { integrated, feature_level_12, ..Default::default() };
    let light = |quality: &str, pc: &Pc| ui_light(&Config { ui_quality: quality.into(), ..Config::default() }, pc);
    let desktop = Pc { card: Some(card(false, true)), native_card: Some(card(false, true)), ..Pc::default() };
    let radeon = Pc { native_card: Some(card(false, true)), ..Pc::default() };
    let laptop = Pc { card: Some(card(false, true)), others: vec![card(true, true)], hybrid: true, ..Pc::default() };
    let in_the_processor = Pc { native_card: Some(card(true, true)), ..Pc::default() };
    let before_direct3d_12 = Pc { others: vec![card(false, false)], ..Pc::default() };
    for (pc, modest) in [(&desktop, false), (&radeon, false), (&laptop, false), (&in_the_processor, true), (&before_direct3d_12, true), (&Pc::default(), true)] {
        assert_eq!(light("auto", pc), modest, "{:?} {:?} {:?}", pc.card, pc.native_card, pc.others);
        // The player's word is over the PC's, and a word that is none of the three leaves it to the PC.
        assert_eq!((light("full", pc), light("light", pc), light("", pc), light("ultra", pc)), (false, true, modest, modest));
    }
}

fn backups_dir(cfg: &Config) -> PathBuf {
    let own = Path::new(&cfg.backups_dir);
    if own.is_absolute() {
        own.to_path_buf()
    } else {
        storage::default_backups().unwrap_or_default()
    }
}

/// The output size the recommendation goes by: the one chosen, else the screen's (`None`).
fn suggested_size(home: &Home, cfg: &Config) -> Option<String> {
    if engine::chosen(home, cfg).is_some_and(|c| dialect::of(&c) == Dialect::Toml) {
        return engine::start_size(home, cfg).map(|(size, _)| size);
    }
    cfg.options.get(options::RESOLUTION).cloned()
}

fn boot_now(again: bool) -> Answer<Boot> {
    let home = Home::find()?;
    let config = agree::settled(&home);
    let pc = pc(again);
    let card = pc.card.clone().unwrap_or_default();
    let effective = vram::effective_tier(card.vram_mb, card.budget_mb);
    let chosen = engine::chosen(&home, &config);
    let start = engine::plan(&home, &config, &pc, &Extra::default()).ok();
    let last = sessions::load(&home).pop().filter(|s| matches!(s.outcome.as_str(), "crash" | "gpu"));
    let toml = chosen.as_ref().is_some_and(|c| dialect::of(c) == Dialect::Toml);
    let (place, program) = (home::note(), std::env::current_exe().ok());
    Ok(Boot {
        version: VERSION,
        label: LABEL,
        home: home.root.display().to_string(),
        home_why: place.why,
        home_notice: place.notice,
        home_other: place.other,
        home_fresh: home::fresh(),
        launcher_file: program.as_deref().and_then(Path::file_name).map(|name| name.to_string_lossy().into_owned()).unwrap_or_default(),
        launcher_rename: program.as_deref().is_some_and(selfupdate::renamable),
        launcher_twin: program.as_deref().and_then(|own| selfupdate::twin(own, VERSION, &selfupdate::version_of))
            .map(|(file, version)| Twin { name: file.file_name().unwrap_or_default().to_string_lossy().into_owned(), version }),
        windows_lang: windows_lang().into(),
        tier: vram::tier(card.vram_mb),
        effective_tier: effective,
        suggestion: vram::suggestion(&pc, suggested_size(&home, &config).as_deref()),
        options: options::listed(&pc.features, unlocker::set(&config.mfg_unlocker)),
        settings_file: if toml { dialect::TOML } else if chosen.is_some() { dialect::INI } else { "" },
        pictures: options::PICTURES,
        experiments: engine::EXPERIMENTS.iter().map(|e| ExperimentRow { key: e.key, values: e.values, aim: e.aim, since: e.since }).collect(),
        profiles: engine::PROFILES.iter().map(|&(key, set)| ProfileRow { key, set: set.iter().copied().collect() }).collect(),
        engine_online: update::own_engine().filter(|r| component::offer_pinned(r, &engine::installed(&home))),
        engines: engine::installed(&home),
        prepared: start.as_ref().is_some_and(engine::prepared),
        shaders: start.as_ref().filter(|s| s.dialect == Dialect::Toml).map_or("", toml_start::ready::standing),
        native_prepare: native::standing(&home, &pc),
        says_whole: chosen.as_ref().is_some_and(|c| toml_start::ready::says_whole(&c.version)),
        own_generator: toml && chosen.as_ref().is_some_and(|c| settings::own_generator(&c.version)),
        game_ok: config.game_ok(),
        busy: engine::busy(),
        running: engine::running_game(),
        nvidia_files: chosen.as_ref().map(|c| nvfiles::state(&home.versions().join(&c.tag))),
        neural_model: chosen.as_ref().is_some_and(|c| nvfiles::neural_model(&home.versions().join(&c.tag))),
        open_neural: chosen.as_ref().is_some_and(|c| nvfiles::open_model(&home.versions().join(&c.tag))),
        xess_sr: chosen.as_ref().is_some_and(|c| home.versions().join(&c.tag).join("xess/libxess.dll").is_file()),
        xess_fg: chosen.as_ref().is_some_and(|c| {
            let path = home.versions().join(&c.tag).join("xess");
            path.join("libxess_fg.dll").is_file() && path.join("libxell.dll").is_file()
        }),
        fsr_runtime: chosen.as_ref().is_some_and(|c| engine::fsr_runtime(&home.versions().join(&c.tag))),
        optiscaler: chosen.as_ref().and_then(|c| optiscaler::selection(&home.versions().join(&c.tag), &c.tag)),
        fsr4xyz_available: start.as_ref().is_some_and(|s| s.fsr4xyz)
            || chosen.as_ref().is_some_and(|c| fsr4xyz::available(&home.versions().join(&c.tag))),
        mfg_unlocker: unlocker::look(&config.mfg_unlocker),
        screen: screen::screen(pc.width, pc.height, engine::start_size(&home, &config)),
        in_game: agree::in_game(&home, &config),
        addons: addons::look(Path::new(&config.game_dir)),
        native_addons: native::addons_on(&home, &config),
        native_discord: native::discord_on(&home, &config),
        mods: mods::state(&home, chosen.as_ref().map(|c| home.versions().join(&c.tag)).as_deref(), home::local_app_data().ok().as_deref()),
        chosen: chosen.map(|c| c.tag).unwrap_or_default(),
        last_bad: last,
        stable: if toml { settings::stable_since(&home) } else { agree::stable_since(&home) },
        updates_configured: update::configured(),
        update_failed: selfupdate::failed_version(&home.launcher()),
        cache: home.chosen_cache(&config).display().to_string(),
        backups: backups_dir(&config).display().to_string(),
        quick_command: std::env::current_exe().map(|e| shortcut::command(&e)).unwrap_or_default(),
        ui_light: ui_light(&config, &pc),
        config,
        pc,
    })
}

const UI_LANGUAGES: [&str; 13] = [
    "en", "es", "fr", "pt", "ru", "de", "ro", "ar", "it", "tr", "pl", "zh", "ja",
];

fn ui_language(locale: &str) -> Option<&'static str> {
    let short = locale.split(['-', '_']).next()?;
    UI_LANGUAGES.iter().copied().find(|code| code.eq_ignore_ascii_case(short))
}

#[test]
fn launcher_locales() {
    for code in UI_LANGUAGES {
        assert_eq!(ui_language(code), Some(code));
    }
    assert_eq!(ui_language("zh-Hans-CN"), Some("zh"));
    assert_eq!(ui_language("PT_br"), Some("pt"));
    assert_eq!(ui_language("ar-SA"), Some("ar"));
    assert_eq!(ui_language(""), None);
    assert_eq!(ui_language("unknown"), None);
}

fn windows_lang() -> &'static str {
    use windows::Win32::System::Registry::HKEY_CURRENT_USER;
    gpu::reg_string(HKEY_CURRENT_USER, r"Control Panel\International", "LocaleName")
        .as_deref()
        .and_then(ui_language)
        .unwrap_or("en")
}

#[tauri::command]
async fn boot(again: bool) -> Answer<Boot> {
    off(move || boot_now(again)).await
}

/// Keeps the settings the window changed; unknown options and switches are left out.
#[tauri::command]
async fn save_config(mut config: Config) -> Answer<Config> {
    off(move || {
        let home = Home::find()?;
        let old = Config::load(&home);
        config.options.retain(|k, v| options::known(k, v));
        config.experiments.retain(|k, v| engine::experiment_ok(k, v));
        if !config.lang.is_empty() && !UI_LANGUAGES.contains(&config.lang.as_str()) {
            config.lang = old.lang.clone();
        }
        if config.channel != "experimental" {
            config.channel = "stable".into();
        }
        if !["full", "light"].contains(&config.ui_quality.as_str()) {
            config.ui_quality = "auto".into();
        }
        if !["keys", "pad"].contains(&config.native_controls.as_str()) {
            config.native_controls.clear();
        }
        // The MFG Unlocker has its own two commands (`tools::mfg`).
        config.mfg_unlocker = old.mfg_unlocker.clone();
        // The engine has its own command (`set_engine`): a window that has not heard of the change does not undo it.
        config.engine = old.engine.clone();
        config.save(&home)?;
        Ok(config)
    })
    .await
}

#[tauri::command]
async fn set_game(path: String) -> Answer<String> {
    off(move || {
        let home = Home::find()?;
        let dir = home::game_folder_in(Path::new(&path)).ok_or("no_game")?;
        let mut cfg = Config::load(&home);
        cfg.game_dir = dir.display().to_string();
        cfg.save(&home)?;
        Ok(cfg.game_dir)
    })
    .await
}

#[tauri::command]
async fn get_checks() -> Answer<Vec<checks::Check>> {
    off(|| {
        let home = Home::find()?;
        let cfg = Config::load(&home);
        let pc = pc(true);
        let chosen = engine::chosen(&home, &cfg);
        let start = engine::plan(&home, &cfg, &pc, &Extra::default()).ok();
        let exe = chosen.as_ref().map(|c| home::engine_exe(&home.versions().join(&c.tag)));
        // NVIDIA's files and the driver's profile are Classic's matters.
        let native = native::active(&home, &cfg, &pc) == native::NATIVE;
        let checked = |f: &checks::Facts| checks::checks_for(f, native);
        Ok(checked(&checks::Facts {
            driver_profile: exe.filter(|_| !native && pc.features.verdict == "ok").and_then(|e| profile_set(&e)),
            pc: &pc,
            running: engine::running_game(),
            game_dir: &cfg.game_dir,
            engine: chosen.as_ref(),
            prepared: start.as_ref().filter(|s| s.dialect != Dialect::Toml).map(engine::prepared),
            free_disk_gb: gpu::free_gb(&home.chosen_cache(&cfg)),
            nvidia_missing: chosen.as_ref().filter(|_| !native).map_or(0, |c| nvfiles::state(&home.versions().join(&c.tag)).missing.len()),
        }))
    })
    .await
}

// ---- play ----

/// Puts a start together with NVIDIA's files in their place first: a version that has none of the files yet gets
/// those another one has, whatever way it was installed. An engine with `suspect.toml` finds that file there, with
/// the earlier choices the first time (`carry.rs`).
pub(crate) fn planned(home: &Home, cfg: &Config, pc: &gpu::Pc, extra: &Extra) -> Answer<engine::Start> {
    if let Some(version) = engine::chosen(home, cfg) {
        let root = home.versions().join(&version.tag);
        let arch = pc.card.as_ref().map(|c| c.arch).unwrap_or_default();
        nvfiles::share(home, &root, arch);
        if dialect::of(&version) == Dialect::Toml {
            // Without its model DLSS 5 stays off, as the settings page says: no reason not to play.
            let _ = nvfiles::place_model(&root);
            carry::settle(home, cfg, arch)?;
        }
    }
    // Our running game holds the files of `mods`, and no start goes on beside it. One at a time with the buttons of the
    // Mods page.
    if !extra.safe && !extra.clean && engine::running_game() != "suspect" {
        // (Not while another launcher changes them or starts a game: the next start does it.)
        if let (Ok(_busy), Ok(_mods)) = (engine::Busy::take(), mods::hold(home, true)) {
            mods::settle(home);
        }
    }
    engine::plan(home, cfg, pc, extra)
}

/// One whole run: start, wait, read and note. Used by the window, the command line and the
/// benchmarks alike.
fn card_ok(pc: &Pc) -> Answer<()> {
    match pc.features.verdict {
        "ok" => Ok(()),
        "no_nvidia" => Err("no_nvidia".into()),
        _ => Err("gpu_old".into()),
    }
}

pub(crate) fn run_once(home: &Home, cfg: &Config, extra: &Extra, say: &dyn Fn(Progress)) -> Answer<sessions::Session> {
    let pc = pc(true);
    // A benchmark's sides are versions of Classic; any other start is of the engine chosen.
    if extra.exe_sha256.is_empty() && native::active(home, cfg, &pc) == native::NATIVE {
        return native::run(home, cfg, &pc, extra, say);
    }
    card_ok(&pc)?;
    let start = planned(home, cfg, &pc, extra)?;
    // Native may still be making pipelines behind its last game: not beside Classic's, on the same card.
    native::stop_later(home);
    let ended = engine::play(home, cfg, &pc, &start, say)?;
    sessions::record(home, &start, &ended, &pc, &extra.label)
}

/// Plays the next run of a benchmark plan and notes it.
pub(crate) fn run_bench(home: &Home, cfg: &Config, id: u64, say: &dyn Fn(Progress)) -> Answer<sessions::Session> {
    let mut plan = bench::load(home, id)?;
    let run = bench::next(&plan).ok_or("bench_done")?;
    // A plan made before its sides were fixed to a build is fixed now, before its run.
    if bench::pin(home, cfg, &mut plan)? {
        bench::save(home, &plan)?;
    }
    let extra = bench::extra(home, &plan, run);
    let mut cfg = cfg.clone();
    // The numbers come from the frame times file.
    cfg.measure = true;
    // Exactly the build the side was fixed to: `engine::plan` refuses another.
    cfg.selected = plan.variants[plan.runs[run].side].tag.clone();
    cfg.engine = native::CLASSIC.into();
    let session = run_once(home, &cfg, &extra, say);
    if let Some(own) = extra.cache.as_ref().and_then(|c| c.parent()).filter(|p| p.parent() == Some(home.bench().as_path())) {
        let _ = std::fs::remove_dir_all(own);
    }
    let session = session?;
    bench::finish(home, &mut plan, run, &session);
    bench::save(home, &plan)?;
    Ok(session)
}

fn start_thread(app: AppHandle, work: impl FnOnce(&dyn Fn(Progress)) -> Answer<Option<sessions::Session>> + Send + 'static) {
    std::thread::spawn(move || {
        // Which engine this start is of, as its own messages say; the last one is ours and says the same.
        let of = std::cell::Cell::new(native::CLASSIC);
        let say = |mut p: Progress| {
            if p.engine.is_empty() {
                p.engine = of.get();
            }
            of.set(p.engine);
            if p.state == "running" {
                if let (Ok(home), Some(w)) = (Home::find(), app.get_webview_window("main")) {
                    if Config::load(&home).close_to_game {
                        let _ = w.minimize();
                    }
                }
            }
            let running = p.state == "running";
            let _ = app.emit("engine", p);
            if running && boost::on() {
                startup::rest(&app);
            }
        };
        let end = work(&say);
        // Before the first word of the end: a page that is suspended hears nothing.
        startup::wake(&app);
        let end = match end {
            Ok(Some(s)) => {
                let _ = app.emit("session", &s);
                Progress { state: "ended", message: s.outcome, ..Progress::default() }
            }
            Ok(None) => Progress { state: "ended", ..Progress::default() },
            Err(e) if e == "cancelled" => Progress { state: "cancelled", ..Progress::default() },
            Err(e) => Progress { state: "failed", message: e, ..Progress::default() },
        };
        say(end);
        // Native makes the rest of its pipelines once the game is closed: said, and that it is over.
        if of.get() == native::NATIVE {
            if let Ok(home) = Home::find() {
                std::thread::sleep(std::time::Duration::from_secs(15));
                if !engine::busy() && native::compiling(&home) {
                    say(Progress { state: "compiling", ..Progress::default() });
                    while native::compiling(&home) {
                        std::thread::sleep(std::time::Duration::from_secs(2));
                    }
                    // (A start made meanwhile says its own states, and clears this one first.)
                    if !engine::busy() {
                        say(Progress { state: "compiled", ..Progress::default() });
                    }
                }
            }
        }
    });
}

/// A start of the player's own, with Suspect Boost around it where they turned it on. Neither a benchmark nor VIrage's
/// passes come through here: they measure the PC as it is.
pub(crate) fn run_boosted(home: &Home, cfg: &Config, extra: &Extra, say: &dyn Fn(Progress), tell: &dyn Fn(&boost::Outcome)) -> Answer<sessions::Session> {
    let pc = pc(false);
    let ready = || {
        let fine = match native::active(home, cfg, &pc) {
            native::NATIVE => native::verdict(&pc) == "ok" && native::plan(home, cfg, &pc).is_ok(),
            _ => card_ok(&pc).is_ok() && engine::plan(home, cfg, &pc, extra).is_ok(),
        };
        fine && !mods::held(home)
    };
    boost::around(home, cfg, &pc, ready, say, tell, || run_once(home, cfg, extra, say))
}

/// Whether a start would first run the shader preparation (`--play` without a console asks). What Native has to make after its first start
/// only Native knows: that start is shown once it says so (`cli.rs`).
pub(crate) fn needs_preparation(home: &Home, cfg: &Config, extra: &Extra) -> Answer<bool> {
    let pc = pc(true);
    if native::active(home, cfg, &pc) == native::NATIVE {
        return Ok(native::first_start(home));
    }
    card_ok(&pc)?;
    Ok(!engine::prepared(&engine::plan(home, cfg, &pc, extra)?))
}

/// A `--play` without a console that opened the window (`cli.rs`).
#[derive(Default)]
pub(crate) struct Quick {
    /// "prepare_first", or what stopped the start.
    pub why: String,
    /// What it was asked with, for the window to start it so.
    pub safe: bool,
    pub clean: bool,
    /// The start itself, where it goes on.
    pub going: Option<Going>,
}

/// A start that goes on in a thread of its own: what it said so far and says from here on, and how it ends.
pub(crate) struct Going {
    pub said: Vec<Progress>,
    pub more: std::sync::mpsc::Receiver<Progress>,
    pub end: std::thread::JoinHandle<Answer<sessions::Session>>,
}

static QUICK: Mutex<Option<Quick>> = Mutex::new(None);

/// `None`: the window opens and says why (`cli.rs`).
pub(crate) fn quick_window<T>(quick: Quick) -> Option<T> {
    *held(&QUICK) = Some(quick);
    None
}

/// Once: why a start from a desktop shortcut or Steam opened the window. From here on the page is told of one that goes on as of its own.
#[tauri::command]
fn quick_reason(app: AppHandle) -> Option<serde_json::Value> {
    let Quick { why, safe, clean, going } = held(&QUICK).take()?;
    let answer = serde_json::json!({ "why": why, "safe": safe, "clean": clean, "going": going.is_some() });
    if let Some(Going { mut said, more, end }) = going {
        said.extend(more.try_iter());
        // (The game was there before this window, which then does not stay in front of it.)
        if said.iter().any(|p| p.state == "running") && !end.is_finished() {
            let _ = app.get_webview_window("main").map(|w| w.minimize());
        }
        start_thread(app, move |say| {
            said.into_iter().chain(more).for_each(say);
            end.join().unwrap_or_else(|_| Err("start_failed".into())).map(Some)
        });
    }
    Some(answer)
}

fn desktop(app: &AppHandle) -> Answer<PathBuf> {
    app.path().desktop_dir().map_err(|_| "no_desktop".into())
}

fn launcher_exe() -> Answer<PathBuf> {
    std::env::current_exe().map_err(|_| "no_launcher".into())
}

#[derive(Serialize)]
struct ShortcutDone {
    /// "created", "there", "removed" or "absent".
    state: &'static str,
    name: String,
}

/// The name of the desktop shortcut that starts this launcher with `--play`, if there is one.
#[tauri::command]
async fn shortcut_look(app: AppHandle) -> Answer<Option<String>> {
    off(move || Ok(shortcut::look(&desktop(&app)?, &launcher_exe()?))).await
}

#[tauri::command]
async fn shortcut_make(app: AppHandle) -> Answer<ShortcutDone> {
    off(move || shortcut::make(&desktop(&app)?, &launcher_exe()?).map(|(made, name)| ShortcutDone { state: if made { "created" } else { "there" }, name })).await
}

#[tauri::command]
async fn shortcut_remove(app: AppHandle) -> Answer<ShortcutDone> {
    off(move || shortcut::remove(&desktop(&app)?, &launcher_exe()?).map(|gone| ShortcutDone { state: if gone.is_some() { "removed" } else { "absent" }, name: gone.unwrap_or_default() })).await
}

/// The two engines: which one a start takes, and whether each is there and runs here.
/// The two engines for the window, with whether a release of Native is there to install.
fn engines_of(home: &Home, cfg: &Config) -> native::Engines {
    let mut e = native::engines(home, cfg, &pc(false));
    let offered = native_offered(home, component::checked_manifest(home).ok().as_ref());
    e.native.offered = offered.is_some();
    // One way to the same program is enough: the update takes it from what is kept (`native_update`).
    if offered.is_some_and(|r| native::keeps(home, &r.sha256)) {
        e.native.before.clear();
    }
    e
}

#[tauri::command]
async fn get_engines() -> Answer<native::Engines> {
    off(|| {
        let home = Home::find()?;
        Ok(engines_of(&home, &Config::load(&home)))
    })
    .await
}

/// Chooses the engine of the next starts. Nothing of either engine is touched: each keeps its own files.
#[tauri::command]
async fn set_engine(engine: String) -> Answer<native::Engines> {
    off(move || {
        let home = Home::find()?;
        if ![native::NATIVE, native::CLASSIC].contains(&engine.as_str()) {
            return Err("unknown_engine".into());
        }
        if engine::busy() || !engine::running_game().is_empty() {
            return Err("running".into());
        }
        let mut cfg = Config::load(&home);
        cfg.engine = engine;
        cfg.save(&home)?;
        Ok(engines_of(&home, &cfg))
    })
    .await
}

/// NVIDIA's and AMD's files for Native: whether they are there, and (`what`: "dlss" or "fsr") the fetch the player asked for.
#[tauri::command]
async fn native_files() -> Answer<native::Files> {
    off(|| Ok(native::files(&Home::find()?, native::lent_arch(&pc(false)).unwrap_or_default()))).await
}

#[tauri::command]
async fn native_fetch(what: String) -> Answer<native::Files> {
    off(move || native::fetch(&Home::find()?, &what, native::lent_arch(&pc(false)).unwrap_or_default())).await
}

/// "Play now" while Suspect Native compiles its pipelines before the game (`stage` "native_pipelines"): the game begins
/// and the rest is made once it is closed. Nothing at any other time. Its Cancel is `cancel_prepare`.
#[tauri::command]
fn native_play_now() {
    native::play_now();
}

/// `safe`: once with gentle settings; `clean`: once without mods.
#[tauri::command]
fn play(app: AppHandle, safe: bool, clean: bool) -> Answer<()> {
    let home = Home::find()?;
    if engine::busy() {
        return Err("busy".into());
    }
    // A cancel of an earlier start is over; one from here on is this one's.
    engine::cancelled();
    let page = app.clone();
    start_thread(app, move |say| {
        let tell = |out: &boost::Outcome| drop(page.emit("boost", out));
        run_boosted(&home, &agree::settled(&home), &Extra { safe, clean, ..Extra::default() }, say, &tell).map(Some)
    });
    Ok(())
}

/// What Suspect Boost's page shows. `set`: what the player chose, kept first.
#[tauri::command]
async fn boost_look(set: Option<boost::Settings>) -> Answer<boost::View> {
    off(move || {
        let home = Home::find()?;
        if let Some(set) = set {
            boost::save(&home, &set)?;
        }
        Ok(boost::look(&home, &agree::settled(&home), &pc(false)))
    })
    .await
}

#[tauri::command]
async fn boost_free() -> Answer<boost::Outcome> {
    off(|| {
        let home = Home::find()?;
        boost::free_now(&home, &agree::settled(&home), &pc(false))
    })
    .await
}

/// "Play now" while PLAY waits for the memory.
#[tauri::command]
fn boost_play_now() {
    boost::play_now();
}

/// The last settings the engine played well with, in place of the present ones.
#[tauri::command]
async fn stable_restore() -> Answer<()> {
    off(|| {
        let home = Home::find()?;
        if engine::busy() || !engine::running_game().is_empty() {
            return Err("running".into());
        }
        let mut cfg = Config::load(&home);
        if engine::chosen(&home, &cfg).is_some_and(|c| dialect::of(&c) == Dialect::Toml) {
            return settings::back_to_stable(&home);
        }
        agree::back_to_stable(&home, &mut cfg)
    })
    .await
}

// ---- the settings of an engine with `suspect.toml` ----

/// The home and the player's own settings, when the engine chosen has its settings in `suspect.toml`: with
/// another one the file is not made yet, and what is chosen for that engine meanwhile still comes along.
fn toml_home() -> Answer<(Home, Config, PathBuf)> {
    let home = Home::find()?;
    let cfg = Config::load(&home);
    let version = engine::chosen(&home, &cfg).ok_or("no_engine")?;
    if dialect::of(&version) != Dialect::Toml {
        return Err("settings_other_engine".into());
    }
    let root = home.versions().join(version.tag);
    Ok((home, cfg, root))
}

pub(crate) fn settings_now() -> Answer<settings::View> {
    let (home, cfg, root) = toml_home()?;
    carry::settle(&home, &cfg, tools::arch())?;
    let doc = carry::document(&home, &cfg)?;
    let pc = pc(false);
    let effective = settings::effective(&root, &doc, &pc, unlocker::set(&cfg.mfg_unlocker));
    Ok(settings::view(&home, &doc, &effective, &pc))
}

/// Does one thing to the settings file and answers what the pages show after it.
pub(crate) fn settings_do(f: impl FnOnce(&Home) -> Answer<()>) -> Answer<settings::View> {
    let (home, cfg, _) = toml_home()?;
    carry::settle(&home, &cfg, tools::arch())?;
    f(&home)?;
    settings_now()
}

/// Every option with its words, default, value and when it applies, and the state of the file.
#[tauri::command]
async fn settings_view() -> Answer<settings::View> {
    off(settings_now).await
}

/// SUSPECT NATIVE's options: the lines of its own files. `changes` writes some first, `ps5` the PS5 Pro profile, `console`
/// a console by itself, `recommended` what suits this PC, `reset` has all of them at the game's own, and `undo` has them as they were before
/// the last of those two.
#[tauri::command]
async fn native_options() -> Answer<native_settings::View> {
    off(|| native_settings::view(&Home::find()?, &pc(false))).await
}

#[tauri::command]
async fn native_options_change(changes: Vec<native_settings::Change>) -> Answer<native_settings::View> {
    off(move || native_settings::change(&Home::find()?, &pc(false), &changes)).await
}

#[tauri::command]
async fn native_options_ps5() -> Answer<native_settings::View> {
    off(|| native_settings::ps5(&Home::find()?, &pc(false))).await
}

#[tauri::command]
async fn native_options_console(which: String) -> Answer<native_settings::View> {
    off(move || native_settings::console(&Home::find()?, &pc(false), &which)).await
}

#[tauri::command]
async fn native_options_recommended() -> Answer<native_settings::View> {
    off(|| native_settings::recommend(&Home::find()?, &pc(false))).await
}

#[tauri::command]
async fn native_options_reset() -> Answer<native_settings::View> {
    off(|| native_settings::reset(&Home::find()?, &pc(false))).await
}

#[tauri::command]
async fn native_options_undo() -> Answer<native_settings::View> {
    off(|| native_settings::undo_reset(&Home::find()?, &pc(false))).await
}

/// SUSPECT NATIVE's options in a file for another player, and what another's would change here (`native_options_change` does it).
#[tauri::command]
async fn native_share_save(path: String) -> Answer<()> {
    off(move || native_settings::share_save(&Home::find()?, &pc(false), Path::new(&path))).await
}

#[tauri::command]
async fn native_share_read(path: String) -> Answer<native_settings::Shared> {
    off(move || native_settings::share_read(&Home::find()?, &pc(false), Path::new(&path))).await
}

/// SUSPECT NATIVE's keys, which are in a file of their own. Native reads it again while the game is open, so they are changed then too.
#[tauri::command]
async fn native_keys() -> Answer<native_keys::View> {
    off(|| native_keys::view(&Home::find()?)).await
}

#[tauri::command]
async fn native_keys_change(changes: Vec<native_keys::Change>) -> Answer<native_keys::View> {
    off(move || native_keys::change(&Home::find()?, &changes)).await
}

#[tauri::command]
async fn native_keys_undo() -> Answer<native_keys::View> {
    off(|| native_keys::undo(&Home::find()?)).await
}

/// Classic's controls for the first page; nothing is written.
#[tauri::command]
async fn controls_look() -> Answer<carry::Controls> {
    off(|| toml_home().and_then(|(home, cfg, _)| carry::controls(&home, &cfg))).await
}

/// New words for options (without one: back to the default).
#[tauri::command]
async fn settings_change(changes: Vec<settings::Change>) -> Answer<settings::View> {
    off(move || settings_do(|home| settings::change_on(home, &changes, settings::card_memory(&pc(false))))).await
}

/// Options back to their default: `ids`, or with `every` all of them.
#[tauri::command]
async fn settings_reset(ids: Vec<String>, every: bool) -> Answer<settings::View> {
    off(move || settings_do(|home| settings::reset(home, &ids, every))).await
}

/// Takes back the last change made here; what F10 changed since stays.
#[tauri::command]
async fn settings_undo() -> Answer<settings::View> {
    off(|| settings_do(settings::undo)).await
}

/// The keys of 1.x in the place of the present ones, for the control setting the game has.
#[tauri::command]
async fn old_keys_bring(pad: old_keys::Pad) -> Answer<settings::View> {
    off(move || settings_do(|home| old_keys::bring(home, pad))).await
}

/// The window has shown what F10 changed.
#[tauri::command]
async fn settings_seen() -> Answer<settings::View> {
    off(|| settings_do(settings::seen)).await
}

/// A variable that wins over the options (`[overrides]`): set, emptied ("") or taken out (none).
#[tauri::command]
async fn settings_variable(name: String, value: Option<String>) -> Answer<settings::View> {
    off(move || settings_do(|home| settings::set_variable(home, &name, value.as_deref()))).await
}

#[tauri::command]
async fn preset_apply(name: String) -> Answer<settings::View> {
    off(move || settings_do(|home| settings::apply(home, &name, settings::card_memory(&pc(false))))).await
}

/// Writes the present options as the preset file `path`.
#[tauri::command]
async fn preset_export(name: String, path: String) -> Answer<()> {
    off(move || settings::export(&toml_home()?.0, &name, Path::new(&path))).await
}

/// Takes a preset file into the player's list; it is not applied.
#[tauri::command]
async fn preset_import(path: String) -> Answer<settings::ImportedPreset> {
    off(move || settings::import(&toml_home()?.0, Path::new(&path))).await
}

/// Keeps the present options in the player's list under a name.
#[tauri::command]
async fn preset_save(name: String) -> Answer<settings::ImportedPreset> {
    off(move || {
        let (home, cfg, _) = toml_home()?;
        carry::settle(&home, &cfg, tools::arch())?;
        settings::save_preset(&home, &name)
    })
    .await
}

#[tauri::command]
async fn preset_forget(name: String) -> Answer<settings::View> {
    off(move || settings_do(|home| settings::forget_preset(home, &name))).await
}

/// The present options as one short code (`settings::share`).
#[tauri::command]
async fn share_make() -> Answer<settings::share::Shared> {
    off(|| Ok(settings::share::make(&shared_here()?.1))).await
}

/// What the code in `text` would change here; nothing is written.
#[tauri::command]
async fn share_look(text: String) -> Answer<settings::share::Look> {
    off(move || shared_here().and_then(|(_, doc, caps)| settings::share::look(&doc, &text, &caps))).await
}

#[tauri::command]
async fn share_use(text: String) -> Answer<settings::View> {
    off(move || {
        let (home, _, caps) = shared_here()?;
        settings::share::take(&home, &text, &caps)?;
        settings_now()
    })
    .await
}

/// The other launchers found on this PC, and whether to offer them without being asked.
#[derive(Serialize)]
struct Elsewhere {
    found: Vec<elsewhere::Found>,
    offer: bool,
}

/// `asked`: the player is where they are listed. Otherwise nothing of theirs is looked at but to offer it.
#[tauri::command]
async fn import_find(asked: bool) -> Answer<Elsewhere> {
    off(move || {
        let (home, cfg, _) = toml_home()?;
        let offer = elsewhere::offered(&cfg, &carry::document(&home, &cfg)?);
        let found = if asked || offer { elsewhere::find(&elsewhere::roots(&cfg), &home, &cfg.game_dir, &pc(false)) } else { Vec::new() };
        Ok(Elsewhere { offer: offer && found.iter().any(|f| f.brings), found })
    })
    .await
}

/// What the settings in `path`, a folder or a file of another launcher, would change here; nothing is written.
#[tauri::command]
async fn import_look(path: String, ask: elsewhere::Ask) -> Answer<elsewhere::Look> {
    off(move || imported(&path, |place, here| elsewhere::look(place, &ask, here))).await
}

/// Brings them, as they were looked at (`stamp`).
#[tauri::command]
async fn import_use(path: String, ask: elsewhere::Ask, stamp: String) -> Answer<settings::View> {
    off(move || {
        if engine::busy() || !engine::running_game().is_empty() {
            return Err("settings_running".into());
        }
        imported(&path, |place, here| elsewhere::take(place, &ask, &stamp, here))?;
        settings_now()
    })
    .await
}

fn imported(path: &str, f: impl FnOnce(&elsewhere::Place, &elsewhere::Here) -> Answer<elsewhere::Look>) -> Answer<elsewhere::Look> {
    let (home, cfg, _) = toml_home()?;
    let place = elsewhere::what(Path::new(path), &home)?;
    carry::settle(&home, &cfg, tools::arch())?;
    let doc = carry::document(&home, &cfg)?;
    f(&place, &elsewhere::Here { home: &home, game_dir: &cfg.game_dir, doc: &doc, pc: &pc(false) })
}

/// The home, its options as they are now and what this PC can do.
fn shared_here() -> Answer<(Home, UnifiedDoc, SystemCaps)> {
    let (home, cfg, root) = toml_home()?;
    carry::settle(&home, &cfg, tools::arch())?;
    let doc = carry::document(&home, &cfg)?;
    let caps = settings::share::caps(&root, &doc, &pc(false), unlocker::set(&cfg.mfg_unlocker));
    Ok((home, doc, caps))
}

// ---- benchmarks ----

#[derive(Serialize)]
struct BenchView {
    plan: bench::Plan,
    next: Option<usize>,
    results: Vec<bench::Verdict>,
}

fn bench_view(plan: bench::Plan) -> BenchView {
    BenchView { next: bench::next(&plan), results: bench::results(&plan), plan }
}

#[tauri::command]
async fn bench_list() -> Answer<Vec<BenchView>> {
    off(|| Ok(bench::list(&Home::find()?).into_iter().map(bench_view).collect())).await
}

#[tauri::command]
async fn bench_new(plan: bench::Plan, rounds: usize) -> Answer<BenchView> {
    off(move || {
        let home = Home::find()?;
        let mut p = bench::make(plan, rounds)?;
        bench::pin(&home, &Config::load(&home), &mut p)?;
        bench::save(&home, &p)?;
        Ok(bench_view(p))
    })
    .await
}

#[tauri::command]
async fn bench_again(id: u64, run: usize) -> Answer<()> {
    off(move || {
        let home = Home::find()?;
        let mut p = bench::load(&home, id)?;
        bench::again(&mut p, run);
        bench::save(&home, &p)
    })
    .await
}

#[tauri::command]
async fn bench_remove(id: u64) -> Answer<()> {
    off(move || bench::remove(&Home::find()?, id)).await
}

#[tauri::command]
fn bench_run(app: AppHandle, id: u64) -> Answer<()> {
    let home = Home::find()?;
    if engine::busy() {
        return Err("busy".into());
    }
    start_thread(app, move |say| run_bench(&home, &agree::settled(&home), id, say).map(Some));
    Ok(())
}

// ---- VIrage ----

/// The runs of VIrage kept, newest first.
#[tauri::command]
async fn virage_list() -> Answer<Vec<virage::View>> {
    off(|| Ok(virage::list(&Home::find()?))).await
}

/// The run going on, for its progress; `None` without one.
#[tauri::command]
async fn virage_status() -> Answer<Option<virage::View>> {
    off(|| Ok(virage::running(&Home::find()?))).await
}

/// One run of VIrage with `engine` as `console`, of `kind` "quick", "reference" or "portwatch". The engine chosen for
/// Play is not touched.
#[tauri::command]
fn virage_run(app: AppHandle, engine: String, console: String, kind: String) -> Answer<()> {
    let home = Home::find()?;
    if engine::busy() {
        return Err("busy".into());
    }
    start_thread(app, move |say| virage::run(&home, &agree::settled(&home), &pc(true), &engine, &console, &kind, say).map(|()| None));
    Ok(())
}

#[tauri::command]
fn virage_cancel() {
    virage::cancel();
}

/// Copies one run's documents for PortWatch and opens the folder.
#[tauri::command]
async fn virage_export(id: String) -> Answer<virage::Exported> {
    off(move || {
        let done = virage::export(&Home::find()?, &id)?;
        // (The list is shown in any case.)
        let _ = tauri_plugin_opener::open_path(&done.folder, None::<&str>);
        Ok(done)
    })
    .await
}

/// VIrage's own HTML report of one pass, in the browser.
#[tauri::command]
async fn virage_report(id: String, pass: u32) -> Answer<()> {
    off(move || tauri_plugin_opener::open_path(virage::report(&Home::find()?, &id, pass)?, None::<&str>).map_err(|e| e.to_string())).await
}

// ---- sessions, diagnostics, reports ----

#[derive(Serialize)]
struct SessionView {
    #[serde(flatten)]
    session: sessions::Session,
    advice: Vec<&'static str>,
    vram_state: &'static str,
}

fn session_view(s: sessions::Session) -> SessionView {
    let m = &s.summary;
    let advice = vram::advice(m, vram::guarded(&s.engine, &s.settings), s.engine.starts_with("native-"));
    let vram_state = vram::state(m.vram_peak_mb, m.vram_budget_mb);
    SessionView { advice, vram_state, session: s }
}

/// Newest first.
#[tauri::command]
async fn session_list() -> Answer<Vec<SessionView>> {
    off(|| Ok(sessions::load(&Home::find()?).into_iter().rev().map(session_view).collect())).await
}

#[tauri::command]
async fn session_curve(id: u64) -> Answer<Vec<f64>> {
    off(move || {
        let home = Home::find()?;
        let s = sessions::load(&home).into_iter().find(|s| s.id == id).ok_or("no_session")?;
        if s.log.contains(['\\', '/']) {
            return Err("no_session".into());
        }
        let text = std::fs::read_to_string(home.logs().join(format!("{}.frames.txt", s.log))).map_err(|_| "no_frames")?;
        let (_, blocks) = frametimes::parse(&text);
        Ok(frametimes::curve(&frametimes::stretch(&blocks, 0.0, 0.0), 600))
    })
    .await
}

#[tauri::command]
async fn session_compare(a: u64, b: u64) -> Answer<sessions::Comparison> {
    off(move || {
        let all = sessions::load(&Home::find()?);
        let of = |id| all.iter().find(|s| s.id == id).ok_or("no_session");
        Ok(sessions::compare(of(a)?, of(b)?))
    })
    .await
}

#[tauri::command]
async fn session_forget(ids: Vec<u64>) -> Answer<()> {
    off(move || sessions::forget(&Home::find()?, &ids)).await
}

#[tauri::command]
async fn report_text(id: Option<u64>) -> Answer<String> {
    off(move || {
        let home = Home::find()?;
        let cfg = Config::load(&home);
        let all = sessions::load(&home);
        let s = id.map_or(all.last(), |id| all.iter().find(|s| s.id == id));
        Ok(report::text(VERSION, &pc(false), s, &report::secrets(&home, &cfg.game_dir)))
    })
    .await
}

#[derive(Serialize)]
struct ReportMade {
    path: String,
    dump: &'static str,
}

pub(crate) fn make_report(home: &Home, dump: bool) -> Answer<(PathBuf, report::DumpState)> {
    let cfg = Config::load(home);
    let pc = pc(false);
    let secrets = report::secrets(home, &cfg.game_dir);
    let title = storage::title_dir(&home.root);
    let mut shown = cfg.clone();
    (shown.game_dir, shown.backups_dir) = Default::default();
    let parts = report::Parts {
        summary: report::text(VERSION, &pc, sessions::load(home).last(), &secrets),
        pc: serde_json::to_string_pretty(&pc).map_err(|e| e.to_string())?,
        config: serde_json::to_string_pretty(&shown).map_err(|e| e.to_string())?,
        logs_dir: home.logs(),
        files: report_files(home),
        dump: dump.then(|| title.join("crash.dmp")),
    };
    report::write_with_dump(&home.reports(), &parts, &secrets, home::now())
}

/// The files of the home that go into a report beside the runs' logs, with their names in it.
pub(crate) fn report_files(home: &Home) -> Vec<(String, PathBuf)> {
    let title = storage::title_dir(&home.root);
    [("suspect.toml", settings::path(home)), ("settings-brought.json", home.launcher().join("settings-brought.json")), ("engine/first-build.json", home.logs().join("first-build.json")), ("engine/stalls.log", home.data().join("stalls.log")), ("settings.ini", title.join("settings.ini")), ("settings.stable.ini", title.join("settings.stable.ini")), ("engine/crashes.log", title.join("crashes.log")), ("mods/ViceHook.log", home.mods().join("ViceHook.log")), ("sessions.json", home.launcher().join("sessions.json"))]
        .map(|(name, path)| (name.to_string(), path))
        .into_iter()
        .chain(["settings.ini", "menu_style.ini", "crashes.log"].map(|f| (format!("native/{f}"), native::saves(home).saves.with_file_name(f))))
        .chain(agree::benchmarks(home, 4))
        .collect()
}

#[tauri::command]
async fn report_make(dump: bool) -> Answer<ReportMade> {
    off(move || make_report(&Home::find()?, dump).map(|(p, d)| ReportMade { path: p.display().to_string(), dump: d.code() })).await
}

#[derive(Serialize)]
struct LogTail {
    name: String,
    lines: Vec<String>,
}

/// The errors and warnings at the end of the newest run's log, without folders or names.
#[tauri::command]
async fn log_problems() -> Answer<Option<LogTail>> {
    off(|| {
        let home = Home::find()?;
        let newest = std::fs::read_dir(home.logs())
            .into_iter()
            .flatten()
            .flatten()
            .filter_map(|e| Some((e.metadata().ok()?.modified().ok()?, e.file_name().into_string().ok()?)))
            .filter(|(_, n)| report::RUN_LOGS.iter().any(|end| n.ends_with(end)))
            .max();
        let Some((_, name)) = newest else { return Ok(None) };
        let secrets = report::secrets(&home, &Config::load(&home).game_dir);
        let text = report::without_online(&report::end_of(&home.logs().join(&name)).unwrap_or_default());
        let found: Vec<&str> = text.lines().filter(|l| l.contains("ERROR") || l.contains("WARN") || l.contains("panick")).collect();
        let lines = found[found.len().saturating_sub(60)..].iter().map(|l| redact::sanitize(l, &secrets)).collect();
        Ok(Some(LogTail { name, lines }))
    })
    .await
}

// ---- versions and updates ----

#[derive(Serialize)]
struct UpdateView {
    manifest: update::Manifest,
    launcher_newer: bool,
    engine_newer: bool,
    engine_tag: Option<String>,
    /// Another program of Suspect Native than the one installed is published (or none is installed and one can be had).
    native_newer: bool,
    /// By tag, the engines of which it is known whether they go on with the player's shaders.
    shaders: std::collections::BTreeMap<String, bool>,
}

/// `known`: the list asked for before will do while it counts. After an install it says what else is newer, also when the
/// server does not answer a second time.
#[tauri::command]
async fn update_check(known: bool) -> Answer<UpdateView> {
    let _operation = UPDATE_ACTION.try_lock().map_err(|_| "busy")?;
    let home = Home::find()?;
    let cfg = Config::load(&home);
    let mut manifest = match component::checked_manifest(&home) {
        Ok(m) if known => m,
        _ => {
            *held(&MANIFEST) = None;
            update::fetch(&home, &cfg.channel).await?
        }
    };
    let launcher_newer = manifest.launcher.as_ref().is_some_and(|l| engine::version_key(&l.version) > engine::version_key(VERSION));
    let chosen = engine::chosen(&home, &cfg);
    let engine_tag = update::offered(&manifest, chosen.as_ref(), update::own_engine().as_ref()).map(|r| r.tag.clone());
    let cache = cachesize::toml_cache_in(&home.root);
    let shaders = manifest.engines.iter().filter(|_| chosen.is_some()).filter_map(|r| Some((r.tag.clone(), update::keeps_shaders(r, &cache)?))).collect();
    *held(&MANIFEST) = Some(manifest.clone());
    // The window names the one that would be fetched: the launcher's own while the list is behind it.
    let native = native_offered(&home, Some(&manifest));
    let native_newer = native.is_some();
    manifest.native = native.or(manifest.native);
    Ok(UpdateView { manifest, launcher_newer, engine_newer: engine_tag.is_some(), engine_tag, native_newer, shaders })
}

#[tauri::command]
async fn runtime_bytes(tag: String) -> Answer<u64> {
    off(move || {
        let home = Home::find()?;
        let release = component::checked_manifest(&home).ok()
            .and_then(|m| m.engines.into_iter().find(|r| r.tag == tag))
            .or_else(|| update::own_engine().filter(|r| r.tag == tag))
            .ok_or("no_release")?;
        Ok(update::runtime_bytes(&home, &release))
    }).await
}

#[derive(Serialize, Clone)]
struct Down {
    what: String,
    done: u64,
    total: u64,
    /// Bytes a second and the seconds left, by the last five seconds of this download (`rate.rs`); `None`: not yet.
    rate: Option<f64>,
    eta_s: Option<u64>,
}

/// The progress callback of a download: at most about ten messages a second.
fn teller(app: AppHandle, what: String) -> impl Fn(u64, u64) + Sync {
    use std::time::{Duration, Instant};
    let began = Instant::now();
    let last = Mutex::new((began, rate::Rate::new(Duration::from_secs(5), Duration::from_secs(1))));
    move |done, total| {
        let mut last = held(&last);
        if done >= total || last.0.elapsed().as_millis() > 100 {
            last.0 = Instant::now();
            last.1.look(began.elapsed(), done);
            let _ = app.emit("download", Down { what: what.clone(), done, total, rate: last.1.per_second(), eta_s: last.1.left(total) });
        }
    }
}

#[tauri::command]
async fn engine_install(app: AppHandle, tag: String) -> Answer<engine::Installed> {
    install_component(Home::find()?, Some(tag.clone()), false, &teller(app, tag)).await
}

#[tauri::command]
async fn engine_update(app: AppHandle, tag: String) -> Answer<()> {
    install_component(Home::find()?, Some(tag.clone()), true, &teller(app.clone(), tag)).await?;
    app.exit(0);
    Ok(())
}

#[tauri::command]
async fn engine_download(app: AppHandle) -> Answer<engine::Installed> {
    let tag = update::own_engine().map(|r| r.tag).unwrap_or_default();
    get_own_engine(&Home::find()?, &teller(app, format!("Suspect {tag}"))).await
}

async fn get_own_engine(home: &Home, say: &(dyn Fn(u64, u64) + Sync)) -> Answer<engine::Installed> {
    install_component(home.clone(), None, false, say).await
}

async fn install_component(home: Home, tag: Option<String>, restart: bool,
    say: &(dyn Fn(u64, u64) + Sync)) -> Answer<engine::Installed> {
    let _operation = UPDATE_ACTION.try_lock().map_err(|_| "busy")?;
    let _guard = component::reserve(&home)?;
    let cfg = Config::load(&home);
    let current = engine::chosen(&home, &cfg);
    let previous = current.as_ref().map(|i| i.tag.clone()).unwrap_or_else(|| cfg.selected.clone());
    let (release, manifest) = if let Some(tag) = tag {
        let m = component::checked_manifest(&home)?;
        let r = if restart {
            update::recommended(&m, current.as_ref()).filter(|r| r.tag == tag)
        } else {
            m.engines.iter().find(|r| r.tag == tag)
        }.cloned().ok_or("no_release")?;
        (r, Some(m))
    } else {
        let r = update::own_engine()
            .filter(|r| component::offer_pinned(r, &engine::installed(&home)))
            .ok_or("no_release")?;
        (r, None)
    };
    if !release.min_launcher.is_empty() && engine::version_key(&release.min_launcher) > engine::version_key(VERSION) {
        return Err("launcher_old".into());
    }
    let h = home.clone();
    let r = release.clone();
    let installed = off(move || component::matching_install(&h, &r)).await?;
    let file = if installed.is_none() {
        Some(update::engine_package(&home, &release, say).await?)
    } else {
        None
    };
    off(move || {
        let _hold_until_restarted = _guard;
        component::idle()?;
        let current = Config::load(&home);
        if current.selected != cfg.selected { return Err("manifest_changed".into()); }
        if let Some(m) = &manifest { update::current(&home, m, &current.channel)?; }
        let i = match installed {
            Some(i) => i,
            None => {
                let package = file.ok_or("no_release")?;
                let source = if manifest.is_some() { "signed" } else { "official" };
                let i = update::install_package(&home, &package, &release, source)?;
                package.cleanup();
                i
            }
        };
        component::check_install(&home, &i)?;
        component::idle()?;
        if restart {
            component::select_and_restart(&home, &previous, &i.tag, || component::restart_same(&home))?;
        } else {
            select_in(&home, &i.tag)?;
        }
        Ok(i)
    }).await
}

fn select_in(home: &Home, tag: &str) -> Answer<()> {
    if !engine::installed(home).iter().any(|i| i.tag == tag) {
        return Err("tag".into());
    }
    let mut cfg = Config::load(home);
    cfg.selected = tag.into();
    cfg.save(home)
}

/// Chooses the version to play; going back to an earlier one is the same thing.
#[tauri::command]
async fn engine_select(tag: String) -> Answer<()> {
    off(move || {
        let home = Home::find()?;
        let _guard = component::reserve(&home)?;
        select_in(&home, &tag)
    }).await
}

#[tauri::command]
async fn engine_add_local(path: String) -> Answer<engine::Installed> {
    off(move || {
        let home = Home::find()?;
        let _guard = component::reserve(&home)?;
        let i = update::install_local(&home, Path::new(&path))?;
        nvfiles::share(&home, &home.versions().join(&i.tag), tools::arch());
        select_in(&home, &i.tag)?;
        Ok(i)
    })
    .await
}

#[tauri::command]
async fn engine_remove(tag: String) -> Answer<()> {
    off(move || {
        let home = Home::find()?;
        let _guard = component::reserve(&home)?;
        // Suspect Native keeps NVIDIA's files this version has.
        native::lend(&home, &pc(false));
        update::remove_engine(&home, &tag)
    })
    .await
}

#[tauri::command]
fn cancel_download() {
    update::cancel();
}

/// The program of Suspect Native to fetch ([`native::offer`]).
fn native_offered(home: &Home, manifest: Option<&update::Manifest>) -> Option<update::Release> {
    native::offer(manifest.and_then(|m| m.native.clone()), update::own_native(), native::installed(home).as_ref())
}

/// Installs or updates Suspect Native by itself: Classic, the saved games and what Native made before stay as they are.
#[tauri::command]
async fn native_update(app: AppHandle) -> Answer<native::Engines> {
    let _operation = UPDATE_ACTION.try_lock().map_err(|_| "busy")?;
    let home = Home::find()?;
    let guard = component::reserve(&home)?;
    let m = component::checked_manifest(&home).ok();
    let r = native_offered(&home, m.as_ref()).ok_or("no_release")?;
    if !r.min_launcher.is_empty() && engine::version_key(&r.min_launcher) > engine::version_key(VERSION) {
        return Err("launcher_old".into());
    }
    // The player went back from it, and it was kept: nothing is downloaded, unless it came to harm.
    if native::keeps(&home, &r.sha256) {
        let there = home.clone();
        if let Ok(engines) = off(move || native::back(&there).map(|_| engines_of(&there, &Config::load(&there)))).await {
            return Ok(engines);
        }
    }
    // (Its program in the launcher's own folder is taken from there, as the engine's package is: nothing is downloaded then.)
    update::beside_launcher(&home, &r).await?;
    let file = update::download(&home, &r, &teller(app, "native".into())).await?;
    off(move || {
        let _guard = guard;
        component::idle()?;
        if let Some(m) = m.as_ref().filter(|m| m.native.is_some()) {
            update::current(&home, m, &Config::load(&home).channel)?;
        }
        native::install(&home, &file, &r.tag)?;
        let _ = std::fs::remove_file(&file);
        Ok(engines_of(&home, &Config::load(&home)))
    })
    .await
}

/// Puts the Suspect Native from before the last update there again (`native::back`), when the player asks. The newer one is offered as before.
#[tauri::command]
async fn native_back() -> Answer<native::Engines> {
    let _operation = UPDATE_ACTION.try_lock().map_err(|_| "busy")?;
    off(|| {
        let home = Home::find()?;
        let _guard = component::reserve(&home)?;
        native::back(&home)?;
        Ok(engines_of(&home, &Config::load(&home)))
    })
    .await
}

#[tauri::command]
async fn launcher_update(app: AppHandle) -> Answer<()> {
    let _operation = UPDATE_ACTION.try_lock().map_err(|_| "busy")?;
    let home = Home::find()?;
    let guard = component::reserve(&home)?;
    let m = component::checked_manifest(&home)?;
    let r = m.launcher.clone().ok_or("no_release")?;
    if engine::version_key(&r.version) <= engine::version_key(VERSION) {
        return Err("no_release".into());
    }
    let file = update::download(&home, &r, &teller(app.clone(), "launcher".into())).await?;
    off(move || {
        let _guard = guard;
        update::current(&home, &m, &Config::load(&home).channel)?;
        component::replace_launcher(&home, &r, &file)
    }).await?;
    app.exit(0);
    Ok(())
}

/// Puts this version in the place of the earlier launcher beside it (`Boot::launcher_twin`), when the player asks:
/// their shortcuts and Steam then start this one under either name. Never by itself.
#[tauri::command]
async fn launcher_twin_replace() -> Answer<()> {
    let _operation = UPDATE_ACTION.try_lock().map_err(|_| "busy")?;
    off(|| {
        let home = Home::find()?;
        let _reserved = component::reserve(&home)?;
        let own = launcher_exe()?;
        let (twin, _) = selfupdate::twin(&own, VERSION, &selfupdate::version_of).ok_or("no_twin")?;
        selfupdate::replace_twin(&own, &twin, engine::another_launcher())
    })
    .await
}

/// Gives this program's file the name a new install has, when the player asks: our desktop shortcuts follow it, it
/// starts again under that name and this one ends. Steam's entry, the pins and the firewall's rules are the player's
/// to make again, and the window says so before.
#[tauri::command]
async fn launcher_rename(app: AppHandle) -> Answer<()> {
    let _operation = UPDATE_ACTION.try_lock().map_err(|_| "busy")?;
    let desktop = desktop(&app).ok();
    off(move || {
        let home = Home::find()?;
        let _reserved = component::reserve(&home)?;
        selfupdate::rename_self(&launcher_exe()?, desktop.as_deref(), &home.launcher(), VERSION, engine::another_launcher(), |program| std::process::Command::new(program).spawn()).map(drop)
    })
    .await?;
    app.exit(0);
    Ok(())
}

/// Keeps the data in a folder of the player's own (`home::choose`), while there is none yet: this program starts again
/// there and this one ends.
#[tauri::command]
async fn home_choose(app: AppHandle, path: String) -> Answer<()> {
    let _operation = UPDATE_ACTION.try_lock().map_err(|_| "busy")?;
    off(move || {
        let _reserved = component::reserve(&Home::find()?)?;
        if engine::another_launcher() {
            return Err("other_launcher".into());
        }
        // (The one at work is this command.)
        let alone = || WORKING.load(std::sync::atomic::Ordering::SeqCst) <= 1;
        home::choose(Path::new(&path), alone, |root| component::restart_same(&Home { root: root.to_path_buf() }))
    })
    .await?;
    app.exit(0);
    Ok(())
}

// ---- NVIDIA's files and driver profile ----

#[tauri::command]
async fn nvidia_files_add(path: String) -> Answer<nvfiles::State> {
    off(move || {
        let home = Home::find()?;
        let version = engine::chosen(&home, &Config::load(&home)).ok_or("no_engine")?;
        let from = PathBuf::from(path);
        let from = if from.is_dir() { nvfiles::From::Folders(vec![from.clone(), from.join("bin").join("x64")]) } else { nvfiles::From::Zip(from) };
        nvfiles::put(&home.versions().join(version.tag), &from)
    })
    .await
}

/// "Look for DLSS 5 on this PC": the model the player already has (`open`: the openNR build, for RTX 20 to 40, which is
/// made first where the version has what it takes) is
/// looked for in the usual places, taken only by its pinned size and SHA-256 and copied to where the engine looks
/// (`nvfiles/find.rs`). Nothing is downloaded, and the answer names no path.
#[tauri::command]
async fn nvidia_model_find(open: bool) -> Answer<nvfiles::find::Found> {
    off(move || {
        let home = Home::find()?;
        let version = engine::chosen(&home, &Config::load(&home)).ok_or("no_engine")?;
        nvfiles::find::find(&home, &home.versions().join(version.tag), open)
    })
    .await
}

/// The same without being asked: at the launcher's start, and (`quick`) when the player comes back to its window,
/// where only Downloads and the Desktop are looked in. Nothing while a game runs.
#[tauri::command]
async fn nvidia_model_auto(open: bool, quick: bool) -> Answer<Option<nvfiles::find::Found>> {
    off(move || {
        let home = Home::find()?;
        if !engine::running_game().is_empty() {
            return Ok(None);
        }
        let Some(version) = engine::chosen(&home, &Config::load(&home)) else { return Ok(None) };
        nvfiles::find::by_itself(&home, &home.versions().join(version.tag), open, quick).map(Some)
    })
    .await
}

/// The file, ZIP or folder the player dropped on the window.
#[tauri::command]
async fn nvidia_model_take(path: String, open: bool) -> Answer<nvfiles::find::Found> {
    off(move || {
        let home = Home::find()?;
        // The game holds the engine's files.
        if !engine::running_game().is_empty() {
            return Err("running".into());
        }
        let version = engine::chosen(&home, &Config::load(&home)).ok_or("no_engine")?;
        nvfiles::find::given(&home.versions().join(version.tag), open, Path::new(&path))
    })
    .await
}

/// The engine's own command as administrator: the shader heap in the driver's profile for the engine's
/// program alone. Only when the player presses the button; Windows asks them.
#[tauri::command]
async fn driver_profile() -> Answer<()> {
    off(|| {
        let home = Home::find()?;
        let version = engine::chosen(&home, &Config::load(&home)).ok_or("no_engine")?;
        let args = engine::driver_profile_args(dialect::of(&version));
        elevated(&home::engine_exe(&home.versions().join(version.tag)), args)
    })
    .await
}

fn elevated(exe: &Path, args: &str) -> Answer<()> {
    use windows::core::{w, HSTRING, PCWSTR};
    use windows::Win32::Foundation::CloseHandle;
    use windows::Win32::System::Threading::{GetExitCodeProcess, WaitForSingleObject};
    use windows::Win32::UI::Shell::{ShellExecuteExW, SEE_MASK_NOCLOSEPROCESS, SHELLEXECUTEINFOW};
    let (file, args) = (HSTRING::from(exe.as_os_str()), HSTRING::from(args));
    let mut info = SHELLEXECUTEINFOW {
        cbSize: std::mem::size_of::<SHELLEXECUTEINFOW>() as u32,
        fMask: SEE_MASK_NOCLOSEPROCESS,
        lpVerb: w!("runas"),
        lpFile: PCWSTR(file.as_ptr()),
        lpParameters: PCWSTR(args.as_ptr()),
        ..Default::default()
    };
    // SAFETY: the strings live through the call; the process handle is ours and closed here.
    unsafe {
        ShellExecuteExW(&mut info).map_err(|_| "cancelled")?;
        if info.hProcess.is_invalid() {
            return Err("cancelled".into());
        }
        WaitForSingleObject(info.hProcess, 60_000);
        let mut code = 1;
        let read = GetExitCodeProcess(info.hProcess, &mut code);
        let _ = CloseHandle(info.hProcess);
        read.map_err(|e| e.to_string())?;
        match code {
            0 => Ok(()),
            3 => Err("profile_not_here".into()),
            c => Err(format!("profile_failed:{c}")),
        }
    }
}

// ---- saved games ----

fn closed() -> Answer<saves::Places> {
    if engine::busy() || engine::running_game() == "suspect" {
        return Err("running".into());
    }
    Ok(saves::places(&Home::find()?.root))
}

/// The saved games of one engine (`native`: Suspect Native's), and the other's.
fn saves_of(native: bool) -> Answer<(saves::Places, saves::Places)> {
    let home = Home::find()?;
    let (classic, own) = (saves::places(&home.root), native::saves(&home));
    Ok(if native { (own, classic) } else { (classic, own) })
}

#[tauri::command]
async fn saves_list(native: bool) -> Answer<saves::Saves> {
    off(move || {
        let (own, other) = saves_of(native)?;
        let mut all = saves::list(&own);
        all.other = saves::slots(&other);
        Ok(all)
    })
    .await
}

/// The saved games of the other ports on this PC. They are only read; `saves_do` ("import") makes a copy of them here.
#[tauri::command]
async fn saves_elsewhere() -> Answer<Vec<saves::Elsewhere>> {
    off(|| {
        let home = Home::find()?;
        let roots = elsewhere::roots(&Config::load(&home));
        let roots: Vec<PathBuf> = roots.local.into_iter().chain(roots.roaming).chain(roots.near).collect();
        Ok(saves::elsewhere(&roots, &home.root))
    })
    .await
}

/// One change of the saved games: each keeps a copy of them first. `bring`: the other engine's in their place.
#[tauri::command]
async fn saves_do(native: bool, what: String, id: String) -> Answer<()> {
    off(move || {
        closed()?;
        let (own, other) = saves_of(native)?;
        let in_use = || closed().is_err();
        if what == "bring" { saves::bring(&own, &other, &in_use) } else { saves::change(&own, &what, &id, &in_use) }
    })
    .await
}

// ---- storage ----

#[tauri::command]
async fn storage_state(measure: bool, native: bool) -> Answer<storage::StorageState> {
    off(move || {
        let home = Home::find()?;
        let mut state = storage::state(&home.root, &backups_dir(&Config::load(&home)), measure);
        if native {
            state.saves = storage::place("saves", &native::saves(&home).saves, measure, false);
            state.settings = storage::place("settings", &native_settings::ini(&home), measure, false);
        }
        Ok(state)
    })
    .await
}

#[tauri::command]
async fn storage_do(what: String, path: String) -> Answer<String> {
    off(move || {
        let p = closed()?;
        // Another window may be copying the saved games now; the driver's cache has nothing to do with them.
        let _held = if what == "purge_driver" { None } else { Some(saves::hold(&p)?) };
        closed()?;
        let home = Home::find()?;
        let backups = backups_dir(&Config::load(&home));
        let shown = |p: Option<PathBuf>| p.map(|p| p.display().to_string()).unwrap_or_default();
        match what.as_str() {
            "backup" => storage::backup(&home.root, &backups, "").map(shown),
            "restore" => storage::restore(&home.root, Path::new(&path), &backups).map(shown),
            "purge_driver" => Ok(storage::empty_driver_caches(&home::local_app_data()?).to_string()),
            "purge_virage" => storage::delete_virage_caches(&home.root).map(|n| n.to_string()),
            _ => Err("unknown".into()),
        }
    })
    .await
}

// ---- music ----

#[tauri::command]
fn music_song() -> Answer<Option<music::Song>> {
    Ok(music::song(&Home::find()?))
}

#[tauri::command]
async fn music_choose(path: String) -> Answer<music::Song> {
    off(move || music::choose(&Home::find()?, Path::new(&path))).await
}

/// The song as bytes, not as text: some megabytes.
#[tauri::command]
async fn music_bytes() -> Answer<tauri::ipc::Response> {
    off(|| music::bytes(&Home::find()?)).await.map(tauri::ipc::Response::new)
}

#[tauri::command]
fn music_from(second: u32) -> Answer<()> {
    music::start_at(&Home::find()?, second)
}

#[tauri::command]
fn music_remove() -> Answer<()> {
    music::remove(&Home::find()?)
}

/// Whether the game runs, whoever started it: a shortcut's start is another program's, and says nothing to this window.
#[tauri::command]
async fn game_on() -> Answer<bool> {
    off(|| Ok(engine::running_game() == "suspect")).await
}

// ---- outside ----

/// An address the launcher may open: our own pages and communities and NVIDIA's Streamline SDK release page. All are
/// pinned here, never taken from the manifest, and none is of a mod.
fn link(which: &str) -> Option<String> {
    match which {
        "x" => Some("https://x.com/DKSuspect".into()),
        "tiktok" => Some("https://www.tiktok.com/@dksuspect".into()),
        "coffee" => Some(COFFEE.into()),
        "fluxer" => Some("https://fluxer.gg/yH120KAu".into()),
        "virage" => Some("https://github.com/VIrage-bench/VIrage".into()),
        // The community's channel where the way to get the DLSS 5 model is explained (for who is on the server: "fluxer" invites).
        "dlss5_help" => Some("https://fluxer.com/channels/1584997119159173126/1585448198913138692".into()),
        "streamline" => Some(nvfiles::SDK_PAGE.into()),
        _ => None,
    }
}

#[test]
fn suspect_official_social_links() {
    assert_eq!(link("x").as_deref(), Some("https://x.com/DKSuspect"));
    assert_eq!(link("tiktok").as_deref(), Some("https://www.tiktok.com/@dksuspect"));
    assert_eq!(link("coffee").as_deref(), Some("https://buymeacoffee.com/dksuspect"));
    assert_eq!(link("fluxer").as_deref(), Some("https://fluxer.gg/yH120KAu"));
    for key in ["X", "tikTok", "https://x.com/DKSuspect", "tiktok?to=elsewhere", "coffee/"] {
        assert!(link(key).is_none());
    }
}

#[test]
fn links_are_fixed_https_addresses() {
    assert_eq!(link("streamline").as_deref(), Some("https://github.com/NVIDIA-RTX/Streamline/releases/tag/v2.14.16"));
    for which in ["coffee", "x", "tiktok", "fluxer", "streamline", "virage"] {
        assert!(link(which).is_some_and(|u| u.starts_with("https://")), "{which}");
    }
    for which in ["", "vise", "Streamline","https://example.com", "file:///C:/Windows"] {
        assert_eq!(link(which), None, "{which}");
    }
}

/// Where the owner sends who asks how to get the DLSS 5 model: that channel of the community, and no other address.
#[test]
fn the_dlss_5_help_is_the_community_s_channel() {
    assert_eq!(link("dlss5_help").as_deref(), Some("https://fluxer.com/channels/1584997119159173126/1585448198913138692"));
}

#[test]
fn the_windows_manifest_is_one_tauri_can_embed() {
    let m = include_str!("../windows-app-manifest.xml");
    for needed in [r#"level="asInvoker""#, "{8e0f7a12-bfb3-4fe8-b9a5-48fd50a15a9a}", r#"name="Microsoft.Windows.Common-Controls""#, "<dpiAwareness"] {
        assert!(m.contains(needed), "{needed}");
    }
    // tauri-winres writes each line in quotes after a space: no XML declaration, no ' or \.
    assert!(!m.trim_start().starts_with("<?xml") && !m.contains(['\'', '\\']));
    // The text of an element on one line, or it gets spaces.
    assert!(m.lines().filter(|l| l.contains("<dpiAware")).all(|l| l.contains("</dpiAware")));
}

/// What the build script gave the resource compiler, which links it into the program: tauri-winres'
/// `resource.rc`, with each line of the manifest above in quotes. A build script of another commit,
/// taken from a target folder that another checkout shares, writes Tauri's own manifest there instead,
/// and this fails.
#[cfg(windows)]
#[test]
fn the_program_is_built_with_that_manifest() {
    let rc = include_str!(concat!(env!("OUT_DIR"), "/resource.rc"));
    for line in include_str!("../windows-app-manifest.xml").lines().map(str::trim).filter(|l| !l.is_empty()) {
        assert!(rc.contains(&format!("\" {} \"", line.replace('"', "\"\""))), "{line}");
    }
}

#[tauri::command]
fn open_link(which: String) -> Answer<()> {
    tauri_plugin_opener::open_url(link(&which).ok_or("no_link")?, None::<&str>).map_err(|e| e.to_string())
}

/// Turns off, or on again, the menu that an earlier launcher put into the engine chosen, which is `tag` as the window
/// knows it.
#[tauri::command]
async fn old_menu(tag: String, on: bool) -> Answer<()> {
    off(move || {
        let _operation = UPDATE_ACTION.try_lock().map_err(|_| "busy")?;
        let _busy = engine::Busy::take()?;
        if !engine::running_game().is_empty() {
            return Err("busy".into());
        }
        let home = Home::find()?;
        let chosen = engine::chosen(&home, &Config::load(&home)).filter(|c| c.tag == tag).ok_or("mod_changed")?;
        let _mods = mods::hold(&home, true)?;
        mods::switch_old_menu(&home, &home.versions().join(chosen.tag), on)
    })
    .await
}

/// Changes the player's mods, with the game closed and nothing else of ours going on, in this launcher or another.
fn mods_change<T>(home: &Home, work: impl FnOnce(&Home) -> Answer<T>) -> Answer<T> {
    let _operation = UPDATE_ACTION.try_lock().map_err(|_| "busy")?;
    let _guard = component::reserve(home)?;
    let _mods = mods::hold(home, true)?;
    work(home)
}

/// The folder of the Classic version chosen.
fn chosen_root(home: &Home) -> Option<PathBuf> {
    engine::chosen(home, &Config::load(home)).map(|c| home.versions().join(c.tag))
}

/// What adding this would do ([`mods::add::look`]); nothing is written. `base`: the folder chosen of its `bases`.
#[tauri::command]
async fn mods_look(paths: Vec<PathBuf>, base: Option<String>) -> Answer<mods::add::Look> {
    off(move || Ok(mods::add::look(&Home::find()?, &paths, &base.unwrap_or_default())?)).await
}

/// Adds it. All is looked at again, whatever the window was told before.
#[tauri::command]
async fn mods_add(paths: Vec<PathBuf>, base: String, replace: bool) -> Answer<mods::add::Added> {
    off(move || {
        mods_change(&Home::find()?, |home| mods::add_given(home, chosen_root(home).as_deref(), &paths, &base, replace))
    })
    .await
}

/// Turns a mod of the list on or off: the libraries that stay on, because another mod that is on has them too.
#[tauri::command]
async fn mods_set(id: String, on: bool) -> Answer<Vec<String>> {
    off(move || mods_change(&Home::find()?, |home| mods::set_given(home, chosen_root(home).as_deref(), &id, on))).await
}

/// Takes a mod of the list out: the folder of the backups where it is, or "" when nothing of it was left.
#[tauri::command]
async fn mods_remove(id: String) -> Answer<String> {
    off(move || mods_change(&Home::find()?, |home| Ok(mods::add::remove(home, &id, false)?))).await
}

/// Moves the mods of a version's own folder to the one that both engines load and no update touches.
#[tauri::command]
async fn mods_bring(tag: String) -> Answer<mods::add::Brought> {
    off(move || mods_change(&Home::find()?, |home| mods::bring_given(home, chosen_root(home).as_deref(), &tag))).await
}

/// Another launcher at work on the same data folder: none of the changes goes on.
#[test]
fn the_mods_are_changed_by_one_launcher_at_a_time() {
    let _one = held(&engine::CANCEL_TESTS);
    let s = home::scratch::Scratch::new("mods-one-at-a-time");
    let file = s.0.mods().join("a.asi");
    std::fs::create_dir_all(s.0.mods()).unwrap();
    std::fs::write(&file, "x").unwrap();
    let _other = component::lock(&s.0).unwrap();
    assert!(mods_change(&s.0, |home| Ok(mods::add::set(home, "a.asi", false, false)?)).is_err());
    assert!(mods_change(&s.0, |home| Ok(mods::add::remove(home, "a.asi", false)?)).is_err());
    assert!(file.is_file() && !s.0.root.join("backups").exists());
}

#[tauri::command]
fn set_optiscaler(tag: String, current: String, next: String) -> Answer<()> {
    let _operation = UPDATE_ACTION.try_lock().map_err(|_| "busy")?;
    if engine::busy() || !engine::running_game().is_empty() {
        return Err("busy".into());
    }
    let home = Home::find()?;
    let chosen = engine::chosen(&home, &Config::load(&home)).ok_or("opti_changed")?;
    if chosen.tag != tag || !engine::tag_ok(&tag) {
        return Err("opti_changed".into());
    }
    optiscaler::set(&home.versions().join(&chosen.tag), &current, &next)
}

#[tauri::command]
fn open_folder(which: String, native: Option<bool>) -> Answer<()> {
    let home = Home::find()?;
    let dir = match which.as_str() {
        // The other data folder a notice is about (`Boot::home_other`): the player's, or nobody's. It is never made.
        "home_other" => {
            let other = PathBuf::from(home::note().other);
            if !other.is_dir() {
                return Err("unknown".into());
            }
            return tauri_plugin_opener::open_path(other, None::<&str>).map_err(|e| e.to_string());
        }
        "home" => home.root.clone(),
        "logs" => home.logs(),
        "reports" => home.reports(),
        "cache" => home.chosen_cache(&Config::load(&home)),
        "screenshots" => home.screenshots(&Config::load(&home)),
        // SUSPECT NATIVE has both in one folder.
        "saves" | "settings" if native == Some(true) => native_settings::ini(&home).parent().ok_or("unknown")?.to_path_buf(),
        "settings" if settings::path(&home).is_file() => home.data(),
        "saves" | "settings" => storage::title_dir(&home.root),
        "versions" => home.versions(),
        "mods" => home.mods(),
        "backups" => backups_dir(&Config::load(&home)),
        _ => return Err("unknown".into()),
    };
    std::fs::create_dir_all(&dir).map_err(|e| e.to_string())?;
    tauri_plugin_opener::open_path(dir, None::<&str>).map_err(|e| e.to_string())
}

/// The window drew its first page: this version works, the one before may go.
#[tauri::command]
async fn ready(window: tauri::WebviewWindow, failed: Option<bool>) {
    if !startup::ready(&window, failed.unwrap_or(false)).await {
        return;
    }
    static ONCE: OnceLock<()> = OnceLock::new();
    ONCE.get_or_init(|| {
        if let Ok(home) = Home::find() {
            selfupdate::mark_started(&home.launcher(), VERSION);
            // A launcher before 3.0.0 that replaced itself with this one waits for the word in its own folder.
            selfupdate::mark_elsewhere(&home::elsewhere(&home.root), VERSION);
        }
        selfupdate::clean();
    });
}

pub fn run() {
    let args: Vec<String> = std::env::args().skip(1).collect();
    if let Some(code) = tools::elevate::worker(&args) {
        std::process::exit(code);
    }
    // Before anything looks for the data folder: where it is, under which name, and this run's hold of it.
    home::start(cli::normal(&args));
    if let Some(code) = cli::run(args) {
        std::process::exit(code);
    }
    tauri::Builder::default()
        .plugin(tauri_plugin_dialog::init())
        .setup(startup::setup)
        .on_window_event(startup::window_event)
        .invoke_handler(tauri::generate_handler![
            boot,
            boost_look,
            boost_free,
            boost_play_now,
            set_optiscaler,
            old_menu,
            mods_look,
            mods_add,
            mods_set,
            mods_remove,
            mods_bring,
            save_config,
            set_game,
            get_checks,
            get_engines,
            set_engine,
            native_files,
            native_fetch,
            native_update,
            native_back,
            native_play_now,
            play,
            stable_restore,
            poweroff::prepare,
            poweroff::poweroff_count,
            poweroff::poweroff_cancel,
            poweroff::cancel_prepare,
            settings_view,
            controls_look,
            settings_change,
            settings_reset,
            settings_undo,
            native_options,
            native_options_change,
            native_options_ps5,
            native_options_console,
            native_options_recommended,
            native_options_reset,
            native_options_undo,
            native_share_save,
            native_share_read,
            native_keys,
            native_keys_change,
            native_keys_undo,
            old_keys_bring,
            settings_seen,
            settings_variable,
            preset_apply,
            preset_export,
            preset_import,
            preset_save,
            preset_forget,
            share_make,
            share_look,
            share_use,
            import_find,
            import_look,
            import_use,
            bench_list,
            bench_new,
            bench_again,
            bench_remove,
            bench_run,
            virage_list,
            virage_status,
            virage_run,
            virage_cancel,
            virage_export,
            virage_report,
            session_list,
            session_curve,
            session_compare,
            session_forget,
            report_text,
            report_make,
            log_problems,
            runtime_bytes,
            update_check,
            engine_install,
            engine_update,
            engine_select,
            engine_add_local,
            engine_remove,
            cancel_download,
            engine_download,
            launcher_update,
            nvidia_files_add,
            nvidia_model_find,
            nvidia_model_auto,
            nvidia_model_take,
            driver_profile,
            saves_list,
            saves_elsewhere,
            saves_do,
            storage_state,
            storage_do,
            music_song,
            music_choose,
            music_bytes,
            music_from,
            music_remove,
            game_on,
            open_link,
            open_folder,
            quick_reason,
            shortcut_look,
            shortcut_make,
            shortcut_remove,
            tools::large_pages_state,
            tools::large_pages_allow,
            tools::pagefile_state,
            tools::pagefile_fix,
            tools::pc_notices,
            tools::open_windows_page,
            tools::achievements_list,
            tools::achievements_import,
            tools::achievements_reset,
            tools::shader_cache_state,
            tools::shader_cache_clear,
            tools::shader_cache_move,
            tools::snapshots_list,
            tools::snapshot_make,
            tools::snapshot_restore,
            tools::snapshot_remove,
            tools::settings_file_show,
            tools::mfg_state,
            tools::mfg_install,
            tools::mfg_remove,
            launcher_twin_replace,
            launcher_rename,
            home_choose,
            ready
        ])
        .run(tauri::generate_context!())
        .expect("the launcher window");
}
