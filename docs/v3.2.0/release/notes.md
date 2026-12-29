## v3.2.0 · More ways to generate frames in Suspect Native, and an easier Mods page

An update of the launcher and of Suspect Native. **Suspect Classic does not change**: it stays at 3.1.0, and you do not download it again.

### Frame generation in Suspect Native

- **MVFG, built in** — It makes 2x to 6x on any card, with no extra files. It is experimental: edges and thin things can blur or flicker, and the higher the number, the more of the card's time it takes. At 4K your real frame rate can drop. Choose it in **F1 > Picture > Frame gen type**; it is never chosen by itself. It needs DLSS or FSR as the upscaler.
- **If you had MVFG chosen** — Until now Suspect Native paid no attention to that choice. Now it uses it. To go back, choose DLSS or FSR in **F1 > Picture > Frame gen type**.
- **FSR in place of DLSS** — If DLSS frame generation is chosen on a card that does not have it, FSR now makes the frames, at 2x, and Frame Warp is paused. If AMD's files are missing, F1 offers to download them.
- **Intel XeSS** — Frame generation at 2x on any card, and up to 4x on Intel's, where we have not tried it. It needs Intel's files, which are downloaded only when you ask for them, in the launcher or in F1. XeSS as an upscaler is not in Native.
- **RTX 20 and 30** — You have FSR and XeSS at 2x, MVFG up to 6x, or DLSS with your own MFG Unlocker, which you choose in the launcher. That file is not in Suspect, and Suspect does not download it. This last way needs NVIDIA's files, GPU scheduling on in Windows and Frame Warp off.
- **RTX 40** — If 3x or more is chosen when the game starts, the unlock built into Suspect Native, which comes from Darner, should come on by itself. It is not NVIDIA's official way. It does not do so with VSync on, or if you already have another unlocker as a mod.
- **F1 tells you more** — Which generator is working and which file is missing. With DLSS frame generation and VSync on, also when the number you chose leaves fewer than 30 real frames per second on your screen.
- **Turning on DLSS frame generation while you play** — On an RTX 40 or 50, Suspect Native did not find NVIDIA's file, and every generated frame could be refused until you restarted the game. It now looks for it where the launcher keeps it.

### Also new in Suspect Native

- **Blue dots on Radeon RX 9000** — The blue dots in fog, mostly on distant trees and houses, are now taken out before they spread. They are gone on a tester's RX 9070 XT. If you still see them, tell us which card you have.
- **Breaking glass on RTX 50** — A crash or a broken window could stop the card and close the game. Suspect Native now leaves out the effect that does it. Two testers with an RTX 5080 played about 20 minutes each without it closing. A car's windshield may look different.
- **60 frames per second by default** — If you never chose a limit, the game now goes up to 60 instead of 30. If you chose one, it stays. To go back, set **Frame rate cap** to 30 in F1 or in the launcher.
- **Clearer VSync** — **Tearing (no VSync)** is now called **Allow tearing (VSync off)**. It works as before: turn it off if you want VSync.
- **VSync with frame generation** — With MVFG, FSR or XeSS making frames, the picture could tear even with VSync on (**Sync interval** at 1 or more). It should no longer do so. We have not seen it on a screen with G-SYNC or FreeSync.
- **Which FSR you have** — The line of figures (F4) says the version that makes the picture, for example FSR 4.1.2.
- **Sound** — **Mute in the background** silences the game while another window is in front. Off by default.
- **Gyro aiming** — While you hold the left trigger, the camera turns with the controller. On a DualSense or a DualShock 4 it is off by default. On a Steam Controller of 2026 it is on, and so is its fine vibration. That one needs its wireless dongle, Steam closed, and the file `SDL3.dll`, which Suspect does not include, beside `suspect-native.exe`.
- **Triggers** — An **Adaptive speed limiter** for the DualSense, and **Gunfire feedback** for Xbox controllers. Both are off by default.
- **Keyboard** — **Gradual gas on keyboard**: the car takes the gas little by little instead of all at once. Off by default.
- **The trunk is on U** — With keyboard and mouse, the menu of a car's trunk opens with U and no longer with R, which also kicked the car. If you have a key file of your own, it is changed there too, unless you already use U for something else.
- **Cameras** — A field of view for each one: first and third person, on foot and in vehicles.
- **Photos from the phone** — F1 saves the ones you took in the game as JPG pictures on your PC.
- **RAM→VRAM texture cache** — Textures that do not fit on the card are kept in the PC's memory, so they come back without reading the disk. It is on by default and can use up to a quarter of your memory. Change it or turn it off in **F1 > Memory**.
- **Steady indirect light** — For dark places that flicker, on NVIDIA cards. It costs frame rate, and is off by default.
- **Fast Simulation (Experimental)** — Updates distant things less often, for when the processor is the limit. Off by default. It needs a restart of the game. We have not measured it.
- **Mods with a loader** — An `xinput1_4.dll` beside `suspect-native.exe` should now load. **Play once without mods** leaves it out.
- **JF PC Native Controls** — Suspect Native should now work with this mod. You get the mod from its author: Suspect does not include it.
- **Reset all, with a way back** — **Reset all to play defaults** in F1 first keeps a copy of your settings, and you undo it in the launcher's options. Your controls have no copy. It also gives the upscaler back to its default, DLSS or FSR; until now it turned it off.
- **Auto-detect** — **Auto-detect: run again** goes by the screen the game is on and by its shape. On Radeon cards with 9 GB or more it now chooses Series X, at up to 2560x1440.
- **Notices at the start** — If files of the game are missing or have another name, it says which ones and asks whether to go on.
- **And more in F1** — How far cars keep their detail, a 3:2 picture with Series X, Nintendo button pictures and, on a Ryzen 9 with 12 or 16 cores, keeping the game on one half of it. If the picture looks wrong, **Ctrl+F12** saves a ZIP with that picture and the log, which you can send us.

### What changes in the launcher

- **Smaller text in the launcher** — Text and buttons were too big. They are smaller now, and a larger window shows more settings instead of enlarging everything.
- **Several mods at once** — Drop them together: they go in one after another, and at the end you see which went in, which did not and why.
- **ZIP, 7z and rar** — You do not have to unpack them. Windows itself opens the 7z and the rar. If one is damaged or has a password, unpack it yourself and drop the folder.
- **Keys for your mods** — With Suspect Native, **Mods** lets you leave F1 to F4 to your mods, and the menu then opens with F10. Or you can stop F10 from opening it, and use F1. You can also leave the keyboard and mouse to another program. It applies from the next start.
- **Why a mod did not load** — It says which file it needs, that it does not fit this version, or that Windows blocked it.
- **Shaders before the game opens** — If you start Suspect Native from Steam or from a shortcut and there are shaders to make, the launcher opens and shows the progress. The game opens by itself afterwards. It also says why they are made: an update, or another card or driver.
- **Frame generation** — **Graphics → Advanced** has Intel XeSS and MVFG for Suspect Native, whatever your card, and says how many frames the number you choose really gives on it.
- **Suspect Native's options** — **Reset all**, with **Undo**, and Series S or Series X in one press.
- **Where the shaders are kept** — The folder you choose in Storage now serves Suspect Native too. If you already have shaders made, they stay where they are until you choose the folder again. Storage also measures, clears and moves them.
- **AMD's FSR files** — On AMD and Intel cards, the launcher tells you if Suspect Native does not have them, and downloads them when you ask.
- **Support the project** — A button at the top of the window opens our Ko-fi page. It takes the place of Patreon.
- **When an antivirus blocks Suspect Native** — The launcher now says so in plain words, and what to look at, instead of a Windows error.

Your saved games, settings and mods stay where they are.

### How to update

1. Update the launcher. It offers the update by itself, as before.
2. In **Library → Versions**, update Suspect Native to 3.2.0. With Suspect Classic there is nothing to do.
3. The first start of Suspect Native 3.2.0 takes longer: it prepares again what changed. Leave it open. While it does, it writes its own program on your PC, `suspect-native.exe` (`suspect-native.new` until it is finished). It is ours, but it is not signed: your antivirus may warn about it.

### Tested

On a PC with Windows 11, a Ryzen 5 5600X and an RTX 3070 with 8 GB, with Suspect Native 3.2.0:

- Updating from 3.1.1, with its shaders already made: the game opened in about two minutes, went through the whole VIrage test and closed with no errors. Apart from that, the launcher left test saves, settings and mods as they were.
- Frame generation in the game at 1080p: FSR and XeSS at 2x, and MVFG at 2x, 3x and 4x. With DLSS chosen, FSR took its place. Turning it on and off and changing it while playing gave no errors. They were short tests.
- Frame rate at 4K with DLSS Quality in VIrage: 20.5 FPS with 3.2.0 and 19.8 with 3.1.1, one run of each. Stutters are no better: 1.4 a minute against 0.5.

### Not confirmed

These changes are in 3.2.0, but we have not seen them in the game yet. Tell us how they look:

- The HUD at 3840x2160 with frame generation: it should stay still. Turn frame generation on and restart the game once.
- The shadow of a moving car with FSR frame generation: it should no longer break up. With the sun low, a very wide shadow may still show some blocks.
- Reflections at 3840x2160 with Ray Reconstruction: they should no longer break off along a line.
- With ray tracing off: rooms on AMD and Intel cards should no longer be dark beside white windows, and the sun's shadows should reach further. On any card, the light of dark places can look different too: it is **Light estimate by probes** in F1, and you can turn it off.
- Finer hair with DLSS.
- FSR as the upscaler: it now gets two masks of the game's own, which tell it what is see-through or moves by itself. On AMD and Intel cards it should also show fewer dots and blocks.
- The sun's shadows inside rooms: their soft edges should no longer show a weave or grain with DLSS.
- Wet or worn ground: it should no longer have a grain that stays still on the screen.
- The sun's shadows far away, if you turn off **Distant RT shadows**: they should reach further.
- With ray tracing at Low, cars and people should no longer go missing from reflections and shadows in a full street.
- Trees with their quality at the two highest levels: they should no longer vanish at a distance.
- The light after you change a graphics option while playing: it should no longer keep wrong colours.
- Jumps in brightness, textures that showed another one's picture, and flicker in lamps' shadows, fog, skin and water: there should be less of it.
- Small bright squares in the reflections on rough ground, and power cables that frayed with an upscaler.
- Mirrors with global illumination on Ultra, narrow panes of glass, water that blinked between calm and foam, and the sun's flare with sharpening on.
- The fields of view for third person and for first person in vehicles, the phone's photos, the trunk's new key, `xinput1_4.dll`, the mod JF PC Native Controls and Ctrl+F12.
- In the launcher, several mods at once and a start from Steam with shaders to make: only our automatic tests have tried them.

And what we cannot try, because we do not have the card or the screen:

- 3x or more on an RTX 40, and DLSS frame generation on RTX 40 and 50 in general.
- AMD Radeon: weapons with a painted pattern that came out gray, rows of blue and purple lights in the rain, and the choices of Auto-detect.
- XeSS on AMD and Intel cards. The 4x on Intel's comes from Intel's own documentation, not from a test.
- An MFG Unlocker of yours on RTX 20 and 30. DLSS as the upscaler may fail beside it.
- The new options for controllers.
- Everything that was already not confirmed in [3.1.1](https://github.com/DKSus17/Suspect/releases/tag/v3.1.1): a real ultrawide screen and Linux, among others.

We promise no performance gain.

### Known problems

- In Suspect Native, until all the shaders are made, the game may stop for some seconds the first time it shows something. With a new mod, some of its effects may be missing until the next start.
- After a start from Steam in which the launcher opened, Steam shows the game as running until you close the launcher.
- In Suspect Native with a 21:9 or 32:9 picture, the dark strip behind the map's tabs does not reach the sides. It is only how it looks.
- On an RTX 50, a car's windshield may look odd. It comes from the effect we leave out so that the game does not close.
- On an RX 9070 XT, a tester saw light flicker on the glass of some cars, and shadows under cars that sometimes disappear. We are looking into it.
- On Intel Arc cards, Suspect Native may close when the world loads. 3.2.0 does not fix it: we are trying another fix.
- In Suspect Native at 3840x2160, the HUD can flicker or show double if you turn frame generation on while playing. Restart the game once.
- In Suspect Native, FSR frame generation at 4K on a card with 8 GB lowers the frame rate a lot, and the game takes a while to recover once it is off. At 1080p it works well.
- In Suspect Native, VIrage with its own settings can give figures well below what you see while playing. It comes from how the benchmark measures; it does not happen while playing. We have not seen it in Classic.
- Suspect Classic stutters when driving very fast. 3.0.0 does the same.
- VIrage with Suspect Classic does not start if Suspect's data folder is inside a folder named mods, plugins or mfg.
- Series X takes a lot of memory. On our PC with 16 GB, the seven-pass test with Classic left Windows with almost no free memory: close other programs.
- Series X is not validated without a 4K screen.

### Credits

Suspect Native 3.2.0 is a modified version of [Darner](https://git.gtahub.st/TrustNo1/Darner) Native v2026.12.28.01 (GPL-3.0-or-later), by TrustNo1 and its contributors, and much of what is new comes from it. In it, and in what we added:

- **Frame generation** — MVFG, from [ps5-mvfg](https://github.com/Swordpdf/ps5-fgng) by Swordpdf, brought to the PC by Yve (Omnicrash). XeSS, from Vodka and MrEikka's jaxe. The moving shadows with FSR, from LarpCity and Amelo32's larp. The HUD at 4K, after lixonik's work for Vodka.
- **Picture** — Hair, from LarpSandwich Native by MochaMishu. Steady indirect light, by Beer. Mirrors, after larp-more-better and Tequila. Narrow glass, by YourDevil54 and ClemEsBot1. The water, by the PengVIn contributors. Trees, found by Mandy, and the light's cache, of PengVIn, both by way of WingVIn. Brightness, textures and the programs that wait for each other, by OreoFR for Mandy. Ray tracing at Low, by ka1qux (clancy-larp) and recompdev (Tequila). The sun's shadows in rooms, after Kosko4578, and the reflections on rough ground, by Kosko4578 (yotikz). Power cables, by underlight3d for Mandy, after WingVIn. Empty textures, by ClemEsBot1. Wet and worn ground, by Bionov (larp-more-better). What FSR gets of the game, after the PengVIn and Coroq contributors. The lamps' shadows and two marks of decals and rays, after the Coroq contributors. On Radeon cards, the painted weapons, by badswine for Victory Bogdy (ByBogdy), and the lights in the rain, by ka1qux (clancy-larp), who also found where the blue dots of RX 9000 cards are and what breaking glass does on RTX 50.
- **Playing** — Fast Simulation, by the PengVIn contributors. The Steam Controller, by SMT. The speed limiter, by StuartVoid and Chris346logo. Gunfire in the triggers, by gravel-owl and SkullboyNL. The phone's photos, after the Coroq contributors. Reset all and Auto-detect for the monitor's shape, by sikrohytv125. The shaders' folder, by rohKane.

All of them are GPL-3.0-licensed. The complete list is the `NOTICE.md` that comes with Suspect Native.

### Files

| | SHA-256 |
| --- | --- |
| `Suspect-Launcher.exe` | `b224e7e71df8a49353fb61bb58d09c5a5b259cc2093f217a1035560f4c0b6755` |
| `Suspect-Classic-3.1.0.zip` (the same as in 3.1.0) | `d73799c38733a78cdb1904029cbab50679db32313f56635da717a8e3b1265e13` |
| `Suspect-Native-3.2.0.exe` | `3b566c05e225ca0a5ada2d522c352c2d040990ef96137e946d10685195f7faf6` |

The others are in `SHA256SUMS.txt`.

Everything else is as in the notes of [3.1.1](https://github.com/DKSus17/Suspect/releases/tag/v3.1.1), [3.1.0](https://github.com/DKSus17/Suspect/releases/tag/v3.1.0) and [3.0.0](https://github.com/DKSus17/Suspect/releases/tag/v3.0.0), with their credits.
