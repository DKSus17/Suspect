![VIctory Suspect · Player guide](media/play.svg)

[Home](../README.md)  ·  [Guides](README.md)  ·  [Releases](https://github.com/DKSus17/Suspect/releases)

# Installation and upgrades

[Español](GUIA.md) · [Downloads](#choose-your-download) · [Windows](#windows) · [DLSS 5](#dlss-and-dlss-5) · [Linux](#linux) · [Upgrades](#upgrade-or-switch-engines)

## Choose your download

| File in [v2.2.1](https://github.com/DKSus17/Suspect/releases/tag/v2.2.1) | When to use it |
| --- | --- |
| [VIctory-Suspect-Launcher.exe](https://github.com/DKSus17/Suspect/releases/download/v2.2.1/VIctory-Suspect-Launcher.exe) | Start here. The launcher downloads the engine for you. |
| [VIctory-Suspect-Engine-2.2.1.zip](https://github.com/DKSus17/Suspect/releases/download/v2.2.1/VIctory-Suspect-Engine-2.2.1.zip) | Only to install the engine by hand. It is about 371 MB (389 million bytes). Do not extract it. |
| [SHA256SUMS.txt](https://github.com/DKSus17/Suspect/releases/download/v2.2.1/SHA256SUMS.txt) | To check that a download is the published file. |
| Archives ending in `-source.zip` or `-licenses.zip` | To read or build the source and review the licenses. They cannot be installed as engines. |

> [!IMPORTANT]
> The executables are unsigned, so Windows may show a warning. To check a download, run the command below in PowerShell in the download folder and compare the entire hash with the one of the same file in the list. Stop if they differ.

```powershell
Get-FileHash -Algorithm SHA256 -LiteralPath .\VIctory-Suspect-Launcher.exe
```

## Windows

**You need** 64-bit Windows 10 or 11, an NVIDIA GTX 16, RTX 20 or newer, about 10 GB free for the cache and your own copy of the game, version 1.0.2.1. No game files are included.

1. Open `VIctory-Suspect-Launcher.exe`. Choose **Settings → Game folder** and select the folder that has `game_scarlett_master.exe`.
2. Open **Library → Versions** and choose **Download engine**. To install it by hand, choose **Add local ZIP** and select `VIctory-Suspect-Engine-2.2.1.zip` without extracting it. Check that 2.2.1 says **In use**.
3. In **Graphics → Advanced settings**, apply the **Starting point** for your card.
4. Recommended: in **Tools → Windows & PC → Driver profile**, choose **Set the profile**. Without it the game may close by itself. It changes a single driver value, for `victory-suspect.exe` only, and Windows asks for administrator permission.
5. Press **Play**. The first launch prepares the shaders and can take 30 minutes or more. Do not close it: the game opens by itself when they are ready.

In the game, press **F10** to check which settings are really running. If the launcher says that `vcruntime140.dll` or `msvcp140.dll` is missing, see [Troubleshooting](TROUBLESHOOTING.md#the-launcher-will-not-open).

## DLSS and DLSS 5

DLSS, Ray Reconstruction, Frame Generation, Reflex and Streamline come with the engine since 2.2.1. There is nothing to download or import. Only if the launcher says that files are missing, install the engine again, or open **Graphics → NVIDIA settings → Advanced settings → NVIDIA's files** and choose the [Streamline SDK 2.14.16 ZIP](https://github.com/NVIDIA-RTX/Streamline/releases/tag/v2.14.16) with **Choose ZIP**.

DLSS 5 is experimental, and you can play without it. What you need depends on your card:

- **RTX 50** — NVIDIA's model comes with the engine. We have no RTX 50, so we have not seen it run.
- **RTX 20, 30 or 40** — You need the openNR build of `nvngx_dlssnr.dll`. It is not NVIDIA's and it is not included. If you already have it on the PC, the launcher finds it by itself when it opens, checks it and puts it in place. You can also drop the file, its ZIP or its folder on the window, or press **Look for DLSS 5 on this PC** in **Graphics → NVIDIA settings**. The launcher downloads nothing. Then choose **openNR** in **Neural Rendering model**.

DLSS 5 stays off until you turn on **DLSS 5 Neural Rendering (Exp.)** in **F10 → NVIDIA and upscaling**. It costs FPS and video memory.

## Linux

Linux support is experimental: releases are tested on Windows only, and nobody had played 2.2.1 on Linux when it was published. The release has no Linux executable. On Linux, you build the launcher from this repository, and it runs the Windows engine through Proton with umu-launcher. You need the same processor, memory, NVIDIA GPU and game files as on Windows.

1. Install the dependencies and the launcher as the [Linux launcher guide](../launcher/linux/README.md) describes. The install script needs no administrator rights and adds **VIctory Suspect Launcher** to the applications menu.
2. Start the launcher and follow step 4 of that guide: **Versions → Download engine**, the game folder and **PLAY**. The launcher downloads the same engine as the Windows one. On the first start, it also downloads Microsoft's shader compiler and sets up Proton.

The Linux launcher has no self-update or NVIDIA driver profile. To update it, pull the repository and run the install script again.

For a setup problem, check [Troubleshooting](TROUBLESHOOTING.md#the-game-will-not-start-on-linux) first. If that does not help, [report your configuration](https://github.com/DKSus17/Suspect/issues/new?template=01-bug-report.yml) with the output of `victory-suspect-launcher --doctor`, which has no folders or names, and the step that failed.

## Upgrade or switch engines

First make a copy in **Library → Saved games → Make a copy**.

**From v1.2.0 or newer.** Update the launcher first. After it restarts, open **Library → Versions**, install the engine and check that **v2.2.1** says **In use**. Update both: the fixes for saved games are split between them.

**From an earlier version.** Close the launcher, replace `VIctory-Suspect-Launcher.exe` with the [new one](https://github.com/DKSus17/Suspect/releases/download/v2.2.1/VIctory-Suspect-Launcher.exe) and install the engine in **Library → Versions**.

- Keep your AppData folder. It has your saves, your settings and your shaders.
- If you come from 1.x, check your keys in F10. The launcher can [bring back the ones you had](FAQ.md#my-keys-changed-after-updating-from-1x-how-do-i-get-them-back).
- If you used the **High-End PC** preset, choose it again. Once is enough.

**To go back**, press **Use** beside the version you had, under **Installed engines**. Keep your earlier engine until you have tried the new one.

---

[← All guides](README.md) &nbsp; · &nbsp; [GPU compatibility →](COMPATIBILITY.md)
