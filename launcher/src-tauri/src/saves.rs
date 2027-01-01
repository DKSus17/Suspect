// SPDX-License-Identifier: GPL-3.0-or-later
//! The player's saved games. The runtime keeps them in folders below
//! `VIctorySuspect\data\<title>\saves\<user>\<service>\<container>~<hash>`; the
//! story's containers are named `SARC` and four digits, `Player` is the
//! profile and `SettingsProfileSettings` the game's own settings.
//!
//! Nothing here is deleted for good: every change first copies the whole
//! `saves` folder to the launcher's library (`launcher\saves\<id>`), where the
//! player can choose a copy to play again. Never while the game runs.
//!
//! [`keep_played`] also makes one after each session (`saves/played.rs`). What keeps all of this whole when
//! something else happens meanwhile is in `saves/safe.rs`.
//!
//! What goes wrong is answered with a code (`saves_link`), and with why after it where there is more to say
//! (`saves_copy:saves_link`): the window has the words of each, `e_<code>` in `ui/i18n.js`.

mod played;
mod safe;
pub use played::{keep_missed, keep_played};
pub use safe::{hold, hold_now};
pub(crate) use safe::unfinished;

use serde::Serialize;
use std::io::Read;
use std::path::{Path, PathBuf};

/// The title's folder of the runtime's data.
const TITLE: &str = "7952987A";
/// Copies made before a change that are kept (the player's own copies always are; `saves/played.rs` has its own rule).
const AUTOMATIC_KEPT: usize = 10;
const AUTOMATIC: &str = "auto-";
const OWN: &str = "copy-";
const PLAYED: &str = "play-";

#[derive(Serialize, Debug, Clone, PartialEq)]
pub struct Slot {
    /// `SARC0015`.
    name: String,
    /// The container's folder name.
    id: String,
    bytes: u64,
    /// Seconds since 1970 of its newest file.
    modified: u64,
}

#[derive(Serialize, Debug, Clone, PartialEq)]
pub struct Copy {
    id: String,
    name: String,
    /// `own`: the player's; `safety`: before a change of the saves; `played`: after a session.
    kind: &'static str,
    /// The launcher made it on its own.
    automatic: bool,
    created: u64,
    slots: usize,
}

#[derive(Serialize, Debug, Clone, PartialEq)]
pub struct Saves {
    slots: Vec<Slot>,
    copies: Vec<Copy>,
    /// Why the last copy after a session could not be made; empty when it could.
    failed: String,
    /// The saved games of the other engine, which [`bring`] puts here.
    pub other: Vec<Slot>,
}

/// Where the saves and their copies are.
pub struct Places {
    pub saves: PathBuf,
    pub library: PathBuf,
}

pub fn places(private: &Path) -> Places {
    Places {
        saves: private.join("data").join(TITLE).join("saves"),
        library: private.join("launcher").join("saves"),
    }
}

fn seconds(t: std::time::SystemTime) -> u64 {
    t.duration_since(std::time::UNIX_EPOCH)
        .map_or(0, |d| d.as_secs())
}

/// A folder that is really there, and not a link to somewhere else.
fn plain_dir(path: &Path) -> bool {
    std::fs::symlink_metadata(path).is_ok_and(|m| m.is_dir() && !m.file_type().is_symlink())
}

fn subdirs(path: &Path) -> Vec<PathBuf> {
    let Ok(entries) = std::fs::read_dir(path) else {
        return Vec::new();
    };
    let mut out: Vec<PathBuf> = entries
        .flatten()
        .map(|e| e.path())
        .filter(|p| plain_dir(p))
        .collect();
    out.sort();
    out
}

fn name_of(path: &Path) -> String {
    path.file_name()
        .map(|n| n.to_string_lossy().into_owned())
        .unwrap_or_default()
}

/// The containers below `saves`: `<user>\<service>\<container>`.
fn containers(saves: &Path) -> Vec<PathBuf> {
    subdirs(saves)
        .iter()
        .flat_map(|user| subdirs(user))
        .flat_map(|service| subdirs(&service))
        .collect()
}

/// `SARC0015` of `SARC0015~f3ad35e1a05a7da0`; nothing for the other containers.
fn slot_name(container: &str) -> Option<&str> {
    let (name, hash) = container.split_once('~')?;
    let digits = name.strip_prefix("SARC")?;
    (digits.len() == 4
        && digits.bytes().all(|b| b.is_ascii_digit())
        && !hash.is_empty()
        && hash.bytes().all(|b| b.is_ascii_hexdigit()))
    .then_some(name)
}

/// The profile goes with the story when it starts from zero; the game's settings stay.
fn story(container: &str) -> bool {
    slot_name(container).is_some() || container.starts_with("Player~")
}

/// Size and newest change of what is below `dir`, without what is in an [`unfinished`] save. The page asks for them
/// with the game open too: what an entry is comes from the listing of its folder, and no file is opened for it.
fn measure(dir: &Path) -> (u64, u64) {
    let (mut bytes, mut newest) = (0, 0);
    let Ok(entries) = std::fs::read_dir(dir) else {
        return (0, 0);
    };
    for e in entries.flatten() {
        let Ok(meta) = e.metadata() else { continue };
        if meta.is_dir() {
            if !unfinished(&e.file_name()) {
                let (b, n) = measure(&e.path());
                bytes += b;
                newest = newest.max(n);
            }
        } else if meta.is_file() {
            bytes += meta.len();
            newest = newest.max(meta.modified().map_or(0, seconds));
        }
    }
    (bytes, newest)
}

fn copy_tree(from: &Path, to: &Path) -> Result<(), String> {
    std::fs::create_dir_all(to).map_err(|e| e.to_string())?;
    for e in std::fs::read_dir(from).map_err(|e| e.to_string())? {
        let e = e.map_err(|e| e.to_string())?;
        let kind = e.file_type().map_err(|e| e.to_string())?;
        let target = to.join(e.file_name());
        if kind.is_symlink() {
            return Err("saves_link".into());
        } else if kind.is_dir() {
            if !unfinished(&e.file_name()) {
                copy_tree(&e.path(), &target)?;
            }
        } else {
            std::fs::copy(e.path(), &target).map_err(|e| e.to_string())?;
        }
    }
    Ok(())
}

fn valid_copy(id: &str) -> bool {
    id.strip_prefix(AUTOMATIC)
        .or_else(|| id.strip_prefix(OWN))
        .or_else(|| id.strip_prefix(PLAYED))
        .is_some_and(|rest| {
            !rest.is_empty()
                && rest.len() <= 24
                && rest.bytes().all(|b| b.is_ascii_digit() || b == b'-')
        })
}

fn kind_of(id: &str) -> &'static str {
    if id.starts_with(OWN) {
        "own"
    } else if id.starts_with(PLAYED) {
        "played"
    } else {
        "safety"
    }
}

fn valid_name(name: &str) -> bool {
    !name.trim().is_empty() && name.chars().count() <= 48 && !name.chars().any(char::is_control)
}

/// Copies the current saves to the library with the time `at`; the copy's id.
/// The copy is complete and compared before it gets its name: a copy cut short is never listed.
fn store(p: &Places, prefix: &str, at: u64, name: &str) -> Result<String, String> {
    let id = (0..1000)
        .map(|n| format!("{prefix}{at}-{n}"))
        .find(|id| !p.library.join(id).exists())
        .ok_or("saves_many")?;
    let part = p.library.join(format!("{id}.part"));
    let done = safe::copy_whole(&p.saves, &part.join("saves"))
        .and_then(|()| std::fs::write(part.join("name.txt"), name).map_err(|e| e.to_string()))
        .and_then(|()| safe::rename(&part, &p.library.join(&id)));
    if done.is_err() {
        let _ = std::fs::remove_dir_all(&part);
    }
    done.map(|()| id)
}

/// Copies the current saves to the library; the copy's id, or none when there is nothing to copy.
fn keep(p: &Places, name: &str, automatic: bool) -> Result<Option<String>, String> {
    if !valid_name(name) {
        return Err("saves_name".into());
    }
    let failed = |why| format!("saves_copy:{why}");
    // Games behind a link are not "nothing to copy": what comes next could take them away.
    safe::patiently(|| safe::tree(&p.saves)).map_err(failed)?;
    if containers(&p.saves).is_empty() {
        return Ok(None);
    }
    let now = seconds(std::time::SystemTime::now());
    let prefix = if automatic { AUTOMATIC } else { OWN };
    let id = safe::patiently(|| store(p, prefix, now, name.trim())).map_err(failed)?;
    if automatic {
        safe::sweep(&p.library);
        let others = copies(p).into_iter().filter(|c| c.kind == "safety" && c.id != id).map(|c| (c.id, c.created)).collect();
        for old in safe::too_old(others, now, AUTOMATIC_KEPT) {
            let _ = safe::take_away(&p.library.join(old));
        }
    }
    Ok(Some(id))
}

/// Safety copies made before a version's first start: the newest are kept, never the originals touched.
pub const VERSION_BACKUPS_KEPT: usize = 5;

/// Where the copies made before a version's first start go (beside the save library).
pub fn version_backups_dir(p: &Places) -> PathBuf {
    p.library.with_file_name("save-backups")
}

fn safe_tag(tag: &str) -> String {
    tag.chars().map(|c| if c.is_ascii_alphanumeric() || c == '.' || c == '-' { c } else { '_' }).take(40).collect()
}

/// Before the first start of `tag`: copies the player's whole saves folder to
/// `save-backups\<now>-<tag>` (complete before it is named), keeps the newest
/// [`VERSION_BACKUPS_KEPT`] and notes the version, so later starts do not copy again.
/// The saves themselves are only read. `Ok(None)`: done before, or nothing to copy.
pub fn backup_before_version(p: &Places, tag: &str, now: u64) -> Result<Option<PathBuf>, String> {
    let root = version_backups_dir(p);
    let tag = safe_tag(tag);
    let done = root.join(format!("done-{tag}"));
    if done.is_file() {
        return Ok(None);
    }
    let _held = hold(p)?;
    std::fs::create_dir_all(&root).map_err(|e| e.to_string())?;
    let mut made = None;
    if plain_dir(&p.saves) && measure(&p.saves).0 > 0 {
        let target = root.join(format!("{now:011}-{tag}"));
        let part = root.join(format!("{now:011}-{tag}.part"));
        let _ = std::fs::remove_dir_all(&part);
        if let Err(why) = safe::patiently(|| safe::copy_whole(&p.saves, &part.join("saves"))).and_then(|()| safe::rename(&part, &target)) {
            let _ = std::fs::remove_dir_all(&part);
            return Err(format!("saves_start:{why}"));
        }
        safe::sweep(&root);
        let at = |d: &Path| name_of(d).split('-').next().and_then(|s| s.parse().ok()).unwrap_or(0);
        let others = subdirs(&root).into_iter().filter(|d| *d != target && !name_of(d).ends_with(".part")).map(|d| (at(&d), d)).map(|(at, d)| (d, at)).collect();
        for old in safe::too_old(others, now, VERSION_BACKUPS_KEPT) {
            let _ = safe::take_away(&old);
        }
        std::fs::write(&done, now.to_string()).map_err(|e| e.to_string())?;
        made = Some(target);
    }
    Ok(made)
}

/// Of the year 9999: a name with a larger number is of nobody's clock.
const LAST_SECOND: u64 = 253_402_300_799;

fn copies(p: &Places) -> Vec<Copy> {
    let mut out: Vec<Copy> = subdirs(&p.library)
        .iter()
        .filter(|d| valid_copy(&name_of(d)))
        .map(|d| {
            let id = name_of(d);
            let created = id
                .split('-')
                .nth(1)
                .and_then(|s| s.parse().ok())
                .unwrap_or(0)
                .min(LAST_SECOND);
            Copy {
                name: std::fs::read_to_string(d.join("name.txt")).unwrap_or_else(|_| id.clone()),
                kind: kind_of(&id),
                automatic: !id.starts_with(OWN),
                created,
                slots: containers(&d.join("saves"))
                    .iter()
                    .filter(|c| slot_name(&name_of(c)).is_some())
                    .count(),
                id,
            }
        })
        .collect();
    // Those of one second by their count, where `-10` comes after `-9`.
    out.sort_by(|a, b| b.created.cmp(&a.created).then_with(|| (b.id.len(), &b.id).cmp(&(a.id.len(), &a.id))));
    out
}

pub fn list(p: &Places) -> Saves {
    Saves {
        slots: slots(p),
        copies: copies(p),
        failed: played::failed(p),
        other: Vec::new(),
    }
}

/// The saved games, the newest first.
pub fn slots(p: &Places) -> Vec<Slot> {
    let mut slots: Vec<Slot> = containers(&p.saves)
        .iter()
        .filter_map(|c| {
            let id = name_of(c);
            let name = slot_name(&id)?.to_string();
            let (bytes, modified) = measure(c);
            Some(Slot {
                name,
                id,
                bytes,
                modified,
            })
        })
        .collect();
    slots.sort_by_key(|s| std::cmp::Reverse(s.modified));
    slots
}

fn remove_containers(p: &Places, which: impl Fn(&str) -> bool) -> Result<usize, String> {
    let mut gone = 0;
    for c in containers(&p.saves).iter().filter(|c| which(&name_of(c))) {
        std::fs::remove_dir_all(c).map_err(|e| format!("saves_kept:{e}"))?;
        gone += 1;
    }
    Ok(gone)
}

/// One change the player asks for, with the game closed. `in_use` is asked again once the saves are held: the game may
/// have been started from another window meanwhile.
pub fn change(p: &Places, what: &str, id: &str, in_use: &dyn Fn() -> bool) -> Result<(), String> {
    let _held = hold(p)?;
    if in_use() {
        return Err("running".into());
    }
    match what {
        "keep" => keep(p, id, false).and_then(|k| k.map(drop).ok_or_else(|| "no_saves".into())),
        "delete_slot" => delete_slot(p, id),
        "start_over" => start_over(p),
        "restore" => restore(p, id),
        "delete_copy" => delete_copy(p, id),
        "import" => import(p, Path::new(id)).map(drop),
        _ => Err("unknown".into()),
    }
}

/// Takes one saved game away (a copy of all of them is kept first).
fn delete_slot(p: &Places, id: &str) -> Result<(), String> {
    if slot_name(id).is_none() || !containers(&p.saves).iter().any(|c| name_of(c) == id) {
        return Err("saves_gone".into());
    }
    keep(p, "Before deleting a saved game", true)?;
    remove_containers(p, |c| c == id).map(drop)
}

/// The next start begins the story from zero (a copy is kept first; the game's settings stay).
fn start_over(p: &Places) -> Result<(), String> {
    keep(p, "Before starting from zero", true)?;
    remove_containers(p, story).map(drop)
}

/// Plays a copy of the library: the current saves are kept first, then replaced.
fn restore(p: &Places, id: &str) -> Result<(), String> {
    replace(p, id, "Before choosing another saved game")
}

/// `why`: the name of the copy of the saves that go.
fn replace(p: &Places, id: &str, why: &str) -> Result<(), String> {
    let from = p.library.join(id).join("saves");
    // One with nothing in it is no copy of the launcher's: it was emptied since.
    if !valid_copy(id) || !plain_dir(&from) || containers(&from).is_empty() {
        return Err("saves_gone".into());
    }
    // Complete beside the saves before they are swapped.
    let (next, before) = (
        p.saves.with_extension("next"),
        p.saves.with_extension("before"),
    );
    for left in [&next, &before] {
        if left.exists() {
            std::fs::remove_dir_all(left).map_err(|e| e.to_string())?;
        }
    }
    let swap = || {
        safe::patiently(|| safe::copy_whole(&from, &next))?;
        // After `next` is made: keeping this one may push the oldest automatic copy out.
        keep(p, why, true)?;
        let had = p.saves.exists();
        if had {
            safe::rename(&p.saves, &before)?;
        }
        // Should this fail too, the next change or start finds them set aside (`safe::hold`).
        safe::rename(&next, &p.saves).inspect_err(|_| if had { let _ = safe::rename(&before, &p.saves); })
    };
    let done = swap();
    let _ = std::fs::remove_dir_all(if done.is_ok() { &before } else { &next });
    done
}

/// The copy of the saves that [`bring`] replaces; the window says it in the player's language (`ns_before`).
const BROUGHT: &str = "Before bringing the other engine's games";

/// Puts the saved games of the other engine in the place of these, which are copied to the library first. Both engines
/// keep them the same way, and those of `from` are only read. The game's own settings stay each engine's; one that has
/// none yet takes these.
pub fn bring(p: &Places, from: &Places, in_use: &dyn Fn() -> bool) -> Result<(), String> {
    let _held = hold(p)?;
    if in_use() {
        return Err("running".into());
    }
    if slots(from).is_empty() {
        return Err("no_saves".into());
    }
    let id = import_dir(p, &from.saves, "From the other engine", true)?;
    let done = replace(p, &id, BROUGHT);
    // The other engine still has them.
    let _ = safe::take_away(&p.library.join(id));
    done?;
    first_settings(p, &from.saves.with_file_name("storage"));
    Ok(())
}

/// The game's own settings (`storage`, beside the saves), for an engine that has none yet: other ports say that without
/// them the game takes the saved games for nobody's. All of them or none.
fn first_settings(p: &Places, from: &Path) {
    let ours = p.saves.with_file_name("storage");
    // (Its photos are in it too, so an import's limits, which are for saved games, are not for this.)
    if plain_dir(from) && !ours.exists() && copy_tree(from, &ours).is_err() {
        let _ = std::fs::remove_dir_all(&ours);
    }
}

/// Saved games that another port has on this PC.
#[derive(Serialize, Debug, Clone, PartialEq)]
pub struct Elsewhere {
    /// Whose they are, by the name of its folder.
    name: String,
    /// What [`import`] takes; the window shows it too.
    path: String,
    slots: usize,
    modified: u64,
}

/// Where a port has its data below its folder, as their own documents say.
const DATA: [&str; 2] = ["data", "game\\data"];

/// The other ports with saved games, by the folders right below `roots`; `own` is ours. Only those that keep them as our
/// engines do: `data\<title>\saves\<user>\<service>\SARC0001~<hash>`. The files are not opened. The one played last first.
pub fn elsewhere(roots: &[PathBuf], own: &Path) -> Vec<Elsewhere> {
    let mut out: Vec<Elsewhere> = Vec::new();
    for dir in roots.iter().flat_map(|root| subdirs(root)).filter(|dir| !crate::elsewhere::same(dir, own)) {
        for saves in DATA.map(|data| dir.join(data).join(TITLE).join("saves")).into_iter().filter(|saves| plain_dir(saves)) {
            let slots = slots(&Places { saves: saves.clone(), library: PathBuf::new() });
            let path = saves.display().to_string();
            if let (Some(newest), false) = (slots.first(), out.iter().any(|o| o.path.eq_ignore_ascii_case(&path))) {
                out.push(Elsewhere { name: port_of(&saves), path, slots: slots.len(), modified: newest.modified });
            }
        }
    }
    out.sort_by_key(|o| std::cmp::Reverse(o.modified));
    out
}

/// Whose a folder of saved games is, by the first of its names that says something.
fn port_of(dir: &Path) -> String {
    let plain = |name: &String| ["saves", TITLE, "data", "game"].iter().any(|n| name.eq_ignore_ascii_case(n));
    match dir.ancestors().map(name_of).find(|name| !plain(name)).unwrap_or_default() {
        name if name == "app.tequila.launcher" => "Tequila".into(),
        name if name == "app.skuza.vodka" => "VODKA".into(),
        name => name,
    }
}

/// Deletes a copy of the library for good (the player confirmed it in the page).
fn delete_copy(p: &Places, id: &str) -> Result<(), String> {
    let dir = p.library.join(id);
    if !valid_copy(id) || !plain_dir(&dir) {
        return Err("saves_gone".into());
    }
    safe::take_away(&dir)
}

/// Where the containers go when an import brings them loose: the runtime's own user and service.
const DEFAULT_USER: &str = "0009000000000001";
const DEFAULT_SERVICE: &str = "00000000-0000-0000-0000-00007952987a";
/// An import is refused past these (a saved game is a few MB).
const IMPORT_MAX_BYTES: u64 = 1 << 30;
const IMPORT_MAX_FILES: usize = 20_000;
const IMPORT_MAX_DEPTH: usize = 10;

/// A container this game writes: `SARC` + four digits, `Player` or `SettingsProfileSettings`, `~` and a hex hash.
fn known_container(name: &str) -> bool {
    let Some((kind, hash)) = name.split_once('~') else {
        return false;
    };
    let hex = !hash.is_empty() && hash.len() <= 32 && hash.bytes().all(|b| b.is_ascii_hexdigit());
    hex && (slot_name(name).is_some() || kind == "Player" || kind == "SettingsProfileSettings")
}

/// The game's containers anywhere below `dir` (not looked into), at most `IMPORT_MAX_DEPTH` deep.
pub(crate) fn find_containers(dir: &Path, depth: usize, out: &mut Vec<PathBuf>) {
    if depth > IMPORT_MAX_DEPTH {
        return;
    }
    for d in subdirs(dir) {
        if known_container(&name_of(&d)) {
            out.push(d);
        } else {
            find_containers(&d, depth + 1, out);
        }
    }
}

/// Files and bytes below `dir`; an error for a link or past the import's limits.
fn import_size(dir: &Path, files: &mut usize, bytes: &mut u64) -> Result<(), String> {
    for e in std::fs::read_dir(dir).map_err(|e| e.to_string())? {
        let e = e.map_err(|e| e.to_string())?;
        let kind = e.file_type().map_err(|e| e.to_string())?;
        if kind.is_symlink() {
            return Err("saves_from_link".into());
        } else if kind.is_dir() {
            import_size(&e.path(), files, bytes)?;
        } else {
            *files += 1;
            *bytes += e.metadata().map_err(|e| e.to_string())?.len();
        }
        if *files > IMPORT_MAX_FILES || *bytes > IMPORT_MAX_BYTES {
            return Err("saves_big".into());
        }
    }
    Ok(())
}

/// Unpacks a `.zip` into `to`: names that would leave `to` and links are refused, as are huge archives.
pub(crate) fn unzip(file: &Path, to: &Path) -> Result<(), String> {
    let f = std::fs::File::open(file).map_err(|e| e.to_string())?;
    let mut zip = zip::ZipArchive::new(f).map_err(|_| "saves_zip")?;
    if zip.len() > IMPORT_MAX_FILES {
        return Err("saves_big".into());
    }
    let mut total = 0u64;
    for i in 0..zip.len() {
        let mut entry = zip.by_index(i).map_err(|_| "saves_zip")?;
        let Some(rel) = entry.enclosed_name() else {
            return Err("saves_zip".into());
        };
        if entry.is_symlink() {
            return Err("saves_from_link".into());
        }
        let target = to.join(rel);
        if entry.is_dir() {
            std::fs::create_dir_all(&target).map_err(|e| e.to_string())?;
            continue;
        }
        total += entry.size();
        if total > IMPORT_MAX_BYTES {
            return Err("saves_big".into());
        }
        if let Some(parent) = target.parent() {
            std::fs::create_dir_all(parent).map_err(|e| e.to_string())?;
        }
        let mut out = std::fs::File::create(&target).map_err(|e| e.to_string())?;
        // The real size, not the one the archive claims.
        let written = std::io::copy(&mut (&mut entry).take(IMPORT_MAX_BYTES + 1), &mut out)
            // What Windows does not say is the archive's own: it is cut, or its bytes are not those it was made with.
            .map_err(|e| if e.raw_os_error().is_some() { e.to_string() } else { "saves_zip".into() })?;
        if written > entry.size() {
            return Err("saves_zip".into());
        }
    }
    Ok(())
}

/// The user and service folders of the current saves, or the runtime's own.
fn home(p: &Places) -> (String, String) {
    containers(&p.saves)
        .first()
        .and_then(|c| {
            let service = c.parent()?;
            Some((name_of(service.parent()?), name_of(service)))
        })
        .unwrap_or_else(|| (DEFAULT_USER.into(), DEFAULT_SERVICE.into()))
}

/// Builds a copy from the containers found in `dir`: the story's ones (saved games and the
/// player's profile) come from there; the game's settings are the player's own when they have them. `dated`: its files
/// have the time they were saved at (those out of a `.zip` have the present one).
fn import_dir(p: &Places, dir: &Path, name: &str, dated: bool) -> Result<String, String> {
    let mut found = Vec::new();
    find_containers(dir, 0, &mut found);
    if !found.iter().any(|c| slot_name(&name_of(c)).is_some()) {
        return Err("saves_none".into());
    }
    let (mut files, mut bytes) = (0, 0);
    for c in &found {
        import_size(c, &mut files, &mut bytes)?;
    }
    // Other ports keep their backups beside the saves in use, and only one of the same name is taken: that of the folder
    // the least deep and, of two alike, the one played last.
    let set = |c: &Path| c.parent().map(Path::to_path_buf);
    let mut played = std::collections::HashMap::new();
    for c in &found {
        let at = played.entry(set(c)).or_insert(0);
        *at = measure(c).1.max(*at);
    }
    found.sort_by_key(|c| (c.components().count(), std::cmp::Reverse(if dated { played[&set(c)] } else { 0 })));
    let own_settings: Vec<PathBuf> = containers(&p.saves)
        .into_iter()
        .filter(|c| !story(&name_of(c)))
        .collect();
    let mut chosen: Vec<PathBuf> = Vec::new();
    let mut take = |c: &PathBuf| {
        if !chosen.iter().any(|k| name_of(k) == name_of(c)) {
            chosen.push(c.clone());
        }
    };
    found.iter().filter(|c| story(&name_of(c))).for_each(&mut take);
    own_settings.iter().for_each(&mut take);
    found.iter().for_each(&mut take);

    let now = seconds(std::time::SystemTime::now());
    let id = (0..1000)
        .map(|n| format!("{OWN}{now}-{n}"))
        .find(|id| !p.library.join(id).exists())
        .ok_or("saves_many")?;
    let part = p.library.join(format!("{id}.part"));
    let (user, service) = home(p);
    let place = part.join("saves").join(user).join(service);
    let done = chosen
        .iter()
        .try_for_each(|c| copy_tree(c, &place.join(name_of(c))))
        .and_then(|()| std::fs::write(part.join("name.txt"), name).map_err(|e| e.to_string()))
        .and_then(|()| std::fs::rename(&part, p.library.join(&id)).map_err(|e| e.to_string()));
    if let Err(why) = done {
        let _ = std::fs::remove_dir_all(&part);
        return Err(format!("saves_import:{why}"));
    }
    Ok(id)
}

/// Brings saved games from outside (a folder or a `.zip`, from another PC or a friend) into the
/// library as a new copy of the player's own; the saves of the game are not touched until the
/// player chooses that copy. The copy's id.
fn import(p: &Places, from: &Path) -> Result<String, String> {
    let meta = std::fs::symlink_metadata(from).map_err(|_| "import_gone")?;
    let label: String = if meta.is_dir() { port_of(from) } else { from.file_stem().map(|n| n.to_string_lossy().into_owned()).unwrap_or_default() }
        .chars()
        .filter(|c| !c.is_control())
        .take(36)
        .collect();
    let name = format!("Imported: {}", if label.trim().is_empty() { "saves" } else { label.trim() });
    if meta.file_type().is_symlink() {
        return Err("saves_from_link".into());
    }
    if meta.is_dir() {
        let inside = |q: &Path| q.canonicalize().ok();
        if let (Some(f), Some(l)) = (inside(from), inside(&p.library)) {
            if f.starts_with(&l) || l.starts_with(&f) {
                return Err("saves_inside".into());
            }
        }
        let id = import_dir(p, from, &name, true)?;
        first_settings(p, &if name_of(from).eq_ignore_ascii_case("saves") { from.with_file_name("storage") } else { from.join("storage") });
        return Ok(id);
    }
    let zip = from
        .extension()
        .is_some_and(|e| e.eq_ignore_ascii_case("zip"));
    if !zip {
        return Err("saves_kind".into());
    }
    let now = seconds(std::time::SystemTime::now());
    let unpacked = p.library.join(format!("import-{now}-{}.tmp", std::process::id()));
    let _ = std::fs::remove_dir_all(&unpacked);
    let out = unzip(from, &unpacked).and_then(|()| import_dir(p, &unpacked, &name, false));
    let _ = std::fs::remove_dir_all(&unpacked);
    out
}

#[cfg(test)]
mod harm;

#[cfg(test)]
mod tests {
    use super::*;

    const SLOT: &str = "SARC0015~f3ad35e1a05a7da0";

    fn scratch(name: &str) -> Places {
        let root = std::env::temp_dir().join(format!(
            "victory-suspect-saves-{}-{name}",
            std::process::id()
        ));
        let _ = std::fs::remove_dir_all(&root);
        let p = places(&root);
        for (c, text) in [
            (SLOT, "one"),
            ("Player~333dc56ddffd8ea0", "me"),
            ("SettingsProfileSettings~0b4e25fca06268d0", "set"),
        ] {
            let dir = p.saves.join("0009").join("svc").join(c).join("v1");
            std::fs::create_dir_all(&dir).unwrap();
            std::fs::write(dir.join("0"), text).unwrap();
        }
        p
    }

    fn text(p: &Places, container: &str) -> Option<String> {
        std::fs::read_to_string(
            p.saves
                .join("0009")
                .join("svc")
                .join(container)
                .join("v1")
                .join("0"),
        )
        .ok()
    }

    #[test]
    fn should_copy_the_saves_once_per_version_and_keep_the_newest_five() {
        let p = scratch("version-backup");
        let first = backup_before_version(&p, "v2.2.0-test3", 100).unwrap().unwrap();
        assert_eq!(std::fs::read_to_string(first.join("saves").join("0009").join("svc").join(SLOT).join("v1").join("0")).unwrap(), "one");
        // The originals stay where they were.
        assert_eq!(text(&p, SLOT).as_deref(), Some("one"));
        // The same version is not copied again.
        assert_eq!(backup_before_version(&p, "v2.2.0-test3", 101).unwrap(), None);
        for (i, tag) in ["a", "b", "c", "d", "e", "f"].iter().enumerate() {
            backup_before_version(&p, tag, 200 + i as u64).unwrap().unwrap();
        }
        let kept: Vec<String> = subdirs(&version_backups_dir(&p)).iter().map(|d| name_of(d)).collect();
        assert_eq!(kept.len(), VERSION_BACKUPS_KEPT, "{kept:?}");
        assert!(!kept.iter().any(|k| k.ends_with("-v2.2.0-test3") || k.ends_with("-a")), "{kept:?}");
        assert!(kept.iter().any(|k| k.ends_with("-f")));
    }

    #[test]
    fn should_not_copy_when_there_are_no_saves_yet() {
        let root = std::env::temp_dir().join(format!("victory-suspect-saves-{}-empty", std::process::id()));
        let _ = std::fs::remove_dir_all(&root);
        let p = places(&root);
        assert_eq!(backup_before_version(&p, "v2.2.0", 1).unwrap(), None);
        assert_eq!(backup_before_version(&p, "v2.2.0", 2).unwrap(), None);
    }

    #[test]
    fn only_story_containers_are_slots() {
        assert_eq!(slot_name(SLOT), Some("SARC0015"));
        assert_eq!(slot_name("Player~333dc56ddffd8ea0"), None);
        assert_eq!(slot_name("SARC0015~..\\x"), None);
        let p = scratch("list");
        let s = list(&p);
        assert_eq!((s.slots.len(), s.slots[0].bytes), (1, 3));
        std::fs::remove_dir_all(p.library.parent().unwrap().parent().unwrap()).unwrap();
    }

    #[test]
    fn starting_over_keeps_a_copy_and_the_settings() {
        let p = scratch("over");
        start_over(&p).unwrap();
        assert_eq!(text(&p, SLOT), None);
        assert_eq!(text(&p, "Player~333dc56ddffd8ea0"), None);
        assert_eq!(
            text(&p, "SettingsProfileSettings~0b4e25fca06268d0").as_deref(),
            Some("set")
        );
        let copies = list(&p).copies;
        assert_eq!(
            (copies.len(), copies[0].slots, copies[0].automatic),
            (1, 1, true)
        );
        restore(&p, &copies[0].id).unwrap();
        assert_eq!(text(&p, SLOT).as_deref(), Some("one"));
        std::fs::remove_dir_all(p.library.parent().unwrap().parent().unwrap()).unwrap();
    }

    #[test]
    fn choosing_a_copy_keeps_what_was_played() {
        let p = scratch("choose");
        let mine = keep(&p, "Mine", false).unwrap().unwrap();
        std::fs::write(
            p.saves
                .join("0009")
                .join("svc")
                .join(SLOT)
                .join("v1")
                .join("0"),
            "two",
        )
        .unwrap();
        restore(&p, &mine).unwrap();
        assert_eq!(text(&p, SLOT).as_deref(), Some("one"));
        let kept = list(&p).copies.into_iter().find(|c| c.automatic).unwrap();
        restore(&p, &kept.id).unwrap();
        assert_eq!(text(&p, SLOT).as_deref(), Some("two"));
        std::fs::remove_dir_all(p.library.parent().unwrap().parent().unwrap()).unwrap();
    }

    #[test]
    fn the_saved_games_go_from_one_engine_to_the_other_and_back() {
        let s = crate::home::scratch::Scratch::new("both-engines");
        let (classic, native) = (places(&s.0.root), crate::native::saves(&s.0));
        let write = |p: &Places, container: &str, version: &str, what: &str| {
            let v = p.saves.join(DEFAULT_USER).join(DEFAULT_SERVICE).join(container).join(version);
            std::fs::create_dir_all(&v).unwrap();
            std::fs::write(v.join("0"), what).unwrap();
        };
        let read = |p: &Places, container: &str, version: &str| std::fs::read_to_string(p.saves.join(DEFAULT_USER).join(DEFAULT_SERVICE).join(container).join(version).join("0")).ok();
        let (player, settings) = ("Player~333dc56ddffd8ea0", "SettingsProfileSettings~0b4e25fca06268d0");
        let no = || false;
        assert_eq!(bring(&native, &classic, &no).unwrap_err(), "no_saves");
        for (container, what) in [(SLOT, "one"), (player, "me"), (settings, "classic's")] {
            write(&classic, container, "v3", what);
        }
        assert_eq!(bring(&native, &classic, &|| true).unwrap_err(), "running");
        assert!(slots(&native).is_empty());

        // To Native, which has none: all of it, and no copy of nothing.
        bring(&native, &classic, &no).unwrap();
        assert_eq!([SLOT, player, settings].map(|c| read(&native, c, "v3").unwrap()), ["one", "me", "classic's"]);
        assert!(list(&native).copies.is_empty());

        // Played on in Native, and back: Classic's goes to its copies, whatever the versions' numbers; its settings stay.
        std::fs::remove_dir_all(native.saves.join(DEFAULT_USER).join(DEFAULT_SERVICE).join(SLOT)).unwrap();
        write(&native, SLOT, "v2", "two");
        write(&native, settings, "v9", "native's");
        bring(&classic, &native, &no).unwrap();
        assert_eq!((read(&classic, SLOT, "v2").as_deref(), read(&classic, SLOT, "v3")), (Some("two"), None));
        assert_eq!((read(&classic, settings, "v3").as_deref(), read(&classic, settings, "v9")), (Some("classic's"), None));
        assert_eq!(read(&native, SLOT, "v2").as_deref(), Some("two"), "only read");
        let kept = list(&classic).copies;
        assert_eq!((kept.len(), kept[0].kind, kept[0].name.as_str()), (1, "safety", BROUGHT));
        assert!(list(&native).copies.is_empty(), "each engine has its own copies");
        restore(&classic, &kept[0].id).unwrap();
        assert_eq!(read(&classic, SLOT, "v3").as_deref(), Some("one"));
    }

    #[test]
    fn names_that_leave_the_folders_are_refused() {
        let p = scratch("refuse");
        assert!(delete_slot(&p, "..").is_err());
        assert!(delete_slot(&p, "Player~333dc56ddffd8ea0").is_err());
        assert!(restore(&p, "..\\..").is_err());
        assert!(delete_copy(&p, "").is_err());
        delete_slot(&p, SLOT).unwrap();
        assert_eq!(text(&p, SLOT), None);
        assert_eq!(text(&p, "Player~333dc56ddffd8ea0").as_deref(), Some("me"));
        std::fs::remove_dir_all(p.library.parent().unwrap().parent().unwrap()).unwrap();
    }

    #[test]
    fn importing_a_folder_keeps_the_players_own_settings() {
        let p = scratch("import-dir");
        let outside = p.library.parent().unwrap().join("friend");
        let slot = outside.join("x").join("y").join("z").join("SARC0003~0011aabb").join("v1");
        std::fs::create_dir_all(&slot).unwrap();
        std::fs::write(slot.join("0"), "friend").unwrap();
        let set = outside.join("x").join("y").join("z").join("SettingsProfileSettings~0b4e25fca06268d0").join("v1");
        std::fs::create_dir_all(&set).unwrap();
        std::fs::write(set.join("0"), "theirs").unwrap();
        let id = import(&p, &outside).unwrap();
        assert_eq!(text(&p, SLOT).as_deref(), Some("one"));
        restore(&p, &id).unwrap();
        assert_eq!(text(&p, "SARC0003~0011aabb").as_deref(), Some("friend"));
        assert_eq!(text(&p, SLOT), None);
        assert_eq!(
            text(&p, "SettingsProfileSettings~0b4e25fca06268d0").as_deref(),
            Some("set")
        );
        std::fs::remove_dir_all(p.library.parent().unwrap().parent().unwrap()).unwrap();
    }

    #[test]
    fn the_saved_games_of_another_port_are_found_and_brought_without_a_change_there() {
        let p = scratch("elsewhere");
        let own = p.library.parent().unwrap().parent().unwrap().to_path_buf();
        let root = own.with_extension("ports");
        let _ = std::fs::remove_dir_all(&root);
        let write = |dir: PathBuf, text: &str| {
            std::fs::create_dir_all(&dir).unwrap();
            std::fs::write(dir.join("0"), text).unwrap();
        };
        let title = |port: &str| root.join(port).join("data").join(TITLE);
        let slot = |saves: PathBuf| saves.join("0009").join("svc").join("SARC0001~abcdef").join("v1");
        write(slot(title("app.skuza.vodka").join("saves")), "theirs");
        // Its backups are beside them, with a name that comes first.
        write(slot(title("app.skuza.vodka").join("save-backups").join("saves-1")), "old");
        write(title("app.skuza.vodka").join("storage").join("settings"), "game's");
        write(slot(root.join("Other").join("game").join("data").join(TITLE).join("saves")), "deeper");
        // One with nothing saved, one that keeps them in another way, and our own folder.
        write(title("Empty").join("saves").join("0009").join("svc").join("Player~ab").join("v1"), "me");
        write(title("Unlike").join("saves").join("SARC0001.sav"), "x");
        write(slot(title("Ours").join("saves")), "ours");
        let found = elsewhere(&[root.clone(), root.clone()], &root.join("OURS"));
        let mut names: Vec<_> = found.iter().map(|f| (f.name.as_str(), f.slots)).collect();
        names.sort();
        assert_eq!(names, [("Other", 1), ("VODKA", 1)]);

        // The folder found, and the one above it that has the backups too: the saves in use come from both.
        let vodka = found.iter().find(|f| f.name == "VODKA").unwrap();
        for from in [PathBuf::from(&vodka.path), title("app.skuza.vodka")] {
            let id = import(&p, &from).unwrap();
            assert_eq!(list(&p).copies.iter().find(|c| c.id == id).unwrap().name, "Imported: VODKA");
            assert_eq!(std::fs::read_to_string(slot(p.library.join(&id).join("saves")).join("0")).unwrap(), "theirs");
            assert_eq!(text(&p, SLOT).as_deref(), Some("one"), "those in use wait for the player's yes");
        }
        assert_eq!(std::fs::read_to_string(p.saves.with_file_name("storage").join("settings").join("0")).unwrap(), "game's", "there were none here");
        assert_eq!(std::fs::read_to_string(slot(title("app.skuza.vodka").join("saves")).join("0")).unwrap(), "theirs");
        for dir in [&own, &root] {
            std::fs::remove_dir_all(dir).unwrap();
        }
    }

    #[test]
    fn importing_a_zip_and_refusing_what_is_not_a_save() {
        use std::io::Write;
        let p = scratch("import-zip");
        let root = p.library.parent().unwrap().to_path_buf();
        std::fs::create_dir_all(&root).unwrap();
        let file = root.join("saves.zip");
        let mut w = zip::ZipWriter::new(std::fs::File::create(&file).unwrap());
        let o = zip::write::SimpleFileOptions::default();
        w.start_file("my saves/SARC0001~abcdef/v1/0", o).unwrap();
        w.write_all(b"zipped").unwrap();
        w.finish().unwrap();
        let id = import(&p, &file).unwrap();
        restore(&p, &id).unwrap();
        assert_eq!(text(&p, "SARC0001~abcdef").as_deref(), Some("zipped"));
        assert!(list(&p).copies.iter().any(|c| c.name == "Imported: saves"));

        let bad = root.join("bad.zip");
        let mut w = zip::ZipWriter::new(std::fs::File::create(&bad).unwrap());
        w.start_file("../SARC0002~ab/0", o).unwrap();
        w.write_all(b"x").unwrap();
        w.finish().unwrap();
        assert_eq!(import(&p, &bad).unwrap_err(), "saves_zip");
        std::fs::write(&bad, "no zip").unwrap();
        assert_eq!(import(&p, &bad).unwrap_err(), "saves_zip");
        let empty = root.join("empty");
        std::fs::create_dir_all(empty.join("Player~ab")).unwrap();
        assert_eq!(import(&p, &empty).unwrap_err(), "saves_none");
        assert_eq!(import(&p, &p.library).unwrap_err(), "saves_inside");
        std::fs::remove_dir_all(root.parent().unwrap()).unwrap();
    }
}
