# VIctory Suspect v1.2.0 · NVIDIA Edition

**Coming from v1.1.0?** Close the old launcher and run **VIctory-Suspect-Launcher.exe** from this release. Keep your existing engine installed. Open **Library → Versions** to install v1.2.0.

### Engine improvements since v1.1.0

- **Shadows and reflections.** Corrected sun shadow sampling targets dark squares on lit ground. A previously optional sun shadow fix is now enabled by default. An optimization associated with trails in reflections is now off by default.
- **Lighting and detail.** The engine corrects specific distant lamp profiles on surfaces, in mist and underwater. It also protects object detail at very low draw distances and checks ray hits before reading triangle data.
- **Rendering.** The CPU reuses valid graphics data for repeated draws. It can prepare commands on several threads and send ready work to the GPU while other commands are still being prepared. Your resolution and graphics preset stay the same.
- **Video memory and startup.** The engine follows the memory budget Windows reports and increases it gradually as memory becomes available. It checks the GPU, driver and settings before reusing cached pipelines. Allow shader and pipeline preparation to finish on first launch.
- **Image quality.** The game checks the target monitor for SDR or HDR to prevent washed-out whites on SDR displays. For optional NIS sharpening with DLSS or FSR, choose **F10 → Picture → DLSS sharpener → NIS** and set **Upscaler sharpening** above zero. RCAS remains the default for DLSS.
- **Controls and monitoring.** The window title shows **Real FPS** before frame generation. F9 and F10 keep their v1.1.0 layout. F10 releases the mouse while open, and PlayStation controller sticks have updated center and endpoint handling.
- **Streaming and audio.** The engine gives urgent reads more attention on eligible CPUs, can retry damaged cached reads and optimizes XMA and Opus decoding on supported hardware.

[All engine, launcher and compatibility changes since v1.1.0](https://github.com/DKSus17/Suspect/blob/v1.2.0/docs/UPGRADE-1.2.0.md)

### Launcher and downloads

The redesigned launcher has a green VS startup animation, compact controls and links to X, TikTok and Patreon. **Library → Versions** handles launcher and engine updates separately. The launcher checks the signed update list, verifies downloads and restarts after applying updates.

A fresh install through the launcher downloads **50.01 MB of engine data, down 38.8% from 81.75 MB**. If the launcher verifies all five shared libraries from your existing installation, it downloads only **23.64 MB**. For manual installation, choose **Add local ZIP** and select **VIctory-Suspect-v1.2.0.zip** (101.40 MB) without extracting it. All sizes use decimal MB and exclude the launcher, game data and NVIDIA downloads.

### In-game options

- **Rain fix** from v1.1.0 remains available in **Settings → Game → Rain fix** or **F10 → Picture → Rain Fix**. It restores missing open-world rain while missions and cutscenes keep their own weather.
- **SUSPECT Menu** is still included. Press **F2** in story mode. On supported builds, the loaded menu can provide your character (Jason, Lucia or Mandy), travel mode (on foot, driving or passenger), approximate in-game district and wanted stars for Discord. Coordinates and custom labels stay in the menu. Uncertain locations are omitted.
- **Show on Discord** is available under **Settings → Game** and in F10. You can turn it off before playing. This feature follows the Windows display language in 12 supported languages and needs Discord desktop and PowerShell 7 available as `pwsh.exe`. The game runs without them.
- **Official FSR** remains the default. **FSR4xyz 4.1.1b INT8** is an optional, unsigned community modification with unverified performance. Restart after changing **Graphics → FSR provider**. On RTX, select FSR in F10 to try it. Switching providers leaves DLSS selected if you use it. If you see artifacts, restore Official FSR and restart.

See **README.txt** for setup. Game files and NVIDIA DLSS libraries are excluded. Source archives, third-party notices and SHA-256 checksums are available separately.
