<p align="center"><img src="docs/media/banner.png" width="100%" alt="Suspect"></p>

<p align="center"><strong>Suspect v3.3.1</strong><br>
Windows x64 &nbsp; · &nbsp; NVIDIA graphics &nbsp; · &nbsp; AMD and Intel: Suspect Native only</p>

<p align="center">
  <a href="https://github.com/DKSus17/Suspect/releases/latest"><img src="https://img.shields.io/github/v/release/DKSus17/Suspect?label=release&amp;labelColor=091727&amp;color=9AE2FF&amp;style=flat" alt="Latest release"></a>
  <a href="https://github.com/DKSus17/Suspect/releases"><img src="https://img.shields.io/github/downloads/DKSus17/Suspect/total?label=asset%20downloads&amp;labelColor=091727&amp;color=9AE2FF&amp;style=flat" alt="Total release asset downloads"></a>
  <a href="https://github.com/DKSus17/Suspect"><img src="https://img.shields.io/github/stars/DKSus17/Suspect?label=stars&amp;labelColor=091727&amp;color=9AE2FF&amp;style=flat" alt="GitHub stars"></a>
  <a href="https://github.com/DKSus17/Suspect/releases/latest"><img src="https://img.shields.io/github/release-date/DKSus17/Suspect?label=released&amp;labelColor=091727&amp;color=9AE2FF&amp;style=flat" alt="Latest release date"></a>
</p>

<p align="center"><a href="LEEME.md">Español</a> &nbsp; · &nbsp; <a href="https://suspect.es/?lang=en">Official website</a> &nbsp; · &nbsp; <a href="#get-started">Install</a> &nbsp; · &nbsp; <a href="#whats-new-in-331">What's new</a> &nbsp; · &nbsp; <a href="#import-a-vodka-save">Import VODKA saves</a> &nbsp; · &nbsp; <a href="docs/COMPATIBILITY.md">Compatibility</a> &nbsp; · &nbsp; <a href="docs/GALLERY.md">Gallery</a> &nbsp; · &nbsp; <a href="TEST_RESULTS.md">Test results</a> &nbsp; · &nbsp; <a href="docs/FAQ.md">FAQ</a></p>

<p align="center"><strong><a href="https://github.com/DKSus17/Suspect/releases/download/v3.3.1/Suspect-Launcher.exe">Windows launcher</a> &nbsp; · &nbsp; <a href="https://github.com/DKSus17/Suspect/releases/download/v3.3.1/Suspect-Classic-3.2.1.zip">Suspect Classic engine v3.2.1 (ZIP)</a></strong><br>
<a href="https://github.com/DKSus17/Suspect/releases/tag/v3.3.1">Release notes</a> &nbsp; · &nbsp; <a href="https://github.com/DKSus17/Suspect/releases/download/v3.3.1/Suspect-v3.3.1-source.zip">Source ZIP</a> &nbsp; · &nbsp; <a href="https://github.com/DKSus17/Suspect/releases/download/v3.3.1/SHA256SUMS.txt">SHA-256</a></p>

<p align="center">
  <a href="https://fluxer.gg/yH120KAu"><img src="docs/buttons/fluxer.svg" alt="Fluxer"></a>
  <a href="https://buymeacoffee.com/dksuspect"><img src="docs/buttons/coffee.svg" alt="Support Suspect on Buy Me a Coffee"></a><br>
  <a href="https://x.com/DKSuspect"><img src="docs/buttons/x.svg" alt="X · @DKSuspect"></a>
  <a href="https://www.tiktok.com/@dksuspect"><img src="docs/buttons/tiktok.svg" alt="TikTok · @dksuspect"></a>
</p>

Suspect is a launcher for Windows with two engines that run your own copy of the game. You choose the engine in the launcher, without installing anything again. It is free and open source. No game files are included. Up to version 2.4.0 the project was called VIctory Suspect.

- **SUSPECT CLASSIC** — The engine of the versions before 3.0.0. It runs on NVIDIA cards only, and it is always there as the safe option.
- **SUSPECT NATIVE** — A modified version of another free project (GPL-3.0-or-later), with Suspect's name, icon, look and texts. The [credits](#license-and-notices) name that project and its authors. It has code for NVIDIA, AMD and Intel cards.

Each engine keeps its own files, caches, settings and saved games.

| | Suspect Classic | Suspect Native |
| --- | --- | --- |
| **PC** | 64-bit Windows 10 or 11, and a CPU with AVX2 (x86-64-v3) | 64-bit Windows. We have tried it on Windows 11 only |
| **Graphics card** | NVIDIA GTX 16, RTX 20 or newer. On a GTX 16 the light indoors comes out wrong: use Native | NVIDIA GTX 16, RTX 20 or newer; AMD RX 6000 or newer; Intel Arc. These do not work: GTX 10 and older, RX 5000, RX 500 and older. What it asks of the card: Direct3D 12 feature level 12_0, Shader Model 6.6, resource binding tier 3, tiled resources tier 2, mesh shaders and enhanced barriers (a recent driver) |
| **Ray tracing** | Off, lite or full | Optional. It needs DXR 1.1 |
| **Game** | Your own copy. The launcher warns you if its version is not the supported one | The same |
| **Disk** | About 10 GB free for the cache. The engine's download is about 380 MB | Room for its own caches. It is one file, which the launcher downloads |

You do not have to look your card up: the launcher asks it, and says for each engine whether it can run and, if not, why. Native does not require Resizable BAR: without it you get a warning only.

## Get started

1. Download the [launcher](https://github.com/DKSus17/Suspect/releases/download/v3.3.1/Suspect-Launcher.exe) and open it. None of our programs is signed, so SmartScreen or your antivirus may warn about them. You can [check the file](docs/INSTALLATION.md#choose-your-download) first.
2. Choose **Settings → Game folder** and select the folder that has `game_scarlett_master.exe`.
3. Open **Library → Versions** and install your engine. For Suspect Native, press **Install** on SUSPECT NATIVE. For Suspect Classic, choose **Download engine** and check that 3.2.1 says **In use**. You can have both.
4. Choose **SUSPECT NATIVE** or **SUSPECT CLASSIC** on the first page. The launcher remembers the last one you used.
5. Press **Play**. With Classic, review your profile in **Graphics** first: its first launch prepares the shaders and can take **30 minutes or more**. With Native, the first launch makes the game's programs from your own game files. That preparation is long, and it may go on in the second start. In the only series we have measured (Ryzen 5 5600X, RTX 3070), the first start took about 12.5 minutes and the second about 13 more, after we had stopped the background compiling. With nothing left to do, the next ones took 7 to 9 seconds. Your PC may take more or less.

**Upgrading from v1.2.0 or newer?** Update the launcher first: it updates itself as before. After it restarts, open **Library → Versions**, install the Classic engine and check that **v3.2.1** says **In use**, or install Suspect Native, or both. Everything of Classic stays: its versions, settings, saved games, your own mods, caches and session history, and the earlier engine if you want to go back. The mods that the 2.x launcher put in, like the menu on Insert, [do not come with the 3.0.0 engine](docs/INSTALLATION.md#if-you-had-the-mods-of-the-2x-launcher).

**New names.** The data folder is now called `%LOCALAPPDATA%\Suspect`: the launcher renames `%LOCALAPPDATA%\VIctorySuspect` by itself, without copying anything. In a new installation you can [choose another folder](docs/INSTALLATION.md#choose-the-data-folder) on the first page. The game's files are now `suspect-classic.exe` and `suspect-native.exe`. With an NVIDIA card, accept **Set the profile** when the launcher asks: the driver's profile for Classic has to be set again once, and Windows asks for administrator permission. A launcher that updates itself keeps its file name, `VIctory-Suspect-Launcher.exe`. To update by hand, replace that file with the [file of that same name](https://github.com/DKSus17/Suspect/releases/download/v3.3.1/VIctory-Suspect-Launcher.exe): `Suspect-Launcher.exe` is for new installations. [Everything that changes for you](docs/v3.0.0/release/notes.md#new-names-what-changes-for-you)

**Installing Classic by hand?** Put the [engine ZIP](https://github.com/DKSus17/Suspect/releases/download/v3.3.1/Suspect-Classic-3.2.1.zip) next to the launcher without extracting it, and choose **Add local ZIP** in **Versions**.

**Linux with a Radeon?** The Linux launcher installs Suspect Native and starts it with Proton, on Radeon and Intel cards too. It is experimental, and we have not tried it on Linux ourselves. [Steps and known issues](docs/INSTALLATION.md#linux)

[Installation guide](docs/INSTALLATION.md) · [Troubleshooting](docs/TROUBLESHOOTING.md) · [Linux (experimental)](launcher/linux/README.md)

### Saved games

Each engine has its own saved games. **Library → Saved games** shows those of the engine in use. There you can bring those of the other engine, or take these to it, and it warns you if the ones that would be replaced are newer. The ones replaced are copied first, and the ones they are taken from are only read.

### DLSS, FSR and DLSS 5

**Suspect Native** — On NVIDIA RTX cards: DLSS Super Resolution, DLAA, Ray Reconstruction and Reflex, and DLSS frame generation on RTX 40 and 50. On any card: FSR upscaling, and frame generation with FSR (2x, experimental), Intel XeSS (2x, and up to 4x on Intel's) or MVFG, which is built in (2x to 6x, experimental). XeSS SR is optional with a separate `libxess.dll` on supported hardware. NVIDIA's, AMD's and Intel's files are not part of Native. On an NVIDIA card, once a version of Classic is installed, the launcher gives it that version's files: DLSS, Ray Reconstruction, frame generation, Streamline and, from Classic 3.0.0 on, the DLSS 5 file for your card. Native keeps them if you delete Classic. Without Classic, and for AMD's and Intel's files, the **Graphics** page has **DLSS and FSR files** while Native is in use: Native then fetches them from the GitHub of NVIDIA, AMD or Intel and checks them.

| Your card | Upscaling in Native | Frame generation in Native |
| --- | --- | --- |
| **RTX 50** | DLSS, FSR or XeSS SR* | DLSS, FSR, XeSS or MVFG |
| **RTX 40** | DLSS, FSR or XeSS SR* | DLSS, FSR, XeSS or MVFG. DLSS at 3x or more, with VSync off, uses the unlock built into Suspect Native, which comes from Darner and is not NVIDIA's official way |
| **RTX 20 and 30** | DLSS, FSR or XeSS SR* | FSR, XeSS or MVFG. DLSS only with your own MFG Unlocker, which Suspect neither includes nor downloads |
| **Other cards that can run Native** | FSR or XeSS SR* | FSR, XeSS or MVFG |

\* Requires device support and your own SR library. Stock releases from 3.2.0 through 3.3.1 include XeSS frame generation only.

We have only an RTX 3070: we have not tried the other rows ourselves, and [the results](TEST_RESULTS.md) say what was tried on ours.

**Suspect Classic** — DLSS, Ray Reconstruction, Frame Generation, Reflex and Streamline come with the engine, and so does NVIDIA's DLSS 5 model for RTX 50. There is nothing to download or import. They are 13 files from NVIDIA, counting its licences, unmodified and under NVIDIA's own licence.

| Your card, in Classic | Upscaling | Frame generation | DLSS 5 (experimental) |
| --- | --- | --- | --- |
| **RTX 50** | DLSS | NVIDIA | Included. We have no RTX 50, so we have not seen it run |
| **RTX 40** | DLSS | NVIDIA | With the openNR build, which the launcher prepares |
| **RTX 20 and 30** | DLSS | MVFG, built in | With the openNR build, which the launcher prepares |
| **GTX 16** | FSR | No documented mode | Not available |

In Suspect Classic, Ray Reconstruction is on from the start in a new installation with an RTX card. DLSS 5 stays off until you turn it on in **Graphics** in the launcher, or in **F10 → NVIDIA and upscaling**. The openNR build is NVIDIA's model changed with [openNR](https://github.com/clshortfuse/openNR) (MIT), which is not part of this project. The engine's package brings only what the build has different, and the launcher makes it on your PC. It needs the NVIDIA driver 610.88 or newer. We have not tried DLSS 5 in the game with it in this version. [More about each card](docs/COMPATIBILITY.md)

## What's new in 3.3.1

A small update for Suspect Native and the launcher.

- **Go back to the earlier version** — If an update of Suspect Native runs worse for you, close the game and press **Go back to** in **Library → Versions**. Nothing is downloaded. Only one version is kept, and only if you update Suspect Native from launcher 3.3.1: update the launcher first.
- **Why it closed** — If the last game with Suspect Native ended badly, the first page tells you the cause, if the log gives it, and what to do. If it is not known, it says so and lets you create the report.
- **More shaders before you play** — Suspect Native prepares more, 329 on our PC, with their variants, to avoid stops the first time some see-through objects show. If you have never played, they are prepared after your first game. On our PC they did not show in 14 runs, too few to be sure; other cards are still to be checked. It does not remove the other stutters.
- **Recommended for your PC** — A new button in Suspect Native's options. It suggests settings from your card, memory, processor and screen. You see each change before it is applied, and you can undo it. It is a starting point, not a test of your PC.
- **Saved games of other launchers** — **Library → Saved games** shows those it finds on your PC and lets you bring a copy. The originals are not touched.
- **Share these settings** — In **Graphics**, save your graphics options of Suspect Native to a file for another player, or open one of theirs. The file carries nothing of your PC.
- **Frame generation in F1** — If you ask for more than the chosen type makes, F1 tells you that MVFG is built in and makes up to 6x on any card. It is still experimental. F1 also tells you if more pictures are made than your screen can show.
- **The window that prepares shaders shows once more** — It only makes what is missing. It took 1 minute on our Ryzen 5 5600X; on an Intel Arc we expect 3 to 8, not measured. You can press **Play now**.

What is new in the launcher is for Windows. In the Linux launcher, only the version number changes.

This version does not fix the game closing as you enter its world on Radeon and Intel Arc cards. If it happens to you, send us the report: it now has more data to look for the cause.

Part of this [is not confirmed yet](docs/v3.3.1/release/notes.md#not-confirmed). Suspect Classic does not change: it stays at 3.2.1. [Everything that changes](docs/v3.3.1/release/notes.md)

## What's new in 3.3.0

A large update for Suspect Native and the launcher.

- **Prepare shaders now** — On Windows, with Suspect Native, this button of the launcher makes the shaders without opening the game. You can stop it without losing what is made, or have the PC turn off when it ends.
- **The keys, in the launcher** — On Windows, **Settings → Controls** has 69 actions of Suspect Native. Click one and press the new key.
- **Suspect Native in the Linux launcher** — It installs it and opens it with Proton, on Radeon and Intel cards too. We have not tried it on Linux.
- **Crashes** — If the driver closes the game while it makes a shader, the next start tries that one alone, to leave out only the one that fails. If three frames in a row took long, the game could close on purpose: Suspect Native now steps over that stop.
- **PCs with 16 GB of RAM** — Suspect Native keeps more shaders while there is free memory. Before, it threw away some it was about to need, and made them again.
- **Radeon** — On Windows, changes against the coloured squares on the ground on RX 7000, and against the game closing or freezing. On Linux, a tester's fix for the 5 FPS turns itself on with our launcher. Nobody has confirmed them in this version.
- **Intel** — The graphics of the Core Ultra 300 get the same change against the game closing as Arc cards of the B series. Somebody has yet to confirm it.
- **RTX 40** — DLSS in Quality and Balanced uses model K, which is lighter than M. We have not tried it on an RTX 40. In motion, the picture may be a little softer. **DLSS model > M** in F1 brings the earlier one back.
- **Picture** — Power lines are thin again: since 3.2.0 they looked too thick. We have also changed the light on water at night, reflections without Ray Reconstruction and black squares behind blinds, but we have yet to see that in the game.
- **VSync with NVIDIA's frame generation** — F1, F2 and the launcher tell you how many real frames your screen leaves, and what to change.
- **The first preparation is long on some cards** — On Windows, Intel cards make all their shaders again. NVIDIA and Radeon cards that come from 3.2.1 or 3.2.2, only a few.

Part of this [is not confirmed yet](docs/v3.3.0/release/notes.md#not-confirmed). Suspect Classic does not change: it stays at 3.2.1. [Everything that changes](docs/v3.3.0/release/notes.md)

## What's new in 3.2.2
One fix, for Suspect Native.

- **Radeon, on Windows** — Suspect Native 3.2.1 could close as it started, with AMD's driver timeout warning. The change that we think causes it is undone on Radeon cards. We have no Radeon here, so we have not tried it on one.

Suspect Classic does not change: it stays at 3.2.1. If you come from 3.2.1, the shaders are not made again. [Everything that changes](docs/v3.2.2/release/notes.md)

## What's new in 3.2.1

A version of fixes, for both engines and for the launcher.

- **Intel Arc, on Windows** — In Suspect Native, lamps light the whole screen and not only its left part. A tester with an Arc B580 confirmed it. That tester also gets into the game and plays now: there are several fixes for the B series, where the game closed when the world loaded. On the A series nobody has tried them.
- **Radeon, on Windows** — In Suspect Native, the game could freeze after a few minutes on RX 7000, car lights had flashes, and on RX 6000 the rain had coloured stripes. There are fixes for all three, but nobody has confirmed them yet.
- **Radeon, on Linux** — In Suspect Native, panes of glass and signs should no longer flicker in green and red on RX 7000 and newer. The fix comes from a tester.
- **MVFG, in both engines** — With the camera looking back while you drive, a light strip of asphalt flickered under your car. Fixed. Our tests get it right; we have not driven looking back in the game to see it.
- **A warning in F1** — Suspect Native tells you when frames are generated from fewer than 20 real ones per second, which is when they come out broken.
- **Finer hair with DLSS** — A new switch in **F1 → Picture**. Turn it off and hair looks as it did before 3.2.0.
- **Mirrors with Ray Reconstruction** — In Suspect Native, with a mirror in view, the card's memory kept filling up. Fixed, but no tester has tried it.
- **Starting with mods** — A mod that changes the game's controller code no longer keeps Suspect Native from starting.
- **Saved games, in both directions** — **Library → Saved games** takes them from either engine to the other, and warns you if the ones that would be replaced are newer.
- **PortWatch in Benchmarks** — VIrage goes to 1.0.1, with PortWatch's profiles for Series X and Series S. If you already had VIrage, it is downloaded again.
- **The first start** — Suspect Native prepares all its shaders again on Intel cards, and on Linux with an RX 7000 or 9000. On other Radeon cards, part of them. It takes long: leave it open.

Some fixes [are not confirmed yet](docs/v3.2.1/release/notes.md#not-confirmed). Suspect Classic goes to 3.2.1 with the MVFG fix only: its shaders do not change, so if you come from 3.1.0 you do not wait for them again. [Everything that changes](docs/v3.2.1/release/notes.md)

## What's new in 3.2.0

- **More frame generation in Suspect Native** — MVFG, which is built in, makes 2x to 6x on any card with no extra files. It is experimental: edges and thin things can blur or flicker. Intel XeSS makes 2x on any card, and up to 4x on Intel's, where we have not tried it. If DLSS frame generation is chosen on a card that does not have it, FSR makes the frames.
- **If you had MVFG chosen** — Until now Suspect Native paid no attention to that choice. Now it uses it. To go back, choose DLSS or FSR in **F1 → Picture → Frame gen type**.
- **Blue dots on Radeon RX 9000** — The dots in fog, mostly on distant trees and houses, are gone on a tester's RX 9070 XT.
- **Breaking glass on RTX 50** — It could stop the card and close the game. Suspect Native now leaves out the effect that does it.
- **New options in F1** — Mute in the background, aiming with the gyro, gradual gas on the keyboard, a field of view for each camera and the phone's photos as JPG, among others.
- **The trunk is on U** — With keyboard and mouse in Suspect Native, the menu of a car's trunk opens with U and no longer with R.
- **Texture cache in the PC's memory** — On by default in Suspect Native, with up to a quarter of your memory. You can turn it off in **F1 → Memory**.
- **Mods page** — Drop several at once, as ZIP, 7z or rar. You can leave Suspect Native's keys to your mods, and it says why one did not load.
- **Shaders before the game opens** — If you start Suspect Native from Steam or from a shortcut and there are shaders to make, the launcher opens and shows the progress.
- **Smaller text in the launcher** — Text and buttons were too big. They are smaller now, and a larger window shows more settings instead of enlarging everything.
- **The first start takes longer** — After updating, Suspect Native prepares again what changed. Leave it open.

Some corrections of the picture have [not been seen in the game yet](docs/v3.2.0/release/notes.md#not-confirmed). Suspect Classic does not change: it stays at 3.1.0. [Everything that changes](docs/v3.2.0/release/notes.md)

## What's new in 3.1.1

- **Sun shadows in Suspect Native** — With **Ray-traced sun shadows** above low, rows of squares without sunlight no longer show on the ground, walls and trees.
- **Ultrawide screens in Suspect Native** — The HUD, the menus, the map and the marks in the world use the whole width of the picture on 21:9 and 32:9, and take its shape on 16:10 and 4:3 too. F1 lets you turn it off and change the size of the interface. We have only tried it here on a 16:9 screen.
- **New resolutions** — 3840x1200 and 3840x1080 in F1 and in the launcher, and 5120x2160 in the launcher. If you have chosen none and your screen is 21:9, 32:9 or 16:10, the picture takes that shape by itself, except with Series S settings. If you already played an earlier version, choose your resolution once in **F1 → Picture**.
- **Blue dots on Radeon RX 9000** — The grid is hidden by itself on those cards. We have not been able to check it on one.
- **Launcher** — It no longer offers a version of Suspect Native earlier than the one you have, and the ZIP of **Diagnostics** has Native's log and settings too.

Suspect Classic does not change: it stays at 3.1.0. [Everything that changes](docs/v3.1.1/release/notes.md)

## What's new in 3.1.0

- **VIrage in Benchmarks** — An open benchmark made by [another project](https://github.com/VIrage-bench/VIrage) (GPL-3.0-or-later), the same for both engines: a quick test of about 1 min 30 s and the reference one, of seven passes, each after a warm-up flight, about 24 min. It is downloaded when you ask for it; it is not in the launcher.
- **The first test is long** — Above all if you have not played with that engine before.
- **Series X is validated only on a 4K screen.**
- **Results are not uploaded by themselves** — You decide whether to send them to PortWatch.
- **Suspect Classic 3.1.0 and Suspect Native 3.1.0** — VIrage needs the engine at 3.1.0.
- **Corrections in Suspect Native** — From the project it comes from: frame pacing on auto gets to your PC's rate within seconds, with DLSS or FSR textures are read at the detail the game asks for, and a crash shortly after a teleport is fixed.
- **Fewer pauses on the way back** — Fewer pauses in Suspect Native when you go back to places you have already been. New places may still have them.
- **Two new options in Suspect Native** — Fog and smoke filter and Water reflections filter: two new options of Suspect Native, in the F1 menu, off by default.

Not tried on Linux. [Everything that changes](docs/v3.1.0/release/notes.md)

## What's new in 3.0.1

- **Your add-ons in Suspect Native** — Both engines now recognize your installed add-ons. In 3.0.0, only Suspect Classic recognized them.
- **A switch for each add-on with Native** — In **Settings → Additional content**. Turn one on only if you own it.
- **Your saved games, in either engine** — **Library → Saved games** brings them from Classic to Native and from Native to Classic. The ones it replaces are copied first.
- **Copies of Native's saved games** — The launcher makes one each time you finish playing, as it already did with Classic.
- **Xbox controllers in Suspect Native** — In a car, the engine no longer keeps the controller shaking at full strength.
- **Discord shows Suspect Native** — As with Classic, and without PowerShell. **Settings → Show on Discord** turns it off.

Suspect Classic did not change in 3.0.1. [Everything that changes](docs/v3.0.1/release/notes.md)

## What's new in 3.0.0

- **Two engines in one launcher** — The first page has **SUSPECT NATIVE** and **SUSPECT CLASSIC**. You change engine without installing anything again, and each one keeps its own files, caches, settings and saved games.
- **Suspect Native** — Its version is 3.0.0. It is a modified version of another free project ([credits](#license-and-notices)), with Suspect's identity. It has code for NVIDIA, AMD and Intel cards. The launcher downloads it and installs it by itself, and updates it apart from the launcher and from Classic.
- **Suspect Classic** — Our engine, as it was, for NVIDIA cards. It is always there as the safe option.
- **A new name** — The project is now called Suspect. "VIctory Suspect" and "NVIDIA Edition" are gone, and the programs and the data folder have new names. [What changes for you](docs/v3.0.0/release/notes.md#new-names-what-changes-for-you).
- **The launcher looks at your card** — It shows for each engine only the features the card reports, and offers **Switch to SUSPECT CLASSIC** when Native cannot start.
- **The whole session** — With Native, the launcher follows the game's own process until you close it: **Play** is not offered while the game is open, each session has its real length and result, and **Cancel** ends the preparation only, never the game.
- **Saved games** — Classic's are never touched. You can copy them to Native while Native has none.
- **Your own mods, in one folder** — Drop a ZIP, a folder, an `.asi` or a `.dll` on the launcher. Both engines read the same folder, and updates do not touch it. [How to add mods](docs/INSTALLATION.md#mods).
- **No mods in the launcher** — The menu on Insert, Spotify Radio, VI Emotes and Kerosene are gone from it, because they gave trouble with antivirus programs. [What to do if you used them](docs/INSTALLATION.md#if-you-had-the-mods-of-the-2x-launcher).
- **Two memory fixes in Classic** — A streamed texture whose growth was refused asks again for all its levels, and cards with a memory budget under 10 GB give back their last empty spare heap of buffers. Nothing was measured with them.

Suspect Classic 3.0.0 is the engine of [2.4.0](https://github.com/DKSus17/Suspect/releases/tag/v2.4.0) with those two fixes and the name Classic. If you come from 2.3.0, you also get what was new in 2.4.0:

- **Beer RR on 8 and 10 GB cards** — It stayed off there. It now runs, with up to 384 MB for the textures it needs.
- **Beer RR on 12 and 16 GB cards** — It no longer stops when memory runs short.
- **Presets** — PS5 Pro and High-End PC have Beer RR on, so you may see it without having turned it on. You can turn it off in **F10 → NVIDIA and upscaling**.
- **Frame generation on Auto** — Where NVIDIA's cannot run (RTX 20 and 30, or GPU scheduling off), MVFG, which is built into the engine, now makes the frames instead of AMD FSR, with 2x to 6x. If you had 3x or more saved, it now takes effect, except with VSync at 60 Hz or below. With MVFG, the generated pictures still trail beside the car when you drive fast. To go back, choose AMD FSR as the frame generator (`SUSPECT_FRAME_GENERATOR=fsr`).
- **Processors with 6 cores and 12 threads** — The picture is now recorded with six threads, not five. On a Ryzen 5 5600X with an RTX 3070 with 8 GB, our test route gave 27.5 FPS with the 2.4.0 engine and 25.5 with that of 2.3.0, one run of each, with Beer RR running in 2.4.0. It was not measured again with 3.0.0. Processors with fewer than 12 threads and those with P and E cores stay as they were. `SUSPECT_SUBRENDER_WORKERS=5` goes back.
- **Crashes, picture and controls** — Fixes for the start that ended at "Game Init", very full scenes, long pauses and missions, for glass under water and dark squares in sunlight, and for PlayStation rumble and worn sticks. [All of them, and what is not confirmed](docs/v2.4.0/release/notes.md).

Classic also has everything of [2.3.0](https://github.com/DKSus17/Suspect/releases/tag/v2.3.0):

- **Broken lighting on processors with 8 cores or more** — The engine records the lighting in several parts at the same time, and they could write over each other's data. Each one now has its own.
- **Frame generation on RTX 40 and 50** — NVIDIA's frame generation got the motion in the wrong unit, and what moves fast left a trail. We have no RTX 40 or 50: tell us how it looks.
- **3x and 4x with NVIDIA's generation on RTX 20 and 30** — They still need an external MFG Unlocker. The engine now keeps the multiplier you ask for when it can, and goes down one step at a time when it cannot.
- **Import from another launcher** — In **Settings**, bring your options and keys from VODKA, Tequila, larp-more-better, VIctory Bogdy, Coroq or Kelvaroq. You see every change first and you can undo it.
- **Borderless on ultrawide screens** — A 16:9 picture on a 21:9 or 32:9 screen is no longer blurry.
- **Crashes** — Fixes for the title screen and for the parachute part of a mission.
- **Shaders** — The progress bar and the time left go by the work that is left. A start that stands still for 240 seconds goes on.
- **DLSS 5** — Lamps and signs keep their brightness at night.
- **Shift five times** — Windows no longer opens its Sticky Keys question over the game.
- **Intel 13th and 14th generation** — The launcher warns you if your processor does not have the microcode that corrects its instability.

You keep your saved games, your settings and your caches. [Everything that is new](docs/v3.0.0/release/notes.md)

### Tested

We have one PC: Windows 11, a Ryzen 5 5600X and an RTX 3070 with 8 GB. What was tried: [in 3.3.1](docs/v3.3.1/release/notes.md#tested), [in 3.3.0](docs/v3.3.0/release/notes.md#tested) and [in 3.2.1](docs/v3.2.1/release/notes.md#tested)

### Known issues

- We have no RTX 40 or 50, so we have not seen DLSS frame generation in Suspect Native there.
- The first session of Suspect Native may stutter, because part of its work is done while you play.
- In builds with XeSS SR, put Intel's `libxess.dll` beside the inner `native/suspect-native.exe` and select **XeSS** in F1 or set `upscaler = xess`. This is separate from Intel's frame generator and its download. Auto still tries DLSS then FSR. If the library is missing, F1 keeps your choice and shows the game's own scaler under **This run**.
- With MVFG in Suspect Native, edges and thin things can blur or flicker.
- With MVFG, a light strip can still show under other cars while they move, and signs very close to you come out broken.
- On Intel Arc cards, Suspect Native is slow: an Arc B580 stays at about 25 FPS at 1080p, in our only measurement. With ray tracing on, the light is wrong. At sunset, some places are too bright.
- On Intel Arc cards with ray tracing off, reflections on water came out in blocks. 3.2.1 has a fix that nobody has seen on an Arc yet.
- On Radeon and Intel Arc cards, Suspect Native can close as you enter the game's world. If it happens to you, send us the report.
- Odd dots or patches can show in the reflections on water. In Suspect Native, cars can leave a trail or show double with FSR.
- The game can stay on a black screen when it is opened from Steam. In Suspect Native, some textures can take long to arrive.
- With DLSS or FSR, power lines far away can look frayed or have gaps in Suspect Native.
- In Suspect Native, with ray-traced shadows of lamps at Ultra, a lit wall can show white and black dots, and the edge of the shadow in steps. 3.2.2 does the same.
- On an RTX 50, a car's windshield may look odd in Suspect Native.
- In Suspect Native at 3840x2160, the HUD can flicker or show double if you turn frame generation on while playing. Restart the game once.
- In Suspect Native, FSR frame generation at 4K on a card with 8 GB lowers the frame rate a lot. At 1080p it works well.
- Series X takes a lot of memory. On our PC with 16 GB, the seven-pass test with Classic left Windows with almost no free memory: close other programs.
- Series X is not validated without a 4K screen.
- In Suspect Classic, driving very fast stutters. 3.0.0 does the same.
- VIrage with Suspect Classic does not start if Suspect's data folder is inside a folder named mods, plugins or mfg.
- In Suspect Native, VIrage with its own settings can give figures well below what you see while playing. It comes from how the benchmark measures; it does not happen while playing. We have not seen it in Classic.

In Suspect Classic:

- Pink squares and flicker at night may still be there.
- With frame generation, shadows can come out double and icons can jump. If it bothers you, turn it off in F10.
- We can only try Best picture with 8 GB. If your card has more, tell us how it runs.
- We do not know if every minigame can be finished with keyboard and mouse.
- Beer RR can now run on 8 and 10 GB cards. If the reflections look wrong or the game stutters, turn it off in F10.

On Linux, which is still experimental, testers have tried Suspect Native with a Radeon and with an NVIDIA card:

- With a Radeon it ran at about 5 FPS. In 3.3.0 a tester's fix for that turns itself on when our launcher starts it. We have not confirmed it.
- With an NVIDIA card it can stop the graphics card, and it stutters. There is no fix for it.

[Everything that is not confirmed](docs/v3.3.1/release/notes.md#not-confirmed) · [Tell us what you see](https://github.com/DKSus17/Suspect/issues/new?template=01-bug-report.yml)

## Features

These are the features of Suspect Classic and of the launcher. Suspect Native has its own menu inside the game, on **F1**, and while it is in use the launcher's Graphics, Display, NVIDIA, Performance and Controls pages have its own options and keys. **Benchmarks** and **Mods** are for both.

| [![First page of the 3.2.0 launcher: the engine, Native or Classic, the graphics card and the Play button](docs/media/v3.0.0/play.webp)](docs/media/v3.0.0/play.webp) | [![Graphics page of the 3.0.0 launcher: picture mode, textures, ray tracing and view distance](docs/media/v3.0.0/graphics.webp)](docs/media/v3.0.0/graphics.webp) |
| :---: | :---: |
| **Play** | **Graphics → Quality** |
| [![Advanced tab of Graphics in the 3.0.0 launcher: upscaler, Ray Reconstruction, DLSS 5 and latency mode](docs/media/v3.0.0/nvidia.webp)](docs/media/v3.0.0/nvidia.webp) | [![Mods page of the 3.0.0 launcher: drop a ZIP, a folder or .asi and .dll files](docs/media/v3.0.0/mods.webp)](docs/media/v3.0.0/mods.webp) |
| **Graphics → Advanced** | **Mods** |

The pictures have sample data. [All the pages of the launcher](docs/GALLERY.md)

*Launcher 2.2.1 with sample data. [See the gallery](docs/GALLERY.md).*

**Picture**

- DLSS, Ray Reconstruction, Reflex and frame generation. **Beer RR (Raw Reflections)** is available on RTX cards.
- Ray tracing off, lite or full. HDR with adjustable peak brightness, paper white and tone mapping.
- Picture modes: Series S, Series X, PS5 Pro, 1080p and 1440p. Presets for consoles, 8 GB cards and high-end PCs.
- Separate options for shadows, reflections, water, textures, draw distance, traffic, pedestrians and ultrawide.

**Find your settings**

- **Automatic adjustment** — In F10 → **Optimize for my PC**, choose the FPS you want and stand still. The game measures your PC and proposes settings. Nothing is saved until you press **Apply**.
- **Settings as a short code** — Copy yours, or use another player's, in F10 → **Display** or in the launcher under **Settings → Presets & copies**.
- **Before and after in one picture** — Prepare a change in F10 and press **Compare** in **Benchmark**. Press **F3** to switch between the two while playing.
- **Find which option spoils the picture** — In F10 → **Image**, the game changes a few options at a time and asks if it looks better.

**Play**

- DualSense support includes haptics, adaptive triggers, the speaker and the light bar.
- PC keys in new installations of Classic (Space jumps, Shift runs, Ctrl crouches, R reloads), your own keys, driving with the keyboard, and a controller and keyboard together. Choose **Keyboard and mouse** or **Controller** on the first page.
- **Your own mods** — One folder for both engines, a switch for each mod, and a start without mods to find out which one causes a problem. Suspect comes with none. For story mode, and with a copy of your saves first.
- **5.1 and 7.1 sound** — It is off until you choose **Sound output → Surround (5.1 / 7.1)**. A player told us that 5.1 works.

**Launcher**

- An engine selector on the first page: **SUSPECT NATIVE** and **SUSPECT CLASSIC**. For each one the launcher shows only the features your card reports.
- 13 languages. Engine option names are available in English and Spanish.
- The launcher backs up new or changed saves after each session. Restore an earlier copy in **Library → Saved games**, or, on Windows, bring one of the **Saved games of other launchers** found on your PC.
- On Windows, with Suspect Native in use: **Recommended for your PC**, a starting point you see before it is applied, and **Share these settings**, a file with your graphics options for another player.
- Launcher and engine updates from GitHub Releases. Suspect Native has updates of its own. You can keep several Classic engines and switch between them, and, on Windows, go back to the Suspect Native from before the last update, if launcher 3.3.1 or a later one made it.
- Disk space, session reports, benchmarks and your own music.

## While playing

These are the keys of Suspect Classic. Suspect Native has its own menu, on <kbd>F1</kbd>.

| Key | What it does |
| :---: | --- |
| <kbd>F9</kbd> | Cycles through Compact, Advanced, Developer and hidden views. |
| <kbd>F10</kbd> | Opens settings and **Optimize for my PC**. Check any custom keybinds here. |
| <kbd>End</kbd> | Turns keyboard and mouse gameplay input off, to play with a controller. Press it again to restore them. |

## Import a VODKA save

The short way on Windows, since 3.3.1: close the game and open **Library → Saved games**. If **Saved games of other launchers** shows VODKA, press **Bring a copy**. VODKA's own saves are only read. The launcher then asks whether to use the copy: choose **Cancel** to look at it first. We have not loaded any saved game of another launcher yet: keep VODKA's.

If it is not on that list:

1. Close the game. In VODKA, check **Settings → Launcher → Folders** for the active save location. On Windows, try pasting `%APPDATA%\app.skuza.vodka\data\7952987A\saves` into File Explorer. If you use a custom or portable data folder, look for `7952987A\saves` inside it. Older installations may use `%LOCALAPPDATA%\larp\data\7952987A\saves`.
2. Copy the entire `saves` folder somewhere safe. In Suspect, open **Library → Saved games**. If you already have progress here, choose **Make a copy** and name it `Before VODKA`.
3. Choose **Import folder** and select the copied `saves` folder. If you backed it up as a ZIP, choose **Import ZIP** instead. This adds a copy to the library without changing your active saves. The launcher then asks whether to use it: choose **Cancel** to look at it first.
4. Under **Copies**, check the slot count on the new `Imported: …` entry. Choose **Use** and confirm. **This replaces your active saves instead of merging slots.** Launch the game and check your progress in the load menu.

**No saves found?** Look inside the backup for folders named like `SARC0001~abcdef`. Select the parent folder containing the slots, or the whole `saves` folder. Keep the folder names intact. If you have several profiles, select the parent for just the one you want.

**To switch back**, close the game and choose **Use** next to `Before VODKA` under **Copies**.

## Performance

These are earlier measurements of our own engine, which is now Suspect Classic. We have not repeated them with 3.0.0 or later, and results vary from one PC to another. What we have measured with Suspect Native is in [the results](TEST_RESULTS.md).

In v1.2.0, **SUSPECT recorded the highest real frame rate**, 2.43% ahead of VODKA and 15.49% ahead of LMB. LMB had the smallest swings in frame time.

| Engine | Real FPS ↑ | Large frame time swings ↓ | Frames over 65 ms ↓ |
| --- | ---: | ---: | ---: |
| **SUSPECT v1.2.0** | **25.98** | 24.70 ms | **4** |
| VODKA 0.8.1 | 25.36 | 32.60 ms | 12 |
| LMB 0.7.0 Experimental | 22.49 | **8.30 ms** | Unavailable |

*One run per engine across nine common intervals at 1920 × 1080 with frame generation off, on a Ryzen 5 5600X, an RTX 3070 with 8 GB and 16 GB of DDR4-3200 RAM.* [Method and limitations](TEST_RESULTS.md#nine-interval-comparison) · [Test with and without PGO](TEST_RESULTS.md#v200-pgo-comparison)

## Releases

| Version | Release notes and downloads | Source |
| --- | --- | --- |
| **v3.3.1** | [Go back to the earlier Suspect Native, know why it closed, and prepare more shaders before you play](https://github.com/DKSus17/Suspect/releases/tag/v3.3.1) | [Browse v3.3.1](https://github.com/DKSus17/Suspect/tree/v3.3.1) |
| **v3.3.0** | [Prepare the shaders without opening the game, change the keys from the launcher, and many changes for Radeon and Intel](https://github.com/DKSus17/Suspect/releases/tag/v3.3.0) | [Browse v3.3.0](https://github.com/DKSus17/Suspect/tree/v3.3.0) |
| **v3.2.2** | [A fix for Suspect Native closing at the start on Radeon](https://github.com/DKSus17/Suspect/releases/tag/v3.2.2) | [Browse v3.2.2](https://github.com/DKSus17/Suspect/tree/v3.2.2) |
| **v3.2.1** | [The whole screen lit on Intel Arc, and fixes for Radeon and frame generation](https://github.com/DKSus17/Suspect/releases/tag/v3.2.1) | [Browse v3.2.1](https://github.com/DKSus17/Suspect/tree/v3.2.1) |
| **v3.2.0** | [More ways to generate frames in Suspect Native, and an easier Mods page](https://github.com/DKSus17/Suspect/releases/tag/v3.2.0) | [Browse v3.2.0](https://github.com/DKSus17/Suspect/tree/v3.2.0) |
| **v3.1.1** | [No more striped shadows, and ultrawide screens in Suspect Native](https://github.com/DKSus17/Suspect/releases/tag/v3.1.1) | [Browse v3.1.1](https://github.com/DKSus17/Suspect/tree/v3.1.1) |
| **v3.1.0** | [VIrage in Benchmarks, and both engines brought up to date](https://github.com/DKSus17/Suspect/releases/tag/v3.1.0) | [Browse v3.1.0](https://github.com/DKSus17/Suspect/tree/v3.1.0) |
| **v3.0.1** | [Your add-ons in Suspect Native](https://github.com/DKSus17/Suspect/releases/tag/v3.0.1) | [Browse v3.0.1](https://github.com/DKSus17/Suspect/tree/v3.0.1) |
| **v3.0.0** | [Two engines: Suspect Native and Suspect Classic](https://github.com/DKSus17/Suspect/releases/tag/v3.0.0) | [Browse v3.0.0](https://github.com/DKSus17/Suspect/tree/v3.0.0) |
| **v2.4.0** | [Beer RR on cards with less memory](https://github.com/DKSus17/Suspect/releases/tag/v2.4.0) | [Browse v2.4.0](https://github.com/DKSus17/Suspect/tree/v2.4.0) |
| **v2.3.0** | [Frame generation, broken lighting and settings from other launchers](https://github.com/DKSus17/Suspect/releases/tag/v2.3.0) | [Browse v2.3.0](https://github.com/DKSus17/Suspect/tree/v2.3.0) |
| **v2.2.1** | [Best picture, reflections and fixes for saving](https://github.com/DKSus17/Suspect/releases/tag/v2.2.1) | [Browse v2.2.1](https://github.com/DKSus17/Suspect/tree/v2.2.1) |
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
| Get help with setup | [Troubleshooting](docs/TROUBLESHOOTING.md) · [Fluxer](https://fluxer.gg/yH120KAu) |
| Report a problem | [Crash or bug](https://github.com/DKSus17/Suspect/issues/new?template=01-bug-report.yml) · [Performance issue](https://github.com/DKSus17/Suspect/issues/new?template=03-performance.yml) |
| Share your results | [Submit a benchmark](https://github.com/DKSus17/Suspect/issues/new?template=04-benchmark.yml) · [Compare test sessions](TEST_RESULTS.md) |
| Improve the project | [Suggest a feature](https://github.com/DKSus17/Suspect/issues/new?template=02-feature-request.yml) · [Contribution guide](CONTRIBUTING.md) |
| Support development | [Leave a tip on Buy Me a Coffee](https://buymeacoffee.com/dksuspect) |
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

This version has work and ideas of other free projects. Thank you to everybody in them.

**Suspect Native** is a modified version of Darner, with our name, icon, look and texts. Everything else in it is theirs, but for what is named under New in 3.3.0, New in 3.2.1 and New in 3.2.0:

- **[Darner](https://git.gtahub.st/TrustNo1/Darner)**, by TrustNo1 and its contributors (GPL-3.0-or-later) — Suspect Native 3.3.1 is a modified version of Darner Native v2026.12.28.01, built by us from its source at that tag (commit `738fa445bb6b646a024bc0aa9401339d7f14f081`). We changed the names and texts that it shows, the look of its windows and menus, its icon, and how it starts from our launcher. We also added MVFG, the motion of moving shadows with FSR, corrections of the picture from other ports, and a few settings and messages. The ultrawide interface, by LooN, and the map's cursor, by LazyRedCat, come from Darner. The wide interface and the map follow VI-Ultrawide, by outcome (MIT). [The launcher's NOTICE.md](launcher/NOTICE.md) lists each change. It is not a release of Darner's: its authors did not make it and do not answer for it. The source with those changes is a file of its own in the release, `Suspect-Native-3.3.1-source.zip`, beside `Suspect-Native-3.3.1.exe`. Its `CREDITS.md` names everybody who wrote it, and credits the fps increase of its native version to mitto#8477.
- **New in 3.3.0** (GPL-3.0) — The fix for the frame rate of Radeon cards on Linux, by one of Suspect's testers.
- **New in 3.2.1** (GPL-3.0) — Intel cards, from Mandy (OreoFR and underlight3d), with work of MaxiMaster3557 (cnf-larp-arc-b580) and Zum0DePapaya, and ideas of the Coroq contributors. Radeon cards on Windows, from Xiaohu Launcher by larpxiaohu. Radeon cards on Linux, by one of Suspect's testers. Mirrors with Ray Reconstruction, by Zenka for Darner. The texture cache, the light with ray tracing off and the start with mods that change the controller code, from later versions of Darner.
- **New in 3.2.0** (GPL-3.0) — MVFG, from [ps5-mvfg](https://github.com/Swordpdf/ps5-fgng) by Swordpdf. XeSS frame generation, from Vodka and MrEikka's jaxe. The motion of moving shadows with FSR, from LarpCity and Amelo32's larp. The HUD at 4K, after lixonik's work for Vodka. Hair, from LarpSandwich Native by MochaMishu. The steady indirect light, by Beer. Fast Simulation and the water, by the PengVIn contributors. Narrow glass, by YourDevil54 and ClemEsBot1. The Steam Controller, by SMT. The speed limiter, by StuartVoid and Chris346logo. Gunfire in the triggers, by gravel-owl and SkullboyNL. The phone's photos, after the Coroq contributors. Corrections of the picture, from WingVIn, Mandy (OreoFR and underlight3d), clancy-larp (ka1qux), Tequila (recompdev) and yotikz (Kosko4578).
- **Hustler**, by CoinTosser (GPL-3.0-or-later) — The game as a Windows program of its own, which Darner's native version is built on. Below it, **larp** by CNF and **LarpCity** (GPL-3.0-or-later).
- **VIctory**, by Marvisak and contributors, and its forks (GPL-3.0-or-later), and **VI-Patch**, by ZiZc3.
- **TrueKeys**, by FiveNine (GPL-3.0-only) — Keyboard and mouse controls. With it, Kenney's Input Prompts (CC0), ClearW0lf's bindings editor (GPL-3.0-or-later) and letters after DejaVu Sans Bold (Bitstream Vera licence).
- **Vodka**, by skuza (GPL-3.0-or-later) — Many parts, among them Frame Warp, adapted there from **tomk134's vodka-fw** (GPL-3.0-or-later), with what **chasmlol**'s reflex2-framewarp-reshade (MIT) showed.
- **The rain fix of Enlil** (GPL-3.0-or-later), based on **KetcappDev's Universal Rain Fix** (MIT), also in Suspect Classic.
- **DropItLikeItsHot**, by ParkerMcI (RicerBoy/DropItLikeItsHot, GPL-3.0-or-later) — Shader translator speedups.
- **SAS CNF LARP LAUNCHER**, by SASKOMANDO (GPL-3.0) — The camera's turn limit.
- **ImpulseTriggersVI**, by okone1995 (GPL-3.0) — Xbox impulse triggers.
- **worldsmith by worldsmithh** and the worldsmith contributors (WorldSmithTrainerVI, GPL-3.0-or-later) — The trainer.
- **Menyoo DX12**, by joeplenty (MIT) — Online, and the trainer's weapon list.
- **Meritline**, by SumoNoir (MIT) — Achievements.
- BCPack BC2 constants by the Xbox2Windows contributors (MIT), NVIDIA Image Scaling SDK (MIT), AMD D3D12 Memory Allocator (MIT), libdeflate by Eric Biggers (MIT) and Opus by Xiph.Org and others (BSD).

Darner's own `NOTICE.md` has many more names. It is the complete list, and it comes with Suspect Native. NVIDIA's DLSS and Streamline files, AMD's FidelityFX files, Intel's XeSS files and SDL3 are not in Suspect Native. Microsoft's Direct3D 12 runtime (Agility SDK) is inside its file, under Microsoft's licence.

**The launcher**, new in 3.0.0:

- **[Polka](https://github.com/polka-port/polka)**, by tomk134 and GASBOGAMES (GPL-3.0-or-later) — How a launcher hands a start to this engine and tells how far it is, which we studied. Its own credits name LarpSandwich Native (MochaMishu) and Clyxly Native (tikD1337).
- **[Larp More Better v0.9.0 "Moonshot"](https://github.com/larp-more-better/larp-more-better)** and its contributors (GPL-3.0-or-later) — How the launcher tells a card's maker, family and driver, and the two memory fixes of Suspect Classic.

**Suspect Classic and the launcher**:

- **[larp-more-better v0.8.1](https://github.com/larp-more-better/larp-more-better)** and its contributors (GPL-3.0-or-later) — The engine ours is based on, with later fixes of theirs. It is based on larp-frontier by CuddlyBlanket.
- **VODKA**, by skuzadev and its contributors (GPL-3.0-or-later) — Fixes for crashes, memory and loading, the hair colours, the water data for Ray Reconstruction and part of DLSS 5.
- **[Kelvaroq-Resurrectum](https://git.gtahub.st/Resurrectum/Kelvaroq-Resurrectum)**, by the Kelvaroq contributors (GPL-3.0-or-later) — The memory wait of DLSS 5 on RTX 50 and, with VODKA, its styles; part of the water and clear coat data for Ray Reconstruction; part of the ultra global illumination; hidden graphics settings of the game; the idea of the Best picture preset; and the guard against one of the crashes.
- **[Fidelity 1.7.2](https://git.gtahub.st/808squigg/Fidelity)**, by 808squigg (GPL-3.0-or-later) — Wet ground and clear coat data for Ray Reconstruction, the indirect light and corrections of the game's picture, some of them from PengVIn.
- **LarpCity, Amelo32's larp, Darner, MrEikka's Jaxe, recompdev's Tequila and larp-huang** (GPL-3.0) — The motion of shadows in frame generation, and other fixes.
- **[ps5-mvfg](https://github.com/Swordpdf/ps5-fgng)**, by Swordpdf (GPL-3.0-or-later) — MVFG, the frame generation for any card, brought to the PC by Yve (Omnicrash).
- **RenoDX and openNR, by clshortfuse, and VI-Ultrawide, by outcome** (MIT) — The HDR method, the DLSS 5 build for RTX 20, 30 and 40 (the launcher prepares it on your PC) and the loading pictures on wide screens.
- **[klizas](https://github.com/klizas)** — The Linux launcher, its fixes under Proton and its checks on GitHub, in [pull requests to this project](https://github.com/DKSus17/Suspect/pulls?q=is%3Apr+author%3Aklizas+is%3Amerged).
- **rohKane** — Suspect Native's shaders in the folder you choose, and the MFG Unlocker on PCs with two graphics cards. **sikrohytv125** — Reset all, its undo and its copies, and Auto-detect for the monitor's shape.

GPL-3.0-or-later · Suspect Native is a modified version of Darner Native v2026.12.28.01 by TrustNo1 and its contributors · Suspect Classic is based on larp-more-better v0.8.1, with later fixes of it and of VODKA. [Credits and licenses](https://github.com/DKSus17/Suspect/releases/download/v3.3.1/Suspect-v3.3.1-licenses.zip) · [Source](https://github.com/DKSus17/Suspect/releases/download/v3.3.1/Suspect-v3.3.1-source.zip) · [Source of Suspect Native](https://github.com/DKSus17/Suspect/releases/download/v3.3.1/Suspect-Native-3.3.1-source.zip)

[License](LICENSE) · [Suspect Classic notices](engine/NOTICE.md) · [Launcher and Suspect Native notices](launcher/NOTICE.md)

**1.x credits**

VIctory Suspect is based on VIctory Bogdy. SUSPECT Menu adapts Bogdy Menu by ByBogdy, based on Kerosene by ACDevkit, and uses ViceHook by Ethan Aldrich. The optional FSR 4 INT8 modification is by fsr4xyz. See the [menu source notes](legacy/1.x/menu/README.md) and the license files shipped with each component.

Suspect is an independent project. It has no affiliation with the game’s developers, its publishers, Microsoft, NVIDIA, AMD or Intel.
