//! F10 keybind editor backed directly by Vodka's `gameinput::mnk` (`bindings.ini`).
//! Maps Suspect's localized lowercase action keys (used by F10 locale catalogs)
//! to Vodka's `mnk::CONTROLS` keys.

use std::path::PathBuf;

use super::super::mnk;

/// `(suspect_locale_key, vodka_mnk_key)` pairs in F10 menu order.
const MAP: &[(&str, &str)] = &[
    ("move_up", "MoveUp"),
    ("move_down", "MoveDown"),
    ("move_left", "MoveLeft"),
    ("move_right", "MoveRight"),
    ("sprint", "A"),
    ("jump", "X"),
    ("reload", "B"),
    ("enter_vehicle", "Y"),
    ("weapon_wheel", "LB"),
    ("cover", "RB"),
    ("crouch", "LS"),
    ("look_behind", "RS"),
    ("focus", "Focus"),
    ("handbrake", "Handbrake"),
    ("horn", "Horn"),
    ("headlights", "Headlights"),
    ("right_stick_mouse", "RightStickMouse"),
    ("menu", "Menu"),
    ("view", "View"),
    ("dpad_up", "DpadUp"),
    ("dpad_down", "DpadDown"),
    ("dpad_left", "DpadLeft"),
    ("dpad_right", "DpadRight"),
    ("flight_pitch_down", "AircraftPitchForward"),
    ("flight_pitch_up", "AircraftPitchBack"),
    ("flight_roll_left", "AircraftRollLeft"),
    ("flight_roll_right", "AircraftRollRight"),
    ("flight_yaw_left", "AircraftYawLeft"),
    ("flight_yaw_right", "AircraftYawRight"),
    ("flight_gear", "AircraftGear"),
    ("flight_fire", "AircraftFire"),
];

const BINDS: &[&str] = &[
    "move_up",
    "move_down",
    "move_left",
    "move_right",
    "sprint",
    "jump",
    "reload",
    "enter_vehicle",
    "weapon_wheel",
    "cover",
    "crouch",
    "look_behind",
    "focus",
    "handbrake",
    "horn",
    "headlights",
    "right_stick_mouse",
    "menu",
    "view",
    "dpad_up",
    "dpad_down",
    "dpad_left",
    "dpad_right",
    "flight_pitch_down",
    "flight_pitch_up",
    "flight_roll_left",
    "flight_roll_right",
    "flight_yaw_left",
    "flight_yaw_right",
    "flight_gear",
    "flight_fire",
];

fn to_mnk_key(key: &str) -> &str {
    MAP.iter()
        .find(|&&(k, _)| k.eq_ignore_ascii_case(key))
        .map_or(key, |&(_, v)| v)
}

/// The actions a key can be given to, using Suspect's localized key names.
pub(crate) fn binds() -> &'static [&'static str] {
    BINDS
}

fn parse_display_vk(token: &str) -> Option<u8> {
    let t = token.trim();
    if t.is_empty() || t.eq_ignore_ascii_case("none") || t.eq_ignore_ascii_case("unbound") {
        return None;
    }
    if t.len() == 1 {
        let b = t.as_bytes()[0].to_ascii_uppercase();
        if b.is_ascii_alphanumeric() {
            return Some(b);
        }
    }
    Some(match t.to_ascii_lowercase().as_str() {
        "mouse1" | "lmb" => 0x01,
        "mouse2" | "rmb" => 0x02,
        "mouse3" | "mmb" => 0x04,
        "mouse4" | "m4" => 0x05,
        "mouse5" | "m5" => 0x06,
        "backspace" | "back" => 0x08,
        "tab" => 0x09,
        "enter" | "return" => 0x0D,
        "shift" => 0x10,
        "lshift" => 0xA0,
        "rshift" => 0xA1,
        "ctrl" | "control" => 0x11,
        "lctrl" => 0xA2,
        "rctrl" => 0xA3,
        "alt" => 0x12,
        "lalt" => 0xA4,
        "ralt" => 0xA5,
        "capslock" | "caps" => 0x14,
        "esc" | "escape" => 0x1B,
        "space" => 0x20,
        "pageup" | "pgup" => 0x21,
        "pagedown" | "pgdn" => 0x22,
        "end" => 0x23,
        "home" => 0x24,
        "left" => 0x25,
        "up" => 0x26,
        "right" => 0x27,
        "down" => 0x28,
        "insert" | "ins" => 0x2D,
        "delete" | "del" => 0x2E,
        "f1" => 0x70,
        "f2" => 0x71,
        "f3" => 0x72,
        "f4" => 0x73,
        "f5" => 0x74,
        "f6" => 0x75,
        "f7" => 0x76,
        "f8" => 0x77,
        "f9" => 0x78,
        "f10" => 0x79,
        "f11" => 0x7A,
        "f12" => 0x7B,
        _ => return None,
    })
}

/// The keys `key` is bound to now in `bindings.ini`.
pub(crate) fn keys_of(key: &str) -> Vec<u8> {
    mnk::format_binding(to_mnk_key(key))
        .split(',')
        .filter_map(parse_display_vk)
        .collect()
}

/// The default keys `key` has in Vodka's layout.
pub(crate) fn default_keys(key: &str) -> Vec<u8> {
    let mnk_key = to_mnk_key(key);
    mnk::CONTROLS
        .iter()
        .find(|m| m.key == mnk_key)
        .map(|m| m.default_text.split(',').filter_map(parse_display_vk).collect())
        .unwrap_or_default()
}

/// The name a key is written with.
pub(crate) fn name(vk: u8) -> String {
    mnk::vk_name(vk)
}

/// The other actions `vk` is bound to.
pub(crate) fn also_on(key: &str, vk: u8) -> Vec<&'static str> {
    binds()
        .iter()
        .copied()
        .filter(|&other| other != key && keys_of(other).contains(&vk))
        .collect()
}

/// Gives `key` the one key `vk`, or none, and saves it to `bindings.ini` (and `suspect.toml` if active).
pub(crate) fn bind(key: &'static str, vk: Option<u8>) -> Result<PathBuf, String> {
    let val = vk.map_or_else(|| "none".to_owned(), name);
    super::sync_toml_control(key, &val);
    let mnk_key = to_mnk_key(key);
    match mnk::set_binding(mnk_key, vk) {
        Err(ref e) if e.contains("changed while saving") => mnk::set_binding(mnk_key, vk),
        other => other,
    }
}
