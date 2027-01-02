// SPDX-License-Identifier: GPL-3.0-or-later
//! The settings of another launcher (Tequila, VODKA, larp-more-better, VIctory Bogdy, Coroq, Kelvaroq), brought when
//! the player asks: found on this PC or chosen by hand, looked at first, and put in one change that can be undone. The
//! first page reads them too, to offer them, while the player has chosen nothing here and has not answered that
//! ([`offered`]).
//!
//! Its files are only read, each up to a size. A path written in them is never opened: where they say that the rest is
//! in another folder the player is told so. The one exception is the game's folder, offered when it is on a drive of
//! this PC and holds the game. What each file says is `reading`'s; every value goes through the tables of the options.

use crate::carry::Left;
use crate::gpu::Pc;
use crate::home::{self, Config, Home};
use crate::old_keys::Pad;
use crate::settings::{self, fit, Change};
use crate::tools::snapshots::{self, Difference};
use reading::{By, Keys, Read};
use serde::{Deserialize, Serialize};
use sha2::{Digest, Sha256};
use std::path::{Path, PathBuf};
use suspect_settings_core::own::{self, OWN};
use suspect_settings_core::share::{Needs, ROWS};
use suspect_settings_core::toml::{migrate_in_place, UnifiedDoc};

mod reading;

const TITLE_ID: &str = "7952987A";
/// Files of settings are a few pages.
const MOST_INI: u64 = 1 << 20;
const MOST_TOML: u64 = 256 << 10;
/// Of `lmb.toml`: its reader looks at a line from its start again at each backslash.
const MOST_LINE: usize = 8 << 10;
const MOST_KEYS: u64 = 256 << 10;
/// Of a folder that is not theirs, the entries that are looked at.
const MOST_NEAR: usize = 300;
/// The launchers that are read to list them.
const MOST_FOUND: usize = 16;

#[derive(Clone, Debug, PartialEq)]
enum Kind {
    /// The folder of Tequila or VODKA.
    Profile,
    /// 0.7 and later of larp-more-better: its one file.
    Toml(PathBuf),
    /// Its ini files of before.
    Before07,
    Bogdy,
    /// The folder of Coroq or Kelvaroq.
    Coroq,
    /// A file by itself.
    Ini(PathBuf),
    Keys(PathBuf),
    Shared(PathBuf),
    /// Coroq's `graphics.json` or `overlay.toml`.
    OfCoroq(PathBuf),
}

/// Where another launcher has its settings.
#[derive(Clone, Debug, PartialEq)]
pub struct Place {
    /// "tequila", "vodka", "lmb", "bogdy", "coroq", "kelvaroq", or "file" where it is not known whose the files are.
    source: &'static str,
    base: PathBuf,
    kind: Kind,
}

/// One found on this PC.
#[derive(Serialize, Clone, Debug)]
pub struct Found {
    pub source: &'static str,
    /// What [`what`] takes again. For the window to give back, not to show.
    pub path: String,
    pub version: String,
    /// When its settings were last written (seconds since 1970).
    pub at: u64,
    /// Why it cannot be read ("": it can).
    pub problem: String,
    /// Something of it has a place here: what is worth offering.
    pub brings: bool,
}

/// What the player wants of it.
#[derive(Deserialize, Clone, Copy, Debug)]
pub struct Ask {
    /// Graphics, display and whatever is not of the controls.
    pub picture: bool,
    pub controls: bool,
    pub game: bool,
    /// The game's own control setting, for keys that went by it.
    pub pad: Option<Pad>,
}

#[derive(Serialize, Clone, Debug, Default, PartialEq)]
pub struct KeysLook {
    pub there: bool,
    /// They went by the game's control setting, which the player has to say.
    pub asks: bool,
    /// All of them have a place here.
    pub whole: bool,
    /// The actions whose keys change.
    pub changes: Vec<Difference>,
}

#[derive(Serialize, Clone, Debug, Default, PartialEq)]
pub struct GameLook {
    /// It names a folder with the game that is not ours already.
    pub there: bool,
    /// Where it is: a folder of this PC that has been seen to hold the game.
    pub path: String,
    /// The player has one set here.
    pub ours: bool,
}

/// What an import does: before it is done, and afterwards its result.
#[derive(Serialize, Clone, Debug)]
pub struct Look {
    pub source: &'static str,
    pub version: String,
    pub at: u64,
    pub changes: Vec<Difference>,
    /// Options that stay as they are because of this card.
    pub kept: Vec<String>,
    /// What has no place here: "none" (no such option), "value" (not with that value), "taken" (a native action whose
    /// key has another use), "unsure" (that launcher wrote it by itself) or "unread" (a file of keys that does not read).
    pub left: Vec<Left>,
    pub keys: KeysLook,
    pub game: GameLook,
    pub notes: Vec<&'static str>,
    /// Says that nothing moved between the look and the import.
    pub stamp: String,
}

/// The PC and the player's settings as they are now.
pub struct Here<'a> {
    pub home: &'a Home,
    pub game_dir: &'a str,
    pub doc: &'a UnifiedDoc,
    pub pc: &'a Pc,
}

// ---- where ----

/// The folders to look for them in.
pub struct Roots {
    pub roaming: Option<PathBuf>,
    pub local: Option<PathBuf>,
    /// Folders where a launcher without a place of its own may be beside this one or the game.
    pub near: Vec<PathBuf>,
}

pub fn roots(cfg: &Config) -> Roots {
    let folder = |name: &str| std::env::var_os(name).map(PathBuf::from).filter(|p| p.is_absolute());
    let game = Path::new(&cfg.game_dir);
    let near = [Some(game).filter(|_| cfg.game_ok()).and_then(Path::parent).map(Path::to_path_buf), std::env::current_exe().ok().and_then(|e| Some(e.parent()?.parent()?.to_path_buf()))];
    Roots { roaming: folder("APPDATA"), local: folder("LOCALAPPDATA"), near: near.into_iter().flatten().collect() }
}

pub(crate) fn same(a: &Path, b: &Path) -> bool {
    let plain = |p: &Path| p.to_string_lossy().replace('/', "\\").trim_end_matches('\\').to_ascii_lowercase();
    !a.as_os_str().is_empty() && plain(a) == plain(b)
}

fn title_file(data: &Path, name: &str) -> PathBuf {
    data.join(TITLE_ID).join(name)
}

/// Whose folder it is, by the names of its files. `None`: nobody's we know.
fn folder(dir: &Path, own: &Home) -> Option<Result<Place, String>> {
    let has = |name: &str| dir.join(name).is_file();
    let place = |source, kind| Some(Ok(Place { source, base: dir.to_path_buf(), kind }));
    let named = |name: &str| dir.file_name().is_some_and(|n| n.eq_ignore_ascii_case(name));
    if same(dir, &own.root) || same(dir, &own.data()) || has("suspect.toml") || has("data\\suspect.toml") {
        return Some(Err("import_own".into()));
    }
    if has("lmb.toml") {
        return place("lmb", Kind::Toml(dir.join("lmb.toml")));
    }
    if has("vodka-portable.txt") || named("app.skuza.vodka") {
        return place("vodka", Kind::Profile);
    }
    if has("launcher-config.json") || has("tequila-portable.txt") || named("app.tequila.launcher") {
        return place("tequila", Kind::Profile);
    }
    if has("launcher\\config.json") || named("VIctoryBogdy") {
        // The folders of the versions are inside there, and beside it in ours.
        return if dir.join("launcher\\versions").is_dir() || named("VIctoryBogdy") { place("bogdy", Kind::Bogdy) } else { Some(Err("import_own".into())) };
    }
    let of_coroq = has("graphics.json") || has("overlay.toml");
    if (has("graphics.json") && has("overlay.toml")) || (coroq_or_not(dir) != "file" && (of_coroq || has("settings"))) || ((named("Coroq") || named("Kelvaroq")) && dir.join("games").is_dir()) {
        return place(coroq_or_not(dir), Kind::Coroq);
    }
    if has("game-dir.txt") || (has("options.ini") && (has("env.ini") || dir.join("data").is_dir())) {
        return place("lmb", Kind::Before07);
    }
    None
}

/// "coroq" or "kelvaroq", by the name of the nearest folder that has one of the two, or "file". Their files are the
/// same but for a name inside.
fn coroq_or_not(path: &Path) -> &'static str {
    let named = |name: &str| ["coroq", "kelvaroq"].into_iter().find(|n| name.eq_ignore_ascii_case(n));
    path.ancestors().filter_map(Path::file_name).find_map(|n| named(&n.to_string_lossy())).unwrap_or("file")
}

/// What the player chose: a folder, the one inside it that is a launcher's, or a file.
pub fn what(picked: &Path, own: &Home) -> Result<Place, String> {
    let meta = if picked.is_absolute() { std::fs::symlink_metadata(picked).map_err(|_| "import_gone")? } else { return Err("import_unknown".into()) };
    if std::fs::metadata(picked).is_ok_and(|m| m.is_dir()) {
        if let Some(found) = folder(picked, own) {
            return found;
        }
        for path in [title_file(picked, "settings.ini"), title_file(&picked.join("data"), "settings.ini"), picked.join("settings.ini")] {
            if path.is_file() {
                return Ok(Place { source: "file", base: picked.to_path_buf(), kind: Kind::Ini(path) });
            }
        }
        if picked.join("bindings.ini").is_file() {
            return Ok(Place { source: "file", base: picked.to_path_buf(), kind: Kind::Keys(picked.join("bindings.ini")) });
        }
        // What was unpacked is often in a folder of its own.
        let mut inside: Vec<Place> = inside(picked).filter_map(|dir| folder(&dir, own)?.ok()).take(2).collect();
        return match inside.len() {
            0 => Err("import_unknown".into()),
            1 => Ok(inside.remove(0)),
            _ => Err("import_several".into()),
        };
    }
    if !meta.is_file() {
        return Err("import_unknown".into());
    }
    let name = picked.file_name().unwrap_or_default().to_string_lossy().to_ascii_lowercase();
    let parent = picked.parent().unwrap_or(picked);
    let alone = |kind| Ok(Place { source: "file", base: parent.to_path_buf(), kind });
    match name.rsplit_once('.').map(|(_, end)| end).unwrap_or_default() {
        _ if name == "suspect.toml" => Err("import_own".into()),
        _ if name == "settings" => folder(parent, own).unwrap_or(Err("import_unknown".into())),
        _ if name == "graphics.json" || name == "overlay.toml" => Ok(Place { source: coroq_or_not(parent), base: parent.to_path_buf(), kind: Kind::OfCoroq(picked.to_path_buf()) }),
        "toml" => Ok(Place { source: "lmb", base: parent.to_path_buf(), kind: Kind::Toml(picked.to_path_buf()) }),
        "json" if name == "launcher-config.json" => folder(parent, own).unwrap_or(Err("import_unknown".into())),
        "json" if name == "config.json" => parent.parent().and_then(|root| folder(root, own)).unwrap_or(Err("import_unknown".into())),
        "json" => Ok(Place { source: "tequila", base: parent.to_path_buf(), kind: Kind::Shared(picked.to_path_buf()) }),
        "ini" if name == "options.ini" => Ok(Place { source: "lmb", base: parent.to_path_buf(), kind: Kind::Before07 }),
        "ini" => alone(if name.contains("binding") { Kind::Keys(picked.to_path_buf()) } else { Kind::Ini(picked.to_path_buf()) }),
        "txt" if name == "game-dir.txt" => Ok(Place { source: "lmb", base: parent.to_path_buf(), kind: Kind::Before07 }),
        _ => Err("import_unknown".into()),
    }
}

fn inside(dir: &Path) -> impl Iterator<Item = PathBuf> {
    std::fs::read_dir(dir).into_iter().flatten().flatten().take(MOST_NEAR).filter(|e| e.file_type().is_ok_and(|t| t.is_dir())).map(|e| e.path())
}

/// The other launchers of this PC, by the folders they always use and by their files near this one and the game.
pub fn find(roots: &Roots, home: &Home, game_dir: &str, pc: &Pc) -> Vec<Found> {
    let known = [(&roots.roaming, "app.tequila.launcher"), (&roots.roaming, "app.skuza.vodka"), (&roots.local, "VIctoryBogdy"), (&roots.roaming, "Coroq"), (&roots.roaming, "Kelvaroq")];
    let mut dirs: Vec<PathBuf> = known.iter().filter_map(|(root, name)| Some(root.as_ref()?.join(name))).filter(|d| d.is_dir()).collect();
    if home::game_folder_ok(Path::new(game_dir)) {
        dirs.push(game_dir.into());
    }
    dirs.extend(roots.near.iter().flat_map(|near| inside(near)));
    let mut found: Vec<(Place, Found)> = Vec::new();
    for dir in dirs {
        if found.len() == MOST_FOUND {
            break;
        }
        let Some(Ok(place)) = folder(&dir, home) else { continue };
        if found.iter().any(|(there, _)| same(&there.base, &place.base)) {
            continue;
        }
        let one = |version, at, problem, brings| Found { source: place.source, path: dir.display().to_string(), version, at, problem, brings };
        let one = match gather(&place, Path::new(game_dir), pc) {
            Ok((read, at)) if read.any() => {
                let brings = read.brings() || new_folder(&read, game_dir).is_some();
                one(read.version, at, String::new(), brings)
            }
            // Installed and never used.
            Ok(_) => continue,
            Err(e) => one(String::new(), 0, e, false),
        };
        found.push((place, one));
    }
    found.into_iter().map(|(_, one)| one).collect()
}

/// Whether to offer them by itself: once, and only to who has chosen nothing here yet.
pub fn offered(cfg: &Config, doc: &UnifiedDoc) -> bool {
    // An add-on turns itself on by the game's files, and a new install has the keys of a PC.
    let ours = |d: &Difference| d.key.starts_with("addons.") || settings::PC_KEYS.contains(&(d.key.as_str(), d.then.as_str()));
    !cfg.import_seen && settings::told(&UnifiedDoc::new(), doc).iter().all(ours)
}

// ---- the files ----

/// What is read of one place, with when the last of its files was written.
#[derive(Default)]
struct Files {
    at: u64,
    failed: Option<String>,
}

impl Files {
    /// The text of a file. `None`: it is not there, or it is no plain file.
    fn text(&mut self, path: &Path, most: u64) -> Result<Option<String>, String> {
        use std::io::Read as _;
        let Ok(meta) = std::fs::symlink_metadata(path) else { return Ok(None) };
        if !meta.is_file() {
            return Ok(None);
        }
        let mut bytes = Vec::new();
        std::fs::File::open(path).and_then(|f| f.take(most + 1).read_to_end(&mut bytes)).map_err(|_| "import_read")?;
        if bytes.len() as u64 > most {
            return Err("import_large".into());
        }
        if bytes.contains(&0) {
            return Err("import_broken".into());
        }
        let written = meta.modified().ok().and_then(|t| t.duration_since(std::time::UNIX_EPOCH).ok()).map_or(0, |d| d.as_secs());
        self.at = self.at.max(written);
        Ok(Some(String::from_utf8_lossy(&bytes).into_owned()))
    }

    /// One of several files: the others are read without it.
    fn one_of(&mut self, path: &Path, most: u64) -> String {
        self.text(path, most).unwrap_or_else(|e| {
            self.failed.get_or_insert(e);
            None
        }).unwrap_or_default()
    }
}

/// The folder in `games` of a Coroq that has the options of the game played last: its own name for that game's, or the
/// one written last where the launcher does not say it.
fn game_of_coroq(base: &Path, settings: &str) -> Option<PathBuf> {
    let games = base.join("games");
    let own = |dir: &PathBuf| dir.file_name().is_some_and(|n| n.len() == 16 && n.to_string_lossy().bytes().all(|b| b.is_ascii_hexdigit()));
    let written = |dir: &PathBuf| ["graphics.json", "overlay.toml"].iter().filter_map(|n| std::fs::symlink_metadata(dir.join(n)).ok()?.modified().ok()).max();
    match reading::coroq::folder_of_game(settings) {
        Some(name) => Some(games.join(name)),
        None => inside(&games).filter(own).filter_map(|dir| Some((written(&dir)?, dir))).max().map(|(_, dir)| dir),
    }
}

/// The key in a place of the keyboard, by its scan code, as the player's keyboard has it.
fn key_at(scan: u8) -> u8 {
    #[cfg(all(windows, not(test)))]
    {
        #[link(name = "user32")]
        extern "system" {
            fn MapVirtualKeyW(code: u32, map: u32) -> u32;
        }
        // SAFETY: two numbers in and one out; 1 is MAPVK_VSC_TO_VK.
        let vk = unsafe { MapVirtualKeyW(u32::from(scan), 1) };
        if let Some(vk) = u8::try_from(vk).ok().filter(|vk| (1..255).contains(vk)) {
            return vk;
        }
    }
    reading::coroq::qwerty(scan)
}

/// Reads a place. The game's folder of ours is looked in too, where Tequila keeps the keys: by our own path.
fn gather(place: &Place, game: &Path, pc: &Pc) -> Result<(Read, u64), String> {
    let mut files = Files::default();
    let mut read = Read::default();
    let base = &place.base;
    match &place.kind {
        Kind::Profile => {
            let config = files.one_of(&base.join("launcher-config.json"), MOST_INI);
            if !config.is_empty() {
                reading::profile(&mut read, &config, settings::card_memory(pc));
            }
            let [data, keys, their_game] = reading::places(&config).map(PathBuf::from);
            let beside = game.join("data");
            let dir = if same(&data, &beside) { beside } else { base.join("data") };
            if !data.as_os_str().is_empty() && !same(&data, &dir) {
                read.notes.push("data_elsewhere");
            }
            let settings = files.one_of(&title_file(&dir, "settings.ini"), MOST_INI);
            if !settings.is_empty() {
                reading::ini(&mut read, &settings);
            }
            let with_the_game = game.join("bindings.ini");
            let asked = if keys.as_os_str().is_empty() && !their_game.as_os_str().is_empty() { their_game.join("bindings.ini") } else { keys };
            let mut text = if same(&asked, &with_the_game) { files.one_of(&with_the_game, MOST_KEYS) } else { String::new() };
            for path in [base.join("bindings.ini"), dir.join("bindings.ini")] {
                if text.is_empty() {
                    text = files.one_of(&path, MOST_KEYS);
                }
            }
            if !text.is_empty() {
                reading::keys(&mut read, &text, if place.source == "tequila" { By::Tequila } else { By::Vodka });
            } else if !asked.as_os_str().is_empty() {
                read.notes.push("keys_elsewhere");
            }
        }
        Kind::Toml(path) => {
            let text = files.text(path, MOST_TOML)?.ok_or("import_gone")?;
            if text.lines().any(|line| line.len() > MOST_LINE) {
                return Err("import_broken".into());
            }
            read = reading::lmb(&text)?;
        }
        Kind::Before07 => {
            let data = base.join("data");
            let all = reading::Before07 {
                options: files.one_of(&base.join("options.ini"), MOST_INI),
                settings: files.one_of(&title_file(&data, "settings.ini"), MOST_INI),
                controls: files.one_of(&title_file(&data, "controls.ini"), MOST_INI),
                menu: files.one_of(&title_file(&data, "menu_style.ini"), MOST_INI),
                bindings: files.one_of(&base.join("bindings.ini"), MOST_KEYS),
                env: files.one_of(&base.join("env.ini"), MOST_INI),
                game: files.one_of(&base.join("game-dir.txt"), MOST_KEYS).lines().next().unwrap_or_default().into(),
            };
            read = reading::lmb_06(&all);
        }
        Kind::Bogdy => {
            let config = files.one_of(&base.join("launcher\\config.json"), MOST_INI);
            let settings = files.one_of(&title_file(&base.join("data"), "settings.ini"), MOST_INI);
            read = reading::bogdy(&config, &settings);
            // The file's name of the version is only compared with those of the folders that are there.
            let dirs: Vec<PathBuf> = inside(&base.join("launcher\\versions")).collect();
            let named = |dir: &&PathBuf| dir.file_name().is_some_and(|n| n.to_string_lossy().trim_start_matches(['v', 'V']) == read.version);
            let keys = dirs.iter().find(named).map(|dir| files.one_of(&dir.join("bindings.ini"), MOST_KEYS)).unwrap_or_default();
            if !keys.is_empty() {
                reading::keys(&mut read, &keys, By::Other);
            }
        }
        Kind::Coroq => {
            let settings = files.one_of(&base.join("settings"), MOST_INI);
            let game = game_of_coroq(base, &settings);
            // Those of a game go over the general ones, which are what a new game starts from.
            let mut text = |name: &str| {
                let own = game.as_ref().map(|dir| dir.join(name)).filter(|path| path.is_file());
                files.one_of(&own.unwrap_or_else(|| base.join(name)), MOST_INI)
            };
            let texts = reading::coroq::Texts { graphics: text("graphics.json"), overlay: text("overlay.toml"), settings };
            if reading::coroq::all(&mut read, &texts, settings::card_memory(pc), &key_at)? {
                files.failed.get_or_insert("import_broken".into());
            }
        }
        Kind::OfCoroq(path) => {
            let text = files.text(path, MOST_INI)?.ok_or("import_gone")?;
            if path.extension().is_some_and(|e| e.eq_ignore_ascii_case("json")) {
                reading::coroq::graphics(&mut read, &text)?;
            } else if reading::coroq::is_overlay(&text) {
                reading::coroq::overlay(&mut read, &text, &key_at);
            } else {
                return Err("import_unknown".into());
            }
        }
        Kind::Ini(path) => {
            let text = files.text(path, MOST_INI)?.ok_or("import_gone")?;
            if !reading::is_ini(&text) {
                return Err("import_unknown".into());
            }
            if reading::is_keys(&text) {
                reading::keys(&mut read, &text, By::Other);
            } else {
                reading::ini(&mut read, &text);
                if read.options.is_empty() && read.left.iter().all(|l| l.why == "none") && !read.left.is_empty() {
                    return Err("import_unknown".into());
                }
            }
        }
        Kind::Keys(path) => {
            let text = files.text(path, MOST_KEYS)?.ok_or("import_gone")?;
            reading::keys(&mut read, &text, By::Other);
            if read.keys == Keys::None {
                return Err("import_keys".into());
            }
        }
        Kind::Shared(path) => read = reading::shared(&files.text(path, MOST_INI)?.ok_or("import_gone")?)?,
    }
    if let Some(e) = files.failed {
        if !read.any() {
            return Err(e);
        }
        read.notes.push("file_broken");
    }
    if !read.any() && read.notes.contains(&"options_broken") {
        return Err("import_broken".into());
    }
    Ok((read, files.at))
}

/// The folder of the game that the files name, once it is seen to be one. Only on a drive of this PC: a file from
/// another player could name a server, and Windows would introduce itself there.
fn game_folder(text: &str) -> Option<PathBuf> {
    let drive = matches!(text.as_bytes(), [letter, b':', b'\\' | b'/', ..] if letter.is_ascii_alphabetic());
    if !drive || text.len() > 1024 || text.chars().any(char::is_control) {
        return None;
    }
    let path = Path::new(text);
    let program = path.file_name().is_some_and(|n| n.eq_ignore_ascii_case(home::GAME_EXE));
    let dir = if program { path.parent()? } else { path };
    home::game_folder_ok(dir).then(|| dir.to_path_buf())
}

/// That folder, where it is not the one the player has here.
fn new_folder(read: &Read, ours: &str) -> Option<PathBuf> {
    game_folder(&read.game).filter(|dir| !same(dir, Path::new(ours)))
}

// ---- into the settings ----

fn of_controls(id: &str) -> bool {
    match id.rsplit_once('.') {
        Some(("controls", _)) => true,
        Some((own::SECTION, key)) => OWN.iter().any(|d| d.key == key && d.group == own::Group::Controller),
        _ => false,
    }
}

/// Puts what was read in `doc`. The options that stay because of the card.
fn apply(doc: &mut UnifiedDoc, read: &Read, ask: &Ask, here: &Here) -> Result<Vec<String>, String> {
    let (mut changes, mut others, mut kept) = (Vec::new(), Vec::new(), Vec::new());
    let now = |doc: &UnifiedDoc, id: &str| settings::find(id).map(|def| def.read(doc)).unwrap_or_default();
    for (id, word) in read.options.iter().filter(|(id, _)| if of_controls(id) { ask.controls } else { ask.picture }) {
        let title = id.strip_prefix(settings::TITLE).is_some_and(|key| key.starts_with('.'));
        let needs_rtx = title && ROWS.iter().any(|r| r.name() == *id && r.needs == Needs::Rtx);
        let mut word = word.clone();
        if !fit::on_card(id, here.pc).is_empty() || (needs_rtx && !here.pc.features.dlss) {
            if now(doc, id) != word {
                kept.push(id.clone());
            }
            continue;
        }
        if id == "graphics.upscaler" && word == "dlss" && !here.pc.features.dlss {
            // A card without DLSS upscales by FSR, or by what the player has.
            kept.push(id.clone());
            word = Some(now(doc, id)).filter(|w| matches!(w.as_str(), "fsr" | "xess")).unwrap_or_else(|| "fsr".into());
        }
        if settings::find(id).is_some() {
            changes.push(Change { id: id.clone(), value: Some(word) });
        } else {
            others.push((id, word));
        }
    }
    settings::change_in(here.home, doc, &changes)?;
    for (id, word) in others {
        let ((section, key), Some(v)) = (id.rsplit_once('.').unwrap_or_default(), reading::value_of(id, &word)) else { continue };
        if section == settings::TITLE && word == "default" { drop(doc.remove(section, key)) } else { doc.set(section, key, v) }
    }
    let asks = reading::keys_state(&read.keys).0;
    if let (true, Some(pad)) = (ask.controls, ask.pad.or((!asks).then_some(Pad::Classic))) {
        reading::put_keys(doc, &read.keys, pad);
    }
    migrate_in_place(doc);
    Ok(kept)
}

fn see(place: &Place, ask: &Ask, here: &Here) -> Result<(Look, Read, Option<PathBuf>), String> {
    let (read, at) = gather(place, Path::new(here.game_dir), here.pc)?;
    let folder = new_folder(&read, here.game_dir);
    if !read.says() && folder.is_none() {
        return Err("import_empty".into());
    }
    let mut then = here.doc.clone();
    let kept = apply(&mut then, &read, ask, here)?;
    let of_keys = |d: &Difference| d.key.strip_prefix(settings::KEYS).is_some_and(|k| k.starts_with('.'));
    let (keys, mut changes): (Vec<_>, Vec<_>) = settings::told(here.doc, &then).into_iter().partition(of_keys);
    // The name of a set of options, and what goes with the keys, are no news of their own.
    changes.retain(|d| d.key != "meta.profile" && d.key != "controls.bindings_rev" && (d.key != settings::PRESET || keys.is_empty()));
    let (asks, whole) = reading::keys_state(&read.keys);
    let keys = KeysLook { there: read.keys != Keys::None, asks, whole, changes: keys };
    let path = folder.as_ref().map(|d| d.display().to_string()).unwrap_or_default();
    let game = GameLook { there: folder.is_some(), path, ours: home::game_folder_ok(Path::new(here.game_dir)) };
    let folder = folder.filter(|_| ask.game);
    let left: Vec<Left> = read.left.clone();
    let whole_of_it = serde_json::to_vec(&(&changes, &kept, &left, &keys, &folder, format!("{ask:?}"), then.to_toml())).map_err(|e| e.to_string())?;
    let stamp = hex::encode(Sha256::digest(whole_of_it));
    let look = Look { source: place.source, version: read.version.clone(), at, changes, kept, left, keys, game, notes: read.notes.clone(), stamp };
    Ok((look, read, folder))
}

/// What the import would do; nothing is written.
pub fn look(place: &Place, ask: &Ask, here: &Here) -> Result<Look, String> {
    Ok(see(place, ask, here)?.0)
}

/// Does what was looked at, all of it or nothing: after a copy of the settings, as one change that can be undone.
/// `stamp` is that of the look the player said yes to.
pub fn take(place: &Place, ask: &Ask, stamp: &str, here: &Here) -> Result<Look, String> {
    let (home, path) = (here.home, settings::path(here.home));
    if settings::in_use(&path) {
        return Err("settings_running".into());
    }
    let (look, read, folder) = see(place, ask, here)?;
    if look.stamp != stamp {
        return Err("import_changed".into());
    }
    if ask.controls && look.keys.asks && ask.pad.is_none() {
        return Err("import_pad".into());
    }
    let any = !look.changes.is_empty() || !look.keys.changes.is_empty();
    if !any && folder.is_none() {
        return Err("import_nothing".into());
    }
    let before = settings::Before::of(home);
    if any {
        if path.is_file() {
            snapshots::make(home, "settings", "")?;
        }
        settings::edit(home, "import", |doc| apply(doc, &read, ask, here).map(drop))?;
    }
    let mut cfg = Config::load(home);
    cfg.import_seen = true;
    if let Some(dir) = folder {
        cfg.game_dir = dir.display().to_string();
    }
    if let Err(e) = cfg.save(home) {
        settings::back_to(&before)?;
        return Err(e);
    }
    Ok(look)
}

#[cfg(test)]
mod tests;
