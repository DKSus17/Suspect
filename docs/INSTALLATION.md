![Suspect · Player guide](media/play.svg)

[Home](../README.md)  ·  [Guides](README.md)  ·  [Releases](https://github.com/DKSus17/Suspect/releases)

# Installation and upgrades

[Español](GUIA.md) · [Downloads](#choose-your-download) · [Windows](#windows) · [DLSS 5](#dlss-and-dlss-5) · [Mods](#mods) · [Linux](#linux) · [Upgrades](#upgrade-or-switch-engines)

## Choose your download

| File in [v3.3.1](https://github.com/DKSus17/Suspect/releases/tag/v3.3.1) | When to use it |
| --- | --- |
| [Suspect-Launcher.exe](https://github.com/DKSus17/Suspect/releases/download/v3.3.1/Suspect-Launcher.exe) | Start here if this is a new installation. The launcher downloads the engine you choose, Suspect Native or Suspect Classic. |
| [VIctory-Suspect-Launcher.exe](https://github.com/DKSus17/Suspect/releases/download/v3.3.1/VIctory-Suspect-Launcher.exe) | The same launcher, byte for byte, under the name it had up to 2.4.0. Use it to [replace an earlier launcher by hand](#upgrade-or-switch-engines). It is also the file that the launchers of 2.x download to update themselves. |
| [Suspect-Classic-3.2.1.zip](https://github.com/DKSus17/Suspect/releases/download/v3.3.1/Suspect-Classic-3.2.1.zip) | Only to install Suspect Classic by hand. It is about 380 MB. Do not extract it. |
| `Suspect-Native-3.3.1.exe` | Suspect Native 3.3.1, a modified version of another free project (GPL-3.0-or-later, [credits](../README.md#license-and-notices)), with Suspect's identity. The launcher downloads it, checks it and puts it in its place by itself. |
| [SHA256SUMS.txt](https://github.com/DKSus17/Suspect/releases/download/v3.3.1/SHA256SUMS.txt) | To check that a download is the published file. |
| Archives ending in `-source.zip` or `-licenses.zip` | To read or build the source and review the licenses: `Suspect-v3.3.1-source.zip` and `Suspect-v3.3.1-licenses.zip`. `Suspect-Native-3.3.1-source.zip` is the source of Suspect Native, apart from ours. They cannot be installed as engines. |

The files of the versions up to 2.4.0 keep the names they were published with, such as `VIctory-Suspect-Engine-2.4.0.zip`.

> [!IMPORTANT]
> The executables are unsigned, so SmartScreen or your antivirus may warn about them. Keep your antivirus on. To check a download, run the command below in PowerShell in the download folder and compare the entire hash with the one of the same file in the list. Stop if they differ. Suspect Native also makes its own program on your PC, from your copy of the game: `suspect-native.exe`, called `suspect-native.new` while it is written. It is not signed either, and [your antivirus may warn about it](FAQ.md#my-antivirus-warns-about-suspect-native-is-it-a-virus) at the first start.

```powershell
Get-FileHash -Algorithm SHA256 -LiteralPath .\Suspect-Launcher.exe
```

## Windows

**You need** 64-bit Windows 10 or 11 and your own copy of the game: the launcher warns you if its version is not the supported one. No game files are included. What else you need depends on the engine:

- **Suspect Classic** — An NVIDIA GTX 16, RTX 20 or newer, a CPU with AVX2 and about 10 GB free for the cache. On a GTX 16 the light indoors comes out wrong: use Native.
- **Suspect Native** — An NVIDIA GTX 16, RTX 20 or newer, an AMD RX 6000 or newer, or an Intel Arc. These do not work: GTX 10 and older, RX 5000, RX 500 and older. What it asks of the card: Direct3D 12 feature level 12_0, Shader Model 6.6, resource binding tier 3, tiled resources tier 2, mesh shaders and enhanced barriers, which need a recent driver. Resizable BAR is not required. We have tried it on Windows 11 only.

You do not have to look your card up: the launcher asks it, and says for each engine whether it can run and, if not, why.

1. Open `Suspect-Launcher.exe`. Choose **Settings → Game folder** and select the folder that has `game_scarlett_master.exe`.
2. Open **Library → Versions** and install your engine. You can have both.
   - **Suspect Native** — Press **Install** on SUSPECT NATIVE.
   - **Suspect Classic** — Choose **Download engine**. To install it by hand, choose **Add local ZIP** and select `Suspect-Classic-3.2.1.zip` without extracting it. Check that 3.2.1 says **In use**.
3. Choose **SUSPECT NATIVE** or **SUSPECT CLASSIC** on the first page. The launcher remembers the last one you used.
4. Suspect Classic only: in **Graphics → Advanced settings**, apply the **Starting point** for your card.
5. Suspect Classic only, recommended: in **Tools → Windows & PC → Driver profile**, choose **Set the profile**. Without it the game may close by itself. It changes a single driver value, for the game's own file only (`suspect-classic.exe`, and the names it had before), and Windows asks for administrator permission. The driver knows the game by its file name, so if you set the profile in an earlier version you have to set it again once when you move to 3.0.0.
6. Press **Play**. With Classic, the first launch prepares the shaders and can take 30 minutes or more. With Native, the first launch makes the game's programs from your own game files. That is long, and it may go on in the second start. In the only series we have measured (Ryzen 5 5600X, RTX 3070), the first start took about 12.5 minutes and the second about 13 more, after we had stopped the background compiling. Your PC may take more or less. Do not close it: the game opens by itself when they are ready.

With Classic, press **F10** in the game to check which settings are really running. Native has its own menu, on **F1**. If the launcher says that `vcruntime140.dll` or `msvcp140.dll` is missing, see [Troubleshooting](TROUBLESHOOTING.md#the-launcher-will-not-open).

### Choose the data folder

The engines, the shader caches and the saved games go in `%LOCALAPPDATA%\Suspect`. In a new installation, while there is nothing in it yet, the first page of the launcher says so and has **Change…**: choose another place, and the launcher makes a `Suspect` folder there and opens again. It has to be on a drive of this PC, outside the game's folder. Do it before you install an engine: afterwards the button is gone, and the launcher moves nothing that already exists.

Your choice is noted in `%LOCALAPPDATA%\Suspect\home.txt`. That note, a few small files of the launcher and the data of WebView2 stay in AppData. If the folder you chose is not there, for example because its drive is not connected, the launcher says so and makes nothing anywhere else. To go back to the usual folder, delete `home.txt`: that deletes none of your data.

## DLSS and DLSS 5

**Suspect Native.** NVIDIA's and AMD's files are not part of it. On an NVIDIA card, once a version of Classic is installed, the launcher gives it that version's files: DLSS, Ray Reconstruction, frame generation, Streamline and, from Classic 3.0.0 on, the DLSS 5 file for your card. Native keeps them if you delete Classic. Without Classic, and for AMD's files, the **Graphics** page has **DLSS and FSR files** while Native is in use: Native then fetches them from NVIDIA's and AMD's own GitHub and checks them. If NVIDIA's files are missing, the first page says so and has the same **Download** button. The DLSS 5 file is not in that download. The rest of this section is about Suspect Classic.

**Suspect Classic.** DLSS, Ray Reconstruction, Frame Generation, Reflex and Streamline come with the engine since 2.2.1. There is nothing to download or import. Only if the launcher says that files are missing, install the engine again, or open **Graphics → NVIDIA settings → Advanced settings → NVIDIA's files** and choose the [Streamline SDK 2.14.16 ZIP](https://github.com/NVIDIA-RTX/Streamline/releases/tag/v2.14.16) with **Choose ZIP**. In a new installation with an RTX card, Ray Reconstruction is on from the start. Settings you already had do not change.

DLSS 5 is experimental, and you can play without it. What you need depends on your card:

- **RTX 50** — NVIDIA's model comes with the engine. We have no RTX 50, so we have not seen it run.
- **RTX 20, 30 or 40** — You need the openNR build of `nvngx_dlssnr.dll` and the NVIDIA driver 610.88 or newer. The build is NVIDIA's model changed with [openNR](https://github.com/clshortfuse/openNR) (MIT), which is not part of this project. The 3.0.0 engine brings NVIDIA's model and a small file with the differences. From the two, the launcher makes the build on your PC, checks it and puts it in place. It takes about 276 MB. The launcher also chooses **openNR** in **Neural Rendering model**, once, unless you had chosen already. If you reset that page, choose **openNR** again. DLSS 5 pauses while an external MFG Unlocker generates frames. We have not tried it in the game with this build in this version.
- **If the file is missing**, for example with an earlier engine — The launcher looks for your own copy when it opens. You can also drop the file, its ZIP or its folder on the window, or press **Look for DLSS 5 on this PC** in **Graphics → NVIDIA settings**. The launcher checks it and downloads nothing.

DLSS 5 stays off until you turn on **DLSS 5 (Neural Rendering)** in **Graphics** in the launcher, or **DLSS 5 Neural Rendering (Exp.)** in **F10 → NVIDIA and upscaling**. It costs FPS and video memory.

## Suspect Native's options

With Suspect Native in use, on Windows, the launcher has two shortcuts for its options:

- **Recommended for your PC** — On its pages of options, with the game closed. It suggests settings from your card, your memory, your processor and your screen, and shows each change with its reason. Nothing changes until you press **Apply**, and **Undo: Recommended for your PC** puts the options back. It is a starting point, not a test of your PC. Frame generation is left off: turn it on afterwards if you want it. We only have measurements of an RTX 3070.
- **Share these settings** — In **Graphics**. **Save to a file** saves your graphics options to a small file for another player. **Open a file** opens one of theirs and shows each change before it is applied. The file carries nothing of your PC, nor your resolution, frame rate limits or keys. To be able to go back, save your own to a file first.

## Benchmarks with VIrage

**Benchmarks** has [VIrage](https://github.com/VIrage-bench/VIrage), an open benchmark for this game made by another project (GPL-3.0-or-later). It works with Suspect Classic and Suspect Native from 3.1.0 on.

- **Tests** — Quick: one 60-second route, about 1 min 30 s. Reference: the seven passes, each after a warm-up flight, about 24 min. The PortWatch choice is those same seven as PortWatch asks for them: with the warm-up, and the ray-traced shadows on Low, about 25 min. Keep the game in front meanwhile, as VIrage takes pictures of it.
- **The first time** — VIrage is downloaded (5.2 MB) and your engine's cache is copied for it (about 5 GB per engine, or as much as yours takes). If you have not played with that engine before, the first test is much longer. **Storage** lets you delete those copies.
- **If you used VIrage before 3.3.0** — The launcher now uses VIrage 1.1.2, and downloads it again. Earlier results cannot be compared with the new ones.
- **Profiles** — Series S (1080p output) and Series X (4K output). Series X is validated only on a 4K screen.
- It needs DLSS or FSR. It uses no frame generation and no motion blur, and does not change your settings, mods or saved games.
- **Nothing is uploaded.** **Export to PortWatch** copies the files and a picture to a folder; you send them yourself, and PortWatch decides whether it accepts them.

## Mods

Suspect comes with no mods, and does not download or recommend any. You bring your own, and both engines read the same folder: `%LOCALAPPDATA%\Suspect\mods`, or `mods` in the [data folder you chose](#choose-the-data-folder). Updates of the launcher and of the engines do not touch it, so you do not have to move your mods or install them again.

1. Drop the mod on the launcher's window: its ZIP, `.7z` or `.rar` without extracting it, its folder, or its `.asi` or `.dll` file. You can drop several at once. You can also press **Add mod…** in **Mods**.
2. If the mod would replace something, or has files that are not copied, the launcher shows you first. Choose **Add** or **Cancel**.
3. Play. Afterwards, the mod's row in **Mods** says whether it loaded in the last session and, if it did not, why. That it loaded does not mean that everything in it works.

> [!WARNING]
> Mods are programs made by other people. Use only those you trust, in story mode only, and make a copy in **Library → Saved games** first. Keep your antivirus on and do not make an exclusion for a mod. If the antivirus takes a file away, the launcher does not put it back.

- **Turn one off** — Each mod has a switch. It takes effect at the next start.
- **Take one out** — **Remove** deletes nothing: the files go to the `backups` folder of Suspect's data.
- **Update one** — Drop the new version. The earlier files go to `backups`, and the settings files that you had changed are kept.
- **Find out which one causes a problem** — Press **Play once without mods**. If the problem is gone, turn your mods off one by one. An external MFG Unlocker is apart from your mods, and can still load in that start. With Native, so can a `winmm.dll` placed next to its programs: **Mods** tells you if there is one. Since 3.2.0, that start leaves out an `xinput1_4.dll` placed beside `suspect-native.exe`.
- **Suspect Native's keys** — In **Mods → Keys and controls in SUSPECT NATIVE** you can leave F1 to F4 to your mods, and the menu then opens with F10. Or stop F10 from opening it, and use F1. You can also leave the keyboard and mouse to another program. It applies from the next start.
- **`.7z` and `.rar`** — Windows itself opens them. If the file is damaged, has a password or Windows cannot read it, extract it yourself and drop the folder.
- **Installers and other programs** — The launcher never runs or copies an `.exe`, an `.msi`, a `.bat` or a `.ps1` that comes with a mod. The mod's `.js` and `.py` files are copied. A mod that needs its own installer or its own loader may not work this way: follow its author's instructions.
- **Two engines** — A mod made for one engine may not work with the other, and a new version of an engine can break a mod.
- **Mods in the folder of one version** — Those in `versions\v2.4.0\mods`, for example, load with that version only. **Mods** tells you and offers **Bring them over**, which moves them to the common folder.

Close the game before you add, turn off or take out a mod.

### If you had the mods of the 2.x launcher

The launchers of 2.x put in or downloaded four mods: the menu on **Insert** (SUSPECT Menu, which is VISE), Spotify Radio, VI Emotes and Kerosene. The 3.0.0 launcher has none of them, and they do not come with the 3.0.0 engine. There, **Insert** opens nothing.

- **The mods you put in the `mods` folder yourself** stay where they are, and the engines go on reading them.
- **Those four stay in the 2.x engine that has them.** To use them, press **Use** on that version in **Library → Versions**. The launcher does not take them to the new engine.
- **To turn that menu off**, choose the 2.x engine and open **Mods**. **Menu put in by the launcher** has **Turn it off** and **Turn it on**. The other three need the menu.
- **Take Spotify Radio out with its own installer, with the game closed.** It changed files in the copy of the game that you chose. The installer is `SUSPECT-SpotifyRadioSetup-2.0.1.exe`, in the folder `versions\<version>\community` of the launcher's data. While the radio is installed, the 3.0.0 launcher keeps the data folder's earlier name, `VIctorySuspect`, tells you so and lets you play. The folder gets its new name at the first start after you take it out. Do it **before you delete the engine that has it**. If the installer gives an error because the game was updated or verified later, verify the game's files in your store and then delete that engine. The originals are beside the changed files, with `.spotify-radio-original` at the end.
- **When you delete an engine**, the mods in its folder are not deleted: they go to `backups`, and the radio's installer with them.

## Linux

Linux support is experimental: we test the releases on Windows only. Testers have tried Suspect Native on Linux with a Radeon and with an NVIDIA card, and it has problems with both. With an NVIDIA card it can stop the graphics card, and it stutters: there is no fix for it. With a Radeon it was [very slow](#radeon-on-linux-suspect-native-from-steam) up to 3.2.2; 3.3.0 has a fix that we have not confirmed. The release has no Linux executable. On Linux, you build the launcher from this repository, and it runs the Windows engines through Proton with umu-launcher: Suspect Classic with an NVIDIA card, Suspect Native also with a Radeon or an Intel card that has mesh shaders. With an NVIDIA card it starts Suspect Classic unless you choose the other. You need the same processor, memory, graphics card and game files as on Windows.

1. Install the dependencies and the launcher as the [Linux launcher guide](../launcher/linux/README.md) describes. The install script needs no administrator rights and adds **Suspect Launcher** to the applications menu.
2. Start the launcher and follow step 4 of that guide: the engine for your card in **Versions**, the game folder and **PLAY**. The launcher downloads the same engines as the Windows one. On the first start, it also sets up Proton and, for Suspect Classic, downloads Microsoft's shader compiler.

The Linux launcher has no self-update or NVIDIA driver profile. To update it, pull the repository and run the install script again.

### Radeon on Linux: Suspect Native from Steam

The Linux launcher installs Suspect Native, starts it and sets the variable of step 4 by itself. These steps are for starting it from Steam without that launcher. **With a Radeon it ran at about 5 FPS.** 3.3.0 turns on a tester's fix when the variable of step 4 is set: without it, it is still that slow. We have not confirmed it. On RX 7000 and newer, panes of glass and signs should no longer flicker in green and red. We have not tried these steps ourselves. The card needs mesh shaders: a Radeon RX 6000 or newer, with an up-to-date Mesa.

1. Install a Proton: GE-Proton 11-19 or newer from [its releases](https://github.com/GloriousEggroll/proton-ge-custom/releases), unpacked in Steam's `compatibilitytools.d` folder, or Proton Experimental from Steam. Do not use GE-Proton 11-18: its author withdrew it. Restart Steam after you unpack one.
2. Download [`Suspect-Native-3.3.1.exe`](https://github.com/DKSus17/Suspect/releases/download/v3.3.1/Suspect-Native-3.3.1.exe) and put it in your game folder, next to `game_scarlett_master.exe`. It makes a folder called `native` there.
3. In Steam, choose **Games → Add a Non-Steam Game to My Library → Browse**, select that file and add it.
4. Open the **Properties** of the new entry. In **Compatibility**, force the use of a compatibility tool and choose the Proton of step 1. In **Launch Options**, type `radv_wait_for_vm_map_updates=true %command%`: without it, a tester with an RX 9070 got a black screen soon after the world loaded.
5. Press **Play** in Steam. The first start makes the game's programs from your own game files and compiles its shaders, which takes long. Let it finish.
6. In the game, F1 opens the menu. Close the game from there, not with **Stop** in Steam.

Steam does not update Native: to update, replace the file with the new one and correct its name in the entry's **Properties**. Then check the compatibility tool again. If something fails, make a ZIP of the logs in the F1 menu, look at it before you share it, and [tell us](https://github.com/DKSus17/Suspect/issues/new?template=01-bug-report.yml) your card and the versions of Mesa and Proton.

For a setup problem, check [Troubleshooting](TROUBLESHOOTING.md#the-game-will-not-start-on-linux) first. If that does not help, [report your configuration](https://github.com/DKSus17/Suspect/issues/new?template=01-bug-report.yml) with the output of `suspect-launcher --doctor`, which has no folders or names, and the step that failed.

## Upgrade or switch engines

First make a copy in **Library → Saved games → Make a copy**.

**From 3.3.0.** Update the launcher first, then Suspect Native in **Library → Versions**, to 3.3.1. The order matters: launcher 3.3.0 does not keep the version you have, and without it there is no button to go back. Suspect Classic stays at 3.2.1. The window that prepares shaders shows once more, and only makes what is missing. It took 1 minute on our Ryzen 5 5600X; on an Intel Arc we expect 3 to 8, depending on the processor, not measured. If you do not want to wait, press **Play now**: the rest is made later, and the window may show again until it is done.

**From 3.2.1 or 3.2.2.** Update the launcher, then Suspect Native in **Library → Versions**, to 3.3.1. Suspect Classic stays at 3.2.1. Then press **Prepare shaders now** and let it finish: the game does not open. On Windows, an Intel card makes all of them again, and the first preparation is long. NVIDIA and Radeon cards make only a few again.

**From 3.1.0, 3.1.1 or 3.2.0.** Update the launcher, then your engines in **Library → Versions**: Suspect Native to 3.3.1, Suspect Classic to 3.2.1, or both. Classic's shaders do not change, so you do not wait for them again. The first start of Suspect Native can take longer, because it prepares all the shaders again; with an NVIDIA card that comes from 3.2.0, only a few. Leave it open, or do it before with **Prepare shaders now**.

**From v1.2.0 or newer.** Update the launcher first. After it restarts, open **Library → Versions**, install the Classic engine and check that **v3.2.1** says **In use**, or install Suspect Native, or both. Everything of Classic stays: its versions, settings, saved games, your own mods, caches and session history. The mods that the 2.x launcher put in, like the menu on Insert, [do not come with the 3.0.0 engine](#if-you-had-the-mods-of-the-2x-launcher).

**From an earlier version, or by hand.** Close the game and the launcher, replace `VIctory-Suspect-Launcher.exe` with the [file of that same name](https://github.com/DKSus17/Suspect/releases/download/v3.3.1/VIctory-Suspect-Launcher.exe) and install your engine in **Library → Versions**. Your shortcuts, your pins and your Steam entry go on working, because the file keeps its name. `Suspect-Launcher.exe` is the same program for new installations. If you put it beside an earlier `VIctory-Suspect-Launcher.exe`, the launcher says so and offers to replace that one with this version, because your shortcuts and Steam may still open the earlier one.

**Both with one button, in the next versions.** From launcher 3.3.1 on, when there is a new version of both, **Library → Versions** has **Launcher and SUSPECT NATIVE**. Press **Update and restart** there: it updates the launcher, which closes and opens again, and then Suspect Native. Launcher 3.3.0 does not have it, so to move to 3.3.1 you update each on its own.

- Keep your data folder. It has your saves, your settings and your shaders.
- If you come from 1.x, check your keys in F10. The launcher can [bring back the ones you had](FAQ.md#my-keys-changed-after-updating-from-1x-how-do-i-get-them-back).
- If you used the **High-End PC** preset, choose it again. Once is enough.

### New names in 3.0.0

Since 3.0.0 the project is called Suspect, and its folder and its programs have new names. The launcher deletes and copies nothing: it only changes the name. It has not been tried from a published 2.x launcher yet; back up your saved games first.

- **Data folder.** It is now `%LOCALAPPDATA%\Suspect`, unless you chose another one. The first time you open the launcher after updating, it renames `%LOCALAPPDATA%\VIctorySuspect` at once, without copying anything, with your saved games, settings, versions, caches and mods inside, and tells you so once. After a launcher has updated itself, that first session still uses `VIctorySuspect`: the folder changes its name the next time you open the launcher. If the folder cannot be renamed yet, the launcher goes on using it and tries again at the next start: see [Troubleshooting](TROUBLESHOOTING.md#the-data-folder-after-updating-to-300).
- **The game's files.** They are now `suspect-classic.exe` and `suspect-native.exe`. The engines of 2.x that you already have keep their own names.
- **NVIDIA driver profile.** With an NVIDIA card, accept **Set the profile** when the launcher asks, and Windows will ask for administrator permission, once. It is for Classic: without that profile the game may close by itself. In NVIDIA's panel it is called "Suspect (shader heap)", or "VIctory Suspect (shader heap)" if you already had that one.
- **What is yours to repeat once.** Antivirus exclusions, and what you have set by program or by folder in RTSS, Afterburner, ReShade, OBS or the per-program settings of NVIDIA and of Windows. [The whole list](v3.0.0/release/notes.md#new-names-what-changes-for-you).
- **The launcher's file.** A launcher that updates itself keeps its name, `VIctory-Suspect-Launcher.exe`. In **Settings → Folders** you can change it to `Suspect-Launcher.exe`. Then you have to make your Steam entry, your pins and your firewall rules again.
- **Data folder of your own.** `SUSPECT_HOME` names it. `VICTORY_SUSPECT_HOME` still works, and `SUSPECT_HOME` wins when both are set. A folder named this way is never renamed. Without a variable, the folder chosen on the first page of a new installation is used: see [Choose the data folder](#choose-the-data-folder).
- **Do not open a 2.x launcher afterwards.** It would see an empty folder. If you have one, update it from inside or replace `VIctory-Suspect-Launcher.exe` with the new file of that name.

**To go back to an earlier engine**, press **Use** beside the version you had, under **Installed engines**. Keep your earlier engine until you have tried the new one. On Windows, the launcher also keeps the Suspect Native from before the last update, that one alone, and only if launcher 3.3.1 or a later one made the update. Close the game and press **Go back to** in **Library → Versions**, on SUSPECT NATIVE: it asks first and downloads nothing. Your saved games and settings are not touched, and you can return to the newer one there. The next start can take longer. Make a copy of your saved games first: we have not tried whether one saved with the newer version opens in the earlier one.

**To go back to a 2.x launcher**, close the game and the 3.x launcher first: a 2.x launcher does not know when a 3.0 game is running. Then either rename `%LOCALAPPDATA%\Suspect` to `VIctorySuspect`, or set the environment variable `VICTORY_SUSPECT_HOME` to the full path of `%LOCALAPPDATA%\Suspect`. A 2.x launcher does not install 3.0 engines.

**To change engine**, choose the other one on the first page or in **Library → Versions**. Each engine keeps its own files, caches, settings and saved games. **Library → Saved games** takes them from either engine to the other: the ones replaced are copied first, and it warns you if they are the newer ones.

**To bring saved games from another launcher**, on Windows, close the game and open **Library → Saved games**. **Saved games of other launchers** shows those found on this PC. Press **Bring a copy**: the originals are only read, and you choose whether to use the copy. If one is missing, press **Import folder** and choose the folder of its data, the one that has `saves` inside. We have not loaded any of them in the game yet: keep the originals.

---

[← All guides](README.md) &nbsp; · &nbsp; [GPU compatibility →](COMPATIBILITY.md)
