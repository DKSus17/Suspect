<p align="center"><img src="docs/media/banner.png" width="100%" alt="VIctory Suspect · NVIDIA Edition"></p>

<p align="center"><strong>v1.1.0 &nbsp; · &nbsp; Launcher and engine for NVIDIA GPUs</strong><br>
  Game 1.0.2.1 &nbsp; · &nbsp; GTX 16 series and RTX &nbsp; · &nbsp; 13 languages</p>

<p align="center"><a href="LEEME.md">Español</a> &nbsp; · &nbsp; <a href="https://dksus17.github.io/Suspect/">Official website</a> &nbsp; · &nbsp; <a href="#get-started">Install</a> &nbsp; · &nbsp; <a href="docs/COMPATIBILITY.md">Compatibility</a> &nbsp; · &nbsp; <a href="docs/GALLERY.md">Gallery</a> &nbsp; · &nbsp; <a href="TEST_RESULTS.md">Test results</a> &nbsp; · &nbsp; <a href="docs/FAQ.md">FAQ</a></p>

<p align="center">
  <a href="https://github.com/DKSus17/Suspect/releases/latest/download/VIctory-Suspect-Launcher.exe"><img src="docs/buttons/download.svg" alt="Download v1.1.0 launcher for Windows x64"></a>
  <a href="https://github.com/DKSus17/Suspect/releases"><img src="docs/buttons/releases.svg" alt="Browse releases, engine ZIPs and source"></a>
  <br>
  <a href="https://discord.gg/RGYd5zhSEa"><img src="docs/buttons/discord.svg" alt="Join Discord"></a>
  <a href="https://x.com/DKSuspect"><img src="docs/buttons/x.svg" alt="Official X account @DKSuspect"></a>
  <a href="https://www.patreon.com/suspectproject"><img src="docs/buttons/patreon.svg" alt="Support the project on Patreon"></a>
</p>

<p align="center">
  <a href="https://github.com/DKSus17/Suspect/releases/tag/v1.1.0">GitHub</a> &nbsp; · &nbsp;
  <a href="https://git.victorybogdy.com/victory-bogdy/victory-suspect/releases/tag/v1.1.0">VIctory Bogdy</a> &nbsp; · &nbsp;
  <a href="https://github.com/DKSus17/Suspect/releases/download/v1.1.0/SHA256SUMS.txt">Verify your download (SHA-256)</a>
</p>

<p align="center">
  <a href="docs/media/v1.1.0/play.png"><img src="docs/media/v1.1.0/play.png" width="100%" alt="VIctory Suspect v1.1.0 with the active engine ready to play"></a><br>
  <em>v1.1.0 interface with sample data</em> &nbsp; · &nbsp; <a href="docs/GALLERY.md">See all screenshots</a>
</p>

## What's new in v1.1.0

**Bogdy Menu** is built in. Press **F2** in story mode. Open **F10** to adjust HDR or restore open-world rain while you play.

The team reported **5–7% more FPS** on an **RTX 3070 (8 GB)** at the same image quality. GPU usage fell from **88% to 66%**, with about **500 MB less VRAM** in use.

| **Bogdy Menu · F2**<br>[![Bogdy Menu enabled in Mods](docs/media/v1.1.0/mods.png)](docs/media/v1.1.0/mods.png) | **Versions**<br>[![Engine v1.1.0 in use](docs/media/v1.1.0/versions.png)](docs/media/v1.1.0/versions.png) |
| :---: | :---: |
| **Settings · Game**<br>[![Rain fix enabled](docs/media/v1.1.0/rain.png)](docs/media/v1.1.0/rain.png) | **NVIDIA · RTX 50**<br>[![DLSS 5 model resolution set to 25%](docs/media/v1.1.0/nvidia.png)](docs/media/v1.1.0/nvidia.png) |

[Explore Graphics, Performance and Settings](docs/GALLERY.md#graphics) · [Check NVIDIA feature support](docs/COMPATIBILITY.md)

<details>
<summary><strong>Read the full v1.1.0 announcement</strong></summary>

🚀 **VIctory Suspect v1.1.0 is now available!**

🎮 **Bogdy Menu included**  
The mod menu is now built directly into the engine, enabled by default. Press **F2** to open it. No separate downloads required.

📈 **Better performance, same visual quality**  
We've optimized the engine without sacrificing visual quality. Our tests on an **RTX 3070 (8 GB)** showed:

- **5–7% FPS increase.**
- GPU usage reduced from **88% to 66%.**
- **20% less GPU workload per frame.**
- Approximately **500 MB less VRAM usage.**

Especially beneficial for GPUs with 8 GB of VRAM.

🌧️ **Rain fix (optional)**  
Restores the missing open-world rain in game version 1.0.2.1. Enable it through the launcher (Settings > Game) or instantly via F10.

🌈 **Customize your HDR**  
New F10 settings for peak brightness, black level, overall brightness and HUD brightness.

🕹️ **Controller & Keyboard**

- Individual stick sensitivity and response curves.
- Press View + Menu simultaneously to open F10.
- New “Map / View” action for mouse and keyboard.

📸 **Photo Mode** now saves screenshots in PNG.  
🪟 **Alt+Enter** no longer forces exclusive fullscreen.

⚡ **NVIDIA**

- DLSS 5 (RTX 50): New 25% option and automatic pause when VRAM runs low.
- Reflex 2 Frame Warp (experimental): New range setting in F10, compatible with DLSS Frame Generation.
- Improved FPS limiter and Frame Generation handling.

🛡️ **Launcher & Security**

- VirusTotal detections reduced from **4–5 to just 1** in our latest scan. The launcher is still digitally unsigned.
- Full Windows manifest, standard user permissions and per-monitor DPI scaling.
- Improved privacy protection in diagnostic reports.

✨ **More FPS. Lower resource consumption. Same visual quality.**

💚 **Thank you for supporting VIctory Suspect!**

</details>

## Get started

Bring your own copy of the game. Download NVIDIA libraries separately if you plan to use DLSS or Reflex.

**[Windows setup](docs/INSTALLATION.md#windows)** &nbsp; · &nbsp; **[Linux from source](docs/INSTALLATION.md#linux)** &nbsp; · &nbsp; **[Upgrade an existing installation](docs/INSTALLATION.md#upgrade-or-switch-engines)**

1. **Select the game.** Open the Windows launcher and choose **Settings → Game folder**.
2. **Install the engine.** Choose **Versions → Download engine** or use **Add local ZIP** with the matching archive.
3. **Start playing.** Pick a profile in **Graphics**, apply it and press **Play**. The first launch prepares shaders.

On **Linux**, build the experimental launcher from [the current source](launcher/linux/README.md). It runs the Windows engine through Proton and umu-launcher.

> [!NOTE]
> Windows may warn you because the executables are unsigned. [Check your download](docs/INSTALLATION.md#choose-your-download) before running it.

## While playing

| Shortcut | Control | What to look for |
| :---: | --- | --- |
| <kbd>F2</kbd> | **Bogdy Menu** | Open it in story mode. Back up your save before making changes. |
| <kbd>F9</kbd> | **Performance monitor** | Compare rendered FPS with generated frames and displayed FPS. |
| <kbd>F10</kbd> | **Graphics** | Adjust HDR, toggle the rain fix or run a 60-second benchmark. On a controller, press **View + Menu**. |

[Check frame generation support](docs/COMPATIBILITY.md) · [Read the benchmark results](TEST_RESULTS.md) · [Troubleshoot a problem](docs/TROUBLESHOOTING.md)

## Releases

<p align="center">
  <a href="https://github.com/DKSus17/Suspect/releases/latest"><img src="https://img.shields.io/github/v/release/DKSus17/Suspect?label=release&amp;labelColor=161D25&amp;color=B6FA38&amp;style=flat" alt="Latest release"></a>
  <a href="https://github.com/DKSus17/Suspect/releases"><img src="https://img.shields.io/github/downloads/DKSus17/Suspect/total?label=asset%20downloads&amp;labelColor=161D25&amp;color=B6FA38&amp;style=flat" alt="Total release asset downloads"></a>
  <a href="https://github.com/DKSus17/Suspect"><img src="https://img.shields.io/github/stars/DKSus17/Suspect?label=stars&amp;labelColor=161D25&amp;color=B6FA38&amp;style=flat" alt="GitHub stars"></a>
  <a href="https://github.com/DKSus17/Suspect/releases/latest"><img src="https://img.shields.io/github/release-date/DKSus17/Suspect?label=released&amp;labelColor=161D25&amp;color=B6FA38&amp;style=flat" alt="Latest release date"></a>
</p>

| Version | Release notes and downloads | Source |
| --- | --- | --- |
| **v1.1.0** | [Bogdy Menu, GPU performance, HDR and rain](https://github.com/DKSus17/Suspect/releases/tag/v1.1.0) | [Browse v1.1.0](https://github.com/DKSus17/Suspect/tree/v1.1.0) |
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

[GPL-3.0 or later](LICENSE) · [Engine notices](engine/NOTICE.md) · [Launcher notices](launcher/NOTICE.md)

VIctory Suspect is an independent project with no affiliation with Rockstar Games, Take-Two, Microsoft or NVIDIA.
