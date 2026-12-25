//! Kerosene by ACDevkit (MIT), an optional second menu that VISE loads through its ViceHook bridge. Its release comes
//! from its author's page. Only the plugin and its data are taken from it: never its installers, its updater or the
//! loaders it has for other programs.
use super::packages::{check, require_shared, CONFLICT, ERR};
use super::*;
use crate::{home::Home, shared_vise};
use std::collections::HashSet;
use std::io::{self, Read, Seek, SeekFrom, Write};
use std::os::windows::fs::OpenOptionsExt;

pub(crate) const URL: &str =
    "https://github.com/ACDevkit/Kerosene/releases/download/v0.14.0-alpha/Kerosene-0.14.0-alpha-larp.zip";
pub(super) const SIZE: u64 = 10_235_929;
pub(super) const SHA: &str = "96670568da388bc843266c3d0da31a5c756065734b75f6f12d9f8e829375ec5a";
pub(super) const ASI: &str = "Kerosene.asi";
const ON: &str = "plugins/Kerosene.asi";
const OFF: &str = "plugins/disabled/Kerosene.asi";
const DATA: &str = "plugins/Kerosene";
const SETTINGS: &str = "plugins/Kerosene/settings.ini";
/// What an installation put there: a line for each file, with its SHA-256 and where it went.
const NOTE: &str = "community/Kerosene-0.14.0.files";
/// In place of the SHA-256 of a file that was the player's already: it is needed, but never taken out.
const THEIRS: &str = "theirs";
/// What is said of an archive with anything in it that the real one does not have.
const WRONG: &str = "download_wrong";
const LICENCE: &str = "community/Kerosene-MIT.txt";
const MIT: &[u8] = include_bytes!("Kerosene-MIT.txt");
/// The notices of what it is made of, some of which ask to be with every copy.
const CREDITS: &str = "community/Kerosene-THIRD-PARTY.txt";
const HOOK_SETTINGS: &str = "ViceHook.ini";
/// Without this file the bridge reloads every plugin with Insert, which opens SUSPECT Menu. 145 is Scroll Lock, as
/// VISE's own installer writes it.
const HOOK_KEYS: &str = "[keys]\r\nreload_key=145\r\n";
/// Room for the release's files (22 MB, 265 entries) and no more.
const MOST: u64 = 64 << 20;
const ENTRIES: usize = 1000;
/// The first of these that opens nothing else in the game is Kerosene's.
const KEYS: [&str; 4] = ["F4", "F3", "F2", "F1"];

/// What the window says of it besides its state.
#[derive(Serialize, Debug, Default, PartialEq, Eq)]
pub struct Info {
    /// The launcher put it there, so it can take it out.
    pub ours: bool,
    /// The key of its menu.
    pub key: String,
    /// `vise.ini` keeps it from being drawn.
    pub hidden: bool,
    /// The file of a mods folder that it cannot load beside, "" without one.
    pub outside: String,
}
pub fn info(home: &Home, root: &Path) -> Info {
    Info {
        ours: ours(root),
        key: key(root, &taken(home, root)),
        hidden: hidden(root),
        outside: outside(home, root).map(|p| p.display().to_string()).unwrap_or_default(),
    }
}

// ---- its files ----

/// Where a file of the release goes; `None` for one that is not taken.
fn place(name: &Path) -> Option<PathBuf> {
    if name == Path::new("mods/Kerosene.asi") {
        return Some(OFF.into());
    }
    if name == Path::new("licenses/THIRD-PARTY.txt") {
        return Some(CREDITS.into());
    }
    let rel = name.strip_prefix("mods/Kerosene").ok()?;
    let first = rel.components().next()?.as_os_str().to_ascii_lowercase();
    // They fetch other versions of it by themselves, without the check of this launcher.
    if ["updater", "update.bat", "update.sh"].iter().any(|n| first == *n) {
        return None;
    }
    Some(Path::new(DATA).join(rel))
}
/// The name of an entry, when Windows makes of it that very file and no other: letters, digits, `-`, `_` and `.` between
/// slashes, as all of the release are. No drive, no way up, no dot at the end (which Windows drops), no device.
fn plain_name(name: &str) -> bool {
    let device = |part: &str| {
        let stem = part.split('.').next().unwrap_or_default().to_ascii_lowercase();
        matches!(stem.as_str(), "con" | "prn" | "aux" | "nul") || (stem.len() == 4 && (stem.starts_with("com") || stem.starts_with("lpt")) && stem.ends_with(|c: char| c.is_ascii_digit()))
    };
    let letters = |part: &str| part.bytes().all(|b| b.is_ascii_alphanumeric() || b"-_.".contains(&b));
    name.split('/').all(|part| !part.is_empty() && !part.ends_with('.') && letters(part) && !device(part))
}
/// How many entries the archive's directory has. Its reader keeps the last of two with one name and says nothing.
fn entries(mut src: &fs::File, start: u64) -> io::Result<usize> {
    let mut n = 0;
    let mut at = start;
    let mut head = [0; 46];
    loop {
        src.seek(SeekFrom::Start(at))?;
        src.read_exact(&mut head[..4])?;
        if head[..4] != *b"PK\x01\x02" {
            return Ok(n);
        }
        src.read_exact(&mut head[4..])?;
        // The name, what else is said of it and its comment follow.
        at += 46 + [28, 30, 32].iter().map(|&i| u64::from(u16::from_le_bytes([head[i], head[i + 1]]))).sum::<u64>();
        n += 1;
    }
}
/// What the window says of a file that could not be unpacked or written.
fn failed(e: io::Error) -> String {
    match e.kind() {
        io::ErrorKind::StorageFull => "disk",
        // It does not unpack, or not to what the archive says it is.
        io::ErrorKind::InvalidData | io::ErrorKind::InvalidInput | io::ErrorKind::UnexpectedEof => WRONG,
        _ => ERR,
    }
    .into()
}
/// Makes a file that is not there yet.
type Create<'a> = &'a dyn Fn(&Path) -> io::Result<Box<dyn Write>>;
fn create(p: &Path) -> io::Result<Box<dyn Write>> {
    Ok(Box::new(fs::File::create_new(p)?))
}
/// The files to take, in `to`: each with its SHA-256 and where it goes. One entry that is not as those of the release
/// refuses all of it, also where it would not have been taken.
fn extract(src: &Path, sha: &str, to: &Path, create: Create) -> Result<Vec<(String, String)>, String> {
    // Nobody writes in it between the check and the last file.
    let held = fs::OpenOptions::new().read(true).share_mode(1).open(src).map_err(|_| ERR)?;
    check(src, sha)?;
    let mut zip = zip::ZipArchive::new(&held).map_err(|_| WRONG)?;
    if zip.len() > ENTRIES || entries(&held, zip.central_directory_start()).ok() != Some(zip.len()) {
        return Err(WRONG.into());
    }
    let (mut list, mut names, mut left) = (vec![], HashSet::new(), MOST);
    for i in 0..zip.len() {
        let f = zip.by_index(i).map_err(|_| WRONG)?;
        let name = f.name().strip_suffix('/').unwrap_or(f.name()).to_string();
        if !plain_name(&name) || f.is_symlink() || !names.insert(name.to_ascii_lowercase()) {
            return Err(WRONG.into());
        }
        let Some(rel) = place(Path::new(&name)).filter(|_| !f.is_dir()) else { continue };
        let known = ["png", "txt", "ini", "json"];
        let packed = matches!(f.compression(), zip::CompressionMethod::Stored | zip::CompressionMethod::Deflated);
        if !packed || (rel != Path::new(OFF) && !rel.extension().is_some_and(|x| known.iter().any(|k| x.eq_ignore_ascii_case(k)))) {
            return Err(WRONG.into());
        }
        // The size it says is the size it has: nothing is unpacked past it.
        let size = f.size();
        left = left.checked_sub(size).ok_or(WRONG)?;
        let dst = to.join(&rel);
        fs::create_dir_all(dst.parent().ok_or(ERR)?).map_err(failed)?;
        let mut target = create(&dst).map_err(failed)?;
        if io::copy(&mut f.take(size + 1), &mut target).map_err(failed)? != size {
            return Err(WRONG.into());
        }
        drop(target);
        let said = if rel == Path::new(OFF) { ON.to_string() } else { rel.to_string_lossy().replace('\\', "/") };
        list.push((hash(&dst)?, said));
    }
    if !file(&to.join(OFF)) || !directory(&to.join(DATA)) {
        return Err(WRONG.into());
    }
    Ok(list)
}
fn hash(p: &Path) -> Result<String, String> {
    crate::update::sha256_file(p).map_err(|_| ERR.into())
}
/// A plain file, also one that the player emptied.
fn there(p: &Path) -> bool {
    fs::symlink_metadata(p).is_ok_and(|m| m.is_file() && plain(&m))
}
/// The same, with no link on the way to it.
fn inside(root: &Path, rel: &str) -> bool {
    let mut p = root.to_owned();
    let mut parts = Path::new(rel).components().peekable();
    while let Some(c) = parts.next() {
        p.push(c);
        if !(if parts.peek().is_some() { directory(&p) } else { there(&p) }) {
            return false;
        }
    }
    true
}
/// The note of an installation. A line that is not of its own files makes it none.
fn noted(root: &Path) -> Option<Vec<(String, String)>> {
    if !inside(root, NOTE) || fs::metadata(root.join(NOTE)).ok()?.len() > 1 << 20 {
        return None;
    }
    let text = fs::read_to_string(root.join(NOTE)).ok()?;
    let line = |line: &str| {
        let (sha, rel) = line.split_once("  ")?;
        let data = rel.strip_prefix("plugins/Kerosene/").is_some_and(plain_name);
        let known = sha.len() == 64 && (data || [ON, CREDITS, shared_vise::BRIDGE].contains(&rel));
        (known || (sha == THEIRS && (data || rel == CREDITS))).then(|| (sha.to_string(), rel.to_string()))
    };
    let list: Option<Vec<_>> = text.lines().map(line).collect();
    list.filter(|l| l.iter().any(|(_, rel)| rel == ON))
}
fn mark<'a>(list: &'a [(String, String)], rel: &str) -> Option<&'a str> {
    list.iter().find(|(_, r)| r == rel).map(|(sha, _)| sha.as_str())
}
/// The plugin there is the one the launcher put, not one of the player's. Of two it says neither.
pub(super) fn ours(root: &Path) -> bool {
    let Some(list) = noted(root) else { return false };
    let at = match (exists(&root.join(ON)), exists(&root.join(OFF))) {
        (true, false) => ON,
        (false, true) => OFF,
        _ => return false,
    };
    inside(root, at) && hash(&root.join(at)).ok().as_deref() == mark(&list, ON)
}
/// Its data is there, as the player may have changed it.
pub(super) fn complete(root: &Path) -> bool {
    noted(root).is_some_and(|list| list.iter().all(|(_, rel)| [ON, CREDITS].contains(&rel.as_str()) || inside(root, rel)))
}

// ---- what it shares with the rest ----

/// The last value of `key` in an ini file, whatever its section.
fn value(ini: &Path, key: &str) -> Option<String> {
    let text = fs::read(ini).ok()?;
    let text = String::from_utf8_lossy(&text);
    let of = |line: &str| line.split_once('=').filter(|(k, _)| k.trim().eq_ignore_ascii_case(key)).map(|(_, v)| v.trim().to_string());
    text.lines().filter(|l| !l.trim_start().starts_with([';', '#'])).filter_map(of).next_back()
}
/// The keys that do something else in the game: the engine's menu and monitor, those the player chose for the game, and
/// VISE's menu where the player gave it F4.
pub(super) fn taken(home: &Home, root: &Path) -> Vec<String> {
    let mut keys = Vec::new();
    if let Ok(doc) = crate::settings::load(&crate::settings::path(home)) {
        keys.extend(["suspect.menu_key", "suspect.monitor_key"].iter().filter_map(|id| crate::settings::find(id)).map(|d| d.read(&doc)));
        let own = doc.section("controls.bindings").filter_map(|(_, v)| v.scalar_text());
        keys.extend(own.flat_map(|v| v.split(|c: char| !c.is_ascii_alphanumeric()).map(str::to_string).collect::<Vec<_>>()));
    }
    let vise = fs::read(root.join("plugins/vise-menu-settings.json")).ok();
    if vise.and_then(|b| serde_json::from_slice::<serde_json::Value>(&b).ok()).is_some_and(|v| v["ui"]["toggle_vk"] == 115) {
        keys.push("F4".into());
    }
    keys
}
/// The key in its settings, or the one an installation would write there.
fn key(root: &Path, taken: &[String]) -> String {
    let settings = root.join(SETTINGS);
    if exists(&settings) {
        // What it takes by itself in this engine, where F7 already changes the camera.
        return value(&settings, "menu_key").filter(|k| !k.is_empty() && !k.eq_ignore_ascii_case("auto")).unwrap_or_else(|| "F7".into());
    }
    KEYS.iter().find(|k| !taken.iter().any(|t| t.eq_ignore_ascii_case(k))).unwrap_or(&KEYS[0]).to_string()
}
/// Its first settings. Its other keys by themselves would be F5, F6, F8, F9 and F11, most of them the engine's, and its
/// buttons RB and d-pad left, which are SUSPECT Menu's (LB and d-pad right too).
fn first_settings(key: &str) -> String {
    let mut text = format!("; Written by VIctory Suspect. Change the keys in the game: Settings, Hotkeys.\r\nmenu_key={key}\r\nmenu_pad=LB+Left\r\nupdate_check=0\r\n");
    for name in ["clean", "ghost", "noclip", "first_person", "waypoint", "undo_teleport", "auto_drive", "vehicle_jump", "restore_character", "spooner"] {
        text += &format!("{name}_key=none\r\n");
    }
    text
}
/// VISE does not draw it: no overlay, or one that gives way to generated frames.
fn hidden(root: &Path) -> bool {
    let ini = root.join("vise.ini");
    let off = |key| value(&ini, key).is_some_and(|v| v == "0" || v.eq_ignore_ascii_case("false"));
    off("enable_overlay") || off("overlay_enabled") || value(&ini, "frame_gen_compat").is_some_and(|v| v.eq_ignore_ascii_case("safe"))
}
/// The folders the engine loads the player's own mods from.
fn mods_folders(home: &Home, root: &Path) -> [PathBuf; 3] {
    [home.mods(), root.join("mods"), home.versions().join("mods")]
}
/// A ViceHook.dll of the player's keeps VISE's from loading, and another Kerosene would be a second one. The engine
/// loads both from these folders.
pub(crate) fn outside(home: &Home, root: &Path) -> Option<PathBuf> {
    mods_folders(home, root)
        .iter()
        .flat_map(|dir| ["ViceHook.dll", ASI].map(|name| dir.join(name)))
        .find(|p| exists(p))
}

// ---- in and out ----

/// A new folder of our own in the engine's, so that every file goes in and out by its name alone. Those of a launcher
/// that was cut go first: the engine's folder is held, so nobody works in them, and all that is in them is ours.
fn aside(root: &Path, what: &str) -> Result<PathBuf, String> {
    for old in fs::read_dir(root).map_err(|_| ERR)?.flatten() {
        let name = old.file_name();
        let of = |what: &str| name.to_string_lossy().strip_prefix(what).is_some_and(|n| n.bytes().all(|b| b.is_ascii_digit() || b == b'-'));
        if (of(".suspect-install-") || of(".suspect-remove-")) && directory(&old.path()) {
            let _ = fs::remove_dir_all(old.path());
        }
    }
    for n in 0..100 {
        let dir = root.join(format!(".suspect-{what}-{}-{n}", std::process::id()));
        match fs::create_dir(&dir) {
            Err(e) if e.kind() == io::ErrorKind::AlreadyExists => {}
            made => return made.map(|()| dir).map_err(failed),
        }
    }
    Err(ERR.into())
}
/// As `packages::plan`, but what is already the same stays, and so does a file of the player's among its data.
fn plan(from: &Path, dir: &Path, data: &Path, moves: &mut Vec<(PathBuf, PathBuf)>) -> Result<(), String> {
    let same = |a: &Path, b: &Path| matches!((fs::read(a), fs::read(b)), (Ok(a), Ok(b)) if a == b);
    for entry in fs::read_dir(from).map_err(|_| ERR)? {
        let e = entry.map_err(|_| ERR)?;
        let (from, to) = (e.path(), dir.join(e.file_name()));
        if !exists(&to) {
            moves.push((from, to));
        } else if directory(&from) && directory(&to) {
            plan(&from, &to, data, moves)?;
        } else if !(there(&from) && there(&to) && (to.starts_with(data) || same(&from, &to))) {
            return Err(CONFLICT.into());
        }
    }
    Ok(())
}
/// The last step, the only one that changes what is there: a game that was opened since the first look is seen here.
type Moves = [(PathBuf, PathBuf)];
type Go<'a> = &'a mut dyn FnMut(&Moves) -> Result<(), String>;
fn unless_open(idle: impl Fn() -> bool) -> impl FnMut(&Moves) -> Result<(), String> {
    move |moves| if idle() { commit(moves, move_one) } else { Err("busy".into()) }
}
pub(super) fn install(root: &Path, payload: &Path, home: &Home, idle: &dyn Fn() -> bool) -> Result<(), String> {
    put(root, payload, SHA, &key(root, &taken(home, root)), &create, &mut unless_open(idle))
}
/// It is installed turned off. One of the player's own is never touched; of ours, what is missing is put back.
fn put(root: &Path, payload: &Path, sha: &str, key: &str, create: Create, go: Go) -> Result<(), String> {
    require_shared(root)?;
    let state = inspect(root, Kind::Kerosene).0.state;
    let again = matches!(state, "bridge" | "parts") && ours(root);
    let note = root.join(NOTE);
    if (state != "missing" && !again) || (exists(&note) && !there(&note)) {
        return Err(CONFLICT.into());
    }
    let bridge = shared_vise::bridge_there(root);
    if bridge == Some(false) {
        return Err("kero_bridge".into());
    }
    let stage = aside(root, "install")?;
    let result = (|| {
        let new = stage.join("new");
        let mut list = extract(payload, sha, &new, create)?;
        for (rel, stays) in [(OFF, again), (CREDITS, exists(&root.join(CREDITS)))] {
            if stays {
                fs::remove_file(new.join(rel)).map_err(|_| ERR)?;
            }
        }
        let write = |to: PathBuf, bytes: &[u8]| -> Result<(), String> {
            fs::create_dir_all(to.parent().ok_or(ERR)?).map_err(failed)?;
            create(&to).and_then(|mut f| f.write_all(bytes)).map_err(failed)
        };
        for (rel, bytes) in [(LICENCE, MIT), (HOOK_SETTINGS, HOOK_KEYS.as_bytes()), (SETTINGS, first_settings(key).as_bytes())] {
            if !exists(&root.join(rel)) {
                write(new.join(rel), bytes)?;
            }
        }
        if bridge.is_none() {
            write(new.join(shared_vise::BRIDGE), shared_vise::bridge())?;
            list.push((hash(&new.join(shared_vise::BRIDGE))?, shared_vise::BRIDGE.into()));
        }
        // What is there stays, and is whose it was.
        let before = noted(root).unwrap_or_default();
        for (sha, rel) in &mut list {
            if (rel == ON && again) || (rel != ON && exists(&root.join(&*rel))) {
                *sha = mark(&before, rel).unwrap_or(THEIRS).into();
            }
        }
        list.extend(before.into_iter().filter(|(_, rel)| rel == shared_vise::BRIDGE && bridge.is_some()));
        let text = list.iter().map(|(sha, rel)| format!("{sha}  {rel}\n")).collect::<String>();
        let mut moves = vec![];
        plan(&new, root, &root.join(DATA), &mut moves)?;
        // The note first and the plugin last: what is cut between the two never looks like a plugin of the player's.
        moves.sort_by_key(|(_, to)| root.join(OFF).starts_with(to));
        if !exists(&note) {
            write(stage.join("note"), text.as_bytes())?;
            moves.insert(0, (stage.join("note"), note.clone()));
            return go(&moves);
        }
        let old = fs::read(&note).map_err(|_| ERR)?;
        let change = |text: &[u8]| crate::home::write_atomic(&note, text).map_err(|_| ERR);
        change(text.as_bytes())?;
        let done = go(&moves);
        if done.is_err() {
            // Nothing of it went in: the note says again what is there.
            let _ = change(&old);
        }
        done
    })();
    let _ = fs::remove_dir_all(stage);
    result
}
/// Nothing else could be using the bridge: the plugins in the engine's folder are VISE's or of the Mods page, and the
/// mods folders have none (Windows finds the bridge beside the program for those too).
fn alone(home: &Home, root: &Path) -> bool {
    let known = |name: &str| ["SpotifyRadioVise.asi", "vi-emotes-pose.asi", ASI].contains(&name) || shared_vise::has(&format!("plugins/{name}"));
    let library = |p: &Path| p.extension().is_some_and(|x| x.eq_ignore_ascii_case("asi") || x.eq_ignore_ascii_case("dll"));
    // VISE's packages can bring plugins too.
    let none = |dir: &PathBuf| !exists(dir) || fs::read_dir(dir).is_ok_and(|mut all| all.all(|e| e.is_ok_and(|e| !library(&e.path()))));
    !exists(&root.join("packages"))
        && mods_folders(home, root).iter().all(none)
        && ["plugins", "plugins/disabled", "plugins/.disabled"].iter().map(|d| root.join(d)).filter(|d| exists(d)).all(|dir| {
            fs::read_dir(dir).is_ok_and(|mut all| all.all(|e| e.is_ok_and(|e| !library(&e.path()) || known(&e.file_name().to_string_lossy()))))
        })
}
/// Takes out what an installation put there and is still the same. The player's settings, lists and themes stay, and so
/// does the bridge while another plugin could need it.
pub(crate) fn remove(home: &Home, root: &Path, idle: impl Fn() -> bool) -> Result<(), String> {
    take_out(home, root, &mut unless_open(idle))
}
fn take_out(home: &Home, root: &Path, go: Go) -> Result<(), String> {
    let list = noted(root).filter(|_| ours(root)).ok_or(CONFLICT)?;
    // (its settings too where only they are left)
    let bridge = mark(&list, shared_vise::BRIDGE).is_some() && shared_vise::bridge_there(root) != Some(false) && alone(home, root);
    let mut out = vec![];
    for (sha, rel) in &list {
        let rel = if rel == ON && !exists(&root.join(ON)) { OFF } else { rel.as_str() };
        if rel == shared_vise::BRIDGE && !bridge {
            continue;
        }
        if inside(root, rel) && hash(&root.join(rel))? == *sha {
            out.push(rel);
        }
    }
    for (rel, text) in [(HOOK_SETTINGS, HOOK_KEYS.as_bytes()), (LICENCE, MIT)] {
        if (bridge || rel == LICENCE) && inside(root, rel) && fs::read(root.join(rel)).is_ok_and(|b| b == text) {
            out.push(rel);
        }
    }
    // The plugin after the rest, and the note after it: what is cut before can be taken out again.
    out.sort_by_key(|rel| [ON, OFF].contains(rel));
    out.push(NOTE);
    let stage = aside(root, "remove")?;
    let moves: Vec<_> = out.iter().enumerate().map(|(i, rel)| (root.join(rel), stage.join(i.to_string()))).collect();
    let done = go(&moves);
    // Where a file could not go back it is kept here: only an empty folder is taken away then.
    let _ = if done.is_ok() { fs::remove_dir_all(&stage) } else { fs::remove_dir(&stage) };
    done?;
    prune(&root.join(DATA));
    let off = root.join("plugins/disabled");
    if directory(&off) {
        // Only when it is empty.
        let _ = fs::remove_dir(off);
    }
    Ok(())
}
/// Before the folder of an engine is deleted: what the player has among Kerosene's data (settings, lists, themes) goes to
/// the launcher's backups. Where it cannot, the engine stays.
pub(crate) fn keep(home: &Home, root: &Path, tag: &str) -> Result<(), String> {
    // What is behind a link is not deleted with it.
    let there = || ["plugins", DATA].iter().all(|dir| directory(&root.join(dir)));
    if !there() {
        return Ok(());
    }
    if ours(root) {
        // Without what is the release's; where that cannot be, all of it is kept.
        let _held = super::packages::hold(root);
        let _ = remove(home, root, || true);
        let settings = root.join(SETTINGS);
        if fs::read(&settings).is_ok_and(|b| KEYS.iter().any(|k| b == first_settings(k).as_bytes())) {
            let _ = fs::remove_file(settings);
            prune(&root.join(DATA));
        }
    }
    if !there() {
        return Ok(());
    }
    let to = crate::mods::backup(home, &format!("kerosene-{tag}"));
    fs::create_dir_all(to.parent().ok_or(ERR)?).and_then(|()| fs::rename(root.join(DATA), to)).map_err(|_| ERR.into())
}
/// The folders that have nothing left in them.
fn prune(dir: &Path) {
    if !directory(dir) {
        return;
    }
    if let Ok(items) = fs::read_dir(dir) {
        for item in items.flatten() {
            prune(&item.path());
        }
    }
    let _ = fs::remove_dir(dir);
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::home::scratch::Scratch;
    use std::cell::Cell;
    use std::os::windows::process::CommandExt;
    use std::rc::Rc;

    fn put(root: &Path, payload: &Path, sha: &str, key: &str) -> Result<(), String> {
        super::put(root, payload, sha, key, &create, &mut unless_open(|| true))
    }
    fn on(root: &Path, payload: &Path, sha: &str, create: Create) -> Result<(), String> {
        super::put(root, payload, sha, "F4", create, &mut unless_open(|| true))
    }
    fn remove(root: &Path) -> Result<(), String> {
        let home = Home { root: root.parent().unwrap().parent().unwrap().into() };
        super::remove(&home, root, || true)
    }
    /// The last step cut after some of its moves, as by a program that is gone: nothing goes back and nobody tidies up.
    /// Whether it was cut before its end.
    fn cut(after: usize, work: impl FnOnce(Go) -> Result<(), String>) -> bool {
        let mut go = |moves: &Moves| {
            moves.iter().take(after).for_each(|(a, b)| move_one(a, b).unwrap());
            if after < moves.len() {
                std::panic::resume_unwind(Box::new("cut"));
            }
            Ok(())
        };
        match std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| work(&mut go))) {
            Ok(done) => done.map(|()| false).unwrap(),
            Err(why) if why.downcast_ref() == Some(&"cut") => true,
            Err(why) => std::panic::resume_unwind(why),
        }
    }
    /// The last step with a move that fails, the first being 0.
    fn failing(which: usize) -> impl FnMut(&Moves) -> Result<(), String> {
        move |moves| {
            let mut n = 0;
            commit(moves, |a, b| {
                n += 1;
                if n == which + 1 { Err(ERR.into()) } else { move_one(a, b) }
            })
        }
    }
    /// What is in `now` and was not in `before`, without what each file holds.
    fn more(now: &[String], before: &[String]) -> Vec<String> {
        now.iter().filter(|f| !before.contains(f)).map(|f| f.rsplit_once(' ').unwrap().0.to_string()).collect()
    }
    /// An engine with VISE in it, in the folder of its version.
    fn engine(s: &Scratch) -> PathBuf {
        let root = s.0.versions().join("v2.1.0");
        write(&root, crate::home::ENGINE_EXE, "x");
        shared_vise::install(&root).unwrap();
        root
    }
    fn write(dir: &Path, name: &str, text: &str) {
        let p = dir.join(name);
        fs::create_dir_all(p.parent().unwrap()).unwrap();
        fs::write(p, text).unwrap();
    }
    fn read(root: &Path, name: &str) -> String {
        fs::read_to_string(root.join(name)).unwrap()
    }
    /// A release of made-up files, laid out as the real one, and its SHA-256.
    fn release(s: &Scratch, more: &[(&str, &str)]) -> (PathBuf, String) {
        archive(s, more, |_| {})
    }
    /// The same with `odd` in it, which its writer may need another call for.
    fn archive(s: &Scratch, more: &[(&str, &str)], odd: impl FnOnce(&mut zip::ZipWriter<fs::File>)) -> (PathBuf, String) {
        let path = s.0.root.join("release.zip");
        let mut w = zip::ZipWriter::new(fs::File::create(&path).unwrap());
        let usual = [
            ("install.bat", "no"),
            ("bin/xinput1_4.dll", "no"),
            ("sdl3/SDL3.dll", "no"),
            ("mods/ViceHook.dll", "no"),
            ("mods/Kerosene.asi", "plugin"),
            ("mods/Kerosene/update.bat", "no"),
            ("mods/Kerosene/update.sh", "no"),
            ("mods/Kerosene/updater/install.bat", "no"),
            ("mods/Kerosene/peds.txt", "peds"),
            ("mods/Kerosene/themes/README.txt", "themes"),
            ("licenses/THIRD-PARTY.txt", "credits"),
        ];
        for (name, text) in usual.iter().chain(more) {
            w.start_file(*name, zip::write::SimpleFileOptions::default()).unwrap();
            w.write_all(text.as_bytes()).unwrap();
        }
        odd(&mut w);
        w.finish().unwrap();
        let sha = hash(&path).unwrap();
        (path, sha)
    }
    /// The archive with other bytes in it, as whoever makes it could have written them, and its new SHA-256.
    fn altered(zip: &Path, change: impl FnOnce(&mut Vec<u8>)) -> String {
        let mut bytes = fs::read(zip).unwrap();
        change(&mut bytes);
        fs::write(zip, bytes).unwrap();
        hash(zip).unwrap()
    }
    /// Where the archive's directory begins to speak of `name`.
    fn header(bytes: &[u8], name: &str) -> usize {
        (0..bytes.len() - 46).find(|&at| bytes[at..].starts_with(b"PK\x01\x02") && bytes[at + 46..].starts_with(name.as_bytes())).unwrap()
    }
    /// A console program of Windows, without a window.
    fn run(program: &str, args: &[&std::ffi::OsStr]) {
        let done = std::process::Command::new(program).args(args).creation_flags(0x0800_0000).output().unwrap();
        assert!(done.status.success(), "{program} {args:?}: {}", String::from_utf8_lossy(&done.stderr));
    }
    /// A folder that leads to another.
    fn junction(at: &Path, to: &Path) {
        fs::create_dir_all(at.parent().unwrap()).unwrap();
        // (a `/` would be an option for it)
        let [at, to] = [at, to].map(|p| p.components().collect::<PathBuf>());
        run("cmd.exe", &["/c".as_ref(), "mklink".as_ref(), "/J".as_ref(), at.as_os_str(), to.as_os_str()]);
    }
    /// A disk with this much room left.
    struct Disk(fs::File, Rc<Cell<u64>>);
    impl Write for Disk {
        fn write(&mut self, b: &[u8]) -> io::Result<usize> {
            let left = self.1.get().checked_sub(b.len() as u64).ok_or(io::ErrorKind::StorageFull)?;
            self.1.set(left);
            self.0.write_all(b).map(|()| b.len())
        }
        fn flush(&mut self) -> io::Result<()> {
            self.0.flush()
        }
    }
    fn on_disk(left: &Rc<Cell<u64>>) -> impl Fn(&Path) -> io::Result<Box<dyn Write>> {
        let left = left.clone();
        move |p| Ok(Box::new(Disk(fs::File::create_new(p)?, left.clone())))
    }
    /// A folder nobody can make anything in, until this goes.
    struct ReadOnly(PathBuf);
    impl ReadOnly {
        fn new(dir: PathBuf) -> ReadOnly {
            run("icacls.exe", &[dir.as_os_str(), "/deny".as_ref(), "*S-1-1-0:(WD,AD)".as_ref()]);
            ReadOnly(dir)
        }
    }
    impl Drop for ReadOnly {
        fn drop(&mut self) {
            run("icacls.exe", &[self.0.as_os_str(), "/remove:d".as_ref(), "*S-1-1-0".as_ref()]);
        }
    }
    /// Every file in a folder, with what is in it.
    fn tree(dir: &Path) -> Vec<String> {
        let mut all = vec![];
        for e in fs::read_dir(dir).unwrap().flatten() {
            let p = e.path();
            if p.is_dir() {
                all.extend(tree(&p).into_iter().map(|n| format!("{}/{n}", e.file_name().to_string_lossy())));
            } else {
                let mut what = std::hash::DefaultHasher::new();
                std::hash::Hasher::write(&mut what, &fs::read(&p).unwrap());
                all.push(format!("{} {:x}", e.file_name().to_string_lossy(), std::hash::Hasher::finish(&what)));
            }
        }
        all.sort();
        all
    }
    fn state(root: &Path) -> (&'static str, bool, bool) {
        let s = overview(root).kerosene;
        (s.state, s.enabled, s.can_toggle)
    }

    #[test]
    fn it_goes_in_turned_off_with_the_bridge_and_free_keys() {
        let s = Scratch::new("kerosene-in");
        let root = engine(&s);
        assert!(!root.join("ViceHook.dll").exists() && state(&root) == ("missing", false, false));
        let (zip, sha) = release(&s, &[]);
        put(&root, &zip, &sha, "F4").unwrap();
        assert_eq!(state(&root), ("ready", false, true));
        assert_eq!((read(&root, OFF).as_str(), read(&root, "plugins/Kerosene/peds.txt").as_str()), ("plugin", "peds"));
        assert_eq!(shared_vise::bridge_there(&root), Some(true));
        for gone in ["install.bat", "bin", "sdl3", "SDL3.dll", "plugins/ViceHook.dll", "mods", "plugins/Kerosene/update.bat", "plugins/Kerosene/update.sh", "plugins/Kerosene/updater"] {
            assert!(!root.join(gone).exists(), "{gone}");
        }
        assert!(shared_vise::ready(&root), "VISE's own files are as they were");
        assert_eq!(read(&root, HOOK_SETTINGS), HOOK_KEYS);
        let ini = root.join(SETTINGS);
        let of = |k| value(&ini, k).unwrap();
        assert_eq!((of("menu_key"), of("menu_pad"), of("update_check"), of("spooner_key"), of("first_person_key")), ("F4".into(), "LB+Left".into(), "0".into(), "none".into(), "none".into()));
        assert!(!fs::read_dir(&root).unwrap().flatten().any(|e| e.file_name().to_string_lossy().starts_with(".suspect-install")));
        assert!(put(&root, &zip, &sha, "F4").is_err(), "it is there");
    }

    #[test]
    fn turning_it_off_moves_the_plugin_only() {
        let s = Scratch::new("kerosene-switch");
        let root = engine(&s);
        let (zip, sha) = release(&s, &[]);
        put(&root, &zip, &sha, "F4").unwrap();
        set(&root, "kerosene", "VISE", true).unwrap();
        assert_eq!(state(&root), ("ready", true, true));
        write(&root, SETTINGS, "menu_key=F3\n");
        write(&root, "plugins/Kerosene/bookmarks.txt", "home");
        let before = tree(&root.join(DATA));
        // While it is on VISE stays, and a start that puts VISE in again leaves it alone.
        assert!(sleep_vise(&root).is_err() && vise_on(&root));
        fs::remove_file(root.join("plugins/vise-menu.asi")).unwrap();
        shared_vise::install(&root).unwrap();
        assert_eq!((state(&root), tree(&root.join(DATA)) == before, shared_vise::bridge_there(&root)), (("ready", true, true), true, Some(true)));
        set(&root, "kerosene", "VISE", false).unwrap();
        assert_eq!((state(&root), tree(&root.join(DATA)) == before), (("ready", false, true), true));
        assert_eq!(shared_vise::bridge_there(&root), Some(true));
        // VISE can go now, and comes back with it.
        sleep_vise(&root).unwrap();
        assert!(!vise_on(&root) && state(&root) == ("ready", false, true));
        set(&root, "kerosene", "VISE", true).unwrap();
        assert!(vise_on(&root) && state(&root).1);
        assert_eq!(key(&root, &[]), "F3");
    }

    #[test]
    fn another_download_or_a_cut_one_changes_nothing() {
        let s = Scratch::new("kerosene-wrong");
        let root = engine(&s);
        let before = tree(&s.0.root);
        let (zip, sha) = release(&s, &[]);
        let whole = fs::read(&zip).unwrap();
        assert_eq!(put(&root, &zip, SHA, "F4"), Err(WRONG.into()), "another hash");
        for much in [0, 5, whole.len() / 2, whole.len() - 1] {
            fs::write(&zip, &whole[..much]).unwrap();
            assert_eq!(put(&root, &zip, &sha, "F4"), Err(WRONG.into()), "{much} bytes of it");
            // Not even when that is the file that was asked for.
            assert!(put(&root, &zip, &hash(&zip).unwrap(), "F4").is_err(), "{much}");
        }
        assert!(put(&root, &s.0.root.join("none.zip"), &sha, "F4").is_err());
        fs::remove_file(&zip).unwrap();
        assert_eq!(tree(&s.0.root), before);
        fs::write(&zip, whole).unwrap();
        put(&root, &zip, &sha, "F4").unwrap();
    }

    /// Whoever could change what is in the archive, with its hash the one asked for, gets no file out of its folder.
    #[test]
    fn an_archive_with_a_strange_entry_changes_nothing() {
        let s = Scratch::new("kerosene-strange");
        let root = engine(&s);
        let before = tree(&s.0.root);
        let refused = |zip: &Path, sha: &str, what: &str| {
            assert_eq!(put(&root, zip, sha, "F4"), Err(WRONG.into()), "{what}");
            fs::remove_file(zip).unwrap();
            assert_eq!(tree(&s.0.root), before, "{what}");
        };
        for name in [
            "../out.txt", "mods/Kerosene/../../../out.txt", "mods/Kerosene/../peds2.txt", "licenses/../../out.txt", "mods/Kerosene/./x.txt", "mods/Kerosene//x.txt",
            "/out.txt", "//server/share/x.txt", r"\\server\share\x.txt", r"\out.txt", r"mods\Kerosene\x.txt", r"mods/Kerosene/..\..\x.txt",
            "C:/out.txt", "C:out.txt", "mods/Kerosene/C:/out.txt", "mods/Kerosene/peds.txt:more", "mods/Kerosene/peds.txt::$DATA",
            "mods/Kerosene/PEDS.txt", "MODS/KEROSENE/peds.txt", "mods/Kerosene/THEMES/readme.TXT", "MODS/kerosene.ASI",
            "mods/Kerosene/peds.txt.", "mods/Kerosene/peds.txt ", "mods/Kerosene/themes./x.txt", "mods/Kerosene/themes /x.txt", "mods/Kerosene/PEDS~1.TXT",
            "mods/Kerosene/NUL", "mods/Kerosene/nul.txt", "mods/Kerosene/con/x.txt", "mods/Kerosene/Com1.png", "mods/Kerosene/lpt9.tar.txt", "mods/Kerosene/COM\u{b9}.txt", "aux.txt",
            "mods/Kerosene/a\0b.txt", "mods/Kerosene/a\nb.txt", "mods/Kerosene/\u{202e}txt.txt", "mods/Kerosene/a?.txt",
            // Its own files are no programs, and only one is a plugin.
            "mods/Kerosene/extra.dll", "mods/Kerosene/themes/x.asi", "mods/Kerosene/run.exe", "mods/Kerosene/noextension",
        ] {
            let (zip, sha) = release(&s, &[(name, "x")]);
            refused(&zip, &sha, &format!("{name:?}"));
        }
        let plain = zip::write::SimpleFileOptions::default();
        for name in ["mods/Kerosene/../up/", "/up/", "C:/up/", "mods/Kerosene/PEDS.TXT/"] {
            let (zip, sha) = archive(&s, &[], |w| w.add_directory(name, plain).unwrap());
            refused(&zip, &sha, name);
        }
        for (name, to) in [("mods/Kerosene/link.txt", "../../vise_core.dll"), ("mods/Kerosene/themes2", "C:/Windows"), ("licenses/link", "/")] {
            let (zip, sha) = archive(&s, &[], |w| w.add_symlink(name, to, plain).unwrap());
            refused(&zip, &sha, name);
        }
        // The same name twice, to the letter: its writer does not do it, and its reader does not say it.
        let (zip, _) = release(&s, &[("mods/Kerosene/twin.txt", "x")]);
        let sha = altered(&zip, |bytes| {
            for at in 0..bytes.len() - 22 {
                if bytes[at..].starts_with(b"mods/Kerosene/twin.txt") {
                    bytes[at..at + 22].copy_from_slice(b"mods/Kerosene/peds.txt");
                }
            }
        });
        refused(&zip, &sha, "twice");
        // Without the plugin it is another thing.
        let (zip, _) = release(&s, &[]);
        let sha = altered(&zip, |bytes| {
            let at = header(bytes, "mods/Kerosene.asi") + 46;
            bytes[at] = b'x';
        });
        refused(&zip, &sha, "no plugin");
        // What is in it is not what it says: the check of the entry, and data that does not unpack.
        for at in [16, 42] {
            let (zip, _) = release(&s, &[]);
            let sha = altered(&zip, |bytes| {
                let at = header(bytes, "mods/Kerosene/peds.txt") + at;
                bytes[at] ^= 1;
            });
            refused(&zip, &sha, &format!("field {at}"));
        }
        let (zip, sha) = release(&s, &[("mods/Kerosene/ok-1_2.names.txt", "x")]);
        put(&root, &zip, &sha, "F4").unwrap();
    }

    #[test]
    fn an_entry_that_is_not_as_big_as_it_says_is_not_unpacked() {
        let s = Scratch::new("kerosene-size");
        let root = engine(&s);
        let before = tree(&root);
        let name = "mods/Kerosene/big.txt";
        let long = "x".repeat(3 << 20);
        for says in [10u32, (3 << 20) - 1, (3 << 20) + 1, 60 << 20, 65 << 20, u32::MAX - 1] {
            let (zip, _) = release(&s, &[(name, &long)]);
            let sha = altered(&zip, |bytes| {
                let at = header(bytes, name) + 24;
                bytes[at..at + 4].copy_from_slice(&says.to_le_bytes());
            });
            let left = Rc::new(Cell::new(1 << 30));
            assert_eq!((on(&root, &zip, &sha, &on_disk(&left)), tree(&root) == before), (Err(WRONG.into()), true), "{says}");
            // Never more than it says, a byte and the small files before it.
            assert!((1 << 30) - left.get() <= u64::from(says) + 64, "{says}: {} left", left.get());
        }
    }

    #[test]
    fn a_full_disk_leaves_the_engine_as_it_was() {
        let s = Scratch::new("kerosene-full");
        let root = engine(&s);
        let before = tree(&root);
        let (zip, sha) = release(&s, &[("mods/Kerosene/big.txt", &"x".repeat(1 << 20))]);
        // Full at once, in the plugin, among its data, and in what the launcher writes after them.
        for room in [0, 3, 100 << 10, (1 << 20) + 100, (1 << 20) + shared_vise::bridge().len() as u64] {
            assert_eq!(on(&root, &zip, &sha, &on_disk(&Rc::new(Cell::new(room)))), Err("disk".into()), "{room}");
            assert_eq!((tree(&root) == before, state(&root)), (true, ("missing", false, false)), "{room}");
        }
        put(&root, &zip, &sha, "F4").unwrap();
    }

    #[test]
    fn a_folder_that_cannot_be_written_in_leaves_the_engine_as_it_was() {
        let s = Scratch::new("kerosene-read-only");
        let root = engine(&s);
        let (zip, sha) = release(&s, &[]);
        fs::create_dir(root.join("plugins/disabled")).unwrap();
        let before = tree(&root);
        // The engine's own, and one of those the last files go to, with others in place already.
        for dir in ["", "plugins", "plugins/disabled"] {
            let _closed = ReadOnly::new(root.join(dir));
            assert_eq!((put(&root, &zip, &sha, "F4"), tree(&root) == before), (Err(ERR.into()), true), "{dir}");
        }
        assert!(!root.join("community/Kerosene-MIT.txt").exists());
        put(&root, &zip, &sha, "F4").unwrap();
        // Nor can it be taken out: it stays whole.
        let there = tree(&root);
        let closed = ReadOnly::new(root.clone());
        assert_eq!((remove(&root), tree(&root) == there, state(&root)), (Err(ERR.into()), true, ("ready", false, true)));
        drop(closed);
        remove(&root).unwrap();
    }

    /// The names of the release are the player's in this engine: nothing of theirs is written over or taken out.
    #[test]
    fn a_mod_made_by_hand_with_the_same_names_is_left_as_it_is() {
        let s = Scratch::new("kerosene-hand");
        let root = engine(&s);
        let (zip, sha) = release(&s, &[("mods/Kerosene/cars.txt", "cars")]);
        write(&root, "plugins/Kerosene/peds.txt", "the player's list");
        // One is the same as in the release, and one is empty.
        write(&root, "plugins/Kerosene/themes/README.txt", "themes");
        write(&root, "plugins/Kerosene/cars.txt", "");
        write(&root, SETTINGS, "menu_key=F2\n");
        write(&root, "plugins/other.asi", "another plugin");
        write(&root, HOOK_SETTINGS, "[keys]\nreload_key=0\n");
        fs::write(root.join(shared_vise::BRIDGE), shared_vise::bridge()).unwrap();
        let before = tree(&root);
        assert_eq!(state(&root), ("missing", false, false));
        put(&root, &zip, &sha, "F4").unwrap();
        assert_eq!(state(&root), ("ready", false, true));
        assert!(before.iter().all(|f| tree(&root).contains(f)));
        assert_eq!(key(&root, &[]), "F2");
        // Also after its parts are put back, whose it was is known.
        write(&root, "plugins/Kerosene/cars.txt", "mine");
        fs::remove_file(root.join("plugins/Kerosene/peds.txt")).unwrap();
        put(&root, &zip, &sha, "F4").unwrap();
        assert_eq!((read(&root, "plugins/Kerosene/peds.txt").as_str(), read(&root, "plugins/Kerosene/cars.txt").as_str()), ("peds", "mine"));
        write(&root, "plugins/Kerosene/peds.txt", "the player's list");
        write(&root, "plugins/Kerosene/cars.txt", "");
        remove(&root).unwrap();
        assert_eq!(tree(&root), before);
        // A folder or a link where a file or a folder of the release goes.
        let elsewhere = s.0.root.join("elsewhere");
        for (n, (name, link)) in [("plugins/Kerosene/peds.txt", false), ("plugins/Kerosene", true), ("plugins/disabled", true), ("plugins/Kerosene.asi", false), (HOOK_SETTINGS, false)].into_iter().enumerate() {
            let root = s.0.versions().join(format!("v2.2.{n}"));
            write(&root, crate::home::ENGINE_EXE, "x");
            shared_vise::install(&root).unwrap();
            write(&elsewhere, "peds.txt", "theirs");
            if link { junction(&root.join(name), &elsewhere) } else { fs::create_dir_all(root.join(name)).unwrap() }
            let there = (tree(&root), tree(&elsewhere));
            let done = put(&root, &zip, &sha, "F4");
            // Its own settings of the bridge are the only one of them it can do without.
            assert_eq!(done.is_ok(), name == HOOK_SETTINGS, "{name}: {done:?}");
            if done.is_err() {
                assert_eq!((done, (tree(&root), tree(&elsewhere))), (Err(CONFLICT.into()), there), "{name}");
            }
        }
    }

    #[test]
    fn nothing_changes_while_the_game_is_open() {
        let s = Scratch::new("kerosene-open");
        let root = engine(&s);
        let (zip, sha) = release(&s, &[]);
        let land = |idle| super::packages::land(&s.0, &root, super::packages::Package::Kerosene, &zip, || idle);
        let before = tree(&s.0.root);
        // Opened during the download: what was downloaded waits for the next try.
        assert_eq!((land(false), tree(&s.0.root) == before), (Err("busy".into()), true));
        // This one is not the release, and an open game is told before that.
        assert_eq!(land(true), Err(WRONG.into()));
        put(&root, &zip, &sha, "F4").unwrap();
        let held = super::packages::hold(&root).unwrap();
        assert_eq!(land(true), Err("busy".into()), "another launcher has the folder");
        drop(held);
        let closed = ReadOnly::new(root.clone());
        fs::remove_file(root.join(".suspect-vise.lock")).unwrap();
        assert_eq!(land(true), Err(ERR.into()), "that is no open game");
        drop(closed);
        // Each command that changes something asks first.
        let commands = include_str!("../lib.rs").replace("\r\n", "\n");
        for name in ["community_set", "community_remove", "community_install", "community_bundle"] {
            let body = commands.split_once(&format!("fn {name}(")).unwrap().1.split_once("\n}").unwrap().0;
            let at = |what: &str| body.find(what).unwrap_or_else(|| panic!("{name}: {what}"));
            let root = at("selected_mod_root(");
            for what in ["UPDATE_ACTION.try_lock()", "engine::Busy::take()?", "!engine::running_game().is_empty()"] {
                assert!(at(what) < root, "{name}: {what}");
            }
            // The engine's folder for itself, or `mods::put` (with `shared_vise::install`) and `land`, which take it too.
            assert!(["packages::hold(&root)?", "mods::put(", "packages::fetch("].iter().any(|w| body.contains(w)), "{name}");
        }
    }

    #[test]
    fn a_game_opened_meanwhile_is_not_changed() {
        let s = Scratch::new("kerosene-meanwhile");
        let root = engine(&s);
        let (zip, sha) = release(&s, &[]);
        // Opened from Steam or by another launcher while the archive was read and unpacked.
        let before = tree(&root);
        assert_eq!(super::put(&root, &zip, &sha, "F4", &create, &mut unless_open(|| false)), Err("busy".into()));
        assert_eq!(tree(&root), before);
        put(&root, &zip, &sha, "F4").unwrap();
        let there = tree(&root);
        assert_eq!(super::remove(&s.0, &root, || false), Err("busy".into()));
        assert_eq!(tree(&root), there);
    }

    #[test]
    fn whichever_move_fails_all_of_it_goes_back() {
        let s = Scratch::new("kerosene-back");
        let root = engine(&s);
        let (zip, sha) = release(&s, &[("mods/Kerosene/cars.txt", "cars")]);
        write(&root, "plugins/Kerosene/cars.txt", "the player's");
        let tried = |what: &str| {
            let before = tree(&root);
            for n in 0.. {
                if super::put(&root, &zip, &sha, "F4", &create, &mut failing(n)).is_ok() {
                    assert!(n > 0, "{what}");
                    break;
                }
                assert_eq!(more(&before, &tree(&root)), more(&[], &[]), "{what} {n}");
                assert_eq!(tree(&root), before, "{what} {n}");
            }
        };
        tried("new");
        // Of the player's until they delete it: until another is in its place it is not said to be ours.
        fs::remove_file(root.join("plugins/Kerosene/cars.txt")).unwrap();
        tried("a part of it");
        assert_eq!(state(&root), ("ready", false, true));
        let there = tree(&root);
        for n in 0..5 {
            assert_eq!((take_out(&s.0, &root, &mut failing(n)), tree(&root) == there), (Err(ERR.into()), true), "{n}");
        }
    }

    /// Windows looks for the bridge of a plugin in the engine's own folder too, wherever the plugin is.
    #[test]
    fn the_bridge_stays_for_a_plugin_of_the_mods_folders() {
        let s = Scratch::new("kerosene-bridge-mods");
        let root = engine(&s);
        let (zip, sha) = release(&s, &[]);
        for dir in [s.0.mods(), root.join("mods"), s.0.versions().join("mods")] {
            put(&root, &zip, &sha, "F4").unwrap();
            write(&dir, "trainer.asi", "the player's");
            remove(&root).unwrap();
            assert_eq!(shared_vise::bridge_there(&root), Some(true), "{}", dir.display());
            fs::remove_dir_all(dir).unwrap();
            fs::remove_file(root.join(shared_vise::BRIDGE)).unwrap();
        }
    }

    #[test]
    fn an_installation_that_is_cut_is_ended_by_the_next() {
        let s = Scratch::new("kerosene-cut");
        let root = engine(&s);
        let (zip, sha) = release(&s, &[]);
        write(&root, "plugins/Kerosene/peds.txt", "the player's list");
        let before = tree(&root);
        for n in 0.. {
            if !cut(n, |go| super::put(&root, &zip, &sha, "F4", &create, go)) {
                assert!(n > 5, "{n}");
                break;
            }
            assert_eq!((more(&before, &tree(&root)).len(), state(&root)), (0, ("missing", false, false)), "{n}");
            put(&root, &zip, &sha, "F4").unwrap();
            assert_eq!(state(&root), ("ready", false, true), "{n}");
            remove(&root).unwrap();
            assert_eq!(more(&tree(&root), &before), [SETTINGS], "{n}: nothing else is left of either");
            fs::remove_file(root.join(SETTINGS)).unwrap();
        }
    }

    #[test]
    fn a_removal_that_is_cut_is_ended_by_the_next() {
        let s = Scratch::new("kerosene-cut-out");
        let root = engine(&s);
        let (zip, sha) = release(&s, &[]);
        write(&root, "plugins/Kerosene/state.ini", "the player's");
        let before = tree(&root);
        for n in 0.. {
            put(&root, &zip, &sha, "F4").unwrap();
            set(&root, "kerosene", "VISE", true).unwrap();
            if !cut(n, |go| take_out(&s.0, &root, go)) {
                assert!(n > 5, "{n}");
                break;
            }
            assert_eq!(more(&before, &tree(&root)).len(), 0, "{n}");
            // It is still the launcher's, or it can be put there again.
            if state(&root).0 == "missing" {
                put(&root, &zip, &sha, "F4").unwrap();
            }
            assert!(ours(&root), "{n}: {:?}", state(&root));
            remove(&root).unwrap();
            assert_eq!(more(&tree(&root), &before), [SETTINGS], "{n}: nothing else is left of either");
        }
    }

    #[test]
    fn the_players_own_texts_of_its_licence_stay() {
        let s = Scratch::new("kerosene-texts");
        let root = engine(&s);
        let (zip, sha) = release(&s, &[]);
        write(&root, LICENCE, "with the player's notes");
        write(&root, "community/Kerosene-THIRD-PARTY.txt", "and here");
        let before = tree(&root);
        put(&root, &zip, &sha, "F4").unwrap();
        assert_eq!(more(&before, &tree(&root)).len(), 0);
        remove(&root).unwrap();
        assert_eq!(more(&before, &tree(&root)), more(&[], &[]));
    }

    #[test]
    fn what_it_is_made_of_is_said_beside_it() {
        let s = Scratch::new("kerosene-credits");
        let root = engine(&s);
        let (zip, sha) = release(&s, &[]);
        put(&root, &zip, &sha, "F4").unwrap();
        assert_eq!(fs::read_to_string(root.join("community/Kerosene-THIRD-PARTY.txt")).ok().as_deref(), Some("credits"));
        remove(&root).unwrap();
        assert!(!root.join("community/Kerosene-THIRD-PARTY.txt").exists());
    }

    #[test]
    fn an_engine_that_is_deleted_leaves_what_the_player_has_in_it() {
        let s = Scratch::new("kerosene-deleted");
        let (zip, sha) = release(&s, &[]);
        let backups = s.0.root.join("backups");
        let root = engine(&s);
        put(&root, &zip, &sha, "F4").unwrap();
        crate::update::remove_engine(&s.0, "v2.1.0").unwrap();
        assert!(!root.exists() && !backups.exists(), "it had nothing of the player's");
        for taken_out in [false, true] {
            let root = engine(&s);
            put(&root, &zip, &sha, "F4").unwrap();
            for (name, text) in [("peds.txt", "my list"), ("bookmarks.txt", "home"), ("themes/mine.ini", "x"), ("settings.ini", "menu_key=F2")] {
                write(&root.join(DATA), name, text);
            }
            if taken_out {
                remove(&root).unwrap();
            }
            crate::update::remove_engine(&s.0, "v2.1.0").unwrap();
            assert!(!root.exists());
            let kept: Vec<_> = fs::read_dir(&backups).into_iter().flatten().flatten().map(|e| e.path()).collect();
            assert_eq!(kept.len(), 1, "{kept:?}");
            assert_eq!(more(&tree(&kept[0]), &[]), ["bookmarks.txt", "peds.txt", "settings.ini", "themes/mine.ini"]);
            fs::remove_dir_all(&backups).unwrap();
        }
    }

    #[test]
    fn a_file_in_use_stops_it_and_changes_nothing() {
        let s = Scratch::new("kerosene-in-use");
        let root = engine(&s);
        let (zip, sha) = release(&s, &[]);
        put(&root, &zip, &sha, "F4").unwrap();
        let there = tree(&root);
        // Another program reads it, or lets nobody else do it.
        for (rel, share) in [(OFF, 1), ("plugins/Kerosene/peds.txt", 1), (shared_vise::BRIDGE, 1), (NOTE, 1), ("plugins/Kerosene/peds.txt", 0)] {
            let held = fs::OpenOptions::new().read(true).share_mode(share).open(root.join(rel)).unwrap();
            assert_eq!(remove(&root), Err(ERR.into()), "{rel}");
            if rel == OFF {
                assert_eq!(set(&root, "kerosene", "VISE", true), Err(ERR.into()));
            }
            drop(held);
            assert_eq!((tree(&root) == there, state(&root)), (true, ("ready", false, true)), "{rel}");
        }
        remove(&root).unwrap();
        // The download too: nobody may be writing in it.
        let before = tree(&root);
        let held = fs::OpenOptions::new().write(true).share_mode(3).open(&zip).unwrap();
        assert_eq!((put(&root, &zip, &sha, "F4"), tree(&root) == before), (Err(ERR.into()), true));
        drop(held);
        put(&root, &zip, &sha, "F4").unwrap();
    }

    #[test]
    fn an_engine_folder_that_is_a_link_is_not_touched() {
        let s = Scratch::new("kerosene-link");
        let real = engine(&s);
        let elsewhere = s.0.root.join("elsewhere");
        fs::rename(&real, &elsewhere).unwrap();
        junction(&real, &elsewhere);
        let before = tree(&elsewhere);
        let (zip, _) = release(&s, &[]);
        assert!(!valid_root(&s.0.versions(), &real) && super::packages::hold(&real).is_err());
        assert!(super::packages::land(&s.0, &real, super::packages::Package::Kerosene, &zip, || true).is_err());
        assert_eq!(tree(&elsewhere), before);
        fs::remove_dir(&real).unwrap();
    }

    #[test]
    fn another_engine_version_starts_without_it_and_the_old_one_keeps_it() {
        let s = Scratch::new("kerosene-update");
        let root = engine(&s);
        let (zip, sha) = release(&s, &[]);
        put(&root, &zip, &sha, "F4").unwrap();
        set(&root, "kerosene", "VISE", true).unwrap();
        let before = tree(&root);
        let package = s.0.root.join("engine.zip");
        let mut w = zip::ZipWriter::new(fs::File::create(&package).unwrap());
        w.start_file(crate::home::ENGINE_EXE, zip::write::SimpleFileOptions::default()).unwrap();
        w.write_all(b"newer").unwrap();
        w.finish().unwrap();
        crate::update::install_engine(&s.0, &package, "v2.1.1", "2.1.1", "", "signed").unwrap();
        let new = s.0.versions().join("v2.1.1");
        assert_eq!((tree(&root) == before, state(&new)), (true, ("missing", false, false)));
        shared_vise::install(&new).unwrap();
        assert_eq!((state(&new), shared_vise::bridge_there(&new)), (("missing", false, false), None), "VISE alone, as in a new engine");
        put(&new, &zip, &sha, "F4").unwrap();
        assert_eq!((state(&new), state(&root)), (("ready", false, true), ("ready", true, true)));
        crate::update::remove_engine(&s.0, "v2.1.0").unwrap();
        assert_eq!(state(&new), ("ready", false, true));
    }

    #[test]
    fn one_of_the_players_own_is_left_alone() {
        let s = Scratch::new("kerosene-own");
        let root = engine(&s);
        let (zip, sha) = release(&s, &[]);
        write(&root, ON, "the player's");
        let before = tree(&root);
        assert_eq!(state(&root), ("own", true, false));
        assert!(put(&root, &zip, &sha, "F4").is_err() && remove(&root).is_err() && set(&root, "kerosene", "VISE", false).is_err());
        assert_eq!(tree(&root), before);
        assert!(sleep_vise(&root).is_err(), "it needs VISE too");
        // The one the launcher put, which the player has changed for another.
        fs::remove_file(root.join(ON)).unwrap();
        put(&root, &zip, &sha, "F4").unwrap();
        write(&root, OFF, "newer");
        assert_eq!(state(&root), ("own", false, false));
        assert!(remove(&root).is_err());
        sleep_vise(&root).unwrap();
        // Another program's bridge.
        let root = s.0.versions().join("v2.1.1");
        write(&root, crate::home::ENGINE_EXE, "x");
        shared_vise::install(&root).unwrap();
        write(&root, "ViceHook.dll", "another");
        assert_eq!(put(&root, &zip, &sha, "F4"), Err("kero_bridge".into()));
        assert_eq!(read(&root, "ViceHook.dll"), "another");
    }

    #[test]
    fn it_needs_vise_and_its_own_parts() {
        let s = Scratch::new("kerosene-parts");
        let root = s.0.versions().join("v2.1.0");
        write(&root, crate::home::ENGINE_EXE, "x");
        let (zip, sha) = release(&s, &[]);
        assert_eq!(put(&root, &zip, &sha, "F4"), Err("vise_first".into()));
        shared_vise::install(&root).unwrap();
        put(&root, &zip, &sha, "F4").unwrap();
        fs::rename(root.join("vise_core.dll"), root.join("core.away")).unwrap();
        assert_eq!(state(&root), ("vise", false, false));
        fs::rename(root.join("core.away"), root.join("vise_core.dll")).unwrap();
        for (gone, says) in [("ViceHook.dll", "bridge"), ("plugins/Kerosene/peds.txt", "parts")] {
            fs::remove_file(root.join(gone)).unwrap();
            assert_eq!(state(&root), (says, false, false));
            put(&root, &zip, &sha, "F4").unwrap();
            assert_eq!(state(&root), ("ready", false, true), "{gone} is put back");
        }
    }

    #[test]
    fn removing_it_leaves_what_is_the_players() {
        let s = Scratch::new("kerosene-out");
        let root = engine(&s);
        let clean = tree(&root);
        let (zip, sha) = release(&s, &[("mods/Kerosene/a.txt", "a"), ("mods/Kerosene/b.txt", "b"), ("mods/Kerosene/deep/c.txt", "c"), ("mods/Kerosene/d.txt", "d")]);
        put(&root, &zip, &sha, "F4").unwrap();
        // As it came, it goes without leaving anything but its settings.
        remove(&root).unwrap();
        assert_eq!(tree(&root).into_iter().filter(|n| !clean.contains(n)).count(), 1);
        assert!(!root.join("plugins/disabled").exists() && root.join(SETTINGS).is_file());
        put(&root, &zip, &sha, "F4").unwrap();
        set(&root, "kerosene", "VISE", true).unwrap();
        write(&root, "plugins/Kerosene/peds.txt", "my list");
        write(&root, "plugins/Kerosene/state.ini", "x");
        write(&root, "plugins/Kerosene/themes/mine.ini", "x");
        // Emptied, a folder in its place, a link in place of its folder, and one that is gone.
        write(&root, "plugins/Kerosene/a.txt", "");
        fs::remove_file(root.join("plugins/Kerosene/b.txt")).unwrap();
        write(&root, "plugins/Kerosene/b.txt/note.txt", "x");
        let elsewhere = s.0.root.join("elsewhere");
        write(&elsewhere, "c.txt", "c");
        fs::remove_dir_all(root.join("plugins/Kerosene/deep")).unwrap();
        junction(&root.join("plugins/Kerosene/deep"), &elsewhere);
        fs::remove_file(root.join("plugins/Kerosene/d.txt")).unwrap();
        let there = tree(&root);
        // A file that cannot go: the others come back.
        assert_eq!((take_out(&s.0, &root, &mut failing(1)), tree(&root)), (Err(ERR.into()), there));
        remove(&root).unwrap();
        assert_eq!(state(&root), ("missing", false, false));
        let mut left: Vec<String> = tree(&root).into_iter().filter(|n| !clean.contains(n)).map(|n| n.split_once(' ').unwrap().0.to_string()).collect();
        left.sort();
        assert_eq!(left, ["a.txt", "b.txt/note.txt", "deep/c.txt", "peds.txt", "settings.ini", "state.ini", "themes/mine.ini"].map(|n| format!("plugins/Kerosene/{n}")));
        assert_eq!(read(&elsewhere, "c.txt"), "c", "what a link leads to is not its own, however alike");
        // Back again: the player's list and settings are still theirs.
        fs::remove_dir(root.join("plugins/Kerosene/deep")).unwrap();
        fs::remove_dir_all(root.join("plugins/Kerosene/b.txt")).unwrap();
        write(&root, SETTINGS, "menu_key=F2\n");
        put(&root, &zip, &sha, "F4").unwrap();
        assert_eq!((state(&root), read(&root, "plugins/Kerosene/peds.txt").as_str(), read(&root, SETTINGS).as_str()), (("ready", false, true), "my list", "menu_key=F2\n"));
    }

    #[test]
    fn the_bridge_goes_with_it_unless_another_plugin_could_need_it() {
        let s = Scratch::new("kerosene-bridge");
        let root = engine(&s);
        let clean = tree(&root);
        let (zip, sha) = release(&s, &[]);
        let bridge = root.join(shared_vise::BRIDGE);
        for (other, stays) in [("", false), ("plugins/vi-emotes-pose.asi", false), ("plugins/data.txt", false), ("plugins/addon.asi", true), ("plugins/disabled/addon.DLL", true), ("packages/one/x.txt", true)] {
            put(&root, &zip, &sha, "F4").unwrap();
            if !other.is_empty() {
                write(&root, other, "x");
            }
            remove(&root).unwrap();
            assert_eq!((bridge.exists(), root.join(HOOK_SETTINGS).exists()), (stays, stays), "{other}");
            // The next one finds it there. It is not of that installation, so it is not taken out.
            if stays {
                fs::remove_file(root.join(other)).unwrap();
                let _ = fs::remove_dir_all(root.join("packages"));
                put(&root, &zip, &sha, "F4").unwrap();
                remove(&root).unwrap();
                assert!(bridge.exists(), "{other}");
                fs::remove_file(&bridge).unwrap();
                fs::remove_file(root.join(HOOK_SETTINGS)).unwrap();
            } else if !other.is_empty() {
                fs::remove_file(root.join(other)).unwrap();
            }
        }
        // Its keys are the player's once they are changed.
        put(&root, &zip, &sha, "F4").unwrap();
        write(&root, HOOK_SETTINGS, "[keys]\r\nreload_key=0\r\n");
        remove(&root).unwrap();
        assert!(!bridge.exists() && root.join(HOOK_SETTINGS).exists());
        fs::remove_file(root.join(HOOK_SETTINGS)).unwrap();
        fs::remove_dir_all(root.join(DATA)).unwrap();
        let _ = fs::remove_dir(root.join("plugins/disabled"));
        assert_eq!(tree(&root), clean);
    }

    #[test]
    fn a_note_that_names_other_files_is_none() {
        let s = Scratch::new("kerosene-note");
        let root = engine(&s);
        let (zip, sha) = release(&s, &[]);
        put(&root, &zip, &sha, "F4").unwrap();
        let note = read(&root, NOTE);
        for bad in ["vise_core.dll", "plugins/Kerosene/../vise-menu.asi", "plugins/Kerosene/", "C:/x", "plugins/Kerosene/C:/x", r"plugins/Kerosene/..\x", "plugins/Kerosene/x:y"] {
            write(&root, NOTE, &format!("{note}{}  {bad}\n", "a".repeat(64)));
            assert!(noted(&root).is_none() && remove(&root).is_err(), "{bad}");
        }
        write(&root, NOTE, &note);
        assert!(ours(&root));
        // Two of them: neither is taken for the launcher's.
        fs::copy(root.join(OFF), root.join(ON)).unwrap();
        assert!(!ours(&root) && state(&root).0 == "conflict" && remove(&root).is_err());
    }

    #[test]
    fn its_key_is_one_that_opens_nothing_else() {
        let s = Scratch::new("kerosene-key");
        let root = engine(&s);
        assert_eq!(info(&s.0, &root), Info { key: "F4".into(), ..Info::default() });
        write(&s.0.data(), crate::dialect::TOML, "[suspect]\nmenu_key = \"F4\"\nmonitor_key = \"F3\"\n");
        assert_eq!(info(&s.0, &root).key, "F2");
        write(&s.0.data(), crate::dialect::TOML, "[controls.bindings]\njump = \"F4\"\nhorn = \"J, F3\"\n");
        assert_eq!(info(&s.0, &root).key, "F2", "keys of the game");
        fs::remove_file(crate::settings::path(&s.0)).unwrap();
        write(&root, "plugins/vise-menu-settings.json", r#"{"version":1,"ui":{"toggle_vk":115}}"#);
        assert_eq!(info(&s.0, &root).key, "F3");
        write(&root, SETTINGS, "# x\nmenu_key=auto\n");
        assert_eq!(info(&s.0, &root).key, "F7");
        for (ini, off) in [("[vise]\nenable_overlay = false\n", true), ("[vise]\nframe_gen_compat = safe\n", true), ("[vise]\n;enable_overlay = false\n", false)] {
            write(&root, "vise.ini", ini);
            assert_eq!(info(&s.0, &root).hidden, off, "{ini}");
        }
        for at in [s.0.mods(), root.join("mods")] {
            write(&at, "ViceHook.dll", "x");
            assert_eq!(outside(&s.0, &root), Some(at.join("ViceHook.dll")));
            fs::remove_file(at.join("ViceHook.dll")).unwrap();
        }
        assert_eq!(outside(&s.0, &root), None);
    }

    /// `SUSPECT_TEST_PACKAGES` is the folder with the release as its author publishes it. Nothing of it is run.
    #[test]
    #[ignore = "Needs the published release: SUSPECT_TEST_PACKAGES"]
    fn the_real_release() {
        let zip = PathBuf::from(std::env::var_os("SUSPECT_TEST_PACKAGES").unwrap()).join("Kerosene-0.14.0-alpha-larp.zip");
        assert_eq!(fs::metadata(&zip).unwrap().len(), SIZE);
        let s = Scratch::new("kerosene-real");
        let root = engine(&s);
        let clean = tree(&root);
        install(&root, &zip, &s.0, &|| true).unwrap();
        assert_eq!((state(&root), noted(&root).unwrap().len()), (("ready", false, true), 239), "its 237 files, its credits and the bridge");
        assert_eq!(crate::update::sha256_file(&root.join(OFF)).unwrap(), "3cc14d1fa223cea1742c6f8a2bbf14263fbaecf8a3d9fa5803c17ad80762d70d");
        for gone in ["update.bat", "update.sh", "updater"] {
            assert!(!root.join(DATA).join(gone).exists());
        }
        for on in [true, false, true] {
            set(&root, "kerosene", "VISE", on).unwrap();
            shared_vise::install(&root).unwrap();
            assert_eq!(state(&root), ("ready", on, true));
        }
        remove(&root).unwrap();
        assert_eq!(tree(&root).iter().filter(|n| !clean.contains(n)).count(), 1, "the settings");
    }
}
