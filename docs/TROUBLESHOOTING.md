![VIctory Suspect · Player guide](media/play.svg)

[Home](../README.md)  ·  [Guides](README.md)  ·  [Releases](https://github.com/DKSus17/Suspect/releases)

# Troubleshooting

[Startup](#the-launcher-will-not-open) · [Downloads](#the-engine-download-failed) · [Play](#play-is-unavailable-or-the-wrong-version-starts) · [Image quality](#dlss-is-unavailable-or-the-picture-looks-blurry) · [FPS](#the-fps-counters-disagree) · [Mods](#a-problem-started-after-enabling-mods) · [Get help](#still-stuck)

## The launcher will not open

- If Windows reports a missing `vcruntime140.dll` or `msvcp140.dll`, install the [Microsoft Visual C++ x64 redistributable](https://aka.ms/vs/17/release/vc_redist.x64.exe).
- If the window never appears on Windows 10, check the [WebView2 Runtime](https://developer.microsoft.com/microsoft-edge/webview2/).
- The executables are unsigned. Check the [release checksum](INSTALLATION.md#choose-your-download). Keep security software enabled.

## The engine download failed

Download [VIctory-Suspect-v1.2.0.zip](https://github.com/DKSus17/Suspect/releases/download/v1.2.0/VIctory-Suspect-v1.2.0.zip). In **Library → Versions → Add local ZIP**, choose the unopened archive. Source and license ZIPs cannot be installed as engines.

## Play is unavailable or the wrong version starts

Check **Settings → Game folder** for the folder containing `game_scarlett_master.exe`. Review missing files under **Before you play**. Under **Versions**, confirm the desired engine has the **In use** label.

## DLSS is unavailable or the picture looks blurry

Check **F10 → NVIDIA and upscaling → Upscaler**. GTX 16 series cards use FSR. On RTX, close the game and check the [NVIDIA files](INSTALLATION.md#windows) if the selected upscaler is missing. **Working now** shows the active settings.

If F9 shows **Not running** next to **Upscaler** or **Neural Rendering (DLSS 5)**, the amber line under it gives the reason. Include that line in your report. Neural Rendering pauses while video memory runs low and resumes after 300 stable frames.

If only the road briefly loses detail while driving fast, CPU-limited systems can still show this behavior. A short pause of about one second when the world loads is also a known issue. Report persistent flickering with the location and graphics settings.

## The picture looks too bright

Make sure Windows is using the intended display and check the HDR setting for that display. Use SDR for a screen without HDR. Restart before fine-tuning brightness in **F10**.

## A problem started after switching FSR providers

Return to **Graphics → FSR provider → Official FSR** and restart the game. The optional FSR 4 INT8 provider is an unsigned and uncertified modification by fsr4xyz. Please record the GPU, driver, active upscaler and provider when reporting the issue. [Provider details](COMPATIBILITY.md#fsr-providers).

## Discord activity is missing or unexpected

- To disable Rich Presence, set **Settings → Game → Show on Discord → Off** before playing. Also check the activity detection settings in Discord itself.
- To use it, open Discord Desktop with activity sharing enabled. Check that PowerShell 7 is available by running `Get-Command pwsh.exe` in PowerShell. This integration is optional.
- Additional story details depend on the in-game menu being enabled and data being available. [Review the privacy settings](FAQ.md#what-does-discord-show).

## The FPS counters disagree

**Real FPS** in the window title measures the rendering rate before frame generation. **F9** distinguishes rendered and generated frames. Record both numbers, the cap, resolution, upscaler and scene. For comparisons, repeat the same route with the same save and settings. A dash means the counter could not measure that value.

## A problem started after enabling mods

Make a backup under **Saved Games → Make a copy**. Disable **Mod menu in the game** under **Mods**, restart and repeat the same steps. If the problem persists, include the engine version and active mods in your report.

## Still stuck?

[Open a bug report](https://github.com/DKSus17/Suspect/issues/new?template=01-bug-report.yml) with the shortest steps that reproduce the problem. Remove usernames and personal paths from screenshots and logs. Keep game files, saves and memory dumps out of Issues.
