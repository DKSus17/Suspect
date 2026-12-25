# VIctory Suspect Launcher — third-party notices

VIctory Suspect, NVIDIA Edition, is developed by Suspect. This launcher is a version, modified by Suspect since
2026-12-16, of the launcher of VIctory Bogdy V2.5.0 (GPL-3.0-or-later). The credits that came with it are kept
below; some name parts this edition does not have.

The launcher is GPL-3.0-or-later. It is a single program: its own code, the Rust libraries compiled into it
(their licences come with each release) and VISE (below). The other files below come in the engine's package
or from the player, and stay under their own licences.

## In the engine's package

The launcher downloads the engine's package (`VIctory-Suspect-Engine-<version>.zip`) from VIctory Suspect's own
releases and checks its SHA-256, or the player adds it from a local ZIP. Its third-party runtimes were each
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

## Not included

- The openNR build of the DLSS 5 file for RTX 20, 30 and 40 (https://github.com/clshortfuse/openNR, MIT), which is
  not NVIDIA's. The launcher looks for the player's own copy, checks it and downloads nothing.
- Packages of versions before 2.2.1 have none of NVIDIA's files. For those the player gives the launcher NVIDIA's own
  files (the Streamline SDK ZIP from NVIDIA's page, or another installation); it checks them against pinned SHA-256s.
- Microsoft Visual C++ Redistributable x64 — Microsoft licence. The launcher checks that it is installed and
  says how to install it from Microsoft.

## SUSPECT Menu (VISE, story mode only)

It is inside the launcher, which puts it in the folder of the engine that plays while it is on (it is, unless the
player turns it off), with the licence texts named here in that folder's `community`.

- VISE 0.9.5 by letilav0 (https://github.com/letilav0/VISE) — MIT (`VISE-0.9.5.txt`). Its menu is a build modified by
  VIctory Suspect, with this program's name and colours, and so is its keyboard and mouse plugin, with a shorter list
  of the programs it waits in (`vise/suspect.patch`); they are not letilav0's own builds.
- In the menu: Dear ImGui by Omar Cornut, Kerosene by ACDevkit, a port of bcpack-rs by Ahmet Dedeler and tables of
  Microsoft's silicon-rans — MIT (`VISE-menu-credits.txt`) — and Austin Appleby's MurmurHash3 — public domain.
- Glyphs of the Roboto Medium typeface by Google, in VISE's `ui_kit_atlas.png` — Apache License 2.0
  (`Roboto-Apache-2.0.txt`, with the licences of each release).
- ViceHook by Ethan Aldrich (https://github.com/0x000NULL/vicehook) — MIT (`vicehook.txt`): its story catalog and its
  research of the story are in VISE. The file `ViceHook.dll` is VISE's own, by letilav0, made to work with plugins
  written for ViceHook.
- Luau by Roblox Corporation and Lua.org, PUC-Rio — MIT (`Luau.txt`).

Optional, and in none of our packages: Kerosene 0.14.0 by ACDevkit and its contributors
(https://github.com/ACDevkit/Kerosene) — MIT (`Kerosene-MIT.txt`). When the player asks for it, the launcher
downloads the release its author publishes, checks its SHA-256 and takes the plugin and its data only, with the
notices of what it is made of (`Kerosene-THIRD-PARTY.txt`).

Optional too, and only when the player asks for them:

- VI Emotes 2.0.1 (https://github.com/skicarver522/VI-Emotes) — MIT, Copyright (c) 2026 VI Emotes Contributors
  (`VI-Emotes-MIT.txt`). The launcher downloads its authors' release and checks its SHA-256.
- Spotify Radio 2.0.1 by Alex Guale Muñoz and contributors (https://github.com/alexguale0508/LARP-SpotifyRadio) —
  GPL-3.0-or-later; its own `CREDITS.md` names everybody. The setup the launcher opens is a build made by VIctory Suspect,
  not its author's: most of it is inside the launcher, and its Node.js runtime (MIT, with the notices the setup shows)
  comes from the author's release, which the launcher downloads and checks.
  The setup's complete source, with our changes marked and how to build it, is in
  `launcher/community-src/spotify-radio-2.0.1` of this program's source, which comes with each release (`…-source.zip`).
- MFG Unlocker by dashdogy — MIT. It is not included or downloaded: the player gives their own copy.

## Images

The background and the emblem of the window were made with OpenAI's image model for VIctory Suspect.

## Ported code

- The engine of 2.0.0 is that of larp-more-better v0.8.1 (commit `ec5b73a`, its launcher `dae869d`), GPL-3.0-or-later,
  https://github.com/larp-more-better/larp-more-better; its authors and history are in `engine/docs/upstream/CREDITS.md`. From its launcher come,
  modified by VIctory Suspect in December 2026 (rewritten for this launcher's modules, its settings file, its texts and
  its checks): `src-tauri/src/tools/large_pages.rs` and `elevate.rs` (from its `large_pages.rs`), `pagefile.rs` (from
  `pagefile.rs` and `preflight.rs`), `notices.rs` (from `preflight.rs` and `discover.rs`), `achievements.rs` and
  `achievements/catalog.rs` (from `achievements.rs`), `mfg.rs` (from `mfg_unlocker.rs` and `mods/pe.rs`), the moving of
  `shader_cache.rs` (from `gui.rs`), and the command, variables and preparations of a start in
  `src-tauri/src/toml_start.rs` (from `frontier.rs`, `launch.rs` and `mods/vise.rs`). `snapshots.rs` follows the idea of its
  `store.rs`. The names, words and reasons of the options are those of its shared settings crate
  (`engine/crates/suspect-settings-core`), and some of their descriptions in `ui/options.js` are based on its texts.
- The import from other launchers (`src-tauri/src/elsewhere.rs`, `elsewhere/reading.rs` and `elsewhere/reading/coroq.rs`,
  December 2026) was written for this launcher, and takes from the sources of those projects how their files are named,
  laid out and worded, and what each one writes by default:
  - Tequila 0.6.0 (https://github.com/recompdev/tequila), GPL-3.0-or-later: its launcher's `config.rs`, `share.rs`, `bindings.rs` and
    `migrate.rs`, and the table of settings of its engine. What is read of VODKA (skuza-oss/vodka, GPL-3.0) is what
    Tequila's `migrate.rs` reads of it.
  - larp-more-better 0.8.1, GPL-3.0-or-later: `lmb_config.rs` for `lmb.toml`, and `migrate.rs` for how the files of 0.6 and before
    became one, which `lmb_06` follows.
  - Coroq 1.5.1, by the Coroq contributors (https://git.gtahub.st/InternalEXE/coroq), GPL-3.0-or-later: the settings of its
    engine (`engine/crates/coroq-hle/src/settings`) for `graphics.json` and `overlay.toml`, with their names, values, defaults
    and keys, and its launcher for where they are and for `settings`.
  - Kelvaroq, by the Kelvaroq contributors, GPL-3.0-or-later, which Coroq is a fork of: its files are read as Coroq reads them.
    Its own source was not at hand, and no real file of it has been tried.

- The warning about an old microcode on Intel Core desktop processors of the 13th and 14th generations (`src-tauri/src/gpu.rs`
  and `checks.rs`): the list of models, the number that corrects them and where Windows keeps it are from the launcher of
  Coroq 1.5.1 (commit `3f3040e2`), GPL-3.0-or-later, Copyright (C) 2026 the Coroq contributors. Written again in Rust, with
  texts of our own after theirs.

## Ideas and prior work

- Trying again, for some seconds, a rename that another program holds up during an update (`src-tauri/src/update.rs` and
  `selfupdate.rs`), and keeping the marker for the traces of a lost card until the game is there, for three starts at most
  (`src-tauri/src/engine.rs`), follow Coroq 1.5.1 by the Coroq contributors (commits `f3e42d5b`, `29a4f14d`, `4bbeb3e6`,
  `7615a905`, `4726387b` and `bb2ac3b4`; and `064e0dae`), GPL-3.0-or-later. The code here is our own.
- The Linux build (experimental, `launcher/src-tauri/src/{platform,linux,pcinfo_linux}.rs`, `launcher/linux/`) follows the
  Linux layer of the launcher of skuza-oss/vodka v0.7.3 (`launcher/src-tauri/src/platform/linux`, GPL-3.0): Linux
  folders by the XDG rules, a start through the package's own script under Proton, the hardware read from
  /sys, /proc and the system's tools, and the Proton choice. The code here is written again for this launcher.
  Linux run scripts: see the release's own NOTICE (Mhyster/vodka-linux-amd, XiRIseven, LarpCity, HadesX23).

- Fetching only the needed entries of NVIDIA's Streamline archive by HTTP ranges follows Androtim's
  MiniXS `get-dlss`.
- The engine of V2.2 and later is built on earlier open-source work credited in that release's own NOTICE.
