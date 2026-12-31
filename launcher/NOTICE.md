# Suspect Launcher — third-party notices

Suspect is developed by the Suspect project. This launcher is a version, modified by the Suspect project since
2026-12-16, of the launcher of VIctory Bogdy V2.5.0 (GPL-3.0-or-later). The credits that came with it are kept
below; some name parts this program does not have. Its files and folders have new names since 3.0.0
(`Suspect-Launcher.exe`, `suspect-classic.exe`, `%LOCALAPPDATA%\Suspect`); those of before
(`VIctory-Suspect-Launcher.exe`, `victory-suspect.exe`, `%LOCALAPPDATA%\VIctorySuspect`) are still found.

The launcher is GPL-3.0-or-later. It is a single program: its own code and the Rust libraries compiled into it
(their licences come with each release). The other files below come in the engine's package or from the player, and
stay under their own licences.

Since 3.0.0 the launcher has no mods in it and downloads none, and the files of those that the launchers of 2.x had
inside are no longer in this source. They are in that of v2.4.0 (https://github.com/DKSus17/Suspect/tree/v2.4.0): their
notices in its `launcher/NOTICE.md`, our changes to VISE in `vise/suspect.patch`, and the complete source of the Spotify
Radio setup (GPL-3.0-or-later) in `launcher/community-src/spotify-radio-2.0.1`. That setup is the same file in every
launcher from 2.0.0 to 2.4.0, and shows its own licences. The licence texts of the others are in the folder of each engine
that has them.

Since 3.0.0 the launcher starts two engines. Suspect Classic is Suspect's own engine, of the package below.
Suspect Native is another program, a modified version of Darner, with a section of its own further down.

## In the engine's package (Suspect Classic)

The launcher downloads the engine's package (`Suspect-Classic-<version>.zip`) from Suspect's own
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
- The difference between NVIDIA's DLSS 5 model and its openNR build for RTX 20, 30 and 40
  (`dlss-nr-compat\opennr-310.9.16.delta`), since 3.0.0. The launcher makes the build from the two on the player's PC
  and checks its SHA-256. The build was made with openNR (https://github.com/clshortfuse/openNR, MIT), Copyright (c)
  2026 Carlos Lopez Jr., which is not part of this project and does not endorse it. What the difference holds of
  NVIDIA's model is NVIDIA's, under its licence and not under the GPL.

## VIrage

VIrage is the benchmark that the Benchmarks page runs. It is no part of the launcher and none of this project: the
launcher downloads it only when you ask for it, as published by its authors, from
https://github.com/VIrage-bench/VIrage/releases (version 1.0.1, headless), checks its SHA-256 and keeps it beside its
own data. VIrage 1.0.1, Copyright (C) 2026 The VIrage & BenchFlight contributors, is GPL, version 3 or later; its
package carries its licence, its notices and the address of its source (https://github.com/VIrage-bench/VIrage). Its
results stay on your PC unless you send them yourself.

## Suspect Native

Suspect Native is no part of the launcher and none of Suspect's own engine. It is a separate program that the
launcher downloads as one file from Suspect's own releases (`Suspect-Native-<version>.exe`), checks
against its SHA-256, puts in a folder of its own (`native`, as `suspect-native.exe`) and starts. It has
releases of its own.

**What it is.** Suspect Native 3.2.2 is a **modified version of Darner** (Darner Native v2026.12.28.01, by
TrustNo1 and its contributors, https://git.gtahub.st/TrustNo1/Darner, commit
`738fa445bb6b646a024bc0aa9401339d7f14f081`, GPL-3.0-or-later). Modified by the Suspect project from 2026-12-26 to 2026-12-30. What
was changed: the names that the program, its windows, its logs, its messages and its menu texts show ("SUSPECT NATIVE"
and "Suspect" where Darner's stood); the look of its windows and menus, its icon and its version resource; the names
of its program and of its log files; its version number, which is Suspect's own; a start without a window of its own for the work before the game, which this
launcher shows in its own window instead; and it does not ask Darner's site for new versions. Its switches have
our name (`SUSPECT_NATIVE_*`, `DARNER_*` in Darner and in our 3.0.0), and so do the packages it is made of and the parts it writes
beside itself. The Suspect project added frame generation with MVFG (from ps5-mvfg by Swordpdf, brought to the PC by Yve
(Omnicrash), GPL-3.0-or-later, by way of Suspect Classic), the motion of moving shadows with AMD's frame generation (after
LarpCity and Amelo32's larp), the interface's own picture at 3840x2160 (after lixonik's work for Vodka), changes for a
benchmark's module and for some settings and messages, and parts brought from other GPL-3.0-or-later ports, among them
Tequila by recompdev, Hustler-AMD by notpyrodonkey, PengVIn, Victory Bogdy by ByBogdy and clancy-larp by ka1qux. Suspect
Native's unlock of 3x and more on RTX 40 comes from Darner and was first written by ZerefDragnee1l. Its own `NOTICE.md` names
each one and where it comes from. It is our build and not a release of Darner's: Darner's authors did not
make it, do not sponsor or endorse it and do not answer for it. Its problems are reported to us. It makes the game's
programs on the player's PC from the player's own copy of the game, and has no file of a game in it.

**Its source (GPL-3.0, section 6).** The complete corresponding source of that file, with those changes, comes with
every release of ours that has the file, as `Suspect-Native-<version>-source.zip`. The changes alone are
`native/vibration.patch`, `native/identity.patch`, `native/switches.py`, `native/names.py`, `native/features.patch` and the other `.patch` files in `native/`, in this program's source, and Darner's own source is at https://git.gtahub.st/TrustNo1/Darner
(tag `v2026.12.28.01`). How to build it is in `scripts/build-native.ps1`.

**Its licence and credits.** Darner's `LICENSE`, `NOTICE.md`, `CREDITS.md` and `THIRD-PARTY-NOTICES.md`, and the
`LICENSE` and `THIRD-PARTY.md` of the TrueKeys in it, go with the file word for word (the build puts them in
`licenses`). They are the complete list, and they win over this summary. The projects they name:

- **Darner** by TrustNo1 and everybody in its `CREDITS.md` — GPL-3.0-or-later. That file credits the fps increase of
  the native version to mitto#8477, and how NVIDIA's Frame Warp runtime is called to chasmlol's open-source work.
- **Hustler** by CoinTosser (`git.gtahub.st/skodar/CoinTosser`) — GPL-3.0-or-later: the game as a Windows program of
  its own, which Darner's native version is built on. The parts below it come from **larp** by CNF (commit `1c2a608`)
  and **LarpCity** (`github.com/larpcity/larp`), both GPL-3.0-or-later.
- **VI-Patch** by ZiZc3 (`github.com/ZiZc3/VI-Patch`): one of the effect switches, by way of VIda.
- **VIctory** by Marvisak and contributors (`github.com/Marvisak/VIctory`) — GPL-3.0-or-later — and its forks:
  VIctory-xmem (lobomfz), victory-8gb (CuteBooty), VIctory-Hydra (ToLIManl), ReVIctory (staticman256), DexNom's VIctory,
  VIctory-RTX and longroad; commits by cool_fox and Bruno Magalhães; FoxHound.
- **TrueKeys** by FiveNine (https://github.com/FiveNine/truekeys, version 0.6.2, commit `4393c80`) — GPL-3.0-only: the
  keyboard and mouse controls, the prompts with keys and the mouse camera. A program that has TrueKeys in it is under
  the GPL version 3. With it: **Kenney**'s Input Prompts 1.5a (www.kenney.nl) — CC0 1.0; the bindings editor ported from
  **ClearW0lf**'s truekeys editor — GPL-3.0-or-later, used under version 3; and letters made from the outlines of
  **DejaVu Sans Bold** — Bitstream Vera Fonts licence, with the DejaVu changes in the public domain.
- **Vodka** by skuza (`git.gtahub.st/skuza/vodka`, also `github.com/skuza-oss/vodka`) — GPL-3.0-or-later: many parts,
  each named in Darner's `NOTICE.md` with whoever contributed it there. Its Frame Warp is adapted from **tomk134's
  vodka-fw** (https://github.com/tomk134/vodka-fw) — GPL-3.0-or-later.
- The rain fix of **Enlil** — GPL-3.0-or-later — based on **KetcappDev**'s Universal Rain Fix — MIT — in kGierek's
  rebase, from Vodka 0.8.1.
- **DropItLikeItsHot** (`RicerBoy/DropItLikeItsHot`) — GPL-3.0-or-later: shader translator speedups.
- **SAS CNF LARP LAUNCHER** 1.4.2, by SASKOMANDO — GPL-3.0: the camera's turn limit, taken as the patch in LarpCity
  pull request 3362 by moistman7.
- **ImpulseTriggersVI** by okone1995 (`github.com/okone1995/ImpulseTriggersVI`) — GPL-3.0, and GPL-3.0-or-later from
  its version 0.2.0: Xbox impulse triggers. It adapts parts of gta6master and DriveLab — MIT.
- **worldsmith by worldsmithh** and the worldsmith contributors, WorldSmithTrainerVI
  (https://git.gtahub.st/WorldSmith/WorldSmithTrainerVI) — GPL-3.0-or-later: the trainer. Its attribution notice, kept
  as its section 7(b) additional term asks:

  > worldsmith (this menu, its features, its loader, its installer scripts, and the addresses, signatures and methods worked out for it) is by **worldsmithh and the worldsmith contributors** (<https://git.gtahub.st/WorldSmith/WorldSmithTrainerVI>). Banner, logo and menu theme art by **Cavs**. Licence: GPL-3.0-or-later. Code and facts it takes from other projects keep their own credits and licences, named in the code and in the README.
  >
  > Additional term (GPL-3.0 section 7(b): preservation of author attributions): every copy, fork, port, translation, adaptation or other work that takes code, addresses, signatures, methods or texts from this source must keep this notice and must visibly credit **"worldsmith by worldsmithh"** (and **Cavs** where the art is used) in its documentation and in its about / credits text, including any in-game credits screen.

  By Darner's notice, no art of it is used.
- **Menyoo DX12** by joeplenty (https://github.com/joeplenty/menyoo-dx12) — MIT, Copyright (c) 2026 joeplenty: Online,
  and the trainer's weapon list.
- **Meritline** by SumoNoir (iamdopamine, https://github.com/iamdopamine/Meritline) — MIT, Copyright (c) 2026 SumoNoir:
  achievements.
- reflex2-framewarp-reshade by **chasmlol** (`github.com/chasmlol/reflex2-framewarp-reshade`) — MIT, Copyright (c) 2026
  chasmlol: a reference for NVIDIA Reflex Frame Warp. By Darner's notice, no code was copied.
- BCPack BC2 constants and reconstruction — MIT, Copyright (c) 2026 Xbox2Windows contributors.
- NVIDIA Image Scaling SDK 1.0.3 — MIT, Copyright (c) 2022 NVIDIA CORPORATION & AFFILIATES.
- D3D12 Memory Allocator — MIT, Copyright (c) 2019-2026 Advanced Micro Devices, Inc. Its licence is in Darner's source
  (`crates/darner-gpu/d3d12ma`), not in Darner's `THIRD-PARTY-NOTICES.md`.
- libdeflate 1.27 — MIT, Copyright 2016 Eric Biggers, Copyright 2024 Google LLC — and Opus 1.5.2 — BSD 3-clause,
  Copyright 2001-2023 Xiph.Org, Skype Limited, Octasic, Jean-Marc Valin, Timothy B. Terriberry, CSIRO, Gregory Maxwell,
  Mark Borgerding, Erik de Castro Lopo, Mozilla, Amazon. Their licences are in Darner's source (`native/third-party`).

**Files of others that are not in it.** Darner's notice names four redistributable SDKs, each under its own licence:

- Microsoft DirectX Agility SDK 1.620.2 (`D3D12Core.dll`) — Microsoft licence. This one is carried inside the file,
  which writes it beside itself; its licence text goes with the file (`microsoft-d3d12-license.txt`).
- NVIDIA DLSS and Streamline, AMD FidelityFX (FSR), and Intel XeSS (frame generation: `libxess_fg.dll`, `libxell.dll`,
  Intel Simplified Software License). They are not in the file and not in the launcher. On an NVIDIA
  card the launcher gives Suspect Native the DLSS and Streamline files that a Suspect Classic version already has, and
  the DLSS 5 file for the card. They stay in Native's folder when that version is deleted.
  Otherwise, when the player asks, Suspect Native fetches them from NVIDIA's, AMD's and Intel's own GitHub and checks
  them (`suspect-native.exe get-dlss`, `get-fsr`, `get-xess`). NVIDIA, AMD and Intel do not sponsor or endorse this program.
- SDL3 — zlib licence. It is not in the file and nothing downloads it.

NVIDIA's Frame Warp runtime (`nvngx_latewarp.dll`) is not included and not downloaded.

## Not included

- The openNR build of the DLSS 5 file for RTX 20, 30 and 40 as a whole file: the engine brings only the difference
  named above. An engine without it takes the player's own copy, which the launcher looks for and checks. It downloads
  nothing.
- Packages of versions before 2.2.1 have none of NVIDIA's files. For those the player gives the launcher NVIDIA's own
  files (the Streamline SDK ZIP from NVIDIA's page, or another installation); it checks them against pinned SHA-256s.
- Microsoft Visual C++ Redistributable x64 — Microsoft licence. The launcher checks that it is installed and
  says how to install it from Microsoft.
- MFG Unlocker by dashdogy — MIT. It is not included or downloaded: the player gives their own copy, and the launcher
  copies it to the engine's folder. Suspect Native, from 3.2.0 on, is told where that copy is on an RTX 20 or 30, unless the
  player turned it off.
- Mods. The player gives their own, and the launcher copies them to the mods folder. Each one stays under its own licence.

## Typeface

The window's texts are set in **Inter** by The Inter Project Authors (https://github.com/rsms/inter), Copyright 2016
The Inter Project Authors — SIL Open Font License 1.1. The font is inside the launcher with its licence text beside it
(`ui/fonts/Inter-LICENSE.txt` in this program's source).

## Images

The background and the emblem of the window were made with OpenAI's image model for Suspect.

## Ported code

- The engine of 2.0.0 is that of larp-more-better v0.8.1 (commit `ec5b73a`, its launcher `dae869d`), GPL-3.0-or-later,
  https://github.com/larp-more-better/larp-more-better; its authors and history are in `engine/docs/upstream/CREDITS.md`. From its launcher come,
  modified by Suspect in December 2026 (rewritten for this launcher's modules, its settings file, its texts and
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

- What the launcher says of a card for the two engines (`src-tauri/src/gpu.rs`, December 2026) takes from
  **Larp More Better v0.9.0 "Moonshot"** (https://github.com/larp-more-better/larp-more-better, GPL-3.0-or-later), from its
  launcher: a card's maker by its PCI number (`launcher/apps/larp-launcher/src/discover.rs`, `gpu_vendor_name`), the names
  of AMD's and Intel's generations (`detect_gpu_arch`), and the oldest AMD and Intel drivers it warns about before its
  native start (`native_preflight.rs`, `driver_check`). AMD's card numbers by generation are those of Darner
  v2026.12.25.01 (`native/crates/darner-pc/src/render/card.rs`, `Radeon::of`), GPL-3.0-or-later.

- By pull request to this project (GPL-3.0-or-later): rohKane (112), Suspect Native's shader cache in the folder the player
  chooses (`src-tauri/src/tools/shader_cache.rs` and what goes with it), and (113) the MFG Unlocker by the card Suspect Native
  draws with; sikrohytv125 (117, 129), "Reset all" with its undo for Suspect Native (`src-tauri/src/native_settings.rs`); klizas (https://github.com/klizas), the Linux launcher's scripts
  (`launcher/linux/`).

## Ideas and prior work

- Starting Suspect Native and following it (`src-tauri/src/native.rs`, December 2026) is written for this launcher over
  Darner's own commands. The way a launcher hands a start on to this engine and tells how far it is was first done by
  **Polka** by tomk134 and GASBOGAMES (https://github.com/polka-port/polka, GPL-3.0-or-later;
  `native/apps/game/src/polka_core.rs`), which was studied for it. Polka's own credits name, among others, LarpSandwich
  Native (MochaMishu) and Clyxly Native (tikD1337).

- Trying again, for some seconds, a rename that another program holds up during an update (`src-tauri/src/update.rs` and
  `selfupdate.rs`), and keeping the marker for the traces of a lost card until the game is there, for three starts at most
  (`src-tauri/src/engine.rs`), follow Coroq 1.5.1 by the Coroq contributors (commits `f3e42d5b`, `29a4f14d`, `4bbeb3e6`,
  `7615a905`, `4726387b` and `bb2ac3b4`; and `064e0dae`), GPL-3.0-or-later. The code here is our own.
- The Linux build (experimental, `launcher/src-tauri/src/{platform,linux,pcinfo_linux}.rs`, `launcher/linux/`) follows the
  Linux layer of the launcher of skuza-oss/vodka v0.7.3 (`launcher/src-tauri/src/platform/linux`, GPL-3.0): Linux
  folders by the XDG rules, a start through the package's own script under Proton, the hardware read from
  /sys, /proc and the system's tools, and the Proton choice. The code here is written again for this launcher.
  Linux run scripts: see the release's own NOTICE (Mhyster/vodka-linux-amd, XiRIseven, LarpCity, HadesX23).

- Suspect Boost (`launcher/src-tauri/src/boost.rs`): the idea of closing what holds the card's memory before a game and
  of opening it again after it is that of OSPDavid/modo-vram (MIT) and Codectory/AutoActions (GPL-3.0). What
  IgorMundstein/WinMemoryCleaner and henrypp/memreduct (both GPL-3.0) do to Windows' memory lists was studied and left
  out. No code of the four is in the launcher.
- Fetching only the needed entries of NVIDIA's Streamline archive by HTTP ranges follows Androtim's
  MiniXS `get-dlss`.
- The engine of V2.2 and later is built on earlier open-source work credited in that release's own NOTICE.
