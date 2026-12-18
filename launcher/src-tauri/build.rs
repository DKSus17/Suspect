// SPDX-License-Identifier: GPL-3.0-or-later
// The launcher's icon (window, taskbar, program file) is branding/victory-suspect.ico, copied to
// icons/icon.ico where Tauri looks for it. SUSPECT_MENU_ZIP names the mod menu's ZIP that goes inside
// the program (scripts/build-menu.ps1 makes it); without it the launcher offers no mod menu.

fn main() {
    let logo = std::path::Path::new("..").join("branding").join("victory-suspect.ico");
    let icon = std::path::Path::new("icons").join("icon.ico");
    let bytes = std::fs::read(&logo).expect("launcher/branding/victory-suspect.ico");
    assert!(bytes.starts_with(&[0, 0, 1, 0]), "victory-suspect.ico is not an .ico file");
    if std::fs::read(&icon).ok().as_deref() != Some(bytes.as_slice()) {
        std::fs::create_dir_all("icons").expect("icons folder");
        std::fs::write(&icon, &bytes).expect("write the icon");
    }
    println!("cargo:rerun-if-changed=../branding/victory-suspect.ico");
    println!("cargo:rerun-if-changed=../ui");
    println!("cargo:rerun-if-env-changed=SUSPECT_MENU_ZIP");
    let menu = std::env::var_os("SUSPECT_MENU_ZIP").filter(|v| !v.is_empty()).map_or(Vec::new(), |zip| {
        println!("cargo:rerun-if-changed={}", zip.to_string_lossy());
        std::fs::read(&zip).expect("SUSPECT_MENU_ZIP")
    });
    let out = std::path::PathBuf::from(std::env::var_os("OUT_DIR").expect("OUT_DIR"));
    std::fs::write(out.join("bogdy-menu.zip"), menu).expect("write the mod menu");
    tauri_build::build()
}
