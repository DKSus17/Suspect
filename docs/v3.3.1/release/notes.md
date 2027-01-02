## v3.3.1 · Go back to the earlier Suspect Native, know why it closed, and prepare more shaders before you play

A small update for Suspect Native and the launcher. Suspect Classic does not change: it stays at 3.2.1.

### The most important

- **Go back to the earlier version** — If an update of Suspect Native runs worse for you, close the game and press **Go back to** in **Library → Versions**. Nothing is downloaded, and your saved games and settings stay where they are. Only one version is kept, and only if you update Suspect Native from launcher 3.3.1.
- **Why it closed** — If the last game with Suspect Native ended badly, the launcher's first page tells you the cause, if the log gives it, and what to do. If it is not known, it says that too, and lets you create the report to send to us.
- **More shaders before you play** — The game could stop the first time it showed some see-through objects: up to 3.9 seconds in the log of an Arc. Suspect Native now prepares more, to avoid those stops: 329 on our PC, with their variants. If you have never played, they are prepared after your first game. On our PC they did not show in 14 runs, too few to be sure; other cards are still to be checked. It does not remove the other stutters.
- **Recommended for your PC** — A new button in Suspect Native's options. It suggests settings from your card, your memory, your processor and your screen. You see each change before it is applied, and you can undo it. It is a starting point, not a test of your PC.

### What changes in Suspect Native

- **Frame generation above 2x** — If you ask for more than the chosen type makes, F1 tells you that MVFG is built in and makes up to 6x on any card. It is still experimental.
- **More pictures than the screen has room for** — If frame generation makes more than your screen can show, F1 tells you.
- **Counter with NVIDIA's frame generation** — On some cards, NVIDIA does not say how many pictures it showed. The game now asks Windows, and if fewer come than you asked for, you should see it in F1 and F3.
- **Zoom with the wheel** — With the TrueKeys controls, which are the default, and binoculars or a scope, the mouse wheel should zoom in and out without the aim button held too.
- **Resizable BAR** — If it is on but Windows or the driver does not let the game use it, the log no longer sends you to the BIOS. It does not change the frame rate.
- **Log of the game closing** — If the card stops answering, it keeps more data, so that we can look for the cause. It does not prevent it.

### What changes in the launcher

All of this is for Windows, and so is what is said above about going back to the earlier version, why it closed and what is recommended for your PC. In the Linux launcher, only the version number changes.

- **Saved games of other launchers** — **Saved games** shows those it finds on your PC and lets you bring a copy. The originals are not touched.
- **Import folder** — If you choose the data folder of another launcher, the saved games in use come in, and not an old backup.
- **Share your settings** — In **Graphics**, save your graphics options of Suspect Native to a file for another player, or open one of theirs. You see the changes before they are applied, and the file carries nothing of your PC: not the resolution, the memory limits or the keys.
- **Open folder** — In **Saved games** you can open the folder of your saved games, and in **Settings → Folders** that of the game's settings too. They are those of the engine you use.
- **Update both with one button** — It updates the launcher first and then Suspect Native. It comes with launcher 3.3.1, so it will be of use from the next version on.
- **Languages** — The new texts are in every language of the launcher. No native speaker has gone over the translations: if something sounds odd, tell us.

### How to update

This time, each on its own and in this order:

1. Update the launcher first. It offers the update by itself, as before.
2. In **Library → Versions**, update Suspect Native to 3.3.1. Do it with launcher 3.3.1 already open: 3.3.0 asks you to update it first, because it does not keep the version you have, and without it there is no button to go back. Suspect Classic does not have to be downloaded again.
3. The window that prepares shaders will show once more. It only makes what is missing. It took 1 minute on our Ryzen 5 5600X; on an Intel Arc we expect 3 to 8, depending on the processor, not measured. If you do not want to wait, press **Play now**: the rest is made later, and the window may show again until it is done.
4. On Linux, run the installer again, as the [Linux guide](https://github.com/DKSus17/Suspect/blob/main/launcher/linux/README.md) says.

### Tested

On our PC (Windows 11, Ryzen 5 5600X, RTX 3070 with 8 GB, no Resizable BAR):

- **Automatic tests** — Those of the launcher and of Suspect Native all pass.
- **Installing, updating from 3.3.0 and going back to it** — Fine, with the launcher's commands and made-up data: saved games and settings stay as they were, and the launcher keeps the earlier Suspect Native. We also pressed the button to go back, and the one to return to 3.3.1.
- **New buttons, pressed in the launcher's window** — Fine: **Recommended for your PC**, with its undo, and bringing a copy of the saved games of another launcher, with a made-up one.
- **In the game** — 14 runs with VIrage 1.1.2, on January 1, 2027: in the city, over the water and at night in fog, with Series S at 1080p and DLSS Quality. It did not close, and there were no errors.
- **Stops to make shaders** — None in those 14. With 3.3.0 there were 3 in 24 runs, of 0.7 to 1 second. Those are too few runs to be sure that they do not come back, but one of the shaders that stopped 3.3.0 is among those that 3.3.1 makes before you play.
- **Updating a 3.3.0 with its shaders already made** — It made 658 of 115,063 in 1 minute. The next start made none.
- **Frame rate against 3.3.0** — The same: 34.8 FPS on average with both. In the slowest 1%, 25.8 against 24.5, which is within what two equal runs differ by. Four runs of each in the city, in turns, without frame generation.

### Not confirmed

Tell us how these go:

- That the new shaders remove those stops on other cards, and how long preparing them takes on other PCs.
- The zoom with the wheel. We found a cause by reading the code, but nobody has tried it in the game.
- The counter with NVIDIA's frame generation, on the cards where NVIDIA does not give the figure.
- What is recommended for your PC on Radeon, on Intel Arc and on most NVIDIA cards. We only have measurements of an RTX 3070.
- That the saved games of other launchers load in Suspect. The folders match, but we have not loaded any.
- That a game saved with 3.3.1 opens after you go back to an earlier version.
- What was already not confirmed in [3.3.0](https://github.com/DKSus17/Suspect/releases/tag/v3.3.0).

We promise no performance gain: on our PC it runs the same as 3.3.0.

### Known problems

Those of [3.3.0](https://github.com/DKSus17/Suspect/releases/tag/v3.3.0) stay. This version does not fix these either, because we have not yet found the cause, or a fix that works:

- The game closing as you enter its world, on Radeon and Intel Arc cards. If it happens to you, send us the report.
- Odd dots or patches in the reflections on water.
- A trail on cars, or a car that shows double, with FSR.
- A black screen when the game is opened from Steam.
- Textures that take long to arrive, for example when the disk cannot keep up.

### Credits

Suspect Native 3.3.1 is still a modified version of [Darner](https://git.gtahub.st/TrustNo1/Darner) Native v2026.12.28.01 (GPL-3.0-or-later), by TrustNo1 and its contributors. The credits stay as they were in 3.3.0. The complete list is the `NOTICE.md` that comes with Suspect Native.

### Files

| | SHA-256 |
| --- | --- |
| `Suspect-Launcher.exe` | `7fbbc8034f2ae7594c3e30021152c5b96496a4ae6d08093f532a4d04f5e727f7` |
| `Suspect-Classic-3.2.1.zip` | `4c086e18b1c79493988a29424cbe18f4b1da693ece7e1f534b6a1fe1f88f74d5` |
| `Suspect-Native-3.3.1.exe` | `74959b38b20b4047c3021da58a0a2caf16e8dfda3fa2d0e95d50488b768daa87` |

The others are in `SHA256SUMS.txt`. Everything else is as in the notes of [3.3.0](https://github.com/DKSus17/Suspect/releases/tag/v3.3.0), with their credits.
