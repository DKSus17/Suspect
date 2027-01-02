// SPDX-License-Identifier: GPL-3.0-or-later
//! The keys of the 1.x engines (`data\bindings.ini`) as those of `suspect.toml`. The earlier file is only read.
//!
//! 1.x named its keys by pad button and, with `AutoPadLayout`, moved four of them to match the control setting of
//! the game. These engines send each key to one button: a file that relied on it comes over only when the player
//! says which setting the game has.

use crate::home::Home;
use crate::settings::{self, KEYS};
use serde::{Deserialize, Serialize};
use std::collections::BTreeMap;
use suspect_settings_core::toml::{UnifiedDoc, UnifiedValue};

/// 1.x's own keys, for a file without any and to know if a file has others.
const STOCK: &str = "Horn = N\nHandbrake = Space\nHeadlights = H\nQuickThrow = G\nSwitchShoulder = X\nDive = Ctrl\nVehicleAim = Mouse2\nAircraftYawLeft = Q\nAircraftYawRight = E\nAircraftPitchForward = Shift\nAircraftPitchBack = Ctrl\nAircraftGear = G\nFocus = CapsLock, Mouse4\nRightStickMouse = Alt\nMoveUp = W\nMoveDown = S\nMoveLeft = A\nMoveRight = D\nSprint = none\nRT = Mouse1\nLT = Mouse2\nA = Shift, Enter\nB = R, Backspace\nX = Space, X\nY = F\nLB = Tab\nRB = Q, Mouse5\nLS = Ctrl\nRS = C, Mouse3\nMenu = Esc\nView = V\nDpadUp = Up\nDpadDown = Down\nDpadLeft = Left\nDpadRight = E, Right\nLookUp = I\nLookDown = K\nLookLeft = J\nLookRight = L\n";
/// A file of keys is a page or two.
const MOST: u64 = 256 << 10;

/// 1.x's name, the action here that is the same button, and the one 1.x moved it to with the game on Default.
const ACTIONS: &[(&str, &str, &str)] = &[
    ("A", "sprint", "crouch"),
    ("B", "reload", "jump"),
    ("X", "jump", "sprint"),
    ("LS", "crouch", "reload"),
    ("Y", "enter_vehicle", "enter_vehicle"),
    ("LB", "weapon_wheel", "weapon_wheel"),
    ("RB", "cover", "cover"),
    ("RS", "look_behind", "look_behind"),
    ("Menu", "menu", "menu"),
    ("View", "view", "view"),
    ("DpadUp", "dpad_up", "dpad_up"),
    ("DpadDown", "dpad_down", "dpad_down"),
    ("DpadLeft", "dpad_left", "dpad_left"),
    ("DpadRight", "dpad_right", "dpad_right"),
    ("RT", "shoot_key", "shoot_key"),
    ("LT", "aim_key", "aim_key"),
    ("MoveUp", "move_up", "move_up"),
    ("MoveDown", "move_down", "move_down"),
    ("MoveLeft", "move_left", "move_left"),
    ("MoveRight", "move_right", "move_right"),
    ("Focus", "focus", "focus"),
    ("Horn", "horn", "horn"),
    ("Handbrake", "handbrake", "handbrake"),
    ("Headlights", "headlights", "headlights"),
    ("RightStickMouse", "right_stick_mouse", "right_stick_mouse"),
];
/// The key each action has here when the file says none.
const OWN: &[(&str, &str)] = &[
    ("sprint", "Shift"), ("reload", "R"), ("jump", "Space"), ("crouch", "Ctrl"), ("enter_vehicle", "F"), ("weapon_wheel", "Tab"), ("cover", "Q"), ("look_behind", "C"),
    ("menu", "Esc"), ("view", "V"), ("dpad_up", "Up"), ("dpad_down", "Down"), ("dpad_left", "Left"), ("dpad_right", "Right"), ("shoot_key", "X"), ("aim_key", "Z"),
    ("move_up", "W"), ("move_down", "S"), ("move_left", "A"), ("move_right", "D"), ("focus", "CapsLock"), ("handbrake", "Space"), ("right_stick_mouse", "Alt"),
    ("confirm", "Enter"), ("cancel", "Backspace"), ("interact", "E"), ("pause", "P"), ("map", "M"), ("partial_trigger", "N"),
];
/// Names of 1.x with no action of the same name here: `Sprint` and the aircraft's go where they did the same.
const REST: [&str; 14] = ["Sprint", "LookUp", "LookDown", "LookLeft", "LookRight", "QuickThrow", "SwitchShoulder", "Dive", "VehicleAim", "AircraftYawLeft", "AircraftYawRight", "AircraftPitchForward", "AircraftPitchBack", "AircraftGear"];
/// 1.x took one key for these: the last line, its first key.
const ONE_THERE: [&str; 11] = ["Horn", "Handbrake", "Headlights", "RightStickMouse", "QuickThrow", "SwitchShoulder", "Dive", "VehicleAim", "AircraftYawLeft", "AircraftYawRight", "AircraftGear"];
/// These engines take one key for these.
const ONE_HERE: [&str; 6] = ["RT", "LT", "MoveUp", "MoveDown", "MoveLeft", "MoveRight"];
const OTHER_NAMES: &[(&str, &str)] = &[("quick_throw", "QuickThrow"), ("switch_shoulder", "SwitchShoulder"), ("vehicle_aim", "VehicleAim"), ("aircraft_yaw_left", "AircraftYawLeft"), ("YawLeft", "AircraftYawLeft"), ("aircraft_yaw_right", "AircraftYawRight"), ("YawRight", "AircraftYawRight"), ("aircraft_gear", "AircraftGear"), ("LandingGear", "AircraftGear"), ("right_stick_mouse", "RightStickMouse")];
/// The mouse wheel as a key: these engines have none.
const WHEEL: [u8; 2] = [0x0E, 0x0F];
/// The names 1.x knew; the first one of a key is the one these engines write.
const NAMES: &[(&str, u8)] = &[
    ("Mouse1", 1), ("LMB", 1), ("LeftMouse", 1), ("Mouse2", 2), ("RMB", 2), ("RightMouse", 2), ("Mouse3", 4), ("MMB", 4), ("Mouse4", 5), ("XButton1", 5), ("MB4", 5), ("Mouse5", 6), ("XButton2", 6), ("MB5", 6),
    ("WheelUp", 0x0E), ("WheelDown", 0x0F), ("Backspace", 8), ("Back", 8), ("Bksp", 8), ("Tab", 9), ("Enter", 13), ("Return", 13),
    ("Shift", 0x10), ("LShift", 0xA0), ("Left_Shift", 0xA0), ("LeftShift", 0xA0), ("RShift", 0xA1), ("Right_Shift", 0xA1), ("RightShift", 0xA1),
    ("Ctrl", 0x11), ("Control", 0x11), ("LCtrl", 0xA2), ("LControl", 0xA2), ("Left_Ctrl", 0xA2), ("LeftCtrl", 0xA2), ("RCtrl", 0xA3), ("RControl", 0xA3), ("Right_Ctrl", 0xA3), ("RightCtrl", 0xA3),
    ("Alt", 0x12), ("Menu", 0x12), ("LAlt", 0xA4), ("LMenu", 0xA4), ("Left_Alt", 0xA4), ("LeftAlt", 0xA4), ("RAlt", 0xA5), ("RMenu", 0xA5), ("Right_Alt", 0xA5), ("RightAlt", 0xA5),
    ("CapsLock", 0x14), ("Caps", 0x14), ("Esc", 0x1B), ("Escape", 0x1B), ("Space", 0x20), ("Spacebar", 0x20), ("PageUp", 0x21), ("PgUp", 0x21), ("PageDown", 0x22), ("PgDn", 0x22), ("End", 0x23), ("Home", 0x24),
    ("Left", 0x25), ("Arrow_Left", 0x25), ("Up", 0x26), ("Arrow_Up", 0x26), ("Right", 0x27), ("Arrow_Right", 0x27), ("Down", 0x28), ("Arrow_Down", 0x28), ("Insert", 0x2D), ("Ins", 0x2D), ("Delete", 0x2E), ("Del", 0x2E),
    ("Semicolon", 0xBA), ("Equals", 0xBB), ("Plus", 0xBB), ("Comma", 0xBC), ("Minus", 0xBD), ("Period", 0xBE), ("Dot", 0xBE), ("Slash", 0xBF), ("Grave", 0xC0), ("Tilde", 0xC0), ("LBracket", 0xDB), ("Backslash", 0xDC), ("RBracket", 0xDD), ("Quote", 0xDE), ("Apostrophe", 0xDE),
];

/// The game's own control setting.
#[derive(Deserialize, Clone, Copy, Debug, PartialEq, Eq)]
#[serde(rename_all = "lowercase")]
pub enum Pad {
    Classic,
    Default,
}

/// An option brought over: 1.x's name, the option here and its word.
pub type Put = (&'static str, &'static str, String);

#[derive(Clone, Debug, Default)]
struct OldKeys {
    /// Only the names the file has, with no key for one left without.
    keys: BTreeMap<&'static str, Vec<u8>>,
    /// `AutoPadLayout`, if the file says it.
    moves: Option<bool>,
    driving: Option<bool>,
    invert_y: Option<bool>,
    look: Option<f64>,
    prompts: Option<&'static str>,
    /// The `Sprint` key pressed the left stick, not A.
    sprint_on_stick: bool,
}

/// What the window says of the earlier keys.
#[derive(Serialize, Debug)]
pub struct State {
    /// 1.x could use the file.
    pub read: bool,
    /// They depended on the game's control setting.
    pub follows: bool,
    /// All of them have a place here.
    pub whole: bool,
}

/// The key of a name, the wheel too.
pub(crate) fn key(token: &str) -> Option<u8> {
    let name = token.trim();
    let number = |text: &str| text.parse::<u8>().ok();
    let upper = name.to_ascii_uppercase();
    if let ([one], true) = (upper.as_bytes(), upper.chars().all(|c| c.is_ascii_alphanumeric())) {
        return Some(*one);
    }
    if let Some(hex) = upper.strip_prefix("0X") {
        return u8::from_str_radix(hex, 16).ok().filter(|v| (1..255).contains(v));
    }
    if let Some((_, vk)) = NAMES.iter().find(|(n, _)| n.eq_ignore_ascii_case(name)) {
        return Some(*vk);
    }
    if let Some(n) = upper.strip_prefix("NUMPAD").or_else(|| upper.strip_prefix("NUM")).filter(|n| n.len() == 1).and_then(number) {
        return Some(0x60 + n);
    }
    upper.strip_prefix('F').filter(|n| !n.starts_with(['0', '+'])).and_then(number).filter(|n| (1..=12).contains(n)).map(|n| 0x6F + n)
}

/// The name these engines write a key with.
fn name(vk: u8) -> String {
    match vk {
        b'0'..=b'9' | b'A'..=b'Z' => char::from(vk).to_string(),
        0x60..=0x69 => format!("Num{}", vk - 0x60),
        0x70..=0x7B => format!("F{}", vk - 0x6F),
        _ => NAMES.iter().find(|(_, k)| *k == vk).map_or_else(|| format!("0x{vk:02X}"), |(n, _)| (*n).into()),
    }
}

/// Whether two keys can be the same one: `Shift` is either of the two.
fn meet(a: u8, b: u8) -> bool {
    let sides = |vk: u8| if (0x10..=0x12).contains(&vk) { [0xA0 + (vk - 0x10) * 2, 0xA1 + (vk - 0x10) * 2] } else { [vk, vk] };
    sides(a).iter().any(|s| sides(b).contains(s))
}

fn flag(text: &str) -> Option<bool> {
    match text.to_ascii_lowercase().as_str() {
        "1" | "on" | "true" | "yes" => Some(true),
        "0" | "off" | "false" | "no" => Some(false),
        _ => None,
    }
}

fn positive(text: &str) -> Option<f64> {
    text.parse::<f64>().ok().filter(|v| v.is_finite() && *v > 0.0)
}

fn name_of(text: &str) -> Option<&'static str> {
    let text = OTHER_NAMES.iter().find(|(other, _)| other.eq_ignore_ascii_case(text)).map_or(text, |(_, name)| name);
    ACTIONS.iter().map(|a| a.0).chain(REST).find(|n| n.eq_ignore_ascii_case(text))
}

/// The lines as they are. None: 1.x refused the file, or its keyboard was off.
fn lines(text: &str) -> Option<OldKeys> {
    let mut old = OldKeys::default();
    if text.contains('\0') {
        return None;
    }
    for line in text.trim_start_matches('\u{FEFF}').lines() {
        let line = line.split('#').next().unwrap_or_default().trim();
        if line.is_empty() || (line.starts_with('[') && line.ends_with(']')) {
            continue;
        }
        // Not UTF-8 outside a comment.
        if line.contains('\u{FFFD}') {
            return None;
        }
        let (left, right) = line.split_once('=')?;
        let (left, right) = (left.trim(), right.trim());
        let word = right.to_ascii_lowercase();
        match left.to_ascii_lowercase().as_str() {
            "enabled" => {
                if !flag(right)? {
                    return None;
                }
            }
            "autopadlayout" | "auto_pad_layout" => old.moves = Some(flag(right)?),
            "keyboarddriving" | "keyboard_driving" => old.driving = Some(flag(right)?),
            "inverty" => old.invert_y = Some(flag(right)?),
            "aimsensitivity" | "mousesensitivity" => old.look = Some(positive(right)?),
            "sensitivity" => {
                positive(right)?;
            }
            "nativeaim" | "menumouse" | "nativeactions" | "native_actions" | "wheelweaponswitch" | "wheel_weapon_switch" => {
                flag(right)?;
            }
            "sprintmode" => {
                old.sprint_on_stick = match word.as_str() {
                    "click" | "hold" | "holdls" => true,
                    "tap" | "tapa" | "holda" => false,
                    _ => return None,
                }
            }
            "vehicleautocenter" | "vehicle_auto_center" => {
                if flag(right).is_none() && !matches!(word.as_str(), "never" | "auto" | "delay" | "pc" | "stock") {
                    return None;
                }
            }
            "prompts" => {
                old.prompts = Some(match word.as_str() {
                    "auto" => "auto",
                    "keys" | "keycaps" | "keyboard" | "kb" => "keys",
                    "xbox" => "xbox",
                    "playstation" | "ps" | "dualsense" => "playstation",
                    _ => return None,
                });
            }
            _ => {
                // 1.x went past a name it did not know.
                let Some(name) = name_of(left) else { continue };
                let mut keys = Vec::new();
                if !matches!(word.as_str(), "" | "none" | "unbound" | "off") {
                    for token in right.split(',') {
                        keys.push(key(token)?);
                    }
                }
                if ONE_THERE.contains(&name) {
                    keys.truncate(1);
                    old.keys.insert(name, keys);
                } else {
                    let all = old.keys.entry(name).or_default();
                    for vk in keys {
                        if !all.contains(&vk) {
                            all.push(vk);
                        }
                    }
                }
            }
        }
    }
    Some(old)
}

/// The keys 1.x played with, its own for what it gave them to by itself.
fn read(text: &str) -> Option<OldKeys> {
    let mut old = lines(text)?;
    if old.keys.is_empty() {
        old.keys = lines(STOCK)?.keys;
        return Some(old);
    }
    for (name, own) in [("Focus", "CapsLock"), ("Handbrake", "Space"), ("RightStickMouse", "Alt"), ("Headlights", "H"), ("QuickThrow", "G"), ("SwitchShoulder", "X"), ("Dive", "Ctrl"), ("VehicleAim", "Mouse2"), ("AircraftYawLeft", "Q"), ("AircraftYawRight", "E"), ("AircraftGear", "G")] {
        old.keys.entry(name).or_insert_with(|| key(own).into_iter().collect());
    }
    if !old.keys.contains_key("AircraftPitchForward") && !old.keys.contains_key("AircraftPitchBack") {
        old.keys.insert("AircraftPitchForward", key("Shift").into_iter().collect());
        old.keys.insert("AircraftPitchBack", key("Ctrl").into_iter().collect());
    }
    if !old.keys.contains_key("Horn") {
        let taken = old.keys.values().flatten().any(|k| *k == b'N');
        old.keys.insert("Horn", key("N").filter(|_| !taken).into_iter().collect());
    }
    Some(old)
}

impl OldKeys {
    fn of(&self, name: &str) -> &[u8] {
        self.keys.get(name).map_or(&[], Vec::as_slice)
    }

    fn stock(&self) -> bool {
        lines(STOCK).is_some_and(|stock| ACTIONS.iter().map(|a| a.0).chain(REST).all(|n| self.of(n) == stock.of(n)))
    }

    /// 1.x moved these keys with the game's control setting: not when one of the four buttons it moved had no key.
    fn follows(&self) -> bool {
        self.moves.unwrap_or_else(|| self.stock()) && ["A", "B", "X", "LS"].iter().all(|n| !self.of(n).is_empty())
    }

    /// The keys of an action here, and whether one of 1.x is left out: the wheel, and more than these engines take.
    fn here(&self, old: &str) -> (Vec<u8>, bool) {
        let mut keys = self.of(old).to_vec();
        let runs = if self.sprint_on_stick { "LS" } else { "A" };
        if old == runs {
            for vk in self.of("Sprint") {
                if !keys.contains(vk) {
                    keys.push(*vk);
                }
            }
        }
        let all = keys.len();
        keys.retain(|vk| !WHEEL.contains(vk));
        let mut lost = keys.len() < all;
        // Shoot and aim keep their mouse button here beside a key of the keyboard: the one place is for that key.
        if let Some(button) = match old {
            "RT" => Some(1),
            "LT" => Some(2),
            _ => None,
        } {
            let other = keys.iter().copied().find(|vk| !matches!(vk, 1 | 2 | 4..=6));
            if let (true, Some(other)) = (keys.contains(&button), other) {
                keys.retain(|vk| *vk != button && *vk != other);
                keys.insert(0, other);
            }
        }
        if ONE_HERE.contains(&old) && keys.len() > 1 {
            keys.truncate(1);
            lost = true;
        }
        (keys, lost)
    }

    /// Every key finds its place.
    fn whole(&self) -> bool {
        ACTIONS.iter().all(|a| !self.here(a.0).1)
    }

    /// Every button and stick has its line, as in all the files 1.x wrote: one that stops halfway is damaged.
    fn complete(&self) -> bool {
        ACTIONS.iter().all(|a| self.keys.contains_key(a.0))
    }

    /// The options with the same meaning here, where `doc` says nothing or, if `asked`, what a new file has.
    fn options(&self, doc: &mut UnifiedDoc, asked: bool) -> Vec<Put> {
        let mut put = Vec::new();
        let mut set = |old: &'static str, id: &'static str, v: UnifiedValue, word: String, default: UnifiedValue| {
            let key = id.trim_start_matches("controls.");
            let there = doc.get("controls", key);
            // F10 writes them all with any change of the controls.
            if there.is_none() || (asked && there == Some(&default)) {
                doc.set("controls", key, v);
                put.push((old, id, word));
            }
        };
        // On in 1.x unless its file said otherwise, off here.
        if self.driving.unwrap_or(true) {
            set("KeyboardDriving", "controls.keyboard_driving", UnifiedValue::Bool(true), "on".into(), UnifiedValue::Bool(false));
        }
        if self.invert_y == Some(true) {
            set("InvertY", "controls.invert_y", UnifiedValue::Bool(true), "on".into(), UnifiedValue::Bool(false));
        }
        if let Some(word) = self.prompts.filter(|w| *w != "auto") {
            set("Prompts", "controls.prompts", word.into(), word.into(), "auto".into());
        }
        // Radians for each count of the mouse there; here 1 is the 0.0015 both start from.
        if let Some(sens) = self.look.map(|v| ((v / 0.0015 * 1000.0).round() / 1000.0).clamp(0.05, 10.0)).filter(|s| *s != 1.0) {
            set("AimSensitivity", "controls.sensitivity", UnifiedValue::Float(sens), sens.to_string(), UnifiedValue::Float(1.0));
        }
        put
    }

    /// The pilot's keys as 1.x sorted them out, with keyboard driving on.
    fn flight(&self) -> Vec<(&'static str, Vec<u8>)> {
        let (left, right) = (self.of("AircraftYawLeft"), self.of("AircraftYawRight"));
        let any = |names: &[&str], vk: u8| names.iter().flat_map(|n| self.of(n)).any(|k| meet(*k, vk));
        let used = |vk: u8| any(&["AircraftYawLeft", "AircraftYawRight", "RightStickMouse", "LT", "RT", "MoveUp", "MoveDown", "MoveLeft", "MoveRight", "LookUp", "LookDown", "LookLeft", "LookRight", "Focus"], vk);
        const OTHERS: [&str; 12] = ["B", "X", "Y", "LB", "RB", "RS", "Menu", "View", "DpadUp", "DpadDown", "DpadLeft", "DpadRight"];
        let gear: Vec<u8> = self.of("AircraftGear").iter().copied().filter(|vk| !used(*vk) && !any(&OTHERS, *vk) && !any(&["A"], *vk)).collect();
        let pitch = |own: &str, other: &str| -> Vec<u8> {
            let free = |vk: u8| {
                let taken = any(&OTHERS, vk) || (any(&["A"], vk) && !meet(vk, 0x10)) || (any(&["LS"], vk) && !(meet(vk, 0x11) && !gear.is_empty()));
                !taken && !used(vk) && !gear.iter().any(|g| meet(*g, vk)) && !any(&[other], vk)
            };
            self.of(own).iter().copied().filter(|vk| free(*vk)).collect()
        };
        let (down, up) = (pitch("AircraftPitchForward", "AircraftPitchBack"), pitch("AircraftPitchBack", "AircraftPitchForward"));
        let mut out = vec![("flight_yaw_left", left.to_vec()), ("flight_yaw_right", right.to_vec()), ("flight_gear", gear)];
        if !down.is_empty() && !up.is_empty() {
            out.extend([("flight_pitch_down", down), ("flight_pitch_up", up), ("flight_throttle_up", self.here("MoveUp").0), ("flight_throttle_down", self.here("MoveDown").0)]);
        }
        // Space fired there when the key to fire was one that turns.
        let fire = self.of("RB").iter().any(|vk| left.contains(vk) || right.contains(vk));
        if fire && self.of("X").contains(&0x20) && !left.contains(&0x20) && !right.contains(&0x20) {
            out.push(("flight_fire", vec![0x20]));
        }
        out.retain_mut(|(_, keys)| {
            keys.retain(|vk| !WHEEL.contains(vk));
            !keys.is_empty()
        });
        out
    }

    /// Puts these keys in the place of those of `doc`, as they were with the game's controls on `pad`.
    fn write(&self, doc: &mut UnifiedDoc, pad: Pad) {
        let said = |keys: &[u8]| if keys.is_empty() { "none".to_string() } else { keys.iter().map(|k| name(*k)).collect::<Vec<_>>().join(", ") };
        let moved = pad == Pad::Default && self.follows();
        let mut now: BTreeMap<&str, Vec<u8>> = BTreeMap::new();
        for &(old, here, there) in ACTIONS.iter().filter(|a| self.keys.contains_key(a.0)) {
            let (mut keys, _) = self.here(old);
            // Accept, go back and interact have their own keys here, on the same button whatever the game's setting.
            if let Some((vk, action)) = match old {
                "A" => Some((0x0D, "confirm")),
                "B" => Some((0x08, "cancel")),
                "DpadRight" => Some((b'E', "interact")),
                _ => None,
            } {
                if keys.contains(&vk) {
                    keys.retain(|k| *k != vk);
                    now.insert(action, vec![vk]);
                }
            }
            now.insert(if moved { there } else { here }, keys);
        }
        // An action the file does not name keeps the key it has here, unless it is one of these.
        // The handbrake shares its own with the jump.
        let taken: Vec<u8> = now.iter().filter(|(action, _)| **action != "handbrake").flat_map(|(_, keys)| keys).copied().collect();
        for (action, own) in OWN {
            if !now.contains_key(action) && key(own).is_some_and(|vk| taken.iter().any(|t| meet(*t, vk))) {
                now.insert(action, Vec::new());
            }
        }
        if self.driving.unwrap_or(true) {
            now.extend(self.flight());
        }
        settings::forget_keys(doc);
        for (action, keys) in now {
            doc.set(KEYS, action, said(&keys).as_str());
        }
        doc.set("controls", "preset", "custom");
        doc.set("controls", "bindings_rev", UnifiedValue::Int(2));
    }
}

impl OldKeys {
    /// Whether these keys, once here, leave `vk` to a native action, as the engine sees it (`mouse.rs`, `leaves_free`):
    /// the mouse buttons always press something, but for the right one at the wheel.
    fn leaves_free(&self, vk: u8, at_the_wheel: bool) -> bool {
        if matches!(vk, 1 | 2 | 4..=6) {
            return at_the_wheel && vk == 2;
        }
        let mut doc = UnifiedDoc::new();
        self.write(&mut doc, Pad::Classic);
        let named = doc.section(KEYS).filter_map(|(_, v)| v.scalar_text()).flat_map(|keys| keys.split(',').filter_map(key).collect::<Vec<_>>());
        let own = OWN.iter().filter(|(action, _)| doc.get(KEYS, action).is_none()).filter_map(|(_, own)| key(own));
        // The numbers are the d-pad, these letters the camera, and at the wheel one leans with Shift and Ctrl.
        let always = b"1234IJKL".iter().copied().chain([0x10, 0x11].into_iter().filter(|_| at_the_wheel));
        let free = !named.chain(own).chain(always).any(|used| meet(used, vk));
        free
    }
}

/// The text of the file, if it is there. One that cannot be a file of keys says nothing that reads.
fn file(home: &Home) -> Option<String> {
    let path = home.data().join("bindings.ini");
    let size = std::fs::metadata(&path).ok().filter(|m| m.is_file())?.len();
    let bytes = if size > MOST { None } else { std::fs::read(path).ok() };
    Some(bytes.map_or_else(|| "too large".into(), |b| String::from_utf8_lossy(&b).into_owned()))
}

pub fn state(home: &Home) -> Option<State> {
    let old = read(&file(home)?);
    Some(State { read: old.is_some(), follows: old.as_ref().is_some_and(OldKeys::follows), whole: old.is_none_or(|o| o.whole()) })
}

/// What is certain goes into `doc`, over nothing it says: the options, and the keys if the player has none here. The
/// options that were put, and whether the keys were.
pub fn at_first(home: &Home, doc: &mut UnifiedDoc) -> (Vec<Put>, bool) {
    let Some(old) = file(home).and_then(|text| read(&text)) else { return (Vec::new(), false) };
    let chosen = doc.get("controls", "preset").is_some() || doc.get("controls", "bindings_rev").is_some() || doc.section(KEYS).next().is_some();
    let put = old.options(doc, false);
    let sure = !chosen && !old.follows() && old.complete() && old.whole();
    if sure {
        old.write(doc, Pad::Classic);
    }
    (put, sure)
}

/// [`State`] of the keys in `text`, which another launcher wrote (`elsewhere.rs`).
pub fn state_of(text: &str) -> State {
    let old = read(text);
    State { read: old.is_some(), follows: old.as_ref().is_some_and(OldKeys::follows), whole: old.is_none_or(|o| o.whole()) }
}

/// The engine's name of a key of the file. `None`: these engines have no such key.
pub fn known(token: &str) -> Option<String> {
    key(token).filter(|vk| !WHEEL.contains(vk)).map(name)
}

/// What a file of keys says beside them.
#[derive(Default)]
pub struct Said {
    /// The options, each with its name there.
    pub put: Vec<Put>,
    /// The native actions whose key is one of the keys brought, with that key: this engine leaves it to those.
    pub taken: Vec<(&'static str, String)>,
}

/// The options that `text` says beside the keys. `None`: the engine refused the file. `native`: what that engine
/// does with the native actions when the file says nothing of them, if it is known.
pub fn says(text: &str, mut native: Option<bool>) -> Option<Said> {
    let old = read(text)?;
    let (mut put, mut taken) = (old.options(&mut UnifiedDoc::new(), false), Vec::new());
    for line in text.trim_start_matches('\u{FEFF}').lines() {
        let Some((left, right)) = line.split('#').next().and_then(|l| l.split_once('=')) else { continue };
        let on = flag(right.trim());
        let word = |on: bool| if on { "on" } else { "off" }.to_string();
        match (left.trim().to_ascii_lowercase().as_str(), on) {
            ("nativeaim", Some(false)) => put.push(("NativeAim", "controls.native_aim", word(false))),
            ("menumouse", Some(false)) => put.push(("MenuMouse", "controls.menu_mouse", word(false))),
            ("nativeactions" | "native_actions", Some(on)) => native = Some(on),
            ("wheelweaponswitch" | "wheel_weapon_switch", Some(on)) => put.push(("WheelWeaponSwitch", "suspect.native_wheel", word(on))),
            ("vehicleautocenter" | "vehicle_auto_center", on) => {
                let auto = matches!(right.trim().to_ascii_lowercase().as_str(), "auto" | "delay" | "pc");
                let on = on.unwrap_or_else(|| !right.trim().eq_ignore_ascii_case("never"));
                put.push(("VehicleAutoCenter", "controls.vehicle_auto_center", if auto { "auto".into() } else { word(on) }));
            }
            _ => {}
        }
    }
    // Which key throws or dives only counts with these actions on.
    if native == Some(true) {
        put.push(("NativeActions", "suspect.native_actions", "on".into()));
        for (there, id) in [("SwitchShoulder", "suspect.native_shoulder_key"), ("Dive", "suspect.native_dive_key"), ("QuickThrow", "suspect.native_throw_key"), ("VehicleAim", "suspect.native_vehicle_aim_key")] {
            // There the same key could be both: while aiming, the one of the shoulder did not jump.
            match old.of(there).first() {
                None => put.push((there, id, "none".into())),
                Some(vk) if old.leaves_free(*vk, there == "VehicleAim") => put.push((there, id, name(*vk))),
                Some(vk) => taken.push((there, name(*vk))),
            }
        }
    }
    Some(Said { put, taken })
}

/// Puts the keys of `text` in the place of those of `doc`, as they were with the game's controls on `pad`.
pub fn put(doc: &mut UnifiedDoc, text: &str, pad: Pad) {
    if let Some(old) = read(text) {
        old.write(doc, pad);
    }
}

/// The player asks for them, and says how the game has its controls.
pub fn bring(home: &Home, pad: Pad) -> Result<(), String> {
    let old = file(home).and_then(|text| read(&text)).ok_or("old_keys")?;
    settings::edit(home, "keys", |doc| {
        old.options(doc, true);
        old.write(doc, pad);
        Ok(())
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::home::scratch::Scratch;

    fn said(doc: &UnifiedDoc, action: &str) -> String {
        doc.get(KEYS, action).and_then(|v| v.scalar_text()).unwrap_or_default()
    }
    fn written(text: &str, pad: Pad) -> UnifiedDoc {
        let mut doc = UnifiedDoc::new();
        read(text).unwrap().write(&mut doc, pad);
        doc
    }
    fn with_file(name: &str, text: &[u8]) -> Scratch {
        let s = Scratch::new(name);
        std::fs::create_dir_all(s.0.data()).unwrap();
        std::fs::write(s.0.data().join("bindings.ini"), text).unwrap();
        s
    }
    /// The stock file with other keys for some names.
    fn with(changes: &[(&str, &str)]) -> String {
        let mut text = String::new();
        for line in STOCK.lines() {
            let name = line.split(" =").next().unwrap();
            text += &changes.iter().find(|c| c.0 == name).map_or(format!("{line}\n"), |c| format!("{name} = {}\n", c.1));
        }
        text
    }

    #[test]
    fn the_stock_keys_do_what_they_did_under_both_settings_of_the_game() {
        let file = format!("AutoPadLayout = 1\n{STOCK}");
        let doc = written(&file, Pad::Default);
        let of = |doc: &UnifiedDoc| ["sprint", "crouch", "reload", "jump"].map(|a| said(doc, a));
        assert_eq!(of(&doc), ["Space, X", "Shift", "Ctrl", "R"], "A jumps, LS runs, B crouches, X reloads");
        assert_eq!(["confirm", "cancel", "interact", "dpad_right", "shoot_key"].map(|a| said(&doc, a)), ["Enter", "Backspace", "E", "Right", "Mouse1"]);
        assert_eq!(["pause", "map", "partial_trigger"].map(|a| said(&doc, a)), ["", "", "none"], "N is the horn");
        assert_eq!(of(&written(&file, Pad::Classic)), ["Shift", "Ctrl", "R", "Space, X"]);
        // Without the line they were moved too: a file with the stock keys, or with none.
        for text in [STOCK, "Prompts = xbox\n", "", "# only a note\n", "Unknown = 3\n"] {
            assert!(read(text).unwrap().follows(), "{text:?}");
            assert_eq!(of(&written(text, Pad::Default)), of(&doc), "{text:?}");
        }
    }

    #[test]
    fn the_pilot_keeps_his_keys_with_keyboard_driving() {
        let of = |text: &str| ["flight_yaw_left", "flight_yaw_right", "flight_pitch_down", "flight_pitch_up", "flight_throttle_up", "flight_throttle_down", "flight_gear", "flight_fire"].map(|a| said(&written(text, Pad::Classic), a));
        assert_eq!(of(STOCK), ["Q", "E", "Shift", "Ctrl", "W", "S", "G", "Space"]);
        assert_eq!(of(&format!("{STOCK}KeyboardDriving = 0\n")), [""; 8]);
        // A key with another use is not taken for the aircraft, and without both pitch keys the stick stays as it was.
        assert_eq!(of(&with(&[("Y", "G"), ("AircraftPitchBack", "none"), ("RB", "T")])), ["Q", "E", "", "", "", "", "", ""]);
    }

    #[test]
    fn only_literal_keys_come_by_themselves_and_over_nothing() {
        let own = with(&[("A", "LShift"), ("B", "none"), ("X", "J")]);
        let s = with_file("old-keys-own", own.as_bytes());
        let mut doc = UnifiedDoc::new();
        let (put, keys) = at_first(&s.0, &mut doc);
        assert!(keys && put.iter().any(|p| p.1 == "controls.keyboard_driving"));
        assert_eq!(["sprint", "jump", "reload"].map(|a| said(&doc, a)), ["LShift", "J", "none"]);
        for there in ["[controls]\npreset = \"classic\"\n", "[controls]\nbindings_rev = 2\n", "[controls.bindings]\njump = \"T\"\n"] {
            let mut doc = UnifiedDoc::parse(there);
            assert!(!at_first(&s.0, &mut doc).1 && said(&doc, "sprint").is_empty(), "{there}");
        }
        let mut doc = UnifiedDoc::parse("[controls]\nkeyboard_driving = false\n");
        at_first(&s.0, &mut doc);
        assert_eq!(doc.get("controls", "keyboard_driving"), Some(&UnifiedValue::Bool(false)));
        // With one of the four without a key 1.x moved none, whatever the line says.
        let all = with(&[("X", "J")]);
        assert!(!read(&format!("AutoPadLayout = 1\n{own}")).unwrap().follows() && !read(&all).unwrap().follows());
        // These depended on the game, do not fit whole, or stop halfway.
        for text in [format!("AutoPadLayout = 1\n{all}"), STOCK.into(), with(&[("LB", "WheelUp")]), with(&[("MoveDown", "S, Down")]), with(&[("RT", "Mouse1, Mouse4")]), "A = J\nB = R\nX = Space\nLS = Ctrl\nMoveUp = W\n".into()] {
            let s = with_file("old-keys-not-sure", text.as_bytes());
            let mut doc = UnifiedDoc::new();
            assert!(!at_first(&s.0, &mut doc).1 && doc.section(KEYS).next().is_none(), "{text}");
        }
    }

    #[test]
    fn no_action_is_left_without_a_key_that_1x_did_not_leave_so() {
        // Half a file: what it does not name keeps the key it has here, unless the file gave that one away.
        let doc = written("A = R\nMoveUp = W\n", Pad::Classic);
        assert_eq!(["sprint", "move_up", "reload", "jump", "menu"].map(|a| said(&doc, a)), ["R", "W", "none", "", ""]);
        // The other key of a trigger, and the key that only ran.
        let doc = written(&with(&[("RT", "Mouse1, O"), ("Sprint", "CapsLock"), ("Focus", "Mouse4")]), Pad::Classic);
        assert_eq!(["shoot_key", "sprint", "focus"].map(|a| said(&doc, a)), ["O", "Shift, CapsLock", "Mouse4"]);
        let doc = written(&format!("SprintMode = hold\n{}", with(&[("Sprint", "T")])), Pad::Classic);
        assert_eq!(["sprint", "crouch"].map(|a| said(&doc, a)), ["Shift", "Ctrl, T"]);
        // The two mouse buttons the other way round, and one more for the same.
        let doc = written(&with(&[("RT", "Mouse2"), ("LT", "Mouse1, Mouse4")]), Pad::Classic);
        assert_eq!(["shoot_key", "aim_key"].map(|a| said(&doc, a)), ["Mouse2", "Mouse1"]);
        // The wheel has no place, and the rest of its action does.
        let old = read(&with(&[("LB", "Tab, WheelUp")])).unwrap();
        assert!(!old.whole() && old.here("LB").0 == [9]);
    }

    #[test]
    fn a_file_1x_refused_or_that_is_no_file_of_keys_gives_nothing_and_stops_nothing() {
        for text in ["A = Shift\nB = Nope\n", "A = Shift\nwhat is this\n", "Enabled = 0\nA = Shift\n", "Prompts = pink\n", "A = Shift,\n", "SprintMode = fast\n", "VehicleAutoCenter = maybe\n", "A = \u{e9}\n"] {
            assert!(read(text).is_none(), "{text}");
        }
        assert!(read("# mine\n[keys]\nJump = Space\nA = Shift # run\n").is_some(), "names 1.x went past");
        assert_eq!((key("Apostrophe"), name(0xDE)), (Some(0xDE), "Quote".into()));
        assert_eq!(["f12", "num7", "0x41", "F13", "F01", "\u{e9}", ""].map(key), [Some(0x7B), Some(0x67), Some(0x41), None, None, None, None]);
        let wide: Vec<u8> = STOCK.encode_utf16().flat_map(u16::to_le_bytes).collect();
        for (at, bytes) in [vec![0; 4096], vec![b'#'; MOST as usize + 1], wide, b"\xFF\xFEA = Shift\n".to_vec()].iter().enumerate() {
            let s = with_file(&format!("old-keys-bad-{at}"), bytes);
            let mut doc = UnifiedDoc::new();
            let (put, keys) = at_first(&s.0, &mut doc);
            assert!(!keys && doc.section(KEYS).next().is_none(), "{at}");
            assert!(put.is_empty(), "{at}: {put:?}");
            assert!(state(&s.0).is_some_and(|s| !s.read), "{at}");
            assert_eq!(bring(&s.0, Pad::Classic).unwrap_err(), "old_keys");
        }
        assert!(state(&Scratch::new("old-keys-none").0).is_none());
    }

    #[test]
    fn the_player_can_ask_for_them_and_undo_it() {
        let s = with_file("old-keys-bring", format!("AutoPadLayout = 1\nAimSensitivity = 0.003\nPrompts = ps\nInvertY = 1\n{STOCK}").as_bytes());
        let home = &s.0;
        // As F10 leaves it after any change of the controls.
        let before = "[controls]\npreset = \"custom\"\nbindings_rev = 2\nkeyboard_driving = false\nsensitivity = 1.5\ninvert_y = false\n[controls.bindings]\njump = \"T\"\nstick_drag_range = \"300\"\n";
        std::fs::write(settings::path(home), before).unwrap();
        assert!(state(home).is_some_and(|s| s.read && s.follows && s.whole));
        bring(home, Pad::Default).unwrap();
        let doc = settings::load(&settings::path(home)).unwrap();
        assert_eq!(["jump", "sprint", "stick_drag_range"].map(|a| said(&doc, a)), ["R", "Space, X", "300"]);
        let now = |key: &str| doc.get("controls", key).cloned();
        assert_eq!(now("sensitivity"), Some(UnifiedValue::Float(1.5)), "one chosen here stays");
        assert_eq!((now("keyboard_driving"), now("invert_y"), now("prompts")), (Some(UnifiedValue::Bool(true)), Some(UnifiedValue::Bool(true)), Some("playstation".into())));
        settings::undo(home).unwrap();
        let doc = settings::load(&settings::path(home)).unwrap();
        assert_eq!((said(&doc, "jump"), said(&doc, "sprint"), doc.get("controls", "keyboard_driving")), ("T".into(), String::new(), Some(&UnifiedValue::Bool(false))));
    }

    /// Every file of settings beside every file of 1.x: a start takes no key of the player's and says the same the
    /// second time, what is brought goes back whole, and a layout tried does not lose them.
    #[test]
    fn no_state_of_the_two_files_loses_a_key() {
        let mut tomls: Vec<Option<String>> = vec![None, Some(String::new()), Some("\u{feff}[meta]\nschema_version = 1\n".into()), Some("[controls\npreset = \n[controls.bindings]\njump = \"J\"\n= x\n".into())];
        for preset in ["", "preset = \"default\"\n", "preset = \"classic\"\n", "preset = \"Vodka\"\n", "preset = \"custom\"\n", "preset = \"pink\"\n"] {
            for rev in ["", "bindings_rev = 2\nkeyboard_driving = false\nsensitivity = 1.0\n"] {
                for keys in ["", "[controls.bindings]\njump = \"J\"\nY = \"G, Mouse4\"\nreload = \"none\"\nstick_drag_range = \"300\"\n", "[controls.bindings]\nstick_drag_range = \"300\"\n"] {
                    tomls.push(Some(format!("[controls]\n{preset}{rev}{keys}[later]\nkept = 7\n")));
                }
            }
        }
        let own = with(&[("A", "LShift"), ("B", "none"), ("X", "J")]);
        let olds = [None, Some(STOCK.into()), Some(own.clone()), Some(format!("AutoPadLayout = 1\nAimSensitivity = 0.0022\nInvertY = 1\n{}", with(&[("LB", "Tab, WheelUp")]))), Some("A = Shift\nB = Nope\n".into())];
        let s = Scratch::new("old-keys-states");
        let home = &s.0;
        let now = || settings::load(&settings::path(home)).unwrap();
        let keys = |doc: &UnifiedDoc| doc.section(KEYS).filter(|(k, _)| *k != "stick_drag_range").map(|(k, v)| (k.to_string(), v.clone())).collect::<Vec<_>>();
        let says = |doc: &UnifiedDoc| ["controls", KEYS, "later"].map(|s| doc.section(s).map(|(k, v)| (k.to_string(), v.clone())).collect::<Vec<_>>());
        let turn = |word: &str| settings::change(home, &[settings::Change { id: settings::PRESET.into(), value: Some(word.into()) }]).unwrap();
        // Each state takes the next setting of the game and the next layout: every write waits for the disk.
        let mut turns = 0;
        for toml in &tomls {
            for old in &olds {
                turns += 1;
                let _ = std::fs::remove_dir_all(home.launcher());
                std::fs::create_dir_all(home.data()).unwrap();
                for (path, text) in [(settings::path(home), toml), (home.data().join("bindings.ini"), old)] {
                    let _ = std::fs::remove_file(&path);
                    if let Some(text) = text {
                        std::fs::write(path, text).unwrap();
                    }
                }
                let state = format!("{toml:?} beside {old:?}");
                let first = now();
                crate::carry::settle(home, &crate::home::Config::default(), Default::default()).unwrap();
                let settled = now();
                for section in ["controls", KEYS, "later"] {
                    for (key, v) in first.section(section) {
                        assert_eq!(settled.get(section, key), Some(v), "{section}.{key}: {state}");
                    }
                }
                let bytes = std::fs::read(settings::path(home)).unwrap();
                crate::carry::settle(home, &crate::home::Config::default(), Default::default()).unwrap();
                assert_eq!(std::fs::read(settings::path(home)).unwrap(), bytes, "the second start: {state}");
                if bring(home, [Pad::Default, Pad::Classic][turns % 2]).is_ok() {
                    assert!(!keys(&now()).is_empty(), "{state}");
                    // Keys that were there already are no change, and there is none of it to undo.
                    if says(&now()) != says(&settled) {
                        settings::undo(home).unwrap();
                    }
                    assert_eq!(says(&now()), says(&settled), "{state}");
                }
                if !keys(&settled).is_empty() {
                    let word = ["classic", "default", "vodka"][turns % 3];
                    turn(word);
                    turn("custom");
                    assert_eq!(keys(&now()), keys(&settled), "{word}: {state}");
                }
            }
        }
    }
    /// The names written are the engine's, and its test plays with the text this writes.
    #[test]
    fn the_engine_knows_the_actions_and_the_keys() {
        let file = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../../engine/crates/suspect-hle/src/modules/gameinput/mouse.rs");
        let source = std::fs::read_to_string(file).unwrap().replace("\r\n", "\n");
        let flight = read(STOCK).unwrap().flight();
        for action in ACTIONS.iter().flat_map(|a| [a.1, a.2]).chain(OWN.iter().map(|o| o.0)).chain(flight.iter().map(|f| f.0)) {
            assert!(source.contains(&format!("\"{action}\"")), "{action}");
        }
        for vk in 1..=0xFE_u8 {
            assert_eq!(key(&name(vk)), Some(vk));
            assert!(WHEEL.contains(&vk) || name(vk).starts_with("0x") || source.contains(&format!("\"{}\"", name(vk).to_ascii_uppercase())) || name(vk).len() == 1, "{}", name(vk));
        }
        let text = written(STOCK, Pad::Default).to_toml();
        assert!(source.contains(&text), "the engine's OLD_KEYS_ON_DEFAULT is not:\n{text}");
    }
}
