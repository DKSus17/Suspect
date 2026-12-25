# VIctory Suspect Launcher — third-party notices

VIctory Suspect, NVIDIA Edition, is developed by Suspect. Launcher and engine are based on VIctory
Bogdy (GPL-3.0-or-later). The credits below are the original's and are kept as they were; some name
parts this edition does not have.

The launcher is GPL-3.0-or-later. It is a single program, its own code and the Rust libraries compiled into
it (their licences come with each release), with no third-party binaries beside it. The files below come in
the engine's package, from the player or, on Linux, from Microsoft, and stay under their own licences.

## In the engine's package

The launcher downloads the engine's package (`VIctory-Suspect-Engine-<version>.zip`) from VIctory Suspect's own
releases on GitHub and checks its SHA-256, or the player adds it from a local ZIP. Its third-party runtimes were each
checked against a pinned SHA-256 when it was made (its `licenses\THIRD-PARTY.txt` lists them):

- Microsoft DirectX Agility SDK 1.620.2 (`D3D12Core.dll`), NuGet `Microsoft.Direct3D.D3D12` — Microsoft licence.
- AMD FidelityFX SDK 2.4.0 signed binaries (FSR) — AMD licence (redistribution in binary form with its notice).
- SDL 3.4.22 (`SDL3.dll`) — zlib licence.
- Intel XeSS SDK 3.0.2 (`libxess.dll`, `libxess_fg.dll`, `libxell.dll`) — Intel Simplified Software License.
- NVIDIA Streamline SDK 2.14.16 with DLSS 310.9.16 (Super Resolution, Ray Reconstruction, Frame Generation) and
  Reflex, and the DLSS 5 model for RTX 50 of NVIDIA's RTX Remix 1.6.1, since 2.2.1. They are NVIDIA's signed files,
  unmodified, for NVIDIA cards only and not under the GPL. Copyright (c) NVIDIA CORPORATION. NVIDIA's licences come
  beside them: `dlss\nvngx_dlss.license.txt` (NVIDIA RTX SDKs License), `streamline\license.txt` and
  `streamline\reflex.license.txt`. NVIDIA does not sponsor or endorse this program.

Those up to 2.0.0-beta also hold the mod menu (below).

## Not included

- The openNR build of the DLSS 5 file for RTX 20, 30 and 40 (https://github.com/clshortfuse/openNR, MIT), which is
  not NVIDIA's. The player brings it.
- Packages of versions before 2.2.1 have none of NVIDIA's files. For those the player gives the launcher NVIDIA's own
  files (the Streamline SDK ZIP from NVIDIA's page, or another installation); it checks them against pinned SHA-256s.
- Microsoft Visual C++ Redistributable x64 — Microsoft licence. The launcher checks that it is installed and
  says how to install it from Microsoft.
- Microsoft D3DCompiler_47 (`d3dcompiler_47.dll`, Windows SDK), on Linux only — Microsoft licence. The
  launcher downloads the SDK cabinet from Microsoft, takes this one file from it and checks its SHA-256.

## Mod menu (optional, F2)

It comes in the engine's package as `mods\BogdyMenu-<version>-suspect.zip`, with its SHA-256 beside it and
its licence texts in `licenses\mod-menu`; it is never downloaded on its own. The launcher takes it from the
engine version that plays, up to 2.0.0-beta (or from another installed one), checks it against that SHA-256 and puts it in
the player's `mods` folder while it is on (it is, unless the player turns it off), with the licence texts in
`mods\BogdyMenu\licenses`.

- Bogdy Menu 1.0.0 by ByBogdy (https://git.victorybogdy.com/victory-bogdy/bogdy-menu) — MIT. Based on Kerosene
  by ACDevkit (MIT, © 2026 the Kerosene authors). This is a build modified by VIctory Suspect so that it knows
  `victory-suspect.exe` (`menu/suspect.patch`); it is not ByBogdy's own build.
- ViceHook by Ethan Aldrich — MIT; it contains MinHook by Tsuda Kageyu — BSD-2-Clause.
- NativeDB from ScriptHook VI (adapted) and place positions from GTADB.ORG (adapted) — CC BY 4.0.
- QR Code generator library by Project Nayuki — MIT. Model names from ViceViewerVI / OpenVI-CE — MIT.
- How the launcher turns it on and off (`mods.rs`) follows `menus.rs` of VIctory Bogdy's launcher.

## Images

The background and the emblem of the window were made with OpenAI's image model for VIctory Suspect.

## Ideas and prior work

- The Linux build (experimental, `launcher-linux/src-tauri/src/{platform,linux,pc_linux}.rs`, `launcher/linux/`) follows the
  Linux layer of the launcher of skuza-oss/vodka v0.7.3 (`launcher/src-tauri/src/platform/linux`, GPL-3.0): Linux
  folders by the XDG rules, a start through the package's own script under Proton, the hardware read from
  /sys, /proc and the system's tools, and the Proton choice. The code here is written again for this launcher.
  Linux run scripts: see the release's own NOTICE (Mhyster/vodka-linux-amd, XiRIseven, LarpCity, HadesX23).
- The Linux build of this launcher (`launcher-linux/src-tauri/src/{platform,linux,pc_linux}.rs`, `launcher/linux/`)
  follows VIctory Bogdy's Linux launcher layer (after skuza-oss/vodka v0.7.3, above) and the Linux scripts of
  VIctory Bogdy's engine package (`linux/common.sh`, `linux/setup.sh`: the Wine path rule, the folders named to
  Steam's runtime container, the Proton choice and the download of Microsoft's shader compiler, after
  XiRIseven, LarpCity and HadesX23). Parts of their code are reused with changes.
- klizas (https://github.com/klizas) brought the Linux launcher to this project and mended it under Proton, in the
  pull requests 1, 4, 5, 8, 9, 10 and 11 of DKSus17/Suspect (GPL-3.0-or-later): the start through umu-run, the start
  without the window, the descriptor heap, the game's own NVIDIA shader cache, the fault report switch and its checks on
  GitHub.
- On Linux, the game's own systemd scope, the driver version in the preparation's key and the hidden desktop
  entry for the game's window follow PengVIn's `run/spec.rs`, `run/driver.rs` and `install.rs`
  (GPL-3.0-or-later).
- On Linux, adding the launcher to Steam (`launcher-linux/src-tauri/src/steam.rs`: the binary `shortcuts.vdf`
  reader and writer, the shortcut's id, the Steam accounts) is ported from PengVIn's `install/steam.rs` and
  `install/steam/vdf.rs` (GPL-3.0-or-later), itself after larp-xmem's `steam_shortcut.py`.

- Fetching only the needed entries of NVIDIA's Streamline archive by HTTP ranges follows Androtim's
  MiniXS `get-dlss`.
- The engine of V2.2 and later is built on earlier open-source work credited in that release's own NOTICE.
