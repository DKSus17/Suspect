// SPDX-License-Identifier: GPL-3.0-or-later
// The launcher's icon (window, taskbar, program file) is branding/victory-suspect.ico, copied to
// icons/icon.ico where Tauri looks for it. The mod menu is not built into the program: it comes in the
// engine package (src/mods.rs).

/// The largest PNG inside an .ico file: the window icon a Linux build needs (`icons/icon.png`).
fn largest_png(ico: &[u8]) -> Option<Vec<u8>> {
    const PNG: [u8; 8] = [0x89, b'P', b'N', b'G', 0x0D, 0x0A, 0x1A, 0x0A];
    let count = usize::from(u16::from_le_bytes([*ico.get(4)?, *ico.get(5)?]));
    let mut best: Option<(u32, Vec<u8>)> = None;
    for i in 0..count {
        let e = ico.get(6 + i * 16..6 + i * 16 + 16)?;
        let width = if e[0] == 0 { 256 } else { u32::from(e[0]) };
        let size = u32::from_le_bytes([e[8], e[9], e[10], e[11]]) as usize;
        let at = u32::from_le_bytes([e[12], e[13], e[14], e[15]]) as usize;
        let data = ico.get(at..at.checked_add(size)?)?;
        if data.starts_with(&PNG) && best.as_ref().is_none_or(|(w, _)| width > *w) {
            best = Some((width, data.to_vec()));
        }
    }
    best.map(|(_, d)| d)
}

fn main() {
    let logo = std::path::Path::new("..").join("branding").join("victory-suspect.ico");
    let icon = std::path::Path::new("icons").join("icon.ico");
    let bytes = std::fs::read(&logo).expect("launcher-linux/branding/victory-suspect.ico");
    assert!(bytes.starts_with(&[0, 0, 1, 0]), "victory-suspect.ico is not an .ico file");
    if std::fs::read(&icon).ok().as_deref() != Some(bytes.as_slice()) {
        std::fs::create_dir_all("icons").expect("icons folder");
        std::fs::write(&icon, &bytes).expect("write the icon");
    }
    if std::env::var("CARGO_CFG_TARGET_OS").is_ok_and(|os| os != "windows") {
        let png = largest_png(&bytes).expect("victory-suspect.ico holds no PNG");
        let file = std::path::Path::new("icons").join("icon.png");
        if std::fs::read(&file).ok() != Some(png.clone()) {
            std::fs::write(&file, &png).expect("write icons/icon.png");
        }
    }
    println!("cargo:rerun-if-changed=../branding/victory-suspect.ico");
    println!("cargo:rerun-if-changed=../ui");
    // The program's Windows manifest: Tauri's (Common Controls 6) plus asInvoker, Windows 10/11 and the
    // DPI mode tao asks for when it starts (windows-app-manifest.xml).
    println!("cargo:rerun-if-changed=windows-app-manifest.xml");
    let windows = tauri_build::WindowsAttributes::new().app_manifest(include_str!("windows-app-manifest.xml"));
    tauri_build::try_build(tauri_build::Attributes::new().windows_attributes(windows)).expect("tauri-build");
}
