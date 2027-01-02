## v3.0.0 · Two engines: Suspect Native and Suspect Classic

Suspect 3.0.0 is one launcher with two engines: Suspect Classic, the one you know, and Suspect Native, which is a modified version of another free project (GPL-3.0-or-later), named in the [credits](#credits). You choose the engine in the launcher, without installing anything again. Each engine keeps its own files, caches, settings and saved games. The names "VIctory Suspect" and "NVIDIA Edition" are gone: the project is called Suspect, and its programs and its data folder have new names. See [New names: what changes for you](#new-names-what-changes-for-you).

### Before you install

- **Administrator permission, once** — If you come from 2.4.0 or earlier and have an NVIDIA card, the launcher asks you to set the driver's profile for Classic again. If you accept, Windows asks for administrator permission. The reason is the new name of the game's file. In NVIDIA's panel the profile is called "Suspect (shader heap)". If you already had "VIctory Suspect (shader heap)", the game's new name is added to that one.
- **Unsigned programs** — Neither the launcher nor the engines are signed: SmartScreen or your antivirus may warn when you download or open them. We have not measured whether there are more or fewer warnings than before, and we have not scanned Native with any antivirus. Keep yours on: [check the file](https://github.com/DKSus17/Suspect/blob/v3.0.0/docs/INSTALLATION.md#choose-your-download).

### The two engines

- **SUSPECT CLASSIC** — The engine of the versions before 3.0.0 (`suspect-classic.exe`, which was `victory-suspect.exe` up to 2.4.0, with its settings in `suspect.toml`). It works as it did, and still on NVIDIA cards only: GTX 16, RTX 20 or newer. It is always there as the safe option.
- **SUSPECT NATIVE** — A modified version of another free project (GPL-3.0-or-later, [credits](#credits)), built by us from its source, with Suspect's name, icon, look and texts. Its version is 3.0.0, and it is one file, `Suspect-Native-3.0.0.exe`. The launcher downloads it and installs it by itself, and updates it apart from the launcher and from Classic.

### Suspect Native

- **Cards** — NVIDIA, AMD and Intel cards that offer all of this: Direct3D 12 feature level 12_0, Shader Model 6.6, resource binding tier 3, tiled resources tier 2, mesh shaders and enhanced barriers. Enhanced barriers need a recent driver. The launcher asks the card itself and, when it cannot run Native, says why.
- **Resizable BAR** — It is not required. Without it you get a warning only.
- **Ray tracing** — It is optional, and needs DXR 1.1.
- **NVIDIA RTX cards** — DLSS Super Resolution, DLAA, Ray Reconstruction and Reflex. DLSS frame generation on RTX 40 and 50.
- **Not tied to a brand** — FSR upscaling and FSR frame generation (experimental).
- **XeSS** — It is not in Native.
- **First start** — Native makes the game's programs on your PC, from your own game files. This preparation is long, and it may go on in the second start. In the only series we have measured (Ryzen 5 5600X, RTX 3070, with the project that Native comes from, without our changes), the first start took about 12.5 minutes and the second about 13 more, after we had stopped the background compiling. With nothing left to do, the next ones took 7 to 9 seconds. Your PC may take more or less. The first session may stutter, because part of the pipelines are compiled while you play. After you close the game, Native compiles the pipelines that are left. The launcher says so while it lasts, and you can play meanwhile. A start of Classic has that work stop first, so that the two do not share the card. What is made is kept.
- **NVIDIA's and AMD's files** — DLSS, Streamline and FidelityFX are not part of Native. On an NVIDIA card, once a version of Classic is installed, the launcher gives Native that version's files: DLSS, Ray Reconstruction, frame generation, Streamline and, from Classic 3.0.0 on, the DLSS 5 file for your card. Native keeps them if you delete Classic. Without Classic, and for AMD's files, the **Graphics** page has **DLSS and FSR files** while Native is in use: Native then fetches them from NVIDIA's and AMD's own GitHub (`suspect-native.exe get-dlss` and `get-fsr`) and checks them.
- **Its options** — Native has its own menu inside the game, on **F1**. The launcher's pages of options, controls and benchmarks are Classic's, and say so while Native is in use. The **Mods** page is for both.

### The launcher

- **Engine selector** — The first page has **SUSPECT NATIVE** and **SUSPECT CLASSIC**, and so does **Library → Versions**. The launcher remembers the engine you used last.
- **What your card can do** — The launcher asks the card what each engine needs, in place of one check for NVIDIA cards. Classic is still for NVIDIA cards only. For each engine the launcher shows only the features your card reports.
- **When Native cannot start** — The launcher says why and offers **Switch to SUSPECT CLASSIC**.
- **The whole session** — Native's starter ends about ten seconds after the game begins. The launcher follows the game's own process until you close it. **Play** is not offered while the game is open, each session has its real length and result, and **Cancel** ends the preparation only, never the game.
- **Its own updates** — **Library → Versions** shows the two engines. Native is installed and updated there by itself: Classic and your saved games stay as they are.
- **The data folder, where you want** — In a new installation, while nothing is in the data folder yet, the first page has **Change…** to keep the engines, shader caches and saved games in another folder. The choice is noted in `%LOCALAPPDATA%\Suspect\home.txt`. The launcher moves nothing that already exists. If that folder is not there, it says so and makes nothing anywhere else: delete `home.txt` to go back to the usual one.
- **DLSS 5 on RTX 20, 30 and 40** — For Classic 3.0.0, the launcher prepares the openNR build of the DLSS 5 file on your PC, from files that come with the engine, and chooses it unless you had chosen already. The build was made with [openNR](https://github.com/clshortfuse/openNR) (MIT), which is not part of this project. It needs the NVIDIA driver 610.88 or newer. DLSS 5 is still off until you turn it on, and is now in **Graphics** too.
- **Ray Reconstruction** — It is on from the start in new installations with an RTX card: in Classic, and in Native when Classic's files were there before its first start. Settings you already had do not change.
- **PC keys** — In new installations of Classic, Space jumps, Shift runs, Ctrl crouches, R reloads, and W and S accelerate and brake. They are made for the game's own controls on **Default**. If you already played, your keys do not change: the launcher offers these once, and **Settings → Controls** can undo it. **Restore keys** now goes back to them.
- **Keyboard or controller** — The first page has **Auto / Keyboard and mouse / Controller**. In Classic, **Keyboard and mouse** makes the game always show keys, but does not turn the controller off; **Controller** turns the keyboard and the mouse off while you play. In Native, **Keyboard and mouse** starts without controllers, **Controller** without the keyboard and the mouse, and **Auto** leaves what you chose in its menu, on F1.
- **Languages** — The same 13.

### Saved games

- **Classic's saved games are never touched.**
- Native starts with none. **Library → Saved games** offers to copy Classic's to Native. The copy is offered only while Native has none, so nothing is written over.
- Both engines keep saved games in the same layout, so the format is the same by layout. We have not tried every case: see [Not confirmed](#not-confirmed).

### Mods

- **The launcher no longer has mods.** The menu on **Insert** (SUSPECT Menu, which is VISE), Spotify Radio, VI Emotes and Kerosene are out of it: it does not have them inside, download them or link to them. They gave trouble with antivirus programs. We have not measured whether there are fewer alerts now.
- **Your mods, in one folder** — `%LOCALAPPDATA%\Suspect\mods`, or `mods` in the data folder you chose, for both engines. Updates do not touch it: you no longer have to move your mods or install them again with each version.
- **Add one** — Drop its ZIP, its folder, or its `.asi` or `.dll` file on the launcher, or press **Add mod…** in **Mods**. Before it replaces anything, it shows you.
- **Know whether it loaded** — After you play, the row of each mod says whether it loaded in the last session and, if it did not, why.
- **Turn off and take out** — Each mod has a switch. **Remove** deletes nothing: the files go to the `backups` folder. **Play once without mods** helps you find out whether a mod causes a problem. With Native, a `winmm.dll` placed next to its programs can still load in that start: **Mods** tells you if there is one.
- **Mods in the folder of one version** — Those in `versions\v2.4.0\mods`, for example, are used by that version only. **Mods** offers **Bring them over** to the common folder.
- **Take care** — Mods are programs made by other people. Use only those you trust, in story mode and with a copy of your saves. Keep your antivirus on and do not make an exclusion for a mod.

**If you used the mods of the 2.x launcher:** they stay in the 2.x engine that has them, and do not come with the 3.0.0 engine. There, **Insert** opens nothing. To use them, go back to that engine in **Library → Versions**. While it is chosen, **Mods** has a button to turn that menu off. **Take Spotify Radio out with its own installer, with the game closed, before you delete the engine that has it**: it changed files in the copy of the game that you chose. While it is installed, the 3.0.0 launcher keeps the data folder's earlier name, `VIctorySuspect`, tells you so and lets you play. The folder gets its new name at the first start after you take it out. When you delete an engine, the mods in its folder go to `backups`. [The steps](https://github.com/DKSus17/Suspect/blob/v3.0.0/docs/INSTALLATION.md#if-you-had-the-mods-of-the-2x-launcher)

### Suspect Classic

The Classic engine of this version is 3.0.0. It is the engine of [2.4.0](https://github.com/DKSus17/Suspect/releases/tag/v2.4.0) with a new version number, the name **Classic** where it said "NVIDIA Edition" (the window's title, the header of F10 and the description of its file), a new name for that file (`suspect-classic.exe`, not `victory-suspect.exe`), and two small memory fixes adapted from Larp More Better v0.9.0 "Moonshot":

- **A texture whose growth was refused** — When a streamed texture could not get more detail, its next request left out the levels of the refused one. It now asks for every level down to the one it shows.
- **Spare memory on cards with a tight budget** — On cards with a memory budget under 10 GB, the engine now also gives back its last empty spare heap of buffers when the card's memory is nearly full, after the same wait as before. Windows is no longer asked to fill heaps of buffers with zeros when they are made.

Nothing was measured with them: we promise no change in frame rate.

If you come from 2.3.0, you also get what was new in 2.4.0:

- **Beer RR on 8 and 10 GB cards** — It stayed off there. The textures it needs now have memory of their own, up to 384 MB.
- **Beer RR on 12 and 16 GB cards** — It no longer stops when memory runs short.
- **You may see Beer RR without having turned it on** — The **PS5 Pro** and **High-End PC** presets have it on, and so does **Best picture** on cards with 10 GB. Turn it off in **F10 → NVIDIA and upscaling** and restart. On 6 GB cards it stays off by itself.
- **Frame generation on Auto** — Where NVIDIA's cannot run (RTX 20 and 30, or GPU scheduling off), the engine's own (MVFG) now makes the frames instead of AMD FSR, with 2x to 6x. If you had 3x or more saved, it now takes effect, except with VSync at 60 Hz or below. With MVFG, the generated pictures still trail beside the car when you drive fast. To go back, choose AMD FSR as the frame generator (`SUSPECT_FRAME_GENERATOR=fsr`).
- **Crashes, picture and controls** — Fixes for the start that ended at "Game Init", very full scenes, long pauses and missions, for glass under water and dark squares in sunlight, and for PlayStation rumble and worn sticks.

[The notes of 2.4.0](https://github.com/DKSus17/Suspect/blob/v2.4.0/docs/v2.4.0/release/notes.md) say more about each, and have what was measured with that engine. Nothing was measured again with 3.0.0.

### When you update from 2.3.0 or 2.4.0

- **The launcher updates itself as before.** It reads the same signed list (`stable.json`). Suspect Native and the Classic engine 3.0.0 are new entries of that list, which 2.x launchers do not read: a 2.x launcher only sees that there is a launcher 3.0.0.
- **Everything of Classic stays as it is**: its versions, settings, saved games, your own mods, caches and session history. The data folder is now called `%LOCALAPPDATA%\Suspect`: the launcher renames it by itself, without copying anything.
- **The menu on Insert, Spotify Radio, VI Emotes and Kerosene do not come with the 3.0.0 engine.** They stay in your 2.x engine: see [Mods](#mods).
- Native goes in a folder of its own inside it (`native`).
- Update the launcher first. Then install the Classic engine 3.0.0, Suspect Native, or both, in **Library → Versions**.
- **By hand**: close the game and the launcher, and replace `VIctory-Suspect-Launcher.exe` with the file of that same name in this release. `Suspect-Launcher.exe` is the same program, for new installations.

### New names: what changes for you

Since 3.0.0 the project is called Suspect. The data folder, the programs and the files of the release have new names:

| What | Up to 2.4.0 | Since 3.0.0 |
| --- | --- | --- |
| Data folder | `%LOCALAPPDATA%\VIctorySuspect` | `%LOCALAPPDATA%\Suspect`, or the one you choose in a new installation |
| Variable to use another folder | `VICTORY_SUSPECT_HOME` | `SUSPECT_HOME`. The earlier one still works. When both are set, `SUSPECT_HOME` wins |
| Launcher | `VIctory-Suspect-Launcher.exe` | `Suspect-Launcher.exe`. This release also has the same file under the earlier name |
| Suspect Classic | `victory-suspect.exe` | `suspect-classic.exe` |
| Suspect Native | Did not exist | `suspect-native.exe` |
| ZIP of the Classic engine | `VIctory-Suspect-Engine-2.4.0.zip` | `Suspect-Classic-3.0.0.zip` |
| Suspect Native, and its source | Did not exist | `Suspect-Native-3.0.0.exe`, `Suspect-Native-3.0.0-source.zip` |
| Source and licences | `VIctory-Suspect-v2.4.0-source.zip`, `VIctory-Suspect-v2.4.0-licenses.zip` | `Suspect-v3.0.0-source.zip`, `Suspect-v3.0.0-licenses.zip` |

**The launcher deletes and copies nothing: it only changes the name.** It has not been tried from a published 2.x launcher yet; back up your saved games first. The first time you open the launcher after updating, your data folder becomes `%LOCALAPPDATA%\Suspect` at once, without copying anything, with your saved games, settings, versions, caches and mods inside.

**The game has a new name** (`suspect-classic.exe`, `suspect-native.exe`), so whatever was tied to the earlier name or folder has to be done again once. With an NVIDIA card, accept "Set the profile" when the launcher asks (Windows will ask for administrator permission): without it the game may close by itself. On your own: the exclusions of your antivirus, and what you have in RTSS, Afterburner, ReShade, OBS or in the per-program settings of NVIDIA and of Windows.

**Do not open a 2.x launcher afterwards:** it would see an empty folder. If you have one, update it from inside or replace `VIctory-Suspect-Launcher.exe` with the new one.

| Subject | What happens | What to do |
| --- | --- | --- |
| NVIDIA profile of Classic | The driver knows the game by its file name, and the profile you had only has the earlier names. Until you set it again, the game has 512 MiB of shader heap | Accept the launcher's notice. It is one administrator permission, and the profile has the new names and the earlier ones. It is called "Suspect (shader heap)", or "VIctory Suspect (shader heap)" if you already had that one |
| The launcher's file after it updates itself | It keeps the name `VIctory-Suspect-Launcher.exe`. Steam, pins and shortcuts go on working | Nothing. If you like, "Change the name" in **Settings → Folders**, and then make the Steam entry and the pins again |
| Antivirus: exclusions by folder | The one for `VIctorySuspect` no longer covers the caches | If you had one, make it again with the new path. If not, there is no need for one |
| Settings by program (NVIDIA Control Panel or app, RTSS, Afterburner, Special K, ReShade, OBS, Discord added by hand, Windows compatibility) | They are tied to the earlier file or path | Make them again |
| Graphics card chosen in Windows for the game | It is carried over for the engines you already had installed | Nothing |
| The driver's shader cache | It may be made again once at the first start. The engine's own caches are inside the folder and stay | Nothing. It has not been measured |
| Engines of 2.x already installed | They go on working under their name. They no longer look at `VIctorySuspect\mods` as an extra mods folder, nor for their TrueKeys markers there | We expect nothing to be needed. It has not been tried |
| First session after the launcher updates itself | It still uses `VIctorySuspect`. The change comes the next time you open it | Nothing |
| Going back to a 2.x launcher | It would see an empty folder | Close the game and the 3.x launcher, and rename the folder back or set `VICTORY_SUSPECT_HOME`. The steps are below |
| `Documents\VIctory Suspect Backups` and `%LOCALAPPDATA%\com.suspect.victory.launcher` | They do not change | Nothing |
| Folder moved to another drive with a junction or a link | It is not renamed by itself | The steps by hand are in [Troubleshooting](https://github.com/DKSus17/Suspect/blob/v3.0.0/docs/TROUBLESHOOTING.md#the-data-folder-after-updating-to-300) |

**To go back to a 2.x launcher**, close the game and the 3.x launcher. Then either rename `%LOCALAPPDATA%\Suspect` to `VIctorySuspect`, or set `VICTORY_SUSPECT_HOME=%LOCALAPPDATA%\Suspect` (the environment variable, with the full path of the folder). A 2.x launcher does not install 3.0 engines. Do not open a 2.x launcher while the game or the 3.x launcher is open: it does not know that a 3.0 game is running.

### Tested

We have one PC: Windows 11, a Ryzen 5 5600X and an RTX 3070 with 8 GB. These tests are of December 26, 2026, with builds from before the ones that are published. That of Native was still the project it comes from, without our changes.

| What | Result |
| --- | --- |
| Suspect Classic 3.0.0: start, play and save | Started from the launcher's window and closed, with exit code 0 and the session recorded as clean. The saved games were byte for byte the same afterwards. Nobody has played on or saved a game with it yet. |
| Suspect Native: download, first preparation and start | Installed from the file on the PC, not downloaded: nothing is published yet. The first preparation and the start worked. |
| Suspect Native: play, close, and the pipelines made afterwards | Started and closed several times, each with exit code 0. The compiling after the game closes began after the first session and we stopped it: nobody watched it to its end. Nobody has played on with it yet. |
| Changing engine, and **Switch to SUSPECT CLASSIC** after a failed start | Classic, Native, Classic and Native again in the window: each started, and the other engine could not be chosen while the game was open. The failed start was forced in a test folder, with a starter that ends at once: the message and the button came up, and the button changed to Classic. |
| Copy of Classic's saved games to Native, and loading one | Copied in a test folder with real saved games: 14 files, all the same as Classic's, which stayed as they were. Loading one in Native: not tried yet. |
| Update from 2.3.0: launcher, Classic's settings, saved games and shaders | Rehearsed with the 2.3.0 and 2.4.0 launchers and a test list: both take launcher 3.0.0, and leave the 3.0.0 engine to it. On this PC, launcher 3.0.0 over an installation with engine 2.2.1 kept the settings and the saved games, and Classic 3.0.0, tried on a copy of its shaders, made 2 shaders and 2 pipelines again, of 19,318 and 88,659. Not tried over the published release: there is none yet. |

### Not confirmed

- **Suspect Native on RTX 40 and 50**: we have none, so nobody has seen DLSS frame generation there.
- **Saved games copied from Classic**: the layout is the same, but that is not a tested guarantee. Classic's stay where they were, so nothing is lost if Native does not load one.
- **The two memory fixes of Classic**: they pass their automatic tests. Nothing was measured in the game.
- **DLSS 5 with the openNR build**: we have not tried it in the game in this version, nor Native with the files that the launcher gives it.
- **The PC keys and the keyboard or controller selector**: they pass their automatic tests, but we have not tried them while playing, in either engine.
- **Mods**: we have not tried any mod in the game with 3.0.0 yet, with either engine. A mod made for one engine may not work with the other, and one that needs its own installer or loader may not work from the mods folder.
- **The new names**: nobody has updated yet from a published 2.x launcher to this version with the folder and the files renamed, because nothing is published yet. An engine of 2.x that was already installed has not been tried after the folder changed its name either, and nobody has measured whether the first start makes a cache again.
- What was not confirmed in [2.4.0](https://github.com/DKSus17/Suspect/blob/v2.4.0/docs/v2.4.0/release/notes.md#not-confirmed) and in [2.3.0](https://github.com/DKSus17/Suspect/blob/v2.3.0/docs/v2.3.0/release/notes.md#not-confirmed) is still so.
- **Linux**: nobody has tried 3.0.0 there.

### Install

Make a copy in **Library → Saved games**. Update the launcher first. In **Library → Versions**, install the **v3.0.0** engine for Suspect Classic and check that it says **In use**, or press **Install** on SUSPECT NATIVE, or both. Then choose the engine on the first page. Keep your data folder: it has your saves, your settings and your shaders. To install Classic by hand, put `Suspect-Classic-3.0.0.zip` beside the new launcher, without extracting it. To go back, press **Use** on the version you had. The steps are in `README.txt`.

[Fluxer](https://fluxer.gg/yH120KAu)

### Credits

This version has work and ideas of other free projects. Thank you to everybody in them.

**Suspect Native** is a modified version of Darner, with our name, icon, look and texts. Everything else in it is theirs:

- **[Darner](https://git.gtahub.st/TrustNo1/Darner)**, by TrustNo1 and its contributors (GPL-3.0-or-later) — Suspect Native 3.0.0 is a modified version of Darner Native v2026.12.25.01 (commit `b71ed859`). We changed the names and texts that it shows, the look of its windows and menus, its icon, and how it starts from our launcher. It is not a release of Darner's: its authors did not make it and do not answer for it. Its `CREDITS.md` names everybody who wrote it, and credits the fps increase of its native version to mitto#8477.
- **Hustler**, by CoinTosser (GPL-3.0-or-later) — The game as a Windows program of its own, which Darner's native version is built on. Below it, **larp** by CNF and **LarpCity** (GPL-3.0-or-later).
- **VIctory**, by Marvisak and contributors, and its forks (GPL-3.0-or-later), and **VI-Patch**, by ZiZc3.
- **TrueKeys**, by FiveNine (GPL-3.0-only) — Keyboard and mouse controls. With it, Kenney's Input Prompts (CC0), ClearW0lf's bindings editor (GPL-3.0-or-later) and letters after DejaVu Sans Bold (Bitstream Vera licence).
- **Vodka**, by skuza (GPL-3.0-or-later) — Many parts, among them Frame Warp, adapted there from **tomk134's vodka-fw** (GPL-3.0-or-later), with what **chasmlol**'s reflex2-framewarp-reshade (MIT) showed.
- **The rain fix of Enlil** (GPL-3.0-or-later), based on **KetcappDev's Universal Rain Fix** (MIT).
- **DropItLikeItsHot** (GPL-3.0-or-later) — Shader translator speedups.
- **SAS CNF LARP LAUNCHER**, by SASKOMANDO (GPL-3.0) — The camera's turn limit.
- **ImpulseTriggersVI**, by okone1995 (GPL-3.0) — Xbox impulse triggers.
- **worldsmith by worldsmithh** and the worldsmith contributors (WorldSmithTrainerVI, GPL-3.0-or-later) — The trainer.
- **Menyoo DX12**, by joeplenty (MIT) — Online, and the trainer's weapon list.
- **Meritline**, by SumoNoir (MIT) — Achievements.
- BCPack BC2 constants by the Xbox2Windows contributors (MIT), NVIDIA Image Scaling SDK (MIT), AMD D3D12 Memory Allocator (MIT), libdeflate by Eric Biggers (MIT) and Opus by Xiph.Org and others (BSD).

Darner's own `NOTICE.md` has many more names. It is the complete list, and it comes with Suspect Native.

**The launcher and Suspect Classic**:

- **[Polka](https://github.com/polka-port/polka)** (GPL-3.0-or-later) — How a launcher hands a start to this engine and tells how far it is, which we studied. Its own credits name LarpSandwich Native (MochaMishu) and Clyxly Native (tikD1337).
- **[Larp More Better v0.9.0 "Moonshot"](https://github.com/larp-more-better/larp-more-better)** and its contributors (GPL-3.0-or-later) — How the launcher tells a card's maker, family and driver, and the two memory fixes of Classic.
- **[Tequila](https://github.com/recompdev/tequila)**, by recompdev (GPL-3.0-or-later) — The split lighting, the start that stands still, the texture sharpness, the parachute guard and part of frame generation above 2x.
- **[Coroq 1.5.1](https://git.gtahub.st/InternalEXE/coroq)**, by the Coroq contributors, a fork of Kelvaroq by the Kelvaroq contributors (GPL-3.0-or-later) — The motion for frame generation on RTX 40 and 50, the lights under DLSS 5, the late frame data, Sticky Keys, the memory that is asked for again and three fixes of the launcher.
- **[Polka](https://github.com/tomk134/polka)**, by tomk134 (GPL-3.0-or-later) — The guard for the crash on the title screen and the progress bar that goes by the work.
- **[larp-more-better](https://github.com/larp-more-better/larp-more-better)** and its contributors (GPL-3.0-or-later) — The engine Classic is based on. From its pull requests: voiceovarian1-max and mattebad (779), brunofgmag (766 and 769), duykamke (822), davemathews12 (791, 792 and 796) and Amelo32, who found the cause of the frame pacing fault.
- **VODKA**, by skuzadev and its contributors (GPL-3.0-or-later) — The split lighting, with the work of @uttogg and recompdev, and the rule for the Reflex sleep.

The work of earlier versions keeps its credits: Kelvaroq-Resurrectum, Fidelity by 808squigg, PengVIn, larp-frontier by CuddlyBlanket, LarpCity, Darner, Jaxe, larp-huang, RenoDX and openNR by clshortfuse, and VI-Ultrawide by outcome.

GPL-3.0-or-later · Suspect Native is a modified version of Darner Native v2026.12.25.01 by TrustNo1 and its contributors, and its source is in this release as `Suspect-Native-3.0.0-source.zip` · All the credits are in [the engine's NOTICE.md](https://github.com/DKSus17/Suspect/blob/v3.0.0/engine/NOTICE.md) and [the launcher's](https://github.com/DKSus17/Suspect/blob/v3.0.0/launcher/NOTICE.md)
