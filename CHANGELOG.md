![VIctory Suspect · Release history](docs/media/history.svg)

[Home](README.md)  ·  [Guides](docs/README.md)  ·  [Releases](https://github.com/DKSus17/Suspect/releases)

# VIctory Suspect changelog

[v2.4.0](#v240) · [v2.3.0](#v230) · [v2.2.1](#v221) · [v2.2.0](#v220) · [v2.1.0](#v210) · [v2.0.1](#v201) · [v2.0.0](#v200) · [v1.2.0](#v120) / [v1.1.0](#v110) · [v1.0.1](#v101) · [v1.0.0](#v100) · [Development history](#development-history)

## v2.4.0

Measured on a PC with a Ryzen 5 5600X and an RTX 3070 with 8 GB, at 1080p with DLSS Balanced and ray tracing on: our test route gave 27.5 FPS with this engine and 25.5 with that of 2.3.0, one run of each, with Beer RR running in this one. In nine still views the picture is right.

- **Frame rate on processors of 6 cores and 12 threads** — The picture is now recorded with six threads, not five. With this one change on the 2.3.0 engine, the frame rate on the PC above went from 24.9 to 27.3 FPS and the slowest frame in a hundred from 66 to 55 ms, with the same picture in ten still views. Processors with fewer than 12 threads and those with P and E cores stay as they were. `SUSPECT_SUBRENDER_WORKERS=5` goes back.
- **Beer RR on 8 and 10 GB cards** — It stayed off, because the game's textures share memory there and Beer RR refuses those. The ones it needs now have memory of their own, up to 384 MB. `SUSPECT_RR_RAW_SHARED_POOL=0` goes back.
- **Beer RR on 12 and 16 GB cards** — It could stop working when memory ran short and the textures began to share. It now keeps its own.
- **Presets** — PS5 Pro, High-End PC and, from 10 GB, Best picture have Beer RR on. On 8 and 10 GB cards you can now see it without having turned it on. Turn it off in **F10 → NVIDIA and upscaling**.
- **6 GB cards** — Beer RR stays off by itself.
- **Frame generation** — Where Auto used AMD FSR (RTX 20 and 30, or GPU scheduling off), it now uses MVFG, the engine's own, with 2x to 6x. A saved 3x or more now takes effect, except with VSync at 60 Hz or below. With MVFG, the generated pictures still trail beside the car when you drive fast. `SUSPECT_FRAME_GENERATOR=fsr` goes back.
- **Waits in missions** — Without a frame-rate limit, the game's scripts were told that it runs at 1,000 FPS. They are told 60 now. `SUSPECT_SCRIPT_RATE=0` goes back.
- **Crashes, picture and controls** — More fixes, listed in the release notes.

Everything of [v2.3.0](#v230) is in this version.

Update the launcher, then use **Library → Versions** to install the **v2.4.0** engine and check that it says **In use**. Keep your AppData folder and saves.

[What is new and what is not confirmed](docs/v2.4.0/release/notes.md) · [Español](docs/v2.4.0/release/notas.md)

## v2.3.0

The changes pass their automatic tests. In the game, on an RTX 3070 with 8 GB, we have seen the lighting recorded as on a PC of 8 cores, by day and at night, in one place of the map. The rest still has to be seen in play.

- **Lighting** — On processors with 8 cores or more, the parts of the lighting that are recorded at the same time no longer share data, and each one waits for the one it needs. It is the cause we found for a picture with blocks and wrong light that a player sent us. `SUSPECT_LIGHTING_SPLIT=0` records the lighting in one part.
- **Frame generation, RTX 40 and 50** — On the route these cards use by default, NVIDIA's frame generation got the motion in the wrong unit, as if nothing moved. What moves fast left a trail. `SUSPECT_FG_MVEC_NORMALIZE=1` goes back.
- **Frame generation above 2x on RTX 20 and 30** — With an external MFG Unlocker, a multiplier the driver refuses goes down one step at a time, and is tried again when you ask for it. Being short of the card's memory no longer costs a frame its generation.
- **Frame generation with black bars or an exposure offset** — Through Streamline, the picture without the interface now matches the frame.
- **Auto (VRR) frame pacing** — It now works, just under the screen's refresh rate. It lowers the multiplier of frame generation before it leaves the game under 30 FPS of its own.
- **Borderless** — On ultrawide screens the window takes the shape of the picture, and the picture is no longer squeezed. `SUSPECT_BORDERLESS_FIT=0` goes back.
- **Textures** — The game's own sharpening for the Series S is left out under DLSS, FSR and XeSS, unless you chose a value.
- **DLSS 5** — Lamps, signs and beacons keep their brightness at night.
- **Crashes** — A guard for a crash on the title screen, and the guard of the parachute part of a mission is on by default.
- **Shaders** — The progress goes by the work that is left. A start that stands still for 240 seconds goes on without the shaders that are stuck.
- **Memory and loading** — Memory that is no longer used is given back, and memory that Windows refused is asked for again. A frame that is asked for before the game has sent its data now sends it first.
- **Controls** — Shift five times no longer opens the Sticky Keys question over the game. A short press of View is seen at low FPS.
- **Beer RR** — It stays on when you change the quality while you play, if there is room in the card's memory.
- **Import from another launcher** — Options and keys of VODKA, Tequila, larp-more-better, VIctory Bogdy, Coroq and Kelvaroq, in **Settings**. You see every change first, and you can undo it. Not tried yet with the real folders of VODKA, VIctory Bogdy, Coroq or Kelvaroq.
- **Launcher** — A warning for Intel processors of the 13th and 14th generation without the microcode that corrects their instability. An install waits for an antivirus that holds a file and goes on.

This version has work of Tequila, Coroq, Kelvaroq, Polka, VODKA and larp-more-better and its contributors. [NOTICE.md](engine/NOTICE.md) names each part.

Update the launcher, then use **Library → Versions** to install the **v2.3.0** engine and check that it says **In use**. Keep your AppData folder and saves.

[What is new and what is not confirmed](docs/v2.3.0/release/notes.md) · [Español](docs/v2.3.0/release/notas.md)

## v2.2.1

2.2.0 was not published on GitHub. This version takes its place: it has everything listed under [v2.2.0](#v220), and the changes below. We have not seen what follows in the game yet: if something looks wrong, tell us.

- **Saving while another program looks at the save** — Windows does not let a save finish if another program, such as an antivirus or a backup, has one of its files open, and that save was lost. The engine now tries again for up to a second. If the other program takes longer, the save fails as before and the one before it stays.
- **Saved games page** — With the game open, the launcher also looked inside the save that the game was writing, and that save could be lost. It no longer touches it.
- **Mod menu and antivirus** — When an antivirus takes the mod menu away, the launcher says so in **Play** and in **Mods**, in place of saying that the menu is on. The game starts without it. The launcher does not put it back at every start, only now and then: **Put it in now**, in **Mods**, tries at once. Tested by removing the file on purpose, not with a real antivirus.
- **Launcher updates** — If an antivirus takes the new launcher away during an update, the one you had comes back. This works for updates made from 2.2.1 on.
- **DLSS 5** — NVIDIA's model for RTX 50 comes with the engine. We have not seen it on any RTX 50. An RTX 20, 30 or 40 needs the openNR build of that file, which is not NVIDIA's and is not included. If you already have it on the PC, the launcher finds it by itself when it opens, checks it and copies it to its place. You can also drop the file, its ZIP or its folder on the window, or press the new button **Look for DLSS 5 on this PC** in **Graphics → NVIDIA settings**. The launcher does not take NVIDIA's file in place of the openNR build, or the other way round, and it downloads nothing.
- **DLSS and Reflex, included** — DLSS, Ray Reconstruction, NVIDIA's frame generation and Reflex come with the engine: there is nothing to download or import. With the DLSS 5 model they are 13 files, counting NVIDIA's licences. They are unmodified and under NVIDIA's own licence. The engine's ZIP is about 371 MB (389 million bytes).
- **Ultra Ray-Traced GI** — In 2.2.0, turning it on also changed the indirect light of a game set to High or lower. It no longer does. A player saw dark silhouettes behind people with those settings, and we do not know yet why they appear.
- **Frame generation** — Changes for the double shadow of what moves, the smear while driving and the icons that jump.
- **Community** — We are only on [Fluxer](https://fluxer.gg/yH120KAu). The launchers, the guides and the page take you there.
- **Shaders** — You keep yours: very few are made again.

Update the launcher, then use **Library → Versions** to install the **v2.2.1** engine and check that it says **In use**. Update both: the fixes for saved games are split between them. Keep your AppData folder and saves.

[What is new and what is not confirmed](docs/v2.2.1/release/notes.md) · [Español](docs/v2.2.1/release/notas.md)

## v2.2.0

This version is mostly about the picture. What has a ✔ we have seen in the game, on an RTX 3070 with 8 GB. The rest is done and passes its automatic tests, but still has to be seen in play: if something looks wrong, tell us.

- **Best picture** ✔ — A new graphics preset, in F10 → **Display** → **Graphics Preset** and in the launcher under **Settings → Presets & copies**. It sets the best picture that fits in your card's memory: one set of values for 8 GB, one for 10 to 12 GB and one for 16 GB or more. It costs frame rate, and it goes by the card's memory, not by its speed. With 8 GB it turns frame generation off. Only those who choose it get it.
- **Ray Reconstruction** — It now gets the surface of the water, the wet film on the ground and the clear coat of cars, and how what they reflect moves. Reflections should look sharper and steadier as you move. Wet ground with bumps may look a little softer, so that it does not sparkle.
- **Beer RR** — Very bright spots stay bright in reflections in place of turning black, and the edge between what reflects and what does not is softer. On 8 and 10 GB cards it still stays off.
- **Indirect light** — What has just come into view gets its light in another way, to remove the dark trail with bright specks behind people, cars and door frames. **Ultra Ray-Traced GI** has more detail and costs more. At native 4K or more, the whole screen is worked out.
- **Shadows** — A change to stop dots in the ray-traced shadow of the sun.
- **Lamp shadows** ✔ — At night, hedges and plants cast their shadow in the light of the street lights. **Best picture** turns them on. You can also choose them alone in the launcher, in **Settings → All options → Ray-traced local shadows**: set them to Medium or more and restart the game. Until now the engine did not let them go up. In our tests they cost up to about 20% of the frame rate, depending on the place. If you already had them on Medium or more, they now really run and you may notice that cost. The **PS5 Pro** picture mode sets them to High: if you use it, or used it before, they may come on by themselves when you update, and they take up to about 370 MB more of the card's memory. To turn them off, set that option to Low and restart the game.
- **Trees, flowers, hair and reflections** — Changes to stop far trees and near flowers from vanishing for an instant, hair from changing colour at low FPS, and blocks from flashing in reflections of fences and leaves.
- **Textures** — On cards with 12 GB or more, an upscaler no longer makes the game load textures for a smaller screen. Signs, buildings and the ground should look sharper at middle distance.
- **High-End PC preset** — It hid more small objects than the game itself does, and it made textures blurrier. It now leaves both values to the game. If you already used it, choose it again once: until then your settings hold the earlier values and show as **Custom**.
- **Brightness and HDR** — The scene keeps its brightness when you take the phone out or put it away. In HDR10 the engine looks for the picture without the interface, for frame generation and for Frame Warp, which did nothing there until now. Nobody has tried it in the game yet. If the screen refuses HDR10, the game goes to SDR and F10 says why.
- **DLSS 5** — It has a new option, **Neural Rendering style**, in F10 and in the launcher: Standard, Natural or Cinematic. Until now it was always Cinematic, which mutes colours. If it looks too strong, try **Standard**. The style and the strengths change while you play, without a restart. On an RTX 20, 30 or 40, it waits longer when the card is short of memory, in place of turning on and off. On an RTX 50, it waits while Windows has less than 4 GB of memory left to give, and F10 says so: a larger page file makes room. There the picture may also change when you update, because the style now applies from the start. We have no RTX 50: if you have one, please confirm how it looks. It needs a file from NVIDIA that is not included.
- **Drop to 2 FPS** ✔ — Fixed. On 8 GB cards, changing the upscaling or the resolution while playing could take the FPS down to 2 and leave them there. Seen in the game on an RTX 3070 with 8 GB: the engine moved its memory eight times and the FPS came back to about 30 every time.
- **Memory and loading** — On 8 GB cards, the engine asks Windows to keep part of the card's memory for it, and protects the memory it draws with. The game's files are read in the order the game asks for them, so textures and buildings should appear sooner.
- **Minigames** — In the minigames the engine knows, the mouse moves the right stick without holding Alt, and goes back to the camera at the end. Alt still works. We do not know if all of them can be finished with keyboard and mouse.
- **Crashes** — The engine catches four known faults that closed the game: two while loading or drawing objects, and two in missions. A mission where it happens may be stuck, and then you need an earlier save.
- **Controls** — The mouse buttons work in the weapon and radio wheels when you drive with the keyboard. Map markers go where the cursor is. Frame Warp also follows the right stick of controllers that are not Xbox ones.
- **Screen** — 3840×1080 can be chosen as the resolution. If the game cannot draw your monitor's size, it uses the largest that fits. With Windows scaling above 100%, the game uses the screen's real pixels; in a window it looks smaller than before. Loading pictures are shown whole on ultrawide screens.
- **Phone photos** — The engine reads them in another way, so that they do not come out slanted at some resolutions.
- **Settings codes** — The ones you had still work. One made in 2.2.0 may not open in 2.1.0.
- **Shaders** ✔ — You keep yours: very few are made again, fewer than a hundred in our test.

2.2.0 is from 24 December 2026 and was not published on GitHub: [v2.2.1](#v221) takes its place.

[What is new and what is not confirmed](docs/v2.2.0/release/notes.md) · [Español](docs/v2.2.0/release/notas.md)

## v2.1.0

We checked almost everything new with automatic tests; not all of it has been tried in the game.

- **Settings codes** — Share your graphics settings as one short code that starts with VS. Copy yours, or use another player's, in F10 → **Display** or in the launcher under **Settings → Presets & copies**. Both read the same codes. You see the changes before anything is saved, and you can undo them. Your resolution, FPS limit, VSync, HDR, memory limit, DLSS 5, language and controls are not in a code. An option your card cannot run stays as you have it.
- **Automatic adjustment** — In F10 → **Optimize for my PC**, choose the FPS you want and stand still. The game measures this PC and prepares what suits it, or says that nothing helps. Nothing changes until you apply it.
- **Before and after in one picture** — Prepare a change in F10, stand still and press **Compare** in **Benchmark**. The picture has half of the scene with each, and the FPS of both. Then F3 swaps the two as you play. Frame generation, and what needs a restart, cannot be compared.
- **Find which option spoils the picture** — In F10 → **Image**. The game changes a few options at a time and asks if it looks better. It only finds what comes from an option that needs no restart. Nothing is saved until you choose.
- **Saved games** — The launcher makes a copy after each session with something new. They are in **Library → Saved games**, by day. Going back to one brings the game's settings of that moment too, and copies what you have now first. A wrong PC clock no longer makes a copy disappear.
- **Shaders** — The launcher can prepare the shaders needed to reach the game's menu and, if you ask for it, turn the PC off when it ends. The rest are made as you play. The first start is still the longest.
- **Keys** — **Restore keys** goes back to the Standard layout, and **Your keys from 1.x** brings those back. A layout chosen in the launcher now replaces the keys saved in F10. In a minigame, double-tap Alt to keep the mouse on the right stick without holding the key; we have not tried every minigame. R reloads in the Classic layout.
- **DLSS 5** — We changed the picture that Neural Rendering gets. We have not seen it on an RTX 50 yet. It still needs a file from NVIDIA that is not included. A new engine now takes the model files you put in an earlier one. It is not the DLSS upscaler: you can turn off DLSS 5 alone and DLSS keeps working.
- **DLSS 5, a second way (experimental)** — **Where Neural Rendering works** can be set to **The finished picture** in F10 → **NVIDIA and upscaling**, to try if colours or lights look wrong with the first one. It may also change the game's interface. It is off by default and needs a restart. We have not seen it on an RTX 50 yet.
- **Picture modes and HDR** — Each picture mode says what it does with your resolution. Three of them set 2560×1440, and tell you so; the others keep the one you chose. **HDR Paper White** now changes the HUD and the menus at once too.
- **Monitor** — The monitor chosen in the launcher is now the one where the game opens. Before, it usually opened on the primary one. Changing to a window with Alt+Enter is also kept for the next start.
- **5.1 and 7.1 sound** — With 5.1 or 7.1 speakers chosen in Windows, **Sound output → Surround (5.1 / 7.1)**, in F10 → **Game** and in the launcher, asks the game for the centre, the subwoofer and the surround speakers too, from the next start. It is off until you choose it: without it, the sound is that of 2.0.1. **Stereo** keeps the two front channels. We have not heard it on real 5.1 speakers yet.
- **Options** — F10 and the launcher offer only the options that change something in this engine, and say what each one needs. **Shader replacements** is gone: with it on, the game could fail to start. The NVIDIA cache button no longer deletes the game's shaders.
- **Loading** — On cards with little memory, the engine shares it in another way while a game loads. We need to know if it helps on 6 to 8 GB cards. The launcher now warns you when less than about 18 GB are free between memory and page file.
- **Picture** — On a first run, the game now waits for the shaders of the ground and of some details of the characters, which could be left undrawn before. Ray Reconstruction keeps the main view's data when a mirror is on screen. Distant windows and night reflections are drawn in another order; we do not know yet if that changes the flicker.
- **Beer RR** — It never ran on 8 and 10 GB cards, although F10 showed it as on. F10 now says whether it is really running and, if not, why. On those cards it stays off; the notes say how to try it. With frame generation on, Ray Reconstruction could turn itself off after a few frames: corrected, not seen in the game yet.
- **Frame generation** — With FSR and MVFG, the icons that float over places in the world no longer jump. With NVIDIA's through Streamline and with XeSS they still can, and so can moving shadows. On RTX 40 and 50, NVIDIA's frames now go out through a queue of their own; we have not tried it on those cards.
- **HUD on ultrawide screens** — **HUD Placement**, in F10 → **Game**, shows where it really is, and you can choose **Centered** directly.
- **Kerosene** — Another mod menu, as an optional download in **Mods**. Story mode only. It is installed turned off, and frame generation may not work with it. We have not tried it in the game.
- **Linux (experimental)** — The Linux launcher starts the 2.x engines and says what is missing on the PC, with the command that installs it. Nobody has tried it on Linux yet.

Update the launcher, then use **Library → Versions** to install the **v2.1.0** engine and check that it says **In use**. Keep your AppData folder and saves.

[What is new and what is not confirmed](docs/v2.1.0/release/notes.md) · [Español](docs/v2.1.0/release/notas.md)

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
