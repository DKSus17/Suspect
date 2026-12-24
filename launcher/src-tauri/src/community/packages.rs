//! Optional downloads. Only pinned, unmodified releases enter the staging area.
use super::*;
use crate::{home::Home, update};
use std::io;
pub(crate) const VISE:&str="https://github.com/letilav0/VISE/releases/download/v0.9.5/VISE-Runner-Bundle-0.9.5-windows-x64.zip";
pub(crate) const EMOTES: &str =
    "https://github.com/skicarver522/VI-Emotes/releases/download/v2.0.1/VI-Emotes-v2.0.1.zip";
pub(crate) const RADIO:&str="https://github.com/alexguale0508/LARP-SpotifyRadio/releases/download/v2.0.1/SpotifyRadioSetup.exe";
const RHASH: &str = "7be2d41eb5a03fd77779fdb0e3b287ce3f14d21a988234ef5e756f4eb92111fd";
const EHASH: &str = "7812e1754d6a95b3b2e4d2173a0cd0e122dea43dd109e8db102c2d680005c652";
pub(super) const ERR: &str = "mod_write";
pub(super) const CONFLICT: &str = "mod_changed";

/// What the Mods page downloads.
#[derive(Clone, Copy, PartialEq, Eq)]
pub(crate) enum Package {
    Radio,
    Emotes,
    Kerosene,
}
impl Package {
    pub(crate) fn of(which: &str) -> Option<Package> {
        Some(match which {
            "radio" => Package::Radio,
            "emotes" => Package::Emotes,
            "kerosene" => Package::Kerosene,
            _ => return None,
        })
    }
    pub(crate) fn name(self) -> &'static str {
        match self {
            Package::Radio => "Spotify Radio",
            Package::Emotes => "VI Emotes",
            Package::Kerosene => "Kerosene",
        }
    }
    /// Its address, its size and its SHA-256.
    fn source(self) -> (&'static str, u64, &'static str) {
        match self {
            Package::Radio => (RADIO, 43_057_152, RHASH),
            Package::Emotes => (EMOTES, 594_091_764, EHASH),
            Package::Kerosene => (kerosene::URL, kerosene::SIZE, kerosene::SHA),
        }
    }
}
pub(super) fn check(p: &Path, hash: &str) -> Result<(), String> {
    if file(p) && update::sha256_file(p)? == hash {
        Ok(())
    } else {
        Err("download_wrong".into())
    }
}
fn extract(src: &Path, stage: &Path) -> Result<(), String> {
    check(src, EHASH)?;
    let mut zip = zip::ZipArchive::new(fs::File::open(src).map_err(|_| ERR)?).map_err(|_| ERR)?;
    for i in 0..zip.len() {
        let mut f = zip.by_index(i).map_err(|_| ERR)?;
        if f.is_dir() {
            continue;
        }
        let path = f.enclosed_name().filter(|_| !f.is_symlink()).ok_or(ERR)?;
        let rel = if path == Path::new("plugins/vi-emotes-pose.asi") {
            PathBuf::from("plugins/disabled/vi-emotes-pose.asi")
        } else if path == Path::new("scripts/vi_emotes.luau") {
            PathBuf::from("scripts/disabled/vi_emotes.luau")
        } else {
            path
        };
        let dst = stage.join(rel);
        fs::create_dir_all(dst.parent().ok_or(ERR)?).map_err(|_| ERR)?;
        let mut target = fs::File::create_new(dst).map_err(|_| ERR)?;
        io::copy(&mut f, &mut target).map_err(|_| ERR)?;
    }
    Ok(())
}
fn plan(stage: &Path, root: &Path, moves: &mut Vec<(PathBuf, PathBuf)>) -> Result<(), String> {
    for entry in fs::read_dir(stage).map_err(|_| ERR)? {
        let e = entry.map_err(|_| ERR)?;
        let dst = root.join(e.file_name());
        if !exists(&dst) {
            moves.push((e.path(), dst));
        } else if directory(&e.path()) && directory(&dst) {
            plan(&e.path(), &dst, moves)?;
        } else {
            return Err(CONFLICT.into());
        }
    }
    Ok(())
}
pub(super) fn require_shared(root: &Path) -> Result<(), String> {
    if !crate::shared_vise::ready(root) {
        return Err("vise_first".into());
    }
    Ok(())
}
// The upstream download is data only. Reuse its identical compressed Node runtime.
// The resulting file must exactly match our independently built installer.
fn assemble_radio(src: &Path, destination: &Path) -> Result<(), String> {
    use std::io::{Read, Seek, SeekFrom, Write};
    const RUNTIME: u64 = 39_896_374;
    let (before, after) = include_bytes!("radio-suspect.dat").split_at(2_857_218);
    check(src, RHASH)?;
    let mut upstream = fs::File::open(src).map_err(|_| ERR)?;
    upstream.seek(SeekFrom::Start(2_861_295)).map_err(|_| ERR)?;
    let mut output = fs::File::create_new(destination).map_err(|_| ERR)?;
    output.write_all(before).map_err(|_| ERR)?;
    if io::copy(&mut upstream.take(RUNTIME), &mut output).map_err(|_| ERR)? != RUNTIME {
        return Err("download_wrong".into());
    }
    output.write_all(after).map_err(|_| ERR)?;
    drop(output);
    check(destination, SETUP_SHA)
}
fn install(root: &Path, payload: &Path, what: Package, home: &Home, idle: &dyn Fn() -> bool) -> Result<(), String> {
    require_shared(root)?;
    let radio = match what {
        Package::Radio => true,
        Package::Emotes => false,
        Package::Kerosene => return kerosene::install(root, payload, home, idle),
    };
    if inspect(root, if radio { Kind::Radio } else { Kind::Emotes })
        .0
        .state
        != "missing"
    {
        return Err(CONFLICT.into());
    }
    let stage = root.join(format!(".suspect-install-{}", std::process::id()));
    fs::create_dir(&stage).map_err(|_| ERR)?;
    let result = (|| {
        fs::create_dir_all(stage.join("community")).map_err(|_| ERR)?;
        if radio {
            assemble_radio(payload, &stage.join(SETUP))?;
        } else {
            extract(payload, &stage)?;
            fs::write(
                stage.join("community/VI-Emotes-MIT.txt"),
                include_str!("VI-Emotes-MIT.txt"),
            )
            .map_err(|_| ERR)?;
            if !file(&stage.join("plugins/vise-luau.asi"))
                && !file(&root.join("plugins/vise-luau.asi"))
            {
                return Err(CONFLICT.into());
            }
        }
        let mut moves = vec![];
        plan(&stage, root, &mut moves)?;
        commit(&moves, move_one)
    })();
    let _ = fs::remove_dir_all(stage);
    result
}
pub async fn fetch(
    home: &Home,
    root: &Path,
    what: Package,
    say: &(dyn Fn(u64, u64) + Sync),
) -> Result<(), String> {
    require_shared(root)?;
    if what == Package::Kerosene && crate::shared_vise::bridge_there(root) == Some(false) {
        return Err("kero_bridge".into());
    }
    let (url, bytes, hash) = what.source();
    let total = bytes;
    let release = |url: &str, size, sha: &str| update::Release {
        url: url.into(),
        size,
        sha256: sha.into(),
        ..Default::default()
    };
    let payload = update::download(home, &release(url, bytes, hash), &|n, _| say(n, total)).await?;
    land(home, root, what, &payload, engine_idle)
}
/// After the download, during which the game may have been opened. What was downloaded stays for the next try.
pub(super) fn land(home: &Home, root: &Path, what: Package, payload: &Path, idle: impl Fn() -> bool) -> Result<(), String> {
    if !idle() {
        return Err("busy".into());
    }
    let _guard = hold(root)?;
    install(root, payload, what, home, &idle)?;
    let _ = fs::remove_file(payload);
    Ok(())
}
/// The engine's folder for ourselves. One that cannot be written in is not a game that is open.
pub(crate) fn hold(root: &Path) -> Result<fs::File, String> {
    crate::shared_vise::lock(root).map_err(|e| if e.kind() == io::ErrorKind::PermissionDenied { ERR } else { "busy" }.into())
}
pub(crate) fn engine_idle() -> bool {
    crate::engine::running_game().is_empty() && !crate::engine::radio_helpers_busy()
}
#[cfg(test)]
#[test]
#[ignore = "Network integration, only in a dedicated temporary directory"]
fn github_packages() {
    let base = PathBuf::from(std::env::var_os("SUSPECT_TEST_BUNDLE").unwrap());
    assert!(base.starts_with(std::env::temp_dir()) && base.join("disposable.test").is_file());
    fs::write(base.join("victory-suspect.exe"), b"fixture").unwrap();
    crate::shared_vise::install(&base).unwrap();
    let home = Home {
        root: base.join("home"),
    };
    let runtime = tokio::runtime::Builder::new_current_thread()
        .enable_all()
        .build()
        .unwrap();
    runtime
        .block_on(fetch(&home, &base, Package::Emotes, &|_, _| {}))
        .unwrap();
    assert!(overview(&base).shared && overview(&base).emotes.can_toggle);
    assert!(!overview(&base).emotes.enabled);
    assert_eq!(fs::read_dir(home.downloads()).unwrap().count(), 0);
}
#[cfg(test)]
#[test]
#[ignore = "Local archive integration test, never runs third-party software"]
fn real_packages() {
    let base = PathBuf::from(std::env::var_os("SUSPECT_TEST_BUNDLE").unwrap());
    assert!(base.starts_with(std::env::temp_dir()) && base.join("disposable.test").is_file());
    let source = PathBuf::from(std::env::var_os("SUSPECT_TEST_PACKAGES").unwrap());
    fs::write(base.join("victory-suspect.exe"), b"fixture").unwrap();
    crate::shared_vise::install(&base).unwrap();
    let e = source.join("VI-Emotes-v2.0.1.zip");
    let r = source.join("SpotifyRadioSetup-upstream-2.0.1.exe");
    let home = Home { root: base.join("home") };
    assert!(install(&base, &e, Package::Radio, &home, &|| true).is_err());
    install(&base, &e, Package::Emotes, &home, &|| true).unwrap();
    assert!(overview(&base).shared && overview(&base).emotes.can_toggle);
    assert!(install(&base, &e, Package::Emotes, &home, &|| true).is_err());
    install(&base, &r, Package::Radio, &home, &|| true).unwrap();
    assert!(setup_path(&base).is_ok());
    set(&base, "emotes", "VISE", true).unwrap();
    assert!(overview(&base).emotes.enabled);
    assert!(sleep_vise(&base).is_err());
    set(&base, "emotes", "VISE", false).unwrap();
    fs::create_dir_all(base.join("mods/stream/vehicles/demo")).unwrap();
    assert_eq!(sleep_vise(&base), Err("vise_cars".into()));
    assert!(overview(&base).shared);
}

#[cfg(test)]
#[test]
#[ignore = "Full network test. Checks setup without starting it or accessing the game."]
fn github_radio() {
    let base = PathBuf::from(std::env::var_os("SUSPECT_TEST_BUNDLE").unwrap());
    assert!(base.starts_with(std::env::temp_dir()) && base.join("disposable.test").is_file());
    fs::write(base.join("victory-suspect.exe"), b"fixture").unwrap();
    crate::shared_vise::install(&base).unwrap();
    let home = Home {
        root: base.join("home"),
    };
    let runtime = tokio::runtime::Builder::new_current_thread()
        .enable_all()
        .build()
        .unwrap();
    runtime
        .block_on(fetch(&home, &base, Package::Radio, &|_, _| {}))
        .unwrap();
    assert!(overview(&base).shared && overview(&base).setup && !overview(&base).radio.enabled);
    assert!(setup_path(&base).is_ok());
    assert_eq!(fs::read_dir(home.downloads()).unwrap().count(), 0);
    let mut moves = vec![];
    stage_vise(&base, &mut moves).unwrap();
    commit(&moves, move_one).unwrap();
    assert!(overview(&base).vise_on);
    sleep_vise(&base).unwrap();
    assert!(parked(&base));
    fs::write(base.join(SETUP), b"invalid").unwrap();
    assert!(setup_path(&base).is_err());
}
#[cfg(test)]
#[test]
fn rejects_mismatched_download() {
    let p = std::env::temp_dir().join(format!("suspect-bad-radio-{}", std::process::id()));
    fs::create_dir(&p).unwrap();
    fs::write(p.join("bad"), b"untrusted").unwrap();
    assert!(assemble_radio(&p.join("bad"), &p.join("setup")).is_err());
    assert!(!p.join("setup").exists());
    fs::remove_dir_all(p).unwrap();
}
