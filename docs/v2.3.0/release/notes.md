## v2.3.0 · Frame generation, broken lighting and settings from other launchers

Here is everything that changes since 2.2.1. The changes pass their automatic tests. What has a ✔ we have also seen in the game, on an RTX 3070 with 8 GB. The rest is done, but still has to be seen in play: if something looks wrong, tell us.

### Picture

- **Broken lighting on processors with 8 cores or more** ✔ — The engine records the lighting in several parts at the same time on these PCs, and the parts could write over each other's data. A player sent us a picture with blocks and wrong light. Each part now has its own data and waits for the one it needs. We made our PC work as one of 8 cores, and the picture is right by day and at night. It was in one place of the map: if you still see wrong light, use the variable `SUSPECT_LIGHTING_SPLIT` with the value `0` and tell us.
- **Borderless on ultrawide screens** — A 16:9 picture on a 21:9 or 32:9 screen lost up to half of its columns, and looked blurry. The window now takes the shape of the picture, with black around it. If G-SYNC, VRR or latency got worse, go back with the variable `SUSPECT_BORDERLESS_FIT` and the value `0`. With `1` it also does this on 16:10 and 3:2 screens.
- **Texture shimmer with DLSS, FSR or XeSS** — The game sharpens its textures for the Series S, and the upscaler sharpens them again. With an upscaler on, the engine leaves the game's sharpening out. If you chose a value in **Texture level bias**, yours stays.
- **DLSS 5** — Lamps, signs and beacons keep their brightness at night. Before, Neural Rendering could turn them grey.

### Frame generation

- **RTX 40 and 50** — NVIDIA's frame generation got the motion of the picture in the wrong unit, so it was as if nothing moved. What goes fast, such as cars and what is near the camera, left a trail in the generated frames. This is corrected on the route these cards use by default. We have no RTX 40 or 50: please tell us how it looks. To compare with 2.2.1, use the variable `SUSPECT_FG_MVEC_NORMALIZE` with the value `1`.
- **3x and 4x on RTX 20 and 30** — They still need an external MFG Unlocker, which is not included. If the driver refuses a multiplier, the engine now goes down one step at a time, and tries again when you ask for it. Running short of the card's memory no longer costs a frame its generation.
- **Black bars and exposure** — When the picture has black bars or an exposure offset, frame generation now gets a picture without the interface that matches the frame. This is for NVIDIA's through Streamline.
- **Auto (VRR) frame pacing** — It now works. It keeps the frames just under your screen's refresh rate. With frame generation, it lowers the multiplier before it leaves the game under 30 FPS of its own, so on a 60 Hz screen it turns frame generation off.

### Crashes and loading

- **Title screen** — Fixed a crash that some PCs had on the title screen, when the game looked for something that is not in its tables.
- **Parachute mission** — The guard against the crash in the parachute part of a mission is now on by default.
- **A start that stands still** — If nothing moves for 240 seconds while shaders are made, the game goes on without the ones that are stuck. A slow PC that is still making them is not cut off.
- **Progress bar of the shaders** — It goes by the work that is left and not by the number of shaders. The long ones are made first, so the bar used to crawl and the time left was far too long at the beginning.
- **Memory** — The engine gives back memory it no longer uses, and asks again when Windows has refused it some.
- **Late frame data** — If the screen asks for a frame before the game has sent its data, the engine sends it first. Before, that frame was drawn with data from two or three frames earlier.

### Play

- **Shift five times** — Windows no longer opens its Sticky Keys question over the game. Your Windows settings are not changed.
- **View button** — A short press of View on the controller is now seen at low FPS too.
- **Beer RR** — It stays on when you change the quality while you play, if there is room in the card's memory.

### Launcher

- **Import from another launcher** — In **Settings**. It brings your options and keys from VODKA, Tequila, larp-more-better, VIctory Bogdy, Coroq and Kelvaroq. It looks for them on your PC, or you choose a folder or a file. You see every change before it is made, you can leave out the graphics or the controls, and you can undo it. The files of the other launcher are only read. What has no equal here is listed and not brought.
- **Intel processors of the 13th and 14th generation** — The launcher warns you if yours does not have the microcode that corrects their instability. Without it, games can close by themselves, above all while shaders are made.
- **Installing with an antivirus** — If an antivirus holds a file, the install or the update waits and goes on, and does not start again from zero.

### When you update

- **You keep your shaders and your saved games.** ✔ Very few shaders are made again: 27 of more than 83,000 in our test.
- Update the launcher and the engine. The progress bar needs both.

### Not confirmed

- **Import**: we tested it with files made by us. We have not tried it with the real folders of VODKA, VIctory Bogdy, Coroq or Kelvaroq. If something comes over wrong, tell us which launcher and version.
- **Languages of the launcher**: the new texts in languages other than English and Spanish are machine translations.
- **3x on an RTX 30**: other engines leave out the driver's Reflex sleep with an MFG Unlocker, to make the frames more even. The controls then answer later. Here it stays on. To try it, open **Settings → All options → Variables for testing** in the launcher, add `SUSPECT_SL_REFLEX_SLEEP` with the value `auto`, turn off VSync and the FPS limits and restart the game. Tell us which one feels better.
- **DLSS 5 on RTX 50** and **Linux**: we have not seen 2.3.0 there.
- What was not confirmed in [2.2.1](https://github.com/DKSus17/Suspect/releases/tag/v2.2.1) and is not named here is still so.

### Install

Make a copy in **Library → Saved games**. Update the launcher first, then use **Library → Versions** to install the **v2.3.0** engine and check that it says **In use**. Keep your AppData folder: it has your saves, your settings and your shaders. To install by hand, put `VIctory-Suspect-Engine-2.3.0.zip` beside the new launcher, without extracting it. To go back, press **Use** on the version you had. The steps are in `README.txt`.

[Fluxer](https://fluxer.gg/yH120KAu)

### Credits

This version has work and ideas of other free projects. Thank you to everybody in them:

- **[Tequila](https://github.com/recompdev/tequila)**, by recompdev (GPL-3.0-or-later) — The split lighting, the start that stands still, the texture sharpness, the parachute guard and part of frame generation above 2x.
- **[Coroq 1.5.1](https://git.gtahub.st/InternalEXE/coroq)**, by the Coroq contributors, a fork of Kelvaroq by the Kelvaroq contributors (GPL-3.0-or-later) — The motion for frame generation on RTX 40 and 50, the lights under DLSS 5, the late frame data, Sticky Keys, the memory that is asked for again and three fixes of the launcher.
- **[Polka](https://github.com/tomk134/polka)**, by tomk134 (GPL-3.0-or-later) — The guard for the crash on the title screen and the progress bar that goes by the work.
- **[larp-more-better](https://github.com/larp-more-better/larp-more-better)** and its contributors (GPL-3.0-or-later) — The engine ours is based on. From its pull requests: voiceovarian1-max and mattebad (779), brunofgmag (766 and 769), duykamke (822), davemathews12 (791, 792 and 796) and Amelo32, who found the cause of the frame pacing fault.
- **VODKA**, by skuzadev and its contributors (GPL-3.0-or-later) — The split lighting, with the work of @uttogg and recompdev, and the rule for the Reflex sleep.
- **[VISE 0.9.5](https://github.com/letilav0/VISE)**, by letilav0 (MIT) — The mod menu, with our name and colours.

The work of earlier versions keeps its credits: Kelvaroq-Resurrectum, Fidelity by 808squigg, PengVIn, larp-frontier by CuddlyBlanket, LarpCity, Darner, Jaxe, larp-huang, RenoDX and openNR by clshortfuse, and VI-Ultrawide by outcome.

GPL-3.0-or-later · VISE 0.9.5 by letilav0 (MIT) · All the credits are in [NOTICE.md](https://github.com/DKSus17/Suspect/blob/v2.3.0/engine/NOTICE.md)
