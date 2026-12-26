<p align="center"><img src="docs/media/banner.png" width="100%" alt="VIctory Suspect · NVIDIA Edition"></p>

<p align="center"><strong>VIctory Suspect v2.4.0 · NVIDIA Edition</strong><br>
Windows x64 &nbsp; · &nbsp; Game 1.0.2.1 &nbsp; · &nbsp; NVIDIA graphics</p>

<p align="center">
  <a href="https://github.com/DKSus17/Suspect/releases/latest"><img src="https://img.shields.io/github/v/release/DKSus17/Suspect?label=release&amp;labelColor=161D25&amp;color=B6FA38&amp;style=flat" alt="Latest release"></a>
  <a href="https://github.com/DKSus17/Suspect/releases"><img src="https://img.shields.io/github/downloads/DKSus17/Suspect/total?label=asset%20downloads&amp;labelColor=161D25&amp;color=B6FA38&amp;style=flat" alt="Total release asset downloads"></a>
  <a href="https://github.com/DKSus17/Suspect"><img src="https://img.shields.io/github/stars/DKSus17/Suspect?label=stars&amp;labelColor=161D25&amp;color=B6FA38&amp;style=flat" alt="GitHub stars"></a>
  <a href="https://github.com/DKSus17/Suspect/releases/latest"><img src="https://img.shields.io/github/release-date/DKSus17/Suspect?label=released&amp;labelColor=161D25&amp;color=B6FA38&amp;style=flat" alt="Latest release date"></a>
</p>

<p align="center"><a href="LEEME.md">Español</a> &nbsp; · &nbsp; <a href="https://dksus17.github.io/Suspect/">Official website</a> &nbsp; · &nbsp; <a href="#get-started">Install</a> &nbsp; · &nbsp; <a href="#whats-new-in-240">What's new</a> &nbsp; · &nbsp; <a href="#import-a-vodka-save">Import VODKA saves</a> &nbsp; · &nbsp; <a href="docs/COMPATIBILITY.md">Compatibility</a> &nbsp; · &nbsp; <a href="docs/GALLERY.md">Gallery</a> &nbsp; · &nbsp; <a href="TEST_RESULTS.md">Test results</a> &nbsp; · &nbsp; <a href="docs/FAQ.md">FAQ</a></p>

<p align="center"><strong><a href="https://github.com/DKSus17/Suspect/releases/download/v2.4.0/VIctory-Suspect-Launcher.exe">Windows launcher</a> &nbsp; · &nbsp; <a href="https://github.com/DKSus17/Suspect/releases/download/v2.4.0/VIctory-Suspect-Engine-2.4.0.zip">Engine v2.4.0 (ZIP)</a></strong><br>
<a href="https://github.com/DKSus17/Suspect/releases/tag/v2.4.0">Release notes</a> &nbsp; · &nbsp; <a href="https://github.com/DKSus17/Suspect/releases/download/v2.4.0/VIctory-Suspect-v2.4.0-source.zip">Source ZIP</a> &nbsp; · &nbsp; <a href="https://github.com/DKSus17/Suspect/releases/download/v2.4.0/SHA256SUMS.txt">SHA-256</a></p>

<p align="center">
  <a href="https://fluxer.gg/yH120KAu"><img src="docs/buttons/fluxer.svg" alt="Fluxer"></a><br>
  <a href="https://x.com/DKSuspect"><img src="docs/buttons/x.svg" alt="X · @DKSuspect"></a>
  <a href="https://www.tiktok.com/@dksuspect"><img src="docs/buttons/tiktok.svg" alt="TikTok · @dksuspect"></a>
</p>

VIctory Suspect is an engine and a launcher for Windows that run your own copy of the game, optimized for NVIDIA graphics cards. It is free and open source. No game files are included.

| | What you need |
| --- | --- |
| **PC** | 64-bit Windows 10 or 11, and a CPU with AVX2 (x86-64-v3) |
| **Graphics card** | NVIDIA GTX 16, RTX 20 or newer |
| **Game** | Your own copy, version 1.0.2.1 |
| **Disk** | About 10 GB free for the cache. The engine's download is about 371 MB |

## Get started

1. Download the [launcher](https://github.com/DKSus17/Suspect/releases/download/v2.4.0/VIctory-Suspect-Launcher.exe) and open it. It is not signed, so Windows may show a warning. You can [check the file](docs/INSTALLATION.md#choose-your-download) first.
2. Choose **Settings → Game folder** and select the folder that has `game_scarlett_master.exe`.
3. Choose **Library → Versions → Download engine**. Check that 2.4.0 says **In use**.
4. Review your profile in **Graphics** and press **Play**. The first launch prepares the shaders and can take **30 minutes or more**.

**Upgrading from v1.2.0 or newer?** Update the launcher first. After it restarts, open **Library → Versions**, install the engine and check that **v2.4.0** says **In use**. Update both. Your saves and settings stay, and so does the earlier engine if you want to go back.

**Installing by hand?** Put the [engine ZIP](https://github.com/DKSus17/Suspect/releases/download/v2.4.0/VIctory-Suspect-Engine-2.4.0.zip) next to the launcher without extracting it, and choose **Add local ZIP** in **Versions**.

[Installation guide](docs/INSTALLATION.md) · [Troubleshooting](docs/TROUBLESHOOTING.md) · [Linux (experimental)](launcher/linux/README.md)

### DLSS and DLSS 5

DLSS, Ray Reconstruction, Frame Generation, Reflex and Streamline come with the engine, and so does NVIDIA's DLSS 5 model for RTX 50. There is nothing to download or import. They are 13 files from NVIDIA, counting its licences, unmodified and under NVIDIA's own licence.

| Your card | Upscaling | Frame generation | DLSS 5 (experimental) |
| --- | --- | --- | --- |
| **RTX 50** | DLSS | NVIDIA | Included. We have no RTX 50, so we have not seen it run |
| **RTX 40** | DLSS | NVIDIA | Needs the openNR build, which is not included |
| **RTX 20 and 30** | DLSS | The engine's own (MVFG) | Needs the openNR build, which is not included |
| **GTX 16** | FSR | No documented mode | Not available |

DLSS 5 stays off until you turn it on in **F10 → NVIDIA and upscaling**. The openNR build is not NVIDIA's. If you already have it on the PC, the launcher finds it by itself and puts it in place, and you can also drop it on the window. [More about each card](docs/COMPATIBILITY.md)

## What's new in 2.4.0

- **Beer RR on 8 and 10 GB cards** — It stayed off there. It now runs, with up to 384 MB for the textures it needs.
- **Beer RR on 12 and 16 GB cards** — It no longer stops when memory runs short.
- **Presets** — PS5 Pro and High-End PC have Beer RR on, so you may see it without having turned it on. You can turn it off in **F10 → NVIDIA and upscaling**.
- **Frame generation on Auto** — Where NVIDIA's cannot run (RTX 20 and 30, or GPU scheduling off), the engine's own (MVFG) now makes the frames instead of AMD FSR, with 2x to 6x. If you had 3x or more saved, it now takes effect, except with VSync at 60 Hz or below. With MVFG, the generated pictures still trail beside the car when you drive fast. To go back, choose AMD FSR as the frame generator (`SUSPECT_FRAME_GENERATOR=fsr`).
- **Processors with 6 cores and 12 threads** — The picture is now recorded with six threads, not five. On a Ryzen 5 5600X with an RTX 3070 with 8 GB, our test route gave 27.5 FPS with this engine and 25.5 with that of 2.3.0, one run of each, with Beer RR running in this one. Processors with fewer than 12 threads and those with P and E cores stay as they were. `SUSPECT_SUBRENDER_WORKERS=5` goes back.
- **Crashes, picture and controls** — Fixes for the start that ended at "Game Init", very full scenes, long pauses and missions, for glass under water and dark squares in sunlight, and for PlayStation rumble and worn sticks. [All of them, and what is not confirmed](docs/v2.4.0/release/notes.md).

It also has everything of [2.3.0](https://github.com/DKSus17/Suspect/releases/tag/v2.3.0):

- **Broken lighting on processors with 8 cores or more** — The engine records the lighting in several parts at the same time, and they could write over each other's data. Each one now has its own.
- **Frame generation on RTX 40 and 50** — NVIDIA's frame generation got the motion in the wrong unit, and what moves fast left a trail. We have no RTX 40 or 50: tell us how it looks.
- **3x and 4x with NVIDIA's generation on RTX 20 and 30** — They still need an external MFG Unlocker. The engine now keeps the multiplier you ask for when it can, and goes down one step at a time when it cannot.
- **Import from another launcher** — In **Settings**, bring your options and keys from VODKA, Tequila, larp-more-better, VIctory Bogdy, Coroq or Kelvaroq. You see every change first and you can undo it.
- **Borderless on ultrawide screens** — A 16:9 picture on a 21:9 or 32:9 screen is no longer blurry.
- **Crashes** — Fixes for the title screen and for the parachute part of a mission.
- **Shaders** — The progress bar and the time left go by the work that is left. A start that stands still for 240 seconds goes on.
- **DLSS 5** — Lamps and signs keep their brightness at night.
- **Shift five times** — Windows no longer opens its Sticky Keys question over the game.
- **Intel 13th and 14th generation** — The launcher warns you if your processor does not have the microcode that corrects its instability.

You keep your shaders, your saves and your settings. [Everything that is new](docs/v2.4.0/release/notes.md)

### Known issues

- Pink squares and flicker at night may still be there.
- With frame generation, shadows can come out double and icons can jump. If it bothers you, turn it off in F10.
- We can only try Best picture with 8 GB. If your card has more, tell us how it runs.
- We do not know if every minigame can be finished with keyboard and mouse.
- Beer RR can now run on 8 and 10 GB cards. If the reflections look wrong or the game stutters, turn it off in F10.
- Nobody has tried 2.4.0 on Linux yet.

[Everything that is not confirmed](docs/v2.4.0/release/notes.md#not-confirmed) · [Tell us what you see](https://github.com/DKSus17/Suspect/issues/new?template=01-bug-report.yml)

## Features

| [![Graphics page of the 2.2.1 launcher: picture mode, textures, ray tracing and view distance](docs/media/v2.2.1/graphics.webp)](docs/media/v2.2.1/graphics.webp) | [![NVIDIA settings page of the 2.2.1 launcher: DLSS, Ray Reconstruction, Reflex and frame generation](docs/media/v2.2.1/nvidia.webp)](docs/media/v2.2.1/nvidia.webp) |
| :---: | :---: |
| **Graphics** | **Graphics → NVIDIA settings** |

*Launcher 2.2.1 with sample data. [See the gallery](docs/GALLERY.md).*

**Picture**

- DLSS, Ray Reconstruction, Reflex and frame generation. **Beer RR (Raw Reflections)** is available on RTX cards.
- Ray tracing off, lite or full. HDR with adjustable peak brightness, paper white and tone mapping.
- Picture modes: Series S, Series X, PS5 Pro, 1080p and 1440p. Presets for consoles, 8 GB cards and high-end PCs.
- Separate options for shadows, reflections, water, textures, draw distance, traffic, pedestrians and ultrawide.

**Find your settings**

- **Automatic adjustment** — In F10 → **Optimize for my PC**, choose the FPS you want and stand still. The game measures your PC and proposes settings. Nothing is saved until you press **Apply**.
- **Settings as a short code** — Copy yours, or use another player's, in F10 → **Display** or in the launcher under **Settings → Presets & copies**.
- **Before and after in one picture** — Prepare a change in F10 and press **Compare** in **Benchmark**. Press **F3** to switch between the two while playing.
- **Find which option spoils the picture** — In F10 → **Image**, the game changes a few options at a time and asks if it looks better.

**Play**

- DualSense support includes haptics, adaptive triggers, the speaker and the light bar.
- Remap keys, drive with the keyboard and use a controller and keyboard together.
- VISE 0.9.5 mod menu in Suspect's style, on Insert. The old F2 menu is gone.
- **Kerosene 0.14.0** — Optional story mode download in **Mods**. In-game testing is still pending.
- **5.1 and 7.1 sound** — It is off until you choose **Sound output → Surround (5.1 / 7.1)**. A player told us that 5.1 works.

**Launcher**

- 13 languages. Engine option names are available in English and Spanish.
- The launcher backs up new or changed saves after each session. Restore an earlier copy in **Library → Saved games**.
- Launcher and engine updates from GitHub Releases. You can keep several engines and switch between them.
- Disk space, session reports, benchmarks and your own music.

## While playing

| Key | What it does |
| :---: | --- |
| <kbd>Insert</kbd> | Opens VISE 0.9.5 in story mode. Back up your save before trying mods. |
| <kbd>F9</kbd> | Cycles through Compact, Advanced, Developer and hidden views. |
| <kbd>F10</kbd> | Opens settings and **Optimize for my PC**. Check any custom keybinds here. |
| <kbd>End</kbd> | Turns keyboard and mouse gameplay input off, to play with a controller. Press it again to restore them. |

## Import a VODKA save

1. Close the game. In VODKA, check **Settings → Launcher → Folders** for the active save location. On Windows, try pasting `%APPDATA%\app.skuza.vodka\data\7952987A\saves` into File Explorer. If you use a custom or portable data folder, look for `7952987A\saves` inside it. Older installations may use `%LOCALAPPDATA%\larp\data\7952987A\saves`.
2. Copy the entire `saves` folder somewhere safe. In VIctory Suspect, open **Library → Saved games**. If you already have progress here, choose **Make a copy** and name it `Before VODKA`.
3. Choose **Import folder** and select the copied `saves` folder. If you backed it up as a ZIP, choose **Import ZIP** instead. This adds a copy to the library without changing your active saves.
4. Under **Copies**, check the slot count on the new `Imported: …` entry. Choose **Use** and confirm. **This replaces your active saves instead of merging slots.** Launch the game and check your progress in the load menu.

**No saves found?** Look inside the backup for folders named like `SARC0001~abcdef`. Select the parent folder containing the slots, or the whole `saves` folder. Keep the folder names intact. If you have several profiles, select the parent for just the one you want.

**To switch back**, close the game and choose **Use** next to `Before VODKA` under **Copies**.

## Performance

These are earlier measurements. We have not repeated them with 2.4.0, and results vary from one PC to another.

In v1.2.0, **SUSPECT recorded the highest real frame rate**, 2.43% ahead of VODKA and 15.49% ahead of LMB. LMB had the smallest swings in frame time.

| Engine | Real FPS ↑ | Large frame time swings ↓ | Frames over 65 ms ↓ |
| --- | ---: | ---: | ---: |
| **SUSPECT v1.2.0** | **25.98** | 24.70 ms | **4** |
| VODKA 0.8.1 | 25.36 | 32.60 ms | 12 |
| LMB 0.7.0 Experimental | 22.49 | **8.30 ms** | Unavailable |

*One run per engine across nine common intervals at 1920 × 1080 with frame generation off, on a Ryzen 5 5600X, an RTX 3070 with 8 GB and 16 GB of DDR4-3200 RAM.* [Method and limitations](TEST_RESULTS.md#nine-interval-comparison) · [Test with and without PGO](TEST_RESULTS.md#v200-pgo-comparison)

## Releases

| Version | Release notes and downloads | Source |
| --- | --- | --- |
| **v2.4.0** | [Beer RR on cards with less memory](https://github.com/DKSus17/Suspect/releases/tag/v2.4.0) | [Browse v2.4.0](https://github.com/DKSus17/Suspect/tree/v2.4.0) |
| **v2.3.0** | [Frame generation, broken lighting and settings from other launchers](https://github.com/DKSus17/Suspect/releases/tag/v2.3.0) | [Browse v2.3.0](https://github.com/DKSus17/Suspect/tree/v2.3.0) |
| **v2.2.1** | [Best picture, reflections and fixes for saving](https://github.com/DKSus17/Suspect/releases/tag/v2.2.1) | [Browse v2.2.1](https://github.com/DKSus17/Suspect/tree/v2.2.1) |
| **v2.1.0** | [Automatic adjustment, settings codes and saved games](https://github.com/DKSus17/Suspect/releases/tag/v2.1.0) | [Browse v2.1.0](https://github.com/DKSus17/Suspect/tree/v2.1.0) |
| **v2.0.1** | [Streamline, HDR and ultrawide](https://github.com/DKSus17/Suspect/releases/tag/v2.0.1) | [Browse v2.0.1](https://github.com/DKSus17/Suspect/tree/v2.0.1) |
| **v2.0.0** | [New NVIDIA engine, Beer RR, redesigned launcher and VISE](https://github.com/DKSus17/Suspect/releases/tag/v2.0.0) | [Browse v2.0.0](https://github.com/DKSus17/Suspect/tree/v2.0.0) |
| v1.2.0 | [Launcher, Real FPS, FSR providers and Discord controls](https://github.com/DKSus17/Suspect/releases/tag/v1.2.0) | [Browse v1.2.0](https://github.com/DKSus17/Suspect/tree/v1.2.0) |
| v1.1.0 | [Bogdy Menu, GPU performance, HDR and rain](https://github.com/DKSus17/Suspect/releases/tag/v1.1.0) | [Browse v1.1.0](https://github.com/DKSus17/Suspect/tree/v1.1.0) |
| v1.0.1 | [Frame generation, smoother streaming and direct launch](https://github.com/DKSus17/Suspect/releases/tag/v1.0.1) | [Browse v1.0.1](https://github.com/DKSus17/Suspect/tree/v1.0.1) |
| v1.0.0 | [Initial release](https://github.com/DKSus17/Suspect/releases/tag/v1.0.0) | [Browse v1.0.0](https://github.com/DKSus17/Suspect/tree/v1.0.0) |

[Changelog](CHANGELOG.md) · [All guides](docs/README.md) · [Build from source](docs/BUILDING.md) · [Automation](docs/AUTOMATION.md) · [Testing roadmap](docs/ROADMAP.md)

## Contribute

| What would you like to do? | Where to go |
| --- | --- |
| Get help with setup | [Troubleshooting](docs/TROUBLESHOOTING.md) · [Fluxer](https://fluxer.gg/yH120KAu) |
| Report a problem | [Crash or bug](https://github.com/DKSus17/Suspect/issues/new?template=01-bug-report.yml) · [Performance issue](https://github.com/DKSus17/Suspect/issues/new?template=03-performance.yml) |
| Share your results | [Submit a benchmark](https://github.com/DKSus17/Suspect/issues/new?template=04-benchmark.yml) · [Compare test sessions](TEST_RESULTS.md) |
| Improve the project | [Suggest a feature](https://github.com/DKSus17/Suspect/issues/new?template=02-feature-request.yml) · [Contribution guide](CONTRIBUTING.md) |
| Disclose a vulnerability | [Private security report](https://github.com/DKSus17/Suspect/security/advisories/new) · [Security policy](SECURITY.md) |

### Project checks

<p align="center">
  <a href="https://github.com/DKSus17/Suspect/actions/workflows/windows.yml"><img src="https://github.com/DKSus17/Suspect/actions/workflows/windows.yml/badge.svg?branch=main" alt="Windows CI"></a>
  <a href="https://github.com/DKSus17/Suspect/actions/workflows/docs.yml"><img src="https://github.com/DKSus17/Suspect/actions/workflows/docs.yml/badge.svg?branch=main" alt="Documentation"></a>
  <a href="https://github.com/DKSus17/Suspect/actions/workflows/releases.yml"><img src="https://github.com/DKSus17/Suspect/actions/workflows/releases.yml/badge.svg?branch=main" alt="Release integrity"></a>
  <a href="https://github.com/DKSus17/Suspect/actions/workflows/pages.yml"><img src="https://github.com/DKSus17/Suspect/actions/workflows/pages.yml/badge.svg?branch=main" alt="GitHub Pages"></a>
</p>

### AI contributors

[OpenAI Codex](https://github.com/codex) helped fix the Windows tests, automate releases on GitHub and VIctory Bogdy, and update the launcher guides and screenshots.

| Model | Reasoning levels used |
| --- | --- |
| Claude Fable 5.2 | High · Max |
| GPT-6.3 Astra | High · Max |
| Mythos 5.2 | Max |
| Opus 5.5 | Medium · High |

### License and notices

This version has work and ideas of other free projects. Thank you to everybody in them:

- **[larp-more-better v0.8.1](https://github.com/larp-more-better/larp-more-better)** and its contributors (GPL-3.0-or-later) — The engine ours is based on, with later fixes of theirs. It is based on larp-frontier by CuddlyBlanket.
- **VODKA**, by skuzadev and its contributors (GPL-3.0-or-later) — Fixes for crashes, memory and loading, the hair colours, the water data for Ray Reconstruction and part of DLSS 5.
- **[Kelvaroq-Resurrectum](https://git.gtahub.st/Resurrectum/Kelvaroq-Resurrectum)**, by the Kelvaroq contributors (GPL-3.0-or-later) — The memory wait of DLSS 5 on RTX 50 and, with VODKA, its styles; part of the water and clear coat data for Ray Reconstruction; part of the ultra global illumination; hidden graphics settings of the game; the idea of the Best picture preset; and the guard against one of the crashes.
- **[Fidelity 1.7.2](https://git.gtahub.st/808squigg/Fidelity)**, by 808squigg (GPL-3.0-or-later) — Wet ground and clear coat data for Ray Reconstruction, the indirect light and corrections of the game's picture, some of them from PengVIn.
- **LarpCity, Amelo32's larp, Darner, Jaxe, Tequila and larp-huang** (GPL-3.0) — The motion of shadows in frame generation, and other fixes.
- **[VISE 0.9.5](https://github.com/letilav0/VISE)**, by letilav0 (MIT) — The mod menu, with our name and colours.
- **RenoDX and openNR, by clshortfuse, and VI-Ultrawide, by outcome** (MIT) — The HDR method, the DLSS 5 build for RTX 20, 30 and 40 (not included) and the loading pictures on wide screens.
- **[klizas](https://github.com/klizas)** — The Linux launcher, its fixes under Proton and its checks on GitHub, in [pull requests to this project](https://github.com/DKSus17/Suspect/pulls?q=is%3Apr+author%3Aklizas+is%3Amerged).

GPL-3.0-or-later · Engine based on larp-more-better v0.8.1, with later fixes of it and of VODKA · VISE 0.9.5 by letilav0 (MIT). [Credits and licenses](https://github.com/DKSus17/Suspect/releases/download/v2.4.0/VIctory-Suspect-v2.4.0-licenses.zip) · [Source](https://github.com/DKSus17/Suspect/releases/download/v2.4.0/VIctory-Suspect-v2.4.0-source.zip)

[License](LICENSE) · [Engine notices](engine/NOTICE.md) · [Launcher notices](launcher/NOTICE.md)

**1.x credits**

VIctory Suspect is based on VIctory Bogdy. SUSPECT Menu adapts Bogdy Menu by ByBogdy, based on Kerosene by ACDevkit, and uses ViceHook by Ethan Aldrich. The optional FSR 4 INT8 modification is by fsr4xyz. See the [menu source notes](legacy/1.x/menu/README.md) and the license files shipped with each component.

VIctory Suspect is an independent project with no affiliation with Rockstar Games, Take-Two, Microsoft, NVIDIA, AMD or Intel.
