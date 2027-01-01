![Suspect · Development](media/dev.svg)

[Home](../README.md)  ·  [Guides](README.md)  ·  [Releases](https://github.com/DKSus17/Suspect/releases)

# Build from source on Windows

For a ready-to-play package, follow [Installation](INSTALLATION.md). These instructions cover the Windows x64 build scripts. To build the launcher on Linux, follow the [Linux launcher guide](../launcher/linux/README.md).

## Prerequisites

- Git and PowerShell 7. Windows PowerShell 5.1 is unsupported.
- Visual Studio 2022 or Build Tools with **Desktop development with C++**.
- Windows SDK 10.0.26100 for `rc.exe` and `dxc.exe`. The 10.0.19041 compiler is too old. Set `DXC` to an alternate compiler path if needed.
- Rust 1.98.1 via rustup with the `x86_64-pc-windows-msvc` target. The [engine toolchain](../engine/rust-toolchain.toml) pins this version.
- WebView2 to run the launcher.
- Internet access for the first dependency download.

## Build the engine and launcher

Use a clean checkout. The scripts use the Git commit for build metadata. If you extracted a source ZIP, initialize Git in a clean source-only folder and commit the source before building. Run these commands from the repository root in PowerShell 7.

```powershell
pwsh -File .\scripts\build-engine.ps1
$env:RUSTUP_TOOLCHAIN = '1.98.1'
pwsh -File .\scripts\build-launcher.ps1
```

The engine goes under `build\engine`. The launcher goes under `dist\launcher`. Check the generated `build-info.json` for the source revision.

These developer builds do not include the gameplay training step of the PGO release. That step is in [build-engine-pgo.ps1](../scripts/build-engine-pgo.ps1). See the [engine credits](../engine/NOTICE.md) and [launcher credits](../launcher/NOTICE.md) before you distribute a build. Do not include game files, personal data or NVIDIA DLSS binaries.

## Older versions

The 1.x sources and their scripts are kept for reference in [legacy/1.x](../legacy/1.x). Since 3.0.0 no mod is built or packaged.

## Preview the interface

With Node.js installed, run `node launcher/ui-preview/serve.mjs` from the root and open [the English preview](http://127.0.0.1:4173/?lang=en). It uses sample data. Stop the local server with Ctrl+C.

---

[← All guides](README.md) &nbsp; · &nbsp; [GitHub Actions →](AUTOMATION.md)
