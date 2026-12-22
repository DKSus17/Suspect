# VIctory Suspect

VIctory Bogdy for NVIDIA cards only, with its own launcher. Español: [README.es.md](README.es.md).

It is a modified version of [VIctory Bogdy](https://git.victorybogdy.com/victory-bogdy/victory-bogdy) V2.5.0, a
compatibility layer that runs the title on Windows x64. You need your own copy of the game: no game files are included,
and NVIDIA's DLSS files are not either.

- **Download**: `VIctory-Suspect-Launcher.exe`, in [Releases](https://git.victorybogdy.com/victory-bogdy/victory-suspect/releases).
  The launcher downloads the engine by itself.
- Install and play: [docs/v1.0/README.txt](../../docs/v1.0/README.txt)
- What is in it and what still fails: [docs/v1.0/notes.md](../../docs/v1.0/notes.md)
- What has been tried and measured (in Spanish): [TEST_RESULTS.md](../../TEST_RESULTS.md)
- Changes (in Spanish): [CHANGELOG.md](../../CHANGELOG.md)
- Credits: [engine/NOTICE.md](../../engine/NOTICE.md) and [launcher/NOTICE.md](../../launcher/NOTICE.md)
- Support us: https://www.patreon.com/suspectproject

| Folder | What it has |
|---|---|
| `engine` | The engine, `victory-suspect.exe` (Rust) |
| `launcher` | The launcher, `VIctory-Suspect-Launcher.exe` (Tauri 2, plain HTML) |
| `menu` | Our small change to Bogdy Menu, the optional mod menu |
| `scripts` | Build and package scripts |

## Build

On Windows x64 you need:

- PowerShell 7 (5.1 does not work) and Git.
- Visual Studio 2022 or its Build Tools, with C++ for desktop.
- Windows SDK 10.0.26100, for `rc.exe` and `dxc.exe`. The `dxc` of 10.0.19041 is too old; another one can be named in the
  `DXC` variable.
- Rust 1.98.1 through rustup. The engine asks for it by itself; for the launcher set `RUSTUP_TOOLCHAIN=1.98.1`.
- Internet the first time, for the Rust libraries.

The scripts ask Git for the commit. In an unpacked source ZIP, first run:

```powershell
git init
git add -A
git -c user.name=build -c user.email=build@localhost commit -m source
```

Then:

```powershell
pwsh -ExecutionPolicy Bypass -File scripts\build-engine.ps1
$env:RUSTUP_TOOLCHAIN = '1.98.1'
pwsh -ExecutionPolicy Bypass -File scripts\build-launcher.ps1 -NoMenu
```

The engine goes to `build\engine` and the launcher to `dist\launcher`. `-NoMenu` leaves the mod menu out; to bring it, first
run `scripts\build-menu.ps1` ([menu/README.md](../../legacy/1.x/menu/README.md)).

To make the engine's ZIP, which the launcher installs:

```powershell
pwsh -ExecutionPolicy Bypass -File scripts\package-engine.ps1 -Artifact <folder in build\engine> -RuntimeDlls <the published VIctory-Suspect-v1.0.0.zip, unpacked>
```

## Licence

GPL-3.0-or-later ([LICENSE](../../LICENSE)). Not related to Rockstar Games, Take-Two, Microsoft or NVIDIA.
