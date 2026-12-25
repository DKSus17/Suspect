## v2.2.1 · Best picture, reflections and fixes for saving

2.2.0 was not published on GitHub, and this version takes its place. Here is everything that changes since 2.1.0. If you already had 2.2.0, go to **If you already had 2.2.0**.

What has a ✔ we have seen in the game, on an RTX 3070 with 8 GB. The rest is done, but still has to be seen in play: if something looks wrong, tell us. What nobody has confirmed yet is listed at the end.

### Saved games

- **Saving while another program looks at the save** — Windows does not let a save finish if another program, such as an antivirus or a backup, has one of its files open. That save was lost. The engine now tries again for up to a second. If the other program takes longer, the save fails as before and you keep the one before it.
- **The Saved games page with the game open** — The launcher also looked inside the save that the game was writing, and that save could be lost. It no longer touches it.
- A save that was already lost does not come back. The copies the launcher makes after each session are in **Library → Saved games**.

### Picture

- **Best picture** ✔ — A new preset, in F10 → **Display** → **Graphics Preset** and in the launcher under **Settings → Presets & copies**. It sets the best picture that fits in your card's memory. It costs frame rate: on our RTX 3070 at 1080p, from 25–30 to about 20. Only those who choose it get it, and it takes effect the next time the game starts.
  - **Up to 8 GB**: almost everything on High, shadows of street lights, DLSS on Quality and full trees from farther away. It turns frame generation off, because that takes memory.
  - **10 to 12 GB**: almost everything on Ultra, finer textures far away, a longer draw distance and frame generation at 2x. With more than 10 GB, Beer RR too.
  - **16 GB or more**: also indirect light on Ultra, and more distance still.
  - It goes by your card's memory, not by its speed. A slower card with 12 GB may run slowly.
- **Light when you turn the camera** — The engine works out in another way the light of what has just come into view. This is to remove the dark trail with bright specks behind people, cars and door frames.
- **Water, wet ground and cars with Ray Reconstruction** — Ray Reconstruction now gets the surface of the water, the wet film on the ground and the clear coat of cars. It also knows how what is reflected moves. Reflections should look sharper and steadier as you move. Wet ground with bumps may look a little softer, so that it does not sparkle.
- **Beer RR** — Very bright spots stay bright in reflections in place of turning black. The edge between what reflects and what does not is softer. It only changes if you use Beer RR.
- **Reflections of fences and leaves** — Each point of the reflection uses its own texture and not that of the point beside it. This is to stop blocks from flashing in glass.
- **Far trees and flowers** — Two changes to stop them from vanishing for an instant: trees far away, and flowers near you.
- **Ray-traced shadow of the sun** — What stands still is no longer treated as if it moved. This is to remove the dots in the shadow of fences and walls when you move the camera.
- **Shadows of street lights and lamps** ✔ — At night, hedges and plants cast their shadow in the light of the street lights. **Best picture** turns them on. You can also choose them alone in the launcher, in **Settings → All options → Ray-traced local shadows**: set them to Medium or more and restart the game. In 2.1.0 the engine did not let them go up. In our tests they cost up to about 20% of the frame rate, depending on the place. If you already had them on Medium or more, they now really run and you may notice that cost. The **PS5 Pro** picture mode sets them to High: if you use it, or used it before, they may come on by themselves when you update, and they take up to about 370 MB more of the card's memory. To turn them off, set that option to Low and restart the game.
- **Hair** — At low FPS, around 30, hair could look grey or take another colour for an instant. The engine now takes its colours at the right moment to avoid it.
- **Textures with DLSS, FSR or XeSS** — On cards with 12 GB or more, the game loads textures for the size of your screen, not for the smaller picture that is upscaled later. Signs, buildings and the ground should look sharper at middle distance. With less memory nothing changes.
- **High-End PC preset** — It hid more small objects than the game itself does, and it made textures blurrier. It now leaves both values as the game has them. If you already used it, you have to choose it again: see **When you update**.
- **Ultra Ray-Traced GI** — It works out indirect light in more detail, and costs more. You also have to set **Global illumination quality** to Ultra. If you already had it that way, you may lose FPS.
- **Native 4K or more** — Indirect light is worked out for the whole screen. Before, parts of it could be left without.
- **Phone** — The game reset the brightness of the scene when you took the phone out or put it away. The engine keeps it.
- **HDR** — The engine now looks for the picture without the interface in HDR10 too, as it already did without HDR. Frame Warp needs it: in 2.1.0 it did nothing in HDR10. It is also meant to keep frame generation from bending the interface.
- **DLSS 5** — It has a new option, **Neural Rendering style**, in F10 and in the launcher: Standard, Natural or Cinematic. In 2.1.0 it was always Cinematic, which mutes colours, and that is still the one it starts with. If it looks too strong, try **Standard**. The style and the strengths change while you play, without a restart. On an RTX 20, 30 or 40, it waits longer when the card is short of memory, in place of turning on and off. On an RTX 50, it waits while Windows has less than 4 GB of memory left to give, and F10 says so: a larger page file makes room. There the picture may also change when you update, because the style now applies from the start. NVIDIA's model for RTX 50 now comes with the engine. We have no RTX 50: if you have one, please confirm how it looks. An RTX 20, 30 or 40 needs the openNR build of that file, `nvngx_dlssnr.dll`, which is not NVIDIA's and is not included. DLSS 5 stays off until you turn it on.

### Frame generation

- **Double shadow and smear while driving** — A change so that the shadow of what moves does not come out double and the picture does not smear while you drive. It only works with AMD’s FSR frame generation. The shadow of the legs, next to the foot, can still come out double. It costs 0.4 to 1 ms a frame on an RTX 3070.
- **Icons that jump** — A change so that icons do not jump in the generated frames.

### Speed and memory

- **Drop to 2 FPS** ✔ — Fixed. On 8 GB cards, changing the upscaling or the resolution while playing could take the FPS down to 2 and leave them there. We have seen it in the game, on an RTX 3070 with 8 GB: the engine moved its memory eight times and the FPS came back to about 30 every time.
- **8 GB cards** — The engine asks Windows to keep part of the card's memory for it. It also protects the memory it draws with, and keeps the textures it has just let go a little longer. This is for less stutter.
- **Textures and buildings while driving** — The engine reads the files in the order the game asks for them, and no longer gives way to other programs on the disk. They should appear sooner when you go fast.

### Play

- **Minigames without Alt** — When you pick locks, open cars, hotwire, crack safes and fish, the mouse moves the right stick by itself. It goes back to the camera at the end. With the drill, the mouse buttons squeeze little by little; in the gym each click counts. Alt still works. If the camera stops following the mouse outside a minigame, tell us where.
- **Crashes** — The engine now catches four known faults that closed the game: two while loading or drawing objects, and two in missions. If it happens in a mission, the game goes on, but the mission may be stuck. In that case, go back to an earlier save.
- **Weapon and radio wheels when you drive with the keyboard** — With the wheel open, the mouse buttons do what the screen says.
- **Map markers** — The marker goes where the cursor is.
- **Phone photos** — At some resolutions they came out slanted. The engine now reads them the way the graphics card stores them.
- **Frame Warp with a controller** — It also follows the right stick of PlayStation controllers and of others that are not Xbox ones.

### Launcher

- **When the antivirus takes the mod menu away** — The launcher says so in **Play** and in **Mods**, with the name of the file. Before, it still said that the menu was on. The game starts without the menu. The launcher does not put it back at every start, so that the antivirus does not go off each time. It tries by itself now and then; to try at once, press **Put it in now** in **Mods**. Do not turn your antivirus off: tell us about it. We tested this by removing the file on purpose, not with a real antivirus.
- **When the antivirus takes the new launcher away** — If it happens during an update, the launcher you had comes back. This works for updates made from 2.2.1 on.
- **Look for DLSS 5 on this PC** — A new button in **Graphics → NVIDIA settings**, shown while the DLSS 5 file is missing. An RTX 50 should not need it, because NVIDIA's file comes with the engine. It is for RTX 20, 30 and 40, which need the openNR build. If you already have that `nvngx_dlssnr.dll` on the PC, the launcher looks for it in Downloads, the Desktop, Documents, your Steam and Epic games, NVIDIA's and the driver's folders, and your other versions of the engine. It checks that it is exactly the one your card needs, copies it to its place and tells you which option to choose. NVIDIA's file and the openNR build have the same name, but the launcher does not take one in place of the other. Your copy stays where it was, nothing is downloaded and nothing leaves your PC. If it does not find it, it offers to open the community's DLSS 5 channel, on Fluxer. The launcher looks for it by itself when it opens, and you can also drop the file, its ZIP or its folder on the window.
- **DLSS and Reflex, included** — DLSS, Ray Reconstruction, NVIDIA's frame generation and Reflex come with the engine: there is nothing to download or import. With the DLSS 5 model they are 13 files, counting NVIDIA's licences. They are unmodified and under NVIDIA's own licence. The engine's ZIP is about 371 MB (389 million bytes).

### Screen and other things

- **Windows scaling above 100%** — The game uses your screen's real pixels. It should look sharper, and G-SYNC and VRR should be able to turn on. In a window, the game looks smaller than before.
- **The monitor's resolution** — If you choose your monitor's and the game cannot draw it, such as 1366×768, 1600×900 or 2880×1800, it uses the largest that fits. The launcher says which one.
- **3840×1080** — You can choose it in F10 and in the launcher.
- **Ultrawide screens** — Loading pictures are shown whole, with black sides, in place of cut.
- **Screens that refuse HDR10** — The game goes to SDR in place of looking grey, and F10 says why.
- **Settings codes** — The ones you had still work. One made in 2.2.1 may not open in 2.1.0.
- **Community** — We are only on [Fluxer](https://fluxer.gg/yH120KAu). The launcher and the page take you there. The option that shows on your Discord profile that you are playing stays as it was.

### When you update

- **You keep your shaders** — Very few are made again: fewer than a hundred in our test with 2.2.0. You do not have to go through the long preparation again.
- **If you used the High-End PC preset, choose it again** — Once is enough. Your settings hold the two earlier values, so the preset shows as **Custom** until you choose it again. If you already did it in 2.2.0, there is no need.

### If you already had 2.2.0

- **Update the launcher and the engine** — The fixes for saved games are split between the two.
- What is new is in **Saved games**, **Frame generation** and **Launcher**.
- **Dark silhouettes behind people** — A player saw them when moving the camera, with **Ultra Ray-Traced GI** on and the game's **Global illumination quality** on High. In 2.2.0, turning that option on also changed how the light was worked out on High or lower. It no longer does: places in shade look lighter than in 2.2.0, as the game makes them. On Ultra everything stays as in 2.2.0. No silhouettes appeared in our test, not even with 2.2.0, so we cannot call them fixed. We do not know yet why those silhouettes appear.
- Your 2.2.0 engine stays in **Library → Versions**. To go back to it, press **Use** there.

### Not confirmed

- **DLSS 5 on RTX 50**: we have none, so we have not seen it run there.
- **Best picture** ✔: we can only try it on an RTX 3070 with 8 GB. If you have 10 GB or more, tell us your card, your FPS and how it looks.
- **Light behind what moves**: with ray-traced global illumination, what a person or a car has just uncovered can look dark for an instant. If you see it, tell us which level you have in **Global illumination quality** and whether **Ultra Ray-Traced GI** is on.
- **Shadows and icons with frame generation**: the shadow of something that moves comes out soft or double in the generated frames, and it can seem to jump. While you drive, the picture can smear. If it bothers you, turn frame generation off in F10. Icons can still jump with NVIDIA's through Streamline and with XeSS.
- **Pink squares and flicker at night** may still be there.
- **NVIDIA frame generation on RTX 40 and 50**: since 2.1.0 frames go out through a queue of their own, for less stutter. We have not tried it on any RTX 40 or 50: tell us if it runs better or worse. To go back to the old way, open **Settings → All options → Variables for testing** in the launcher, add the variable `SUSPECT_SL_PRESENT_QUEUE` with the value `0` and restart the game.
- **HDR10 with frame generation or Frame Warp**: nobody has tried it in the game yet, and it takes more of the card's memory. If the interface or the brightness looks wrong, add the variable `SUSPECT_FG_HUDLESS_HDR` with the value `0` in the same place, restart the game and tell us.
- **Minigames**: we do not know if all of them can be finished with keyboard and mouse. If one does not work, hold Alt.
- **Cards of 6 to 8 GB**: we need to know if loading ends without the game closing.
- **Beer RR on 8 and 10 GB cards**: it stays off, and you see the normal reflections. To try it, add the variable `SUSPECT_RR_RAW_SHARED_POOL` with the value `1` in the same place, turn Beer RR on and restart the game. Tell us what F10 says under **Running now** and how water, glass and wet ground look. To go back, remove the variable and restart.
- **5.1 and 7.1 sound**: a player told us that 5.1 works for them. We know nothing about 7.1 yet.
- **Linux**: nobody has tried 2.2.1 there yet.
- **The first start** with an empty cache is still long: half an hour or more.

### Install

Make a copy in **Library → Saved games**. Update the launcher first, then use **Library → Versions** to install the **v2.2.1** engine and check that it says **In use**. Keep your AppData folder: it has your saves, your settings and your shaders. To install by hand, put `VIctory-Suspect-Engine-2.2.1.zip` beside the new launcher, without extracting it. To go back, press **Use** on the version you had. The steps are in `README.txt`.

[Fluxer](https://fluxer.gg/yH120KAu)

### Credits

This version has work and ideas of other free projects. Thank you to everybody in them:

- **[larp-more-better v0.8.1](https://github.com/larp-more-better/larp-more-better)** and its contributors (GPL-3.0-or-later) — The engine ours is based on, with later fixes of theirs. It is based on larp-frontier by CuddlyBlanket.
- **VODKA**, by skuzadev and its contributors (GPL-3.0-or-later) — Fixes for crashes, memory and loading, the hair colours, the water data for Ray Reconstruction and part of DLSS 5.
- **[Kelvaroq-Resurrectum](https://git.gtahub.st/Resurrectum/Kelvaroq-Resurrectum)**, by the Kelvaroq contributors (GPL-3.0-or-later) — The memory wait of DLSS 5 on RTX 50 and, with VODKA, its styles; part of the water and clear coat data for Ray Reconstruction; part of the ultra global illumination; hidden graphics settings of the game; the idea of the Best picture preset; and the guard against one of the crashes.
- **[Fidelity 1.7.2](https://git.gtahub.st/808squigg/Fidelity)**, by 808squigg (GPL-3.0-or-later) — Wet ground and clear coat data for Ray Reconstruction, the indirect light and corrections of the game's picture, some of them from PengVIn.
- **LarpCity, Amelo32's larp, Darner, Jaxe, Tequila and larp-huang** (GPL-3.0) — The motion of shadows in frame generation, and other fixes.
- **[VISE 0.9.5](https://github.com/letilav0/VISE)**, by letilav0 (MIT) — The mod menu, with our name and colours.
- **RenoDX and openNR, by clshortfuse, and VI-Ultrawide, by outcome** (MIT) — The HDR method, the DLSS 5 build for RTX 20, 30 and 40 (not included) and the loading pictures on wide screens.

GPL-3.0-or-later · VISE 0.9.5 by letilav0 (MIT) · All the credits are in [NOTICE.md](https://github.com/DKSus17/Suspect/blob/v2.2.1/engine/NOTICE.md)
