## v3.3.0 · Prepare the shaders without opening the game, change the keys from the launcher, and many changes for Radeon and Intel

A large update for Suspect Native and the launcher. Suspect Classic does not change: it stays at 3.2.1.

### The most important

- **Prepare shaders now** — On Windows, with Suspect Native, this button of the launcher makes the shaders without opening the game. It shows how far it is, can be cancelled without losing what is made, and can turn the PC off when it ends. If you have never entered the game's world, it can only prepare a part.
- **The keys, in the launcher** — On Windows, **Settings → Controls** has 69 actions of Suspect Native: on foot, at the wheel, with the camera and in the menus. Click one and press the new key. If it is already in use, it tells you and lets you swap them.
- **Suspect Native in the Linux launcher** — It can now install it and open it with Proton, with Radeon and Intel Arc cards too. It is the first version, and we have not opened it on Linux yet: if you try it, tell us.
- **If a shader closes the game** — If the driver closes the game while it makes a shader, the next start tries that one alone, to leave out only the one that fails.

### What changes in Suspect Native

**On every card**

- **Shaders with 16 GB of RAM** — The game keeps more shaders while there is free memory. Before, it threw away some it was about to need, and made them again.
- **A full card** — With 16 GB of RAM, textures no longer in use can now leave the card too when it fills up.
- **The game closing after very slow frames** — If three frames in a row took long, the game could close on purpose. Suspect Native now steps over that stop.
- **Water at night** — It could take light from another time of day. We have fixed one cause; if you still see it, tell us.
- **Reflections without Ray Reconstruction** — We have changed the filter that cleans them, so that they crawl less. It has yet to be compared in the game.
- **Black squares** — Behind blinds and on narrow pieces the light could be missing. We have changed how those places are lit; it has yet to be seen in the game.
- **Power lines** — Since 3.2.0 they looked too thick. They are thin again, and those farthest away can hardly be seen.
- **Skin beside clothes** — With DLSS or FSR, small blocks showed there at some picture sizes. The game now avoids nearly all of those sizes; it has yet to be seen in the game.
- **Textures made while you play** — The ground, tattoos and clothes wait until they are finished before they are drawn.
- **Mouse** — If another program takes it, an overlay for example, the game takes it back by itself.
- **Motorbikes with the keyboard** — Left Shift leans forward and left Ctrl leans back.
- **DualSense** — When a trigger or the light changes, Suspect no longer tells the fine vibration to stop.
- **F1 and F2 explain more** — With NVIDIA's frame generation and VSync, they tell you how many real frames the screen leaves and what to change. Before, they blamed the processor.
- **FPS panel with frame generation** — Large, what reaches the screen. Under it, what the game draws, for example "32 FPS Native · FG x2". The game's RAM and the PC's are shown apart.
- **Calmer reflections with DLSS** — A new option in F1 that brings down the points that flash on glass and floors. It is off by default, and does nothing with Ray Reconstruction. It is in Expert mode and in the search.
- **After the card stops** — The next session is somewhat slower, because it writes down what happens. The game now tells you so.
- **DLSS 5** — If the card stops for another reason and the report proves it, it is no longer turned off at the next start.
- **The menu in your language** — In Czech, French, German, Italian, Polish, Russian, traditional Chinese and Turkish, a good part of the F1 menu was in English. It is now in yours, and so is what was missing in Brazilian Portuguese and simplified Chinese. No native speaker has gone over it: if something sounds odd, tell us.

**NVIDIA**

- **Without Resizable BAR, on Windows** — Fewer stutters in the city with processors of 12 threads or more. On our PC, frames of more than 50 ms went from 19 to 3 over three runs through the city with each version. The average frame rate hardly changes. We measured it on an RTX 3070 only.
- **Shadows of lamps at High and Ultra, on Windows** — Beside a spotlight, the edge of the shadow came out in grey and black steps. It no longer does. We have seen it on an RTX 3070.
- **RTX 40** — DLSS in Quality and Balanced uses model K, which is lighter than M. We have not tried it on an RTX 40. In motion, the picture may be a little softer. **DLSS model > M** in F1, in Expert mode, brings the earlier one back, and if you had already chosen one, it stays.

**Radeon, on Windows**

- **RX 7000: coloured squares on the ground** — Two changes against them, not yet confirmed on an RX 7000. One turns the RAM→VRAM texture cache off in Auto. If you choose a size, it counts.
- **The game closing or freezing** — Several changes in ray tracing and in how the shaders are made, to avoid it. They are still to be confirmed on a Radeon.

**Radeon, on Linux**

- **Very few FPS** — Suspect Native stayed at about 5 FPS. The fix, which a tester measured, came turned off. Our launcher now turns it on by itself, although we have not tried that on Linux yet. If you use another one, put `radv_wait_for_vm_map_updates=true` in front of what starts Proton.

**Intel**

- **Graphics of the Core Ultra 300** — They get the same change against the game closing as Arc cards of the B series. Somebody has yet to confirm it.

### What changes in the launcher

- **Ray-traced sun shadows** — Suspect Native's options let you set them above Low.
- **Support the project** — The button now opens our Buy Me a Coffee page. The one on Ko-fi is gone.
- **Frame generation and VSync** — In Suspect Native's options, the notice of how many real frames the screen leaves is also there at 2x and on RTX 40 cards.
- **GTX 16** — Before Suspect Classic is downloaded, the launcher recommends Suspect Native: in Suspect Classic the light indoors comes out wrong.
- **Resizable BAR** — It only sends you to the BIOS if it really is off.
- **Messages in your language** — Those of the saved games, the copies and the update are whole in yours.
- **Updating the launcher and Suspect Native together** — The launcher's button no longer goes away when the engine is updated.
- **Downloads** — They go on from where they were if the connection drops, and they are cancelled at once.
- **Reports** — They say where Suspect Native stopped, and the advice no longer sends you to options that only Suspect Classic has.
- **Two graphics cards** — With a Radeon or an Arc as the main one and an NVIDIA card second, the options should be those of the card that draws. We have no such PC to try it on.
- **Linux** — **Saved games** can now bring those of one engine to the other, and the reports leave out what other players write online. We have not opened it on Linux yet.
- **PS5 Pro profile** — It is there with any card on which Suspect Native uses ray tracing, Radeon and Arc cards too. On those without DLSS, it leaves the FSR quality and the frame generation you have chosen as they are.
- **If you already played with Suspect Classic** — Suspect Native makes use of the list of shaders it gathered, and so prepares more before you get in.
- **Benchmarks** — It uses VIrage 1.1.2, and PortWatch Series X now asks for ray-traced shadows on Low. Earlier results cannot be compared with the new ones. If you already had VIrage, it is downloaded again.

### How to update

1. Update the launcher first. It offers the update by itself, as before.
2. In **Library → Versions**, update Suspect Native to 3.3.0. Suspect Classic does not have to be downloaded again.
3. On Windows, press **Prepare shaders now** and let it finish. How long it takes depends on your card. If you come from 3.2.2:
   - Intel, on Windows: all of them are made again, and the first preparation is long. Do it when you are not going to play.
   - NVIDIA and Radeon: only a few are made again.
4. On Linux, run the installer again, as the [Linux guide](https://github.com/DKSus17/Suspect/blob/main/launcher/linux/README.md) says.

### Tested

On our PC (Windows 11, Ryzen 5 5600X, RTX 3070 with 8 GB, no Resizable BAR), on December 31, 2026:

- **Updating from 3.2.2** — With the shaders already made, only 401 of 114,401 were made again. Preparing took 4 minutes.
- **Preparing shaders without opening the game** — It ends well and the game does not open. We tried it with the same command the launcher uses, not by pressing the button.
- **VIrage 1.1.2** — The Series S quick test, run by the launcher's code, ends and is valid.
- **The keys** — Their automatic tests pass. We have not changed one from the window and played with it.

**Against 3.2.2**, on the city route of VIrage 1.1.2: Series S at 1080p with DLSS Quality, no frame generation, three runs of each, in turns.

| | 3.2.2 | 3.3.0 |
| --- | --- | --- |
| Average FPS | 34.0 | 34.5 |
| 1% low | 19.8 | 23.2 |
| Frames of more than 50 ms, over the three runs | 19 | 3 |

The 1% low changes a lot from one run to the next, and three are not enough to be sure of it. One more run of 3.3.0 does not count: it made a shader in the middle of the test.

### Not confirmed

These changes are in 3.3.0, but nobody has confirmed them in the game yet. Tell us how they go:

- Everything for Radeon and Intel. We have neither here.
- The Linux launcher with Suspect Native. We have not opened it on Linux: we have only gone through the code. The fix for the 5 FPS was made and measured by a tester, not by us.
- RTX 40: model K and the notice on VSync.
- Water at night, reflections without Ray Reconstruction, black squares, skin beside clothes, textures made while you play, memory with 16 GB of RAM, the mouse with an overlay open, motorbikes with the keyboard, the DualSense's vibration, calmer reflections, and DLSS 5 after the card stops. They have automatic tests, but we have not seen them in the game.
- What was already not confirmed in [3.2.1](https://github.com/DKSus17/Suspect/releases/tag/v3.2.1) and [3.2.2](https://github.com/DKSus17/Suspect/releases/tag/v3.2.2).

We measured the stutters on one card only, ours. On the others we promise no performance gain.

### Known problems

These stay:

- With DLSS or FSR, power lines far away can look frayed or have gaps.
- With ray-traced shadows of lamps at High or Ultra, a lit wall can show white and black dots. On Radeon and Intel cards, the edge of the shadow can also come out in steps. 3.2.2 does the same.
- With MVFG, in both engines, a light strip can still show under **other** cars while they move, and signs very close to you can come out broken.
- On Intel Arc, with Suspect Native: few FPS (a B580 stays at about 25 at 1080p, in the only measurement we have, of 3.2.1), wrong light with ray tracing on, and areas that are too bright at sunset.
- On Linux with NVIDIA, Suspect Native can stop the card, and it stutters. There is no fix.
- On an RX 9070 XT, a tester saw light flicker on the glass of some cars, and shadows under cars that sometimes disappear. We do not know whether 3.3.0 changes it.
- On an RTX 50, a car's windshield may look odd. It comes from the effect we leave out so that the game does not close.
- In Suspect Native, until all the shaders are made, the game may stop for some seconds the first time it shows something.
- In Suspect Native at 3840x2160, the HUD can flicker or show double if you turn frame generation on while playing. Restart the game once.
- In Suspect Native, FSR frame generation at 4K on a card with 8 GB lowers the frame rate a lot. At 1080p it works well.
- With two screens and NVIDIA's frame generation, a click on the other screen stops the generated frames until you go back to the game. F3 tells you so.
- In Suspect Native with a 21:9 or 32:9 picture, the dark strip behind the map's tabs does not reach the sides.
- After a start from Steam in which the launcher opened, Steam shows the game as running until you close the launcher.
- Suspect Classic stutters when driving very fast.
- In Suspect Native, VIrage with its own settings can give figures well below what you see while playing. With Suspect Classic, it does not start if Suspect's data folder is inside a folder named mods, plugins or mfg.
- Series X takes a lot of memory: with 16 GB, close other programs. It is not validated without a 4K screen.

### Credits

Suspect Native 3.3.0 is still a modified version of [Darner](https://git.gtahub.st/TrustNo1/Darner) Native v2026.12.28.01 (GPL-3.0-or-later), by TrustNo1 and its contributors. By others, this is turned on in this version:

- **Radeon, on Linux** — The fix for the frame rate, by one of Suspect's testers, who is named in `NOTICE.md`.
- **Stutters in the city with NVIDIA** — A part is by Jesper and Scully, of Darner.

The credits of what it already had stay as they were. The complete list is the `NOTICE.md` that comes with Suspect Native.

### Files

| | SHA-256 |
| --- | --- |
| `Suspect-Launcher.exe` | `241cfddbddbfd9baab6332fb947fea5511e3b99e7491ab00d5fe87965cbe218d` |
| `Suspect-Classic-3.2.1.zip` | `4c086e18b1c79493988a29424cbe18f4b1da693ece7e1f534b6a1fe1f88f74d5` |
| `Suspect-Native-3.3.0.exe` | `905bcffc4dbf102394355ea9926307c739a17a6edca9906655968bff7f45b5d1` |

The others are in `SHA256SUMS.txt`. Everything else is as in the notes of [3.2.2](https://github.com/DKSus17/Suspect/releases/tag/v3.2.2) and [3.2.1](https://github.com/DKSus17/Suspect/releases/tag/v3.2.1), with their credits.
