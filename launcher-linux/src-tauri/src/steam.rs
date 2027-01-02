// SPDX-License-Identifier: GPL-3.0-or-later
//! Adds this launcher to Steam as a non-Steam game started with `--play`, after PengVIn's
//! `install/steam.rs` (itself after larp-xmem's `steam_shortcut.py`). Steam keeps its shortcuts in
//! memory and writes them back when it exits, so `shortcuts.vdf` is changed only while it is closed.

use serde::Serialize;
use std::path::{Path, PathBuf};
use vdf::Value;

/// What Steam gives the launcher: the same start as the window's Play.
const PLAY: &str = "--play";
/// The name of a new library entry. An entry the player renamed keeps its name.
pub const NAME: &str = "Suspect";
/// The one it had before 3.0.0.
const NAME_BEFORE: &str = "VIctory Suspect";

/// The library entry's pictures (PNG). A picture already there, maybe the player's own, stays.
pub struct Art {
    pub icon: Vec<u8>,
    /// The wide capsule and the banner of the game's page.
    pub wide: Vec<u8>,
    pub logo: Vec<u8>,
}

#[derive(Serialize, Debug, PartialEq)]
pub struct Added {
    /// "added" when an account got a new entry, else "updated".
    pub state: &'static str,
    pub accounts: usize,
}

/// The `config` folders of this user's Steam accounts. Flatpak's and Snap's Steam are left out:
/// their sandbox cannot start a program from the home folder.
pub fn accounts(home: &Path) -> Vec<PathBuf> {
    let mut out = Vec::new();
    for root in [".local/share/Steam", ".steam/root", ".steam/steam"] {
        let Ok(dir) = std::fs::read_dir(home.join(root).join("userdata")) else { continue };
        for e in dir.flatten() {
            let id = e.file_name();
            let id = id.to_string_lossy();
            if id == "0" || id.is_empty() || !id.bytes().all(|b| b.is_ascii_digit()) {
                continue;
            }
            if let Ok(config) = e.path().join("config").canonicalize() {
                if config.is_dir() {
                    out.push(config);
                }
            }
        }
    }
    out.sort();
    out.dedup();
    out
}

/// Whether Steam runs for this user.
pub fn steam_running() -> bool {
    use std::os::unix::fs::MetadataExt;
    let Ok(me) = std::fs::metadata("/proc/self") else { return false };
    std::fs::read_dir("/proc").into_iter().flatten().flatten().any(|p| p.metadata().is_ok_and(|m| m.uid() == me.uid()) && std::fs::read(p.path().join("comm")).is_ok_and(|c| c == b"steam\n"))
}

/// A path as Steam's launch line reads it: in double quotes, with `\`, `"`, `$` and `` ` `` escaped.
fn quoted(text: &str) -> Result<String, String> {
    if text.contains(['\0', '\n', '\r']) {
        return Err("steam_path".into());
    }
    Ok(format!("\"{}\"", text.replace('\\', "\\\\").replace('"', "\\\"").replace('$', "\\$").replace('`', "\\`")))
}

/// Steam's id of a shortcut, from what it starts and its name.
fn app_id(exe: &str, name: &str) -> u32 {
    crc32fast::hash(format!("{exe}{name}").as_bytes()) | 0x8000_0000
}

fn read_optional(path: &Path) -> Result<Option<Vec<u8>>, String> {
    match std::fs::read(path) {
        Ok(b) => Ok(Some(b)),
        Err(e) if e.kind() == std::io::ErrorKind::NotFound => Ok(None),
        Err(e) => Err(format!("{}: {e}", path.display())),
    }
}

/// The command in the same folder under its name of before 3.0.0, which `install.sh` replaced with this one.
fn exe_before(exe: &str) -> Option<String> {
    exe.strip_suffix("/suspect-launcher\"").map(|folder| format!("{folder}/victory-suspect-launcher\""))
}

/// The entry that starts this launcher with `--play`: ours by name, or one the player made.
fn ours(entry: &vdf::Map, exe: &str) -> bool {
    let is = |k: &str, v: &str| vdf::get(entry, k) == Some(&vdf::string(v));
    let play = matches!(vdf::get(entry, "LaunchOptions"), Some(Value::String(o)) if o.trim_ascii() == PLAY.as_bytes());
    is("Exe", exe) && (is("AppName", NAME) || is("AppName", NAME_BEFORE) || play)
}

/// `shortcuts.vdf` with the entry added or brought up to date, its app id, and whether it is new.
fn update(bytes: &[u8], config: &Path, exe: &str, start: &str) -> Result<(Vec<u8>, u32, bool), String> {
    let unreadable = || "steam_unreadable".to_string();
    let mut root = vdf::parse(bytes).map_err(|_| unreadable())?;
    let Some(Value::Map(entries)) = vdf::get_mut(&mut root, "shortcuts") else { return Err(unreadable()) };
    if !entries.iter().all(|(k, v)| !k.is_empty() && k.iter().all(u8::is_ascii_digit) && matches!(v, Value::Map(_))) {
        return Err(unreadable());
    }
    let at = |exe: &str| entries.iter().position(|(_, v)| matches!(v, Value::Map(e) if ours(e, exe)));
    let found = at(exe).or_else(|| at(&exe_before(exe)?));
    let mut entry = match found.map(|i| &entries[i].1) {
        Some(Value::Map(e)) => e.clone(),
        _ => vdf::Map::new(),
    };
    let appid = match vdf::get(&entry, "appid") {
        Some(Value::Scalar(2, v)) => u32::from_le_bytes(v.as_slice().try_into().map_err(|_| unreadable())?),
        None => app_id(exe, NAME),
        _ => return Err(unreadable()),
    };
    let taken = entries.iter().enumerate().any(|(i, (_, v))| Some(i) != found && matches!(v, Value::Map(o) if vdf::get(o, "appid") == Some(&vdf::int(appid))));
    if taken {
        return Err("steam_appid_taken".into());
    }
    if found.is_none() {
        vdf::set(&mut entry, "appid", vdf::int(appid));
        vdf::set(&mut entry, "AppName", vdf::string(NAME));
        for key in ["IsHidden", "OpenVR", "Devkit", "DevkitOverrideAppID", "LastPlayTime"] {
            vdf::set(&mut entry, key, vdf::int(0));
        }
        for key in ["AllowDesktopConfig", "AllowOverlay"] {
            vdf::set(&mut entry, key, vdf::int(1));
        }
        for key in ["ShortcutPath", "DevkitGameID", "FlatpakAppID"] {
            vdf::set(&mut entry, key, vdf::string(""));
        }
        vdf::set(&mut entry, "tags", Value::Map(Vec::new()));
    }
    if vdf::get(&entry, "AppName") == Some(&vdf::string(NAME_BEFORE)) {
        vdf::set(&mut entry, "AppName", vdf::string(NAME));
    }
    vdf::set(&mut entry, "Exe", vdf::string(exe));
    vdf::set(&mut entry, "StartDir", vdf::string(start));
    vdf::set(&mut entry, "LaunchOptions", vdf::string(PLAY));
    if !matches!(vdf::get(&entry, "icon"), Some(Value::String(i)) if !i.is_empty()) {
        let icon = config.join("grid").join(format!("{appid}_icon.png"));
        vdf::set(&mut entry, "icon", vdf::string(icon.to_str().ok_or("steam_path")?));
    }
    match found {
        Some(i) => entries[i].1 = Value::Map(entry),
        None => {
            let free = (0..).map(|i: usize| i.to_string().into_bytes()).find(|k| !entries.iter().any(|(e, _)| e == k)).unwrap_or_default();
            entries.push((free, Value::Map(entry)));
        }
    }
    Ok((vdf::encode(&root), appid, found.is_none()))
}

/// Adds the launcher at `exe` to every account's library, or brings its entry up to date. Every
/// account is read before any is written, and a file Steam changed meanwhile is left as it is.
pub fn add(configs: &[PathBuf], exe: &Path, art: &Art, running: &dyn Fn() -> bool) -> Result<Added, String> {
    if running() {
        return Err("steam_running".into());
    }
    if configs.is_empty() {
        return Err("no_steam_account".into());
    }
    let text = exe.to_str().filter(|_| exe.is_absolute()).ok_or("no_launcher")?;
    let folder = exe.parent().and_then(Path::to_str).ok_or("no_launcher")?;
    let (exe, start) = (quoted(text)?, quoted(folder)?);
    let mut pending = Vec::new();
    for config in configs {
        let path = config.join("shortcuts.vdf");
        let original = read_optional(&path)?;
        let (bytes, appid, new) = update(original.as_deref().unwrap_or_default(), config, &exe, &start)?;
        pending.push((config, path, original, bytes, appid, new));
    }
    for (config, path, original, bytes, appid, _) in &pending {
        if running() {
            return Err("steam_running".into());
        }
        if read_optional(path)? != *original {
            return Err("steam_changed".into());
        }
        let grid = config.join("grid");
        for (end, png) in [("_icon", &art.icon), ("", &art.wide), ("_hero", &art.wide), ("_logo", &art.logo)] {
            let file = grid.join(format!("{appid}{end}.png"));
            if !file.exists() {
                crate::home::write_atomic(&file, png)?;
            }
        }
        if let Some(original) = original {
            crate::home::write_atomic(&config.join("shortcuts.vdf.bak"), original)?;
        }
        crate::home::write_atomic(path, bytes)?;
    }
    let new = pending.iter().any(|p| p.5);
    Ok(Added { state: if new { "added" } else { "updated" }, accounts: pending.len() })
}

/// The binary KeyValues of `shortcuts.vdf`. Keys and strings stay bytes, so other entries and
/// fields this code does not know are written back exactly as they were read.
mod vdf {
    pub type Map = Vec<(Vec<u8>, Value)>;

    #[derive(Debug, Clone, PartialEq, Eq)]
    pub enum Value {
        Map(Map),
        String(Vec<u8>),
        Scalar(u8, Vec<u8>),
    }

    pub fn get<'a>(map: &'a Map, key: &str) -> Option<&'a Value> {
        map.iter().find(|(k, _)| k.eq_ignore_ascii_case(key.as_bytes())).map(|(_, v)| v)
    }

    pub fn get_mut<'a>(map: &'a mut Map, key: &str) -> Option<&'a mut Value> {
        map.iter_mut().find(|(k, _)| k.eq_ignore_ascii_case(key.as_bytes())).map(|(_, v)| v)
    }

    pub fn set(map: &mut Map, key: &str, value: Value) {
        match get_mut(map, key) {
            Some(old) => *old = value,
            None => map.push((key.as_bytes().to_vec(), value)),
        }
    }

    pub fn string(value: &str) -> Value {
        Value::String(value.as_bytes().to_vec())
    }

    pub fn int(value: u32) -> Value {
        Value::Scalar(2, value.to_le_bytes().to_vec())
    }

    pub fn parse(mut bytes: &[u8]) -> Result<Map, ()> {
        if bytes.is_empty() {
            return Ok(vec![(b"shortcuts".to_vec(), Value::Map(Vec::new()))]);
        }
        let map = read_map(&mut bytes, 0)?;
        if bytes.is_empty() {
            Ok(map)
        } else {
            Err(())
        }
    }

    fn take<'a>(bytes: &mut &'a [u8], count: usize) -> Result<&'a [u8], ()> {
        if bytes.len() < count {
            return Err(());
        }
        let (head, rest) = bytes.split_at(count);
        *bytes = rest;
        Ok(head)
    }

    fn text(bytes: &mut &[u8]) -> Result<Vec<u8>, ()> {
        let end = bytes.iter().position(|b| *b == 0).ok_or(())?;
        let value = take(bytes, end)?.to_vec();
        take(bytes, 1)?;
        Ok(value)
    }

    fn read_map(bytes: &mut &[u8], depth: usize) -> Result<Map, ()> {
        if depth >= 32 {
            return Err(());
        }
        let mut map = Map::new();
        loop {
            let kind = take(bytes, 1)?[0];
            if kind == 8 {
                return Ok(map);
            }
            let key = text(bytes)?;
            let value = match kind {
                0 => Value::Map(read_map(bytes, depth + 1)?),
                1 => Value::String(text(bytes)?),
                2 | 3 | 4 | 6 => Value::Scalar(kind, take(bytes, 4)?.to_vec()),
                7 | 10 => Value::Scalar(kind, take(bytes, 8)?.to_vec()),
                _ => return Err(()),
            };
            if map.iter().any(|(k, _)| k.eq_ignore_ascii_case(&key)) {
                return Err(());
            }
            map.push((key, value));
        }
    }

    pub fn encode(map: &Map) -> Vec<u8> {
        let mut bytes = Vec::new();
        write_map(map, &mut bytes);
        bytes
    }

    fn write_map(map: &Map, bytes: &mut Vec<u8>) {
        for (key, value) in map {
            bytes.push(match value {
                Value::Map(_) => 0,
                Value::String(_) => 1,
                Value::Scalar(kind, _) => *kind,
            });
            bytes.extend(key);
            bytes.push(0);
            match value {
                Value::Map(map) => write_map(map, bytes),
                Value::String(value) => {
                    bytes.extend(value);
                    bytes.push(0);
                }
                Value::Scalar(_, value) => bytes.extend(value),
            }
        }
        bytes.push(8);
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::home::scratch::Scratch;

    /// Steam's binary KeyValues: another program's entry, with a string that is not UTF-8.
    const EXISTING: &[u8] = b"\0shortcuts\0\x000\0\x02appid\0\x01\x02\x03\x84\x01AppName\0Other app\0\x01Exe\0\"/other app\"\0\x01opaque\0\xff\xfe\0\0tags\0\x010\0Favorites\0\x08\x08\x08\x08";
    const EXE: &str = "\"/home/a/.local/bin/suspect-launcher\"";
    const START: &str = "\"/home/a/.local/bin\"";

    fn art() -> Art {
        Art { icon: b"icon".to_vec(), wide: b"wide".to_vec(), logo: b"logo".to_vec() }
    }

    fn entries(bytes: &[u8]) -> vdf::Map {
        let mut root = vdf::parse(bytes).unwrap();
        match vdf::get_mut(&mut root, "shortcuts") {
            Some(Value::Map(e)) => e.clone(),
            _ => panic!("no shortcuts map"),
        }
    }

    fn entry(bytes: &[u8], name: &str) -> vdf::Map {
        entries(bytes).into_iter().find_map(|(_, v)| matches!(&v, Value::Map(e) if vdf::get(e, "AppName") == Some(&vdf::string(name))).then_some(v)).map(|v| if let Value::Map(e) = v { e } else { unreachable!() }).unwrap()
    }

    fn id_of(entry: &vdf::Map) -> u32 {
        match vdf::get(entry, "appid") {
            Some(Value::Scalar(2, v)) => u32::from_le_bytes(v.as_slice().try_into().unwrap()),
            v => panic!("appid {v:?}"),
        }
    }

    #[test]
    fn should_give_a_shortcut_steams_id_of_what_it_starts_and_its_name() {
        // The value PengVIn's tests hold for its own shortcut.
        assert_eq!(app_id("\"/opt/PengVIn/pengvin\"", "PengVIn Launcher"), 0xc2b8500b);
    }

    #[test]
    fn should_read_and_write_steams_file_byte_for_byte() {
        assert_eq!(vdf::encode(&vdf::parse(EXISTING).unwrap()), EXISTING);
        for end in 1..EXISTING.len() {
            assert!(vdf::parse(&EXISTING[..end]).is_err(), "cut at {end}");
        }
    }

    #[test]
    fn should_add_the_entry_and_keep_the_other_programs_entry() {
        let (bytes, appid, new) = update(EXISTING, Path::new("/steam/config"), EXE, START).unwrap();
        assert!(new);
        assert_eq!(appid, app_id(EXE, NAME));
        assert_eq!(entry(&bytes, "Other app"), entry(EXISTING, "Other app"));
        let ours = entry(&bytes, NAME);
        assert_eq!(id_of(&ours), appid);
        assert_eq!(vdf::get(&ours, "Exe"), Some(&vdf::string(EXE)));
        assert_eq!(vdf::get(&ours, "StartDir"), Some(&vdf::string(START)));
        assert_eq!(vdf::get(&ours, "LaunchOptions"), Some(&vdf::string("--play")));
        assert_eq!(vdf::get(&ours, "icon"), Some(&vdf::string(&format!("/steam/config/grid/{appid}_icon.png"))));
        assert_eq!(entries(&bytes).iter().map(|(k, _)| k.clone()).collect::<Vec<_>>(), [b"0".to_vec(), b"1".to_vec()]);
    }

    #[test]
    fn should_keep_what_steam_and_the_player_changed_when_added_again() {
        let (bytes, _, _) = update(EXISTING, Path::new("/steam/config"), EXE, START).unwrap();
        let mut root = vdf::parse(&bytes).unwrap();
        let Some(Value::Map(all)) = vdf::get_mut(&mut root, "shortcuts") else { unreachable!() };
        let Value::Map(ours) = &mut all[1].1 else { unreachable!() };
        vdf::set(ours, "appid", vdf::int(0x8765_4321));
        vdf::set(ours, "LastPlayTime", vdf::int(42));
        vdf::set(ours, "icon", vdf::string("/home/a/own.png"));
        vdf::set(ours, "tags", Value::Map(vec![(b"0".to_vec(), vdf::string("Favorites"))]));
        let changed = vdf::encode(&root);
        let (again, appid, new) = update(&changed, Path::new("/steam/config"), EXE, START).unwrap();
        assert!(!new);
        assert_eq!(appid, 0x8765_4321);
        assert_eq!(again, changed, "nothing of ours differs");
        assert_eq!(update(&again, Path::new("/steam/config"), EXE, START).unwrap().0, again);
    }

    #[test]
    fn should_take_over_the_entry_the_player_made_with_play() {
        let (bytes, _, _) = update(b"", Path::new("/c"), EXE, START).unwrap();
        let mut root = vdf::parse(&bytes).unwrap();
        let Some(Value::Map(all)) = vdf::get_mut(&mut root, "shortcuts") else { unreachable!() };
        let Value::Map(made) = &mut all[0].1 else { unreachable!() };
        vdf::set(made, "AppName", vdf::string("victory-suspect-launcher"));
        vdf::set(made, "LaunchOptions", vdf::string(" --play "));
        vdf::set(made, "appid", vdf::int(0x9000_0001));
        let made = vdf::encode(&root);
        let (bytes, appid, new) = update(&made, Path::new("/c"), EXE, START).unwrap();
        assert!(!new && appid == 0x9000_0001);
        assert_eq!(entries(&bytes).len(), 1);
        assert_eq!(id_of(&entry(&bytes, "victory-suspect-launcher")), appid, "the player's name stays");
        let (other, _, new) = update(&made, Path::new("/c"), "\"/elsewhere/suspect-launcher\"", START).unwrap();
        assert!(new && entries(&other).len() == 2, "another program is another entry");
    }

    #[test]
    fn should_take_over_the_entry_made_before_the_command_had_its_new_name() {
        let before = exe_before(EXE).unwrap();
        assert_eq!((before.as_str(), exe_before("\"/home/a/my-suspect-launcher\"")), ("\"/home/a/.local/bin/victory-suspect-launcher\"", None));
        let (bytes, first, _) = update(EXISTING, Path::new("/c"), &before, START).unwrap();
        let named = |name: &str| {
            let mut root = vdf::parse(&bytes).unwrap();
            let Some(Value::Map(all)) = vdf::get_mut(&mut root, "shortcuts") else { unreachable!() };
            let Value::Map(ours) = &mut all[1].1 else { unreachable!() };
            vdf::set(ours, "AppName", vdf::string(name));
            vdf::encode(&root)
        };
        for (had, has) in [(NAME_BEFORE, NAME), ("My game", "My game")] {
            let (now, appid, new) = update(&named(had), Path::new("/c"), EXE, START).unwrap();
            assert!(!new && appid == first && entries(&now).len() == 2, "Steam's id stays, and with it the pictures and the hours");
            assert_eq!(vdf::get(&entry(&now, has), "Exe"), Some(&vdf::string(EXE)));
            assert_eq!(entry(&now, "Other app"), entry(EXISTING, "Other app"));
        }
    }

    #[test]
    fn should_refuse_an_id_another_entry_has() {
        let (bytes, _, _) = update(b"", Path::new("/c"), EXE, START).unwrap();
        let mut root = vdf::parse(&bytes).unwrap();
        let Some(Value::Map(all)) = vdf::get_mut(&mut root, "shortcuts") else { unreachable!() };
        let Value::Map(made) = &mut all[0].1 else { unreachable!() };
        vdf::set(made, "AppName", vdf::string("Mine"));
        vdf::set(made, "Exe", vdf::string("\"/home/a/mine\""));
        assert_eq!(update(&vdf::encode(&root), Path::new("/c"), EXE, START), Err("steam_appid_taken".to_string()));
    }

    fn accounts_in(s: &Scratch, ids: &[&str]) -> Vec<PathBuf> {
        ids.iter()
            .map(|id| {
                let c = s.0.root.join(id).join("config");
                std::fs::create_dir_all(&c).unwrap();
                c
            })
            .collect()
    }

    #[test]
    fn should_change_no_account_when_one_cannot_be_read() {
        let s = Scratch::new("steam-bad");
        let [a, b] = <[PathBuf; 2]>::try_from(accounts_in(&s, &["1", "2"])).unwrap();
        std::fs::write(a.join("shortcuts.vdf"), EXISTING).unwrap();
        let exe = s.0.root.join("bin/suspect-launcher");
        for bad in [b"\0shortcuts\0\x08".as_slice(), b"\0wrong\0\x08\x08", b"\0shortcuts\0\x05bad\0\x08\x08", b"\0shortcuts\0\x01oops\0value\0\x08\x08"] {
            std::fs::write(b.join("shortcuts.vdf"), bad).unwrap();
            assert_eq!(add(&[a.clone(), b.clone()], &exe, &art(), &|| false), Err("steam_unreadable".to_string()));
            assert_eq!(std::fs::read(a.join("shortcuts.vdf")).unwrap(), EXISTING);
            assert_eq!(std::fs::read(b.join("shortcuts.vdf")).unwrap(), bad);
            assert!(!a.join("grid").exists());
        }
    }

    #[test]
    fn should_add_to_every_account_with_pictures_and_a_backup() {
        let s = Scratch::new("steam-add");
        let [a, b] = <[PathBuf; 2]>::try_from(accounts_in(&s, &["1", "2"])).unwrap();
        std::fs::write(a.join("shortcuts.vdf"), EXISTING).unwrap();
        let exe = s.0.root.join("my $bin/suspect-launcher");
        let quoted_exe = format!("\"{}\"", exe.display()).replace('$', "\\$");
        let appid = app_id(&quoted_exe, NAME);
        std::fs::create_dir_all(a.join("grid")).unwrap();
        std::fs::write(a.join(format!("grid/{appid}_hero.png")), "the player's").unwrap();
        assert_eq!(add(&[a.clone(), b.clone()], &exe, &art(), &|| false), Ok(Added { state: "added", accounts: 2 }));
        assert_eq!(std::fs::read(a.join("shortcuts.vdf.bak")).unwrap(), EXISTING);
        assert!(!b.join("shortcuts.vdf.bak").exists(), "nothing to keep");
        for c in [&a, &b] {
            let ours = entry(&std::fs::read(c.join("shortcuts.vdf")).unwrap(), NAME);
            assert_eq!(id_of(&ours), appid);
            assert_eq!(vdf::get(&ours, "Exe"), Some(&vdf::string(&quoted_exe)));
            let Some(Value::String(icon)) = vdf::get(&ours, "icon") else { panic!("no icon") };
            assert_eq!(std::fs::read(std::str::from_utf8(icon).unwrap()).unwrap(), b"icon");
            assert_eq!(std::fs::read(c.join(format!("grid/{appid}.png"))).unwrap(), b"wide");
            assert_eq!(std::fs::read(c.join(format!("grid/{appid}_logo.png"))).unwrap(), b"logo");
        }
        assert_eq!(std::fs::read(a.join(format!("grid/{appid}_hero.png"))).unwrap(), b"the player's");
        assert_eq!(std::fs::read(b.join(format!("grid/{appid}_hero.png"))).unwrap(), b"wide");
        let first = std::fs::read(a.join("shortcuts.vdf")).unwrap();
        assert_eq!(add(&[a.clone(), b.clone()], &exe, &art(), &|| false), Ok(Added { state: "updated", accounts: 2 }));
        assert_eq!(std::fs::read(a.join("shortcuts.vdf")).unwrap(), first);
        assert_eq!(std::fs::read(a.join("shortcuts.vdf.bak")).unwrap(), first);
        assert_eq!(std::fs::read_dir(&a).unwrap().count(), 3, "no temporary file left: {:?}", std::fs::read_dir(&a).unwrap().collect::<Vec<_>>());
    }

    #[test]
    fn should_change_nothing_while_steam_runs_or_without_an_account() {
        let s = Scratch::new("steam-refused");
        let a = accounts_in(&s, &["1"]);
        std::fs::write(a[0].join("shortcuts.vdf"), EXISTING).unwrap();
        let exe = s.0.root.join("bin/suspect-launcher");
        assert_eq!(add(&a, &exe, &art(), &|| true), Err("steam_running".to_string()));
        assert_eq!(add(&[], &exe, &art(), &|| false), Err("no_steam_account".to_string()));
        assert_eq!(add(&a, Path::new("bin/suspect-launcher"), &art(), &|| false), Err("no_launcher".to_string()));
        assert_eq!(add(&a, &s.0.root.join("line\nbreak/suspect-launcher"), &art(), &|| false), Err("steam_path".to_string()));
        assert_eq!(std::fs::read(a[0].join("shortcuts.vdf")).unwrap(), EXISTING);
        assert_eq!(std::fs::read_dir(&a[0]).unwrap().count(), 1);
    }

    #[test]
    fn should_leave_a_file_steam_wrote_meanwhile() {
        let s = Scratch::new("steam-changed");
        let a = accounts_in(&s, &["1"]);
        let file = a[0].join("shortcuts.vdf");
        std::fs::write(&file, EXISTING).unwrap();
        let calls = std::cell::Cell::new(0);
        let steam_writes = || {
            calls.set(calls.get() + 1);
            if calls.get() == 2 {
                std::fs::write(&file, b"\0shortcuts\0\x08\x08").unwrap();
            }
            false
        };
        let exe = s.0.root.join("bin/suspect-launcher");
        assert_eq!(add(&a, &exe, &art(), &steam_writes), Err("steam_changed".to_string()));
        assert_eq!(std::fs::read(&file).unwrap(), b"\0shortcuts\0\x08\x08");
    }

    #[test]
    fn should_find_each_account_once_and_not_the_sandboxed_steams() {
        let s = Scratch::new("steam-accounts");
        let home = &s.0.root;
        let native = home.join(".local/share/Steam");
        for root in [".local/share/Steam", ".var/app/com.valvesoftware.Steam/.local/share/Steam", "snap/steam/common/.local/share/Steam"] {
            for id in ["0", "42", "name"] {
                std::fs::create_dir_all(home.join(root).join("userdata").join(id).join("config")).unwrap();
            }
        }
        std::fs::create_dir_all(native.join("userdata/7")).unwrap();
        std::fs::create_dir_all(home.join(".steam")).unwrap();
        std::os::unix::fs::symlink(&native, home.join(".steam/root")).unwrap();
        std::os::unix::fs::symlink(&native, home.join(".steam/steam")).unwrap();
        assert_eq!(accounts(home), [native.join("userdata/42/config").canonicalize().unwrap()]);
    }
}
