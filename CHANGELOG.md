![Suspect · Release history](docs/media/history.svg)

[Home](README.md)  ·  [Guides](docs/README.md)  ·  [Releases](https://github.com/DKSus17/Suspect/releases)

# Suspect changelog

Since 3.0.0 the project is called Suspect. The entries of the versions up to 2.4.0 keep the names they were published with: VIctory Suspect, and its files and folders.

[v3.3.1](#v331) · [v3.3.0](#v330) · [v3.2.2](#v322) · [v3.2.1](#v321) · [v3.2.0](#v320) · [v3.1.1](#v311) · [v3.1.0](#v310) · [v3.0.1](#v301) · [v3.0.0](#v300) · [v2.4.0](#v240) · [v2.3.0](#v230) · [v2.2.1](#v221) · [v2.2.0](#v220) · [v2.1.0](#v210) · [v2.0.1](#v201) · [v2.0.0](#v200) · [v1.2.0](#v120) / [v1.1.0](#v110) · [v1.0.1](#v101) · [v1.0.0](#v100) · [Development history](#development-history)

## v3.3.1

The launcher and Suspect Native. Suspect Classic stays at 3.2.1, the same file. Most of what follows is [not confirmed in the game yet](docs/v3.3.1/release/notes.md#not-confirmed).

### Suspect Native

- **Shaders before play** — More are prepared, 329 on our PC, with their variants, against the stops the first time some see-through objects show. If you have never played, they are prepared after your first game. On our PC those stops did not show in 14 runs, too few to be sure. Other stutters stay. The window that prepares them shows once more after the update, with **Play now**, and only makes what is missing.
- **Frame generation above 2x** — F1 says that MVFG is built in and makes up to 6x on any card, where more is asked for than the chosen type makes. It also says when more pictures are made than the screen can show.
- **Counter with NVIDIA's frame generation** — Where NVIDIA does not say how many pictures it showed, the game asks Windows. F1 and F3 should tell if fewer come.
- **Zoom with the wheel** — With the TrueKeys controls, which are the default, and binoculars or a scope, it should work without the aim button held too.
- **Resizable BAR** — Where it is on but Windows or the driver does not let the game use it, the log no longer sends the player to the BIOS. The frame rate does not change.
- **Log of the game closing** — More data when the card stops answering. It does not prevent it.

### Launcher

- **Go back to the earlier Suspect Native** — In **Library → Versions**, with nothing to download. One version is kept, and only when launcher 3.3.1 or later does the update.
- **Why Suspect Native closed** — The first page tells the cause, if the log gives it, and what to do. If the log does not say, it says so and offers the report.
- **Recommended for your PC** — In Suspect Native's options, from the card, the memory, the processor and the screen. Each change is shown first and can be undone.
- **Saved games of other launchers** — **Library → Saved games** shows those on this PC and brings a copy. **Import folder** takes the saved games in use from another launcher's data folder, not an old backup.
- **Share these settings** — Suspect Native's graphics options go to a small file for another player, with nothing of the PC in it.
- **Launcher and SUSPECT NATIVE** — One button updates both, in that order. Launcher 3.3.1 brings it, so it is of use from the next version on.
- **Open folder** — For the saved games and the settings of the engine in use.
- **Languages** — The new texts are in all thirteen. No native speaker has gone over the translations.
- **Linux** — All of this is for Windows. In the Linux launcher, only the version number changes.

### Known problems and not tried

- Not fixed: the game closing as its world loads on Radeon and Intel Arc, odd dots in reflections on water, a trail on cars with FSR, a black screen when the game is opened from Steam, and textures that take long to arrive.
- The other known problems of 3.3.0 stay.
- Not tried by us: Radeon, Intel, RTX 40 and 50, and Linux.

## v3.3.0

The launcher and Suspect Native. Suspect Classic stays at 3.2.1, the same file ([credits](docs/v3.3.0/release/notes.md#credits)). Most of what follows is [not confirmed in the game yet](docs/v3.3.0/release/notes.md#not-confirmed).

### Suspect Native

- **Crashes** — A shader the driver crashed on is tried alone at the next start, to leave out only that one. A driver that hangs on it no longer holds up the start. Suspect Native steps over the stop that could close the game after three very slow frames in a row.
- **PCs with 16 GB of RAM** — More shaders stay while there is free memory, where some were thrown away and made again. Textures no longer in use can leave a full card there too.
- **Picture** — Power lines are thin again: they were too thick since 3.2.0. Changes, not seen in the game yet, for light on water at night, reflections without Ray Reconstruction, black squares behind blinds and on narrow pieces, and small blocks on skin beside clothes with DLSS or FSR.
- **Textures made while playing** — The steps that make the ground, tattoos and clothes wait for one another.
- **Calmer reflections with DLSS** — A new option in F1, off by default, for points that flash on glass and floors. It does nothing with Ray Reconstruction.
- **Shadows of lamps at High and Ultra, NVIDIA on Windows** — No more grey and black steps at the edge of the shadow beside a spotlight. White and black dots can still show.
- **RTX 40** — DLSS in Quality and Balanced uses model K where no model was chosen. M is still in F1.
- **Radeon RX 7000, on Windows** — The RAM→VRAM texture cache is off in Auto. A chosen size counts.
- **Radeon, on Windows** — No rays into structures that are not built yet, and at most eight shaders at once before play.
- **Radeon, on Linux** — The fix for the very low frame rate turns itself on where `radv_wait_for_vm_map_updates=true` is set, as the Linux launcher does.
- **Intel** — The graphics of the Core Ultra 300 get the care the Arc B series has. All the shaders are prepared again once, on Windows.
- **DLSS 5** — It stays on after a lost card if the report shows that the card stopped at something else.
- **What the game tells** — F1 and F2 name VSync where it holds NVIDIA's frame generation back, F3 says when frame generation rests because of another window, and a notice says when a session is slower because the card was lost.
- **Controls** — The mouse comes back after an overlay took it. Left Shift and left Ctrl lean a motorbike. A DualSense's fine vibration is no longer told to stop when a trigger or the light changes.
- **Languages** — The whole F1 menu is in all twelve. In eight of them a good part was in English. No native speaker has gone over the new texts.
- **Shaders without the game** — `suspect-native.exe run <game> --prepare` makes them and ends.

### Launcher

- **Prepare shaders now** — On Windows, for Suspect Native too, without opening the game. It can be stopped, and can turn the PC off when it ends.
- **Keys** — On Windows, 69 actions of Suspect Native in **Settings → Controls**, with swaps and Undo.
- **Shaders known from Suspect Classic** — Suspect Native starts with the list that Classic gathered on the same PC.
- **Ray-traced sun shadows** — Suspect Native's can be set above Low.
- **Support the project** — The button opens Buy Me a Coffee. Ko-fi is gone.
- **Frame generation and VSync** — The notice of how many real frames the screen leaves is there at 2x and on RTX 40 cards too.
- **Advice** — A GTX 16 is sent to Suspect Native before Suspect Classic is downloaded, and only who has Resizable BAR off is sent to the BIOS. Diagnostics no longer sends a Suspect Native player to Suspect Classic's options.
- **Two graphics cards** — Suspect Native's options should go by the card it draws with, and its PS5 Pro profile is there on any card that traces rays with it.
- **Downloads and updates** — A download goes on from where it was after a drop, and Cancel is heard at once. Updating the engine leaves the launcher's own update in sight.
- **Messages and reports** — Errors of saved games, copies and updates are whole in the player's language. The report says where Suspect Native stopped.
- **Benchmarks** — VIrage 1.1.2. PortWatch Series X now asks for ray-traced shadows on Low. Earlier results cannot be compared with the new ones, and VIrage has to be downloaded again.
- **Linux** — It installs and starts Suspect Native through Proton, on Radeon and Intel cards too. Saved games go from one engine to the other, and reports leave out what others write online. Not tried on Linux.

### Known problems and not tried

- With DLSS or FSR, power lines far away can look frayed or have gaps.
- With ray-traced shadows of lamps at Ultra, a lit wall can show white and black dots, and the edge of the shadow in steps. 3.2.2 does the same.
- The other known problems of 3.2.1 stay, except the 5 FPS on Linux with a Radeon, which should be gone with our launcher.
- Not tried by us: Radeon, Intel, RTX 40 and 50, and Linux.

## v3.2.2
The launcher and Suspect Native. Suspect Classic stays at 3.2.1, the same file.

- **Radeon, on Windows** — Suspect Native 3.2.1 could close as it started, with AMD's driver timeout warning. The change that we think causes it is undone on Radeon cards. Not tried on one.

## v3.2.1

A version of fixes: the launcher, Suspect Native and Suspect Classic ([credits](docs/v3.2.1/release/notes.md#credits)).

### Suspect Native

- **MVFG** — With the camera looking back while driving, a light strip of asphalt flickered under your car. Fixed in our tests; not seen in the game yet.
- **Frame generation with few FPS** — F1 warns when it works from fewer than 20 real FPS, which is when the generated pictures come out broken.
- **Finer hair with DLSS** — A new switch in F1 > Picture, on by default. Off, hair looks as it did before 3.2.0.
- **Intel Arc, on Windows** — The lamps light the whole screen and not only its left part: confirmed by a tester with an Arc B580, who now gets in and plays. Several fixes for the game closing when the world loads, for the B series. With ray tracing off, a fix for reflections in the water that came out in blocks, not seen on an Arc yet. All the shaders are prepared again once.
- **Radeon, on Windows** — Fixes, not confirmed, for the freeze after a few minutes on RX 7000, the flashes in the lights of cars and, on RX 6000, the coloured stripes in the rain. On RX 7000, power lines far away can look thinner or have gaps. A part of the shaders is made again.
- **Radeon, on Linux** — On RX 7000 and later, glass and signs should no longer flicker in green and red. Those cards prepare all the shaders once more.
- **Ray Reconstruction on NVIDIA** — With a mirror in view, the card's memory kept filling up. Fixed; no tester has tried it.
- **RAM→VRAM texture cache** — Its queue grew without end. Fixed.
- **With ray tracing off** — At night there should no longer be frames in which the light went away. Not confirmed.
- **At the start** — A mod that changes the game's controller code no longer keeps the game from starting. If another program has the file of the compiled shaders open, Suspect Native reads it all the same, where it used to make them all again.

### Suspect Classic

- **MVFG** — The same fix under your car. Nothing else changes, and its shaders are not made again.

### Launcher

- **Saved games** — They go both ways between Suspect Classic and Suspect Native, with a warning if newer ones would be replaced.
- **MFG Unlocker** — On a PC with two graphics cards it goes by the one the game runs on.
- **Reset all** — In Suspect Native's options, if something fails halfway, the copies that **Undo** uses are not left mixed.
- **Benchmarks** — VIrage 1.0.1, with PortWatch's profiles for Series X (4K, ray-traced shadows on Ultra) and Series S (1080p, on Low), of about 24 minutes each. Series X results made with 1.0.0 cannot be compared with the new ones. VIrage has to be downloaded again.

### Known problems and not tried

- With MVFG, in both engines, a light strip can still show under other cars while they move, and signs very close to you can come out broken.
- On Intel Arc, with Suspect Native: few FPS (about 25 at 1080p on a B580, in the only measurement), wrong light with ray tracing on, and areas that are too bright at sunset.
- On Linux, Suspect Native runs at about 5 FPS on Radeon cards, and on NVIDIA cards it can stop the card and it stutters.
- The other known problems of 3.2.0 stay.
- Not tried: Intel Arc of the A series, and what was not tried in 3.2.0, except Linux.

## v3.2.0

The launcher and Suspect Native. Suspect Classic stays at 3.1.0, the same file. Suspect Native is now based on a later version of the project it comes from ([credits](README.md#license-and-notices)).

### Suspect Native

- **Blue dots on Radeon RX 9000** — The dots in fog, mostly on distant trees and houses, are taken out of the traced picture before they spread. Gone on a tester's RX 9070 XT.
- **Breaking glass on RTX 50** — A crash or a broken window could stop the card. The effect that does it is left out on those cards. Two RTX 5080 played about 20 minutes each without it. A car's windshield may look different.
- **MVFG** — Frame generation that comes built in: 2x to 6x on any card, with no extra files. Experimental: edges and thin things can blur or flicker, and the higher the number, the more of the card's time it takes. It is chosen by name in F1 > Picture > **Frame gen type**. If your settings already named MVFG, Suspect Native now uses it.
- **Intel XeSS** — Frame generation at 2x on any card, and up to 4x on Intel's (not tried on one). Intel's files are downloaded only when you ask for them.
- **FSR in place of DLSS** — If DLSS frame generation is chosen on a card that does not have it, FSR makes the frames, at 2x, and Frame Warp is paused. If AMD's files are missing, F1 offers to download them.
- **RTX 20 and 30** — DLSS frame generation with your own MFG Unlocker, chosen in the launcher. Suspect neither includes nor downloads it.
- **RTX 40** — With 3x or more chosen at the start and VSync off, the unlock built into Suspect Native, which comes from Darner, should come on by itself, unless you already have another unlocker as a mod. It is not NVIDIA's official way.
- **F1 says more about frame generation** — Which generator works, which file is missing and, with DLSS frame generation and VSync on, when the number chosen leaves fewer than 30 real frames per second.
- **DLSS frame generation turned on while playing** — On an RTX 40 or 50 the engine did not find the launcher's copy of NVIDIA's file, and every generated frame could be refused until a restart. It now looks in that folder. Not tried on such a card.
- **Frame limit** — 60 frames per second while none is chosen, instead of 30. A chosen one stays.
- **VSync with generated frames** — With MVFG, FSR or XeSS the picture tore although Sync interval was 1 or more. It should no longer. Not seen on a screen yet.
- **FSR** — The line of figures (F4) names the version that makes the picture. It gets the game's own reactive and transparency masks, and on AMD and Intel cards a picture without invalid values. Not seen in the game yet.
- **Shadows and ground** — The sun's shadows in rooms are worked out for every pixel, half-rough ground has no grain that stands still, and with Distant RT shadows off the sun's shadows reach further. Not seen in the game yet.
- **Names in F1** — "Tearing (no VSync)" is now "Allow tearing (VSync off)", and Ray Reconstruction says that it costs a lot of frame rate on RTX 20 and 30.
- **Sound and controls** — Mute in the background, aiming with the gyro while the left trigger is held (DualSense and DualShock 4, off; the Steam Controller of 2026, on, with its dongle, Steam closed and `SDL3.dll`), an adaptive speed limiter for the DualSense, gunfire in the triggers of Xbox controllers, and gradual gas on the keyboard.
- **The trunk's menu is on U** — With keyboard and mouse. On R it also kicked the car. A key file of your own is changed too, unless it already uses U.
- **RAM→VRAM texture cache** — Textures that do not fit on the card are kept in the PC's memory. On by default, up to a quarter of the memory and 16 GB at the most. In F1 > Memory.
- **Cameras** — A field of view for first and third person, on foot and in vehicles.
- **More in F1** — Photos from the phone as JPG, **Steady indirect light** (NVIDIA only, off, costs frame rate), **Fast Simulation (Experimental)** (off, not measured), how far cars keep their detail, a 3:2 picture with Series X, Nintendo button pictures, and one half of the processor for a Ryzen 9 with 12 or 16 cores. **Ctrl+F12** saves a ZIP for a defect of the picture.
- **Mods' loader** — An `xinput1_4.dll` beside `suspect-native.exe` should now load, and a start without mods leaves it out.
- **JF PC Native Controls** — Suspect Native should now work with this mod, which its author distributes. Not included, and not tried with it in the game yet.
- **Reset all and Auto-detect** — F1's **Reset all to play defaults** keeps a copy first, which the launcher puts back (not the controls), and gives the upscaler back to its default, where it used to turn DLSS and FSR off. **Auto-detect: run again** goes by the screen the game is on and by its shape, and chooses Series X at up to 2560x1440 on Radeon cards with 9 GB or more.
- **At the start** — If files of the game are missing or have another name, it says which ones and asks whether to go on.
- **Corrections from other ports, not seen in the game yet** ([credits](docs/v3.2.0/release/notes.md#credits)) — With ray tracing at Low, cars and people missing from reflections and shadows in a full street; trees that vanished at a distance with their quality at the two highest levels; light with wrong colours after a graphics option is changed in play; jumps in brightness; textures that showed another one's picture; flicker in lamps' shadows, fog, skin and water; small bright squares in reflections on rough ground; and power cables that frayed with an upscaler. On Radeon cards, weapons with a painted pattern that came out gray and rows of blue and purple lights in the rain.
- **Not used in the game yet** — The fields of view for third person and for first person in vehicles, the phone's photos, the trunk's new key, `xinput1_4.dll` and Ctrl+F12.
- **Changes of the picture not seen in the game yet** — The HUD at 3840x2160 with frame generation, the shadow of moving cars with FSR frame generation, reflections at 3840x2160 with Ray Reconstruction, rooms, dark places and the sun's shadows with ray tracing off (**Light estimate by probes** is new and on by default), hair with DLSS, mirrors with global illumination on Ultra, narrow glass, water, and the sun's flare with sharpening.

### Launcher

- **Mods** — Several at once, one after another, with a summary at the end. ZIP, 7z and rar without unpacking them. The row of a mod that did not load says which file it needs, that it does not fit, or that Windows blocked it.
- **Keys and controls in SUSPECT NATIVE** — In Mods: leave F1 to F4 to your mods, and the menu then opens with F10; or stop F10 from opening it, and use F1. The keyboard and mouse can be left to another program. It applies from the next start.
- **Smaller text in the launcher** — Text and buttons were too big. They are smaller now, and a larger window shows more settings instead of enlarging everything.
- **Shaders before the game opens** — A start of Suspect Native from Steam or from a shortcut opens the launcher when there are shaders to make, shows the progress and why they are made, and then opens the game. Beside **Play now** it says that the game may stop for some seconds the first time it shows something, and when the rest is made. It also says when the disk has too little room.
- **Suspect Native's options** — **Reset all** with **Undo**, and Series S or Series X in one press.
- **Storage** — The folder chosen for the caches serves Suspect Native too, and its cache is measured, cleared and moved there. One already made stays in use until the folder is chosen again.
- **AMD's FSR files** — On AMD and Intel cards it says if Suspect Native does not have them, and downloads them when asked.
- **Reports** — They count Suspect Native's long frames as hitches. A comparison of two sessions begins with the FPS in the open world, without the menus.
- **Frame generation** — **Graphics → Advanced** has Intel XeSS and MVFG for Suspect Native, whatever your card, and says how many frames the number you choose really gives on it. **DLSS and FSR files** gets Intel's files too.
- **Support the project** — A button at the top of the window opens our Ko-fi page. It takes the place of the Patreon link, in the Linux launcher too.
- **When an antivirus blocks Suspect Native** — A start that Windows stops with error 225 or 226 says that the antivirus blocked `suspect-native.exe` and what to check. The error itself stays under the details.
- **Names** — The launcher's texts no longer name the game, its maker or its places. The add-on is called City Pack there.

### Known problems and not tried

- On an RTX 50, a car's windshield may look odd. It comes from the effect left out so that the game does not close.
- On an RX 9070 XT, a tester saw light flicker on the glass of some cars, and shadows under cars that sometimes disappear.
- On Intel Arc cards, Suspect Native may close when the world loads. This version does not fix it.
- In Suspect Native at 3840x2160, the HUD can flicker or show double if frame generation is turned on while playing. Restart the game once.
- Until all the shaders are made, the game may stop for some seconds the first time it shows something.
- After a start from Steam in which the launcher opened, Steam shows the game as running until the launcher is closed.
- The other known problems of 3.1.1 stay.
- Not tried: RTX 40 and 50, XeSS on AMD and Intel cards, an MFG Unlocker on RTX 20 and 30, the new options for controllers, Linux.

## v3.1.1

The launcher and Suspect Native. Suspect Classic stays at 3.1.0, the same file.

### Suspect Native

- **Sun shadows** — With **Ray-traced sun shadows** above low, 3.1.0 showed rows of squares without sunlight on the ground, walls and trees. Fixed. Reported by players.
- **Lamps' shadows** — With **Ray-traced local shadows** above low, lamps cast no shadow and shone through walls. Fixed. Reported by a player.
- **Ultrawide screens** — The HUD, the menus, the map and the marks in the world use the whole width of the picture on 21:9 and 32:9, and take its shape on 16:10 and 4:3 too. The map's cursor and the menus' pointer are where the mouse is. F1 > Picture has **Ultrawide compatibility**, to turn it off, and **Ultrawide UI scale**.
- **A picture of the screen's shape** — With no resolution chosen, a 21:9, 32:9 or 16:10 screen gets one of its own shape by itself. Not with Series S settings, which every card with 8 GB or less starts with, and not where an earlier version has already saved a 16:9 one: choose yours once in F1 > Picture.
- **Resolutions** — 3840x1200 and 3840x1080 are new in F1 and in the launcher, and 5120x2160 in the launcher. F1's **Presets** set a 16:9 one: choose yours again afterwards.
- **Blue dots on Radeon RX 9000** — The grid over fog, sky and dark places is hidden by itself on those cards. The cause is not known.
- **Textures** — 3.1.0 could move all of them at once by itself after Windows had taken memory from the card, which could cause a pause. 3.1.1 no longer does so by itself.
- **Error at the start** — "no low addresses are to be had": the game now takes those addresses before anything else, which should avoid it.

### Launcher

- **Updates** — With 3.1.0 installed it could offer to "update" Suspect Native to 3.0.1. It no longer offers a version earlier than the one you have.
- **Reports** — The ZIP of **Diagnostics** has Suspect Native's log and settings too, and **Problems in the last log** reads its log as well. The ZIP has the last three runs of each engine, and leaves out what online play writes in the log: chat, players' names, room codes and addresses. So does the ZIP that F1 makes in Suspect Native.
- **Antivirus** — The first start of Suspect Native, and the first after an update, says on the screen that it makes its own program on your PC, that it is not signed and that an antivirus may warn about it. The guide and the FAQ explain what to do.
- **The notice that the output exceeds your desktop** — It goes by the monitor chosen for the game.
- **Ray tracing on the card, in Suspect Classic** — Its explanation says that, with it off, interiors can look washed out.

### Known problems and not tried

- On Intel Arc cards, Suspect Native may close when the world loads. There is no fix yet.
- In Suspect Native at 3840x2160, the HUD can flicker or show double with frame generation. Another resolution avoids it.
- The other known problems of 3.1.0 stay, except the blue dots.
- Not tried: a real ultrawide screen; a Radeon RX 9000; a PC that had the error at the start; Linux.

## v3.1.0

The launcher, Suspect Classic and Suspect Native.

### Launcher

- **Suspect Native's options in the launcher** — With Suspect Native chosen, the Graphics, Display, NVIDIA and Performance pages show and change its options, in the launcher's thirteen languages. Nothing changes by itself.
- **PS5 Pro profile for Suspect Native** — One button: DLSS Balanced (FSR without DLSS), 2x frame generation, ray tracing, high shadows and reflections, and the Series X picture. It has no RT Ultra and no hair shadows. It asks first and keeps a copy of your options. With 8 GB and a 4K output, turn frame generation off afterwards (see Known problems).
- **VIrage in Benchmarks** — [VIrage](https://github.com/VIrage-bench/VIrage), an open benchmark made by another project (GPL-3.0-or-later), for both engines: a quick test, the reference one of seven passes, and the same seven for PortWatch. It is downloaded when you ask for it and is not inside the launcher. It needs the engine at 3.1.0.
- **Suspect Boost** — Off by default. Before the game it closes the programs you tick, to free RAM and graphics memory, and can open them again afterwards. Smart acts only when memory is short; Custom always closes what you tick. It closes them as their X does: one that asks whether to save stays open, but one that does not ask loses what was unsaved. It never closes Windows, the antivirus or other protected programs.
- **First page** — It says Suspect, not the game's name.

### Suspect Native

- **More settings** — In F1: your own key to open the menu, a frame limit while another window is in front, and the monitor the game opens on. Fog and smoke filter and Water reflections filter, both off until you turn them on.
- **DLSS model on RTX 20 and 30** — Model K in Quality and Balanced, if you have not chosen one.
- **Textures** — With DLSS or FSR they are read at the detail the game asks for: leaves, buildings and the ground come out sharper than in 3.0.1. Gratings and cloth may shimmer a little in motion. On cards with 8 GB at 3840x2160 surfaces are read one level less fine, to spare memory. For the full detail, choose Auto (DLSS) in F1 > Picture > Texture LOD bias and restart the game.
- **Card memory** — Textures that are no longer seen have a limit and do not fill the card.
- **Pauses** — Fewer pauses when you go back to places you have already been. New places may still have them. Trees and other things that begin to fade no longer vanish for a few frames. On auto, frame pacing gets to your PC's rate within seconds.
- **Shadows and light** — With ray-traced sun shadows above low, trees cast the shadow of their leaves and not of whole squares. Fixes for lamps' ray-traced shadows, dark squares in sunlight, leaves at night and pictures more than 4096 pixels wide.
- **Frame generation** — F1 says how it stands and why there is none. With FSR, the car's shadow is no longer drawn twice on the road. Checked with FSR 2x at 1080p on an RTX 3070.
- **Crashes** — Fixed: shortly after a teleport, with some shadow options raised, and several that Suspect Classic already guarded against (add-on cars, very full scenes, interiors, menus and more). The mouse works again after you come back to the game, and Windows' Sticky Keys question no longer opens over it.

### Suspect Classic

- **Frame generation** — With Auto (VRR) it no longer stays at 1x. A generation that is refused no longer holds the frame rate at half. MVFG no longer stops the game for about two seconds the first time it is turned on. The menu says when no generated frame is being shown, when the card gives less than asked, and why your MFG Unlocker was not loaded. Only MVFG and FSR have been checked, in Classic on an RTX 3070.
- **Weather** — A fix for the game's clock being taken for stopped (reported by a player; not yet seen working in the game).

### Known problems and not tried

- Suspect Classic stutters when driving very fast, the same as in 3.0.0.
- In Suspect Native, some Radeon RX 9000 cards can show a grid of blue dots over sky, fog and dark places, as in 3.0.1.
- In Suspect Native, FSR frame generation at 4K on a card with 8 GB lowers the frame rate a lot, and the game takes a while to recover once it is off. At 1080p it works well.
- In Suspect Native, VIrage with its own settings can give figures well below what you see while playing. It comes from how the benchmark measures.
- Not tried: DLSS frame generation (RTX 40 and 50); Radeon and Intel cards; Suspect Boost in a real game session; Linux.

## v3.0.1

The launcher and Suspect Native. Suspect Classic stays at 3.0.0, the same file.

- **Add-ons with Suspect Native** — The launcher now tells it which add-ons you have. In 3.0.0 it looked for them and only told Suspect Classic, so the game never got Ultimate Edition or City Pack as yours with Native. One whose own package is in the game folder is on by itself, and one turned on for Classic is on for Native too. What was turned on in Native's F1 menu is kept and added to.
- **Switches in the launcher** — With Suspect Native in use, **Settings → Additional content** has a switch for each add-on. It needs no Suspect Classic on the PC.
- **Saved games between engines** — **Library → Saved games** is now of the engine in use, and brings those of the other one: from Classic to Native and from Native to Classic, whenever you want. The ones it replaces are copied first, and each engine keeps the game's own settings. In 3.0.0 it was only from Classic to Native, and only while Native had none.
- **Copies of Native's saved games** — One each time you finish playing with Suspect Native, as with Classic, with the same ways to go back, make your own, import and start over.
- **Vibration of Xbox controllers with Suspect Native** — A car's engine no longer keeps the controller shaking at full strength, and the triggers rest while the map is open.
- **Discord with Suspect Native** — Your profile shows that you are playing Suspect, as with Classic, without PowerShell. **Settings → Show on Discord** turns it off.
- **Number boxes** — The unit no longer covers the number in the settings.
- **Launcher and Native go together** — Launcher 3.0.1 starts Suspect Native 3.0.1 or later, and Native 3.0.1 asks for that launcher. Update the launcher first.

## v3.0.0

One launcher with two engines, and the player chooses between them. No frame rate was measured for this version, with either engine. Suspect Native has code for NVIDIA, AMD and Intel cards. Suspect Native is a modified version of another free project (GPL-3.0-or-later), named in [the credits](README.md#license-and-notices).

- **Two engines** — **SUSPECT NATIVE** and **SUSPECT CLASSIC**, in one launcher. Each one keeps its own files, caches, settings and saved games.
- **Suspect Native** — Its version is 3.0.0. It has Suspect's name, icon, look and texts. The launcher installs it and updates it on its own, apart from the launcher and from Classic. Its source is in the release as `Suspect-Native-3.0.0-source.zip`.
- **Suspect Classic** — The engine of the versions before 3.0.0, still for NVIDIA cards only. It is the engine of [v2.4.0](#v240) with the name Classic in the window's title, in the header of F10 and in the description of its file, and two memory fixes. A streamed texture whose growth was refused asks next for every level down to the one it shows. On cards with a memory budget under 10 GB, the last empty spare heap of buffers is given back too.
- **Engine selector** — On the first page and in **Library → Versions**. The launcher remembers the last engine used, and offers Classic when Native cannot start.
- **Cards for Native** — NVIDIA, AMD and Intel cards that have Direct3D 12 feature level 12_0, Shader Model 6.6, resource binding tier 3, tiled resources tier 2, mesh shaders and enhanced barriers. Resizable BAR is not required.
- **Checks of the card** — Each engine has its own, asked of the card itself, in place of one check for NVIDIA cards. Classic stays for NVIDIA cards only.
- **The session** — With Native, the launcher follows the game's own process for the whole session, until the game is closed.
- **First start of Native** — It prepares the game's programs from the player's own game files. That is long, and it may go on in the second start. In the only series measured, with a Ryzen 5 5600X and an RTX 3070, the first start took about 12.5 minutes and the second about 13 more, after we had stopped the background compiling. With nothing left to do, the next ones took 7 to 9 seconds.
- **Saved games** — Each engine has its own. Classic's can be copied to Native while Native has none, so the copy never writes over anything.
- **Native's work after the game** — Native goes on making pipelines after its game is closed. A start of Classic stops that work first, and what is made is kept.
- **No mods in the launcher** — The menu on Insert (SUSPECT Menu, which is VISE), Spotify Radio, VI Emotes and Kerosene are out of the launcher. It no longer has them inside, downloads them or links to them, because they gave trouble with antivirus programs. We have not measured whether there are fewer alerts without them. They stay in the engines of 2.x that already have them, and do not come with the 3.0.0 engine. [If you used them](docs/INSTALLATION.md#if-you-had-the-mods-of-the-2x-launcher).
- **Your own mods** — One folder, `mods`, for both engines, and updates do not touch it. Drop a ZIP, a folder, an `.asi` or a `.dll` on the launcher to add a mod. Each mod has a switch, taking one out moves it to the `backups` folder, and **Mods** says whether it loaded in the last session. [How to add mods](docs/INSTALLATION.md#mods).
- **Mods in an engine's own folder** — An update used to leave them behind in the folder of the earlier version. **Mods** offers to bring them to the common folder. When an engine is deleted, the mods in it are kept in `backups`.
- **Updating** — From 2.3.0 or 2.4.0, your versions, settings, saved games, own mods, caches and session history stay.
- **Name** — The project is called Suspect. "VIctory Suspect" and "NVIDIA Edition" are retired.
- **Data folder** — `%LOCALAPPDATA%\Suspect`. The launcher renames `%LOCALAPPDATA%\VIctorySuspect` to it once, without copying anything, when no other launcher and no game is open. `SUSPECT_HOME` names another folder; `VICTORY_SUSPECT_HOME` still works, and `SUSPECT_HOME` wins when both are set.
- **Data folder of your choice** — In a new installation, while nothing is in the data folder yet, the first page has **Change…** to keep the engines, shader caches and saved games in another folder. The choice is noted in `%LOCALAPPDATA%\Suspect\home.txt`, which is read after `SUSPECT_HOME`. Nothing that exists is moved. [How it works](docs/INSTALLATION.md#choose-the-data-folder).
- **DLSS 5 on RTX 20, 30 and 40** — The launcher prepares the openNR build of the DLSS 5 file on the player's PC, from NVIDIA's model and a small file of differences that come with the Classic engine. It chooses it once on those cards, unless the player chose before. DLSS 5 is still off by default, and is now in **Graphics** in the launcher. It needs the NVIDIA driver 610.88 or newer. We have not tried it in the game in this version.
- **NVIDIA's files for Native** — With an NVIDIA card and a version of Classic installed, the launcher gives Native its files by itself: DLSS, Ray Reconstruction, frame generation, Streamline and the DLSS 5 file for the card. They stay when Classic is deleted.
- **Ray Reconstruction** — It is on by default in new installations with an RTX card: in Classic, and in Native when Classic's files were there before its first start. Settings that already exist do not change.
- **PC keys** — In new installations of Classic, Space jumps, Shift runs, Ctrl crouches, R reloads, and W and S accelerate and brake. They are made for the game's own controls on **Default**. Who already plays keeps their keys and is offered these once. **Restore keys** goes back to them. The first page has **Auto / Keyboard and mouse / Controller** for both engines. Not tried by us while playing yet.
- **Programs** — `Suspect-Launcher.exe`, `suspect-classic.exe` and `suspect-native.exe`. The engines of 2.x that are already installed keep their own names (`victory-suspect.exe`).
- **Files of the release** — `Suspect-Launcher.exe`, `Suspect-Classic-3.0.0.zip`, `Suspect-Native-3.0.0.exe` and `Suspect-v3.0.0-source.zip`. `VIctory-Suspect-Launcher.exe` is the same launcher under its earlier name: it is the file that the launchers of 2.x download to update themselves, and the one that replaces an earlier launcher by hand.
- **NVIDIA driver profile** — The driver knows the game by its file name, so Classic's profile has to be set again once. The launcher asks for it, and Windows asks for administrator permission. A new profile is called "Suspect (shader heap)"; one that was already there as "VIctory Suspect (shader heap)" keeps its name.
- **Unsigned programs** — The launcher and the engines are not signed. SmartScreen or an antivirus may warn about them.

Everything of [v2.4.0](#v240) is in Suspect Classic.

**Credits** — This version has work of Darner, Hustler, Polka, Larp More Better and their contributors. [The launcher's NOTICE.md](launcher/NOTICE.md) and [the engine's](engine/NOTICE.md) name each part.

Update the launcher, then use **Library → Versions** to install the **v3.0.0** engine for Suspect Classic and check that it says **In use**, or install Suspect Native, or both. Keep your data folder and saves.

[What is new and what is not confirmed](docs/v3.0.0/release/notes.md) · [What the new names change for you](docs/v3.0.0/release/notes.md#new-names-what-changes-for-you) · [Español](docs/v3.0.0/release/notas.md)

## v2.4.0

Measured on a PC with a Ryzen 5 5600X and an RTX 3070 with 8 GB, at 1080p with DLSS Balanced and ray tracing on: our test route gave 27.5 FPS with this engine and 25.5 with that of 2.3.0, one run of each, with Beer RR running in this one. In nine still views the picture is right.

- **Frame rate on processors of 6 cores and 12 threads** — The picture is now recorded with six threads, not five. With this one change on the 2.3.0 engine, the frame rate on the PC above went from 24.9 to 27.3 FPS and the slowest frame in a hundred from 66 to 55 ms, with the same picture in ten still views. Processors with fewer than 12 threads and those with P and E cores stay as they were. `SUSPECT_SUBRENDER_WORKERS=5` goes back.
- **Beer RR on 8 and 10 GB cards** — It stayed off, because the game's textures share memory there and Beer RR refuses those. The ones it needs now have memory of their own, up to 384 MB. `SUSPECT_RR_RAW_SHARED_POOL=0` goes back.
- **Beer RR on 12 and 16 GB cards** — It could stop working when memory ran short and the textures began to share. It now keeps its own.
- **Presets** — PS5 Pro, High-End PC and, from 10 GB, Best picture have Beer RR on. On 8 and 10 GB cards you can now see it without having turned it on. Turn it off in **F10 → NVIDIA and upscaling**.
- **6 GB cards** — Beer RR stays off by itself.
- **Frame generation** — Where Auto used AMD FSR (RTX 20 and 30, or GPU scheduling off), it now uses MVFG, which is built into the engine, with 2x to 6x. A saved 3x or more now takes effect, except with VSync at 60 Hz or below. With MVFG, the generated pictures still trail beside the car when you drive fast. `SUSPECT_FRAME_GENERATOR=fsr` goes back.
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
Restores the missing open-world rain. Enable it through the launcher (Settings > Game) or instantly via F10.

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
