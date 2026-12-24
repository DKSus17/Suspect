<p align="center"><img src="docs/media/banner.png" width="100%" alt="VIctory Suspect · NVIDIA Edition"></p>

<p align="center"><strong>VIctory Suspect v2.1.0 · NVIDIA Edition</strong><br>
Windows x64 &nbsp; · &nbsp; Game 1.0.2.1 &nbsp; · &nbsp; NVIDIA graphics</p>

<p align="center">
  <a href="https://github.com/DKSus17/Suspect/releases/latest"><img src="https://img.shields.io/github/v/release/DKSus17/Suspect?label=release&amp;labelColor=161D25&amp;color=B6FA38&amp;style=flat" alt="Latest release"></a>
  <a href="https://github.com/DKSus17/Suspect/releases"><img src="https://img.shields.io/github/downloads/DKSus17/Suspect/total?label=asset%20downloads&amp;labelColor=161D25&amp;color=B6FA38&amp;style=flat" alt="Total release asset downloads"></a>
  <a href="https://github.com/DKSus17/Suspect"><img src="https://img.shields.io/github/stars/DKSus17/Suspect?label=stars&amp;labelColor=161D25&amp;color=B6FA38&amp;style=flat" alt="GitHub stars"></a>
  <a href="https://github.com/DKSus17/Suspect/releases/latest"><img src="https://img.shields.io/github/release-date/DKSus17/Suspect?label=released&amp;labelColor=161D25&amp;color=B6FA38&amp;style=flat" alt="Latest release date"></a>
</p>

<p align="center"><a href="LEEME.md">Español</a> &nbsp; · &nbsp; <a href="https://dksus17.github.io/Suspect/">Official website</a> &nbsp; · &nbsp; <a href="#get-started">Install</a> &nbsp; · &nbsp; <a href="#import-a-vodka-save">Import VODKA saves</a> &nbsp; · &nbsp; <a href="docs/COMPATIBILITY.md">Compatibility</a> &nbsp; · &nbsp; <a href="docs/GALLERY.md">Gallery</a> &nbsp; · &nbsp; <a href="TEST_RESULTS.md">Test results</a> &nbsp; · &nbsp; <a href="docs/FAQ.md">FAQ</a></p>

<p align="center"><strong><a href="https://github.com/DKSus17/Suspect/releases/download/v2.1.0/VIctory-Suspect-Launcher.exe">Windows launcher</a> &nbsp; · &nbsp; <a href="https://github.com/DKSus17/Suspect/releases/download/v2.1.0/VIctory-Suspect-Engine-2.1.0.zip">Engine v2.1.0 (ZIP)</a></strong><br>
<a href="https://github.com/DKSus17/Suspect/releases/tag/v2.1.0">Release notes</a> &nbsp; · &nbsp; <a href="https://github.com/DKSus17/Suspect/releases/download/v2.1.0/VIctory-Suspect-v2.1.0-source.zip">Source ZIP</a> &nbsp; · &nbsp; <a href="https://github.com/DKSus17/Suspect/releases/download/v2.1.0/SHA256SUMS.txt">SHA-256</a></p>

<p align="center">
  <a href="https://discord.gg/fN5pAaDZgJ"><img src="docs/buttons/discord.svg" alt="Discord"></a>
  <a href="https://fluxer.gg/yH120KAu"><img src="docs/buttons/fluxer.svg" alt="Fluxer"></a><br>
  <a href="https://x.com/DKSuspect"><img src="docs/buttons/x.svg" alt="X · @DKSuspect"></a>
  <a href="https://www.tiktok.com/@dksuspect"><img src="docs/buttons/tiktok.svg" alt="TikTok · @dksuspect"></a>
  <a href="https://www.patreon.com/suspectproject"><img src="docs/buttons/patreon.svg" alt="Patreon"></a>
</p>

[![Launcher 2.0.0](docs/media/v2.0.0/play.png)](docs/media/v2.0.0/play.png)

*Launcher preview with sample data. [View the gallery in English and Spanish](docs/GALLERY.md).*

## v2.1.0 · Automatic adjustment, settings codes and saved games

- **Automatic adjustment** — F10 → **Optimize for my PC**. Choose the FPS you want and stand still. The game measures your PC and proposes settings. Nothing is saved until you press **Apply**.
- **Settings as a short code** — Copy yours, or use another player's, in F10 → **Display** or in the launcher under **Settings → Presets & copies**. You see the changes before you apply them.
- **Before and after in one picture** — Prepare a change in F10 and press **Compare** in **Benchmark**. Each side shows its FPS. Press **F3** to switch between the two while playing.
- **Find which option spoils the picture** — F10 → **Image**. The game changes a few options at a time and asks if it looks better.
- **Saved games** — The launcher backs up new or changed saves after each session. Restore an earlier copy in **Library → Saved games**.
- **Shaders** — The launcher can prepare the shaders needed to reach the game's menu and, if you ask for it, turn the PC off when it ends.
- **Keys** — Use **Restore keys** for the standard layout or **Your keys from 1.x** for your earlier bindings. In a minigame, double-tap Alt to keep the mouse on the right stick.
- **Monitor** — The game opens on the monitor chosen in the launcher.
- **Frame Generation** — Fixed jumping world icons with FSR and MVFG at 2× on the RTX 3070. Streamline and XeSS may still show this issue.
- **Kerosene 0.14.0** — Optional story mode download in **Mods**. In-game testing is still pending.
- **5.1 and 7.1 sound** — **Sound output → Surround (5.1 / 7.1)** asks the game for the other speakers too. It is off until you choose it. We have not heard it on real speakers yet.
- **DLSS 5 Neural Rendering (experimental)** — We changed the picture it gets, and there is a second way to try. We have not seen either on an RTX 50 yet. It needs a file from NVIDIA that is not included.
- **Linux (experimental)** — The [Linux launcher](launcher/linux/README.md) starts the 2.x engines. Nobody has tried it on Linux yet.

Update the launcher, then use **Library → Versions** to install the **v2.1.0** engine and check that it says **In use**. Keep your AppData folder and saves.

Pink squares, flicker at night, and shadows that jump with frame generation may still be there. See [everything that is new and what is not confirmed](docs/v2.1.0/release/notes.md).

## v2.0.1 · Streamline, HDR and ultrawide

- **Startup** — Fixed a deadlock that could leave the launcher on *Preparing* when Streamline looked for DLSS 5 Neural Rendering files during graphics initialization.
- **HDR** — The engine reads the selected monitor's HDR state and brightness. It falls back to SDR if it cannot identify that output reliably.
- **Controller shortcut** — With the game focused and menus closed, press **End** to turn off keyboard and mouse gameplay input. Press it again to restore them. This lasts for the session and leaves your saved controls alone. F6 still controls cursor capture.
- **Ultrawide** — Match monitor now accepts custom wide resolutions beyond the fixed list. On supported Series X layouts the HUD follows the wide frame by default. You can still select **Centered** in F10. The launcher recognizes 32:10, 48:9 and 64:9 displays.
- **Linux / Proton** — [Optional NVIDIA profile](https://github.com/DKSus17/Suspect/blob/v2.0.1/launcher/linux/PROTON.md) with a verified SDK importer, shader heap settings, native compiler, HDR and foliage options. Experimental.

Choose your picture preset first, then **Match monitor** and **Ultrawide → Auto**. Restart the game. To lower the rendering load, pick a smaller 16:9 size and set **Ultrawide → On**. For several screens, Windows must expose one combined display. Series S can reduce the output size. The engine scales very wide outputs to fit the 16,384-pixel texture limit. Available VRAM can limit practical resolutions.

Software tests cover resolution and HUD calculations through 64:9. We still need confirmation on physical extreme displays and on an RTX 5080 with HDR. If the image looks washed out, please report the monitor, Windows HDR state, F10 settings and a session report. A first launch with an empty cache can take 30 minutes or more.

## What's new in v2.0.0

**Engine**

- New engine optimized for NVIDIA.
- Profile-guided optimization (PGO) uses data from real gameplay. In an earlier 2.0.0 build we measured **27.1 FPS with PGO and 26.1 FPS without it**. One run per build on a Ryzen 5 5600X and RTX 3070 at 1080p with DLSS enabled and Frame Generation disabled. Results vary.
- Memory mode for PCs with 16 GB of RAM or less.
- New loading screen while the shaders are prepared.

**Graphics**

- **Beer RR (Raw Reflections)**, available on RTX cards under **F10 → NVIDIA and upscaling**.
- DLSS, Ray Reconstruction, Reflex and frame generation (NVIDIA's on RTX 40 and 50, FSR on the rest).
- Picture modes: Series S, Series X, PS5 Pro, 1080p and 1440p. Presets for consoles, 8 GB cards and high-end PCs.
- Ray tracing off, lite or full. HDR with adjustable peak brightness, paper white and tone mapping.
- Separate options for shadows, reflections, water, textures, draw distance, traffic, pedestrians and ultrawide.

**In the game**

- The new F10 menu explains each setting and includes **Optimize for my PC**.
- F9 cycles through Compact, Advanced, Developer and hidden.
- DualSense support includes haptics, adaptive triggers, the speaker and the light bar.
- Remap keys, drive with the keyboard and use a controller and keyboard together.
- Achievements kept on your PC.
- VISE 0.9.5 mod menu in Suspect's style, on Insert. The old F2 menu is gone.

**Launcher**

- New design and logo, in 13 languages. Engine option names are available in English and Spanish.
- Search engine settings, apply presets and back up your configuration.
- Launcher and engine updates from GitHub Releases.
- Back up saves, manage disk space, switch engines, create reports and run benchmarks.
- Your own music, with volume and start time controls. Links to Discord and Fluxer.

**Fixed**

- Addressed a GPU hang during firefights with explosions.
- Addressed a suspected cause of flicker with Lite ray tracing.
- Fixed a crash when retrieving a Vehicle Workshop vehicle a second time.

| [![Library → Versions](docs/media/v2.0.0/versions.png)](docs/media/v2.0.0/versions.png) | [![Mods → SUSPECT Menu](docs/media/v2.0.0/mods.png)](docs/media/v2.0.0/mods.png) |
| :---: | :---: |
| **Library → Versions** | **Mods → SUSPECT Menu** |
| [![Graphics → NVIDIA settings](docs/media/v2.0.0/nvidia.png)](docs/media/v2.0.0/nvidia.png) | [![Settings → General](docs/media/v2.0.0/settings.png)](docs/media/v2.0.0/settings.png) |
| **Graphics → NVIDIA settings** | **Settings → General** |

## Get started

**Upgrading from v1.2.0, v2.0.0 or v2.0.1?** Update the launcher first. After it restarts, open **Library → Versions**, install the engine and check that **v2.1.0** is marked **In use**. For a manual install, put the unopened engine ZIP next to the new launcher and choose **Add local ZIP**. Keep the previous engine installed if you want to switch back.

1. Open the launcher and choose **Settings → Game folder**. Select the folder containing `game_scarlett_master.exe`.
2. Choose **Library → Versions → Download engine**. Confirm that 2.1.0 is marked **In use**.
3. For DLSS and Reflex on RTX, import the [NVIDIA Streamline SDK 2.14.16 ZIP](https://github.com/NVIDIA-RTX/Streamline/releases/tag/v2.14.16) under **Graphics → NVIDIA settings → Advanced settings → NVIDIA’s files**.
4. Review your profile in **Graphics** and press **Play**. First launch can take **30 minutes or more**.

[Windows installation](docs/v2.1.0/release/README.txt) · [Troubleshooting](docs/TROUBLESHOOTING.md) · [Experimental Linux client](launcher/linux/README.md)

- Your saves and settings stay. Check your keys in F10 if you had changed them.
- With frame generation on, shadows and map icons can jump a little.
- You need 64-bit Windows, an NVIDIA GTX 16, RTX 20 or newer, about 10 GB free and your own copy of the game. No game files are included.

## Import a VODKA save

1. Close the game. In VODKA, check **Settings → Launcher → Folders** for the active save location. On Windows, try pasting `%APPDATA%\app.skuza.vodka\data\7952987A\saves` into File Explorer. If you use a custom or portable data folder, look for `7952987A\saves` inside it. Older installations may use `%LOCALAPPDATA%\larp\data\7952987A\saves`.
2. Copy the entire `saves` folder somewhere safe. In VIctory Suspect, open **Library → Saved games**. If you already have progress here, choose **Make a copy** and name it `Before VODKA`.
3. Choose **Import folder** and select the copied `saves` folder. If you backed it up as a ZIP, choose **Import ZIP** instead. This adds a copy to the library without changing your active saves.
4. Under **Copies**, check the slot count on the new `Imported: …` entry. Choose **Use** and confirm. **This replaces your active saves instead of merging slots.** Launch the game and check your progress in the load menu.

**No saves found?** Look inside the backup for folders named like `SARC0001~abcdef`. Select the parent folder containing the slots, or the whole `saves` folder. Keep the folder names intact. If you have several profiles, select the parent for just the one you want.

**To switch back**, close the game and choose **Use** next to `Before VODKA` under **Copies**.

## While playing

| Key | What it does |
| :---: | --- |
| <kbd>Insert</kbd> | Opens VISE 0.9.5 in story mode. Back up your save before trying mods. |
| <kbd>F9</kbd> | Cycles through Compact, Advanced, Developer and hidden views. |
| <kbd>F10</kbd> | Opens settings and **Optimize for my PC**. Check any custom keybinds here. |

## Real FPS and frame pacing · v1.2.0

Historical comparison. [See the 2.0.0 PGO test](TEST_RESULTS.md#v200-pgo-comparison).

**SUSPECT v1.2.0 recorded the highest real frame rate at 25.98 FPS**, 2.43% ahead of VODKA and 15.49% ahead of LMB. LMB had the smallest swings in frame time.

| Engine | Real FPS ↑ | Large frame time swings ↓ | Frames over 65 ms ↓ |
| --- | ---: | ---: | ---: |
| **SUSPECT v1.2.0** | **25.98** | 24.70 ms | **4** |
| VODKA 0.8.1 | 25.36 | 32.60 ms | 12 |
| LMB 0.7.0 Experimental | 22.49 | **8.30 ms** | Unavailable |

*One run per engine across nine common intervals at 1920 × 1080 with frame generation off. We used the same PC with an AMD Ryzen 5 5600X, an NVIDIA GeForce RTX 3070 with 8 GB of VRAM and 16 GB of DDR4-3200 RAM (2 × 8 GB).* [Method and limitations](TEST_RESULTS.md#nine-interval-comparison)

For each interval, we took the 95th percentile of the absolute change in frame time between consecutive frames. The table shows the median of those nine values. Smaller swings mean steadier timing. SUSPECT recorded **66.7% fewer frames over 65 ms** than VODKA across these intervals.

## Releases

| Version | Release notes and downloads | Source |
| --- | --- | --- |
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
| Get help with setup | [Troubleshooting](docs/TROUBLESHOOTING.md) · [Discord](https://discord.gg/fN5pAaDZgJ) · [Fluxer](https://fluxer.gg/yH120KAu) |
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

GPL-3.0-or-later · Engine based on larp-more-better v0.8.1, with later fixes of it and of VODKA v0.9.0 · VISE 0.9.5 by letilav0 (MIT). [Credits and licenses](https://github.com/DKSus17/Suspect/releases/download/v2.1.0/VIctory-Suspect-v2.1.0-licenses.zip) · [Source](https://github.com/DKSus17/Suspect/releases/download/v2.1.0/VIctory-Suspect-v2.1.0-source.zip)

[License](LICENSE) · [Engine notices](engine/NOTICE.md) · [Launcher notices](launcher/NOTICE.md)

**1.x credits**

VIctory Suspect is based on VIctory Bogdy. SUSPECT Menu adapts Bogdy Menu by ByBogdy, based on Kerosene by ACDevkit, and uses ViceHook by Ethan Aldrich. The optional FSR 4 INT8 modification is by fsr4xyz. See the [menu source notes](legacy/1.x/menu/README.md) and the license files shipped with each component.

VIctory Suspect is an independent project with no affiliation with Rockstar Games, Take-Two, Microsoft or NVIDIA.
