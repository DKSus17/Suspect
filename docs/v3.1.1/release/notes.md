## v3.1.1 · No more striped shadows, and ultrawide screens in Suspect Native

A small update of the launcher and of Suspect Native. **Suspect Classic does not change**: it stays at 3.1.0, and you do not download it again.

### What was wrong

In Suspect Native 3.1.0, with **Ray-traced sun shadows** above low, rows of squares without sunlight showed on the ground, walls and trees. With **Ray-traced local shadows** above low, lamps cast no shadow and shone through walls. Players told us of both. Also, with 3.1.0 installed, the launcher could offer to "update" Suspect Native to 3.0.1.

### What changes in Suspect Native

- **Sun shadows** — Fixed: those rows of squares are gone. F1 now says that this setting needs a restart of the game; it used to say that it changed at once.
- **Lamps' shadows** — Fixed: with **Ray-traced local shadows** above low, lamps and street lights cast their shadow again. This option costs frame rate and needs a restart of the game.
- **Ultrawide screens** — The HUD, the menus, the map and the marks in the world use the whole width of the picture on 21:9 and 32:9, and take the picture's shape on 16:10 and 4:3 too. The map's cursor and the menus' pointer are where your mouse is.
- **A picture of your screen's shape** — If you have not chosen a resolution and your screen is 21:9, 32:9 or 16:10, the picture takes that shape by itself. It does not with Series S settings, which every card with 8 GB or less starts with: there, choose the resolution yourself. If you played 3.1.0 or earlier, you may have a 16:9 one saved: look in **F1 > Picture > Resolution**, and choose yours once. The 4:3 shape is chosen in **Aspect ratio**, with Series X at 2560x1440 only.
- **Two options in F1 > Picture** — **Ultrawide compatibility** lets you turn it off, and **Ultrawide UI scale** changes the size of the HUD and menus. Both need the game to be restarted.
- **New resolutions** — 3840x1200 and 3840x1080 in F1 and in the launcher, and 5120x2160 in the launcher. If you apply one of F1's **Presets**, choose your resolution again afterwards: they set a 16:9 one.
- **Blue dots on Radeon RX 9000** — The grid of dots over fog, sky and dark places is hidden by itself on those cards. We do not know the cause, and we have not been able to check it on one of them.
- **Textures** — 3.1.0 could move all the textures at once by itself after Windows had taken memory from the card, and that could cause a pause. 3.1.1 no longer does so by itself.
- **Error at the start** — If you got "no low addresses are to be had": the game now takes those addresses before anything else, which should avoid it. It is not confirmed on a PC that had it.

### What changes in the launcher

- **Updates** — It no longer offers a version of Suspect Native earlier than the one you have.
- **Reports** — The ZIP of **Diagnostics** has Suspect Native's log and settings too, and **Problems in the last log** reads its log as well. Before, only Classic's. What online play writes in the log (chat, names, room codes and addresses) is left out, also of the ZIP made from F1.
- **The notice that the output exceeds your desktop** — It now goes by the monitor you chose for the game.
- **Ray tracing on the card, in Suspect Classic** — Its explanation now says that, with it off, interiors can look washed out.

Your saved games, settings and mods stay where they are.

### How to update

1. Update the launcher. It offers the update by itself, as before.
2. In **Library → Versions**, update Suspect Native to 3.1.1. With Suspect Classic there is nothing to do.
3. The first time you open Suspect Native 3.1.1, it prepares a few programs again. In doing so it makes its own program on your PC, `suspect-native.exe` (`suspect-native.new` while it is written). It is ours, but it is not signed: your antivirus may warn about it.

### Tested

On a PC with Windows 11, a Ryzen 5 5600X and an RTX 3070 with 8 GB, with Suspect Native 3.1.1:

- Updating from 3.1.0 and from 3.0.1: it starts and ends with no errors, and saved games and settings stay the same.
- The shadows of the sun and of lamps with ray tracing above low: they look right.
- The pause menu and the map at 2560x1080 and 3840x1080, and the HUD's money at 3840x1080, on a 16:9 screen with black bars: they reach both sides.
- Frame rate at 4K with DLSS Quality in VIrage: not lower than in 3.1.0.

### Not confirmed

- Ultrawide on a screen of that kind: we only have a 16:9 one here. The interface and the map's cursor come from Darner, where they are in use. The picture taking the screen's shape by itself is ours, and we have not seen it on one. With a wide picture we have not seen the minimap or the marks in the world yet, nor moved the cursor with a mouse.
- The blue dots on a Radeon RX 9000, and the error at the start on a PC that had it.
- Everything that was already not confirmed in [3.1.0](https://github.com/DKSus17/Suspect/releases/tag/v3.1.0): DLSS frame generation on RTX 40 and 50, Radeon and Intel cards, and Linux, among others.
- We promise no performance gain.

### Known problems

- In Suspect Native with a 21:9 or 32:9 picture, the dark strip behind the map's tabs does not reach the sides. It is only how it looks.
- In Suspect Native, with FSR frame generation, the shadow of cars can look broken up in motion.
- On Intel Arc cards, Suspect Native may close when the world loads. There is no fix yet.
- In Suspect Native at 3840x2160, the HUD can flicker or show double with frame generation. To avoid it, choose another resolution.
- In Suspect Native, FSR frame generation at 4K on a card with 8 GB lowers the frame rate a lot, and the game takes a while to recover once it is off. At 1080p it works well.
- In Suspect Native, with the built-in MFG Unlocker and Streamline, an RTX 40 stays at 2x; F1 says what to pick for more.
- In Suspect Native, VIrage with its own settings can give figures well below what you see while playing. It comes from how the benchmark measures; it does not happen while playing. We have not seen it in Classic.
- Suspect Classic stutters when driving very fast. 3.0.0 does the same.
- VIrage with Suspect Classic does not start if Suspect's data folder is inside a folder named mods, plugins or mfg.
- Series X takes a lot of memory. On our PC with 16 GB, the seven-pass test with Classic left Windows with almost no free memory: close other programs.
- Series X is not validated without a 4K screen.

### Credits

The ultrawide interface, the map's cursor, the changes for the blue dots and the textures, and the fix for the start come from [Darner](https://git.gtahub.st/TrustNo1/Darner) (GPL-3.0-or-later), by TrustNo1, with the work of LooN, LazyRedCat and sher1y. The wide interface and the map follow VI-Ultrawide, by outcome (MIT).

### Files

| | SHA-256 |
| --- | --- |
| `Suspect-Launcher.exe` | `9c4c07d0c2cb47574168085b9b388922b6c62122b980c21102d109ed7afe662e` |
| `Suspect-Classic-3.1.0.zip` (the same as in 3.1.0) | `d73799c38733a78cdb1904029cbab50679db32313f56635da717a8e3b1265e13` |
| `Suspect-Native-3.1.1.exe` | `567266d51c7840f20e7dafb0093efcb6652e431d76184525f90258ef6a2e53bd` |

The others are in `SHA256SUMS.txt`.

Everything else is as in the notes of [3.1.0](https://github.com/DKSus17/Suspect/releases/tag/v3.1.0) and [3.0.0](https://github.com/DKSus17/Suspect/releases/tag/v3.0.0), with their credits.
