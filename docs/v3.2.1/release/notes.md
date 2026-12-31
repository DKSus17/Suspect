## v3.2.1 · The whole screen lit on Intel Arc, and fixes for Radeon and frame generation

A version of fixes for the launcher, Suspect Native and Suspect Classic. In Suspect Classic only one thing changes: MVFG.

### What changes in Suspect Native

- **MVFG under your car** — If you drove with the camera looking back, a light strip of asphalt flickered under your car. Fixed.
- **Frame generation with few FPS** — F1 warns you when it works from fewer than 20 real FPS, which is when the generated pictures come out broken. It is only a warning: what you chose stays.
- **Hair as before** — **F1 > Picture > Finer hair with DLSS** is a new switch. Turn it off and hair looks as it did before 3.2.0. It is on by default.
- **Intel Arc, on Windows: the lamps** — They light the whole screen and not only its left part. A tester with an Arc B580 has confirmed it.
- **Intel Arc, on Windows: the game closing when the world loads** — There are several fixes for the B series. That same tester now gets in and plays.
- **Intel Arc, on Windows: the water** — With ray tracing off, reflections came out in blocks. This version has a fix that nobody has seen on an Arc yet.
- **Radeon RX 7000, on Windows** — The game could freeze after a few minutes. This version has a fix, not confirmed. With it, power lines far away can look thinner or have gaps.
- **Radeon, on Windows: car lights and rain** — A fix, not confirmed, for the flashes in the lights of cars and, on RX 6000, for the coloured stripes in the rain.
- **Radeon, on Linux** — On RX 7000 and later, glass and signs should no longer flicker in green and red.
- **Ray Reconstruction on NVIDIA** — With a mirror in view, the card's memory kept filling up. Fixed.
- **RAM→VRAM texture cache** — Its queue grew without end while you played. Fixed.
- **With ray tracing off** — At night there should no longer be dark flashes, frames in which the light went away.
- **Controller mods** — A mod that changes the game's controller code could keep the game from starting. It no longer does.
- **Shaders made again at every start** — If another program, an antivirus for example, had the file of the compiled shaders open, Suspect Native made them all again, with stutters. Now it reads it all the same; only the new ones made in that session are not saved.

### What changes in Suspect Classic

- **MVFG under your car** — The same fix as in Suspect Native. Nothing else changes.

### What changes in the launcher

- **Saved games, both ways** — In **Library → Saved games** you can bring the other engine's to the one in use, or take yours to the other. If newer ones would be replaced, it warns you, and a copy of them is kept first.
- **MFG Unlocker on a PC with two graphics cards** — It now goes by the card the game runs on.
- **Reset all, in Suspect Native's options** — If something fails halfway, the copies that **Undo** uses are no longer left mixed.
- **Benchmarks** — It uses VIrage 1.0.1, with PortWatch's profiles: Series X (4K, ray-traced shadows on Ultra) and Series S (1080p, on Low). Each PortWatch test takes about 24 minutes. Keep the game in front, because VIrage takes pictures of it. Series X results made with 1.0.0 cannot be compared with the new ones. If you already had VIrage, it has to be downloaded again (3.7 MB).

### How to update

1. Update the launcher first. It offers the update by itself, as before.
2. In **Library → Versions**, update the engine you use to 3.2.1. Suspect Classic is a download of about 380 MB.
3. Leave the first start of Suspect Native open. How long it takes depends on your card:
   - Intel, on Windows: all the shaders are prepared again, and it takes a while.
   - Radeon: a part of them is made again. On Linux, RX 7000 and 9000 cards prepare them all once more.
   - NVIDIA: if you come from 3.2.0, the shaders are not made again.
4. In that start, Suspect Native writes its own program on your PC, `suspect-native.exe`. It is ours, but it is not signed: your antivirus may warn about it.

With Suspect Classic, if you come from 3.1.0, you do not wait for the shaders again.

### Tested

On a PC with Windows 11, a Ryzen 5 5600X and an RTX 3070 with 8 GB:

- On an installation of 3.2.0 with its shaders already made, neither engine made them again.
- VIrage 1.0.1's quick test, on Series S and from the launcher, was completed and validated with Suspect Classic and with Suspect Native. Both looked right and closed with no errors.
- A whole PortWatch test with Suspect Native, on Series S: completed and validated.
- Suspect Native runs as fast as in 3.2.0: 31.7 FPS now and 31.6 before, at 1080p with DLSS Quality. One run of each, without the VIrage setting that slows it down (see Known problems).

And on a tester's PC with an Arc B580, on Windows, with a test version of 3.2.1: the whole screen was lit, and the game ran for 14 minutes and closed with no problems.

### Not confirmed

These changes are in 3.2.1, but nobody has confirmed them in the game yet. Tell us how they go:

- MVFG under your car: our tests get that case right, but we have not driven looking back in the game to see it.
- Intel Arc: the water with ray tracing off. Nobody has tried the A series.
- Radeon, on Windows: the freeze on RX 7000, the lights of cars, and the rain on RX 6000.
- Radeon, on Linux: the glass and the signs. The fix comes from a tester.
- Ray Reconstruction with a mirror in view: no tester has tried it.
- With ray tracing off, the dark flashes at night.
- The file of the compiled shaders open in another program: it works in our tests, but we have not seen it on the PC that told us about it.
- The RAM→VRAM texture cache and the controller mods: only our automatic tests have tried them.
- In the launcher, the MFG Unlocker with two cards and a reset that fails halfway: only our automatic tests have tried them.
- VIrage 1.0.1: we have not done a whole PortWatch test with Suspect Classic, or on Series X.
- What was already not confirmed in [3.2.0](https://github.com/DKSus17/Suspect/releases/tag/v3.2.0).

We promise no performance gain.

### Known problems

- With MVFG, in both engines, a light strip can still show under **other** cars while they move, and signs very close to you can come out broken.
- On Intel Arc, with Suspect Native: few FPS (a B580 stays at about 25 at 1080p, in the only measurement we have), wrong light with ray tracing on, and areas that are too bright at sunset.
- On Linux with a Radeon, Suspect Native runs at about 5 FPS. There is a fix inside, but it is off, because it can freeze the picture after some minutes.
- On Linux with NVIDIA, Suspect Native can stop the card, and it stutters. There is no fix.
- On an RX 9070 XT, a tester saw light flicker on the glass of some cars, and shadows under cars that sometimes disappear. We do not know whether 3.2.1 changes it.
- On an RTX 50, a car's windshield may look odd. It comes from the effect we leave out so that the game does not close.
- In Suspect Native, until all the shaders are made, the game may stop for some seconds the first time it shows something.
- In Suspect Native at 3840x2160, the HUD can flicker or show double if you turn frame generation on while playing. Restart the game once.
- In Suspect Native, FSR frame generation at 4K on a card with 8 GB lowers the frame rate a lot. At 1080p it works well.
- In Suspect Native with a 21:9 or 32:9 picture, the dark strip behind the map's tabs does not reach the sides.
- After a start from Steam in which the launcher opened, Steam shows the game as running until you close the launcher.
- Suspect Classic stutters when driving very fast.
- In Suspect Native, VIrage with its own settings can give figures well below what you see while playing. With Suspect Classic, it does not start if Suspect's data folder is inside a folder named mods, plugins or mfg.
- Series X takes a lot of memory: with 16 GB, close other programs. It is not validated without a 4K screen.

### Credits

Suspect Native 3.2.1 is still a modified version of [Darner](https://git.gtahub.st/TrustNo1/Darner) Native v2026.12.28.01 (GPL-3.0-or-later), by TrustNo1 and its contributors. New in this version:

- **Intel Arc** — The lamps, the water and most of what keeps the game from closing, by OreoFR for Mandy. A part of it goes back to MaxiMaster3557 (cnf-larp-arc-b580) and Zum0DePapaya. Going on with the shaders after the card stops, by underlight3d for Mandy, from an idea of Coroq's.
- **Radeon** — What is new on Windows, from Xiaohu Launcher by larpxiaohu, which names ButterCream and Clancy, by ka1qux, among its sources. The glass on Linux, by one of Suspect's testers, who is named in `NOTICE.md`.
- **From Darner, after the version ours is made from** — The mirror with Ray Reconstruction, by Zenka. The texture cache, the light with ray tracing off and the controller mods, by its contributors.
- **Launcher** — The MFG Unlocker with two cards, by rohKane. The reset, by sikrohytv125.

All of these projects are GPL-3.0-licensed. The complete list is the `NOTICE.md` that comes with Suspect Native.

### Files

| | SHA-256 |
| --- | --- |
| `Suspect-Launcher.exe` | `e87ea2e0e9ba3707d9dcca0cd4dea7570890abc12e9df18663de0d87b8e3ae0b` |
| `Suspect-Classic-3.2.1.zip` | `4c086e18b1c79493988a29424cbe18f4b1da693ece7e1f534b6a1fe1f88f74d5` |
| `Suspect-Native-3.2.1.exe` | `6b4cf2c76922b0bed9bd8e60c0f54fb98de20d38a0388364f74d4e219c13a1a6` |

The others are in `SHA256SUMS.txt`.

Everything else is as in the notes of [3.2.0](https://github.com/DKSus17/Suspect/releases/tag/v3.2.0), [3.1.1](https://github.com/DKSus17/Suspect/releases/tag/v3.1.1), [3.1.0](https://github.com/DKSus17/Suspect/releases/tag/v3.1.0) and [3.0.0](https://github.com/DKSus17/Suspect/releases/tag/v3.0.0), with their credits.
