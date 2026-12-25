## v2.2.0 · Best picture, reflections and the 2 FPS fix

2.2.0 is from 24 December 2026 and was not published on GitHub. 2.2.1 takes its place.

This version is mostly about the picture. What has a ✔ we have seen in the game, on an RTX 3070 with 8 GB. The rest is done and passes its automatic tests, but still has to be seen in play: if something looks wrong, tell us. What nobody has confirmed yet is listed at the end.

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
- **Shadows of street lights and lamps** ✔ — At night, hedges and plants cast their shadow in the light of the street lights. **Best picture** turns them on. You can also choose them alone in the launcher, in **Settings → All options → Ray-traced local shadows**: set them to Medium or more and restart the game. Until now the engine did not let them go up. In our tests they cost up to about 20% of the frame rate, depending on the place. If you already had them on Medium or more, they now really run and you may notice that cost. The **PS5 Pro** picture mode sets them to High: if you use it, or used it before, they may come on by themselves when you update, and they take up to about 370 MB more of the card's memory. To turn them off, set that option to Low and restart the game.
- **Hair** — At low FPS, around 30, hair could look grey or take another colour for an instant. The engine now takes its colours at the right moment to avoid it.
- **Textures with DLSS, FSR or XeSS** — On cards with 12 GB or more, the game loads textures for the size of your screen, not for the smaller picture that is upscaled later. Signs, buildings and the ground should look sharper at middle distance. With less memory nothing changes.
- **High-End PC preset** — It hid more small objects than the game itself does, and it made textures blurrier. It now leaves both values as the game has them. If you already used it, you have to choose it again: see **When you update**.
- **Ultra Ray-Traced GI** — It works out indirect light in more detail, and costs more. If you already had it on, you may lose FPS.
- **Native 4K or more** — Indirect light is worked out for the whole screen. Before, parts of it could be left without.
- **Phone** — The game reset the brightness of the scene when you took the phone out or put it away. The engine keeps it.
- **HDR** — The engine now looks for the picture without the interface in HDR10 too, as it already did without HDR. Frame Warp needs it: until now it did nothing in HDR10. It is also meant to keep frame generation from bending the interface.
- **DLSS 5** — It has a new option, **Neural Rendering style**, in F10 and in the launcher: Standard, Natural or Cinematic. Until now it was always Cinematic, which mutes colours. If it looks too strong, try **Standard**. The style and the strengths change while you play, without a restart. On an RTX 20, 30 or 40, it waits longer when the card is short of memory, in place of turning on and off. On an RTX 50, it waits while Windows has less than 4 GB of memory left to give, and F10 says so: a larger page file makes room. There the picture may also change when you update, because the style now applies from the start. We have no RTX 50: if you have one, please confirm how it looks. It needs a file from NVIDIA that is not included.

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

### Screen and other things

- **Windows scaling above 100%** — The game uses your screen's real pixels. It should look sharper, and G-SYNC and VRR should be able to turn on. In a window, the game looks smaller than before.
- **The monitor's resolution** — If you choose your monitor's and the game cannot draw it, such as 1366×768, 1600×900 or 2880×1800, it uses the largest that fits. The launcher says which one.
- **3840×1080** — You can choose it in F10 and in the launcher.
- **Ultrawide screens** — Loading pictures are shown whole, with black sides, in place of cut.
- **Screens that refuse HDR10** — The game goes to SDR in place of looking grey, and F10 says why.
- **Settings codes** — The ones you had still work. One made in 2.2.0 may not open in 2.1.0.

### When you update

- **You keep your shaders** ✔ — Very few are made again: fewer than a hundred in our test. You do not have to go through the long preparation again.
- **If you used the High-End PC preset, choose it again** — Once is enough. Your settings hold the two earlier values, so the preset shows as **Custom** until you choose it again.

### Not confirmed

- **Best picture** ✔: we can only try it on an RTX 3070 with 8 GB. If you have 10 GB or more, tell us your card, your FPS and how it looks.
- **Shadows with frame generation**: the shadow of something that moves comes out soft or double in the generated frames, and it can seem to jump. If it bothers you, turn frame generation off in F10. Icons can still jump with NVIDIA's through Streamline and with XeSS.
- **Pink squares and flicker at night** may still be there.
- **NVIDIA frame generation on RTX 40 and 50**: since 2.1.0 frames go out through a queue of their own, for less stutter. We have not tried it on any RTX 40 or 50: tell us if it runs better or worse. To go back to the old way, open **Settings → All options → Variables for testing** in the launcher, add the variable `SUSPECT_SL_PRESENT_QUEUE` with the value `0` and restart the game.
- **HDR10 with frame generation or Frame Warp**: nobody has tried it in the game yet, and it takes more of the card's memory. If the interface or the brightness looks wrong, add the variable `SUSPECT_FG_HUDLESS_HDR` with the value `0` in the same place, restart the game and tell us.
- **Minigames**: we do not know if all of them can be finished with keyboard and mouse. If one does not work, hold Alt.
- **Cards of 6 to 8 GB**: we need to know if loading ends without the game closing.
- **Beer RR on 8 and 10 GB cards**: it stays off, and you see the normal reflections. To try it, add the variable `SUSPECT_RR_RAW_SHARED_POOL` with the value `1` in the same place, turn Beer RR on and restart the game. Tell us what F10 says under **Running now** and how water, glass and wet ground look. To go back, remove the variable and restart.
- **5.1 and 7.1 sound**: a player told us that 5.1 works for them. We know nothing about 7.1 yet.
- **Linux**: nobody has tried 2.2.0 there yet.
- **The first start** with an empty cache is still long: half an hour or more.

### Install

Make a copy in **Library → Saved games**. Update the launcher first, then use **Library → Versions** to install the **v2.2.0** engine and check that it says **In use**. Keep your AppData folder: it has your saves, your settings and your shaders. To install by hand, put `VIctory-Suspect-Engine-2.2.0.zip` beside the new launcher, without extracting it. To go back, press **Use** on v2.1.0. The steps are in `README.txt`.

[Fluxer](https://fluxer.gg/yH120KAu)

GPL-3.0-or-later · VISE 0.9.5 by letilav0 (MIT) · All the credits are in NOTICE.md
