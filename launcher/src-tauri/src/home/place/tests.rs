// SPDX-License-Identifier: GPL-3.0-or-later
//! Each case of the folder's two names, in a `%LOCALAPPDATA%` of the test's own: the player's real one is never
//! looked at from here.

use super::*;
use crate::home::scratch::Scratch;
use std::os::windows::fs::OpenOptionsExt;

fn nobody() -> Vec<String> {
    Vec::new()
}

/// A `%LOCALAPPDATA%` and a launcher outside it.
fn pc(name: &str) -> (Scratch, PathBuf, PathBuf) {
    let s = Scratch::new(&format!("place-{name}"));
    let (local, exe) = (s.0.root.join("Local"), s.0.root.join("Games").join(LAUNCHER_NAMES[1]));
    for dir in [&local, exe.parent().unwrap()] {
        std::fs::create_dir_all(dir).unwrap();
    }
    std::fs::write(&exe, "launcher").unwrap();
    (s, local, exe)
}

/// A start of the window with nothing else open.
fn asked<'a>(local: &'a Path, exe: &'a Path) -> Asked<'a> {
    Asked { local: Some(local), env: None, env_before: None, migrate: true, exe, others: &nobody }
}

fn put(file: &Path, text: &str) {
    std::fs::create_dir_all(file.parent().unwrap()).unwrap();
    std::fs::write(file, text).unwrap();
}

/// A folder as a launcher before 3.0.0 leaves it: settings, an engine, a saved game and a big file.
fn lived_in(root: &Path) {
    put(&root.join("launcher").join("config.json"), r#"{"lang": "es"}"#);
    put(&root.join("versions").join("v2.4.0").join(ENGINE_NAMES[1]), "engine");
    put(&root.join("data").join("7952987A").join("saves").join("slot").join("0"), "a saved game");
    put(&root.join("suspect-cache-2").join("pipelines.bin"), &"p".repeat(200_000));
}

/// One no launcher ever played in: what an update check alone leaves.
fn empty(root: &Path) {
    put(&root.join("launcher").join("update-seen.json"), "{}");
}

/// Every file below `dir`, by its path from there, with its size.
fn tree(dir: &Path) -> Vec<(String, u64)> {
    fn add(dir: &Path, root: &Path, out: &mut Vec<(String, u64)>) {
        for e in std::fs::read_dir(dir).unwrap().flatten() {
            if e.file_type().unwrap().is_dir() {
                add(&e.path(), root, out);
            } else {
                out.push((e.path().strip_prefix(root).unwrap().display().to_string(), e.metadata().unwrap().len()));
            }
        }
    }
    let mut out = Vec::new();
    add(dir, dir, &mut out);
    out.sort();
    out
}

fn junction(link: &Path, to: &Path) {
    let made = std::process::Command::new("cmd").args(["/c", "mklink", "/J"]).arg(link).arg(to).output().unwrap();
    assert!(made.status.success(), "{}", String::from_utf8_lossy(&made.stderr));
}

fn names(local: &Path) -> Vec<String> {
    let mut all: Vec<String> = std::fs::read_dir(local).unwrap().flatten().map(|e| e.file_name().to_string_lossy().into_owned()).collect();
    all.sort();
    all
}

#[test]
fn row_1_without_a_folder_the_new_name_is_used_and_resolving_makes_nothing() {
    let (_s, local, exe) = pc("none");
    for migrate in [true, false] {
        let f = resolve(&Asked { migrate, ..asked(&local, &exe) }).unwrap();
        assert_eq!((f.root.as_path(), f.why.as_str(), f.moved, &f.other), (local.join(FOLDER).as_path(), "", false, &None));
        assert!(names(&local).is_empty());
        assert_eq!(note_of(&f), Note::default());
    }
    // A start that only looks makes no folder; one of the player's own makes the folder its own.
    assert!(hold(&local.join(FOLDER), false).is_none() && names(&local).is_empty());
    assert!(hold(&local.join(FOLDER), true).is_some() && local.join(FOLDER).join("launcher").join(LOCK).is_file());
}

#[test]
fn row_2_the_earlier_folder_gets_its_new_name_in_one_rename() {
    let (_s, local, exe) = pc("moved");
    let (old, new) = (local.join(FOLDER_BEFORE), local.join(FOLDER));
    lived_in(&old);
    let before = tree(&old);
    let f = resolve(&asked(&local, &exe)).unwrap();
    assert_eq!((f.root.as_path(), f.why.as_str(), f.moved, &f.other), (new.as_path(), "", true, &None));
    assert_eq!(names(&local), [FOLDER], "nothing is left under the earlier name");
    let note = new.join("launcher").join(MOVED);
    assert!(std::fs::read_to_string(&note).unwrap().starts_with(&format!("{}\n", old.display())));
    std::fs::remove_file(&note).unwrap();
    assert_eq!(tree(&new), before, "every file, and no other");
    assert_eq!(note_of(&f).notice, "moved");
    // The next start finds it (row 14), and says nothing.
    let again = resolve(&asked(&local, &exe)).unwrap();
    assert_eq!((again.root.as_path(), again.why.as_str(), again.moved, note_of(&again).notice), (new.as_path(), "", false, ""));
}

#[test]
fn rows_3_and_4_nothing_is_renamed_beside_another_launcher_or_a_game() {
    let (_s, local, exe) = pc("others");
    let (old, new) = (local.join(FOLDER_BEFORE), local.join(FOLDER));
    lived_in(&old);
    let before = tree(&old);
    let with = |name: &'static str| {
        let others = move || vec!["explorer.exe".to_string(), name.to_string()];
        let f = resolve(&Asked { others: &others, ..asked(&local, &exe) }).unwrap();
        assert!(f.root == old && !f.moved && !new.exists(), "{name}");
        f.why
    };
    // The launcher before 3.0.0 that just replaced itself has this program's own name; any other copy has both words.
    for launcher in ["victory-suspect-launcher.exe", "suspect-launcher.exe", "victory-suspect-launcher (1).exe"] {
        assert_eq!(with(launcher), "other_launcher");
    }
    for game in ["suspect-classic.exe", "suspect-classic-znver5.exe", "victory-suspect.exe", "victory-suspect-znver5.exe", "suspect-native.exe", "victory-suspect-native.exe", "darner.exe", "darner-native.exe"] {
        assert_eq!(with(game), "game_running");
    }
    assert_eq!(tree(&old), before);
    // What is neither does not stop it.
    let others = || vec!["explorer.exe".to_string(), "launcher.exe".to_string(), "suspect.exe".to_string()];
    assert!(resolve(&Asked { others: &others, ..asked(&local, &exe) }).unwrap().moved);
}

#[test]
fn row_5_a_launcher_inside_the_folder_leaves_it_where_it_is() {
    let (_s, local, _) = pc("inside");
    let (old, new) = (local.join(FOLDER_BEFORE), local.join(FOLDER));
    lived_in(&old);
    let exe = old.join("launcher").join(LAUNCHER_NAMES[0]);
    std::fs::write(&exe, "launcher").unwrap();
    for exe in [exe.clone(), PathBuf::from(exe.to_string_lossy().to_uppercase())] {
        let f = resolve(&asked(&local, &exe)).unwrap();
        assert_eq!((f.root.as_path(), f.why.as_str(), note_of(&f).notice), (old.as_path(), "launcher_inside", "launcher_inside"));
        assert!(!new.exists());
    }
}

#[test]
fn row_6_a_file_open_inside_stops_the_rename_until_it_is_closed() {
    let (_s, local, exe) = pc("locked");
    let (old, new) = (local.join(FOLDER_BEFORE), local.join(FOLDER));
    lived_in(&old);
    let before = tree(&old);
    let file = old.join("data").join("7952987A").join("saves").join("slot").join("0");
    // Held by nobody else at all, as the launcher's own locks are, and as any program opens a file to read it.
    for share in [0, 7] {
        let open = std::fs::OpenOptions::new().read(true).share_mode(share).open(&file).unwrap();
        let f = resolve(&asked(&local, &exe)).unwrap();
        assert_eq!((f.root.as_path(), f.why.as_str(), f.moved), (old.as_path(), "locked:5", false));
        assert!(!new.exists() && tree(&old) == before);
        assert_eq!(note_of(&f).notice, "", "said on the Folders page alone");
        drop(open);
    }
    let f = resolve(&asked(&local, &exe)).unwrap();
    assert!(f.moved && f.root == new && !old.exists());
}

#[test]
fn row_7_a_folder_that_is_a_link_is_not_renamed() {
    let (s, local, exe) = pc("link");
    let (old, new, real) = (local.join(FOLDER_BEFORE), local.join(FOLDER), s.0.root.join("OtherDisk").join("data"));
    lived_in(&real);
    junction(&old, &real);
    let f = resolve(&asked(&local, &exe)).unwrap();
    assert_eq!((f.root.as_path(), f.why.as_str(), f.moved), (old.as_path(), "link", false));
    assert!(!new.exists() && real.join("versions").is_dir() && kind(&old) == Kind::Link);
    std::fs::remove_dir(&old).unwrap();
}

/// Spotify Radio's installer gives the game its files back only under the path it was installed with.
#[test]
fn the_folder_keeps_its_name_until_the_radio_is_uninstalled() {
    let (_s, local, exe) = pc("radio");
    let (old, new) = (local.join(FOLDER_BEFORE), local.join(FOLDER));
    lived_in(&old);
    let version = |tag: &str| old.join("versions").join(tag);
    // Whatever else is open, and by either of the two files; the next start says it again.
    let others = || vec!["suspect-launcher.exe".to_string(), "suspect-classic.exe".to_string()];
    for name in RADIO {
        let file = version("v2.4.0").join(name);
        put(&file, "{}");
        let before = tree(&old);
        for others in [&nobody as &dyn Fn() -> Vec<String>, &others, &nobody] {
            let f = resolve(&Asked { others, ..asked(&local, &exe) }).unwrap();
            assert_eq!((f.root.as_path(), f.why.as_str(), f.moved, &f.other), (old.as_path(), "radio", false, &None), "{name}");
            // Its installer is not there: the version's own folder is told.
            assert_eq!(note_of(&f), Note { why: "radio".into(), notice: "radio", other: version("v2.4.0").display().to_string() });
        }
        assert_eq!((names(&local), tree(&old)), (vec![FOLDER_BEFORE.to_string()], before), "nothing is made, moved or written");
        std::fs::remove_file(file).unwrap();
    }
    // Two versions have it: the notice goes from one to the other as each is uninstalled, in this same run.
    for tag in ["v2.3.0", "v2.4.0"] {
        put(&version(tag).join(RADIO[0]), "{}");
        put(&version(tag).join("community").join("SUSPECT-SpotifyRadioSetup-2.0.1.exe"), "never run");
    }
    let f = resolve(&asked(&local, &exe)).unwrap();
    for tag in ["v2.3.0", "v2.4.0"] {
        assert_eq!(note_of(&f), Note { why: "radio".into(), notice: "radio", other: version(tag).join("community").display().to_string() });
        std::fs::remove_file(version(tag).join(RADIO[0])).unwrap();
    }
    assert_eq!(note_of(&f), Note { why: "radio".into(), ..Note::default() }, "on the Folders page alone");
    // The installer that stays, as the mods of a launcher of 2.x do, stops nothing.
    let f = resolve(&asked(&local, &exe)).unwrap();
    assert!(f.moved && f.root == new && !old.exists() && new.join("versions").join("v2.4.0").join("community").is_dir());
    // Nor does the radio in the folder with the new name: there is nothing to rename.
    put(&new.join("versions").join("v2.4.0").join(RADIO[0]), "{}");
    let f = resolve(&asked(&local, &exe)).unwrap();
    assert_eq!((f.root.as_path(), note_of(&f)), (new.as_path(), Note::default()));
}

#[test]
fn row_8_a_link_to_a_drive_that_is_gone_is_an_error_and_nothing_is_made() {
    let (s, local, exe) = pc("dangling");
    let (old, new, real) = (local.join(FOLDER_BEFORE), local.join(FOLDER), s.0.root.join("OtherDisk"));
    std::fs::create_dir_all(&real).unwrap();
    junction(&old, &real);
    std::fs::remove_dir(&real).unwrap();
    for migrate in [true, false] {
        assert_eq!(resolve(&Asked { migrate, ..asked(&local, &exe) }), Err(format!("home_unreachable:{}", old.display())));
        assert_eq!(names(&local), [FOLDER_BEFORE]);
    }
    std::fs::remove_dir(&old).unwrap();
    // The new name gone the same way, beside an earlier folder: that one is not taken in its place.
    lived_in(&old);
    std::fs::create_dir_all(&real).unwrap();
    junction(&new, &real);
    std::fs::remove_dir(&real).unwrap();
    assert_eq!(resolve(&asked(&local, &exe)), Err(format!("home_unreachable:{}", new.display())));
    assert!(old.join("versions").is_dir());
    std::fs::remove_dir(&new).unwrap();
}

#[test]
fn rows_9_and_10_with_both_the_folder_a_launcher_took_is_used_and_data_in_the_other_is_said() {
    let (_s, local, exe) = pc("both-ours");
    let (old, new) = (local.join(FOLDER_BEFORE), local.join(FOLDER));
    lived_in(&new);
    drop(hold(&new, true));
    empty(&old);
    let (was_new, was_old) = (tree(&new), tree(&old));
    let f = resolve(&asked(&local, &exe)).unwrap();
    assert_eq!((f.root.as_path(), f.why.as_str(), &f.other, note_of(&f).notice), (new.as_path(), "", &None, ""));
    // An earlier launcher was played with since: its saved games are there, and here they are not.
    put(&old.join("data").join("7952987A").join("saves").join("slot").join("0"), "played with the earlier launcher");
    let was_old_with_data = tree(&old);
    let f = resolve(&asked(&local, &exe)).unwrap();
    assert_eq!((f.root.as_path(), f.why.as_str(), &f.other, f.moved), (new.as_path(), "", &Some(old.clone()), false));
    assert_eq!(note_of(&f), Note { why: String::new(), notice: "old_other", other: old.display().to_string() });
    put(&new.join("launcher").join(MOVED), "from there");
    assert_eq!(note_of(&f).notice, "old_again", "after the rename");
    std::fs::remove_file(new.join("launcher").join(MOVED)).unwrap();
    assert_ne!(was_old, was_old_with_data);
    assert_eq!((tree(&new), tree(&old)), (was_new, was_old_with_data), "neither is touched");
    // The player took it away: there is nothing left to say.
    std::fs::remove_dir_all(&old).unwrap();
    assert_eq!(note_of(&f), Note::default());
}

#[test]
fn row_11_a_suspect_folder_that_is_nobodys_does_not_hide_the_players_data() {
    let (_s, local, exe) = pc("both-theirs");
    let (old, new) = (local.join(FOLDER_BEFORE), local.join(FOLDER));
    lived_in(&old);
    // Of a test build or of another program: it has settings of its own, and no launcher of ours ever held it.
    put(&new.join("launcher").join("config.json"), "{}");
    let (was_new, was_old) = (tree(&new), tree(&old));
    for migrate in [true, false] {
        let f = resolve(&Asked { migrate, ..asked(&local, &exe) }).unwrap();
        assert_eq!((f.root.as_path(), f.why.as_str(), &f.other, f.moved), (old.as_path(), "both_exist", &Some(new.clone()), false));
        assert_eq!(note_of(&f), Note { why: "both_exist".into(), notice: "both_exist", other: new.display().to_string() });
    }
    assert_eq!((tree(&new), tree(&old)), (was_new, was_old));
}

#[test]
fn row_12_with_no_data_in_the_earlier_folder_the_new_one_is_taken() {
    let (_s, local, exe) = pc("both-empty");
    let (old, new) = (local.join(FOLDER_BEFORE), local.join(FOLDER));
    empty(&old);
    put(&new.join("launcher").join("config.json"), "{}");
    let f = resolve(&asked(&local, &exe)).unwrap();
    assert_eq!((f.root.as_path(), f.why.as_str(), &f.other, note_of(&f).notice), (new.as_path(), "", &None, ""));
    assert!(!new.join("launcher").join(LOCK).exists(), "resolving alone takes nothing");
    drop(hold(&f.root, true));
    assert!(new.join("launcher").join(LOCK).is_file() && old.join("launcher").join("update-seen.json").is_file());
}

/// One folder that both names lead to (one of them a link to the other) is one folder: there is no second one to
/// speak of, and the only copy of the player's data is never called a folder that is not used.
#[test]
fn one_folder_under_both_names_is_not_two() {
    let (_s, local, exe) = pc("one-by-two-names");
    let (old, new) = (local.join(FOLDER_BEFORE), local.join(FOLDER));
    // Before any launcher of 3.0.0 ran, the player made `Suspect` a junction to the folder with everything.
    lived_in(&old);
    junction(&new, &old);
    let before = tree(&old);
    // The first start, and the one after it: by then the file a launcher holds is seen under both names.
    for start in 0..2 {
        let f = resolve(&asked(&local, &exe)).unwrap();
        assert_eq!((f.root.as_path(), f.why.as_str(), f.moved, &f.other, note_of(&f)), (new.as_path(), "", false, &None, Note::default()), "start {start}");
        drop(hold(&f.root, true));
    }
    std::fs::remove_file(old.join("launcher").join(LOCK)).unwrap();
    assert_eq!(tree(&old), before);
    // The other way round: after the rename, the earlier name kept as a junction for what still looks there.
    std::fs::remove_dir(&new).unwrap();
    std::fs::rename(&old, &new).unwrap();
    drop(hold(&new, true));
    put(&new.join("launcher").join(MOVED), "from there");
    junction(&old, &new);
    let f = resolve(&asked(&local, &exe)).unwrap();
    assert_eq!((f.root.as_path(), f.why.as_str(), &f.other, note_of(&f)), (new.as_path(), "", &None, Note::default()), "no launcher of before made it again");
    std::fs::remove_dir(&old).unwrap();
}

/// A `Suspect` that a launcher took and nobody ever played in (one start before the player put the folder back on a
/// new PC, or with `SUSPECT_HOME` naming it) does not win over the folder with everything in it.
#[test]
fn a_new_folder_taken_but_never_played_in_does_not_hide_the_players_data() {
    let (_s, local, exe) = pc("both-taken-empty");
    let (old, new) = (local.join(FOLDER_BEFORE), local.join(FOLDER));
    lived_in(&old);
    drop(hold(&new, true));
    put(&new.join("launcher").join("config.json"), "{}");
    let (was_new, was_old) = (tree(&new), tree(&old));
    for migrate in [true, false] {
        let f = resolve(&Asked { migrate, ..asked(&local, &exe) }).unwrap();
        assert_eq!((f.root.as_path(), f.why.as_str(), &f.other, f.moved), (old.as_path(), "both_exist", &Some(new.clone()), false));
        assert_eq!(note_of(&f).notice, "both_exist");
    }
    assert_eq!((tree(&new), tree(&old)), (was_new, was_old), "neither is touched");
    // The player takes the empty one away, as the notice asks: the next start gives the folder its new name.
    std::fs::remove_dir_all(&new).unwrap();
    assert!(resolve(&asked(&local, &exe)).unwrap().moved && new.join("versions").is_dir() && !old.exists());
}

/// Native alone is an installation too: a `Suspect` a launcher took, with nothing of Classic in it, is the player's.
#[test]
fn a_new_folder_with_native_alone_is_one_that_was_played_in() {
    let (_s, local, exe) = pc("both-native");
    let (old, new) = (local.join(FOLDER_BEFORE), local.join(FOLDER));
    lived_in(&old);
    drop(hold(&new, true));
    put(&new.join("native").join("home").join("saves").join("slot"), "a saved game of Native");
    let f = resolve(&asked(&local, &exe)).unwrap();
    assert_eq!((f.root.as_path(), f.why.as_str(), &f.other, note_of(&f).notice), (new.as_path(), "", &Some(old.clone()), "old_other"));
}

/// Data in both, and no launcher of 3.0.0 ever took the new one (renamed by hand, then a launcher of before made the
/// earlier folder again and a game was played): which one is the player's is not this program's to say, and the
/// window calls neither of them nobody's.
#[test]
fn with_data_in_both_and_the_new_one_never_taken_the_window_says_there_are_two() {
    let (_s, local, exe) = pc("both-data");
    let (old, new) = (local.join(FOLDER_BEFORE), local.join(FOLDER));
    lived_in(&new);
    put(&old.join("data").join("7952987A").join("saves").join("slot").join("0"), "one evening with the earlier launcher");
    let (was_new, was_old) = (tree(&new), tree(&old));
    for migrate in [true, false] {
        let f = resolve(&Asked { migrate, ..asked(&local, &exe) }).unwrap();
        assert_eq!((f.root.as_path(), f.why.as_str(), &f.other, f.moved), (old.as_path(), "both_data", &Some(new.clone()), false));
        assert_eq!(note_of(&f), Note { why: "both_data".into(), notice: "both_data", other: new.display().to_string() });
    }
    assert_eq!((tree(&new), tree(&old)), (was_new, was_old), "neither is touched");
}

/// The earlier name left behind as a link to a place that is gone says nothing against the folder a launcher took
/// and the player plays in: the launcher starts.
#[test]
fn an_earlier_name_that_leads_nowhere_does_not_stop_the_folder_in_use() {
    let (s, local, exe) = pc("stale-earlier");
    let (old, new, real) = (local.join(FOLDER_BEFORE), local.join(FOLDER), s.0.root.join("OtherDisk"));
    lived_in(&new);
    drop(hold(&new, true));
    std::fs::create_dir_all(&real).unwrap();
    junction(&old, &real);
    std::fs::remove_dir(&real).unwrap();
    let before = tree(&new);
    for migrate in [true, false] {
        let f = resolve(&Asked { migrate, ..asked(&local, &exe) }).unwrap();
        assert_eq!((f.root.as_path(), f.why.as_str(), f.moved, &f.other, note_of(&f)), (new.as_path(), "", false, &None, Note::default()));
    }
    assert!(tree(&new) == before && kind(&old) == Kind::Dangling, "and the link is left as it is");
    // A `Suspect` nobody took is not used in its place: the data may well be where the link led (row 8).
    std::fs::remove_file(new.join("launcher").join(LOCK)).unwrap();
    assert_eq!(resolve(&asked(&local, &exe)), Err(format!("home_unreachable:{}", old.display())));
    std::fs::remove_dir(&old).unwrap();
}

/// A folder Windows will not tell anything about is not a folder that is not there: no empty `Suspect` is made
/// beside the player's data for the next start to find.
#[test]
fn a_folder_that_cannot_be_asked_about_is_not_taken_for_none() {
    let (_s, local, exe) = pc("not-told");
    let (old, new) = (local.join(FOLDER_BEFORE), local.join(FOLDER));
    lived_in(&old);
    let acl = |dir: &Path, rule: &[&str]| assert!(std::process::Command::new("icacls").arg(dir).args(rule).output().unwrap().status.success());
    // Nobody may read what the folder is, nor list the one it is in: Windows answers "access denied", not "no such".
    acl(&old, &["/deny", "*S-1-1-0:(RA)"]);
    acl(&local, &["/deny", "*S-1-1-0:(RD)"]);
    let (is, found) = (kind(&old), resolve(&asked(&local, &exe)));
    acl(&local, &["/remove:d", "*S-1-1-0"]);
    acl(&old, &["/remove:d", "*S-1-1-0"]);
    assert!(is == Kind::Dangling, "taken for no folder: {}, or told after all: {}", is == Kind::None, is == Kind::Folder);
    assert_eq!(found, Err(format!("home_unreachable:{}", old.display())));
    assert!(!new.exists() && old.join("versions").is_dir());
}

#[test]
fn row_14_the_new_folder_alone_is_used_as_it_is() {
    let (_s, local, exe) = pc("new");
    let new = local.join(FOLDER);
    lived_in(&new);
    let before = tree(&new);
    for migrate in [true, false] {
        let f = resolve(&Asked { migrate, ..asked(&local, &exe) }).unwrap();
        assert_eq!((f.root.as_path(), f.why.as_str(), f.moved, note_of(&f)), (new.as_path(), "", false, Note::default()));
    }
    assert_eq!((tree(&new), names(&local)), (before, vec![FOLDER.to_string()]));
}

#[test]
fn rows_15_to_18_a_variable_names_the_folder_and_nothing_is_renamed() {
    let (s, local, exe) = pc("env");
    let (old, new) = (local.join(FOLDER_BEFORE), local.join(FOLDER));
    lived_in(&old);
    let (one, other) = (s.0.root.join("Asked"), s.0.root.join("Asked before"));
    let of = |env: Option<&Path>, env_before: Option<&Path>| resolve(&Asked { env: env.map(Path::to_path_buf), env_before: env_before.map(Path::to_path_buf), ..asked(&local, &exe) });
    let env = |root: &Path| -> Result<Found, String> { Ok(Found { root: root.to_path_buf(), why: "env".into(), moved: false, other: None }) };
    assert_eq!(of(Some(&one), None), env(&one), "row 15");
    assert_eq!(of(None, Some(&other)), env(&other), "row 16");
    assert_eq!(of(Some(&one), Some(&other)), env(&one), "row 17: the new name wins");
    assert_eq!(of(Some(Path::new("relative")), Some(&other)), Err("SUSPECT_HOME must be an absolute folder".into()), "row 18");
    assert_eq!(of(None, Some(Path::new(r"relative\too"))), Err("VICTORY_SUSPECT_HOME must be an absolute folder".into()));
    assert_eq!(note_of(&of(Some(&one), None).unwrap()), Note { why: "env".into(), notice: "", other: String::new() }, "on the Folders page alone");
    // Nothing was made, and the folder of the earlier name was not renamed on the way.
    assert!(!one.exists() && !other.exists() && !new.exists() && old.join("versions").is_dir());
    // Without `%LOCALAPPDATA%` a variable is still enough.
    assert_eq!(resolve(&Asked { local: None, env: Some(one.clone()), ..asked(&local, &exe) }), env(&one));
    assert_eq!(resolve(&Asked { local: None, ..asked(&local, &exe) }), Err("LOCALAPPDATA is not set".into()));
}

#[test]
fn row_20_a_start_that_only_looks_renames_nothing_and_makes_no_folder() {
    let (_s, local, exe) = pc("look");
    let (old, new) = (local.join(FOLDER_BEFORE), local.join(FOLDER));
    lived_in(&old);
    let before = tree(&old);
    let asked_others = std::cell::Cell::new(false);
    let others = || {
        asked_others.set(true);
        Vec::new()
    };
    let f = resolve(&Asked { migrate: false, others: &others, ..asked(&local, &exe) }).unwrap();
    assert_eq!((f.root.as_path(), f.why.as_str(), f.moved, note_of(&f).notice), (old.as_path(), "look", false, ""));
    assert!(!new.exists() && tree(&old) == before && !asked_others.get());
    // It holds the folder it found while it runs, where there is a `launcher` folder to hold it in.
    std::fs::remove_dir_all(old.join("launcher")).unwrap();
    assert!(hold(&old, false).is_none() && !old.join("launcher").exists());
}

/// What every launcher from 3.0.0 on holds open keeps the folder where it is under it, whoever asks: another window
/// of the launcher, Windows' own `ren`, or the rename of this same program.
#[test]
fn the_held_file_keeps_any_other_program_from_renaming_the_folder() {
    let (_s, local, exe) = pc("held");
    let (old, new) = (local.join(FOLDER_BEFORE), local.join(FOLDER));
    lived_in(&old);
    let held = hold(&old, false).expect("the launcher folder is there");
    let second = hold(&old, false).expect("a second launcher holds it too");
    assert_eq!(rename(&old, &new), Err(5));
    assert!(std::fs::rename(&old, &new).is_err());
    let ren = std::process::Command::new("cmd").args(["/c", "ren"]).arg(&old).arg(FOLDER).output().unwrap();
    assert!(!ren.status.success() && old.is_dir() && !new.exists(), "{}", String::from_utf8_lossy(&ren.stdout));
    assert!(std::fs::remove_file(old.join("launcher").join(LOCK)).is_err(), "nor is the file taken away meanwhile");
    assert_eq!(resolve(&asked(&local, &exe)).unwrap().why, "locked:5");
    drop(held);
    assert_eq!(rename(&old, &new), Err(5), "the second one still has it");
    drop(second);
    assert!(resolve(&asked(&local, &exe)).unwrap().moved && new.join("launcher").join(LOCK).is_file(), "and the folder is one a launcher took");
    assert_eq!(rename(&new, &new.with_file_name("Elsewhere")), Ok(()));
    assert_eq!(rename(&old, &new), Err(2), "nothing to rename");
    std::fs::create_dir_all(&old).unwrap();
    std::fs::create_dir_all(&new).unwrap();
    assert_eq!(rename(&old, &new), Err(183), "never over a folder that is there");
}

#[test]
fn a_path_is_below_a_folder_by_whole_names_and_any_case() {
    let below_of = |path: &str, dir: &str| below(Path::new(path), Path::new(dir)).map(|p| p.display().to_string());
    assert_eq!(below_of(r"C:\Users\a\AppData\Local\VIctorySuspect\versions\v1", r"c:\users\A\appdata\local\victorysuspect").as_deref(), Some(r"versions\v1"));
    assert_eq!(below_of(r"C:\L\VIctorySuspect", r"C:\L\VIctorySuspect").as_deref(), Some(""));
    assert_eq!(below_of(r"C:\L\VIctorySuspectOther\x", r"C:\L\VIctorySuspect"), None);
    assert_eq!(below_of(r"C:\L\VIctory", r"C:\L\VIctorySuspect"), None);
    assert_eq!(below_of(r"D:\L\VIctorySuspect\x", r"C:\L\VIctorySuspect"), None);
    assert_eq!(rebased(Path::new(r"C:\L\victorysuspect\mods\a.dll"), Path::new(r"C:\L\VIctorySuspect"), Path::new(r"C:\L\Suspect")), Some(PathBuf::from(r"C:\L\Suspect\mods\a.dll")));
    assert_eq!(rebased(Path::new(r"C:\L\VIctorySuspect"), Path::new(r"C:\L\VIctorySuspect"), Path::new(r"C:\L\Suspect")), None, "the folder itself is named by nobody");
    // Where a program of the folder was before its new name (no folder is looked at for it).
    let local = local_app_data().unwrap();
    let engine = Path::new("versions").join("v2.4.0").join(ENGINE_NAMES[1]);
    assert_eq!(before(&local.join(FOLDER).join(&engine)), Some(local.join(FOLDER_BEFORE).join(&engine)));
    assert_eq!((before(&local.join(FOLDER)), before(&local.join(FOLDER_BEFORE).join(&engine)), before(&local.join("SuspectOther").join(&engine))), (None, None, None));
}

#[test]
fn the_paths_the_players_files_name_follow_the_folder_once() {
    let (s, local, _) = pc("heal");
    let (old, new, elsewhere) = (local.join(FOLDER_BEFORE), local.join(FOLDER), s.0.root.join("Games").join("GTA"));
    let under = |root: &Path, rest: &str| root.join(rest).display().to_string();
    // Where the folder was renamed to: the unlocker, the copies of the earlier settings and a cache chosen inside it.
    for dir in ["mfg", r"launcher\before-suspect-toml", r"own-cache\suspect-cache", "backups"] {
        std::fs::create_dir_all(new.join(dir)).unwrap();
    }
    put(&new.join("mfg").join("MFGUnlocker.dll"), "dll");
    // A path that only begins alike, one outside, and one that is still there under the earlier name.
    let alike = local.join("VIctorySuspectOther").join("backups");
    put(&old.join("kept").join("winmm.dll"), "still there");
    put(&new.join("kept").join("winmm.dll"), "and here");
    let config = serde_json::json!({
        "lang": "es",
        "mfg_unlocker": format!(r"{}\mfg\MFGUnlocker.dll", old.display().to_string().to_uppercase()),
        "backups_dir": alike.display().to_string(),
        "game_dir": elsewhere.display().to_string(),
        "of_a_later_version": { "path": under(&old, "mfg") },
        "options": { "upscaler": "dlss" },
    });
    let (file, brought, choice) = (new.join("launcher").join("config.json"), new.join("launcher").join("settings-brought.json"), new.join(crate::cachesize::CACHE_CHOICE));
    put(&file, &format!("\u{feff}{}", serde_json::to_string_pretty(&config).unwrap()));
    put(&brought, &serde_json::json!({ "at": 5, "brought": [], "left": [], "copies": under(&old, r"launcher\before-suspect-toml"), "keys": true }).to_string());
    put(&choice, &format!("{}\r\n", under(&old, r"own-cache\suspect-cache")));
    heal(&new, &old);
    let read = |file: &Path| serde_json::from_str::<serde_json::Value>(&std::fs::read_to_string(file).unwrap()).unwrap();
    let mut want = config.clone();
    want["mfg_unlocker"] = under(&new, r"mfg\MFGUnlocker.dll").into();
    assert_eq!(read(&file), want, "the one path that moved, and nothing else of the file");
    assert_eq!(read(&brought)["copies"], under(&new, r"launcher\before-suspect-toml"));
    assert_eq!((read(&brought)["at"].as_u64(), read(&brought)["keys"].as_bool()), (Some(5), Some(true)));
    assert_eq!(std::fs::read_to_string(&choice).unwrap(), under(&new, r"own-cache\suspect-cache"));
    assert_eq!(crate::cachesize::engine_cache_in(&new), new.join("own-cache").join("suspect-cache"));
    // The launcher reads it as its settings, with what it does not know kept.
    let cfg = Config::load(&Home { root: new.clone() });
    assert_eq!((cfg.lang.as_str(), cfg.mfg_unlocker.as_str(), cfg.later.contains_key("of_a_later_version")), ("es", under(&new, r"mfg\MFGUnlocker.dll").as_str(), true));
    // A second time changes no file.
    let bytes = |files: &[&Path]| files.iter().map(|f| (std::fs::read(f).unwrap(), std::fs::metadata(f).unwrap().modified().unwrap())).collect::<Vec<_>>();
    let before = bytes(&[&file, &brought, &choice]);
    heal(&new, &old);
    assert_eq!(bytes(&[&file, &brought, &choice]), before);
    // A path that is still there under the earlier name is the player's to keep, and one of neither is left alone.
    put(&file, &serde_json::json!({ "mfg_unlocker": under(&old, r"kept\winmm.dll"), "backups_dir": under(&old, "gone"), "game_dir": 7 }).to_string());
    let before = std::fs::read(&file).unwrap();
    heal(&new, &old);
    assert_eq!(std::fs::read(&file).unwrap(), before);
    // A file that does not read is not this one's to mend (`Config::load` sets it aside).
    put(&file, "{ not json");
    heal(&new, &old);
    assert_eq!(std::fs::read_to_string(&file).unwrap(), "{ not json");
}

#[test]
fn the_word_that_it_started_goes_to_the_other_folders_that_are_there_and_makes_none() {
    let (s, local, _) = pc("elsewhere");
    let (old, new, asked) = (local.join(FOLDER_BEFORE), local.join(FOLDER), s.0.root.join("Asked"));
    let of = |used: &Path, named: &[Option<PathBuf>]| elsewhere_of(used, Some(&local), named);
    assert_eq!(of(&new, &[None, None]), Vec::<PathBuf>::new());
    empty(&old);
    drop(hold(&new, true));
    assert_eq!(of(&new, &[None, None]), [old.join("launcher")], "the launcher before 3.0.0 waits there");
    assert_eq!(of(&old, &[None, None]), [new.join("launcher")]);
    assert_eq!(of(&PathBuf::from(new.to_string_lossy().to_uppercase()), &[None, None]), [old.join("launcher")], "the folder in use is not another one");
    // A folder a variable names, when it is there; the one in use is never named twice.
    assert_eq!(of(&new, &[Some(asked.clone()), Some(new.clone())]), [old.join("launcher")]);
    empty(&asked);
    assert_eq!(of(&new, &[Some(asked.clone()), Some(PathBuf::from("relative"))]), [old.join("launcher"), asked.join("launcher")]);
    // One without its `launcher` folder is not given one.
    std::fs::remove_dir_all(old.join("launcher")).unwrap();
    assert_eq!(of(&new, &[None, None]), Vec::<PathBuf>::new());
    assert!(old.is_dir() && !old.join("launcher").exists());
}

// ---- the folder the player chooses (`home.txt`) ----

fn note(local: &Path) -> PathBuf {
    local.join(FOLDER).join(CHOSEN)
}

/// A first start's own folder: what a launcher leaves in it before anything is installed.
fn first_start(local: &Path) -> PathBuf {
    let used = local.join(FOLDER);
    drop(hold(&used, true));
    for (name, text) in [("config.json", r#"{"game_dir": "D:\\Games\\GTA"}"#), ("update-seen.json", r#"{"stable": 7}"#), ("launcher-started.txt", "3.0.0 1"), ("component-update.lock", "")] {
        put(&used.join("launcher").join(name), text);
    }
    used
}

fn in_use(root: &Path, why: &str) -> Found {
    Found { root: root.to_path_buf(), why: why.into(), ..Found::default() }
}

#[test]
fn the_note_names_the_folder_and_nothing_else_is_looked_at_or_renamed() {
    let (s, local, exe) = pc("note");
    let (old, own) = (local.join(FOLDER_BEFORE), s.0.root.join("Other disk").join(FOLDER));
    std::fs::create_dir_all(&own).unwrap();
    lived_in(&old);
    // As the launcher writes it, and as an editor may leave it.
    for text in [own.display().to_string(), format!("\u{feff}{}\r\n", own.display())] {
        put(&note(&local), &text);
        let before = tree(&local);
        for migrate in [true, false] {
            let f = resolve(&Asked { migrate, ..asked(&local, &exe) }).unwrap();
            assert_eq!(f, in_use(&own, "chosen"));
            assert_eq!(note_of(&f), Note { why: "chosen".into(), ..Note::default() }, "on the Folders page alone");
        }
        assert_eq!((tree(&local), names(&own)), (before, Vec::new()), "nothing is made, moved or written");
    }
    // A variable wins, even over a note that is wrong.
    for text in [own.display().to_string(), String::new()] {
        put(&note(&local), &text);
        let one = s.0.root.join("Asked");
        assert_eq!(resolve(&Asked { env: Some(one.clone()), ..asked(&local, &exe) }), Ok(in_use(&one, "env")));
        assert_eq!(resolve(&Asked { env_before: Some(one.clone()), ..asked(&local, &exe) }), Ok(in_use(&one, "env")));
    }
    // Without the note the earlier folder is there as ever.
    std::fs::remove_dir_all(local.join(FOLDER)).unwrap();
    assert!(resolve(&asked(&local, &exe)).unwrap().moved);
}

#[test]
fn a_chosen_folder_that_is_not_there_is_an_error_and_nothing_is_made() {
    let (s, local, exe) = pc("note-gone");
    lived_in(&local.join(FOLDER_BEFORE));
    let (real, link) = (s.0.root.join("Other disk"), s.0.root.join("Link"));
    std::fs::create_dir_all(&real).unwrap();
    junction(&link, &real);
    std::fs::remove_dir(&real).unwrap();
    for gone in [real.join(FOLDER), link.clone(), link.join(FOLDER)] {
        put(&note(&local), &gone.display().to_string());
        let before = tree(&local);
        for migrate in [true, false] {
            assert_eq!(resolve(&Asked { migrate, ..asked(&local, &exe) }), Err(format!("home_note_gone:{}", gone.display())));
        }
        assert!(tree(&local) == before && !real.exists() && kind(&link) == Kind::Dangling);
        assert_eq!(names(&local.join(FOLDER)), [CHOSEN]);
    }
    std::fs::remove_dir(&link).unwrap();
}

#[test]
fn a_note_that_names_no_folder_or_cannot_be_read_is_an_error() {
    let (_s, local, exe) = pc("note-bad");
    lived_in(&local.join(FOLDER_BEFORE));
    let bad = || {
        let before = tree(&local);
        assert_eq!(resolve(&asked(&local, &exe)), Err("home_note_bad".into()));
        assert_eq!(tree(&local), before);
    };
    for text in ["", " \r\n", "\u{feff}", "Suspect", r"\Suspect", "D:Suspect"] {
        put(&note(&local), text);
        bad();
    }
    std::fs::write(note(&local), [0xFF, 0xFE, b'D', 0]).unwrap();
    bad();
    put(&note(&local), &local.display().to_string());
    let open = std::fs::OpenOptions::new().read(true).share_mode(0).open(note(&local)).unwrap();
    assert_eq!(resolve(&asked(&local, &exe)), Err("home_note_bad".into()));
    drop(open);
    assert_eq!(resolve(&asked(&local, &exe)).unwrap().root, local);
}

#[test]
fn another_folder_is_offered_only_while_nothing_is_in_this_one() {
    let (_s, local, _) = pc("fresh");
    let used = first_start(&local);
    for dir in ["versions", "mods", r"data\7952987A", r"launcher\presets"] {
        std::fs::create_dir_all(used.join(dir)).unwrap();
    }
    put(&note(&local), "a note");
    assert!(pristine(&in_use(&used, "")) && pristine(&in_use(&used, "chosen")));
    for why in ["env", "link", "look", "radio", "both_exist", "locked:5"] {
        assert!(!pristine(&in_use(&used, why)), "{why}");
    }
    assert!(!pristine(&Found { other: Some(local.join(FOLDER_BEFORE)), ..in_use(&used, "") }));
    assert!(!pristine(&in_use(&local.join("none"), "")));
    for file in [r"versions\v3.0.0\suspect-classic.exe", r"native\suspect-native.exe", r"data\7952987A\saves\slot\0", r"suspect-cache-2\pipelines.bin", "cache-folder.txt", r"mods\a.asi", r"downloads\part", r"logs\a.log", r"launcher\saves\copy\0", r"launcher\music\song.mp3"] {
        put(&used.join(file), "x");
        assert!(!pristine(&in_use(&used, "")), "{file}");
        std::fs::remove_file(used.join(file)).unwrap();
        assert!(pristine(&in_use(&used, "")), "{file} taken away");
    }
}

#[test]
fn a_new_folder_is_made_with_the_settings_and_noted_and_all_of_it_can_be_undone() {
    let (s, local, exe) = pc("choose");
    let (used, disk) = (first_start(&local), s.0.root.join("Other disk"));
    std::fs::create_dir_all(&disk).unwrap();
    let before = tree(&local);
    let own = disk.join(FOLDER);
    let chosen = choose_in(&local, &disk, &used).unwrap();
    assert_eq!(names(&own.join("launcher")), ["config.json", "update-seen.json"]);
    for name in ["config.json", "update-seen.json"] {
        assert_eq!(std::fs::read(own.join("launcher").join(name)).unwrap(), std::fs::read(used.join("launcher").join(name)).unwrap());
    }
    assert_eq!(resolve(&asked(&local, &exe)), Ok(in_use(&own, "chosen")));
    std::fs::remove_file(note(&local)).unwrap();
    assert_eq!(tree(&local), before, "the note is all that is new there");
    // The launcher did not start: not a trace. (The note is gone already: that stops nothing.)
    chosen.undo().unwrap();
    assert!(names(&disk).is_empty() && tree(&local) == before);
    // It did start, held the folder and was stopped: its own files stay, and the same folder can be chosen again.
    let chosen = choose_in(&local, &disk, &used).unwrap();
    drop(hold(&own, true));
    chosen.undo().unwrap();
    assert_eq!((names(&own.join("launcher")), tree(&local)), (vec![LOCK.to_string()], before));
    choose_in(&local, &disk, &used).unwrap();
    assert!(own.join("launcher").join("config.json").is_file());
    // Changed again before anything is in it, and undone: the note is the one before.
    let second = s.0.root.join("Second").join(FOLDER);
    std::fs::create_dir_all(&second).unwrap();
    let again = choose_in(&local, &second, &own).unwrap();
    assert_eq!(resolve(&asked(&local, &exe)).unwrap().root, second, "an empty `Suspect` that is picked is the folder itself");
    again.undo().unwrap();
    assert_eq!(resolve(&asked(&local, &exe)).unwrap().root, own);
    assert!(second.is_dir() && names(&second).is_empty(), "the player's own empty folder stays");
}

#[test]
fn a_folder_of_ours_is_taken_as_it_is_and_one_of_anybody_else_is_not() {
    let (s, local, exe) = pc("choose-ours");
    let (used, disk) = (first_start(&local), s.0.root.join("Other disk"));
    let own = disk.join(FOLDER);
    put(&own.join("photo.jpg"), "somebody's");
    let (before, theirs) = (tree(&local), tree(&disk));
    assert_eq!(choose_in(&local, &disk, &used).unwrap_err(), format!("home_place_taken:{}", own.display()));
    assert_eq!((tree(&local), tree(&disk)), (before, theirs));
    // One picked by that very name gets a folder of ours inside.
    assert_eq!(choose_in(&local, &own, &used).unwrap().root, own.join(FOLDER));
    std::fs::remove_dir_all(&own).unwrap();
    // An installation of before (Windows was installed again, and its note went): by its place or by itself.
    lived_in(&own);
    drop(hold(&own, true));
    put(&own.join("launcher").join("update-seen.json"), "its own");
    let was = tree(&own);
    for picked in [&disk, &own] {
        std::fs::remove_file(note(&local)).unwrap();
        let chosen = choose_in(&local, picked, &used).unwrap();
        assert_eq!((&chosen.root, tree(&own)), (&own, was.clone()), "nothing is written over");
        assert_eq!(resolve(&asked(&local, &exe)), Ok(in_use(&own, "chosen")));
        chosen.undo().unwrap();
        assert_eq!(tree(&own), was, "nor taken away");
        put(&note(&local), "x");
    }
}

#[test]
fn a_place_that_is_no_place_for_the_data_is_refused_and_nothing_is_written() {
    let (s, local, _) = pc("choose-bad");
    let (used, game) = (first_start(&local), s.0.root.join("Games").join("GTA"));
    put(&game.join(GAME_EXE), "game");
    std::fs::create_dir_all(game.join("x64")).unwrap();
    std::fs::create_dir_all(local.join(FOLDER_BEFORE)).unwrap();
    let before = tree(&s.0.root);
    let link = s.0.root.join("Link");
    junction(&link, &game);
    for bad in [Path::new("relative"), Path::new(r"\\localhost\none\here"), &s.0.root.join("none"), &game, &game.join("x64"), &link, &local, &used, &used.join("launcher"), &local.join(FOLDER_BEFORE)] {
        assert_eq!(choose_in(&local, bad, &used).unwrap_err(), "home_place_bad", "{}", bad.display());
    }
    std::fs::remove_dir(&link).unwrap();
    assert_eq!(tree(&s.0.root), before);
    // One Windows lets nobody write in: said, and with no note.
    let shut = s.0.root.join("Shut");
    std::fs::create_dir_all(&shut).unwrap();
    let acl = |rule: &[&str]| assert!(std::process::Command::new("icacls").arg(&shut).args(rule).output().unwrap().status.success());
    acl(&["/deny", "*S-1-1-0:(OI)(CI)(WD,AD)"]);
    let refused = choose_in(&local, &shut, &used).unwrap_err();
    acl(&["/remove:d", "*S-1-1-0"]);
    assert_eq!(refused, format!("home_place_write:{}", shut.join(FOLDER).display()));
    assert!(tree(&s.0.root) == before && names(&shut).is_empty());
}
