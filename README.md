<p align="center"><img src="docs/media/banner.png" width="100%" alt="VIctory Suspect · NVIDIA Edition"></p>

<p align="center"><strong>Launcher and engine for NVIDIA GPUs on Windows and Linux</strong><br>
  Game version 1.0.2.1 &nbsp; · &nbsp; GTX 16 series and RTX &nbsp; · &nbsp; 13 languages</p>

<p align="center">
  <a href="docs/INSTALLATION.md"><strong>Install</strong></a> ·
  <a href="docs/COMPATIBILITY.md">Compatibility</a> ·
  <a href="docs/GALLERY.md">Gallery</a> ·
  <a href="TEST_RESULTS.md">Test results</a> ·
  <a href="docs/TROUBLESHOOTING.md">Troubleshooting</a> ·
  <a href="docs/FAQ.md">FAQ</a>
</p>

<p align="center"><a href="docs/GALLERY.md"><img src="docs/launcher-v1.0.1.png" width="760" alt="VIctory Suspect v1.0.1 launcher preview with sample hardware information"></a></p>

<p align="center">
  <a href="https://github.com/DKSus17/Suspect/releases/latest/download/VIctory-Suspect-Launcher.exe"><img src="docs/buttons/download.svg" alt="Download v1.0.1 launcher for Windows x64"></a>
  <a href="https://github.com/DKSus17/Suspect/releases"><img src="docs/buttons/releases.svg" alt="Browse releases, engine ZIPs and source"></a>
  <br>
  <a href="https://discord.gg/RGYd5zhSEa"><img src="docs/buttons/discord.svg" alt="Join Discord"></a>
  <a href="https://x.com/DKSuspect"><img src="docs/buttons/x.svg" alt="Official X account @DKSuspect"></a>
  <a href="https://www.patreon.com/suspectproject"><img src="docs/buttons/patreon.svg" alt="Support the project on Patreon"></a>
</p>

## Get started

Bring your own copy of the game. Download NVIDIA libraries separately if you plan to use DLSS or Reflex.

**[Windows setup](docs/INSTALLATION.md#windows)** &nbsp; · &nbsp; **[Linux notes](docs/INSTALLATION.md#linux)** &nbsp; · &nbsp; **[Upgrade from v1.0](docs/INSTALLATION.md#upgrade-or-switch-engines)**

1. **Select the game.** Open the Windows launcher and choose **Settings → Game folder**.
2. **Install the engine.** Choose **Versions → Download engine** or use **Add local ZIP** with the matching archive.
3. **Start playing.** Pick a profile in **Graphics**, apply it and press **Play**. The first launch prepares shaders.

> [!NOTE]
> Windows may warn you because the executables are unsigned. [Check your download](docs/INSTALLATION.md#choose-your-download) before running it.

## While playing

| Shortcut | Control | What to look for |
| :---: | --- | --- |
| <kbd>F2</kbd> | **Mod menu** | Open it in story mode. Back up your save before making changes. |
| <kbd>F9</kbd> | **Performance monitor** | Compare rendered FPS with generated frames and displayed FPS. |
| <kbd>F10</kbd> | **Graphics** | Check active settings, apply changes or start a 60-second benchmark. |

[Check frame generation support](docs/COMPATIBILITY.md) · [Read the benchmark results](TEST_RESULTS.md) · [Troubleshoot a problem](docs/TROUBLESHOOTING.md)

### Inside the launcher

| [Graphics](docs/media/graphics.png) | [Performance](docs/media/performance.png) |
| --- | --- |
| [![Graphics presets and display options](docs/media/graphics.png)](docs/media/graphics.png) | [![Frame limits and graphics memory settings](docs/media/performance.png)](docs/media/performance.png) |

The previews show sample data. [View Graphics, Performance, Versions and Settings](docs/GALLERY.md)

## Releases

| Version | Release notes and downloads | Source |
| --- | --- | --- |
| **v1.0.1** | [Frame generation, smoother streaming and direct launch](https://github.com/DKSus17/Suspect/releases/tag/v1.0.1) | [Browse v1.0.1](https://github.com/DKSus17/Suspect/tree/v1.0.1) |
| v1.0.0 | [Initial release](https://github.com/DKSus17/Suspect/releases/tag/v1.0.0) | [Browse v1.0.0](https://github.com/DKSus17/Suspect/tree/v1.0.0) |

[Changelog](CHANGELOG.md) · [All guides](docs/README.md) · [Build from source](docs/BUILDING.md) · [Automation](docs/AUTOMATION.md) · [Validation priorities](docs/ROADMAP.md)

## Contribute

<p align="center">
  <a href="https://github.com/DKSus17/Suspect/actions/workflows/windows.yml"><img src="https://github.com/DKSus17/Suspect/actions/workflows/windows.yml/badge.svg?branch=main" alt="Windows CI"></a>
  <a href="https://github.com/DKSus17/Suspect/actions/workflows/docs.yml"><img src="https://github.com/DKSus17/Suspect/actions/workflows/docs.yml/badge.svg?branch=main" alt="Documentation"></a>
  <a href="https://github.com/DKSus17/Suspect/actions/workflows/releases.yml"><img src="https://github.com/DKSus17/Suspect/actions/workflows/releases.yml/badge.svg?branch=main" alt="Release integrity"></a>
</p>

[Report a bug](https://github.com/DKSus17/Suspect/issues/new?template=01-bug-report.yml) · [Suggest a feature](https://github.com/DKSus17/Suspect/issues/new?template=02-feature-request.yml) · [Contribution guide](CONTRIBUTING.md) · [Security reports](SECURITY.md)

### AI contributors

| Model | Reasoning levels used |
| --- | --- |
| Claude Fable 5.2 | High · Max |
| GPT-6.3 Astra | High · Max |
| Mythos 5.2 | Max |
| Opus 5.5 | Medium · High |

---

### License and notices

[GPL-3.0 or later](LICENSE) · [Engine notices](engine/NOTICE.md) · [Launcher notices](launcher/NOTICE.md)

VIctory Suspect is an independent project with no affiliation with Rockstar Games, Take-Two, Microsoft or NVIDIA.
