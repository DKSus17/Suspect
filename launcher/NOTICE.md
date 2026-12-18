# VIctory Suspect Launcher — third-party notices

VIctory Suspect, NVIDIA Edition, is developed by Suspect. Launcher and engine are based on VIctory
Bogdy (GPL-3.0-or-later). The credits below are the original's and are kept as they were; some name
parts this edition does not have.

The launcher is GPL-3.0-or-later. It ships no third-party binaries; the files below are fetched from
their publishers when needed, each checked against a pinned SHA-256 (or, for the Visual C++ runtime,
Microsoft's Authenticode signature), and stay under their own licences.

## Runtimes fetched for the game

- Microsoft DirectX Agility SDK 1.620.2 (`D3D12Core.dll`), NuGet `Microsoft.Direct3D.D3D12` — Microsoft licence.
- Microsoft Visual C++ Redistributable x64 (`vc_redist.x64.exe`) — Microsoft licence.
- AMD FidelityFX SDK 2.4.0 signed binaries (FSR) — AMD licence (redistribution in binary form with its notice).
- SDL 3.4.22 (`SDL3.dll`) — zlib licence.
- NVIDIA Streamline 2.14.16 — MIT; NVIDIA DLSS, DLSS Ray Reconstruction, DLSS Frame Generation and Reflex
  libraries — NVIDIA RTX SDKs licence (shown before the download). Fetched only for NVIDIA cards.

## Mod menu (optional, F2)

The launcher brings it inside and puts it in the player's `mods` folder when it is turned on, with the
licence texts in `mods\BogdyMenu\licenses`.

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

- The Linux build (experimental, `launcher/src-tauri/src/{platform,linux,pcinfo_linux}.rs`, `launcher/linux/`) follows the
  Linux layer of the launcher of skuza-oss/vodka v0.7.3 (`launcher/src-tauri/src/platform/linux`, GPL-3.0): Linux
  folders by the XDG rules, a start through the package's own script under Proton, the hardware read from
  /sys, /proc and the system's tools, and the Proton choice. The code here is written again for this launcher.
  Linux run scripts: see the release's own NOTICE (Mhyster/vodka-linux-amd, XiRIseven, LarpCity, HadesX23).

- Fetching only the needed entries of NVIDIA's Streamline archive by HTTP ranges follows Androtim's
  MiniXS `get-dlss`.
- The engine of V2.2 and later is built on earlier open-source work credited in that release's own NOTICE.
