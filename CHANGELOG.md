![VIctory Suspect · Release history](docs/media/history.svg)

[Home](README.md)  ·  [Guides](docs/README.md)  ·  [Releases](https://github.com/DKSus17/Suspect/releases)

# VIctory Suspect changelog

[v2.0.1](#v201) · [v2.0.0](#v200) · [v1.2.0](#v120) / [v1.1.0](#v110) · [v1.0.1](#v101) · [v1.0.0](#v100) · [Development history](#development-history)

## v2.0.1

- **Startup** — Fixed a deadlock that could leave the launcher on *Preparing* when Streamline looked for DLSS 5 Neural Rendering files during graphics initialization.
- **HDR** — The engine reads the selected monitor's HDR state and brightness. It falls back to SDR if it cannot identify that output reliably.
- **Controller shortcut** — With the game focused and menus closed, press **End** to turn off keyboard and mouse gameplay input. Press it again to restore them. This lasts for the session and leaves your saved controls alone. F6 still controls cursor capture.
- **Ultrawide** — Match monitor now accepts custom wide resolutions beyond the fixed list. On supported Series X layouts the HUD follows the wide frame by default. You can still select **Centered** in F10. The launcher recognizes 32:10, 48:9 and 64:9 displays.
- **Linux / Proton** — [Optional NVIDIA profile](https://github.com/DKSus17/Suspect/blob/v2.0.1/launcher/linux/PROTON.md) with a verified SDK importer, shader heap settings, native compiler, HDR and foliage options. Experimental.

Update the launcher, then use **Library → Versions** to install and select the official **v2.0.1** engine. If you tried a local workaround, check which engine says **In use**. Keep your AppData folder and saves.

[Setup and limitations](docs/v2.0.1/release/notes.md) · [Español](docs/v2.0.1/release/notas.md)

## v2.0.0

[English notes](docs/v2.0.0/release/notes.md) · [Notas en español](docs/v2.0.0/release/notas.md)

### Engine
- New engine optimized for NVIDIA.
- Profile-guided optimization (PGO) uses data from real gameplay. In an earlier 2.0.0 build we measured **27.1 FPS with PGO and 26.1 FPS without it**. One run per build on a Ryzen 5 5600X and RTX 3070 at 1080p with DLSS and Frame Generation off. Results vary.
- Memory mode for PCs with 16 GB of RAM or less.
- New loading screen while the shaders are prepared.

### Graphics
- **Beer RR (Raw Reflections)**, available on RTX cards under **F10 → NVIDIA and upscaling**.
- DLSS, Ray Reconstruction, Reflex and frame generation (NVIDIA's on RTX 40 and 50, FSR on the rest).
- Picture modes: Series S, Series X, PS5 Pro, 1080p and 1440p. Presets for consoles, 8 GB cards and high-end PCs.
- Ray tracing off, lite or full. HDR with adjustable peak brightness, paper white and tone mapping.
- Separate options for shadows, reflections, water, textures, draw distance, traffic, pedestrians and ultrawide.

### In the game
- The new F10 menu explains each setting and includes **Optimize for my PC**.
- F9 cycles through Compact, Advanced, Developer and hidden.
- DualSense support includes haptics, adaptive triggers, the speaker and the light bar.
- Remap keys, drive with the keyboard and use a controller and keyboard together.
- Achievements kept on your PC.
- VISE 0.9.5 mod menu in Suspect's style, on Insert. The old F2 menu is gone.

### Launcher
- New design and logo, in 13 languages. Engine option names are available in English and Spanish.
- Search engine settings, apply presets and back up your configuration.
- Launcher and engine updates from GitHub Releases.
- Back up saves, manage disk space, switch engines, create reports and run benchmarks.
- Your own music, with volume and start time controls. Links to Discord and Fluxer.

### Fixed
- Addressed a GPU hang during firefights with explosions.
- Addressed a suspected cause of flicker with Lite ray tracing.
- Fixed a crash when retrieving a Vehicle Workshop vehicle a second time.

### Before you play
- Your saves and settings stay. Check your keys in F10 if you had changed them.
- The first launch rebuilds shaders and can take 30 minutes or more.
- With frame generation on, shadows and map icons can jump a little.
- You need 64-bit Windows, an NVIDIA GTX 16, RTX 20 or newer, about 10 GB free and your own copy of the game. No game files are included.

## v1.2.0

[Detailed changes since v1.1.0](docs/UPGRADE-1.2.0.md) · [Desglose en español](docs/CAMBIOS-1.2.0.md)

### Graphics and lighting

- **Sun shadows.** Corrected point sampling targets dark squares on sunlit ground. A previously optional fix for sun shadow data is now enabled by default.
- **Reflections and lights.** An optimization linked to reflection trails is disabled by default. Six light profiles now sample correctly on surfaces, in mist and underwater. Underwater volumes share consistent boundaries.
- **Geometry and detail.** A ray must hit a triangle before reading its data. Very low draw distances preserve more object detail while grass and small-object culling continue to scale.
- **Scope.** The graphics tests cover specific code paths. Overall flicker while panning the camera has not been measured across versions.

### Engine changes since v1.1.0

- **CPU and GPU work.** Repeated draws can reuse validated resource views and descriptor tables. The engine can share short command lists across workers and submit completed commands as soon as their dependencies allow. After a delayed frame, the frame clock resets its timing to avoid a burst of catch-up frames.
- **Video memory.** The engine respects the video memory budget reported by Windows when available. It restores the budget gradually as pressure drops. Compatible cards with less than 10 GiB of dedicated memory can use direct uploads for eligible transfers. Ray tracing can reuse temporary allocations.
- **Startup.** Before reusing prepared pipelines, the engine checks the GPU, driver and graphics settings. The first launch or a change in these settings can still require shader and pipeline preparation.
- **Displays.** The engine checks the selected display or the display hosting the game window. This addresses washed-out whites on SDR screens when another monitor has HDR enabled. The [v1.2.0 checks](TEST_RESULTS.md#v120) cover SDR on one display.
- **DLSS and sharpening.** The engine considers available memory before preparing Super Resolution again after a Ray Reconstruction reset. [Optional NIS sharpening](docs/COMPATIBILITY.md#sharpening) works after DLSS or FSR upscaling. DLSS keeps RCAS as the default. F10 checks frame generation availability and reports its active state.
- **Controls and overlays.** F10 releases the mouse while open and stops accepting game controls when the game loses focus. PlayStation stick input now accounts for the center and endpoints over USB and Bluetooth. The engine looks for the game window when mods open extra windows.
- **Real FPS.** The title shows the version and the number of frames rendered per second before frame generation. F9 and F10 keep their v1.1.0 layout. The engine now keeps the existing 120 FPS cap through a 60 Hz display request while preserving cutscene timing.

### Launcher and installation

- The green VS icon appears on the launcher and game window. The redesigned launcher includes a VS startup animation, compact selectors, keyboard navigation and links to X, TikTok and Patreon.
- Under **Library → Versions**, check GitHub for separate launcher and engine updates or add a local ZIP. The launcher verifies the signed update list and downloads, then restarts after applying an update.
- [Engine downloads](TEST_RESULTS.md#engine-download-size-compared-with-v110) drop from 81.75 MB to 50.01 MB on a fresh install via the launcher. If all five shared libraries match, the launcher downloads only 23.64 MB. The complete manual ZIP is 101.40 MB. Sizes are decimal and exclude the launcher, game data and NVIDIA downloads.
- Manually importing NVIDIA files again verifies their SHA-256 checksums and can replace damaged copies even when the file size looks correct.

### In-game options

- The optional **Rain fix** from v1.1.0 remains available in **Settings → Game** and **F10 → Picture**. Missions and cutscenes keep their own rain.

- **F2** still opens the bundled SUSPECT Menu in story mode. It adapts Bogdy Menu by ByBogdy, built on ACDevkit’s Kerosene with ViceHook by Ethan Aldrich.
- **Settings → Game → Show on Discord** controls Rich Presence. With the menu loaded on a supported build, activity can include the current character, travel mode, approximate in-game district and wanted stars. The helper uses the Windows language where supported. It requires Discord desktop and PowerShell 7.
- **Graphics → FSR provider** defaults to **Official FSR**. The optional **FSR4xyz 4.1.1b INT8** provider is an unsigned, uncertified community modification. Restart the game after changing providers. On RTX, select FSR in F10 to try it. Switching providers leaves your DLSS selection in place.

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
