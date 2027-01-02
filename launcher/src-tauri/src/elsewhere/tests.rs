// SPDX-License-Identifier: GPL-3.0-or-later
//! Made-up files, in the forms that the published sources of each program write: Tequila 0.6.0, larp-more-better 0.8.1
//! with what it still reads of 0.7 and 0.6, VIctory Bogdy 2.5.0 and Coroq 1.5.1. The ones of Kelvaroq are Coroq's with
//! its name: its source was not at hand. None is of a player.

use super::reading::{coroq, Before07, Keys, Read};
use super::*;
use crate::gpu::{features, Arch, Card, NVIDIA};
use crate::home::scratch::Scratch;
use suspect_settings_core::toml::UnifiedValue;

const PROFILE: &str = r#"{
  "paths": { "gameDir": "GAME", "larpExe": "D:\\Secret\\Mira\\tequila.exe", "dataDir": "", "cacheDir": "D:\\Secret\\cache", "bindings": "", "shaderReplace": "" },
  "launch": { "console": "series-s", "resolution": "2560x1440", "skipIntro": false, "streamBudget": 3000, "cardBudget": null, "keptMipsMb": 512, "texturePolicy": null,
    "quadPrewarm": true, "prewarmReviewed": true, "rainBarriers": null, "ultimateEdition": true, "viceCityPack": false, "dlssPreset": "K", "dlssInt8": "on", "rt": "hardware",
    "mipBias": "sharp", "prepareMode": "full", "cpuProfile": "custom", "subrenderWorkers": 6, "workersReviewed": true, "lazyPipelines": false, "perfOverlay": true, "ultrawide": true,
    "allowTearing": false, "vsync": true, "asyncCompute": true, "weatherFix": false, "weatherFixReviewed": true, "consoleReviewed": true, "dsTriggers": true, "dsTriggerStrength": "weak",
    "dsLightbar": "orange", "xboxLed": "auto", "dsHaptics": false, "dsSpeaker": true, "dsPoliceRadio": false, "dsPs5Feel": "off", "dsHapticsGainDb": 20, "dsSpeakerGainDb": null,
    "dsHapticsLog": false, "dstorageCacheGb": 8, "useMfgUnlocker": false, "mfgUnlocker": "D:\\Secret\\unlocker.dll" },
  "theme": { "preset": "sunset", "colors": {} },
  "discord": { "enabled": true, "clientId": "123456789012345678", "configUrl": "https://secret.example/x" }
}"#;
const INI: &str = "\u{feff}; Tequila settings\nresolution = 1920x1080\ndisplay_mode = windowed\nhdr_paper_white = 250\nframe_rate = 60\nupscaler = xess\nupscaler_mode = 0.58 ; balanced\nupscaler_sharpening = 0.4\nupscaler_sharpener = rcas\nbeer_rr = off\nrr_mode = performance\nrr_preset = E\nframe_generation = 3x\nframe_generator = xess\nreflex = 2\nexposure = +0.5\nmotion_blur = default\ncrowd_density = 65%\nperf_alerts = always\nvrs_enabled = on\ntree_tessellation_enabled = off\nshadow_long_shadows = on\nlod_scale = 1.5\npanel_opacity = 65%\nof_the_future = yes\n";
/// As Tequila's launcher writes it, with a few keys of the player's.
const KEYS: &str = "Enabled = 0\nSensitivity = 0.135\nNativeAim = 1\nAimSensitivity = 0.003\nInvertY = 1\nMenuMouse = 0\nPrompts = keys\nKeyboardDriving = 1\nVehicleAutoCenter = auto\nNativeActions = 1\nWheelWeaponSwitch = 0\nSprintMode = tap\nMoveUp = W\nMoveDown = S\nMoveLeft = A\nMoveRight = D\nSprint = none\nRT = Mouse1\nLT = Mouse2\nA = Shift, Enter\nB = R, Backspace\nX = J, X\nY = F\nLB = Tab\nRB = Q, MB5\nLS = Ctrl\nRS = C, Mouse3\nMenu = Esc\nView = V\nDpadUp = Up\nDpadDown = Down\nDpadLeft = Left\nDpadRight = E, Right\nHeadlights = H\nQuickThrow = G\nSwitchShoulder = X\nDive = Ctrl\nVehicleAim = Mouse2\nHandbrake = Space\nAircraftYawLeft = Q\nAircraftYawRight = E\nFocus = CapsLock, Mouse4\nRightStickMouse = Alt\nLookUp = I\nLookDown = K\nLookLeft = J\nLookRight = L\n";
/// What 0.7 of larp-more-better wrote for who chose nothing, and beside it four choices.
const LMB_07: &str = "[meta]\nschema_version = 1\nprofile = \"custom\"\nconsole = \"series-s\"\ngame_dir = \"GAME\"\nsetup_done = true\ncache_dir = \"D:\\\\Secret\\\\cache\"\nlast_version = \"v0.7.0\"\n[display]\nmonitor = \"secret-screen\"\nresolution = \"match_monitor\"\nwindow_mode = \"fullscreen\"\nframe_rate = 0\nhdr_tonemap = \"renodrt\"\nhdr_peak_nits = 1000\nhdr_paper_white = 200\n[graphics]\nupscaler = \"dlss-rr\"\nupscaler_mode = \"balanced\"\nframe_generator = \"dlss\"\nframe_generation = \"4x\"\nreflex = \"boost\"\nframe_warp = \"off\"\nstreamline = \"auto\"\nxess_fg = \"auto\"\nmfg_unlocker = \"auto\"\nvignette = false\n[graphics.game]\ntree_quality = \"ultra\"\nrr_preset = \"d\"\n[controls]\nkeyboard_driving = false\npreset = \"classic\"\n[controls.bindings]\njump = \"J\"\n[ui]\nperf_overlay = \"mini\"\n[overrides]\nLARP_SECRET_PATH = \"D:\\\\Secret\"\n";
const LMB_08: &str = "# larp-more-better\n[meta]\nschema_version = 1\nconsole = \"series-x\"\ngame_dir = \"GAME\\\\game_scarlett_master.exe\"\nlast_version = \"v0.8.1\"\n[display]\nmonitor = \"primary\"\nresolution = \"3440x1440\"\nwindow_mode = \"borderless\"\nframe_rate = 117\nhdr = true\nhdr_tonemap = \"vanilla\"\nhdr_paper_white = 203\n[graphics]\nupscaler = \"dlss\"\nupscaler_mode = \"perf\"\ndlss_preset = \"l\"\nfg_backend = \"mvfg\"\nfg_multiplier = \"2x\"\nlatency_mode = \"frame_warp\"\nvram_limit = \"80%\"\nshader_replace = \"on\"\nmovies = \"off\"\n[raw_block]\ntree_quality = \"high\"\nof_the_future = 3\n[controls]\npreset = \"custom\"\nbindings_rev = 2\nsensitivity = 1.5\ninvert_y = true\nvehicle_auto_center = \"auto\"\nds_trigger_strength = 60\n[controls.bindings]\njump = \"J, Mouse5\"\nmelee = \"none\"\nreload = \"WheelUp\"\nunknown_action = \"K\"\n[addons]\nultimate_edition = true\nextra_ids = [\"9ABCDEFGHIJK\"]\n[ui]\nperf_overlay = \"medium\"\npanel_corner = \"bottom-left\"\n[updates]\nchannel = \"preview\"\n[overrides]\nLARP_UPSCALER = \"fsr\"\n";
const BOGDY: &str = r#"{ "game_dir": "GAME", "selected": "v2.5.0", "ray_tracing": true, "rt_chosen": true, "frame_generator": "fsr", "quality": "quality", "hdr_on": true, "hdr_off": false,
  "gpu_vendor": "AMD", "nv_frame_generation": "dlss", "mfg_unlocker": false, "ultrawide": "", "vehicle_auto_center": "auto", "skip_intro": false, "own_picture": "native-1440p",
  "vram_manual": true, "texture_room": 83, "kept_mips_mb": 2048, "stream_budget_mb": 4096, "inflate_cache_mb": 300, "profiles": [{ "name": "Secret of Mira" }],
  "f10": { "motion_blur": "on", "crowd_density": "50%" } }"#;
const BOGDY_INI: &str = "resolution = 2560x1440\ndisplay_mode = fullscreen\nframe_rate = unlimited\nupscaler = fsr\nupscaler_mode = high quality\nupscaler_sharpening = 1\nframe_generation = 2x\nframe_generator = fsr\nmotion_blur = off\nfsr_version = 4\nmouse_invert_y = on\nheat_haze = off\n";
/// Of a player who changed something of everything, with the notes that launcher keeps in the file.
const COROQ: &str = r#"{ "format": "coroq-graphics", "version": 1, "updated_by": "launcher", "updated_at": "2026-12-25T10:00:00Z", "language": "es", "preset": { "id": "Secret of Mira" },
  "recommended": { "upscaler": "dlss", "dlss_mode": "performance", "reflex": "on", "texture_detail": 1, "title_settings": { "resolution": "3840x2160" } },
  "upscaler": "fsr", "dlss_mode": "quality", "render_scale": 60, "sharpen": 0.30000000000000004, "sharpen_fsr": 0.3, "dlss_sharpener": "cas", "texture_detail": 1, "texture_sharpness": "off", "anisotropic_filtering": "8",
  "frame_generation": "off", "frame_generator": "fsr", "reflex": "boost", "frame_warp_reach": 25, "frame_rate_cap": 90, "frame_rate_vrr": true, "background_frame_cap": 60, "draw_distance": 150, "crowd_density": 50, "traffic_density": 70,
  "vignette": false, "dark_edges": false, "heat_haze": false, "rain_fix": false, "water_order": "off", "mfg_unlocker": false, "film_grain": false, "first_person": true, "first_person_fov": 95,
  "ray_tracing_mode": "off", "rt_tuning": "crisp", "gi_ultra": "on", "dlss_nr": "on", "dlss_nr_intensity": "75", "dlss_nr_detail": "150", "dlss_nr_scale": "50", "dlss_nr_style": "2", "vram_limit_mb": 8192, "zlib_cache_mb": "off",
  "skip_intro": "off", "ps5_feel": "auto", "console_request": "series-x", "process_priority": "above_normal", "pool_loan": "off", "file_cache": "on", "of_the_future": { "a": 1 }, "of_another": 3,
  "display": { "mode": "windowed", "hdr": "on", "hdr_peak": 1000, "hdr_paper_white": 300, "tearing": false, "shape": "21:9", "monitor": "\\\\.\\SECRET1", "monitor_id": "Secret screen" },
  "audio": { "channels": "7.1", "device": "{secret-guid}", "device_name": "Mira headset" },
  "title_settings": { "resolution": "3840x2160", "motion_blur": "off", "directional_shadow_quality": "high", "gamma": "17", "hdr_peak_brightness": "800", "frame_rate": "unlocked", "lod_scale": "default", "desired_fps": "60" } }"#;
const COROQ_OVERLAY: &str = "# Coroq\n[overlay]\nkey = \"F6\"\ncycle_key = \"F3\"\nscale = 125\ncorner = \"bottom-right\"\nview = \"advanced\"\nopacity = 85\nhidden = \"cpu,pools\"\nshader_badge = true\n[keys]\n# action = \"key, key\"\nA = \"LShift\"\nY = \"E, WheelUp\"\nLB = \"T\"\nMenu = \"Esc\"\nMoveUp = \"W, Up\"\nWalk = \"CapsLock\"\nSprint = \"N\"\n[keys.vehicle]\nA = \"H\"\n[keys.aircraft]\nYawLeft = \"A\"\nYawRight = \"D\"\n[pad]\nmenu_open = \"off\"\nignore_kbm = false\nbumper_yaw = true\nA = \"B\"\nCircle = \"Cross\"\nLT = \"RT\"\nTriangle = \"RT\"\n[mouse]\nenabled = false\nsensitivity = 1.25\ninvert_y = true\nwheel_invert = false\nwheel_zoom = true\nvehicle_camera = \"free\"\nscope_sensitivity = 0.5\nsteady_aim = 30\n[sticks]\nleft_sensitivity = 120\nleft_curve = \"quadratic\"\nright_sensitivity = 100\nright_curve = \"linear\"\n[steering]\nvehicle = \"always\"\nvehicle_speed = 0.5\n[dualsense]\nadaptive_triggers = false\ntrigger_intensity = 50\nlight_bar = true\nhaptics = false\nvibration_intensity = 75\ntouchpad = \"off\"\n[prompts]\nstyle = \"keyboard\"\n[dlc]\nenabled = true\ndisabled = \"preorderpack\"\n";
const COROQ_SETTINGS: &str = r#"{ "schema_version": 2, "language": "es", "console": "series-s", "streamBudget": 3000, "streamTuned": 3000, "cardBudget": 6144, "prepLevel": "essential", "reduceMotion": true,
  "library": [ { "path": "D:\\Secret\\old\\game.exe", "lastPlayed": 5, "console": "series-s" }, { "path": "GAME\\EXE", "title": "Mira", "lastPlayed": 638000000000000000, "playSeconds": 123456789012345678 } ],
  "mods": ["D:\\Secret\\mod.dll"], "discordId": "https://secret.example/x" }"#;

fn coroq(texts: &coroq::Texts, vram_mb: u64) -> Read {
    let mut read = Read::default();
    assert_eq!(coroq::all(&mut read, texts, vram_mb, &key_at), Ok(false));
    read
}
/// What `graphics.json` says of these keys, in Coroq's or Kelvaroq's own words.
fn graphics(format: &str, keys: &str) -> Read {
    let mut read = Read::default();
    coroq::graphics(&mut read, &format!(r#"{{ "format": "{format}-graphics", "version": 1, {keys} }}"#)).unwrap();
    read
}
fn overlay(text: &str) -> Read {
    let mut read = Read::default();
    coroq::overlay(&mut read, text, &key_at);
    read
}

fn ini(text: &str) -> Read {
    let mut read = Read::default();
    reading::ini(&mut read, text);
    read
}
fn word<'a>(read: &'a Read, id: &str) -> &'a str {
    read.options.iter().find(|o| o.0 == id).map_or("", |o| &o.1)
}
fn left<'a>(read: &'a Read, old: &str) -> (&'a str, &'a str) {
    read.left.iter().find(|l| l.old == old).map_or(("", ""), |l| (&l.value, &l.why))
}
#[track_caller]
fn says(read: &Read, all: &[(&str, &str)]) {
    for (id, want) in all {
        assert_eq!(word(read, id), *want, "{id}");
    }
}
/// The options, sorted: nothing more was understood than what the test names.
fn ids(read: &Read) -> Vec<&str> {
    let mut all: Vec<&str> = read.options.iter().map(|o| o.0.as_str()).collect();
    all.sort_unstable();
    all
}

fn pc(arch: Arch) -> Pc {
    let card = Card { vendor: NVIDIA, arch, vram_mb: 12282, feature_level_12: true, mesh_shaders: true, ray_tracing: if arch.rtx() { 11 } else { 0 }, ..Card::default() };
    Pc { features: features(Some(&card), Some(true)), card: Some(card), ..Pc::default() }
}
const ALL: Ask = Ask { picture: true, controls: true, game: true, pad: Some(Pad::Classic) };

/// A PC with a home of ours, another launcher's folders and the game.
struct Desk {
    s: Scratch,
    pc: Pc,
}
impl Desk {
    fn new(name: &str) -> Desk {
        let desk = Desk { s: Scratch::new(&format!("elsewhere-{name}")), pc: pc(Arch::Ampere) };
        desk.put(&format!("game\\{}", home::GAME_EXE), "x");
        desk
    }
    fn at(&self, path: &str) -> PathBuf {
        self.s.0.root.join(path)
    }
    /// Writes a file of theirs, with this desk's folder of the game in it.
    fn put(&self, path: &str, text: &str) -> PathBuf {
        let (path, game) = (self.at(path), self.at("game").display().to_string());
        std::fs::create_dir_all(path.parent().unwrap()).unwrap();
        std::fs::write(&path, text.replace("GAME", &game.replace('\\', "\\\\"))).unwrap();
        path
    }
    fn home(&self) -> Home {
        Home { root: self.at("ours") }
    }
    fn ours(&self, text: &str) {
        self.put("ours\\data\\suspect.toml", text);
    }
    fn doc(&self) -> UnifiedDoc {
        settings::load(&settings::path(&self.home())).unwrap()
    }
    fn with<T>(&self, f: impl FnOnce(&Here) -> T) -> T {
        let (home, doc) = (self.home(), self.doc());
        f(&Here { home: &home, game_dir: "", doc: &doc, pc: &self.pc })
    }
    fn place(&self, path: &str) -> Place {
        what(&self.at(path), &self.home()).unwrap()
    }
    fn look(&self, path: &str, ask: &Ask) -> Result<Look, String> {
        self.with(|here| look(&self.place(path), ask, here))
    }
    fn take(&self, path: &str, ask: &Ask) -> Result<Look, String> {
        let stamp = self.look(path, ask)?.stamp;
        self.with(|here| take(&self.place(path), ask, &stamp, here))
    }
    fn tequila(&self) {
        self.put("roaming\\app.tequila.launcher\\launcher-config.json", PROFILE);
        self.put("roaming\\app.tequila.launcher\\data\\7952987A\\settings.ini", INI);
        self.put("roaming\\app.tequila.launcher\\bindings.ini", KEYS);
    }
}
const TEQUILA: &str = "roaming\\app.tequila.launcher";

fn tree(root: &Path) -> Vec<(PathBuf, Vec<u8>)> {
    let (mut out, mut todo) = (Vec::new(), vec![root.to_path_buf()]);
    while let Some(dir) = todo.pop() {
        for e in std::fs::read_dir(dir).into_iter().flatten().flatten() {
            if e.path().is_dir() { todo.push(e.path()) } else { out.push((e.path(), std::fs::read(e.path()).unwrap())) }
        }
    }
    out.sort();
    out
}
fn said(doc: &UnifiedDoc, id: &str) -> String {
    let (section, key) = id.rsplit_once('.').unwrap();
    settings::find(id).map_or_else(|| doc.get(section, key).and_then(UnifiedValue::scalar_text).unwrap_or_default(), |def| def.read(doc))
}

// ---- what each file says ----

#[test]
fn settings_ini_of_tequila_and_vodka() {
    let read = ini(INI);
    says(&read, &[
        ("display.window_mode", "windowed"), ("display.frame_rate", "60"), ("graphics.upscaler", "xess"), ("graphics.upscaler_mode", "balanced"),
        ("graphics.sharpening", "0.4"), ("graphics.sharpen_mode", "rcas"), ("graphics.rr_raw", "off"), ("graphics.rr_mode", "perf"), ("graphics.game.rr_preset", "e"),
        ("graphics.fg_multiplier", "3x"), ("graphics.fg_backend", "xess"), ("graphics.latency_mode", "reflex_boost"), ("display.exposure", "+0.5"), ("suspect.crowd_density", "65%"),
        ("raw_block.shadow_long_shadows", "on"), ("graphics.lod_scale", "1.5"),
    ]);
    assert_eq!(read.options.len(), 16, "{:?}: the size is not one the player chose there", read.options);
    assert_eq!((left(&read, "perf_alerts"), left(&read, "vrs_enabled"), left(&read, "of_the_future"), left(&read, "panel_opacity")), (("always", "none"), ("on", "none"), ("yes", "none"), ("65%", "value")));
    assert_eq!((left(&read, "hdr_paper_white"), read.left.len()), (("250", "none"), 5), "{:?}: that white is only the interface's", read.left);
    // Frame Warp was over Reflex.
    assert_eq!(word(&ini("reflex = boost\nframe_warp = on\n"), "graphics.latency_mode"), "frame_warp");
    assert_eq!(word(&ini("resolution = 2560x1440\nresolution_picked = f10\n"), "display.resolution"), "2560x1440");
}

/// Their engines take the number of a choice too, and a share as a fraction (the tables of Tequila's `settings.rs`).
#[test]
fn a_choice_by_its_number_is_the_same_choice() {
    for (key, words) in [
        ("display_mode", &["windowed", "borderless"][..]), ("hdr", &["off", "on"]), ("frame_warp", &["off", "on"]), ("upscaler", &["off", "dlss", "fsr", "xess"]), ("upscaler_sharpener", &["rcas", "cas"]),
        ("frame_generation", &["off", "2x", "3x", "4x"]), ("reflex", &["off", "on", "boost"]), ("scaling_mode", &["1/1", "1/2", "2/3", "3/4", "4/5", "5/6", "7/8", "9/10", "11/12", "14/15", "29/30"]),
    ] {
        for (number, word) in words.iter().enumerate() {
            let (by_word, by_number) = (ini(&format!("{key} = {word}\n")), ini(&format!("{key} = {number}\n")));
            assert_eq!((&by_word.options, by_word.left.len()), (&by_number.options, by_number.left.len()), "{key}: {word}, {number}");
            // Frame Warp off is what there is without it.
            assert!(by_word.any() || (key, *word) == ("frame_warp", "off"), "{key}: {word}");
        }
        let after = ini(&format!("{key} = {}\n", words.len()));
        assert_eq!((after.options.len(), after.left.len()), (0, 1), "{key}: there is no such number");
    }
    for (number, word) in [(1, "dlss"), (2, "fsr"), (3, "xess")] {
        assert_eq!(ini(&format!("frame_generator = {number}\n")).options, ini(&format!("frame_generator = {word}\n")).options, "{word}");
    }
    assert_eq!((word(&ini("crowd_density = 0.5\n"), "suspect.crowd_density"), word(&ini("frame_warp = 1\nreflex = 0\n"), "graphics.latency_mode")), ("50%", "frame_warp"));
}

#[test]
fn the_launch_options_of_tequila_and_vodka() {
    let mut read = Read::default();
    reading::profile(&mut read, PROFILE, 12282);
    says(&read, &[
        ("meta.console", "series-s"), ("display.resolution", "2560x1440"), ("graphics.movies", "all"), ("graphics.stream_budget", "3000"), ("suspect.kept_textures_mb", "512"),
        ("addons.ultimate_edition", "on"), ("graphics.dlss_preset", "k"), ("suspect.monitor", "compact"), ("suspect.ultrawide", "on"), ("display.no_tearing", "on"), ("display.vsync", "on"),
        ("graphics.weather_fix", "off"), ("suspect.ds_strength_left", "weak"), ("suspect.ds_strength_right", "weak"), ("suspect.ds_lightbar_color", "amber"), ("controls.ds_haptics", "off"),
        ("controls.ds_police_radio", "off"), ("controls.ds_ps5_feel", "off"), ("controls.ds_haptics_gain", "12"), ("graphics.mfg_unlocker", "off"),
    ]);
    assert_eq!(read.options.len(), 20, "{:?}", read.options);
    let names: Vec<&str> = read.left.iter().map(|l| l.old.as_str()).collect();
    assert_eq!(names, ["dlssInt8", "dstorageCacheGb", "mipBias", "prepareMode", "subrenderWorkers"], "what differs from its own defaults and has no place here");
    // Older files have what nobody chose, with a mark missing, and that is said; VODKA's have fewer names.
    const OLDER: &str = r#"{"launch":{"console":"series-s","weatherFix":false,"skipIntro":true,"dlssPreset":"C","keptMipsMb":300,"dsLightbar":"tequila","mipBias":-0.5}}"#;
    let mut read = Read::default();
    reading::profile(&mut read, OLDER, 12282);
    assert_eq!(ids(&read), ["suspect.ds_lightbar_color"]);
    assert_eq!((left(&read, "console"), left(&read, "weatherFix")), (("series-s", "unsure"), ("off", "unsure")));
    // With little memory, or not knowing it, Tequila itself keeps Series S.
    for vram_mb in [0, 8192] {
        let mut read = Read::default();
        reading::profile(&mut read, OLDER, vram_mb);
        assert_eq!((word(&read, "meta.console"), left(&read, "console"), left(&read, "weatherFix").1), ("series-s", ("", ""), "unsure"), "{vram_mb}");
    }
    let mut read = Read::default();
    reading::profile(&mut read, OLDER, 12282);
    assert_eq!((word(&read, "suspect.ds_lightbar_color"), left(&read, "dlssPreset"), left(&read, "keptMipsMb"), left(&read, "mipBias")), ("magenta", ("C", "value"), ("300", "value"), ("-0.5", "none")));
}

#[test]
fn the_file_a_tequila_player_shares() {
    let read = reading::shared(r#"{"format":"tequila-settings","version":1,"tequila":"0.6.0","launch":{"vsync":true,"rt":"off"},"settings":{"upscaler":"fsr","motion_blur":"off","new_one":"x"}}"#).unwrap();
    assert_eq!((read.version.as_str(), ids(&read)), ("0.6.0", vec!["display.vsync", "graphics.motion_blur", "graphics.upscaler"]));
    // The marks of what was looked at stay out of it, and what it says is the player's.
    let read = reading::shared(r#"{"format":"tequila-settings","version":1,"launch":{"console":"series-s","weatherFix":false}}"#).unwrap();
    assert_eq!((word(&read, "meta.console"), word(&read, "graphics.weather_fix"), read.left.len()), ("series-s", "off", 0));
    for (text, why) in [(r#"{"format":"tequila-settings","version":2}"#, "import_newer"), (r#"{"format":"tequila-settings"}"#, "import_newer"), (r#"{"format":"another"}"#, "import_unknown"), ("[1]", "import_broken"), ("{\"format\":", "import_broken")] {
        assert_eq!(reading::shared(text).unwrap_err(), why, "{text}");
    }
}

#[test]
fn lmb_toml_of_07_without_its_defaults() {
    let read = reading::lmb(LMB_07).unwrap();
    says(&read, &[
        ("graphics.fg_multiplier", "4x"), ("graphics.latency_mode", "reflex_boost"), ("graphics.vignette", "off"), ("raw_block.tree_quality", "ultra"), ("graphics.game.rr_preset", "d"),
        ("suspect.monitor", "compact"), ("suspect.monitor_corner", "top-right"), ("meta.console", "series-s"), ("controls.preset", "classic"),
    ]);
    assert_eq!((read.options.len(), read.version.as_str(), &read.keys), (9, "0.7.0", &Keys::None), "{:?}: keys of before 0.7.1 under a layout are not the player's", read.options);
    assert_eq!((read.left.len(), left(&read, "LARP_SECRET_PATH")), (1, ("", "none")), "{:?}", read.left);
}

#[test]
fn lmb_toml_of_08() {
    let read = reading::lmb(LMB_08).unwrap();
    says(&read, &[
        ("display.resolution", "3440x1440"), ("display.frame_rate", "117"), ("display.hdr", "on"), ("graphics.upscaler_mode", "perf"), ("graphics.dlss_preset", "l"), ("graphics.fg_backend", "mvfg"),
        ("graphics.fg_multiplier", "2x"), ("graphics.latency_mode", "frame_warp"), ("graphics.vram_limit", "80"), ("graphics.movies", "off"), ("raw_block.tree_quality", "high"),
        ("controls.sensitivity", "1.5"), ("controls.invert_y", "true"), ("controls.vehicle_auto_center", "auto"), ("controls.ds_trigger_strength", "60"), ("addons.ultimate_edition", "on"),
        ("addons.extra_ids", "9ABCDEFGHIJK"), ("suspect.monitor", "advanced"), ("suspect.monitor_corner", "bottom-left"),
    ]);
    assert_eq!(read.options.len(), 19, "{:?}", read.options);
    assert_eq!(read.keys, Keys::Listed { preset: "custom", keys: vec![("jump".into(), "J, Mouse5".into()), ("melee".into(), "none".into())] });
    let names: Vec<_> = read.left.iter().map(|l| (l.old.as_str(), l.why.as_str())).collect();
    for l in [("graphics.shader_replace", "none"), ("raw_block.of_the_future", "none"), ("controls.bindings.reload", "value"), ("controls.bindings.unknown_action", "value"), ("LARP_UPSCALER", "none")] {
        assert!(names.contains(&l), "{l:?} in {names:?}");
    }
    assert_eq!(names.len(), 5, "{names:?}");
    // Where its monitor is, also when the player never moved it: here it starts on the other side.
    let corner = |ui: &str| word(&reading::lmb(&format!("[meta]\nlast_version = \"v0.8.1\"\n[ui]\n{ui}\n")).unwrap(), "suspect.monitor_corner").to_string();
    for (ui, at) in [("perf_overlay = \"full\"", "top-right"), ("perf_overlay = \"full\"\npanel_corner = \"right\"", "top-right"), ("panel_corner = \"top-right\"", ""), ("panel_corner = \"bottom_right\"", "bottom-right"), ("perf_overlay = \"medium\"\npanel_corner = \"top-left\"", "top-left")] {
        assert_eq!(corner(ui), at, "{ui}");
    }
    // The two defaults that changed after 0.8.0, and one that a version nobody knows of has.
    let of = |version: &str| reading::lmb(&format!("[meta]\nlast_version = \"{version}\"\n[graphics]\nsharpen_mode = \"nis\"\n[controls]\npad_first_person = \"square_dpad_down\"\n")).unwrap().options.len();
    assert_eq!((of("v0.8.0"), of("v0.8.1"), of("")), (0, 2, 2));
    let later = reading::lmb("[meta]\nschema_version = 4\nlast_version = \"v1.2.0\"\n[graphics]\nupscaler = \"later\"\n[new_section]\nx = 1\n").unwrap();
    assert_eq!((later.notes.as_slice(), left(&later, "graphics.upscaler")), (&["newer"][..], ("later", "value")));
    assert_eq!(reading::lmb("[suspect]\nmonitor = \"compact\"\n").unwrap_err(), "import_own");
    assert_eq!((reading::lmb("[package]\nname = \"x\"\n").unwrap_err().as_str(), reading::lmb("]]] {").unwrap_err().as_str(), reading::lmb("[graphics]\n\0").unwrap_err().as_str()), ("import_unknown", "import_broken", "import_broken"));
}

#[test]
fn the_ini_files_of_lmb_06() {
    let read = reading::lmb_06(&Before07 {
        options: "console = s\nresolution = 1920x1080\nborderless = 0\nhdr_max_nits = 5000\nhdr_tonemap = game\nstream_budget = 2000\nframe_warp = native\ndlss_nr_intensity = 0.4\nlauncher_heatwave = off\nlauncher_setup = 1\nprewarm_tier = essential\ndark_edges = off\ndlc_vice_city_pack = 1\nds_triggers = 0\nkbm_controls = 1\nbackground_fps = off\nnew = 1\n".into(),
        settings: "resolution = 1280x720\nupscaler = dlss-rr\nupscaler_mode = performance\nframe_generator = skodar\nframe_generation = 2x\ntree_quality = high\nframe_rate = unlimited\nreflex = on\nexposure = default\n".into(),
        controls: "enabled = 1\nkeyboard_driving = 1\nsensitivity = 2\nwheel_invert = 0\nvehicle_auto_center = 0\ninvert_y = off\n".into(),
        menu: "panel_corner = bottom_right\nopacity = 50\nstyle = dark\n".into(),
        bindings: "jump = J\nINPUT_RELOAD = R\nB = T @ INPUT_JUMP\n".into(),
        env: "LARP_X = D:\\Secret\n".into(),
        game: "\"D:\\Juegos\\VI\"".into(),
    });
    says(&read, &[
        ("meta.console", "series-s"), ("display.resolution", "1920x1080"), ("display.window_mode", "windowed"), ("display.hdr_peak_nits", "4000"), ("graphics.stream_budget", "2000"),
        ("graphics.latency_mode", "frame_warp"), ("graphics.dlss_nr_intensity", "40"), ("graphics.heatwave", "off"), ("graphics.prewarm_tier", "fast"), ("graphics.vignette", "off"),
        ("addons.vice_city_pack", "on"), ("controls.ds_triggers", "off"), ("display.background_fps", "0"), ("graphics.upscaler_mode", "perf"), ("graphics.fg_multiplier", "2x"),
        ("raw_block.tree_quality", "high"), ("controls.keyboard_driving", "on"), ("controls.sensitivity", "2"), ("display.hdr_tonemap", "vanilla"), ("controls.vehicle_auto_center", "off"), ("suspect.monitor_corner", "bottom-right"),
    ]);
    assert_eq!(read.options.len(), 21, "{:?}: what is as it comes is no choice", read.options);
    assert_eq!(read.keys, Keys::Listed { preset: "custom", keys: vec![("b".into(), "T".into()), ("jump".into(), "J".into())] });
    assert_eq!((left(&read, "new"), left(&read, "LARP_X"), read.left.len(), read.game.as_str()), (("1", "none"), ("", "none"), 5, "D:\\Juegos\\VI"), "{:?}", read.left);
    assert_eq!((left(&read, "opacity"), left(&read, "style"), left(&read, "input_reload").1), (("50", "none"), ("dark", "none"), "none"));
    // What `options.ini` does not say, the other files do.
    let read = reading::lmb_06(&Before07 { settings: "resolution = 1280x720\nhdr_vignette = 0\n".into(), controls: "wheel_invert = 1\nshift_sprint_toggle = on\nvehicle_auto_center = 1\nof_the_future = 1\n".into(), menu: "mfg_unlocker = 0\n".into(), ..Before07::default() });
    says(&read, &[("display.resolution", "1280x720"), ("graphics.vignette", "off"), ("controls.vehicle_auto_center", "on"), ("graphics.mfg_unlocker", "off")]);
    assert!(!word(&read, "controls.wheel_invert").is_empty() && !word(&read, "controls.shift_sprint_toggle").is_empty(), "{:?}", read.options);
    assert_eq!((read.options.len(), left(&read, "of_the_future")), (6, ("1", "none")), "{:?}", read.options);
}

#[test]
fn victory_bogdy_without_what_it_gives_an_amd_card() {
    let read = reading::bogdy(BOGDY, BOGDY_INI);
    says(&read, &[
        ("suspect.picture_mode", "native-1440p"), ("display.hdr", "on"), ("graphics.motion_blur", "on"), ("suspect.crowd_density", "50%"), ("graphics.upscaler_mode", "70%"), ("graphics.heatwave", "off"),
        ("display.frame_rate", "0"), ("controls.invert_y", "on"), ("suspect.host_ray_tracing", "hardware"), ("graphics.mfg_unlocker", "off"), ("graphics.movies", "all"), ("controls.vehicle_auto_center", "auto"),
        ("graphics.vram_limit", "80"), ("graphics.stream_budget", "4096"), ("suspect.kept_textures_mb", "2048"),
    ]);
    assert!(["graphics.upscaler", "graphics.fg_backend", "graphics.fg_multiplier", "graphics.sharpening", "display.resolution"].iter().all(|id| word(&read, id).is_empty()));
    assert_eq!((left(&read, "fsr_version"), left(&read, "inflate_cache_mb"), read.version.as_str()), (("4", "none"), ("300", "value"), "2.5.0"));
    // Either of the two files is enough.
    assert_eq!(word(&reading::bogdy("", BOGDY_INI), "graphics.motion_blur"), "off");
    let broken = reading::bogdy("{ \"f10\": {", BOGDY_INI);
    assert_eq!((broken.notes.as_slice(), word(&broken, "graphics.motion_blur")), (&["options_broken"][..], "off"));
}

#[test]
fn the_keys_and_what_goes_with_them() {
    let mut read = Read::default();
    reading::keys(&mut read, KEYS, By::Tequila);
    says(&read, &[
        ("controls.keyboard_driving", "on"), ("controls.invert_y", "on"), ("controls.prompts", "keys"), ("controls.sensitivity", "2"), ("controls.menu_mouse", "off"), ("controls.vehicle_auto_center", "auto"),
        ("suspect.native_actions", "on"), ("suspect.native_wheel", "off"), ("suspect.native_vehicle_aim_key", "Mouse2"),
    ]);
    // Keys that this engine leaves to the actions they are of: brought, they would press nothing.
    assert_eq!((left(&read, "SwitchShoulder"), left(&read, "Dive"), left(&read, "QuickThrow")), (("X", "taken"), ("Ctrl", "taken"), ("G", "taken")));
    assert_eq!((read.options.len(), read.left.len(), reading::keys_state(&read.keys)), (9, 3, (false, true)), "{:?}", read.options);
    let mut doc = UnifiedDoc::new();
    reading::put_keys(&mut doc, &read.keys, Pad::Classic);
    assert_eq!((said(&doc, "controls.bindings.jump"), said(&doc, "controls.bindings.cover"), said(&doc, "controls.preset")), ("J, X".into(), "Q, Mouse5".into(), "custom".into()));
    // The keys nobody touched were moved with the game's control setting: only the player knows it.
    let mut stock = Read::default();
    reading::keys(&mut stock, &KEYS.replace("X = J, X", "X = Space, X").replace("AimS", "Horn = N\nAircraftPitchForward = Shift\nAircraftPitchBack = Ctrl\nAircraftGear = G\nAimS"), By::Tequila);
    assert!(reading::keys_state(&stock.keys).0);
    // Another engine takes the first line for what it says.
    let mut off = Read::default();
    reading::keys(&mut off, KEYS, By::Other);
    assert_eq!((left(&off, "bindings.ini"), off.left.len(), &off.keys), (("", "unread"), 1, &Keys::None));
}

/// The four actions of their engine that take the player's keys only where nothing else of his does.
#[test]
fn native_actions_with_a_key_of_their_own() {
    let native = |change: &[(&str, &str)], by: By| {
        let mut text = KEYS.to_string();
        for (from, to) in change {
            assert!(text.contains(from), "{from}");
            text = text.replace(from, to);
        }
        let mut read = Read::default();
        reading::keys(&mut read, &text, by);
        let of = |id: &str| word(&read, id).to_string();
        [of("suspect.native_actions"), of("suspect.native_shoulder_key"), of("suspect.native_dive_key"), of("suspect.native_throw_key"), of("suspect.native_vehicle_aim_key")]
    };
    let free = [("SwitchShoulder = X", "SwitchShoulder = U"), ("Dive = Ctrl", "Dive = none"), ("QuickThrow = G", "QuickThrow = Mouse4"), ("VehicleAim = Mouse2", "VehicleAim = Shift")];
    assert_eq!(native(&free, By::Tequila), ["on", "U", "none", "", ""], "a mouse button always presses its own, and one leans with Shift");
    assert_eq!(native(&[("NativeActions = 1", "NativeActions = 0"), free[0]], By::Tequila), ["", "", "", "", ""]);
    // A file from before them: on in Tequila's engine, and nobody knows in the others.
    let before = [("NativeActions = 1\n", ""), free[0]];
    assert_eq!((native(&before, By::Tequila)[1].as_str(), native(&before, By::Vodka)[1].as_str()), ("U", ""));
}

#[test]
fn coroq_with_something_of_everything() {
    let read = coroq(&coroq::Texts { graphics: COROQ.into(), ..Default::default() }, 0);
    says(&read, &[
        ("ui.language", "es"), ("graphics.upscaler", "fsr"), ("graphics.upscaler_mode", "quality"), ("graphics.sharpening", "0.3"), ("graphics.texture_bias", "2"), ("suspect.anisotropy", "8x"), ("graphics.fg_backend", "fsr"),
        ("graphics.latency_mode", "reflex_boost"), ("suspect.frame_warp_reach", "2.5"), ("display.frame_rate", "90"), ("display.background_fps", "60"), ("graphics.view_distance", "1.5"), ("suspect.crowd_density", "50%"),
        ("graphics.vignette", "off"), ("suspect.dark_edges", "off"), ("graphics.heatwave", "off"), ("graphics.rain_fix", "off"), ("graphics.water_disturber_order", "off"), ("graphics.mfg_unlocker", "off"),
        ("controls.first_person", "on"), ("controls.first_person_fov", "95"), ("suspect.host_ray_tracing", "off"), ("graphics.rt_ultra", "crisp"), ("graphics.rt_gi_ultra", "on"), ("graphics.dlss_nr", "on"),
        ("graphics.dlss_nr_intensity", "75"), ("suspect.neural_rendering_scale", "50%"), ("suspect.neural_rendering_style", "cinematic"), ("graphics.card_budget", "8192"), ("suspect.inflate_cache_mb", "0"), ("graphics.movies", "all"),
        ("controls.ds_ps5_feel", "auto"), ("meta.console", "series-x"), ("display.window_mode", "windowed"), ("display.hdr", "on"), ("display.hdr_auto", "on"), ("display.hdr_peak_nits", "1000"), ("display.no_tearing", "on"),
        ("suspect.audio_output", "surround"), ("graphics.motion_blur", "off"), ("graphics.directional_shadow_quality", "high"), ("display.gamma", "17"), ("suspect.game_hdr_peak", "800"),
    ]);
    assert_eq!(read.options.len(), 43, "{:?}", ids(&read));
    let mut told: Vec<_> = read.left.iter().map(|l| (l.old.as_str(), l.value.as_str(), l.why.as_str())).collect();
    told.sort_unstable();
    assert_eq!(told, [
        ("display.hdr_paper_white", "300", "none"), ("display.shape", "", "none"), ("dlss_nr_detail", "150", "value"), ("film_grain", "off", "none"), ("frame_rate_vrr", "on", "none"), ("graphics.json", "+3", "none"),
        ("texture_detail", "1", "unsure"), ("title_settings.resolution", "3840x2160", "unsure"), ("traffic_density", "70", "value"),
    ]);
}

/// A key that is not there, and one at its default, say nothing: neither is a choice, and the first changed between
/// versions.
#[test]
fn coroq_as_it_comes_says_nothing() {
    for format in ["coroq", "kelvaroq"] {
        let read = graphics(format, r#""updated_by": "launcher""#);
        assert!(!read.says(), "{:?} {:?}", read.options, read.left);
    }
    let read = graphics("coroq", r#""language": "en", "upscaler": null, "dlss_mode": "quality", "render_scale": 75, "sharpen": 0, "dlss_sharpener": "cas", "frame_generation": "off", "frame_generation_multiplier": 2, "frame_generator": null,
        "reflex": "on", "frame_rate_cap": 0, "texture_detail": 0, "texture_sharpness": "sharp", "anisotropic_filtering": "auto", "draw_distance": 100, "crowd_density": 100, "vignette": true, "rain_fix": true, "dlss_nr_style": "1", "mfg_unlocker": true,
        "ray_tracing_mode": "dxr", "skip_intro": "on", "vram_limit_mb": 0, "first_person_fov": 0, "process_priority": "normal", "display": { "mode": "borderless", "hdr": "off", "tearing": true, "hdr_peak": 0, "width": null }, "audio": { "channels": "auto" },
        "title_settings": { "motion_blur": "default", "frame_rate": "default", "lod_scale": null }"#);
    assert!(!read.says(), "{:?} {:?}", read.options, read.left);
    let read = overlay("[overlay]\nkey = \"Insert\"\ncycle_key = \"F9\"\nscale = 100\ncorner = \"top-left\"\nview = \"simple\"\nopacity = 88\nhidden = \"\"\nlarge_figure = \"displayed\"\nshader_badge = true\nalerts = \"auto\"\nbench_position = \"top-left\"\nbench_size = \"compact\"\nsimple_close = false\nsimple_background = true\n[keys]\n# The keyboard's stand-in pad\n[keys.aircraft]\nYawLeft = \"A\"\nYawRight = \"D\"\n[pad]\nmenu_open = \"auto\"\nignore_kbm = false\nbumper_yaw = false\n[mouse]\nenabled = true\nsensitivity = 1\nvehicle_camera = \"auto\"\nscope_sensitivity = same\nsteady_aim = 30\nvehicle_sensitivity = 1\n[sticks]\nleft_sensitivity = 100\nleft_curve = \"linear\"\n[on_foot]\nsprint_mode = \"tap\"\nwalk_scale = 0.4\naim = \"hold\"\n[steering]\nvehicle = \"key\"\nvehicle_speed = 0.5\nbike_lean = true\nkey_ramp = 120\ngas_ramp = 0\n[dualsense]\nadaptive_triggers = true\ntrigger_intensity = 100\nlight_bar = true\nhaptics = true\nvibration_intensity = 100\ntouchpad = \"swipes\"\n[prompts]\nstyle = \"auto\"\n[dlc]\nenabled = true\ndisabled = \"\"\n");
    assert!(!read.says() && read.notes.is_empty(), "{:?} {:?} {:?}", read.options, read.left, read.notes);
}

/// Each number and each word on its own scale, where two go by the same name.
#[test]
fn the_values_of_coroq_go_by_their_own_scale() {
    for (keys, id, want) in [
        (r#""texture_sharpness": "soft""#, "graphics.texture_bias", "1"),
        (r#""texture_sharpness": "off""#, "graphics.texture_bias", "2"),
        (r#""texture_detail": 2"#, "graphics.texture_detail", "2 levels down"),
        (r#""upscaler": "native""#, "graphics.upscaler", "off"),
        (r#""upscaler": "dlss""#, "graphics.upscaler", "dlss"),
        (r#""dlss_mode": "dlaa""#, "graphics.upscaler_mode", "native"),
        (r#""dlss_mode": " Performance ""#, "graphics.upscaler_mode", "perf"),
        (r#""dlss_mode": "ultra_performance""#, "graphics.upscaler_mode", "ultra-perf"),
        (r#""dlss_mode": "custom", "render_scale": 58"#, "graphics.upscaler_mode", "balanced"),
        (r#""dlss_mode": "custom", "render_scale": 100"#, "graphics.upscaler_mode", "native"),
        (r#""frame_generation": "on", "frame_generation_multiplier": 3"#, "graphics.fg_multiplier", "3x"),
        (r#""frame_generation": "on""#, "graphics.fg_multiplier", "2x"),
        (r#""frame_generator": "xess""#, "graphics.fg_backend", "xess"),
        (r#""reflex": "off""#, "graphics.latency_mode", "off"),
        (r#""reflex": "off", "frame_warp": true"#, "graphics.latency_mode", "frame_warp"),
        (r#""frame_warp_reach": 10"#, "suspect.frame_warp_reach", "1.0"),
        (r#""upscaler": "dlss", "sharpen": 1, "dlss_sharpener": "nis""#, "graphics.sharpen_mode", "nis"),
        (r#""upscaler": "xess", "sharpen": 1, "dlss_sharpener": "cas""#, "graphics.sharpen_mode", ""),
        (r#""frame_warp_reach": 25"#, "suspect.frame_warp_reach", "2.5"),
        (r#""frame_warp_reach": 5"#, "suspect.frame_warp_reach", ""),
        (r#""draw_distance": 125"#, "graphics.view_distance", "1.25"),
        (r#""draw_distance": 125, "title_settings": { "lod_scale": "default" }"#, "graphics.view_distance", "1.25"),
        (r#""draw_distance": 50"#, "graphics.lod_scale", "0.5"),
        (r#""draw_distance": 50, "title_settings": { "lod_scale": "1.5" }"#, "graphics.lod_scale", "1.5"),
        (r#""display": { "hdr": "auto" }"#, "suspect.hdr_with_windows", "on"),
        (r#""audio": { "channels": "stereo" }"#, "suspect.audio_output", "stereo"),
        (r#""language": "pt-BR""#, "ui.language", "pt-BR"),
        (r#""language": "zh-CN""#, "ui.language", "zh-CN"),
        (r#""frame_rate_cap": 30, "title_settings": { "frame_rate": "40" }"#, "display.frame_rate", "40"),
        (r#""frame_generation": "2x", "frame_rate_cap": 60, "frame_rate_cap_frames": "rendered""#, "display.frame_rate", "60"),
        (r#""zlib_cache_mb": "512""#, "suspect.inflate_cache_mb", "512"),
        (r#""dlss_nr_faces": "0""#, "graphics.dlss_nr_skin", "0"),
        (r#""dlss_nr_style": "0""#, "suspect.neural_rendering_style", "standard"),
        (r#""console_request": "series-s""#, "meta.console", "series-s"),
    ] {
        assert_eq!(word(&graphics("coroq", keys), id), want, "{keys}");
    }
    // Not the same thing here, or not with that value: said, and nothing is made of it.
    for (keys, old, value, why) in [
        (r#""dlss_mode": "custom", "render_scale": 60"#, "render_scale", "60", "value"),
        (r#""frame_generation": "8x""#, "frame_generation", "8x", "value"),
        (r#""frame_generation": "dynamic""#, "frame_generation", "dynamic", "value"),
        (r#""frame_generation": "2x", "frame_rate_cap": 120"#, "frame_rate_cap", "120", "value"),
        (r#""frame_generation": "2x", "background_frame_cap": 30"#, "background_frame_cap", "30", "value"),
        (r#""frame_rate_cap": 30"#, "frame_rate_cap", "30", "value"),
        (r#""draw_distance": 80"#, "draw_distance", "80%", "value"),
        (r#""draw_distance": 150, "title_settings": { "lod_scale": "2" }"#, "draw_distance", "150%", "value"),
        (r#""dlss_nr": "auto""#, "dlss_nr", "auto", "value"),
        (r#""dlss_nr_tone": "200""#, "dlss_nr_tone", "200", "value"),
        (r#""dlss_preset": "recommended""#, "dlss_preset", "recommended", "value"),
        (r#""upscaler": "fsr", "sharpen": 0.5, "fsr_sharpener": "nis""#, "fsr_sharpener", "nis", "value"),
        (r#""language": "it""#, "language", "it", "value"),
        (r#""frame_generation": "4x", "recommended": { "frame_generation": "4x" }"#, "frame_generation", "4x", "unsure"),
        (r#""display": { "width": 2560, "height": 1440 }"#, "display.width", "2560", "none"),
        (r#""rr_reflections": "raw""#, "rr_reflections", "raw", "none"),
    ] {
        let read = graphics("coroq", keys);
        assert_eq!(left(&read, old), (value, why), "{keys}");
        assert!(read.options.iter().all(|(id, _)| matches!(id.as_str(), "graphics.fg_multiplier" | "graphics.upscaler" | "graphics.sharpening" | "graphics.lod_scale")), "{keys}: {:?}", read.options);
    }
    // Kelvaroq came without the fix of the rain: there "off" was nobody's choice.
    assert_eq!(word(&graphics("coroq", r#""rain_fix": false"#), "graphics.rain_fix"), "off");
    assert!(!graphics("kelvaroq", r#""rain_fix": false, "dlss_nr_style": "0""#).says());
    assert_eq!(word(&graphics("kelvaroq", r#""dlss_nr_style": "1""#), "suspect.neural_rendering_style"), "natural");
}

#[test]
fn the_panel_the_controllers_and_the_keys_of_coroq() {
    let read = overlay(COROQ_OVERLAY);
    let want = [
        ("controls.ds_haptics", "off"), ("controls.ds_trigger_strength", "50"), ("controls.ds_triggers", "off"), ("controls.invert_y", "on"), ("controls.prompts", "keys"), ("controls.sensitivity", "1.25"),
        ("controls.vehicle_auto_center", "off"), ("suspect.left_stick_curve", "quadratic"), ("suspect.left_stick_sensitivity", "120%"), ("suspect.monitor_corner", "bottom-right"), ("suspect.monitor_cpu", "off"), ("suspect.monitor_key", "F3"),
        ("suspect.monitor_opacity", "85%"), ("suspect.monitor_scale", "125%"), ("suspect.pad_a", "B"), ("suspect.pad_b", "A"), ("ui.pad_chord", "off"),
    ];
    says(&read, &want);
    assert_eq!(ids(&read), want.map(|(id, _)| id));
    let mut told: Vec<_> = read.left.iter().map(|l| (l.old.as_str(), l.why.as_str())).collect();
    told.sort_unstable();
    assert_eq!(told, [
        ("dualsense.touchpad", "none"), ("dualsense.vibration_intensity", "none"), ("keys.MoveUp", "value"), ("keys.Sprint", "none"), ("keys.Y", "value"), ("keys.vehicle.A", "none"), ("mouse.enabled", "none"), ("mouse.scope_sensitivity", "none"), ("overlay.hidden.pools", "none"), ("overlay.key", "none"),
        ("overlay.view", "none"), ("pad.LT", "none"), ("pad.Triangle", "value"), ("pad.bumper_yaw", "none"), ("steering.vehicle", "none"),
    ]);
    let Keys::Listed { preset: "custom", keys } = &read.keys else { panic!("{:?}", read.keys) };
    let of = |action: &str| keys.iter().find(|(a, _)| a == action).map_or("", |(_, k)| k);
    // The buttons with a line of the player's, and the others with the keys that engine gives them.
    for (action, want) in [("sprint", "LShift"), ("enter_vehicle", "E"), ("weapon_wheel", "T"), ("menu", "Esc"), ("move_up", "W"), ("walk", "CapsLock"), ("reload", "LCtrl"), ("cancel", "Backspace"), ("jump", "R"), ("cover", "Q, Mouse5"),
        ("crouch", "LShift"), ("look_behind", "C, Mouse3"), ("view", "V"), ("dpad_left", "Left"), ("shoot_key", "Mouse1"), ("aim_key", "Mouse2"), ("move_left", "A"), ("focus", "none"), ("interact", "none")] {
        assert_eq!(of(action), want, "{action}: {keys:?}");
    }
    assert!(keys.iter().all(|(action, _)| action != "horn" && action != "headlights"));
    // Without a key of the player's there is nothing to bring, whatever else is in the section.
    assert_eq!(overlay("[keys]\nX = \"r\"\nMenu = \"Escape, P\"\nFirstPerson = \"B\"\n").keys, Keys::None);
    // The names that only that engine has, and the places of the keyboard on another one.
    let mut read = Read::default();
    coroq::overlay(&mut read, "[keys]\nView = \"F13, NumpadAdd\"\nLS = \"\"\n", &|scan| if scan == 0x11 { b'Z' } else { coroq::qwerty(scan) });
    let Keys::Listed { keys, .. } = &read.keys else { panic!("{:?}", read.keys) };
    for (action, want) in [("view", "0x7C, 0x6B"), ("crouch", "none"), ("move_up", "Z")] {
        assert!(keys.iter().any(|(a, k)| a == action && k == want), "{action}: {keys:?}");
    }
}

#[test]
fn the_launcher_of_coroq() {
    let texts = |settings: &str, graphics: &str| coroq::Texts { settings: settings.into(), graphics: graphics.into(), overlay: String::new() };
    // Series S by itself on a card with the memory for the other, and by need on one without it.
    let read = coroq(&texts(COROQ_SETTINGS, ""), 12282);
    assert_eq!((left(&read, "console"), left(&read, "streamBudget"), left(&read, "prepLevel"), left(&read, "reduceMotion")), (("series-s", "unsure"), ("3000", "unsure"), ("essential", "none"), ("on", "none")));
    assert_eq!((ids(&read), word(&read, "graphics.card_budget"), read.game.as_str()), (vec!["graphics.card_budget"], "6144", "GAME\\EXE"));
    assert_eq!(word(&coroq(&texts(COROQ_SETTINGS, ""), 8192), "meta.console"), "series-s");
    // What graphics.json asks for goes over it, and the launcher's limit of memory over that of graphics.json.
    let read = coroq(&texts(COROQ_SETTINGS, COROQ), 8192);
    assert_eq!((word(&read, "meta.console"), word(&read, "graphics.card_budget")), ("series-x", "6144"));
    assert_eq!(word(&coroq(&texts(r#"{"streamBudget":4000,"streamTuned":3000}"#, ""), 0), "graphics.stream_budget"), "4000");
    assert_eq!(word(&coroq(&texts(r#"{"streamBudget":3000,"streamTuned":3000,"streamPicked":true}"#, ""), 0), "graphics.stream_budget"), "3000");
    let read = coroq(&texts(r#"{"schema_version":3,"cardBudget":6144,"library":[{"path":"D:\\x"}]}"#, ""), 0);
    assert_eq!((read.notes.as_slice(), read.options.len(), read.game.as_str()), (&["newer"][..], 0, ""));
}

/// Every option of Tequila's table is one of these engines' or is told as left: nothing is lost without a word.
#[test]
fn values_out_of_range_are_left_and_said() {
    let read = ini("frame_rate = 5000\nhdr_paper_white = 9\ncrowd_density = 900%\nupscaler = ../../x\nmouse_sensitivity = 99\nframe_generation = 40x\ntree_quality = 7\nanisotropy = many\nsync_interval = 9\n");
    assert_eq!((read.options.len(), read.left.len()), (0, 9), "{:?} {:?}", read.options, read.left);
    assert!(read.left.iter().all(|l| l.why == if l.old == "hdr_paper_white" { "none" } else { "value" }), "{:?}", read.left);
    let read = reading::lmb("[display]\nframe_rate = -4\nresolution = \"9x9\"\n[controls]\nsensitivity = 1e9\n[addons]\nextra_ids = [\"../x\"]\n").unwrap();
    assert_eq!((read.options.len(), read.left.len()), (0, 4), "{:?} {:?}", read.options, read.left);
}

/// Cut anywhere, with bytes changed, or of another kind: no reader stops, and what they give is always valid.
#[test]
fn broken_and_half_written_files_stop_nothing() {
    let check = |read: &Read, what: &str| {
        for (id, word) in &read.options {
            assert!(reading::value_of(id, word).is_some(), "{what}: {id} = {word}");
        }
        assert!(read.left.iter().all(|l| l.value.chars().count() <= 40 && !l.value.contains('\\')), "{what}");
    };
    let all = |text: &str| {
        let what = &text.chars().skip(text.chars().count().saturating_sub(40)).collect::<String>();
        let mut read = Read::default();
        reading::ini(&mut read, text);
        reading::profile(&mut read, text, 12282);
        reading::keys(&mut read, text, By::Other);
        let _ = (reading::places(text), reading::keys_state(&read.keys), reading::put_keys(&mut UnifiedDoc::new(), &read.keys, Pad::Default));
        check(&read, what);
        check(&reading::bogdy(text, text), what);
        check(&reading::lmb_06(&Before07 { options: text.into(), settings: text.into(), controls: text.into(), menu: text.into(), bindings: text.into(), env: text.into(), game: text.into() }), what);
        for read in [reading::lmb(text), reading::shared(text)].into_iter().flatten() {
            check(&read, what);
        }
        let mut read = Read::default();
        let _ = (coroq::folder_of_game(text), coroq::is_overlay(text), coroq::graphics(&mut read, text));
        let _ = coroq::all(&mut read, &coroq::Texts { settings: text.into(), graphics: text.into(), overlay: text.into() }, 0, &key_at);
        reading::put_keys(&mut UnifiedDoc::new(), &read.keys, Pad::Classic);
        check(&read, what);
    };
    for text in [PROFILE, INI, KEYS, LMB_07, LMB_08, BOGDY, BOGDY_INI, COROQ, COROQ_OVERLAY, COROQ_SETTINGS] {
        for at in (0..text.len()).step_by(29).filter(|at| text.is_char_boundary(*at)) {
            all(&text[..at]);
            all(&format!("{}\0\u{fffd}=[{{\"{}", &text[..at], &text[at..]));
        }
    }
    all(&"= = =\n".repeat(500));
    all(&"[".repeat(3000));
    all(&format!("{{\"launch\":{}", "[".repeat(3000)));
    let many: String = (0..5000).map(|n| format!("name_{n} = 1\n")).collect();
    assert_eq!(ini(&many).left.len(), 200, "a page of nonsense is not told whole");
}

// ---- the folders ----

#[test]
fn they_are_found_by_themselves_and_ours_is_none_of_them() {
    let d = Desk::new("find");
    d.tequila();
    d.put("roaming\\app.skuza.vodka\\data\\7952987A\\settings.ini", "upscaler = dlss\n");
    d.put("local\\VIctoryBogdy\\launcher\\config.json", BOGDY);
    d.put("lmb-win64\\lmb.toml", LMB_08);
    d.put("old-lmb\\game-dir.txt", "GAME");
    d.put("portable\\launcher-config.json", "{ \"launch\": ");
    d.put("other\\options.ini", "of = another program\n");
    d.put("ours\\launcher\\config.json", "{}");
    d.put("roaming\\Coroq\\graphics.json", COROQ);
    d.put("roaming\\Kelvaroq\\overlay.toml", COROQ_OVERLAY);
    d.put("coroq-copy\\graphics.json", COROQ);
    d.put("coroq-copy\\overlay.toml", "[mouse]\n");
    std::fs::create_dir_all(d.at("empty\\app.tequila.launcher")).unwrap();
    let roots = Roots { roaming: Some(d.at("roaming")), local: Some(d.at("local")), near: vec![d.at("")] };
    let before = tree(&d.s.0.root);
    let found = find(&roots, &d.home(), &d.at("game").display().to_string(), &d.pc);
    let mut said: Vec<_> = found.iter().map(|f| (f.source, f.version.as_str(), f.problem.as_str(), f.at > 0)).collect();
    said.sort_unstable();
    assert_eq!(said, [("bogdy", "2.5.0", "", true), ("coroq", "", "", true), ("file", "", "", true), ("kelvaroq", "", "", true), ("lmb", "0.6", "", true), ("lmb", "0.8.1", "", true), ("tequila", "", "", true), ("tequila", "", "import_broken", false), ("vodka", "", "", true)]);
    assert_eq!(tree(&d.s.0.root), before);
    assert!(find(&Roots { roaming: Some(d.at("empty")), local: None, near: vec![d.at("nowhere")] }, &d.home(), "", &d.pc).is_empty(), "installed and never used");
}

/// The files of the game played last go over the general ones, each by itself.
#[test]
fn the_folder_of_coroq_and_of_kelvaroq() {
    let d = Desk::new("coroq");
    let name = hex::encode(Sha256::digest(home::GAME_EXE.to_lowercase()))[..16].to_string();
    let settings = COROQ_SETTINGS.replace("EXE", home::GAME_EXE);
    assert_eq!(coroq::folder_of_game(&settings.replace("GAME", "D:\\\\g")), Some(name.clone()));
    let read = |path: &str| gather(&d.place(path), Path::new(""), &d.pc).map(|(read, _)| read);
    let limit = |fps: u32, format: &str| format!("{{\"format\":\"{format}-graphics\",\"version\":1,\"frame_rate_cap\":{fps}}}");
    // Only the general ones, as a version of before the folders of each game has them; with a mark at the start.
    d.put("roaming\\Kelvaroq\\graphics.json", &format!("\u{feff}{}", limit(120, "kelvaroq")));
    d.put("roaming\\Kelvaroq\\overlay.toml", "\u{feff}[mouse]\ninvert_y = true\n");
    let of = read("roaming\\Kelvaroq").unwrap();
    assert_eq!((d.place("roaming\\Kelvaroq").source, word(&of, "display.frame_rate"), word(&of, "controls.invert_y"), of.notes.len()), ("kelvaroq", "120", "on", 0));
    // No launcher's file says which game: the one written last, and never a folder of another name.
    d.put(&format!("roaming\\Kelvaroq\\games\\{}\\graphics.json", "0123456789abcdef"), &limit(75, "kelvaroq"));
    d.put("roaming\\Kelvaroq\\games\\another\\graphics.json", &limit(90, "kelvaroq"));
    assert_eq!(word(&read("roaming\\Kelvaroq").unwrap(), "display.frame_rate"), "75");

    d.put("roaming\\Coroq\\settings", &settings);
    d.put("roaming\\Coroq\\graphics.json", &limit(120, "coroq"));
    d.put("roaming\\Coroq\\overlay.toml", "[mouse]\ninvert_y = true\n");
    d.put("roaming\\Coroq\\games\\0123456789abcdef\\graphics.json", &limit(90, "coroq"));
    assert_eq!(word(&read("roaming\\Coroq").unwrap(), "display.frame_rate"), "120", "the game played last has none of its own");
    d.put(&format!("roaming\\Coroq\\games\\{name}\\graphics.json"), &limit(60, "coroq"));
    let of = read("roaming\\Coroq").unwrap();
    assert_eq!((word(&of, "display.frame_rate"), word(&of, "controls.invert_y")), ("60", "on"));
    let look = d.look("roaming\\Coroq", &ALL).unwrap();
    assert!(look.source == "coroq" && look.game.there && Path::new(&look.game.path) == d.at("game"), "{look:?}");
    // One file by itself, and the one of the launcher for its whole folder.
    for (path, fps, source) in [("graphics.json", "120", "coroq"), ("settings", "60", "coroq"), ("games\\0123456789abcdef\\graphics.json", "90", "coroq")] {
        let path = format!("roaming\\Coroq\\{path}");
        assert_eq!((word(&read(&path).unwrap(), "display.frame_rate"), d.place(&path).source), (fps, source), "{path}");
    }
    d.put("sent\\overlay.toml", COROQ_OVERLAY);
    assert_eq!((d.place("sent\\overlay.toml").source, read("sent\\overlay.toml").unwrap().options.len()), ("file", 17));

    // Of a version still to come, half-written, of something else, or too large.
    let own = format!("roaming\\Coroq\\games\\{name}\\graphics.json");
    d.put(&own, r#"{"format":"coroq-graphics","version":2,"frame_rate_cap":60}"#);
    assert_eq!((read(&own).unwrap_err(), read("roaming\\Coroq").unwrap_err()), ("import_newer".into(), "import_newer".into()));
    for (text, why) in [(r#"{"format":"coroq-graphics","version":1,"fra"#, "import_broken"), (r#"{"format":"tequila-settings","version":1}"#, "import_unknown"), ("[]", "import_broken")] {
        d.put(&own, text);
        assert_eq!(read(&own).unwrap_err(), why, "{text}");
        let of = read("roaming\\Coroq").unwrap();
        assert_eq!((of.notes.as_slice(), word(&of, "display.frame_rate"), word(&of, "controls.invert_y")), (&["file_broken"][..], "", "on"), "{text}");
    }
    std::fs::write(d.at(&own), " ".repeat(MOST_INI as usize + 1)).unwrap();
    assert_eq!(read(&own).unwrap_err(), "import_large");
    d.put("sent\\overlay.toml", "[package]\nname = \"x\"\n");
    assert_eq!(read("sent\\overlay.toml").unwrap_err(), "import_unknown");
    d.put("broken\\Coroq\\graphics.json", "{");
    assert_eq!(read("broken\\Coroq").unwrap_err(), "import_broken");
    // The folder of the program, or anything else with that name, is not the one of its settings.
    d.put("programs\\Coroq\\Coroq.exe", "MZ");
    assert_eq!(what(&d.at("programs\\Coroq"), &d.home()).unwrap_err(), "import_unknown");
}

/// What it brings goes in the settings as it said, and its add-ons do not: they are on there by themselves.
#[test]
fn the_import_from_coroq() {
    let d = Desk::new("coroq-take");
    d.ours(OURS);
    d.put("Coroq\\settings", &COROQ_SETTINGS.replace("EXE", home::GAME_EXE));
    d.put("Coroq\\graphics.json", COROQ);
    d.put("Coroq\\overlay.toml", COROQ_OVERLAY);
    let theirs = tree(&d.at("Coroq"));
    let look = d.take("Coroq", &ALL).unwrap();
    assert!(look.keys.there && !look.keys.asks && !look.changes.iter().any(|c| c.key.starts_with("addons.")), "{look:?}");
    let doc = d.doc();
    for (id, want) in [("graphics.upscaler", "fsr"), ("graphics.view_distance", "1.5"), ("graphics.texture_bias", "2"), ("controls.sensitivity", "1.25"), ("controls.preset", "custom"), ("controls.bindings.weapon_wheel", "T"), ("controls.bindings.walk", "CapsLock"),
        ("suspect.monitor_key", "F3"), ("ui.pad_chord", "off"), ("overrides.SUSPECT_X", "1"), ("controls.bindings.map", "")] {
        assert_eq!(said(&doc, id), want, "{id}");
    }
    assert_eq!(Config::load(&d.home()).game_dir, d.at("game").display().to_string());
    assert_eq!(tree(&d.at("Coroq")), theirs);
    assert_eq!(d.look("Coroq", &ALL).unwrap().changes, [], "a second time there is nothing more to change");
}

/// Only what has a place here is worth offering, and a page is not made of a folder full of copies.
#[test]
fn what_is_offered_has_something_to_bring() {
    let d = Desk::new("offer");
    d.put("near\\a\\lmb.toml", "[meta]\nschema_version = 1\nlast_version = \"v0.8.1\"\n");
    d.put("near\\b\\lmb.toml", "[meta]\nlast_version = \"v0.8.1\"\n[graphics]\nshader_replace = \"on\"\n");
    d.put("near\\c\\lmb.toml", "[meta]\nlast_version = \"v0.8.1\"\ngame_dir = \"GAME\"\n");
    d.put("near\\d\\lmb.toml", LMB_08);
    let roots = Roots { roaming: None, local: None, near: vec![d.at("near")] };
    let brings = |game: &str| {
        let mut all: Vec<_> = find(&roots, &d.home(), game, &d.pc).into_iter().map(|f| (f.path.chars().last().unwrap(), f.brings)).collect();
        all.sort_unstable();
        all
    };
    assert_eq!(brings(""), [('a', false), ('b', false), ('c', true), ('d', true)], "a version, or only what has no place here, is nothing to bring");
    assert_eq!(brings(&d.at("game").display().to_string())[2], ('c', false), "the same folder of the game");
    // Looked at all the same, the first is said to be empty and the second what it has.
    assert_eq!(d.look("near\\a", &ALL).unwrap_err(), "import_empty");
    assert_eq!(d.look("near\\b", &ALL).unwrap().left.len(), 1);
    for n in 0..MOST_FOUND + 5 {
        d.put(&format!("near\\copy{n}\\lmb.toml"), LMB_08);
    }
    assert_eq!(find(&roots, &d.home(), "", &d.pc).len(), MOST_FOUND);
}

/// The reader of `suspect.toml`, that `lmb.toml` goes through, looks at a line again at each of its backslashes.
#[test]
fn a_file_made_to_be_slow_is_not() {
    let d = Desk::new("slow");
    let path = d.put("t\\lmb.toml", "");
    std::fs::write(&path, format!("[meta]\ncache_dir = \"{}\"\n", "\\\\".repeat(100_000))).unwrap();
    let start = std::time::Instant::now();
    assert_eq!(d.look("t", &ALL).unwrap_err(), "import_broken");
    std::fs::write(&path, format!("[meta]\n{}", format!("cache_dir = \"{}\"\n", "\\\\".repeat(4000)).repeat(MOST_TOML as usize / 8100))).unwrap();
    d.look("t", &ALL).unwrap_err();
    assert!(start.elapsed().as_secs() < 20, "{:?}", start.elapsed());
}

#[test]
fn a_folder_or_a_file_chosen_by_hand() {
    let d = Desk::new("what");
    d.tequila();
    d.ours("[graphics]\n");
    d.put("unpacked\\larp-more-better\\lmb.toml", LMB_08);
    d.put("sent\\mira.toml", LMB_08);
    d.put("sent\\mira.json", r#"{"format":"tequila-settings","version":1,"settings":{"upscaler":"fsr"}}"#);
    d.put("sent\\settings.ini", INI);
    d.put("sent\\my bindings.ini", KEYS.trim_start_matches("Enabled = 0\n"));
    d.put("sent\\run.exe", "MZ");
    d.put("sent\\notes.ini", "[a]\ncolor = blue\n");
    d.put("empty\\x\\y.txt", "");
    let kind = |path: &str| what(&d.at(path), &d.home()).and_then(|p| Ok((p.source, gather(&p, Path::new(""), &d.pc)?.0.options.len() > 1)));
    for (path, source) in [(TEQUILA, "tequila"), ("roaming\\app.tequila.launcher\\launcher-config.json", "tequila"), ("roaming\\app.tequila.launcher\\data\\7952987A\\settings.ini", "file"), ("roaming\\app.tequila.launcher\\data", "file"),
        ("unpacked", "lmb"), ("sent\\mira.toml", "lmb"), ("sent\\settings.ini", "file"), ("sent\\my bindings.ini", "file")] {
        assert_eq!(kind(path), Ok((source, true)), "{path}");
    }
    assert_eq!(kind("sent\\mira.json"), Ok(("tequila", false)));
    for (path, why) in [("ours", "import_own"), ("ours\\data\\suspect.toml", "import_own"), ("sent\\run.exe", "import_unknown"), ("sent\\notes.ini", "import_unknown"), ("empty", "import_unknown"), ("not there", "import_gone")] {
        assert_eq!(kind(path).unwrap_err(), why, "{path}");
    }
    assert_eq!(what(Path::new("relative"), &d.home()).unwrap_err(), "import_unknown");
    // Two in it: which one is for the player to say.
    d.put("two\\one\\lmb.toml", LMB_08);
    d.put("two\\other\\launcher-config.json", PROFILE);
    assert_eq!(kind("two").unwrap_err(), "import_several");
    assert_eq!(kind("two\\one"), Ok(("lmb", true)));
    // Too large, binary, or a link where a file was.
    std::fs::write(d.at("sent\\mira.toml"), vec![b'#'; MOST_TOML as usize + 1]).unwrap();
    assert_eq!(kind("sent\\mira.toml").unwrap_err(), "import_large");
    std::fs::write(d.at("sent\\settings.ini"), INI.encode_utf16().flat_map(u16::to_le_bytes).collect::<Vec<u8>>()).unwrap();
    assert_eq!(kind("sent\\settings.ini").unwrap_err(), "import_broken");
}

/// A path that a file names is not opened: it is said that the rest is somewhere else.
#[test]
fn where_the_rest_is_said_to_be_is_not_looked_in() {
    let d = Desk::new("paths");
    d.put("secret\\7952987A\\settings.ini", "upscaler = off\nmotion_blur = off\n");
    d.put("secret\\bindings.ini", KEYS);
    let of = |name: &str| d.at(name).display().to_string().replace('\\', "\\\\");
    d.put("t\\launcher-config.json", &format!(r#"{{"paths":{{"dataDir":"{}","bindings":"{}"}},"launch":{{"vsync":true}}}}"#, of("secret"), of("secret\\bindings.ini")));
    let look = d.look("t", &ALL).unwrap();
    assert_eq!((look.notes.as_slice(), look.changes.len(), look.keys.there), (&["data_elsewhere", "keys_elsewhere"][..], 1, false));
    // The keys beside the game are read where the game of ours is, which is a folder the player gave us.
    d.put("game\\bindings.ini", KEYS);
    d.put("t\\launcher-config.json", r#"{"paths":{"gameDir":"GAME"},"launch":{"vsync":true}}"#);
    assert_eq!(d.look("t", &ALL).unwrap().notes, ["keys_elsewhere"]);
    let (read, _) = gather(&d.place("t"), &d.at("game"), &d.pc).unwrap();
    assert!(matches!(read.keys, Keys::File(_)) && read.notes.is_empty());
}

#[test]
fn the_folder_of_the_game_only_on_a_drive_and_with_the_game() {
    let d = Desk::new("game");
    let game = d.at("game");
    for text in [game.display().to_string(), game.join(home::GAME_EXE).display().to_string(), game.display().to_string().replace('\\', "/")] {
        assert!(game_folder(&text).is_some_and(|g| same(&g, &game)), "{text}");
    }
    let over_the_net = game.display().to_string().replacen(':', "$", 1);
    for text in [String::new(), "game".into(), d.at("ours").display().to_string(), format!("\\\\localhost\\{over_the_net}"), format!("//localhost/{over_the_net}"), format!("\\\\?\\{}", game.display()), format!("{}\n", game.display())] {
        assert_eq!(game_folder(&text), None, "{text}");
    }
}

// ---- the import ----

const OURS: &str = "# mine\n[graphics]\nupscaler = \"fsr\"\nview_distance = \"1.25\"\n[controls]\npreset = \"custom\"\nbindings_rev = 2\nsensitivity = 0.5\n[controls.bindings]\njump = \"T\"\nmap = \"L\"\n[overrides]\nSUSPECT_X = \"1\"\n";

#[test]
fn a_look_writes_nothing_and_the_import_does_what_it_said() {
    let d = Desk::new("take");
    d.tequila();
    d.ours(OURS);
    let before = tree(&d.s.0.root);
    let look = d.look(TEQUILA, &ALL).unwrap();
    assert_eq!(tree(&d.s.0.root), before, "nothing is written");
    let change = |id: &str| look.changes.iter().find(|c| c.key == id).map(|c| (c.now.as_str(), c.then.as_str()));
    assert_eq!((change("graphics.upscaler"), change("display.vsync"), change("controls.sensitivity")), (Some(("fsr", "xess")), Some(("off", "on")), Some(("0.5", "2"))));
    assert!(look.keys.there && !look.keys.asks && look.keys.changes.len() > 5 && look.game.there && !look.game.ours && Path::new(&look.game.path) == d.at("game"));
    assert!(look.keys.changes.iter().any(|c| c.key == "controls.bindings.jump" && c.now == "T" && c.then == "J, X"), "each of them can be seen: {:?}", look.keys.changes);
    assert!(change("graphics.view_distance").is_none() && look.changes.iter().all(|c| !c.key.starts_with("overrides") && c.key != "meta.profile"));
    let (theirs, was) = (tree(&d.at("roaming")), d.doc());
    let done = d.take(TEQUILA, &ALL).unwrap();
    assert_eq!(done.changes, look.changes);
    assert_eq!(tree(&d.at("roaming")), theirs, "theirs is only read");
    let now = d.doc();
    for c in &look.changes {
        assert_eq!(said(&now, &c.key), if said(&now, &c.key) == "true" { "true".into() } else { c.then.clone() }, "{}", c.key);
    }
    assert_eq!((said(&now, "controls.bindings.jump"), said(&now, "graphics.view_distance"), said(&now, "overrides.SUSPECT_X")), ("J, X".into(), "1.25".into(), "1".into()));
    let cfg = Config::load(&d.home());
    assert!(cfg.import_seen && same(Path::new(&cfg.game_dir), &d.at("game")));
    // The same again changes nothing, and is said.
    let again = d.look(TEQUILA, &ALL).unwrap();
    assert_eq!((again.changes.len(), again.keys.changes.len()), (0, 0), "{:?}", again.changes);
    // Two ways back: the undo of the page, and the copy that was made before.
    settings::undo(&d.home()).unwrap();
    assert!(settings::told(&was, &d.doc()).is_empty(), "{:?}", settings::told(&was, &d.doc()));
    let copies = snapshots::list(&d.home());
    assert_eq!((copies.len(), copies[0].kind.as_str()), (1, "settings"));
    d.take(TEQUILA, &ALL).unwrap();
    snapshots::restore(&d.home(), &copies[0].id).unwrap();
    assert_eq!(std::fs::read_to_string(settings::path(&d.home())).unwrap(), OURS, "the player's comments too");
}

#[test]
fn each_group_can_be_left_out() {
    let d = Desk::new("groups");
    d.tequila();
    d.ours(OURS);
    let controls = |look: &Look| look.changes.iter().filter(|c| of_controls(&c.key)).count();
    let none = Ask { picture: false, controls: false, game: false, pad: None };
    let picture = d.look(TEQUILA, &Ask { picture: true, ..none }).unwrap();
    assert!(picture.changes.len() > 20 && controls(&picture) == 0 && picture.keys.changes.is_empty(), "{:?}", picture.changes);
    let keys = d.look(TEQUILA, &Ask { controls: true, ..none }).unwrap();
    assert!(keys.keys.changes.len() > 5 && controls(&keys) == keys.changes.len() && controls(&keys) > 10, "{:?}", keys.changes);
    assert!(["suspect.native_dive_key", "suspect.ds_lightbar_color", "controls.ds_haptics"].iter().all(|id| of_controls(id)) && !of_controls("suspect.monitor"));
    assert_eq!(d.take(TEQUILA, &none).unwrap_err(), "import_nothing");
    let before = std::fs::read(settings::path(&d.home())).unwrap();
    d.take(TEQUILA, &Ask { game: true, ..none }).unwrap();
    assert_eq!(std::fs::read(settings::path(&d.home())).unwrap(), before);
    assert!(Config::load(&d.home()).game_ok());
    d.take(TEQUILA, &Ask { controls: true, ..none }).unwrap();
    assert_eq!((said(&d.doc(), "graphics.upscaler"), said(&d.doc(), "controls.bindings.jump")), ("fsr".into(), "J, X".into()));
}

#[test]
fn whatever_goes_wrong_leaves_the_settings_as_they_were() {
    let d = Desk::new("wrong");
    d.tequila();
    d.ours(OURS);
    let untouched = || {
        assert_eq!(std::fs::read_to_string(settings::path(&d.home())).unwrap(), OURS);
        assert!(!d.home().config_file().exists() && snapshots::list(&d.home()).is_empty());
    };
    // Cancelled: a look is all there was.
    let stamp = d.look(TEQUILA, &ALL).unwrap().stamp;
    let take_with = |ask: &Ask, stamp: &str| d.with(|here| take(&d.place(TEQUILA), ask, stamp, here)).unwrap_err();
    untouched();
    // The game runs.
    let running = settings::using(&settings::path(&d.home()));
    assert_eq!(take_with(&ALL, &stamp), "settings_running");
    drop(running);
    untouched();
    // The files, the settings or what was asked are not those that were looked at.
    assert_eq!(take_with(&Ask { picture: false, ..ALL }, &stamp), "import_changed");
    d.put("roaming\\app.tequila.launcher\\data\\7952987A\\settings.ini", "upscaler = off\n");
    assert_eq!(take_with(&ALL, &stamp), "import_changed");
    untouched();
    // The keys nobody touched, without the game's setting.
    d.put("roaming\\app.tequila.launcher\\bindings.ini", "Prompts = xbox\n");
    let look = d.look(TEQUILA, &Ask { pad: None, ..ALL }).unwrap();
    assert!(look.keys.asks && look.keys.changes.is_empty());
    assert_eq!(take_with(&Ask { pad: None, ..ALL }, &look.stamp), "import_pad");
    untouched();
    // The launcher's own file cannot be written: the settings go back.
    std::fs::create_dir_all(d.home().config_file()).unwrap();
    let stamp = d.look(TEQUILA, &ALL).unwrap().stamp;
    let files = || tree(&d.at("ours")).into_iter().filter(|(path, _)| path.parent().is_some_and(|dir| [d.home().data(), d.home().launcher()].iter().any(|own| own == dir)) && path.extension().is_none_or(|e| e != "lock")).collect::<Vec<_>>();
    let before = files();
    assert!(before.iter().any(|(_, bytes)| bytes == OURS.as_bytes()));
    d.with(|here| take(&d.place(TEQUILA), &ALL, &stamp, here)).unwrap_err();
    assert_eq!(files(), before, "to the byte, and nothing of it to undo");
}

#[test]
fn a_player_without_settings_yet_is_offered_it_once() {
    let d = Desk::new("first");
    d.put("lmb\\lmb.toml", LMB_08);
    assert!(offered(&Config::default(), &d.doc()) && !offered(&Config { import_seen: true, ..Config::default() }, &d.doc()));
    assert!(offered(&Config::default(), &UnifiedDoc::parse("[meta]\nschema_version = 1\n[graphics]\nupscaler = \"dlss\"\n[addons]\nultimate_edition = true\n")), "defaults written out");
    let mut new = UnifiedDoc::new();
    settings::set_pc_keys(&mut new);
    assert!(offered(&Config::default(), &new), "the keys of a new install are not the player's choice");
    assert!(!offered(&Config::default(), &UnifiedDoc::parse(OURS)));
    d.take("lmb", &ALL).unwrap();
    let doc = d.doc();
    assert_eq!((said(&doc, "display.frame_rate"), said(&doc, "controls.bindings.jump"), said(&doc, "controls.sensitivity")), ("117".into(), "J, Mouse5".into(), "1.5".into()));
    assert!(!offered(&Config::load(&d.home()), &UnifiedDoc::new()) && Config::load(&d.home()).game_ok());
    settings::undo(&d.home()).unwrap();
    assert_eq!(said(&d.doc(), "display.frame_rate"), "0");
}

/// What the card cannot do stays as the player has it, and DLSS becomes what works there.
#[test]
fn an_older_card_keeps_what_it_can_do() {
    let mut d = Desk::new("card");
    d.pc = pc(Arch::TuringGtx);
    d.put("lmb\\lmb.toml", "[graphics]\nupscaler = \"dlss\"\ndlss_preset = \"l\"\nrt_ultra = \"crisp\"\nvignette = false\n[graphics.game]\nrr_preset = \"d\"\n[raw_block]\nbvh_quality = \"ultra\"\n");
    let look = d.look("lmb", &ALL).unwrap();
    let mut kept = look.kept.clone();
    kept.sort_unstable();
    assert_eq!(kept, ["graphics.dlss_preset", "graphics.game.rr_preset", "graphics.rt_ultra", "raw_block.bvh_quality"]);
    assert_eq!(look.changes.iter().map(|c| c.key.as_str()).collect::<Vec<_>>(), ["graphics.vignette"]);
    d.put("t\\settings.ini", "upscaler = dlss\nframe_rate = 60\n");
    d.ours("[graphics]\nupscaler = \"off\"\n");
    assert!(d.look("t", &ALL).unwrap().changes.iter().any(|c| c.key == "graphics.upscaler" && c.then == "fsr"));
    d.ours("[graphics]\nupscaler = \"xess\"\n");
    assert!(d.look("t", &ALL).unwrap().changes.iter().all(|c| c.key != "graphics.upscaler"));
}

/// What a page shows and a report could take of an import: no path, no account, no value of a variable.
#[test]
fn nothing_private_is_given_out() {
    let d = Desk::new("private");
    d.tequila();
    d.put("lmb\\lmb.toml", LMB_07);
    d.put("local\\VIctoryBogdy\\launcher\\config.json", BOGDY);
    d.put("Coroq\\settings", &COROQ_SETTINGS.replace("EXE", home::GAME_EXE));
    d.put("Coroq\\graphics.json", COROQ);
    d.put("Coroq\\overlay.toml", COROQ_OVERLAY);
    for path in [TEQUILA, "lmb", "local\\VIctoryBogdy", "Coroq"] {
        let mut look = d.take(path, &ALL).unwrap();
        // The folder of the game is said whole, for the player to know which one it is: one seen on this PC.
        let game = std::mem::take(&mut look.game.path);
        assert!(game.is_empty() || Path::new(&game) == d.at("game"), "{path}: {game}");
        let said = serde_json::to_string(&look).unwrap();
        for secret in ["Secret", "secret", "SECRET1", "preorderpack", "123456789012345678", "Mira", ":\\\\", "https"] {
            assert!(!said.contains(secret), "{path}: {secret} in {said}");
        }
        let ours = std::fs::read_to_string(settings::path(&d.home())).unwrap();
        assert!(!ours.contains("Secret") && !ours.contains("secret-screen") && !ours.contains("LARP_"), "{path}: {ours}");
    }
}
