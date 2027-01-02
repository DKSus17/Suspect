// SPDX-License-Identifier: GPL-3.0-or-later
//! SUSPECT NATIVE's keys in this window: the lines of its `truekeys.ini`, which it writes the first time it starts and
//! reads again within a second of a change, with the game open too. What a player calls one key (the look behind, the
//! walk) is several lines there: the game's own list (`[native]`) and the parts for walking, driving, aiming and the
//! menus. A change moves the words of one row from a key to another in all of them, and what a line of a nearer part would
//! keep from getting through ([`BEHIND`]) is said there too. Every other line, the comments and what this does not
//! understand stay as they are, and the file as it was is kept beside it.

use crate::home::{self, Home};
use crate::native;
use serde::{Deserialize, Serialize};
use std::collections::{BTreeMap, BTreeSet};
use std::path::{Path, PathBuf};

/// A row of the page.
struct Def {
    id: &'static str,
    /// The part of the page it is in: "foot", "vehicle", "camera" or "menu".
    group: &'static str,
    /// Where it counts ("foot", "vehicle", "menu"): two rows are in each other's way only where both do.
    uses: &'static [&'static str],
    /// The key that the file comes with.
    key: &'static str,
    /// The sections with a line of it and its words there; no words: the line that keeps the key free there. The first
    /// says which key it has now, by the first of its words.
    places: &'static [(&'static str, &'static str)],
    /// The section where other keys stand for its key ([`stands`]), and which do as the file comes (`Mouse3 = key:C`; in
    /// `options`, the aim's own line): they follow it.
    follows: &'static [&'static str],
}

const fn k(id: &'static str, group: &'static str, uses: &'static [&'static str], key: &'static str, places: &'static [(&'static str, &'static str)], follows: &'static [&'static str]) -> Def {
    Def { id, group, uses, key, places, follows }
}

const FOOT: &[&str] = &["foot"];
const DRIVE: &[&str] = &["vehicle"];
const BOTH: &[&str] = &["foot", "vehicle"];
const MENU: &[&str] = &["menu"];

/// In the order of the page. The words are those of the file that Native comes with (`truekeys/config/truekeys.ini`).
#[rustfmt::skip]
const DEFS: &[Def] = &[
    k("walk_up", "foot", FOOT, "W", &[("foot", "@LS_UP"), ("pool_ball", "MINIGAME_POOL_REPOSITION_CUE_BALL_UD*-1 MINIGAME_POOL_REPOSITION_CUE_BALL_LR*0.01"), ("pool_cue", "")], &[]),
    k("walk_down", "foot", FOOT, "S", &[("foot", "@LS_DOWN"), ("pool_ball", "MINIGAME_POOL_REPOSITION_CUE_BALL_UD MINIGAME_POOL_REPOSITION_CUE_BALL_LR*0.01"), ("pool_cue", "")], &[]),
    k("walk_left", "foot", FOOT, "A", &[("foot", "@LS_LEFT GAME_MENU_LEFT_AXIS_X*-1"), ("aim", "@LS_LEFT MINIGAME_POOL_ADJUST_AIM_LR*-0.35"), ("pool_ball", "MINIGAME_POOL_REPOSITION_CUE_BALL_LR*-1 MINIGAME_POOL_REPOSITION_CUE_BALL_UD*0.01"), ("pool_cue", "")], &[]),
    k("walk_right", "foot", FOOT, "D", &[("foot", "@LS_RIGHT GAME_MENU_LEFT_AXIS_X"), ("aim", "@LS_RIGHT MINIGAME_POOL_ADJUST_AIM_LR*0.35"), ("pool_ball", "MINIGAME_POOL_REPOSITION_CUE_BALL_LR MINIGAME_POOL_REPOSITION_CUE_BALL_UD*0.01"), ("pool_cue", "")], &[]),
    k("sprint", "foot", BOTH, "LShift", &[("native", "SPRINT VEH_PUSHBIKE_SPRINT_ALT")], &[]),
    k("jump", "foot", FOOT, "Space", &[("native", "JUMP DIVE_ASCEND PARACHUTE_DEPLOY"), ("foot", "hold:key:F24")], &[]),
    k("crouch", "foot", FOOT, "LCtrl", &[("native", "DUCK DIVE")], &[]),
    k("cover", "foot", FOOT, "Q", &[("native", "COVER")], &[]),
    k("interact", "foot", BOTH, "E", &[("foot", "short(0-80):key:F21 short(115-195):key:F22 hold:key:F22"), ("common", "key:F22"), ("vehicle", "key:F22 layer:talk"), ("heli", "key:F22"), ("plane", "key:F22"), ("native", "INTERACT_LOCKON_VEH")], &[]),
    k("enter", "foot", BOTH, "F", &[("native", "ENTER VEH_EXIT")], &[]),
    k("fire", "foot", FOOT, "Mouse1", &[("native", "ATTACK DRAW_WEAPON"), ("melee", "key:F23 key:F24")], &[]),
    k("aim", "foot", FOOT, "Mouse2", &[("native", "AIM INTERACT_LOCKON MELEE_STRAFE")], &["options", "aim_key"]),
    k("reload", "foot", FOOT, "R", &[("native", "RELOAD")], &[]),
    k("melee", "foot", FOOT, "R", &[("foot", "key:F23 key:F24"), ("melee", "short:key:F23 short:key:F24 hold:key:F24"), ("native", "MELEE_FIRE MELEE_FIRE_HOLD_ON MELEE_GRAPPLE MELEE_GRAPPLE_HOLD_ON MELEE_GRAPPLE_AUTO_GRAB MELEE_GRAPPLE_RELEASE")], &[]),
    k("throw", "foot", FOOT, "G", &[("native", "QUICK_THROW QUICK_THROW_AIM")], &[]),
    k("detonate", "foot", FOOT, "T", &[("native", "DETONATE")], &[]),
    k("wheel", "foot", BOTH, "Tab", &[("native", "OPEN_WHEEL_MENU ID_34B TOGGLE_HOLSTER PARACHUTE_TOGGLE_HOLSTER VEH_TOGGLE_HOLSTER"), ("common", "key:F13")], &["foot"]),
    k("holster", "foot", FOOT, "X", &[("foot", HOLSTER)], &[]),
    k("weapon_prev", "foot", FOOT, "WheelUp", &[("foot", "weapon:prev")], &[]),
    k("weapon_next", "foot", FOOT, "WheelDown", &[("foot", "weapon:next")], &[]),
    k("weapon_1", "foot", FOOT, "1", &[("foot", "weapon:1")], &[]),
    k("weapon_2", "foot", FOOT, "2", &[("foot", "weapon:2")], &[]),
    k("weapon_3", "foot", FOOT, "3", &[("foot", "weapon:3")], &[]),
    k("weapon_4", "foot", FOOT, "4", &[("foot", "weapon:4")], &[]),
    k("weapon_5", "foot", FOOT, "5", &[("foot", "weapon:5")], &[]),
    k("weapon_6", "foot", FOOT, "6", &[("foot", "weapon:6")], &[]),
    k("focus", "foot", BOTH, "CapsLock", &[("native", "SPECIAL_ABILITY"), ("common", "key:F14")], &[]),
    k("greet", "foot", BOTH, "G", &[("foot", "INTERACT_LOCKON_POS INTERACT_POS"), ("vehicle", "INTERACT_LOCKON_POS INTERACT_POS"), ("passenger", "INTERACT_LOCKON_POS INTERACT_POS")], &[]),
    k("taunt", "foot", BOTH, "H", &[("foot", "INTERACT_LOCKON_NEG INTERACT_NEG"), ("vehicle", "INTERACT_LOCKON_NEG INTERACT_NEG")], &[]),
    k("phone", "foot", BOTH, "N", &[("native", "PHONE")], &[]),
    k("map", "foot", BOTH, "M", &[("native", "MAP")], &[]),
    k("radar", "foot", BOTH, "Z", &[("native", "SELECT_RADAR_MODE MAINTAIN_RADAR_MODE REVEAL_HUD")], &[]),
    k("ping", "foot", FOOT, "B", &[("native", "PING")], &[]),
    k("trunk", "foot", FOOT, "U", &[("native", "ID_2A7 ID_2B7")], &[]),

    k("accelerate", "vehicle", DRIVE, "W", &[("vehicle", "VEH_ACCELERATE*level VEH_CAR_ACCELERATE*level LOCKPICK_LEFT_UD*-1"), ("bicycle", "VEH_PUSHBIKE_PEDAL VEH_PUSHBIKE_PEDAL_ALT"), ("native", "VEH_BOAT_ACCELERATE VEH_OAR_DRIVEN_BOAT_ACCELERATE VEH_FLY_THROTTLE_UP VEH_PLANE_THROTTLE_UP VEH_UNDOCK_FROM_ACCELERATE")], &[]),
    k("brake", "vehicle", DRIVE, "S", &[("native", "VEH_BRAKE VEH_CAR_BRAKE VEH_BOAT_BRAKE VEH_PUSHBIKE_FRONT_BRAKE VEH_FLY_THROTTLE_DOWN VEH_PLANE_THROTTLE_DOWN VEH_UNDOCK_FROM_REVERSE"), ("vehicle", "LOCKPICK_LEFT_UD")], &[]),
    k("steer_left", "vehicle", DRIVE, "A", &[("vehicle", "@STEER_LEFT"), ("boat", "LOCKPICK_LEFT_LR*-1 VEH_BOAT_TURN_LR*-1 VEH_BOAT_TURN_LEFT_ONLY VEH_MOVE_LR*-1"), ("heli", ""), ("plane", ""), ("passenger", ""), ("native", "VEH_FLY_YAW_LEFT VEH_PLANE_YAW_LEFT")], &[]),
    k("steer_right", "vehicle", DRIVE, "D", &[("vehicle", "@STEER_RIGHT"), ("boat", "LOCKPICK_LEFT_LR VEH_BOAT_TURN_LR VEH_BOAT_TURN_RIGHT_ONLY VEH_MOVE_LR"), ("heli", ""), ("plane", ""), ("passenger", ""), ("native", "VEH_FLY_YAW_RIGHT VEH_PLANE_YAW_RIGHT")], &[]),
    k("handbrake", "vehicle", DRIVE, "Space", &[("native", "VEH_HANDBRAKE VEH_HANDBRAKE_ALT VEH_PUSHBIKE_JUMP")], &[]),
    k("horn", "vehicle", DRIVE, "G", &[("native", "VEH_HORN VEH_QUICK_ABILITY_TAP VEH_QUICK_ABILITY_HOLD VEH_QUICK_ABILITY_HOLD_DELAYED VEH_QUICK_ABILITY_HOLD_TRIGGER"), ("vehicle", "VEH_HORN")], &[]),
    k("headlights", "vehicle", DRIVE, "H", &[("native", "VEH_HEADLIGHT_NEXT")], &[]),
    k("nitro", "vehicle", DRIVE, "B", &[("native", "VEH_CAR_BOOST"), ("vehicle", "VEH_CAR_BOOST VEH_HORN")], &[]),
    k("car_fire", "vehicle", DRIVE, "Mouse1", &[("native", "VEH_ATTACK VEH_CAR_ATTACK VEH_PASSENGER_ATTACK VEH_FLY_ATTACK VEH_PLANE_ATTACK VEH_BOAT_ATTACK")], &[]),
    k("car_aim", "vehicle", DRIVE, "Mouse2", &[("native", "VEH_AIM VEH_CAR_AIM VEH_PASSENGER_AIM VEH_BOAT_AIM VEH_PLANE_AIM")], &[]),
    k("car_weapon_prev", "vehicle", DRIVE, "WheelUp", &[("vehicle", "VEH_SELECT_PREV_WEAPON"), ("heli", "VEH_FLY_SELECT_PREV_WEAPON"), ("plane", "VEH_FLY_SELECT_PREV_WEAPON")], &[]),
    k("car_weapon_next", "vehicle", DRIVE, "WheelDown", &[("vehicle", "VEH_SELECT_NEXT_WEAPON"), ("heli", "VEH_FLY_SELECT_NEXT_WEAPON"), ("plane", "VEH_FLY_SELECT_NEXT_WEAPON")], &[]),
    k("car_duck", "vehicle", DRIVE, "X", &[("native", "VEH_DUCK")], &[]),
    k("radio", "vehicle", DRIVE, "Q", &[("vehicle", "toggle:key:F15 toggle:layer:radio")], &[]),
    k("station_prev", "vehicle", DRIVE, "Comma", &[("vehicle", "tap(350-470):HUD_QUICK_SELECT_AUDIO_SELECTION_PREV tap(0-650):key:F15")], &[]),
    k("station_next", "vehicle", DRIVE, "Period", &[("vehicle", "tap(350-470):HUD_QUICK_SELECT_AUDIO_SELECTION_NEXT tap(0-650):key:F15")], &[]),
    k("lean_forward", "vehicle", DRIVE, "Num8", &[("vehicle", "@LEAN_FORWARD"), ("car", "VEH_ARTICULATED_ARM_MOVE_UD*-1 VEH_MOVE_UD*-1"), ("heli", "@PITCH_DOWN"), ("plane", "@PITCH_DOWN")], &["motorbike", "LShift"]),
    k("lean_back", "vehicle", DRIVE, "Num5", &[("vehicle", "@LEAN_BACK"), ("car", "VEH_ARTICULATED_ARM_MOVE_UD VEH_MOVE_UD"), ("heli", "@PITCH_UP"), ("plane", "@PITCH_UP")], &["motorbike", "LCtrl"]),
    k("roll_left", "vehicle", DRIVE, "Num4", &[("heli", "@ROLL_LEFT"), ("plane", "@ROLL_LEFT")], &[]),
    k("roll_right", "vehicle", DRIVE, "Num6", &[("heli", "@ROLL_RIGHT"), ("plane", "@ROLL_RIGHT")], &[]),

    k("view", "camera", BOTH, "V", &[("common", "key:F20")], &[]),
    k("behind", "camera", BOTH, "C", &[("native", "LOOK_BEHIND")], &["foot", "Mouse3"]),
    k("sight", "camera", FOOT, "V", &[("aim", "key:F19")], &[]),
    k("shoulder", "camera", FOOT, "X", &[("aim", "key:F16")], &[]),

    k("menu_accept", "menu", MENU, "Space", &[("native", "FRONTEND_ACCEPT GAME_MENU_ACCEPT FRONTEND_RDOWN SKIP_CUTSCENE MAP_MENU_ACCEPT FEED_MESSAGE_ACCEPT PHONE_NOTIFICATION_ACCEPT")], &["menu", "Enter", "Mouse1"]),
    k("menu_back", "menu", MENU, "LCtrl", &[("native", "FRONTEND_CANCEL GAME_MENU_CANCEL FRONTEND_RRIGHT MAP_MENU_CANCEL FEED_MESSAGE_BACK PHONE_NOTIFICATION_REJECT")], &["menu", "Esc", "Backspace", "Mouse2"]),
    k("menu_up", "menu", MENU, "W", &[("native", "FRONTEND_NAV_UP GAME_MENU_STICK_UP")], &[]),
    k("menu_down", "menu", MENU, "S", &[("native", "FRONTEND_NAV_DOWN GAME_MENU_STICK_DOWN")], &[]),
    k("menu_left", "menu", MENU, "A", &[("native", "FRONTEND_NAV_LEFT GAME_MENU_STICK_LEFT SHOP_MENU_STICK_LEFT SHOP_MENU_LEFT")], &[]),
    k("menu_right", "menu", MENU, "D", &[("native", "FRONTEND_NAV_RIGHT GAME_MENU_STICK_RIGHT SHOP_MENU_STICK_RIGHT SHOP_MENU_RIGHT")], &[]),
    k("tab_prev", "menu", MENU, "Q", &[("menu", "key:F13")], &["map", "Mouse4"]),
    k("tab_next", "menu", MENU, "E", &[("native", "FRONTEND_RB GAME_MENU_TAB_RIGHT GAME_MENU_TAB_RIGHT_ALT")], &["map", "Mouse5"]),
    k("menu_option", "menu", MENU, "R", &[("native", "FRONTEND_X FRONTEND_RLEFT GAME_MENU_OPTION MAP_MENU_OPTION")], &["map", "Mouse3"]),
    k("menu_extra", "menu", MENU, "Y", &[("native", "FRONTEND_RUP FRONTEND_Y GAME_MENU_EXTRA_OPTION MAP_MENU_EXTRA_OPTION MAP_POI")], &["menu", "Tab"]),
    k("pause", "menu", BOTH, "Esc", &[("native", "FRONTEND_PAUSE")], &["common", "P"]),
];

/// The weapon is put away with a quick tap of the wheel's key, whichever that is ([`places`]).
const HOLSTER: &str = "tap:key:Tab";

/// The sections that Native asks for a key before others, each with those it asks after it, the nearest first: the first
/// one with a line for the key answers alone, an empty line too. The last three are in front only while the wheel, the
/// radio's menu or a talk is open.
const BEHIND: &[(&str, &[&str])] = &[
    ("foot", &["common"]),
    ("aim", &["foot", "common"]),
    ("melee", &["foot", "common"]),
    ("vehicle", &["common"]),
    ("car", &["vehicle", "common"]),
    ("motorbike", &["vehicle", "common"]),
    ("bicycle", &["vehicle", "common"]),
    ("boat", &["vehicle", "common"]),
    ("heli", &["vehicle", "common"]),
    ("plane", &["vehicle", "common"]),
    ("passenger", &["vehicle", "common"]),
    ("map", &["menu"]),
    ("wheel", &["common"]),
    ("radio", &["vehicle"]),
    ("talk", &["vehicle"]),
];

/// Where the file means a row to give way to what a nearer section has on its key: V aims down the sight, a bicycle has
/// no radio, a passenger no horn.
const GIVES_WAY: &[(&str, &str)] = &[("view", "aim"), ("holster", "aim"), ("weapon_prev", "aim"), ("weapon_next", "aim"), ("radio", "bicycle"), ("horn", "passenger")];

/// The names that the file has for the keys, by the codes of Windows: each row counts up from its first code ("-": one
/// without a name). The wheel's turns have no code there; theirs come after all others.
const KEYS: &[(u16, &str)] = &[
    (0x01, "Mouse1 Mouse2 - Mouse3 Mouse4 Mouse5 - Backspace Tab"),
    (0x0D, "Enter"),
    (0x13, "Pause CapsLock"),
    (0x1B, "Esc"),
    (0x1B, "Escape"),
    (0x20, "Space PageUp PageDown End Home Left Up Right Down"),
    (0x2D, "Insert Delete"),
    (0x30, "0 1 2 3 4 5 6 7 8 9"),
    (0x41, "A B C D E F G H I J K L M N O P Q R S T U V W X Y Z"),
    (0x60, "Num0 Num1 Num2 Num3 Num4 Num5 Num6 Num7 Num8 Num9 NumMul NumAdd - NumSub NumDecimal NumDiv"),
    (F1, "F1 F2 F3 F4 F5 F6 F7 F8 F9 F10 F11 F12 F13 F14 F15 F16 F17 F18 F19 F20 F21 F22 F23 F24"),
    (0xA0, "LShift RShift LCtrl RCtrl LAlt RAlt"),
    (0xBA, "Semicolon Equals Comma Minus Period Slash Grave"),
    (0xDB, "LBracket Backslash RBracket Quote"),
    (WHEEL, "WheelUp WheelDown"),
];
const WHEEL: u16 = 0x100;
const F1: u16 = 0x70;
const F13: u16 = 0x7C;
const F24: u16 = 0x87;

fn keys() -> impl Iterator<Item = (u16, &'static str)> {
    KEYS.iter().flat_map(|&(first, names)| (first..).zip(names.split(' '))).filter(|key| key.1 != "-")
}

fn code(name: &str) -> Option<u16> {
    keys().find(|key| key.1.eq_ignore_ascii_case(name)).map(|key| key.0)
}

fn name(code: u16) -> String {
    keys().find(|key| key.0 == code).map_or_else(String::new, |key| key.1.to_string())
}

/// What the player's keyboard has on a key whose sign changes from one country to another; "" for the others.
fn sign(code: u16) -> String {
    #[cfg(all(windows, not(test)))]
    {
        #[link(name = "user32")]
        extern "system" {
            fn MapVirtualKeyW(code: u32, map: u32) -> u32;
        }
        if (0xBA..=0xDE).contains(&code) {
            // SAFETY: two numbers in and one out; 2 is MAPVK_VK_TO_CHAR, whose highest bit marks an accent.
            let sign = unsafe { MapVirtualKeyW(u32::from(code), 2) };
            return char::from_u32(sign & 0x7FFF_FFFF).filter(|c| !c.is_control()).map_or_else(String::new, |c| c.to_uppercase().collect());
        }
    }
    let _ = code;
    String::new()
}

/// Whether a key can be the row's. F1 to F12 are Native's own and F13 to F24 the file's, for what has no key; Escape is
/// left to the pause. The game does not read the wheel by itself, and to hold something with it makes no sense.
fn takes(def: &Def, key: u16) -> bool {
    code(def.key) == Some(key)
        || match key {
            0x1B | F1..=F24 => false,
            WHEEL.. => def.id.contains("weapon_"),
            _ => true,
        }
}

/// A line of the file. `key` and `words` are empty where it is not a `key = words` one.
struct Line {
    id: usize,
    section: String,
    text: String,
    /// "\r\n", "\n" or, in the last one, nothing.
    end: String,
    key: String,
    /// None for an option, or a key that Native does not know.
    code: Option<u16>,
    words: Vec<String>,
    /// All its words went to another key.
    spent: bool,
}

impl Line {
    /// The text again, with the comment it had.
    fn write(&mut self) {
        let said = self.text.split('#').next().unwrap_or("").trim_end().len();
        let comment = self.text[said..].to_string();
        self.text = format!("{} = {}", self.key, self.words.join(" ")).trim_end().to_string() + &comment;
    }

    /// The words of `asked` that it has go out of it, and out of `asked`: each once.
    fn give(&mut self, asked: &mut Vec<String>) -> Vec<String> {
        let mut had = Vec::new();
        self.words.retain(|word| match asked.iter().position(|w| same(w, word)) {
            Some(n) => {
                asked.remove(n);
                had.push(word.clone());
                false
            }
            None => true,
        });
        had
    }

    fn spend(&mut self) {
        (self.spent, self.code) = (true, None);
    }
}

fn parse(text: &str) -> Vec<Line> {
    let mut section = String::new();
    let mut file = Vec::new();
    for (id, raw) in text.split_inclusive('\n').enumerate() {
        let text = raw.trim_end_matches(['\r', '\n']);
        let said = text.trim_start_matches('\u{feff}').split('#').next().unwrap_or("").trim();
        let (mut key, mut words) = ("", Vec::new());
        if let Some(header) = said.strip_prefix('[').and_then(|s| s.strip_suffix(']')) {
            section = header.split(':').next().unwrap_or("").trim().to_string();
        } else if let Some((name, rest)) = said.split_once('=') {
            key = name.trim();
            words = rest.split(|c: char| c.is_whitespace() || c == ',').filter(|w| !w.is_empty()).map(str::to_string).collect();
        }
        let code = if section == "options" { None } else { code(key) };
        file.push(Line { id, section: section.clone(), text: text.into(), end: raw[text.len()..].to_string(), key: key.into(), code, words, spent: false });
    }
    file
}

/// The lines that count for a key in a section: in the game's own list all of them, in the others the last one.
fn lines(file: &[Line], section: &str, key: u16) -> Vec<usize> {
    let mut all: Vec<usize> = (0..file.len()).filter(|&i| file[i].code == Some(key) && file[i].section == section).collect();
    if section != "native" {
        all = all.pop().into_iter().collect();
    }
    all
}

/// The same word but for what is tuned by hand (the times of a tap, that a pedal follows the pressure) or adds nothing
/// (`*1`).
fn same(a: &str, b: &str) -> bool {
    let plain = |word: &str| {
        let word = word.strip_suffix("*level").or_else(|| word.strip_suffix("*1")).unwrap_or(word);
        match (word.find('('), word.find("):")) {
            (Some(from), Some(to)) if from < to => format!("{}{}", &word[..from], &word[to + 1..]),
            _ => word.to_string(),
        }
    };
    plain(a).eq_ignore_ascii_case(&plain(b))
}

/// The key that has the first of `words` in a section. For an action of the game's own list the first line wins.
fn key_of(file: &[Line], section: &str, words: &[String]) -> Option<u16> {
    let first = words.first()?;
    let has = |l: &Line| l.section == section && l.words.iter().any(|w| same(w, first));
    let counts = |i: usize, c: u16| !(F13..=F24).contains(&c) && lines(file, section, c).contains(&i);
    file.iter().enumerate().filter(|(_, l)| has(l)).find_map(|(i, l)| l.code.filter(|&c| counts(i, c)))
}

/// The sections of a row with its words there, as the file has them now.
fn places(def: &Def, file: &[Line]) -> Vec<(&'static str, Vec<String>)> {
    let words = |text: &str| text.split_whitespace().map(str::to_string).collect::<Vec<_>>();
    def.places
        .iter()
        .map(|&(section, text)| {
            if text != HOLSTER {
                return (section, words(text));
            }
            let wheel = key_of(file, "native", &words("OPEN_WHEEL_MENU")).map_or_else(|| "Tab".to_string(), name);
            (section, vec![format!("tap:key:{wheel}")])
        })
        .collect()
}

/// The key that a row has now.
fn now(def: &Def, file: &[Line]) -> Option<u16> {
    let (section, words) = places(def, file).swap_remove(0);
    key_of(file, section, &words)
}

/// Whether a line of the key `at` is there for a row on `key`: it stands for it as the file comes, or does so by the
/// player's hand. (The wheel presses the arrows for their own sake, and a line that presses its own key, for the line's.)
fn is_for(def: &Def, key: u16, at: u16, word: &str) -> bool {
    def.follows.iter().skip(1).any(|k| code(k) == Some(at)) || at < WHEEL && (at != key || !word.starts_with("key:"))
}

/// Whether a word in a line of the key `at` presses the key that a row has, or does what the row's own line does.
fn stands(def: &Def, key: u16, at: Option<u16>, word: &str) -> bool {
    at.is_some_and(|at| is_for(def, key, at, word))
        && match def.places[0] {
            ("native", _) => word.strip_prefix("key:").and_then(code) == Some(key),
            (_, words) => same(word, words),
        }
}

/// Whether a section is `of` or is asked before it.
fn before(section: &str, of: &str) -> bool {
    section == of || BEHIND.iter().any(|b| b.0 == section && b.1.iter().any(|s| *s == of))
}

/// The words by which a row gets past a section in front of its own that has a line for its key: the ones it has behind.
/// None where it is to give way, or is not asked for.
fn passes(def: &Def, places: &[(&'static str, Vec<String>)], file: &[Line], front: &str, behind: &[&str], key: u16) -> Vec<String> {
    let counts = match front {
        // (What is open only while a key has it so is in the way of that key alone.)
        "wheel" | "radio" => def.id == front,
        "talk" => def.id == "interact",
        "map" => def.uses == MENU,
        _ => !GIVES_WAY.iter().any(|g| g.0 == def.id && g.1 == front),
    };
    if !counts || places.iter().any(|p| p.0 == front) {
        return Vec::new();
    }
    let mut words = Vec::new();
    if let Some((section, own)) = behind.iter().find_map(|s| places.iter().find(|p| p.0 == *s)) {
        if let Some(i) = lines(file, section, key).pop() {
            words.extend(own.iter().filter_map(|o| file[i].words.iter().find(|w| same(o, w)).cloned()));
        }
    }
    // The game does not see a button of the mouse that one of these has a line for: the line presses it.
    if matches!(front, "map" | "wheel" | "talk") && key <= 6 && places.iter().any(|p| p.0 == "native") {
        words.push(format!("key:{}", name(key)));
    }
    words
}

/// Where a row does not get past a section in front of its own: the line that is in its way, the section, and the words
/// it lacks there.
fn missing(def: &Def, file: &[Line]) -> Vec<(usize, &'static str, Vec<String>)> {
    let Some(key) = now(def, file) else { return Vec::new() };
    let places = places(def, file);
    let mut out = Vec::new();
    for &(front, behind) in BEHIND {
        let Some(i) = lines(file, front, key).pop() else { continue };
        let mut words = passes(def, &places, file, front, behind, key);
        words.retain(|w| !file[i].words.iter().any(|had| same(had, w)));
        if !words.is_empty() {
            out.push((i, front, words));
        }
    }
    out
}

/// A row that goes to another key.
struct Move {
    def: &'static Def,
    from: Option<u16>,
    to: u16,
    places: Vec<(&'static str, Vec<String>)>,
}

/// Words on their way to a key.
struct Held {
    section: &'static str,
    /// The line they were in; None for a row that had no key.
    from: Option<usize>,
    to: u16,
    words: Vec<String>,
}

/// Takes `words` out of a key's lines, each once, and says from which. What is not there is not missed.
fn take(file: &mut [Line], section: &str, key: u16, words: &[String]) -> Vec<(usize, Vec<String>)> {
    let mut left = words.to_vec();
    let mut out = Vec::new();
    for i in lines(file, section, key) {
        let line = &mut file[i];
        // A line that keeps the key free is taken whole, and only for that.
        if line.words.is_empty() != words.is_empty() {
            continue;
        }
        let had = line.give(&mut left);
        if had.is_empty() && !words.is_empty() {
            continue;
        }
        out.push((line.id, had));
        if line.words.is_empty() {
            line.spend();
        } else {
            line.write();
        }
    }
    out
}

/// Gives the words to their key: in the line it has in the section, in the one they come from (with its comment) when
/// nothing is left in it, or in a new one after that.
fn put(file: &mut Vec<Line>, held: Held) {
    // (In the game's own list a key may have several lines, and the order says who wins.)
    let there = if held.section == "native" { None } else { lines(file, held.section, held.to).pop() };
    if let Some(i) = there {
        if !held.words.is_empty() {
            file[i].words.extend(held.words);
            file[i].write();
        }
        return;
    }
    let own = held.from.and_then(|id| file.iter().position(|l| l.id == id));
    let (key, code) = (name(held.to), Some(held.to));
    if let Some(i) = own.filter(|&i| file[i].spent) {
        let line = &mut file[i];
        (line.key, line.code, line.words, line.spent) = (key, code, held.words, false);
        line.write();
        return;
    }
    let after = own.or_else(|| file.iter().rposition(|l| l.section == held.section && !l.key.is_empty())).or_else(|| file.iter().position(|l| l.section == held.section));
    let Some(after) = after else { return };
    let id = file.iter().map(|l| l.id).max().unwrap_or(0) + 1;
    let mut line = Line { id, section: held.section.into(), text: String::new(), end: file[after].end.clone(), key, code, words: held.words, spent: false };
    line.write();
    if line.end.is_empty() {
        file[after].end = if file[0].end == "\r\n" { "\r\n".into() } else { "\n".into() };
    }
    file.insert(after + 1, line);
}

/// `key:OLD` of a word (in `[options]` the key alone) with the new key of the row it stands for; None where that stays.
/// Of two rows on one key, `line` (its key) says which: each has its own as the file comes.
fn followed(section: &str, line: &str, word: &str, had: &[(&'static Def, u16)], moves: &[Move]) -> Option<String> {
    let at = if section == "options" { 0 } else { word.find("key:")? + 4 };
    let old = code(&word[at..])?;
    let its = |def: &Def| code(line).is_none_or(|at| is_for(def, old, at, word));
    let rows: Vec<_> = had.iter().filter(|(def, key)| *key == old && before(section, def.follows[0]) && its(def)).map(|s| s.0).collect();
    let row = rows.iter().find(|def| def.follows[1..].contains(&line)).or(rows.first())?;
    moves.iter().find(|m| m.def.id == row.id).map(|m| format!("{}{}", &word[..at], name(m.to)))
}

#[derive(Deserialize)]
pub struct Change {
    pub id: String,
    pub key: String,
    /// The key stands for the row's own and is not to any more; the row stays on its own.
    #[serde(default)]
    pub drop: bool,
}

/// The file with the rows on their new keys, all at once, so that two can take each other's.
fn changed(text: &str, changes: &[Change]) -> Result<String, String> {
    let (was, mut file) = (parse(text), parse(text));
    let (mut moves, mut back) = (Vec::new(), Vec::new());
    for c in changes {
        let def = DEFS.iter().find(|d| d.id == c.id).ok_or_else(|| format!("unknown key: {}", c.id))?;
        let from = now(def, &file);
        if c.drop {
            let (Some(key), Some(own), Some(at)) = (code(&c.key), from, def.follows.first()) else { continue };
            for line in file.iter_mut().filter(|l| l.code == Some(key) && before(&l.section, at)) {
                let had = line.words.len();
                line.words.retain(|w| !stands(def, own, Some(key), w));
                if line.words.len() < had {
                    if line.words.is_empty() {
                        line.spend();
                    } else {
                        line.write();
                    }
                }
            }
            continue;
        }
        let to = code(&c.key).filter(|&to| takes(def, to)).ok_or_else(|| format!("{}: {}", c.id, c.key))?;
        if !file.iter().any(|l| l.section == def.places[0].0) {
            return Err(format!("truekeys.ini: [{}]", def.places[0].0));
        }
        if from != Some(to) {
            moves.push(Move { def, from, to, places: places(def, &file) });
        }
        if code(def.key) == Some(to) {
            back.push(def);
        }
    }
    // Where a row's key is kept free, it is so on the one it has in the end; another row may have taken that line.
    let mut free = Vec::new();
    for def in DEFS {
        let key = now(def, &file);
        for &(section, _) in def.places.iter().filter(|p| p.1.is_empty()) {
            if key.map_or(moves.iter().any(|m| m.def.id == def.id), |key| !lines(&file, section, key).is_empty()) {
                free.push((def, section));
            }
        }
    }
    let pressed = DEFS.iter().filter(|d| !d.follows.is_empty() && d.places[0].0 == "native");
    let had: Vec<(&'static Def, u16)> = pressed.filter_map(|d| Some((d, now(d, &file).or_else(|| code(d.key))?))).collect();
    let (mut held, mut left) = (Vec::new(), Vec::new());
    for m in &moves {
        for &(front, behind) in BEHIND {
            let Some(from) = m.from else { break };
            let mut words = passes(m.def, &m.places, &file, front, behind, from);
            // (Nor does another row lose the same word where it is in a line of its own.)
            let others = DEFS.iter().filter(|d| !words.is_empty() && d.id != m.def.id && now(d, &file) == Some(from));
            let theirs: Vec<String> = others.flat_map(|d| places(d, &file)).filter(|p| p.0 == front).flat_map(|p| p.1).collect();
            words.retain(|w| !theirs.iter().any(|t| same(t, w)));
            // (A key that stands for the row there goes on doing so.)
            let own = m.def.follows.first() == Some(&front) && m.def.follows[1..].iter().any(|k| code(k) == Some(from));
            let line = lines(&file, front, from).pop().filter(|_| !own);
            let gave = line.is_some_and(|i| !file[i].give(&mut words).is_empty());
            if let Some(i) = line.filter(|_| gave) {
                file[i].write();
            }
            if gave || m.places.iter().any(|p| p.0 == front) {
                left.push((front, from));
            }
        }
        for &(section, ref words) in &m.places {
            match m.from {
                Some(from) => held.extend(take(&mut file, section, from, words).into_iter().map(|(id, words)| Held { section, from: Some(id), to: m.to, words })),
                // Without a key, it gets the words that the file comes with.
                None if !words.is_empty() => held.push(Held { section, from: None, to: m.to, words: words.clone() }),
                None => {}
            }
        }
    }
    for line in file.iter_mut().filter(|l| !l.spent && (l.section != "options" || l.key == "aim_key")) {
        let words: Vec<_> = line.words.iter().map(|w| followed(&line.section, &line.key, w, &had, &moves).unwrap_or_else(|| w.clone())).collect();
        if words != line.words {
            line.words = words;
            line.write();
        }
    }
    for h in &mut held {
        for word in &mut h.words {
            if let Some(now) = followed(h.section, "", word, &had, &moves) {
                *word = now;
            }
        }
    }
    for h in held {
        put(&mut file, h);
    }
    for (def, section) in free {
        if let Some(to) = now(def, &file).filter(|&key| lines(&file, section, key).is_empty()) {
            put(&mut file, Held { section, from: None, to, words: Vec::new() });
        }
    }
    // A row that is back on the key it came with has those that stood for it again.
    for def in back {
        let (Some(key), Some(&section)) = (code(def.key), def.follows.first()) else { continue };
        for to in def.follows[1..].iter().filter_map(|k| code(k)) {
            if !lines(&file, section, to).iter().any(|&i| file[i].words.iter().any(|w| stands(def, key, Some(to), w))) {
                let word = if def.places[0].0 == "native" { format!("key:{}", def.key) } else { def.places[0].1.to_string() };
                put(&mut file, Held { section, from: None, to, words: vec![word] });
            }
        }
    }
    clear(&was, &mut file, &moves, &left);
    // The comment of a line that is gone stays.
    for line in file.iter_mut().filter(|l| l.spent) {
        line.text = line.text.find('#').map_or_else(String::new, |at| line.text[at..].to_string());
    }
    Ok(file.iter().filter(|l| !l.spent || !l.text.is_empty()).map(|l| format!("{}{}", l.text, l.end)).collect())
}

/// Sees to it that what worked goes on working: a line keeps its key from every section behind its own ([`BEHIND`]), so
/// it has to say itself what is to get past it. `left`: the sections and keys that the rows of `moves` had something in.
fn clear(was: &[Line], file: &mut [Line], moves: &[Move], left: &[(&'static str, u16)]) {
    // The rows that moved, and those that something is in the way of now.
    let stuck: Vec<(&str, &str)> = DEFS.iter().flat_map(|def| missing(def, was).into_iter().map(move |m| (def.id, m.1))).collect();
    for def in DEFS {
        let moved = moves.iter().any(|m| m.def.id == def.id);
        for (i, front, words) in missing(def, file) {
            if moved || !stuck.contains(&(def.id, front)) {
                file[i].words.extend(words);
                file[i].write();
            }
        }
    }
    let on: Vec<(&Def, Option<u16>)> = DEFS.iter().map(|def| (def, now(def, file))).collect();
    // What is on no row, where a section did not name the key before.
    for &(front, behind) in BEHIND {
        for i in 0..file.len() {
            let Some(key) = file[i].code.filter(|&key| file[i].section == front && lines(was, front, key).is_empty()) else { continue };
            let Some(from) = behind.iter().find_map(|s| lines(file, s, key).pop()) else { continue };
            let rows: Vec<String> = on.iter().filter(|r| r.1 == Some(key)).flat_map(|r| places(r.0, file)).flat_map(|p| p.1).collect();
            let more: Vec<String> = file[from].words.iter().filter(|w| !rows.iter().chain(&file[i].words).any(|had| same(had, w))).cloned().collect();
            if !more.is_empty() {
                file[i].words.extend(more);
                file[i].write();
            }
        }
    }
    // A line that only repeats what is behind it, now that the row it was for is gone, goes too.
    for &(front, key) in left {
        let Some(i) = lines(file, front, key).pop().filter(|&i| !file[i].words.is_empty()) else { continue };
        let own = on.iter().any(|r| r.1 == Some(key) && r.0.places.iter().any(|p| p.0 == front));
        let behind = BEHIND.iter().find(|b| b.0 == front).and_then(|b| b.1.iter().find_map(|s| lines(file, s, key).pop()));
        if !own && behind.is_some_and(|b| file[i].words.iter().all(|w| file[b].words.iter().any(|had| same(had, w)))) {
            file[i].spend();
        }
    }
    // Native takes a horn that is alone on G for a file from before that key greeted at the wheel too, and would have it
    // greet there again.
    if moves.iter().any(|m| matches!(m.def.id, "greet" | "horn")) {
        for i in lines(file, "vehicle", u16::from(b'G')) {
            let word = if file[i].words.len() == 1 { "VEH_HORN*1" } else { "VEH_HORN" };
            if let Some(n) = file[i].words.iter().position(|w| same(w, "VEH_HORN") && w != word) {
                file[i].words[n] = word.to_string();
                file[i].write();
            }
        }
    }
}

/// A row as the page has it.
#[derive(Serialize, Debug)]
pub struct Row {
    pub id: &'static str,
    pub group: &'static str,
    pub uses: &'static [&'static str],
    /// "": none has it.
    pub key: String,
    pub stock: &'static str,
    /// Other keys that stand for that one, and where they do.
    pub also: Vec<String>,
    pub at: &'static [&'static str],
    /// One that stands for it as the file comes does not.
    pub lost: bool,
    pub wheel: bool,
}

/// A key that can be chosen.
#[derive(Serialize, Debug)]
pub struct Key {
    pub code: u16,
    pub name: String,
    pub sign: String,
}

#[derive(Serialize, Debug)]
pub struct View {
    pub path: String,
    /// Native has not written it yet. It is not made here: the first one takes what the player had from before.
    pub missing: bool,
    /// The file as it was before the last change of this window is there: [`undo`] puts it back.
    pub undo: bool,
    pub rows: Vec<Row>,
    /// The keys with something more that is on no row, by where it counts.
    pub other: BTreeMap<&'static str, BTreeSet<String>>,
    pub keys: Vec<Key>,
}

/// Where the lines of a section count.
fn uses_of(section: &str) -> &'static [&'static str] {
    match section {
        "foot" | "aim" | "melee" => FOOT,
        "vehicle" | "car" | "motorbike" | "bicycle" | "boat" | "heli" | "plane" | "passenger" => DRIVE,
        "common" => BOTH,
        "menu" | "map" => MENU,
        _ => &[],
    }
}

/// Where an action of the game's own counts, by its name; the weapon wheel is a thing apart, with the keys it has while it is open.
fn uses_of_action(action: &str) -> &'static [&'static str] {
    let any = |starts: &[&str]| starts.iter().any(|s| action.starts_with(s));
    if any(&["HUD_QUICK_SELECT_", "RADIAL_MENU_"]) {
        &[]
    } else if any(&["VEH_", "VEHICLE_", "INTERACT_LOCKON_VEH"]) {
        DRIVE
    } else if any(&["FRONTEND_", "GAME_MENU_", "MAP_", "SHOP_", "FEED_", "POI_", "DOCUMENT_", "HUD_", "PHONE_NOTIFICATION_"]) {
        MENU
    } else {
        FOOT
    }
}

fn seen(text: &str) -> (Vec<Row>, BTreeMap<&'static str, BTreeSet<String>>) {
    let file = parse(text);
    let mut rows = Vec::new();
    // What is left of each line once the rows have had theirs.
    let mut left: Vec<Vec<&str>> = file.iter().map(|l| l.words.iter().map(String::as_str).collect()).collect();
    for def in DEFS {
        let places = places(def, &file);
        let key = now(def, &file);
        let mut also = Vec::new();
        if let Some(key) = key {
            let mut its = Vec::new();
            for (section, words) in &places {
                its.extend(lines(&file, section, key).into_iter().map(|i| (i, words.clone())));
            }
            for &(front, behind) in BEHIND {
                its.extend(lines(&file, front, key).pop().map(|i| (i, passes(def, &places, &file, front, behind, key))));
            }
            for (i, words) in its {
                for word in &words {
                    if let Some(n) = left[i].iter().position(|w| same(w, word)) {
                        left[i].remove(n);
                    }
                }
            }
            let for_it = |l: &&Line| def.follows.first() == Some(&l.section.as_str()) && l.code != Some(key) && l.words.iter().any(|w| stands(def, key, l.code, w));
            also = file.iter().filter(for_it).filter_map(|l| l.code).map(name).collect();
        }
        let of = def.follows.first().copied().unwrap_or_default();
        let gone = |k: &&str| code(k).is_some_and(|c| Some(c) != key && !also.contains(&name(c)));
        let lost = file.iter().any(|l| l.section == of) && def.follows.iter().skip(1).any(gone);
        rows.push(Row { id: def.id, group: def.group, uses: def.uses, key: key.map_or_else(String::new, name), stock: def.key, also, at: uses_of(of), lost, wheel: takes(def, WHEEL) });
    }
    let mut other: BTreeMap<&'static str, BTreeSet<String>> = BTreeMap::new();
    for (i, line) in file.iter().enumerate() {
        for word in &left[i] {
            let (key, uses) = match line.section.as_str() {
                // The key of the pressure of the triggers.
                "options" if line.key == "pressure_key" => (code(word), BOTH),
                "native" => (line.code, uses_of_action(word)),
                section => (line.code, uses_of(section)),
            };
            // (A line that presses its own key adds nothing.)
            let itself = word.strip_prefix("key:").is_some_and(|k| code(k) == line.code);
            for &at in uses {
                if let Some(key) = key.filter(|c| !itself && !(F13..=F24).contains(c)) {
                    other.entry(at).or_default().insert(name(key));
                }
            }
        }
    }
    (rows, other)
}

fn path(home: &Home) -> PathBuf {
    native::native_home(home).join("truekeys.ini")
}

fn kept(path: &Path) -> PathBuf {
    path.with_extension("ini.before")
}

/// The file; None where there is none. One that cannot be read is an error, so that it is not written over.
fn read(path: &Path) -> Result<Option<String>, String> {
    match std::fs::read_to_string(path) {
        Ok(text) => Ok(Some(text)),
        Err(e) if e.kind() == std::io::ErrorKind::NotFound => Ok(None),
        Err(e) => Err(format!("{}: {e}", path.display())),
    }
}

pub fn view(home: &Home) -> Result<View, String> {
    let path = path(home);
    let text = read(&path)?;
    let (rows, other) = text.as_deref().map(seen).unwrap_or_default();
    let codes = (1..WHEEL).filter(|&c| c != 0x1B && !(F1..=F24).contains(&c));
    let keys = codes.map(|c| Key { code: c, name: name(c), sign: sign(c) }).filter(|k| !k.name.is_empty()).collect();
    Ok(View { path: path.display().to_string(), missing: text.is_none(), undo: text.is_some() && kept(&path).is_file(), rows, other, keys })
}

/// Puts rows on their new keys. Native may be open: it reads the file again by itself.
pub fn change(home: &Home, changes: &[Change]) -> Result<View, String> {
    let path = path(home);
    let before = read(&path)?.ok_or_else(|| format!("{}: ?", path.display()))?;
    let after = changed(&before, changes)?;
    if after != before {
        home::write_atomic(&kept(&path), before.as_bytes())?;
        home::write_atomic(&path, after.as_bytes())?;
    }
    view(home)
}

/// The keys that `was` has with the mouse as `now` has it: the game's own menu writes how fast it turns and the like into
/// the same file.
fn undone(was: &str, now: &str) -> String {
    let mut mouse: Vec<Line> = parse(now).into_iter().filter(|l| l.section == "mouse").collect();
    let mut file = Vec::new();
    for line in parse(was) {
        if line.section == "mouse" {
            file.append(&mut mouse);
        } else {
            file.push(line);
        }
    }
    file.append(&mut mouse);
    let last = file.len().saturating_sub(1);
    for line in file.iter_mut().take(last).filter(|l| l.end.is_empty()) {
        line.end = "\n".into();
    }
    file.iter().map(|l| format!("{}{}", l.text, l.end)).collect()
}

/// The keys of the file and of its copy change places: what was undone can be had again the same way.
pub fn undo(home: &Home) -> Result<View, String> {
    let path = path(home);
    let (Some(now), Some(was)) = (read(&path)?, read(&kept(&path))?) else { return Err("settings_no_undo".into()) };
    home::write_atomic(&path, undone(&was, &now).as_bytes())?;
    if let Err(e) = home::write_atomic(&kept(&path), now.as_bytes()) {
        let _ = home::write_atomic(&path, now.as_bytes());
        return Err(e);
    }
    view(home)
}

#[cfg(test)]
mod tests {
    use super::*;

    /// A few lines of the file as it comes, with what a player may have put in it.
    const FILE: &str = "\u{feff}# keys\r\n[options]\r\naim_key = Mouse2   # aims\r\ntap_ms = 120\r\npressure_key = LAlt\r\n\r\n[mouse]\r\nsensitivity = 1\r\n\r\n[native]\r\nSpace = JUMP\r\nLCtrl = DUCK DIVE   # DIVE: swimming\r\nQ = COVER\r\nR = RELOAD MELEE_FIRE MELEE_GRAPPLE\r\nTab = OPEN_WHEEL_MENU ID_34B\r\nC = LOOK_BEHIND\r\nMouse2 = AIM INTERACT_LOCKON MELEE_STRAFE\r\nSpace = FRONTEND_ACCEPT\r\nTab = PREV_CAMERA TOGGLE_HOLSTER\r\nSpace = DIVE_ASCEND CONTEXT_A\r\nJ = JUMP   # mine: the first one wins\r\nthis is no line of a key\r\n\r\n[common]\r\nTab = key:F13\r\nV = key:F20   # camera\r\n\r\n[foot]\r\nX = tap:key:Tab   # put away\r\nMouse3 = key:C\r\nR = key:F23 key:F24\r\nSpace = hold:key:F24\r\n\r\n[aim : -]\r\nV = key:F19\r\nX = key:F16\r\n\r\n[vehicle]\r\nA = @STEER_LEFT\r\nD = @STEER_RIGHT\r\nW = LOCKPICK_LEFT_UD*-1 VEH_ACCELERATE*level VEH_CAR_ACCELERATE*level\r\nComma = tap(0-650):key:F15 tap(350-470):HUD_QUICK_SELECT_AUDIO_SELECTION_PREV\r\n\r\n[heli : vehicle]\r\nA =\r\nNum4 = @ROLL_LEFT\r\n\r\n[menu : -]\r\nEnter = key:Space   # accept\r\nMouse1 = key:Space\r\n";

    fn to(rows: &[(&str, &str)]) -> Vec<Change> {
        rows.iter().map(|&(id, key)| Change { id: id.into(), key: key.into(), drop: false }).collect()
    }
    fn key(text: &str, id: &str) -> String {
        seen(text).0.into_iter().find(|r| r.id == id).unwrap().key
    }
    /// What each key does, whatever the order of the lines and their comments.
    fn does(text: &str) -> BTreeSet<(String, Option<u16>, Vec<String>)> {
        let mut all: BTreeMap<(String, Option<u16>), Vec<String>> = BTreeMap::new();
        for l in parse(text).into_iter().filter(|l| !l.key.is_empty()) {
            all.entry((l.section, l.code)).or_default().extend(l.words);
        }
        all.into_iter()
            .map(|((section, code), mut words)| {
                words.sort();
                (section, code, words)
            })
            .collect()
    }
    /// What each key does with each section in front, by the order in which Native asks them.
    fn acts(text: &str) -> BTreeMap<(&'static str, u16), Vec<String>> {
        const NONE: &[&str] = &[];
        let file = parse(text);
        let mut all = BTreeMap::new();
        for (front, behind) in BEHIND.iter().copied().chain([("common", NONE), ("menu", NONE), ("native", NONE)]) {
            for (key, _) in keys() {
                let asked = [&[front][..], behind].concat();
                let said = asked.iter().map(|s| lines(&file, s, key)).find(|l| !l.is_empty()).unwrap_or_default();
                let mut words: Vec<String> = said.iter().flat_map(|&i| &file[i].words).map(|w| w.trim_end_matches("*1").to_string()).collect();
                words.sort();
                if !words.is_empty() {
                    all.insert((front, key), words);
                }
            }
        }
        all
    }
    /// Each row on each of `to`: it gets there, no other moves or has a line in its way, and all is as it was with it back.
    fn goes_and_comes_back(file: &str, to: &[&str]) {
        let keys_of = |text: &str| seen(text).0.into_iter().map(|r| (r.id, r.key)).collect::<BTreeMap<_, _>>();
        let free = |text: &str| {
            let file = parse(text);
            DEFS.iter().all(|def| missing(def, &file).is_empty())
        };
        let (had, does) = (keys_of(file), acts(file));
        assert!(free(file));
        let row = |def: &Def| {
            for &key in to.iter().filter(|k| code(k).is_some_and(|c| takes(def, c))) {
                let away = changed(file, &self::to(&[(def.id, key)])).unwrap();
                let mut want = had.clone();
                want.insert(def.id, key.to_string());
                assert!(keys_of(&away) == want && free(&away), "{}: {key}", def.id);
                assert!(acts(&changed(&away, &self::to(&[(def.id, had[def.id].as_str())])).unwrap()) == does, "{}: {key}", def.id);
            }
        };
        // (All at once: with the whole file, one after another takes many minutes.)
        std::thread::scope(|all| {
            for def in DEFS.iter().filter(|d| !had[d.id].is_empty()) {
                all.spawn(|| row(def));
            }
        });
    }

    #[test]
    fn a_key_moves_in_all_its_lines_and_the_rest_stays() {
        let now = changed(FILE, &to(&[("wheel", "Mouse4"), ("aim", "F")])).unwrap();
        let mut want = FILE.to_string();
        for (was, is) in [
            ("aim_key = Mouse2 ", "aim_key = F "),
            ("Tab = OPEN_WHEEL_MENU ID_34B", "Mouse4 = OPEN_WHEEL_MENU ID_34B"),
            ("Mouse2 = AIM", "F = AIM"),
            ("Tab = PREV_CAMERA TOGGLE_HOLSTER", "Tab = PREV_CAMERA\r\nMouse4 = TOGGLE_HOLSTER"),
            ("Tab = key:F13", "Mouse4 = key:F13"),
            ("X = tap:key:Tab ", "X = tap:key:Mouse4 "),
        ] {
            assert!(want.contains(was), "{was}");
            want = want.replacen(was, is, 1);
        }
        assert_eq!(now, want);
        assert_eq!([key(&now, "wheel"), key(&now, "aim"), key(&now, "holster")], ["Mouse4", "F", "X"]);
        // The key that stands for another follows it, and its comment and the times tuned by hand go with a line.
        let now = changed(FILE, &to(&[("behind", "K"), ("crouch", "Mouse5"), ("station_prev", "Num1")])).unwrap();
        for line in ["K = LOOK_BEHIND\r\n", "Mouse3 = key:K\r\n", "Mouse5 = DUCK DIVE   # DIVE: swimming\r\n", "Num1 = tap(0-650):key:F15 tap(350-470):HUD"] {
            assert!(now.contains(line), "{line}: {now}");
        }
        assert!(now.starts_with("\u{feff}# keys\r\n") && now.contains("\r\nthis is no line of a key\r\n"));
        // The key that stood for it can be its own.
        let own = changed(FILE, &to(&[("behind", "Mouse3")])).unwrap();
        assert!(seen(&own).0.iter().any(|r| r.id == "behind" && r.key == "Mouse3" && r.also.is_empty()));
        assert_eq!(does(&changed(&own, &to(&[("behind", "C")])).unwrap()), does(FILE));
    }

    #[test]
    fn two_rows_can_share_a_key_take_each_others_and_come_back() {
        // X puts the weapon away on foot and changes the shoulder while aiming; the view is in a section of its own.
        let shared = changed(FILE, &to(&[("melee", "X")])).unwrap();
        assert!(shared.contains("X = tap:key:Tab key:F23 key:F24   # put away\r\n") && shared.contains("R = RELOAD\r\nX = MELEE_FIRE MELEE_GRAPPLE\r\n"), "{shared}");
        assert_eq!(does(&changed(&shared, &to(&[("melee", "R")])).unwrap()), does(FILE));
        let swapped = changed(FILE, &to(&[("jump", "C"), ("behind", "Space")])).unwrap();
        assert_eq!([key(&swapped, "jump"), key(&swapped, "behind")], ["C", "Space"]);
        assert!(swapped.contains("Mouse3 = key:Space\r\n") && swapped.contains("Enter = key:Space   # accept\r\n"), "{swapped}");
        assert_eq!(does(&changed(&swapped, &to(&[("jump", "Space"), ("behind", "C")])).unwrap()), does(FILE));
        // Two that go to one key are in its one line: in a section the last line of a key is the one that counts.
        let both = changed(FILE, &to(&[("holster", "B"), ("melee", "B")])).unwrap();
        assert_eq!([key(&both, "holster"), key(&both, "melee")], ["B", "B"], "{both}");
        // Every row goes to a free key and back.
        for def in DEFS.iter().filter(|d| !key(FILE, d.id).is_empty()) {
            let away = changed(FILE, &to(&[(def.id, "Num9")])).unwrap();
            assert_eq!(key(&away, def.id), "Num9", "{}", def.id);
            assert_eq!(does(&changed(&away, &to(&[(def.id, key(FILE, def.id).as_str())])).unwrap()), does(FILE), "{}", def.id);
        }
    }

    #[test]
    fn a_key_is_kept_free_where_it_was_and_a_row_without_one_gets_its_words() {
        // In a helicopter the wheel's key does nothing of the car's, on whichever key it is.
        let away = changed(FILE, &to(&[("steer_left", "K")])).unwrap();
        assert!(away.contains("[heli : vehicle]\r\nK =\r\nNum4 = @ROLL_LEFT\r\n"), "{away}");
        let onto = changed(FILE, &to(&[("steer_left", "Num4")])).unwrap();
        assert!(onto.contains("[heli : vehicle]\r\nNum4 = @ROLL_LEFT\r\n"), "{onto}");
        assert_eq!(does(&changed(&onto, &to(&[("steer_left", "A")])).unwrap()), does(FILE));
        let none = FILE.replace("Q = COVER\r\n", "");
        assert_eq!(key(&none, "cover"), "");
        assert_eq!(key(&changed(&none, &to(&[("cover", "Q")])).unwrap(), "cover"), "Q");
        // A file without the part it goes in is not guessed at.
        assert!(changed("[foot]\n", &to(&[("cover", "Q")])).is_err());
    }

    /// Parts for one vehicle, the fists and the aim, with lines on the keys of those behind them.
    const PARTS: &str = "[native]\nMouse1 = ATTACK\nC = LOOK_BEHIND\nG = VEH_HORN\nR = FRONTEND_X\n[common]\nV = key:F20\n[foot]\n1 = weapon:1\nMouse3 = key:C   # as C\nG = INTERACT_LOCKON_POS INTERACT_POS\n[aim : -]\nV = key:F19\n[melee : foot]\nMouse1 = key:F23 key:F24\n[vehicle]\nQ = toggle:key:F15 toggle:layer:radio\nG = VEH_HORN INTERACT_LOCKON_POS INTERACT_POS\n[heli : vehicle]\nLCtrl =\n[bicycle : vehicle]\nQ = VEH_PUSHBIKE_REAR_BRAKE\n[passenger : vehicle]\nG = INTERACT_LOCKON_POS INTERACT_POS\n[radio : -]\nTab = HUD_QUICK_SELECT_TOGGLE_STATS\n[menu : -]\nQ = key:F13\n[map : menu]\nMouse4 = key:F13\nMouse3 = key:R\nMouse1 = MAP_MARK\n";

    #[test]
    fn a_line_nearer_than_the_row_lets_it_through() {
        for (id, key, line) in [
            ("view", "1", "[foot]\n1 = weapon:1 key:F20\n"),
            ("weapon_1", "Mouse1", "[melee : foot]\nMouse1 = key:F23 key:F24 weapon:1\n"),
            // An empty line is in the way too; and what opens the radio's menu closes it.
            ("radio", "LCtrl", "[heli : vehicle]\nLCtrl = toggle:key:F15 toggle:layer:radio\n"),
            ("radio", "Tab", "[radio : -]\nTab = HUD_QUICK_SELECT_TOGGLE_STATS toggle:key:F15 toggle:layer:radio\n"),
            // The view gives way to the sight on V alone.
            ("sight", "1", "[aim : -]\n1 = key:F19 weapon:1\n"),
            // The game does not see a button of the mouse that the map has a line for: the line presses it.
            ("menu_option", "Mouse1", "\nMouse3 = key:Mouse1\nMouse1 = MAP_MARK key:Mouse1\n"),
            // On G alone, Native would take the horn for that of an old file and have it greet.
            ("greet", "T", "\nG = VEH_HORN*1\nT = INTERACT_LOCKON_POS INTERACT_POS\n"),
        ] {
            let now = changed(PARTS, &to(&[(id, key)])).unwrap();
            assert!(now.contains(line), "{id}: {key}: {now}");
        }
        goes_and_comes_back(PARTS, &["1", "C", "G", "T", "V", "Tab", "LCtrl", "Mouse1", "Mouse2", "Mouse3", "Num9"]);
    }

    /// The same with the whole file: `SUSPECT_TEST_TRUEKEYS` is Native's own (`truekeys/config/truekeys.ini`).
    #[test]
    #[ignore]
    fn every_row_goes_to_every_key_of_the_real_file() {
        let file = std::fs::read_to_string(std::env::var("SUSPECT_TEST_TRUEKEYS").unwrap()).unwrap();
        for row in seen(&file).0 {
            assert!(row.key == row.stock && !row.lost, "{row:?}");
        }
        goes_and_comes_back(&file, &DEFS.iter().map(|d| d.key).collect::<BTreeSet<_>>().into_iter().collect::<Vec<_>>());
    }

    #[test]
    fn a_key_that_stands_for_another_can_be_let_go_and_comes_back() {
        let behind = |text: &str| seen(text).0.into_iter().find(|r| r.id == "behind").unwrap();
        assert!(behind(PARTS).also == ["Mouse3"] && !behind(PARTS).lost);
        let drop = |id: &str| Change { id: id.into(), key: "Mouse3".into(), drop: true };
        let mut changes = to(&[("weapon_1", "Mouse3")]);
        changes.push(drop("behind"));
        let now = changed(PARTS, &changes).unwrap();
        assert!(now.contains("\nMouse3 = weapon:1\n") && now.contains("\n# as C\n") && now.contains("C = LOOK_BEHIND\n"), "{now}");
        assert!(behind(&now).key == "C" && behind(&now).also.is_empty() && behind(&now).lost);
        let back = changed(&now, &to(&[("behind", "C"), ("weapon_1", "1")])).unwrap();
        assert!(!behind(&back).lost && acts(&back) == acts(PARTS), "{back}");
    }

    /// Shift leans a motorbike beside the row's own key, and goes on doing so once the row has been on Shift itself.
    #[test]
    fn the_keys_that_lean_a_motorbike_stay_with_it() {
        const BIKE: &str = "[native]\nLShift = SPRINT\n[vehicle]\nNum8 = @LEAN_FORWARD\nNum5 = @LEAN_BACK\n[motorbike : vehicle]\nLShift = @LEAN_FORWARD\nLCtrl = @LEAN_BACK\n";
        let lean = |text: &str| seen(text).0.into_iter().find(|r| r.id == "lean_forward").unwrap();
        assert!(lean(BIKE).also == ["LShift"] && !lean(BIKE).lost);
        let away = changed(BIKE, &to(&[("lean_forward", "LShift")])).unwrap();
        assert!(lean(&away).key == "LShift" && !lean(&away).lost, "{away}");
        assert_eq!(acts(&changed(&away, &to(&[("lean_forward", "Num8")])).unwrap()), acts(BIKE));
        // A file from before those lines gets them with the row's arrow.
        let old = BIKE.replace("LShift = @LEAN_FORWARD\n", "");
        assert!(lean(&old).lost);
        assert_eq!(acts(&changed(&old, &to(&[("lean_forward", "Num8")])).unwrap()), acts(BIKE));
    }

    #[test]
    fn only_a_key_that_works_is_taken() {
        for (id, key) in [("jump", "F5"), ("jump", "F13"), ("jump", "Esc"), ("jump", "WheelUp"), ("jump", "Nothing"), ("jump", ""), ("other", "J")] {
            assert!(changed(FILE, &to(&[("cover", "J"), (id, key)])).is_err(), "{id}: {key}");
        }
        for (def, places) in DEFS.iter().map(|d| (d, d.places)) {
            assert!(code(def.key).is_some_and(|c| takes(def, c)) && !places[0].1.is_empty(), "{}", def.id);
            assert_eq!(takes(def, WHEEL), def.id.contains("weapon_"), "{}", def.id);
        }
        let (rows, other) = seen(FILE);
        assert_eq!(rows.iter().find(|r| r.id == "menu_accept").unwrap().also, ["Enter", "Mouse1"]);
        // LAlt is the pressure's, and Space has actions that are on no row.
        assert!(other["foot"].contains("LAlt") && other["foot"].contains("Space") && !other["foot"].contains("Q"), "{other:?}");
    }

    #[test]
    fn the_file_before_a_change_is_kept_and_comes_back() {
        let s = crate::home::scratch::Scratch::new("native-keys");
        let at = path(&s.0);
        let seen = view(&s.0).unwrap();
        assert!(seen.missing && !seen.undo && seen.rows.is_empty() && change(&s.0, &to(&[("cover", "J")])).is_err() && !at.exists());
        std::fs::create_dir_all(at.parent().unwrap()).unwrap();
        std::fs::write(&at, FILE).unwrap();
        assert!(change(&s.0, &to(&[("cover", "F5")])).is_err() && !kept(&at).exists());
        assert!(!change(&s.0, &to(&[("cover", "Q")])).unwrap().undo, "nothing changed");
        assert!(change(&s.0, &to(&[("cover", "J")])).unwrap().undo);
        assert_eq!(std::fs::read_to_string(kept(&at)).unwrap(), FILE);
        // The game's own menu has changed the mouse since: it stays.
        let faster = |text: &str| text.replace("sensitivity = 1\r\n", "sensitivity = 2\r\n");
        std::fs::write(&at, faster(&std::fs::read_to_string(&at).unwrap())).unwrap();
        undo(&s.0).unwrap();
        assert_eq!(std::fs::read_to_string(&at).unwrap(), faster(FILE));
        assert_eq!(undone("[native]\nQ = COVER", "[mouse]\ninvert_y = 1\n[native]\nJ = COVER\n"), "[native]\nQ = COVER\n[mouse]\ninvert_y = 1\n");
        // And once more: the change again.
        let again = undo(&s.0).unwrap();
        assert_eq!(again.rows.iter().find(|r| r.id == "cover").unwrap().key, "J");
    }
}
