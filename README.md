<p align="center"><img src="docs/media/banner.png" width="100%" alt="VIctory Suspect · NVIDIA Edition"></p>

<p align="center"><strong>VIctory Suspect v1.2.0 · NVIDIA Edition</strong><br>
Windows x64 &nbsp; · &nbsp; Game 1.0.2.1 &nbsp; · &nbsp; NVIDIA graphics</p>

<p align="center"><a href="LEEME.md">Español</a> &nbsp; · &nbsp; <a href="https://dksus17.github.io/Suspect/">Official website</a> &nbsp; · &nbsp; <a href="#get-started">Install</a> &nbsp; · &nbsp; <a href="docs/COMPATIBILITY.md">Compatibility</a> &nbsp; · &nbsp; <a href="docs/GALLERY.md">Gallery</a> &nbsp; · &nbsp; <a href="TEST_RESULTS.md">Test results</a> &nbsp; · &nbsp; <a href="docs/FAQ.md">FAQ</a></p>

<p align="center"><strong><a href="https://github.com/DKSus17/Suspect/releases/download/v1.2.0/VIctory-Suspect-Launcher.exe">Windows launcher</a> &nbsp; · &nbsp; <a href="https://github.com/DKSus17/Suspect/releases/download/v1.2.0/VIctory-Suspect-v1.2.0.zip">Engine v1.2.0 (ZIP)</a></strong><br>
<a href="https://github.com/DKSus17/Suspect/releases/tag/v1.2.0">Release notes, checksums and source</a> &nbsp; · &nbsp; <a href="https://github.com/DKSus17/Suspect/releases/download/v1.2.0/VIctory-Suspect-v1.2.0-source.zip">Combined source ZIP</a></p>

<p align="center">
  <a href="https://discord.gg/RGYd5zhSEa"><img src="docs/buttons/discord.svg" alt="Join Discord"></a>
  <a href="https://x.com/DKSuspect"><img src="docs/buttons/x.svg" alt="Official X account @DKSuspect"></a>
  <a href="https://www.patreon.com/suspectproject"><img src="docs/buttons/patreon.svg" alt="Support the project on Patreon"></a>
</p>

[![Launcher home screen for VIctory Suspect v1.2.0](docs/media/v1.2.0/play.png)](docs/media/v1.2.0/play.png)

*Launcher preview with sample data. [View the gallery in English and Spanish](docs/GALLERY.md).*

## What's new in v1.2.0

- **Launcher.** Look for the green VS icon. In **Library → Versions**, check GitHub for a new engine or import a local ZIP. Update the launcher separately.
- **Real FPS.** The window title shows the engine version and its rendered frame rate before frame generation. The familiar **F9** monitor and **F10** settings remain available in the game.
- **Story mode.** Open **SUSPECT Menu** with **F2**. The optional Discord integration can show your character, travel mode, approximate in-game district and wanted stars when the menu has those details.
- **Graphics.** Official FSR is the default FSR provider. The optional **FSR 4 INT8** modification from fsr4xyz is unsigned and uncertified. Selecting that provider leaves DLSS unchanged. [Read the compatibility notes](docs/COMPATIBILITY.md#fsr-providers) before trying it.

| [![Engine selection](docs/media/v1.2.0/versions.png)](docs/media/v1.2.0/versions.png) | [![Story mode menu switch](docs/media/v1.2.0/mods.png)](docs/media/v1.2.0/mods.png) |
| :---: | :---: |
| **Library → Versions** | **Mods → Mod menu in the game** |
| [![NVIDIA settings](docs/media/v1.2.0/nvidia.png)](docs/media/v1.2.0/nvidia.png) | [![Discord privacy switch](docs/media/v1.2.0/discord.png)](docs/media/v1.2.0/discord.png) |
| **Tools → NVIDIA Settings** | **Settings → Game → Show on Discord** |

## Real FPS and frame pacing

**SUSPECT v1.2.0 recorded the highest real frame rate at 25.98 FPS**, 2.43% ahead of VODKA and 15.49% ahead of LMB. LMB had the smallest swings in frame time.

| Engine | Real FPS ↑ | Large frame time swings ↓ | Frames over 65 ms ↓ |
| --- | ---: | ---: | ---: |
| **SUSPECT v1.2.0** | **25.98** | 24.70 ms | **4** |
| VODKA 0.8.1 | 25.36 | 32.60 ms | 12 |
| LMB 0.7.0 Experimental | 22.49 | **8.30 ms** | Unavailable |

*One run per engine across nine common intervals at 1920 × 1080 with frame generation off. We used the same PC with an AMD Ryzen 5 5600X, an NVIDIA GeForce RTX 3070 with 8 GB of VRAM and 16 GB of DDR4-3200 RAM (2 × 8 GB).* [Method and limitations](TEST_RESULTS.md#nine-interval-comparison)

For each interval, we took the 95th percentile of the absolute change in frame time between consecutive frames. The table shows the median of those nine values. Smaller swings mean steadier timing. SUSPECT recorded **66.7% fewer frames over 65 ms** than VODKA across these intervals.

## Get started

You need your own game files. The engine ZIP excludes game data and NVIDIA DLSS libraries. [Check the downloads](docs/INSTALLATION.md#choose-your-download) before running them.

1. Open `VIctory-Suspect-Launcher.exe`. Choose **Settings → Game folder** and select the folder containing `game_scarlett_master.exe`.
2. Open **Library → Versions**. Select **Check GitHub** and then **Download engine** on the v1.2.0 card when available. If you already have the ZIP, use **Add local ZIP** without extracting it. Confirm the engine is marked **In use**.
3. For DLSS on a compatible RTX card, import the [NVIDIA Streamline SDK 2.14.16 ZIP](https://github.com/NVIDIA-RTX/Streamline/releases/tag/v2.14.16) under **Tools → NVIDIA Settings → NVIDIA’s files → Choose ZIP**.
4. Review **Graphics** and **Settings → Game**. To keep your activity private from this integration, set **Show on Discord** to **Off** before playing.
5. Press **PLAY**. The first launch prepares shaders and pipelines. Leave it running while the counter advances. The game starts automatically.

[Windows installation](docs/INSTALLATION.md#windows) · [Upgrade or switch engines](docs/INSTALLATION.md#upgrade-or-switch-engines) · [Experimental Linux build](launcher/linux/README.md)

## While playing

| Key | What it does |
| :---: | --- |
| <kbd>F2</kbd> | Opens SUSPECT Menu in story mode when enabled under **Mods**. Back up your save before making changes. |
| <kbd>F9</kbd> | Cycles the performance monitor. Compare real FPS with displayed FPS when frame generation is active. |
| <kbd>F10</kbd> | Opens settings. Check the active upscaler and adjust graphics, HDR or controls. On a controller, press **View + Menu**. |

**Discord Rich Presence** requires Discord Desktop with activity sharing enabled and PowerShell 7 with `pwsh.exe` on `PATH`. Playing works without it. [Review what can be shared](docs/FAQ.md#what-does-discord-show).

[Configuration and troubleshooting](docs/TROUBLESHOOTING.md) · [What we tested](TEST_RESULTS.md#v120) · [Credits and notices](#license-and-notices)

## Releases

<p align="center">
  <a href="https://github.com/DKSus17/Suspect/releases/latest"><img src="https://img.shields.io/github/v/release/DKSus17/Suspect?label=release&amp;labelColor=161D25&amp;color=B6FA38&amp;style=flat" alt="Latest release"></a>
  <a href="https://github.com/DKSus17/Suspect/releases"><img src="https://img.shields.io/github/downloads/DKSus17/Suspect/total?label=asset%20downloads&amp;labelColor=161D25&amp;color=B6FA38&amp;style=flat" alt="Total release asset downloads"></a>
  <a href="https://github.com/DKSus17/Suspect"><img src="https://img.shields.io/github/stars/DKSus17/Suspect?label=stars&amp;labelColor=161D25&amp;color=B6FA38&amp;style=flat" alt="GitHub stars"></a>
  <a href="https://github.com/DKSus17/Suspect/releases/latest"><img src="https://img.shields.io/github/release-date/DKSus17/Suspect?label=released&amp;labelColor=161D25&amp;color=B6FA38&amp;style=flat" alt="Latest release date"></a>
</p>

| Version | Release notes and downloads | Source |
| --- | --- | --- |
| **v1.2.0** | [Launcher, Real FPS, FSR providers and Discord controls](https://github.com/DKSus17/Suspect/releases/tag/v1.2.0) | [Browse v1.2.0](https://github.com/DKSus17/Suspect/tree/v1.2.0) |
| v1.1.0 | [Bogdy Menu, GPU performance, HDR and rain](https://github.com/DKSus17/Suspect/releases/tag/v1.1.0) | [Browse v1.1.0](https://github.com/DKSus17/Suspect/tree/v1.1.0) |
| v1.0.1 | [Frame generation, smoother streaming and direct launch](https://github.com/DKSus17/Suspect/releases/tag/v1.0.1) | [Browse v1.0.1](https://github.com/DKSus17/Suspect/tree/v1.0.1) |
| v1.0.0 | [Initial release](https://github.com/DKSus17/Suspect/releases/tag/v1.0.0) | [Browse v1.0.0](https://github.com/DKSus17/Suspect/tree/v1.0.0) |

[Changelog](CHANGELOG.md) · [All guides](docs/README.md) · [Build from source](docs/BUILDING.md) · [Automation](docs/AUTOMATION.md) · [Testing roadmap](docs/ROADMAP.md)

## Contribute

| What would you like to do? | Where to go |
| --- | --- |
| Get help with setup | [Troubleshooting](docs/TROUBLESHOOTING.md) · [Discord](https://discord.gg/RGYd5zhSEa) |
| Report a problem | [Crash or bug](https://github.com/DKSus17/Suspect/issues/new?template=01-bug-report.yml) · [Performance issue](https://github.com/DKSus17/Suspect/issues/new?template=03-performance.yml) |
| Share your results | [Submit a benchmark](https://github.com/DKSus17/Suspect/issues/new?template=04-benchmark.yml) · [Compare test sessions](TEST_RESULTS.md) |
| Improve the project | [Suggest a feature](https://github.com/DKSus17/Suspect/issues/new?template=02-feature-request.yml) · [Contribution guide](CONTRIBUTING.md) |
| Disclose a vulnerability | [Private security report](https://github.com/DKSus17/Suspect/security/advisories/new) · [Security policy](SECURITY.md) |

### Project checks

<p align="center">
  <a href="https://github.com/DKSus17/Suspect/actions/workflows/windows.yml"><img src="https://github.com/DKSus17/Suspect/actions/workflows/windows.yml/badge.svg?branch=main" alt="Windows CI"></a>
  <a href="https://github.com/DKSus17/Suspect/actions/workflows/docs.yml"><img src="https://github.com/DKSus17/Suspect/actions/workflows/docs.yml/badge.svg?branch=main" alt="Documentation"></a>
  <a href="https://github.com/DKSus17/Suspect/actions/workflows/releases.yml"><img src="https://github.com/DKSus17/Suspect/actions/workflows/releases.yml/badge.svg?branch=main" alt="Release integrity"></a>
</p>

### AI contributors

[OpenAI Codex](https://github.com/codex) helped fix the Windows tests, automate releases on GitHub and VIctory Bogdy, and update the launcher guides and screenshots.

| Model | Reasoning levels used |
| --- | --- |
| Claude Fable 5.2 | High · Max |
| GPT-6.3 Astra | High · Max |
| Mythos 5.2 | Max |
| Opus 5.5 | Medium · High |

---

### License and notices

VIctory Suspect is based on VIctory Bogdy. SUSPECT Menu adapts Bogdy Menu by ByBogdy, based on Kerosene by ACDevkit, and uses ViceHook by Ethan Aldrich. The optional FSR 4 INT8 modification is by fsr4xyz. See the [menu source notes](menu/README.md) and the license files shipped with each component.

[GPL-3.0 or later](LICENSE) · [Engine notices](engine/NOTICE.md) · [Launcher notices](launcher/NOTICE.md)

VIctory Suspect is an independent project with no affiliation with Rockstar Games, Take-Two, Microsoft or NVIDIA.
