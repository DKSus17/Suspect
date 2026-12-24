## v2.1.0 · Automatic adjustment, settings codes and saved games

We checked almost everything new with automatic tests. On an RTX 3070 we have also tried in the game, with a script, the start, the monitor, F9, F10, the automatic adjustment, the codes, the comparison and the search for the option that spoils the picture. The rest has not been tried by playing. What nobody has confirmed yet is listed at the end.

### New

- **Automatic adjustment** — F10 → **Optimize for my PC**. Choose the FPS you want, stand still in a quiet place and press **Start**. In one to three minutes the game measures your settings and tries other upscaler modes and draw distances. The picture stops for a moment a few times. It counts only the game's own frames, never generated ones. Your settings come back at the end, and nothing is saved until you press **Apply**. If the FPS are out of reach, it says so. The result is for that place: a busy street can run slower.
- **Settings as a short code** — Copy yours, or use another player's, in F10 → **Display** or in the launcher under **Settings → Presets & copies**. You see the changes before you apply them, and you can undo them. Resolution, FPS limit, VSync, HDR, memory limit, DLSS 5, language and controls are not in the code.
- **Before and after in one picture** — Prepare a change in F10, stand still and press **Compare** in **Benchmark**. In some 12 seconds you get a picture with half of the scene before and half after, the same place enlarged, and the FPS of each. It goes with your screenshots. Then F3 swaps the two as you play; you can choose another key, or none, under **Monitoring**. Frame generation, and what needs a restart, cannot be compared.
- **Find which option spoils the picture** — F10 → **Image**. Go where something looks wrong and start it. The game changes a few options at a time and asks if it looks better. It names an option only after it looked better twice. It only finds what comes from one or two of the options it can try without a restart. Nothing is saved until you choose.
- **Copies of the saved games** — The launcher makes one after each session with something new, also if the game closed by itself. They are in **Library → Saved games**, by day. Going back to one brings the game's settings of that moment too, and copies what you have now first. The copies are on the same drive: keep another one elsewhere if you want to be safe from a broken disk.
- **Prepare the shaders without you** — In Play, press the name of your graphics card and then **Prepare shaders now**. It can tell you when it ends, or turn the PC off after 60 seconds that you can cancel. It turns the PC off only if everything was saved. It makes the shaders needed to reach the game's menu; the rest are made as you play.
- **5.1 and 7.1 sound** — With 5.1 or 7.1 speakers the game mostly uses only the two front ones. The engine can now ask it for the centre, the subwoofer and the surround speakers too. First choose your speakers in Windows: Windows+R, `mmsys.cpl`, **Playback → Configure**. Then choose **Sound output → Surround (5.1 / 7.1)** in F10 → **Game** or in the launcher's settings, and start the game again. If you do not choose it, the sound is that of 2.0.1. It needs a real centre speaker: if the voices are missing, go back to **Game's own**. F10 and F9 in Developer show what is really playing.
- **Kerosene 0.14.0** — Another mod menu, by ACDevkit, as an optional download in **Mods** (10 MB, from its author's GitHub). Story mode only. It needs SUSPECT Menu in the engine and it is installed turned off. Frame generation may not work with it. We have not tried it in the game.

### Changed

- **Keys** — **Restore keys** goes back to the Standard layout, and **Your keys from 1.x** brings those back, also if you had already updated. A layout chosen in the launcher now replaces the keys saved in F10. Both menus say which control setting of the game each layout is for. R reloads in the Classic layout.
- **Alt in minigames** — While you hold Alt, the right stick stays where you leave it with the mouse. A double tap keeps it so without holding the key; another double tap gives the camera back.
- **DLSS 5 Neural Rendering (experimental)** — The model now gets a normal display picture in place of the game's raw HDR light. It still needs a file from NVIDIA that is not included. A new engine takes the model files you put in an earlier one. DLSS 5 is not the DLSS upscaler: you can turn off DLSS 5 alone and DLSS keeps working.
- **DLSS 5, a second way (experimental)** — F10 → **NVIDIA and upscaling** → **Where Neural Rendering works**. **The game's light**, the default, works before the game's exposure and colours. **The finished picture** works on the image as you see it: try it if colours or lights look wrong with the first one. It may also change the game's interface. It needs a restart. We have not seen either on an RTX 50 yet, so tell us which one looks better.
- **Picture modes** — Each one says what it does with your resolution before you choose it. Three of them set 2560×1440, and tell you so; the others keep the one you chose.
- **Monitor** — The monitor chosen in the launcher is now the one where the game opens. Before, it usually opened on the primary one. Changing to a window with Alt+Enter is also kept for the next start.
- **HDR** — **HDR Paper White** now changes the HUD and the menus at once too. **HDR Peak Brightness** can go back to your display's own value without a restart.
- **Options** — F10 and the launcher no longer offer what does nothing in this engine, and say when an option needs another one or an NVIDIA card. **Shader replacements** is gone: with it on, the game could fail to start.
- **NVIDIA cache button** — It no longer deletes the game's shaders.
- **Memory** — The launcher warns you when less than about 18 GB are free between memory and page file. You can still play. If Windows refuses to read a file because memory is short, the engine waits and tries again.
- **Loading on cards with little memory** — While it loads, the game can use all the memory set aside for its textures. It may stutter instead.
- **First run** — The game now waits for the shaders of the ground and of three character details that are drawn only once. Before, those parts could be left undrawn.
- **Ray Reconstruction** — It keeps the main view's data when a mirror or the glass of a door is on screen.
- **Beer RR** — On 8 and 10 GB cards it never ran, although F10 showed it as on. F10 now says whether it is really running and, if not, why. On those cards it stays off and you see the normal reflections. There is a way to try it: see **Not confirmed**.
- **Icons with frame generation** — The icons that float over places in the world ran half a step ahead of the picture and seemed to jump. They now move with it. We have seen it in the game, on an RTX 3070, with FSR and MVFG at 2x. Nothing changes with NVIDIA's through Streamline or with XeSS: they place the interface themselves.
- **Beer RR with frame generation** — With both on at once, Ray Reconstruction could turn itself off after a few frames, and the image was no longer stable. It happened with every generator but NVIDIA's through Streamline and XeSS. Corrected and checked with automatic tests; we have not seen it while playing yet.
- **HUD on ultrawide screens** — **HUD Placement**, in F10 → **Game**, shows where it really is, and you can choose **Centered** directly.
- **Linux (experimental)** — The launcher starts the 2.x engines with their own settings and shader cache. Before PLAY it says what is missing, with the command for your distribution. `victory-suspect-launcher --doctor` prints what a report needs, without folders or your user name. Ray tracing on NVIDIA cards has changes under test.

### Not confirmed

- **DLSS 5** has not been seen on an RTX 50 with these changes. We do not know if they remove burnt lights and wrong colours.
- **Shadows with frame generation**: the shadow of something that moves comes out soft or double in the generated frames, and it can seem to jump. If it bothers you, turn frame generation off in F10. Icons can still jump with NVIDIA's through Streamline and with XeSS.
- **Pink squares and flicker at night** may still be there. The order in which distant windows and night reflections are drawn has changed; we do not know yet if that changes the flicker.
- **NVIDIA frame generation on RTX 40 and 50**: frames now go out through a queue of their own, for less stutter. We have not tried it on any RTX 40 or 50: tell us if it runs better or worse. To go back to the old way, open **Settings → All options → Variables for testing** in the launcher, add the variable `SUSPECT_SL_PRESENT_QUEUE` with the value `0` and restart the game.
- **Changing the upscaling or the resolution while playing, on 8 GB cards**: now and then FPS can fall to 2 or 3 and stay there. It can also happen while you search for the option that spoils the picture. If it does, close the game and open it again. We changed how the memory is let go and it did not come back in our last test, but we do not call it fixed.
- **Minigames** still need Alt. We do not know if all of them can be finished with keyboard and mouse.
- **Cards of 6 to 8 GB**: we need to know if loading ends without the game closing.
- **Beer RR on 8 and 10 GB cards**: we have only seen it run on one RTX 3070 with 8 GB, standing still, at 1080p with DLSS on Quality. We have not seen it in rain, by the sea, while driving or on a 10 GB card. To try it, open **Settings → All options → Variables for testing** in the launcher, add the variable `SUSPECT_RR_RAW_SHARED_POOL` with the value `1`, turn Beer RR on and restart the game. Tell us what F10 says under **Running now** and how water, glass and wet ground look, best with a screenshot. To go back to the normal reflections, remove the variable and restart.
- **5.1 and 7.1 sound**: we have not heard it on real speakers. Tell us what F9 says and which speakers sound.
- **Linux**: nobody has tried 2.1.0 there yet.
- **The first start** with an empty cache is still long: half an hour or more.

### Install

Make a copy in **Library → Saved games**. Update the launcher first, then use **Library → Versions** to install the **v2.1.0** engine and check that it says **In use**. Keep your AppData folder: it has your saves, your settings and your shaders. To install by hand, put `VIctory-Suspect-Engine-2.1.0.zip` beside the new launcher, without extracting it. To go back, press **Use** on v2.0.1. The steps are in `README.txt`.

[Discord](https://discord.gg/fN5pAaDZgJ) · [Fluxer](https://fluxer.gg/yH120KAu) · [Patreon](https://www.patreon.com/suspectproject)

GPL-3.0-or-later · larp-more-better v0.8.1, with later fixes of it and of VODKA v0.9.0 · VISE 0.9.5 by letilav0 (MIT) · NOTICE.md
