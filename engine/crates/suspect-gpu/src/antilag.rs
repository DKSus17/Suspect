//! AMD's Anti-Lag 2: AMD's driver holds the title's update thread at the start of a tick until the card can soon take the frame that tick makes, as
//! NVIDIA's does in [`crate::reflex`], which calls this where it has no driver of its own to ask.
//!
//! A try, for AMD's cards alone and off unless `SUSPECT_ANTILAG=1` is set (the setting for Reflex turns it off as well). While pictures are generated
//! it is off, for the driver would have to be told of each present what it shows. From Hustler-AMD's `antilag.rs` by notpyrodonkey
//! (GPL-3.0-or-later).
// The interface's numbers and structures are after that SDK's header, whose notice this is:
//
// This file is part of the Anti-Lag 2.0 SDK.
//
// Copyright (c) 2024 Advanced Micro Devices, Inc. All rights reserved.
//
// Permission is hereby granted, free of charge, to any person obtaining a copy
// of this software and associated documentation files (the "Software"), to deal
// in the Software without restriction, including without limitation the rights
// to use, copy, modify, merge, publish, distribute, sublicense, and/or sell
// copies of the Software, and to permit persons to whom the Software is
// furnished to do so, subject to the following conditions:
// The above copyright notice and this permission notice shall be included in
// all copies or substantial portions of the Software.
//
// THE SOFTWARE IS PROVIDED "AS IS", WITHOUT WARRANTY OF ANY KIND, EXPRESS OR
// IMPLIED, INCLUDING BUT NOT LIMITED TO THE WARRANTIES OF MERCHANTABILITY,
// FITNESS FOR A PARTICULAR PURPOSE AND NONINFRINGEMENT. IN NO EVENT SHALL THE
// AUTHORS OR COPYRIGHT HOLDERS BE LIABLE FOR ANY CLAIM, DAMAGES OR OTHER
// LIABILITY, WHETHER IN AN ACTION OF CONTRACT, TORT OR OTHERWISE, ARISING FROM,
// OUT OF OR IN CONNECTION WITH THE SOFTWARE OR THE USE OR OTHER DEALINGS IN
// THE SOFTWARE.

use std::ffi::c_void;
use std::sync::OnceLock;
use std::sync::atomic::{AtomicBool, Ordering::Relaxed};

use windows::Win32::Graphics::Direct3D12::ID3D12Device;
use windows::Win32::System::LibraryLoader::{GetModuleHandleW, GetProcAddress};
use windows::core::{GUID, HRESULT, Interface, s, w};

/// `IAmdExtAntiLagApi`.
const ID: GUID = GUID::from_u128(0x44085fbe_e839_40c5_bf38_0ebc5ab4d0a6);

/// `APIData_v1`.
#[repr(C)]
struct Mode {
    size: u32,
    version: u32,
    mode: u32,
    control: *const u8,
    control_length: u32,
    most_frames: u32,
}

const _: () = assert!(std::mem::size_of::<Mode>() == 32);

#[repr(C)]
struct Functions {
    unknown: [usize; 3],
    update: unsafe extern "system" fn(*mut c_void, *mut c_void) -> HRESULT,
}

/// The driver's object. It stays for the whole run.
struct Api(*mut *const Functions);

// SAFETY: AMD has its function called from the game's threads.
unsafe impl Send for Api {}
// SAFETY: as above.
unsafe impl Sync for Api {}

impl Api {
    fn new(device: &ID3D12Device) -> Result<Api, String> {
        type Create = unsafe extern "C" fn(*mut c_void, *const GUID, *mut *mut c_void) -> HRESULT;
        // SAFETY: the driver's own library, which is there with a device of its card; its function has AMD's signature.
        let api = unsafe {
            let module = GetModuleHandleW(w!("amdxc64.dll")).map_err(|_| "no driver of AMD's")?;
            let create = GetProcAddress(module, s!("AmdExtD3DCreateInterface")).ok_or("the driver has no interface for it")?;
            let create: Create = std::mem::transmute(create);
            let mut api = std::ptr::null_mut();
            create(device.as_raw(), &ID, &mut api).ok().map_err(|e| format!("the driver does not have it: {e}"))?;
            Api(api.cast())
        };
        if api.0.is_null() {
            return Err("the driver gives nothing for it".into());
        }
        match api.mode(false) {
            0 => Ok(api),
            answer => Err(format!("the driver does not take it: {answer:#010x}")),
        }
    }

    fn call(&self, what: *mut c_void) -> i32 {
        // SAFETY: the driver's object, whose fourth function takes the structure or nothing.
        unsafe { ((**self.0).update)(self.0.cast(), what) }.0
    }

    /// The driver's answer: 0 if it took it.
    fn mode(&self, on: bool) -> i32 {
        let mode = if on { 1 } else { 2 };
        let mut told = Mode { size: std::mem::size_of::<Mode>() as u32, version: 1, mode, control: std::ptr::null(), control_length: 0, most_frames: 0 };
        self.call((&raw mut told).cast())
    }

    /// The driver may hold the calling thread here.
    fn wait(&self) -> i32 {
        self.call(std::ptr::null_mut())
    }
}

/// Before a tick: the driver is told of a new choice, and may hold the calling thread.
pub(crate) fn hold(wanted: bool) {
    static ASKED: OnceLock<bool> = OnceLock::new();
    static API: OnceLock<Option<Api>> = OnceLock::new();
    static ON: AtomicBool = AtomicBool::new(false);
    if !*ASKED.get_or_init(|| std::env::var("SUSPECT_ANTILAG").is_ok_and(|v| v.trim() == "1")) {
        return;
    }
    let Some(host) = crate::host::host() else { return };
    let api = API.get_or_init(|| {
        if !host.is_amd() {
            return None;
        }
        Api::new(&host.device).inspect_err(|why| tracing::info!("Anti-Lag 2: not on this PC: {why}")).ok()
    });
    let Some(api) = api else { return };
    let want = wanted && !crate::xefg::on() && crate::dlssfg::generated_each() == 0;
    if want != ON.load(Relaxed) {
        let answer = api.mode(want);
        tracing::info!("Anti-Lag 2: {}, answer {answer:#010x}", if want { "on" } else { "off" });
        ON.store(want, Relaxed);
    }
    if want {
        api.wait();
    }
}
