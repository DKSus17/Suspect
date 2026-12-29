## v3.1.0 · More settings for Suspect Native, VIrage and Suspect Boost

The launcher, Suspect Classic and Suspect Native, all three at 3.1.0.

### Launcher

- **Suspect Native's options in the launcher** — With Suspect Native chosen, the Graphics, Display, NVIDIA and Performance pages show and change its options, in the launcher's thirteen languages. Nothing changes by itself.
- **PS5 Pro profile for Suspect Native** — One button: DLSS Balanced (FSR without DLSS), 2x frame generation, ray tracing, high shadows and reflections, and the Series X picture. It has no RT Ultra and no hair shadows. It asks first and keeps a copy of your options. With 8 GB and a 4K output, turn frame generation off afterwards (see Known problems).
- **VIrage in Benchmarks** — [VIrage](https://github.com/VIrage-bench/VIrage), an open benchmark made by another project (GPL-3.0-or-later), the same for both engines.
- **Suspect Boost** — Off by default. Before the game it closes the programs you tick, to free RAM and graphics memory, and can open them again afterwards. **Smart** acts only when memory is short; **Custom** always closes what you tick. It closes them as their X does: a program that asks whether to save stays open, but one that does not ask loses what was unsaved. It never closes Windows, the antivirus or other protected programs.
- **First page** — It says Suspect, not the game's name.

### Suspect Native

- **More settings** — In F1: your own key to open the menu, a frame limit while another window is in front, and the monitor the game opens on. Fog and smoke filter and Water reflections filter, both off until you turn them on.
- **DLSS model on RTX 20 and 30** — Model K in Quality and Balanced, if you have not chosen one.
- **Textures** — With DLSS or FSR they are read at the detail the game asks for: leaves, buildings and the ground come out sharper than in 3.0.1. Gratings and cloth may shimmer a little in motion. On cards with 8 GB at 3840x2160 surfaces are read one level less fine, to spare memory. For the full detail, choose Auto (DLSS) in F1 > Picture > Texture LOD bias and restart the game.
- **Card memory** — Textures that are no longer seen have a limit and do not fill the card.
- **Pauses** — Fewer pauses when you go back to places you have already been; new places may still have them. Trees and other things that begin to fade no longer vanish for a few frames. On auto, frame pacing gets to your PC's rate within seconds.
- **Shadows and light** — With ray-traced sun shadows above low, trees cast the shadow of their leaves and not of whole squares. Fixes for lamps' ray-traced shadows, dark squares in sunlight, leaves at night and pictures more than 4096 pixels wide.
- **Frame generation** — F1 says how it stands and why there is none. With FSR, the car's shadow is no longer drawn twice on the road. Checked with FSR 2x at 1080p on an RTX 3070.
- **Crashes** — Fixed: shortly after a teleport, with some shadow options raised, and several that Suspect Classic already guarded against (add-on cars, very full scenes, interiors, menus and more). The mouse works again after you come back to the game, and Windows' Sticky Keys question no longer opens over it.

### Suspect Classic

- **Frame generation** — With Auto (VRR) it no longer stays at 1x. A generation that is refused no longer holds the frame rate at half. MVFG no longer stops the game for about two seconds the first time it is turned on. The menu says when no generated frame is being shown, when the card gives less than asked, and why your MFG Unlocker was not loaded. Only MVFG and FSR have been checked, in Classic on an RTX 3070.
- **Weather** — A fix for the game's clock being taken for stopped (reported by a player; not yet seen working in the game).

### VIrage in Benchmarks

- **Two tests** — A quick one, a 60-second route (about 1 min 30 s), and the reference one, with VIrage's seven passes, each after a warm-up flight (about 24 min). The PortWatch choice is those same seven passes without the warm-up (about 12 min).
- **Downloaded when you ask for it** — It is not inside the launcher. It is 3.5 MB.
- **The first test is long** — The cache your engine already has is copied for VIrage (about 5 GB per engine, or as much as yours takes). If you have not played with that engine before, the engine has to get ready first and it takes much longer. **Storage** lets you delete those copies.
- **Series X is validated only on a 4K screen** — On a smaller one the test ends, but it is not validated.
- **Results are not uploaded by themselves** — **Export to PortWatch** copies the files to a folder; you send them yourself, and PortWatch decides whether it accepts them.
- It needs DLSS or FSR. The test uses no frame generation and no motion blur, and does not change your settings, mods or saved games.

### How to update

1. Update the launcher. It offers the update by itself, as before.
2. In **Library → Versions**, install Suspect Classic 3.1.0 and update Suspect Native to 3.1.0, whichever you use. VIrage needs the engine at 3.1.0.
3. The first time you open Suspect Native 3.1.0, it prepares part of its programs again. It can take several minutes: leave it open.

### Tested

On one PC with Windows 11 and an RTX 3070 with 8 GB:

- The quick Series S test from the window, with both engines: completed and validated.
- The first test of Classic with no VIrage cache: it copied the player's, ended and was validated.
- The seven passes (PortWatch) from the window, Series S, with both engines: completed and validated. Series X: they end, not validated on a 1080p screen.
- Reference test (seven passes), Series S, with Suspect Classic: completed, with the profile validated. VIrage's seal shows NON-COMPLIANT only because it could not check frame generation. The Reference test has not been tried with Suspect Native.
- Options set in the launcher: the 46 settings of the PS5 Pro profile and three others reach Suspect Native when it starts.
- Installing from nothing, updating from 3.0.1 and going back, with test data: saved games, settings, mods and screenshots stay the same. The download from GitHub can only be checked once it is published.

### Known problems

- Suspect Classic stutters when driving very fast. 3.0.0 does the same.
- In Suspect Native, some Radeon RX 9000 cards can show a grid of blue dots over sky, fog and dark places. It happens in 3.0.1 and is not fixed. For one player, starting the game again takes them away for a while.
- Series X takes a lot of memory. On our PC with 16 GB, the seven-pass test with Classic left Windows with almost no free memory: close other programs.
- Series X is not validated without a 4K screen.
- In Suspect Native, with the built-in MFG Unlocker and Streamline, an RTX 40 stays at 2x; F1 says what to pick for more.
- VIrage with Suspect Classic does not start if Suspect's data folder is inside a folder named mods, plugins or mfg.
- In Suspect Native, FSR frame generation at 4K on a card with 8 GB lowers the frame rate a lot, and the game takes a while to recover once it is off. At 1080p it works well.
- In Suspect Native, VIrage with its own settings can give figures well below what you see while playing. It comes from how the benchmark measures; it does not happen while playing. We have not seen it in Classic.

### Not confirmed

- DLSS frame generation (RTX 40 and 50), with either engine.
- Radeon (and Intel) cards.
- Suspect Boost in a real game session and with everyday programs. With test programs it closed and opened again only what was ticked; if one does not close, the game waits a few seconds (8 at most) and starts anyway. We do not know how much it helps while playing.
- VIrage on AMD, Intel, RTX 40 and RTX 50 cards. Series X on a 4K screen.
- The new filters in motion, with smoke or rain.
- Nothing was tried on Linux.
- We promise no performance gain.

### Files

| | SHA-256 |
| --- | --- |
| `Suspect-Launcher.exe` | `0a2e3d3b6ce81a790b719a1317ad1b19ab6b88e144b3e3aa94adc921c7050ce3` |
| `Suspect-Classic-3.1.0.zip` | `d73799c38733a78cdb1904029cbab50679db32313f56635da717a8e3b1265e13` |
| `Suspect-Native-3.1.0.exe` | `2b36eb771b47fa498ed99799674bdde06953fbe156755de94eacb00a67f106b0` |

The others are in `SHA256SUMS.txt`.

Everything else is as in the [notes of 3.0.0](https://github.com/DKSus17/Suspect/releases/tag/v3.0.0), with its credits.
