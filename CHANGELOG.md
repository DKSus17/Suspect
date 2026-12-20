![VIctory Suspect · Release history](docs/media/history.svg)

[Home](README.md)  ·  [Guides](docs/README.md)  ·  [Releases](https://github.com/DKSus17/Suspect/releases)

# VIctory Suspect changelog

[v1.2.0](#v120) / [v1.1.0](#v110) · [v1.0.1](#v101) · [v1.0.0](#v100) · [Development history](#development-history)

## v1.2.0

- The green VS icon identifies the launcher and the game window. **Library → Versions** lets you check GitHub for updates and install a local ZIP. The launcher and engine have separate update controls.
- The window title shows **v1.2.0** and **Real FPS**. This figure counts frames rendered before frame generation. The **F9** monitor and **F10** settings use the familiar layout.
- **SUSPECT Menu** is available in story mode with **F2**. It adapts Bogdy Menu by ByBogdy, built on ACDevkit’s Kerosene with ViceHook by Ethan Aldrich.
- **Settings → Game → Show on Discord** controls optional Rich Presence. With the menu loaded, the activity can include the current character, travel mode, approximate in-game district and wanted stars. The helper uses the Windows language where supported.
- **Graphics → FSR provider** defaults to **Official FSR**. The optional **FSR 4 INT8** provider by fsr4xyz is an unsigned, uncertified community modification. Restart after changing providers. DLSS is configured separately.
- The engine selects the display for SDR or HDR output. The [v1.2.0 checks](TEST_RESULTS.md#v120) cover one SDR display. HDR and other displays need separate testing.

[Installation](docs/INSTALLATION.md) · [Guía en español](docs/GUIA.md) · [Release files](https://github.com/DKSus17/Suspect/releases/tag/v1.2.0)

## v1.1.0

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

## v1.0.1

December 18, 2026

[Release notes and downloads](https://github.com/DKSus17/Suspect/releases/tag/v1.0.1) · [Source code](https://github.com/DKSus17/Suspect/tree/v1.0.1)

### Gameplay and rendering

- Textures load more reliably when the CPU is busy. Roads stay sharper at speed, and demanding scenes stutter less.
- Fixed character flicker with ray tracing set to **Lite** or **Off**.
- To reduce smearing, frame generation resets after a stall longer than 100 ms, a resize or a skipped frame. DLSS resets after menus, loading screens and Alt+Tab.

### Frame generation

| GPU | Available modes |
| --- | --- |
| RTX 20 and 30 series | FSR 2× |
| RTX 40 series | DLSS 2× |
| RTX 50 series | DLSS 2× and up to 6× |

Only one frame generator runs at a time. See the testing limits below for modes above 2×.

- **DLSS 5** is requested on every RTX card. At release, the driver exposed it only on the RTX 50 series. If the driver enables it on more cards, this build can use it without an update.
- **Ray Reconstruction** and **DLSS 5** have separate controls in the launcher and F10.
- **MFG Unlocker** is optional, unofficial and supplied separately by the player. The launcher shows the selected file’s path, SHA-256 checksum and signature status.

### Launcher and in-game controls

- **F2** opens the mod menu, now enabled by default. Turn it off under **Mods**.
- **F9** separates rendered and generated frames, shows the displayed FPS and measures the multiplier. A dash (—) means the value could not be measured. The monitor now sits at the top center.
- **F10** explains why a setting has no effect. **Working now** shows what is active.
- **Settings → Start without the launcher** creates a desktop shortcut. Steam and Big Picture accept `--play` in the launch options. If shaders need preparation, the launcher shows progress and starts the game when ready.
- Added four performance profiles, 21:9 and 32:9 support, and guidance for setting up NVIDIA files. Benchmarks now identify the exact build tested.
- Choose from 13 languages in the sidebar below Discord.

### What we measured

We ran one session per PC. FPS counts include only frames rendered by the engine. Results depend on the scene and hardware.

| Test system | Settings | Rendered FPS | Stutters | Shader preparation |
| --- | --- | --- | --- | --- |
| RTX 3070 · Ryzen 5 5600X | 1080p · DLSS Quality | 26–30 | 20 per minute | 8 min |
| RTX 5080 · Ryzen 7 9850X3D | 4K · DLSS Balanced · 2× frame generation · 40 FPS cap | 38 | One over 100 ms in 12 min | 3 min |

On the RTX 3070, the first v1.0.1 beta recorded 47 stutters per minute and performed similarly to v1.0.0. The RTX 5080 figure counts only stalls longer than 100 ms, so the two rows use different measures.

### Known issues and testing limits

- Roads can still look blurry for a moment when the CPU is the bottleneck.
- Loading the world can cause a pause of about one second.
- Multi Frame Generation at 3× and above remains untested by our team.
- The 11 new languages use machine translations reviewed once. Native speakers can help by reporting awkward wording and the screen where it appears.
- The executables are unsigned. Windows may show a warning when you open them.

---

## v1.0.0

December 17, 2026

[Release notes and downloads](https://github.com/DKSus17/Suspect/releases/tag/v1.0.0) · [Source code](https://github.com/DKSus17/Suspect/tree/v1.0.0)

### Engine

- Fixed black bars in borderless fullscreen. At 1920 × 1080, the game previously used a 1920 × 1049 viewport.
- The engine records which shaders it has tested with your GPU and driver. Later versions prepare only new shaders. Changing keyboard or mouse bindings no longer invalidates prepared shaders.
- On 8 GB cards, textures and map data can use two-fifths of video memory, up from one third. Systems with at least 14 GB of RAM have more room for disk reads. We haven’t measured the impact of these changes.
- The engine logs game file reads that take longer than 250 ms to help diagnose pauses while driving.

### Launcher

- Added one-click engine downloads with file verification, clearer setup instructions and a list of missing game files when launch is blocked.
- Added an optional in-game mod menu under **Mods** and a shortcut to the folder for custom mods. The menu is off by default in v1.0.0.
- Added a Patreon button, a one-time prompt for a missing NVIDIA driver profile and the option to create a diagnostic ZIP before playing.
- Added two experiments, both off by default. One changes how the engine waits for lit windows. The other adds texture-reading threads on CPUs with 12 threads or fewer.

---

## Development history

These builds were internal milestones on December 17, 2026. They were never published as separate releases.

### 1.0.0-beta.2

- Fixed a first-launch issue where the launcher copied NVIDIA files too late for DLSS to start.
- F9, F10 and benchmark results now report the active upscaler. F9 explains how to restore a missing selection.

### 1.0.0-beta.1

- Rebuilt F9 with compact, advanced, developer and hidden modes. F10 controls position, size, opacity and displayed metrics.
- F10 stages settings for review and lets you apply or discard them together. Display changes require confirmation within 15 seconds.
- Added hardware-based recommendations, three custom profiles, a 60-second benchmark and recovery of the last stable settings.
- Added GPU temperature, power, clock and Resizable BAR readings. Crash reports include the cause and the preceding 30 seconds.
- Fixed Windows CPU throttling requests, stalled texture queues, memory accounting for pending copies and a hang while reporting GPU loss.
- Added opt-in experiments for regional VRAM management, VSync frame pacing, per-memory-type locking and Super Resolution with Ray Reconstruction.
- The launcher respects changes made in F10, uses the same recommendations and includes recent benchmarks in diagnostic reports.

### Initial internal build

The first engine and launcher builds used version 1.0.0. See the [archived test report](TEST_RESULTS.md) for early measurements.
