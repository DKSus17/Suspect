# VIctory Suspect v1.0.1

VIctory Bogdy for NVIDIA cards only, with its own launcher. Smoother than v1.0, with frame generation on every RTX card
and the mod menu on for everyone.

**Smoother play**
- Textures no longer arrive late when the processor is busy: less blurry road when you drive fast, and far fewer
  stutters in busy scenes.
- Ray tracing "Lite" and "Off": characters no longer flicker.

**NVIDIA**
- Frame generation on every RTX card: DLSS 2x on RTX 40 and 50, up to 6x on RTX 50, and FSR 2x on RTX 20 and 30.
- DLSS 5 is asked for on every RTX card. Today NVIDIA's driver only gives it to RTX 50; if NVIDIA opens it to more
  cards, it will work with no update.
- Optional MFG Unlocker (unofficial, not included): you choose your own file, and the launcher shows its path, SHA-256 and
  whether it is signed. Only one frame generator runs at a time.
- Ray Reconstruction and DLSS 5 have their own controls in the launcher and in F10.
- Frame generation starts afresh after a stutter of over 100 ms, a resize or a skipped frame, and DLSS after a menu, a
  loading screen or Alt+Tab: fewer smeared frames.

**Launcher**
- Mod menu (Bogdy Menu 1.0.0, by ByBogdy) on for everyone: in the game, press F2. You can turn it off in Mods.
- Start without the launcher: Settings > "Start without the launcher" makes a desktop shortcut, and Steam (Big Picture
  too) can start the game with `--play` in its launch options. If a new engine first needs its shader preparation, the
  launcher opens to show it and the game starts when it ends.
- 13 languages: English, Spanish, French, Brazilian Portuguese, Russian, German, Romanian, Arabic, Italian, Turkish, Polish,
  Simplified Chinese and Japanese.
- Four performance profiles, benchmarks fixed to the exact build they ran, the F9 monitor at the top centre, help with
  NVIDIA's files, and ultrawide (21:9 and 32:9).

**F9 and F10**
- F9 shows real and generated FPS apart, the FPS on screen and the measured multiplier. Nothing is estimated: what
  cannot be counted shows "—".
- F10 says why a row does nothing, and a "Working now" line shows what really runs.

**What we have measured** (one session per PC, real FPS, without frame generation's frames)
- RTX 3070 with a Ryzen 5 5600X, 1080p, DLSS Quality: 26 to 30 depending on how busy the scene is. 20 stutters a minute,
  against 47 with the first beta of this version, which ran like v1.0.
- RTX 5080 with a Ryzen 7 9850X3D, 4K, DLSS Balanced and frame generation 2x, capped at 40: 38, and one stutter of over
  100 ms in 12 minutes.
- The first start of a new version prepares the shaders: 3 minutes on that RTX 5080, 8 on the RTX 3070.

**What still fails**
- On PCs whose processor is the limit, the road can still look blurry for a moment, less than before.
- There is a freeze of about a second when the world loads.
- Multi Frame Generation (3x or more) has not been tried by us.
- The 11 new languages are machine translations, reviewed once: native speakers, tell us what reads wrong.
- The programs are not signed: Windows may warn you when you open them.

**Install**: download `VIctory-Suspect-Launcher.exe`, open it and press "Download engine" in Versions. Coming from v1.0, just
replace the launcher: your settings, saved games and NVIDIA's files stay. The other steps are in `README.txt`.

**Problems and support**: https://www.patreon.com/suspectproject

Licence: GPL-3.0 or later. The source code is in this repository. Based on VIctory Bogdy V2.5.0; every credit is in
`NOTICE.md`. Not related to Rockstar Games, Take-Two, Microsoft or NVIDIA.
