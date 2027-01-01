//! Thin adapter over Vodka's `gameinput::mnk`, `mouselook`, and `vehicle`
//! systems so Suspect's F10 overlay, settings inbox, and launcher settings
//! read and write `bindings.ini` directly with zero legacy Suspect input logic.

pub(crate) mod rebind;

use std::path::PathBuf;
use std::sync::atomic::{AtomicBool, AtomicU8, Ordering};
use std::sync::OnceLock;

use super::mnk;
pub use crate::vehicle::AutoCenterMode;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ControlsMode {
    Auto,
    Mnk,
    Pad,
}

pub fn controls_mode() -> ControlsMode {
    static MODE: OnceLock<ControlsMode> = OnceLock::new();
    *MODE.get_or_init(|| {
        let v = std::env::var("SUSPECT_CONTROLS")
            .unwrap_or_default()
            .trim()
            .to_ascii_lowercase();
        match v.as_str() {
            "mnk" | "kbm" | "kb" | "mouse" | "keyboard" => ControlsMode::Mnk,
            "pad" | "controller" | "gamepad" => ControlsMode::Pad,
            _ => ControlsMode::Auto,
        }
    })
}

static LIVE_ENABLED_OVERRIDE: AtomicU8 = AtomicU8::new(0); // 0 = unset, 1 = false, 2 = true
static WHEEL_INVERT: AtomicBool = AtomicBool::new(false);

pub fn mnk_enabled() -> bool {
    if super::script::physical_input_locked() || controls_mode() == ControlsMode::Pad {
        return false;
    }
    match LIVE_ENABLED_OVERRIDE.load(Ordering::Relaxed) {
        1 => false,
        2 => true,
        _ => mnk::enabled(),
    }
}

pub fn live_enabled() -> bool {
    mnk_enabled()
}

pub(super) fn live_disabled_by_user() -> bool {
    if controls_mode() == ControlsMode::Pad {
        return false;
    }
    !mnk_enabled()
}

pub(super) fn sync_toml_control(key: &str, value: &str) {
    if let Some(path) = crate::settings::unified_config::active_path() {
        let _ = crate::settings::unified_config::update_atomic(&path, |doc| {
            crate::settings::unified_config::set_control_entry(doc, key, Some(value));
        });
    }
}

pub fn set_live_enabled(on: bool) -> Result<PathBuf, String> {
    LIVE_ENABLED_OVERRIDE.store(if on { 2 } else { 1 }, Ordering::Relaxed);
    sync_toml_control("enabled", if on { "1" } else { "0" });
    Ok(mnk::bindings_path().unwrap_or_else(|| PathBuf::from("bindings.ini")))
}

pub fn set_live_enabled_ephemeral(on: bool) -> Result<(), String> {
    LIVE_ENABLED_OVERRIDE.store(if on { 2 } else { 1 }, Ordering::Relaxed);
    Ok(())
}

pub fn bound_keys() -> Vec<(suspect_core::pad::PadControl, Vec<u8>)> {
    mnk::bound_keys()
}

pub fn mouse_captured() -> bool {
    #[cfg(test)]
    if TEST_CAPTURED.load(Ordering::Relaxed) {
        return true;
    }
    crate::mouselook::captured()
}

pub fn game_window_focused() -> bool {
    crate::native_actions::our_window_in_front()
}

pub fn look_sensitivity() -> f32 {
    // Vodka's default aim sensitivity is 0.0015 rad/count (normalized 1.0 in F10).
    (mnk::aim_sensitivity() / 0.0015).clamp(0.1, 10.0)
}

pub fn set_sensitivity(scale: f32) -> Result<PathBuf, String> {
    let clamped = scale.clamp(0.1, 10.0);
    sync_toml_control("sensitivity", &format!("{clamped}"));
    let rad = clamped * 0.0015;
    mnk::set_aim_sensitivity(rad)
}

pub fn look_invert_y() -> bool {
    mnk::invert_y()
}

pub fn set_invert_y(on: bool) -> Result<PathBuf, String> {
    sync_toml_control("invert_y", if on { "1" } else { "0" });
    mnk::set_invert_y(on)
}

pub fn keyboard_driving_wanted() -> bool {
    mnk::keyboard_driving_setting()
}

pub fn set_keyboard_driving(on: bool) -> Result<PathBuf, String> {
    sync_toml_control("keyboard_driving", if on { "1" } else { "0" });
    mnk::set_keyboard_driving(on)
}

pub fn set_keyboard_driving_ephemeral(on: bool) {
    crate::vehicle::set_keyboard_driving(on);
}

pub fn vehicle_auto_center_mode() -> AutoCenterMode {
    mnk::vehicle_auto_center_mode()
}

pub fn set_vehicle_auto_center_mode(mode: AutoCenterMode) -> Result<PathBuf, String> {
    sync_toml_control("vehicle_auto_center", mode.ini_value());
    mnk::set_vehicle_auto_center_mode(mode)
}

pub fn wheel_invert() -> bool {
    WHEEL_INVERT.load(Ordering::Relaxed)
}

pub fn set_wheel_invert(on: bool) -> Result<PathBuf, String> {
    WHEEL_INVERT.store(on, Ordering::Relaxed);
    sync_toml_control("wheel_invert", if on { "1" } else { "0" });
    Ok(mnk::bindings_path().unwrap_or_else(|| PathBuf::from("bindings.ini")))
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Profile {
    Modern,
    Vodka,
    Classic,
    Custom,
}

impl Profile {
    pub fn parse(raw: &str) -> Option<Self> {
        match raw.trim().to_ascii_lowercase().as_str() {
            "default" | "modern" => Some(Self::Modern),
            "vodka" => Some(Self::Vodka),
            "classic" => Some(Self::Classic),
            "custom" => Some(Self::Custom),
            _ => None,
        }
    }

    pub fn as_str(self) -> &'static str {
        match self {
            Self::Modern => "default",
            Self::Vodka => "vodka",
            Self::Classic => "classic",
            Self::Custom => "custom",
        }
    }
}

static PROFILE: AtomicU8 = AtomicU8::new(1);

pub fn profile() -> Profile {
    match PROFILE.load(Ordering::Relaxed) {
        0 => Profile::Modern,
        2 => Profile::Classic,
        3 => Profile::Custom,
        _ => Profile::Vodka,
    }
}

pub fn set_profile(p: Profile) -> Result<PathBuf, String> {
    set_profile_ephemeral(p);
    if matches!(p, Profile::Modern | Profile::Vodka) {
        return mnk::reset_defaults();
    }
    Ok(mnk::bindings_path().unwrap_or_else(|| PathBuf::from("bindings.ini")))
}

pub fn set_profile_ephemeral(p: Profile) {
    PROFILE.store(
        match p {
            Profile::Modern => 0,
            Profile::Vodka => 1,
            Profile::Classic => 2,
            Profile::Custom => 3,
        },
        Ordering::Relaxed,
    );
}

pub fn clear_ephemeral_overrides_for_test() {
    LIVE_ENABLED_OVERRIDE.store(0, Ordering::Relaxed);
    PROFILE.store(0, Ordering::Relaxed);
}

pub fn decode_controls(bytes: &[u8]) -> String {
    if bytes.starts_with(&[0xFF, 0xFE]) {
        let units: Vec<u16> = bytes[2..]
            .chunks_exact(2)
            .map(|c| u16::from_le_bytes([c[0], c[1]]))
            .collect();
        return String::from_utf16_lossy(&units);
    }
    if bytes.starts_with(&[0xFE, 0xFF]) {
        let units: Vec<u16> = bytes[2..]
            .chunks_exact(2)
            .map(|c| u16::from_be_bytes([c[0], c[1]]))
            .collect();
        return String::from_utf16_lossy(&units);
    }
    String::from_utf8_lossy(bytes.strip_prefix(&[0xEF, 0xBB, 0xBF]).unwrap_or(bytes)).into_owned()
}

/// Overlay pointer position in client pixels, backed by Vodka's `settings::pointer`.
#[derive(Clone, Copy, Debug)]
pub struct OverlayPointer {
    pub x: f32,
    pub y: f32,
    pub client: (f32, f32),
    pub left: bool,
}

pub fn overlay_pointer() -> Option<OverlayPointer> {
    #[cfg(windows)]
    {
        use windows_sys::Win32::Foundation::{POINT, RECT};
        use windows_sys::Win32::Graphics::Gdi::ScreenToClient;
        use windows_sys::Win32::UI::Input::KeyboardAndMouse::{GetAsyncKeyState, VK_LBUTTON};
        use windows_sys::Win32::UI::WindowsAndMessaging::{GetClientRect, GetCursorPos};
        let hwnd = crate::settings::pointer::foreground()?;
        let mut pt = POINT::default();
        let mut rc = RECT::default();
        // SAFETY: foreground window handle and stack structs.
        let left = unsafe {
            if GetCursorPos(&mut pt) == 0 || ScreenToClient(hwnd, &mut pt) == 0 || GetClientRect(hwnd, &mut rc) == 0 {
                return None;
            }
            GetAsyncKeyState(i32::from(VK_LBUTTON)) < 0
        };
        let w = (rc.right - rc.left).max(1) as f32;
        let h = (rc.bottom - rc.top).max(1) as f32;
        Some(OverlayPointer { x: pt.x as f32, y: pt.y as f32, client: (w, h), left })
    }
    #[cfg(not(windows))]
    {
        None
    }
}

#[cfg(test)]
static TEST_WHEEL_ACCUM: std::sync::atomic::AtomicI32 = std::sync::atomic::AtomicI32::new(0);

pub fn overlay_wheel_notches(consume: bool) -> i8 {
    #[cfg(test)]
    {
        let accum = TEST_WHEEL_ACCUM.load(Ordering::Relaxed);
        let notches = (accum / 120).clamp(i32::from(i8::MIN), i32::from(i8::MAX)) as i8;
        if consume && notches != 0 {
            TEST_WHEEL_ACCUM.fetch_sub(i32::from(notches) * 120, Ordering::Relaxed);
        }
        if notches != 0 {
            return notches;
        }
    }
    if !consume {
        return 0;
    }
    crate::settings::pointer::take().map_or(0, |p| p.wheel.clamp(i32::from(i8::MIN), i32::from(i8::MAX)) as i8)
}

#[cfg(test)]
static TEST_CAPTURED: AtomicBool = AtomicBool::new(false);
#[cfg(test)]
static TEST_CURSOR_SYNC: AtomicBool = AtomicBool::new(false);
#[cfg(test)]
static TEST_LMB_HELD: AtomicBool = AtomicBool::new(false);
#[cfg(test)]
static TEST_MOUSE_DX: std::sync::atomic::AtomicI32 = std::sync::atomic::AtomicI32::new(0);

#[cfg(test)]
pub(crate) fn set_captured_for_test(on: bool) {
    let was = TEST_CAPTURED.swap(on, Ordering::Relaxed);
    if was && !on {
        TEST_CURSOR_SYNC.store(true, Ordering::Relaxed);
    }
    crate::mouselook::set_captured(std::ptr::null_mut(), on);
}

#[cfg(test)]
pub(crate) fn take_need_cursor_sync_for_test() -> bool {
    TEST_CURSOR_SYNC.swap(false, Ordering::Relaxed)
}

#[cfg(test)]
pub(crate) fn feed_mouse_for_test(lmb_down: bool, delta: i32) {
    TEST_LMB_HELD.store(lmb_down, Ordering::Relaxed);
    TEST_MOUSE_DX.store(delta, Ordering::Relaxed);
    if delta != 0 || lmb_down {
        super::note_kbm_activity();
    }
}

#[cfg(test)]
pub(crate) fn test_lmb_held() -> bool {
    TEST_LMB_HELD.load(Ordering::Relaxed)
}

#[cfg(test)]
pub(crate) fn test_mouse_dx() -> i32 {
    TEST_MOUSE_DX.load(Ordering::Relaxed)
}

#[cfg(test)]
pub(crate) fn sheet_wheel(open: bool, wparam: usize) -> bool {
    if !open {
        return false;
    }
    let delta = ((wparam >> 16) as u16 as i16) as i32;
    TEST_WHEEL_ACCUM.fetch_add(delta, Ordering::Relaxed);
    true
}
