SUSPECT 3.3.1
=============
(Español: LEEME.txt)

A launcher for Windows with two engines that run your own copy of the game. It is free and open source.
No game files are included here.

v3.3.1 · Go back to the earlier Suspect Native, know why it closed, and prepare more shaders before you play

- The launcher and SUSPECT NATIVE go to 3.3.1. SUSPECT CLASSIC stays at 3.2.1: it is the same file, and you do not
  download it again.
- Go back to the earlier version: If an update of Suspect Native runs worse for you, close the game and press "Go back
  to" in Library > Versions. Nothing is downloaded, and your saved games and settings stay where they are. Only one
  version is kept, and only if you update Suspect Native from launcher 3.3.1.
- Why it closed: If the last game with Suspect Native ended badly, the launcher's first page tells you the cause, if the
  log gives it, and what to do. If it is not known, it says that too, and lets you create the report to send to us.
- More shaders before you play: The game could stop the first time it showed some see-through objects: up to 3.9 seconds
  in the log of an Arc. Suspect Native now prepares more, to avoid those stops: 329 on our PC, with their variants. If
  you have never played, they are prepared after your first game. On our PC those stops did not show in 14 runs, too
  few to be sure; other cards are still to be checked. It does not remove the other stutters.
- Recommended for your PC: A new button in Suspect Native's options. It suggests settings from your card, your memory,
  your processor and your screen. You see each change before it is applied, and you can undo it. It is a starting point,
  not a test of your PC.

In SUSPECT NATIVE:
- Frame generation above 2x: If you ask for more than the chosen type makes, F1 tells you that MVFG is built in and
  makes up to 6x on any card. It is still experimental.
- More pictures than the screen has room for: If frame generation makes more than your screen can show, F1 tells you.
- Counter with NVIDIA's frame generation: On some cards, NVIDIA does not say how many pictures it showed. The game now
  asks Windows, and if fewer come than you asked for, you should see it in F1 and F3.
- Zoom with the wheel: With the TrueKeys controls, which are the default, and binoculars or a scope, the mouse wheel
  should zoom in and out without the aim button held too.
- Resizable BAR: If it is on but Windows or the driver does not let the game use it, the log no longer sends you to the
  BIOS. It does not change the frame rate.
- Log of the game closing: If the card stops answering, it keeps more data, so that we can look for the cause. It does
  not prevent it.

In the launcher (all of this is for Windows, and so is what is said above about going back to the earlier version, why
it closed and what is recommended for your PC; in the Linux launcher, only the version number changes):
- Saved games of other launchers: "Saved games" shows those it finds on your PC and lets you bring a copy. The originals
  are not touched.
- Import folder: If you choose the data folder of another launcher, the saved games in use come in, and not an old
  backup.
- Share your settings: In "Graphics", save your graphics options of Suspect Native to a file for another player, or open
  one of theirs. You see the changes before they are applied, and the file carries nothing of your PC.
- Open folder: In "Saved games" you can open the folder of your saved games, and in Settings > Folders that of the
  game's settings too. They are those of the engine you use.
- Update both with one button: It updates the launcher first and then Suspect Native. It comes with launcher 3.3.1, so
  it will be of use from the next version on.
- Languages: The new texts are in every language of the launcher. No native speaker has gone over the translations: if
  something sounds odd, tell us.

- To update: the launcher first, then SUSPECT NATIVE, in Library > Versions. The order matters: launcher 3.3.0 does not
  keep the version you have, and without it there is no button to go back.
- The window that prepares shaders will show once more. It only makes what is missing. It took 1 minute on our Ryzen 5
  5600X; on an Intel Arc we expect 3 to 8, depending on the processor, not measured. If you do not want to
  wait, press "Play now": the rest is made later, and the window may show again until it is done.

v3.3.0 · Prepare the shaders without opening the game, change the keys from the launcher, and many changes for Radeon and Intel

- The launcher and SUSPECT NATIVE go to 3.3.0. SUSPECT CLASSIC stays at 3.2.1: it is the same file, and you do not
  download it again.
- Prepare shaders now: With Suspect Native, this button of the launcher makes the shaders without opening the game. It
  shows how far it is, can be cancelled without losing what is made, and can turn the PC off when it ends. If you have
  never entered the game's world, it can only prepare a part.
- The keys, in the launcher: Settings > Controls has 69 actions of Suspect Native: on foot, at the wheel, with the
  camera and in the menus. Click one and press the new key. If it is already in use, it tells you and lets you swap
  them.
- Suspect Native in the Linux launcher: It can now install it and open it with Proton, with Radeon and Intel Arc cards
  too. It is the first version, and we have not opened it on Linux yet: if you try it, tell us.
- If a shader closes the game: If the driver closes the game while it makes a shader, the next start tries that one
  alone, to leave out only the one that fails.

In SUSPECT NATIVE:

On every card:
- Shaders with 16 GB of RAM: The game keeps more shaders while there is free memory. Before, it threw away some it was
  about to need, and made them again.
- A full card: With 16 GB of RAM, textures no longer in use can now leave the card too when it fills up.
- The game closing after very slow frames: If three frames in a row took long, the game could close on purpose. Suspect
  Native now steps over that stop.
- Water at night: It could take light from another time of day. We have fixed one cause; if you still see it, tell us.
- Reflections without Ray Reconstruction: We have changed the filter that cleans them, so that they crawl less. It has
  yet to be compared in the game.
- Black squares: Behind blinds and on narrow pieces the light could be missing. We have changed how those places are
  lit; it has yet to be seen in the game.
- Power lines: Since 3.2.0 they looked too thick. They are thin again, and those farthest away can hardly be seen.
- Skin beside clothes: With DLSS or FSR, small blocks showed there at some picture sizes. The game now avoids nearly all
  of those sizes; it has yet to be seen in the game.
- Textures made while you play: The ground, tattoos and clothes wait until they are finished before they are drawn.
- Mouse: If another program takes it, an overlay for example, the game takes it back by itself.
- Motorbikes with the keyboard: Left Shift leans forward and left Ctrl leans back.
- DualSense: When a trigger or the light changes, Suspect no longer tells the fine vibration to stop.
- F1 and F2 explain more: With NVIDIA's frame generation and VSync, they tell you how many real frames the screen leaves
  and what to change. Before, they blamed the processor.
- Calmer reflections with DLSS: A new option in F1 that brings down the points that flash on glass and floors. It is off
  by default, and does nothing with Ray Reconstruction. It is in Expert mode and in the search.
- After the card stops: The next session is somewhat slower, because it writes down what happens. The game now tells you
  so.
- DLSS 5: If the card stops for another reason and the report proves it, it is no longer turned off at the next start.
- The menu in your language: In Czech, French, German, Italian, Polish, Russian, traditional Chinese and Turkish, a good
  part of the F1 menu was in English. It is now in yours, and so is what was missing in Brazilian Portuguese and
  simplified Chinese. No native speaker has gone over it: if something sounds odd, tell us.

NVIDIA:
- Shadows of lamps at High and Ultra, on Windows: Beside a spotlight, the edge of the shadow came out in grey and black
  steps. It no longer does. We have seen it on an RTX 3070.
- RTX 40: DLSS in Quality and Balanced uses model K, which is lighter than M. We have not tried it on an RTX 40. In
  motion, the picture may be a little softer. "DLSS model > M" in F1, in Expert mode, brings the earlier one back, and
  if you had already chosen one, it stays.

Radeon, on Windows:
- RX 7000: coloured squares on the ground: Two changes against them, not yet confirmed on an RX 7000. One turns the
  RAM→VRAM texture cache off in Auto. If you choose a size, it counts.
- The game closing or freezing: Several changes in ray tracing and in how the shaders are made, to avoid it. They are
  still to be confirmed on a Radeon.

Radeon, on Linux:
- Very few FPS: Suspect Native stayed at about 5 FPS. The fix, which a tester measured, came turned off. Our launcher
  now turns it on by itself, although we have not tried that on Linux yet. If you use another one, put
  radv_wait_for_vm_map_updates=true in front of what starts Proton.

Intel:
- Graphics of the Core Ultra 300: They get the same change against the game closing as Arc cards of the B series.
  Somebody has yet to confirm it.

In the launcher:
- Frame generation and VSync: In Suspect Native's options, the notice of how many real frames the screen leaves is also
  there at 2x and on RTX 40 cards.
- GTX 16: Before Suspect Classic is downloaded, the launcher recommends Suspect Native: in Suspect Classic the light
  indoors comes out wrong.
- Resizable BAR: It only sends you to the BIOS if it really is off.
- Messages in your language: Those of the saved games, the copies and the update are whole in yours.
- Updating the launcher and Suspect Native together: The launcher's button no longer goes away when the engine is
  updated.
- Downloads: They go on from where they were if the connection drops, and they are cancelled at once.
- Reports: They say where Suspect Native stopped, and the advice no longer sends you to options that only Suspect
  Classic has.
- Two graphics cards: With a Radeon or an Arc as the main one and an NVIDIA card second, the options should be those of
  the card that draws. We have no such PC to try it on.
- Linux: "Saved games" can now bring those of one engine to the other, and the reports leave out what other players
  write online. We have not opened it on Linux yet.
- PS5 Pro profile: It is there with any card on which Suspect Native uses ray tracing, Radeon and Arc cards too. On
  those without DLSS, it leaves the FSR quality and the frame generation you have chosen as they are.
- If you already played with Suspect Classic: Suspect Native makes use of the list of shaders it gathered, and so
  prepares more before you get in.
- Benchmarks: It uses VIrage 1.1.2, and PortWatch Series X now asks for ray-traced shadows on Low. Earlier results cannot
  be compared with the new ones. If you already had VIrage, it is downloaded again.

- To update: the launcher first, then SUSPECT NATIVE, in Library > Versions. Then press "Prepare shaders now" and let it
  finish. On Windows, Intel cards make all their shaders again, and it takes long: do it when you are not going to play.
  If you come from 3.2.2, NVIDIA and Radeon cards make only a few again.

v3.2.2 · A fix for Suspect Native closing at the start on Radeon

- The launcher and SUSPECT NATIVE go to 3.2.2. SUSPECT CLASSIC stays at 3.2.1: it is the same file, and you do not
  download it again.
- Radeon, on Windows: SUSPECT NATIVE 3.2.1 could close as it started, with AMD's driver timeout warning. The change that we
  think causes it is undone on Radeon cards. We have no Radeon, so we have not tried it on one: tell us how it goes.
- To update: the launcher first, then SUSPECT NATIVE, in Library > Versions. If you come from 3.2.1, the shaders are not
  made again.

v3.2.1 · The whole screen lit on Intel Arc, and fixes for Radeon and frame generation

- The launcher, SUSPECT NATIVE and SUSPECT CLASSIC go to 3.2.1. It is a version of fixes.
- MVFG, in both engines: with the camera looking back while you drive, a light strip of asphalt flickered under your car.
  Fixed. Our tests get it right; we have not driven looking back in the game to see it.
- F1 warns you when frame generation starts from fewer than 20 real frames per second, which is when the generated ones
  come out broken.
- New in F1 > Picture: "Finer hair with DLSS", on by default. Turn it off and hair looks as it did before 3.2.0.
- Intel Arc, on Windows: in SUSPECT NATIVE, lamps light the whole screen and not only its left part. A tester with an Arc
  B580 confirmed it: 14 minutes of play, and the game closed with no problems. That tester gets into the game now: there
  are several fixes for the B series, where the game closed when the world loaded. On the A series nobody has tried them.
- Intel Arc, with ray tracing off: reflections on water came out in blocks. There is a fix that nobody has seen on an Arc
  yet.
- Radeon, on Windows: in SUSPECT NATIVE, the game could freeze after a few minutes on RX 7000, car lights had flashes, and
  on RX 6000 the rain had coloured stripes. There are fixes for all three that nobody has confirmed yet.
- Radeon, on Linux: panes of glass and signs should no longer flicker in green and red on RX 7000 and newer. The fix comes
  from a tester.
- Ray Reconstruction, in SUSPECT NATIVE: with a mirror in view, the card's memory kept filling up. Fixed, but no tester has
  tried it.
- "RAM→VRAM texture cache": the list it keeps grew without end. Fixed.
- With ray tracing off, there should no longer be dark flashes at night. Not confirmed.
- A mod that changes the game's controller code no longer keeps SUSPECT NATIVE from starting.
- If another program, such as an antivirus, had the file of the compiled shaders open, SUSPECT NATIVE compiled them all
  again at every start, with stutters. Now it reads them all the same; only the new ones made in that session are not
  saved. Our tests get it right; we have not seen it on the PC where it happened.
- Saved games go either way between the engines, with a warning if newer ones would be replaced (see SAVED GAMES).
- MFG Unlocker on a PC with two graphics cards: the launcher now goes by the card the game runs on.
- If "Reset all" fails halfway, in SUSPECT NATIVE's options in the launcher, the copies are no longer mixed.
- Benchmarks uses VIrage 1.0.1, with PortWatch's profiles for Series X and Series S (see BENCHMARKS WITH VIRAGE).
- SUSPECT CLASSIC changes only in the MVFG fix. Its shaders do not change: if you come from 3.1.0, you do not wait for them
  again.
- To update: the launcher first, then your engines, in Library > Versions. On Intel cards SUSPECT NATIVE prepares all its
  shaders again, and it takes long. On Radeon cards it prepares part of them, or all on Linux with an RX 7000 or 9000.
  Leave it open.

v3.2.0 · More ways to generate frames in Suspect Native, and an easier Mods page

- The launcher and SUSPECT NATIVE go to 3.2.0. SUSPECT CLASSIC stays at 3.1.0: it is the same file, and you do not
  download it again.
- Frame generation in SUSPECT NATIVE with MVFG, built in: 2x to 6x on any card, with no extra files. It is
  experimental: edges and thin things can blur or flicker, and at 4K your real frame rate can drop, more the higher the
  number. Choose it in F1 > Picture > "Frame gen type"; it is never chosen by itself. It needs DLSS or FSR as the
  upscaler.
- If your settings already named MVFG, SUSPECT NATIVE now uses it. To go back, choose DLSS or FSR in F1 > Picture >
  "Frame gen type".
- If DLSS frame generation is chosen on a card that does not have it, FSR now makes the frames, at 2x, and Frame Warp is
  paused. If AMD's files are missing, F1 offers to download them.
- Frame generation with Intel XeSS: 2x on any card, and up to 4x on Intel's, where we have not tried it. Intel's files
  are downloaded only when you ask for them. XeSS as an upscaler is not in Native.
- On RTX 20 and 30, DLSS frame generation is possible with your own MFG Unlocker, which you choose in the launcher. That
  file is not in Suspect, and Suspect does not download it.
- On an RTX 40, if 3x or more is chosen when the game starts and VSync is off, the unlock built into SUSPECT NATIVE, which
  comes from Darner, should come on by itself, unless you already have another unlocker as a mod. It is not NVIDIA's
  official way, and we have not tried it on one.
- New in F1: "Mute in the background", "Gyro aiming" (while you hold the left trigger; off by default on a DualSense or
  DualShock 4), "Gradual gas on keyboard", a field of view for each camera, "Photos from the phone" as JPG pictures,
  "Steady indirect light" (NVIDIA only; it costs frame rate) and "Fast Simulation (Experimental)".
- With keyboard and mouse, the menu of a car's trunk opens with U and no longer with R, which also kicked the car.
- "RAM→VRAM texture cache", on by default: textures that do not fit on the card are kept in the PC's memory, up to a
  quarter of it. Change it or turn it off in F1 > Memory.
- In the launcher, text and buttons are smaller, and a larger window shows more settings instead of enlarging everything.
- Mods, in the launcher: drop several at once, as ZIP, 7z or rar, without unpacking them. You can leave F1 to F4 to your
  mods, and the menu then opens with F10, or leave F10 free and use F1. If a mod did not load, it says why.
- "Reset all to play defaults" in F1 keeps a copy of your settings first, and the launcher puts it back (not the
  controls). "Auto-detect: run again" goes by the screen the game is on.
- In the launcher, SUSPECT NATIVE has "Reset all" with "Undo", and Series S or Series X in one press. The folder that
  you choose in Storage now serves its shaders too.
- On AMD and Intel cards, the launcher tells you if SUSPECT NATIVE does not have AMD's FSR files, and downloads them
  when you ask.
- SUSPECT NATIVE should now work with the mod JF PC Native Controls. You get it from its author: Suspect does not
  include it.
- If you start SUSPECT NATIVE from Steam or from a shortcut and there are shaders to make, the launcher opens and shows
  the progress. The game opens by itself afterwards.
- Some corrections of the picture have not been seen in the game yet: see WHAT WE ALREADY KNOW.

v3.1.1 · No more striped shadows, and ultrawide screens in Suspect Native

- The launcher and SUSPECT NATIVE go to 3.1.1. SUSPECT CLASSIC stays at 3.1.0: it is the same file, and you do not
  download it again.
- Fixed in SUSPECT NATIVE: with "Ray-traced sun shadows" above low, rows of squares without sunlight showed on the ground,
  walls and trees.
- Fixed in SUSPECT NATIVE: with "Ray-traced local shadows" above low, lamps cast no shadow and shone through walls.
- The HUD, the menus, the map and the marks in the world use the whole width of the picture on 21:9 and 32:9, and take its
  shape on 16:10 and 4:3 too. The map's cursor and the menus' pointer are where your mouse is.
- If you have not chosen a resolution and your screen is 21:9, 32:9 or 16:10, the picture takes that shape by itself. It
  does not with Series S settings, which every card with 8 GB or less starts with: there, choose the resolution yourself.
  If you played 3.1.0 or earlier, you may have a 16:9 one saved: look in F1 > Picture > "Resolution", and choose yours once.
- The 4:3 shape is chosen in F1 > Picture > "Aspect ratio", with Series X at 2560x1440 only.
- F1 > Picture > "Ultrawide compatibility" lets you turn it off, and "Ultrawide UI scale" changes the size of the HUD and
  menus. Both need the game to be restarted.
- New resolutions: 3840x1200 and 3840x1080 in F1 and in the launcher, and 5120x2160 in the launcher. If you apply one of
  F1's "Presets", choose your resolution again afterwards: they set a 16:9 one.
- On Radeon RX 9000 cards, the grid of blue dots over fog, sky and dark places is hidden by itself. 3.2.0 also takes out
  the dots left in fog. They are gone on a tester's RX 9070 XT.
- 3.1.0 could move all the textures at once by itself after Windows had taken memory from the card, and that could cause a
  pause. 3.1.1 no longer does so by itself.
- The error at the start "no low addresses are to be had" should no longer come up. It is not confirmed on a PC that had it.
- The launcher no longer offers a version of SUSPECT NATIVE earlier than the one you have. With 3.1.0 installed it could
  offer 3.0.1.
- The ZIP of Diagnostics has SUSPECT NATIVE's log and settings too, and "Problems in the last log" reads its log as well. The
  chat, names, room codes and addresses of online play are left out.
- The notice that the output exceeds your desktop goes by the monitor you chose for the game. "Ray tracing on the card", in
  SUSPECT CLASSIC, now says that, with it off, interiors can look washed out.

v3.1.0 · VIrage in Benchmarks, and both engines brought up to date

- Benchmarks has VIrage, an open benchmark made by another project, the same for both engines: a quick test and the
  reference test of seven passes (see BENCHMARKS WITH VIRAGE). It is downloaded when you ask for it; it is not in the
  launcher.
- Results are not uploaded by themselves. You decide whether to send them.
- Series X is validated only on a 4K screen.
- The first test is long if you have not played with that engine before.
- SUSPECT CLASSIC 3.1.0 and SUSPECT NATIVE 3.1.0. To use VIrage, update the engine you will use it with.
- SUSPECT NATIVE brings later corrections of the project it comes from: frame pacing on auto gets to your PC's rate
  within seconds; with DLSS or FSR textures are read at the detail the game asks for (gratings and cloth may shimmer a
  little in motion); and a crash shortly after a teleport is fixed.
- Fewer pauses in Suspect Native when you go back to places you have already been. New places may still have them.
- Fog and smoke filter and Water reflections filter: two new options of Suspect Native, in the F1 menu, off by default.
- That texture detail has a cost. To read them as in 3.0.1: F1 > Picture > Texture LOD bias at 0, and restart the game.
- The launcher changes SUSPECT NATIVE's options and has a PS5 Pro profile for it. With 8 GB and a 4K output, turn frame
  generation off afterwards.
- On RTX 20 and 30, DLSS uses model K in SUSPECT NATIVE in Quality and Balanced if you chose none.
- Suspect Boost (Performance > Suspect Boost), off by default: before you play it closes the programs you tick, as their X
  does. One that does not ask whether to save loses what was unsaved. It has not been tried in a real game session.
- To update: the launcher first, then your engines, in Library > Versions.
- Not tried on Linux.

v3.0.1 · Your add-ons in Suspect Native, and your saved games in either engine

- SUSPECT NATIVE recognizes your add-ons. Each has a separate switch in Settings >
  Additional content. Turn one on only if you own it.
- Library > Saved games brings your saved games from Classic to Native and from Native to Classic.
- With SUSPECT NATIVE the shaking of an Xbox controller in a car was fixed, and Discord shows that you are playing.

v3.0.0 · Two engines: Suspect Native and Suspect Classic

- One launcher, two engines. You choose the engine on the first page, without installing anything again. Each engine keeps
  its own files, caches, settings and saved games.
- SUSPECT CLASSIC is the engine of the versions before 3.0.0. It works as it did, on NVIDIA cards only (GTX 16, RTX 20 or
  newer). It is always there as the safe option.
- SUSPECT NATIVE is a modified version of another free project (GPL-3.0-or-later), with Suspect's name, icon, look and
  texts. Its version is 3.3.1, and LICENCE AND CREDITS names that project and its authors. It has code for NVIDIA, AMD and
  Intel cards (see WHAT YOU NEED). The launcher downloads it and installs it by itself, and updates it apart from the
  launcher and from Classic.
- If you come from 2.4.0 or earlier and have an NVIDIA card, Windows will ask once for administrator permission, for the
  driver's profile of Classic (see NEW NAMES: WHAT CHANGES FOR YOU).
- None of our programs is signed: SmartScreen or your antivirus may warn about them (see INSTALL).
- The names "VIctory Suspect" and "NVIDIA Edition" are gone: the project is called Suspect. Its programs and its data
  folder have new names (see NEW NAMES: WHAT CHANGES FOR YOU).
- The launcher offers "Switch to SUSPECT CLASSIC" when Native cannot start. For each engine it shows only the features
  your card reports.
- Saved games: each engine has its own, and you can take them from one to the other in Library > Saved games.
- Suspect Classic has two small memory fixes: a texture whose growth was
  refused asks again for all its levels, and cards with a memory budget under 10 GB give back their last empty spare heap
  of buffers. Nothing was measured with them.
- Mods: the launcher no longer has any, nor the menu on Insert. Yours go in one folder for both engines, which does not
  change with updates (see MODS).

Suspect Classic 3.0.0 is the engine of 2.4.0 with those two fixes and the name Classic. If you come from 2.3.0, you also
get what was new in 2.4.0:

- Beer RR (Raw Reflections) stayed off on cards with 8 and 10 GB. It now runs there: the textures it needs have up to 384 MB
  of their own.
- On cards with 12 and 16 GB, it could stop working when memory ran short. It now goes on.
- The "PS5 Pro" and "High-End PC" presets have it on, so you may see it without having turned it on. If you do not
  like it or the game stutters, turn it off in F10 > "NVIDIA and upscaling" and restart.
- Frame generation on "Auto": where NVIDIA's cannot run (RTX 20 and 30, or GPU scheduling off), MVFG, which is built into
  the engine, now makes the frames instead of AMD FSR, with 2x to 6x. If you had 3x or more saved, it now takes effect,
  except with VSync at 60 Hz or below. With MVFG, the generated pictures still trail beside the car when you drive fast. To go
  back, choose AMD FSR as the frame generator (SUSPECT_FRAME_GENERATOR=fsr).
- Crashes, picture and controls: more fixes. LICENCE AND CREDITS names them, with the projects they come from.

Everything that is new, and how each thing is used: https://github.com/DKSus17/Suspect/releases/tag/v3.0.0


WHAT YOU NEED
-------------
For both engines:
- 64-bit Windows.
- Your own copy of the game, best on your fastest drive. The launcher warns you if its version is not the supported one.
- If the launcher says that engine files, vcruntime140.dll or msvcp140.dll are missing, install this from Microsoft and
  open the launcher again:
  https://aka.ms/vs/17/release/vc_redist.x64.exe

For SUSPECT CLASSIC:
- An NVIDIA card: GTX 16, RTX 20 or newer.
- About 10 GB free on the cache drive. The engine's ZIP is about 380 MB. If you are short of space, you can move the cache
  in Storage.

For SUSPECT NATIVE:
- An NVIDIA, AMD or Intel card that offers all of this: Direct3D 12 feature level 12_0, Shader Model 6.6, resource binding
  tier 3, tiled resources tier 2, mesh shaders and enhanced barriers (these need a recent driver). You do not have to
  look it up: the launcher asks your card and says whether it can run Native and, if not, why.
- Resizable BAR is not required. Without it you get a warning only.
- Ray tracing is optional, and needs DXR 1.1.
- Room for its own caches, which are apart from Classic's.

In the launcher, Saved games, Storage and Versions are in the "Library" menu; Diagnostics and "Windows & PC" are in
"Tools"; Settings is the gear at the top.


WHAT EACH CARD GETS IN SUSPECT NATIVE
-------------------------------------
- NVIDIA RTX: DLSS Super Resolution, DLAA, Ray Reconstruction and Reflex.
- NVIDIA RTX 40 and 50: DLSS frame generation too. On RTX 20 and 30, only with your own MFG Unlocker.
- Any card: FSR upscaling, and frame generation with FSR (2x, experimental), Intel XeSS (2x) or MVFG, built in (2x to
  6x, experimental).
- Intel: XeSS frame generation at more than 2x too.
- XeSS as an upscaler is not in Native.
The launcher shows only the features your card reports.


IF YOU USED AN EARLIER VERSION
------------------------------
First make a copy in Library > Saved games > "Make a copy".
From 3.3.0: update the launcher first, then SUSPECT NATIVE, in Library > Versions. In that order, the launcher keeps
3.3.0 in case you want to go back. SUSPECT CLASSIC does not change.
From 3.2.1 or 3.2.2: update the launcher, then SUSPECT NATIVE, in Library > Versions. SUSPECT CLASSIC does not change.
From 3.1.0, 3.1.1 or 3.2.0: update the launcher, then your engines, in Library > Versions: SUSPECT NATIVE, SUSPECT CLASSIC
or both. Classic's shaders do not change.
From 2.0.0 or newer, your launcher can do it: when it opens, it says that there is a new version. It reads the same signed
list as before. Update the launcher first. Then, in Library > Versions, install the Classic engine 3.2.1 and check that it
says "In use", or press "Install" on SUSPECT NATIVE, or both.
By hand: close the game and the launcher. Replace VIctory-Suspect-Launcher.exe with the file of that same name in this
release and put Suspect-Classic-3.2.1.zip in that same folder, without extracting it. Open the launcher and go on from
step 4. Suspect-Launcher.exe is the same program, for new installations: if you put it beside an earlier
VIctory-Suspect-Launcher.exe, the launcher says so and offers to replace that one with this version.
- Everything of Classic stays as it is: its versions, settings, saved games, your own mods, caches and session history.
  The data folder is now called %LOCALAPPDATA%\Suspect: the launcher renames it by itself, without copying anything.
  Native goes in a folder of its own inside it (native).
- The menu on Insert, Spotify Radio, VI Emotes and Kerosene do not come with the 3.0.0 engine. They stay in your 2.x engine
  (see MODS).
- If your keys changed when you came from 1.x, the launcher can bring them back: Controls > "Your keys from 1.x", with
  the game closed.
- If you used the "High-End PC" preset, choose it again. Once is enough. Your settings hold two earlier values, which hid
  small objects and made textures blurrier. Until then it shows as "Custom". If you already did it in 2.2.0, there is no
  need.
- With an empty cache the first launch of Classic can take 30 minutes or more.
- The earlier Classic engine stays in Versions. To go back to it, press "Use" there.
- To go back to the SUSPECT NATIVE from before the last update: close the game and press "Go back to" in Library >
  Versions. Only one is kept, and only if launcher 3.3.1 or a later one made the update. Nothing is downloaded, and you
  can return to the newer one there. Make a copy of your saved games first: we have not tried whether one saved with the
  newer version opens in the earlier one.
- In the next versions you can update both with one button, in Library > Versions > "Launcher and SUSPECT NATIVE".
  Launcher 3.3.0 does not have it.


NEW NAMES: WHAT CHANGES FOR YOU
-------------------------------
Since 3.0.0 the project is called Suspect. The data folder, the programs and the files of the release have new names:
- Data folder: %LOCALAPPDATA%\Suspect (before, %LOCALAPPDATA%\VIctorySuspect).
  In a new installation you can choose another one on the first page (see INSTALL, step 3).
- Variable to use another folder: SUSPECT_HOME. VICTORY_SUSPECT_HOME still works. When both are set, SUSPECT_HOME wins.
- Launcher: Suspect-Launcher.exe (before, VIctory-Suspect-Launcher.exe). This release also has the same file under the
  earlier name.
- Suspect Classic: suspect-classic.exe (before, victory-suspect.exe).
- Suspect Native: suspect-native.exe.
- Files of the release: Suspect-Classic-3.2.1.zip, Suspect-Native-3.3.1.exe,
  Suspect-Native-3.3.1-source.zip, Suspect-v3.3.1-source.zip and Suspect-v3.3.1-licenses.zip.

The launcher deletes and copies nothing: it only changes the name. It has not been tried from a published 2.x launcher yet;
back up your saved games first. The first time you open the launcher after updating, your data folder becomes
%LOCALAPPDATA%\Suspect at once, without copying anything, with your saved games, settings, versions, caches and mods inside.

The game has a new name (suspect-classic.exe, suspect-native.exe), so whatever was tied to the earlier name or folder
has to be done again once. With an NVIDIA card, accept "Set the profile" when the launcher asks (Windows will ask for
administrator permission): without it the game may close by itself. On your own: the exclusions of your antivirus, and
what you have in RTSS, Afterburner, ReShade, OBS or in the per-program settings of NVIDIA and of Windows.

Do not open a 2.x launcher afterwards: it would see an empty folder. If you have one, update it from inside or replace
VIctory-Suspect-Launcher.exe with the new one.

In detail:
- NVIDIA profile of Classic: the driver knows the game by its file name, and the profile you had only has the earlier
  names. Until you set it again, the game has 512 MiB of shader heap. Accept the launcher's notice: it is one
  administrator permission, and the profile has the new names and the earlier ones. In NVIDIA's panel it is called
  "Suspect (shader heap)", or "VIctory Suspect (shader heap)" if you already had that one.
- The launcher's file after it updates itself: it keeps the name VIctory-Suspect-Launcher.exe. Steam, pins and shortcuts
  go on working. You have nothing to do. If you like, "Change the name" in Settings > Folders, and then make the Steam
  entry and the pins again.
- Antivirus, exclusions by folder: the one for VIctorySuspect no longer covers the caches. If you had one, make it again
  with the new path. If not, there is no need for one.
- Settings by program (NVIDIA Control Panel or app, RTSS, Afterburner, Special K, ReShade, OBS, Discord added by hand,
  Windows compatibility): they are tied to the earlier file or path. Make them again.
- Graphics card chosen in Windows for the game: it is carried over for the engines you already had installed. Nothing to
  do.
- The driver's shader cache: it may be made again once at the first start. The engine's own caches are inside the folder
  and stay. Nothing to do. It has not been measured.
- Engines of 2.x already installed: they go on working under their name. They no longer look at VIctorySuspect\mods as
  an extra mods folder, nor for their TrueKeys markers there. We expect nothing to be needed. It has not been tried.
- First session after the launcher updates itself: it still uses VIctorySuspect. The change comes the next time you open
  it. Nothing to do.
- Documents\VIctory Suspect Backups and %LOCALAPPDATA%\com.suspect.victory.launcher: they do not change. Nothing to do.
- Folder moved to another drive with a junction or a link: it is not renamed by itself, and the launcher goes on using
  %LOCALAPPDATA%\VIctorySuspect. You can leave it so. To use the new name, close the game and the launcher and rename
  the link yourself to Suspect, in %LOCALAPPDATA%.
- If the folder cannot be renamed yet (another launcher or the game is open, or a program has a file open inside it),
  the launcher goes on using it and tries again at the next start. Settings > Folders says which one it uses, and why.

To go back to a 2.x launcher: close the game and the 3.x launcher. Then either rename %LOCALAPPDATA%\Suspect to
VIctorySuspect, or set VICTORY_SUSPECT_HOME=%LOCALAPPDATA%\Suspect (the environment variable, with the full path of the
folder). A 2.x launcher does not install 3.0 engines. Do not open a 2.x launcher while the game or the 3.x launcher is
open: it does not know that a 3.0 game is running.


INSTALL
-------
1. If you downloaded everything in one ZIP, extract it first (right-click > "Extract All"); do not open the launcher from
   inside the ZIP. Keep all the files in the same folder. Do not extract Suspect-Classic-3.2.1.zip.

2. Open Suspect-Launcher.exe. It is not signed, so SmartScreen may show a blue Windows warning. If you want to go on:
   "More info" > "Run anyway". The two engines are not signed either, and your antivirus may warn about them. We have not
   measured whether there are more or fewer warnings than before. If it blocks one, do not turn the antivirus off: check
   the file (see CHECK THE FILES) and tell us. VIctory-Suspect-Launcher.exe is the same program under the name it had up
   to 2.4.0: it is there to replace an earlier launcher, and a new installation does not need it.
   Suspect Native also makes its own program on your PC, from your copy of the game: suspect-native.exe, called
   suspect-native.new while it is written. It is ours and is not signed either: your antivirus may warn about it.

3. Settings > "Game folder" > choose the folder that has game_scarlett_master.exe.
   The engines, shader caches and saved games go in %LOCALAPPDATA%\Suspect. If you want them somewhere else, press
   "Change…" on the first page before you install an engine: later the button is gone, and nothing is moved. The choice
   is noted in %LOCALAPPDATA%\Suspect\home.txt. To go back to the usual folder, delete that file.

4. Choose your engine. The first page has SUSPECT NATIVE and SUSPECT CLASSIC. You can have both and change at any time.
   - SUSPECT NATIVE: Library > Versions > "Install" on SUSPECT NATIVE. The launcher downloads one file
     (Suspect-Native-3.3.1.exe), checks it and puts it in its place. If that file is in the launcher's folder, it takes
     it from there and downloads nothing.
   - SUSPECT CLASSIC: Library > Versions > "Download engine". If the engine's ZIP is in the launcher's folder, it takes it
     from there and downloads nothing. If you already had an engine, the button may be called "Update and restart". Check
     that 3.2.1 then says "In use". If the version shown above the button is earlier than 3.0.0, do not press it: use
     "Add local ZIP" and choose Suspect-Classic-3.2.1.zip.

5. DLSS, Reflex and FSR.
   SUSPECT CLASSIC: DLSS and Reflex (RTX only) come with the engine: there is nothing to download or import. They are
   NVIDIA's files, unmodified, under its own licence. In a new installation with an RTX card, Ray Reconstruction is on
   from the start.
   DLSS 5 is experimental, you can play without it, and it stays off until you turn it on in Graphics in the launcher, or
   in F10 > "NVIDIA and upscaling":
   - RTX 50: NVIDIA's model comes with the engine. There is nothing to look for.
   - RTX 20, 30 or 40: it uses the openNR build of nvngx_dlssnr.dll. The launcher makes it on your PC from files that come
     with the 3.0.0 engine, checks it and chooses it. It needs the NVIDIA driver 610.88 or newer, and pauses while an
     external MFG Unlocker generates frames. The build was made with openNR (https://github.com/clshortfuse/openNR, MIT),
     which is not part of this project. We have not tried it in the game in this version.
   - If the file is missing, for example with an earlier engine, the launcher looks for your own copy when it opens, checks
     that it is the right one and copies it to its place. It downloads nothing. You can also drop the file, its ZIP or
     its folder on the window.
   - To look again: Graphics > "NVIDIA settings" tab > "Look for DLSS 5 on this PC". The button is shown while the file
     is missing.
   SUSPECT NATIVE: NVIDIA's and AMD's files are not part of it. On an NVIDIA card, once a version of Classic is installed,
   the launcher gives it that version's files: DLSS, Ray Reconstruction, frame generation, Streamline and, from Classic
   3.0.0 on, the DLSS 5 file for your card. Native keeps them if you delete Classic. Without Classic, and for AMD's files,
   with Native in use: Graphics > "DLSS and FSR files" > "Download". Native then fetches them from NVIDIA's and AMD's own
   GitHub and checks them. The DLSS 5 file is not in that download. Intel's files for XeSS frame generation are got the
   same way, from Intel's GitHub.

6. SUSPECT CLASSIC only: Graphics > open "Advanced settings" > "Starting point" for your card > "Apply". If it says "In
   use", it is done.

7. SUSPECT CLASSIC only, recommended: Tools > "Windows & PC" > "Driver profile" > "Set the profile". Without it the game
   may close by itself. It changes a single driver value, for the game's own file only (suspect-classic.exe, and the
   names it had before). Windows asks for administrator permission. The driver knows the game by its file name: if you
   set the profile in an earlier version, you have to set it again once when you move to 3.0.0.


FIRST START
-----------
Press PLAY.
- SUSPECT CLASSIC makes its shaders, and the first start takes the longest. Do not close it while it prepares: the game
  opens by itself when they are ready. There may be stutters at first; that is normal.
- SUSPECT NATIVE makes the game's programs on your PC, from your own game files. This preparation is long, and it may go
  on in the second start. In the only series we have measured (Ryzen 5 5600X, RTX 3070, with the project that Native comes
  from, without our changes), the first start took about 12.5 minutes and the second about 13 more, after we had stopped
  the background compiling. With nothing left to do, the next ones took 7 to 9 seconds. Your PC may take more or less. The
  first session may stutter, because part of the pipelines are compiled while you play. "Cancel" ends the preparation
  only, never the game. After you close the game, Native compiles the pipelines that are left: the launcher says so, and
  you can play meanwhile. A start of SUSPECT CLASSIC has that work stop first, so that the two do not share the card. What
  is made is kept.
While the game is open the launcher does not offer PLAY, with either engine.


WHERE THE OPTIONS ARE
---------------------
- The engine: the first page of the launcher, or Library > Versions. The launcher remembers the last one you used.
- SUSPECT NATIVE: its own menu inside the game, on F1, and in the launcher the Graphics, Display, NVIDIA, Performance
  and Controls pages while Native is chosen. The other pages of options are Classic's, and are not shown then.
  Benchmarks has VIrage for both engines.
- "Recommended for your PC": on the pages of options of SUSPECT NATIVE, with the game closed. It shows each change with
  its reason, changes nothing until you press "Apply", and can be undone. It is a starting point, not a test of your PC.
- "Share these settings": in Graphics, with SUSPECT NATIVE in use. "Save to a file" saves your graphics options for
  another player, and "Open a file" opens theirs and shows you the changes first. To be able to go back, save your own
  first.
- Mods: on the launcher's "Mods" page, for both engines (see MODS).
- Updates: when it opens, the launcher looks at our GitHub (github.com/DKSus17/Suspect) for a new version of the launcher,
  of the Classic engine or of Suspect Native. If there is one, the first page says so. You can also look yourself in
  Library > Versions > "Check GitHub".

The rest of this list is for SUSPECT CLASSIC:
- Launcher: it has all the engine's options, in thirteen languages. The language is changed in Settings.
- F10: settings menu inside the game, with an explanation of each option. On a controller, View and Menu together.
  Change what you like and press "Apply". Some options take effect at the next start, and the menu says so.
- F10 > "Optimize for my PC": measures your PC and proposes settings for the FPS you choose.
- F9: performance monitor. Each press goes through compact, advanced, developer and hidden.
- Launcher music: the note button at the top. Choose a song of yours, its volume and the minute it starts at. It plays
  when you open the launcher and fades out as the game opens.


BENCHMARKS WITH VIRAGE
----------------------
VIrage is an open benchmark for this game, made by another project (GPL-3.0-or-later). It is in Benchmarks and works with
SUSPECT CLASSIC and SUSPECT NATIVE from 3.1.0 on.
- Quick test: one 60-second route, about a minute and a half. Reference: VIrage's seven passes, each after a warm-up
  flight, about 24 minutes. The PortWatch choice is those same seven passes as PortWatch asks for them: with the warm-up,
  and with ray-traced shadows on Low, about 25 minutes. Keep the game in front meanwhile, as VIrage takes pictures of it.
- It is VIrage 1.1.2. If you had an earlier one, it is downloaded again, and results made with it cannot be compared with
  the new ones.
- The first time, VIrage is downloaded (5.2 MB) and your engine's cache is copied for it (about 5 GB per engine, or as much
  as yours takes). If you have not played with that engine before, the engine has to get ready first and the first test
  takes much longer. That time is not in the figures above. Storage lets you delete those copies.
- Series S (1080p output) and Series X (4K output) profiles. Series X is validated only on a 4K screen: on a smaller one
  the test ends, but it is not validated.
- It needs DLSS or FSR to be able to be turned on. No frame generation and no motion blur.
- Your settings, mods and saved games are not changed.
- "Profile validated" means that VIrage's own check passes and that the route and the sizes are the profile's. If not,
  the launcher says why. VIrage's seal is shown apart, as VIrage writes it: the validated one needs VIrage to see that
  frame generation is off, which Windows allows to an administrator or a member of the Performance Log Users group.
- Nothing is uploaded. "Export to PortWatch" copies the files and a picture to a folder of their own; you take them to
  PortWatch yourself, and PortWatch decides whether it accepts them.


SAVED GAMES
-----------
- Each engine has its own. Library > Saved games shows those of the engine in use, with their copies.
- To take them from one engine to the other: choose the engine where you want them, open Library > Saved games and press
  "Bring the saved games of SUSPECT CLASSIC", or "of SUSPECT NATIVE". They take the place of the ones there.
- If both engines have saved games, you can also do it the other way round without changing engine: "Take these saved games
  to SUSPECT NATIVE", or "to SUSPECT CLASSIC".
- If the ones that would be replaced are the newer ones, the launcher warns you first.
- The ones replaced are copied first, and the ones they are taken from are only read, so nothing is lost. The copy is with
  the engine that had them: you see it with that engine in use. Each engine keeps the game's own settings.
- "Saved games of other launchers": in Library > Saved games, those found on this PC. Press "Bring a copy": the
  originals are only read, and you choose whether to use it. If one is missing, press "Import folder" and choose the
  folder of its data, the one that has "saves" inside. We have not loaded any of them in the game yet: keep the
  originals.


MODS
----
Suspect comes with no mods, and does not download or recommend any. You bring your own, and both engines read the same
folder: %LOCALAPPDATA%\Suspect\mods, or mods in the data folder you chose. Updates do not touch it: you do not have to
move your mods or install them again.
- To add one: drop its ZIP, 7z or rar without extracting it, its folder, or its .asi or .dll file on the launcher's
  window. You can drop several at once. You can also press "Add mod…" in Mods. If it would replace something, the launcher
  shows you first.
- Windows itself opens the 7z and the rar. If one is damaged or has a password, extract it yourself and drop the folder.
- If a mod needs the keys of Suspect Native: Mods > "Keys and controls in SUSPECT NATIVE". It applies from the next
  start.
- After you play, the mod's row says whether it loaded in the last session and, if it did not, why. That it loaded does not
  mean that everything in it works.
- To turn it off: its switch. It takes effect at the next start.
- To take it out: "Remove" deletes nothing. The files go to the backups folder of Suspect's data.
- If something goes wrong: "Play once without mods", and then turn your mods off one by one. With Native, a winmm.dll
  placed next to its programs can still load in that start: Mods tells you if there is one. Since 3.2.0, that start
  leaves out an xinput1_4.dll placed beside suspect-native.exe.
- Mods are programs made by other people. Use only those you trust, in story mode only, and first make a copy in Saved
  games > "Make a copy". Keep your antivirus on and do not make an exclusion for a mod. If the antivirus takes a file
  away, the launcher does not put it back.
- A mod made for one engine may not work with the other. One that needs its own installer or its own loader may not work
  this way: the launcher does not run or copy the programs that come with it.
- With Suspect Native 3.0.1 we checked that a mod is added and loads. We have not tried mods again since.

If you used the mods of the 2.x launcher: the menu on Insert (SUSPECT Menu, which is VISE), Spotify Radio, VI Emotes and
Kerosene no longer come with Suspect, because they gave trouble with antivirus programs. We have not measured whether there
are fewer alerts now.
- They stay in the 2.x engine that has them. To use them, press "Use" on that version in Library > Versions. With the 3.0.0
  engine, Insert opens nothing.
- To turn that menu off: choose the 2.x engine > Mods > "Menu put in by the launcher" > "Turn it off".
- Take Spotify Radio out with its own installer, with the game closed and BEFORE you delete the engine that has it: it
  changed files in the copy of the game that you chose. It is in %LOCALAPPDATA%\VIctorySuspect\versions\<version>\community,
  and its name is SUSPECT-SpotifyRadioSetup-2.0.1.exe. While it is installed, the 3.0.0 launcher keeps the data folder's
  earlier name, VIctorySuspect, tells you so and lets you play. The folder gets its new name at the first start after you
  take it out. If the installer gives an error because the game was updated or verified later, verify the game's files in
  your store and then delete that engine. The originals are beside the changed files, with .spotify-radio-original at the
  end.
- When you delete an engine, the mods in its folder go to backups. They are not deleted.


PERFORMANCE
-----------
We promise no performance gain in 3.3.1: on our PC it runs the same as 3.3.0. There, with no Resizable BAR, the average in the city hardly changed from
3.2.2 to 3.3.0 (from 34.0 to 34.5 FPS), and there were fewer stutters: see TESTED.
The Classic engine is built with PGO: the compiler was trained with real play. In the same place, with the same camera and
a similar load, we measured 27.1 FPS, against 26.1 without PGO. That is one measurement per engine, with an earlier build
of 2.0.0 and on one PC (Ryzen 5 5600X, RTX 3070, 1080p with DLSS, no frame generation). Results vary from one PC to
another. We have not repeated that test since.


TESTED
------
We have one PC: Windows 11, a Ryzen 5 5600X and an RTX 3070 with 8 GB.
With SUSPECT NATIVE 3.3.1, on January 1, 2027, with no Resizable BAR:
- Our automatic tests, installing it, updating from 3.3.0 and going back, with the launcher's commands and made-up data:
  fine.
- In the launcher's window, pressed and fine: going back to 3.3.0 and returning to 3.3.1, what is recommended for your PC
  with its undo, and bringing a copy of the saved games of another launcher, with a made-up one.
- 14 runs with VIrage 1.1.2, Series S at 1080p with DLSS Quality, in the city, over the water and at night in fog: it did
  not close, and there were no errors and no stops to make shaders. With 3.3.0 there were 3 in 24 runs, of 0.7 to 1 second.
  Those are too few runs to be sure that they do not come back, but one of the shaders that stopped 3.3.0 is among those
  that 3.3.1 makes before you play.
- Updating a 3.3.0 with its shaders already made: it made 658 of 115,063 in 1 minute, and none at the next start.
- Frame rate against 3.3.0, in the city, four runs of each in turns: 34.8 FPS on average with both. In the slowest 1%, 25.8
  against 24.5, which is within what two equal runs differ by.
With SUSPECT NATIVE 3.3.0, on December 31, 2026, with no Resizable BAR:
- On an installation of 3.2.2 with its shaders already made: only 401 of 114,401 were made again, in 4 minutes.
- Preparing the shaders without opening the game: it ends well. We tried it with the command the launcher uses, not with the
  button.
- VIrage 1.1.2 quick test, Series S, run by the launcher's code: completed and valid.
- Frame rate against 3.2.2, in the city, Series S at 1080p with DLSS Quality, three runs of each, in turns: 34.5 on average
  against 34.0, and a 1% low of 23.2 against 19.8. Frames of more than 50 ms, over the three: 3 against 19. One more run of
  3.3.0 does not count: it made a shader in the middle of the test.
With SUSPECT NATIVE 3.2.2: our automatic tests, installing it, updating from 3.2.1 and going back. Not in the game: the code
that changes is for Radeon cards only.
With SUSPECT CLASSIC 3.2.1 and SUSPECT NATIVE 3.2.1, on December 30, 2026:
- On an installation of 3.2.0 with its shaders already made: neither engine made them again.
- VIrage 1.0.1 quick test, Series S, from the launcher's window: completed and validated with both. Both looked right and
  closed with no errors.
- Seven passes (PortWatch), Series S, from the window, with Suspect Native: completed and validated.
- Suspect Native on the quick test's route, at 1080p with DLSS Quality: 31.7 FPS with 3.2.1 and 31.6 with 3.2.0, one run
  of each, without the VIrage setting that slows it down. With that setting, as in the launcher, it gave 18.8.
With a test version of SUSPECT NATIVE 3.2.1, on a tester's Arc B580: 14 minutes of play with the whole screen lit, and it
closed with no problems.
With SUSPECT NATIVE 3.2.0:
- Updating from 3.1.1, with its shaders already made: the game opened in about two minutes, went through the whole VIrage
  test and closed with no errors. Apart from that, the launcher left test saves, settings and mods as they were.
- Frame generation in the game at 1080p: FSR and XeSS at 2x, and MVFG at 2x, 3x and 4x. With DLSS chosen, FSR took its
  place. Turning it on and off and changing it while playing gave no errors. They were short tests.
- Frame rate at 4K with DLSS Quality in VIrage: 20.5 FPS with 3.2.0 and 19.8 with 3.1.1, one run of each. Stutters are
  no better: 1.4 a minute against 0.5.
With SUSPECT NATIVE 3.1.1, on December 29, 2026:
- Shadows of the sun with ray tracing above low: they look right.
- The pause menu and the map at 2560x1080 and 3840x1080, and the HUD's money at 3840x1080, on a 16:9 screen with black
  bars: they reach both sides.
With 3.1.0 and VIrage 1.0.0, on December 28, 2026, with builds from before the ones that were published, or the same ones.
Of these, we have repeated the quick test and the seven passes with Suspect Native, as said above:
- VIrage quick test, Series S, from the launcher's window, with Suspect Classic and with Suspect Native: completed and
  validated with both.
- First test of Classic with no VIrage cache: it copied the player's (4.4 GB in 15 seconds), ended and was validated.
- Series X quick test: it ends with both engines, but on a 1080p screen it is not validated. We have not tried it on a 4K
  screen.
- Seven passes (PortWatch) from the window, Series S, with each engine: completed and validated. Series X: they end, but
  on the 1080p screen they are not validated.
- Reference test (seven passes), Series S, with Suspect Classic: completed, with the profile validated. VIrage's seal
  shows NON-COMPLIANT only because it could not check frame generation. The Reference test has not been tried with
  Suspect Native.
- Shaders of Suspect Classic: checked without opening the game that all those already prepared but one are kept.
- FSR frame generation in Suspect Native: 2x at 1080p. At 4K with 8 GB it lowers the frame rate a lot: do not use it there.


WHAT WE ALREADY KNOW
--------------------
Not all of this version has been tried in the game. Nobody has confirmed yet, of what is new in 3.3.1:
- That the new shaders remove those stops on other cards, and how long preparing them takes on other PCs.
- The zoom with the wheel, and the counter with NVIDIA's frame generation on the cards where NVIDIA does not give the
  figure.
- What is recommended for your PC on Radeon, on Intel Arc and on most NVIDIA cards. We only have measurements of an RTX
  3070.
- That the saved games of other launchers load in Suspect, and that one saved with 3.3.1 opens after you go back to an
  earlier version.

Nor of what was new in 3.3.0:
- Everything for Radeon and Intel. We have neither here.
- The Linux launcher with Suspect Native. We have not opened it on Linux: we have only gone through the code. The fix
  for the 5 FPS was made and measured by a tester, not by us.
- RTX 40: model K and the notice on VSync.
- Water at night, reflections without Ray Reconstruction, black squares, skin beside clothes, textures made while you
  play, memory with 16 GB of RAM, the mouse with an overlay open, motorbikes with the keyboard, the DualSense's
  vibration, calmer reflections, and DLSS 5 after the card stops. They have automatic tests, but we have not seen them
  in the game.

Nor of what was new in 3.2.2:
- That SUSPECT NATIVE starts again on the Radeon cards where 3.2.1 closed.

Nor of what was new in 3.2.1:
- MVFG in the game, driving with the camera looking back.
- Radeon on Windows: the freeze after a few minutes on RX 7000, the flashes on car lights, and the coloured stripes in the
  rain on RX 6000.
- Radeon on Linux: glass and signs without the green and red flicker on RX 7000 and newer.
- Intel Arc: reflections on water with ray tracing off, and everything on the A series.
- Ray Reconstruction with a mirror in view, and the dark flashes at night with ray tracing off.
- That the compiled shaders are kept when another program has their file open, on the PC where it happened.

And from before:
- Suspect Native on RTX 40 and 50: we have none, so we have not seen DLSS frame generation there, nor 3x or more on an
  RTX 40.
- XeSS frame generation on AMD and Intel cards, your own MFG Unlocker on RTX 20 and 30, and the options for controllers of
  3.2.0.
- In the game, with Suspect Native 3.2.0: the HUD standing still at 3840x2160 with frame generation, the shadow of a
  moving car with FSR frame generation, reflections at 3840x2160 with Ray Reconstruction, rooms, dark places and the
  sun's shadows with ray tracing off, finer hair, mirrors with global illumination on Ultra, narrow glass, water and the
  sun's flare. They changed in 3.2.0: tell us how they look.
- Also in the picture: cars and people in reflections and shadows with ray tracing at Low, trees with their quality at
  the two highest levels, the light after you change a graphics option while playing, jumps in brightness, textures that
  showed another one's picture, flicker in lamps' shadows, fog and skin, bright squares in reflections on rough ground,
  and power cables.
- On Radeon cards: weapons with a painted pattern that came out gray, rows of blue and purple lights in the rain, and
  what Auto-detect chooses.
- Also in the game: the fields of view for third person and for first person in vehicles, the phone's photos, the trunk's new key, and Ctrl+F12, which should save a ZIP for a defect of the picture.
- In the launcher: several mods at once and a start from Steam with shaders to make. Only our automatic tests have tried
  them.
- Suspect Native on an ultrawide screen: we only have a 16:9 one here. We have seen the interface at that
  width, with black bars, but not the picture taking the screen's shape by itself. With a wide picture we have not seen the minimap or the marks in the world yet, nor moved the cursor with a
  mouse. The dark strip behind the map's tabs does not reach the sides: it is only how it looks.
- The fix for the error "no low addresses are to be had" on a PC that had it.

In SUSPECT CLASSIC:
- Best picture: we can only try it on an RTX 3070 with 8 GB. If you have 10 GB or more, tell us how it runs.
- DLSS 5 Neural Rendering on an RTX 50: we do not have one. If you do, please confirm how it looks. NVIDIA's
  file comes with the engine.
- DLSS 5 on RTX 20, 30 and 40: we have not tried it in the game in this version.
- Pink squares and flicker at night: they may still be there.
- With ray-traced global illumination, dark silhouettes can stay for an instant behind what moves. If you see them, tell us
  which level you have in "Global illumination quality" and whether "Ultra Ray-Traced GI" is on.
- With frame generation on, the shadow of what moves can come out double, the picture can smear while you drive and map
  icons can jump a little. If it bothers you, turn it off in F10 > "NVIDIA and upscaling" > "Frame Generation".
- Minigames: we do not know if all of them can be finished with keyboard and mouse. If one does not work, hold Alt to move
  the right stick with the mouse, or tap it twice to keep it on.
- Cards of 6 to 8 GB: we need to know if loading ends without the game closing.
- Beer RR on cards with 10, 12 or 16 GB: we only have one with 8 GB. F10 says under "Running now" whether it really runs.
  On 6 GB it stays off by itself.
- 7.1 sound: we know nothing about it yet. A player told us that 5.1 works for them. If the voices are missing, go back to
  "Game's own".
- Linux: nobody has tried SUSPECT CLASSIC 3.2.1 there.
- VIrage on AMD, Intel, RTX 40 and RTX 50 cards: we have not tried it.
- The new fog and water filters: not looked at in motion, with smoke or rain, each on its own, or on AMD or Intel.

Known problems of 3.3.1:
- On Radeon and Intel Arc cards, SUSPECT NATIVE can close as you enter the game's world. It is not fixed. If it happens
  to you, send us the report.
- Odd dots or patches in the reflections on water, and a black screen when the game is opened from Steam.
- In SUSPECT NATIVE: a trail on cars or a car that shows double with FSR, and textures that take long to arrive.
- With ray-traced shadows of lamps at High or Ultra, a lit wall can show white and black dots. On Radeon and Intel cards,
  the edge of the shadow can also come out in steps. 3.2.2 does the same.
- With MVFG, a light strip can still show under other cars while they move, and signs very close to you come out broken.
- On an RTX 50, a car's windshield may look odd. It comes from the effect we leave out so that the game does not close
  when glass breaks.
- On an RX 9070 XT, a tester of 3.2.0 saw light flicker on the glass of some cars, and shadows under cars that sometimes
  disappear.
- On Intel Arc cards, Suspect Native is slow: an Arc B580 stays at about 25 FPS at 1080p, in our only measurement. With ray
  tracing on, the light is wrong. At sunset, some places are too bright.
- On Linux with a Radeon, Suspect Native ran at about 5 FPS. 3.3.0 turns the fix on when our launcher starts it. With
  another one, put radv_wait_for_vm_map_updates=true in front of what starts Proton. We have not confirmed it.
- On Linux with an NVIDIA card, Suspect Native can stop the graphics card, and it stutters. There is no fix for it.
- In Suspect Native at 3840x2160, the HUD can flicker or show double if you turn frame generation on while playing. Restart
  the game once.
- In Suspect Native, until all the shaders are made, the game may stop for some seconds the first time it shows something.
- After a start from Steam in which the launcher opened, Steam shows the game as running until you close the launcher.
- Series X takes a lot of memory. On our PC with 16 GB, the seven-pass test with Classic left Windows with almost no
  free memory: close other programs.
- Series X is not validated without a 4K screen.
- In Suspect Classic, driving very fast stutters. 3.0.0 does the same.
- VIrage with Suspect Classic does not start if Suspect's data folder is inside a folder named mods, plugins or mfg.
- In Suspect Native, VIrage with its own settings can give figures well below what you see while playing. It comes from
  how the benchmark measures; it does not happen while playing. We have not seen it in Classic.


IF SOMETHING GOES WRONG
-----------------------
- SUSPECT NATIVE does not start: the launcher says why and offers "Switch to SUSPECT CLASSIC". If it says that the
  graphics driver is too old, update the driver and open the launcher again.
- SUSPECT NATIVE closes: the first page says the cause, if the log gives it, and what to do. If it is not known, it says
  so: press "Create ZIP" and send us the report. If it began when you updated, try "Go back to" in Library > Versions.
- SUSPECT NATIVE shows black bars on an ultrawide screen: choose your screen's resolution in F1 > Picture > "Resolution",
  or in Display, in the launcher, and restart the game.
- In SUSPECT NATIVE, generated frames look broken: if there are fewer than 20 real ones per second, F1 tells you. Use a lower
  DLSS or FSR mode, less ray tracing or a lower frame generation.
- The launcher says "Not on this PC" under an engine: your card cannot run it. Hold the pointer over it to see why.
- The first start seems stuck: it can take a long time, with either engine. Leave it open.
- After updating, a 2.x launcher shows an empty installation: nothing is lost. Your data is in %LOCALAPPDATA%\Suspect
  (see NEW NAMES: WHAT CHANGES FOR YOU).
- The launcher says that the data folder is on a drive that does not answer: connect that drive and open it again. If it
  is a folder you chose and you want to go back to the usual one, delete %LOCALAPPDATA%\Suspect\home.txt.

In SUSPECT CLASSIC:
- The game closes by itself since you updated to 3.0.0: do step 7 again. The driver profile has to be set again, because
  the game's file has a new name.
- The picture is blurry on an RTX card: look in F10 > "NVIDIA and upscaling" to see whether DLSS is running. If it is not,
  do step 5 again.
- The game does something odd and you use mods: try "Play once without mods" first, in Mods.
- Insert opens no menu: that is normal in 3.0.0 (see MODS).
- A save was lost: look for an earlier one in Library > Saved games. The launcher makes a copy after each session.
- It runs slowly with "Best picture": choose another preset in the same place and start the game again.
- The mouse stops turning the camera where there is no minigame: tell us where you were.
- It does not start after changing a setting: Diagnostics > "Restore stable settings". It works if you had already
  played for five minutes without changing anything.
- The last session ended badly: in Play, use "Start once with gentle settings". It lowers the graphics and loads no mods,
  for that run only.
- It stutters or runs short of memory: close the browser and other programs before playing. The launcher warns you when less
  than about 18 GB are free between memory and page file.
- Something looks wrong and you do not know which option it is: F10 > "Image" helps you find it.


REPORT A PROBLEM
----------------
1. Launcher > Diagnostics > "Create ZIP". It is not sent by itself: you send it. The launcher removes your user name, PC
   name and folders. Do not use "Create ZIP with memory dump" unless we ask for it: it can contain personal data.
2. Say which engine you were using, what you were doing, your card and your processor. For picture problems, a photo or a
   video helps a lot.
3. Write to us on Fluxer. The launcher has a button for it:
   Fluxer:  https://fluxer.gg/yH120KAu
Suspect Native is a modified version of another free project, built by us with our identity. Report its problems to us,
not to the authors of that project.


CHECK THE FILES
---------------
SHA256SUMS.txt has the SHA-256 of each file. To check one, open PowerShell in the folder where you have it and write, for
example:
  Get-FileHash .\Suspect-Launcher.exe
The "Hash" it shows must be the same as the one in SHA256SUMS.txt. It does not matter if its letters are capitals.


UNINSTALL
---------
Almost everything is kept in %LOCALAPPDATA%\Suspect, including your saved games and the copies you made in Saved games.
Settings > Folders shows the folder in use: if your launcher still uses %LOCALAPPDATA%\VIctorySuspect, it is that one.
If you chose another data folder, it is there: delete that one too, and copy out of it what the next lines name.
If you want to keep your saved games, before you delete anything go to Storage > "Backups" > "Back up now" and check
that the ZIP is in the folder shown there (unless you changed it, Documents\Suspect Backups, or Documents\VIctory
Suspect Backups if you already had that one from an earlier version). It holds the games in use, not the copies in Saved
games. Your screenshots (screenshots folder) and your mods (mods folder) are in the data folder too: copy out what you
want to keep.
Suspect Native is in %LOCALAPPDATA%\Suspect\native, with its own saved games (native\home\data), settings and caches.
Copy that data folder out too if you want to keep them.
Then close the launcher and delete %LOCALAPPDATA%\Suspect, %LOCALAPPDATA%\com.suspect.victory.launcher and the launcher.
To reach those folders, type %LOCALAPPDATA% in File Explorer's address bar. If you moved the cache, it is where you put
it. If you did step 7, the driver profile stays; it does not affect other games.


LICENCE AND CREDITS
-------------------
Suspect is free software under the GPL-3.0 or later. It is built on other free projects, which are named in
NOTICE.md (Suspect Classic) and in LAUNCHER-NOTICE.md (the launcher and Suspect Native). The full credits and the licences
of third parties are in the licences ZIP. The source code is in its own ZIP. It is not related to the game's developer or
publisher, Microsoft, NVIDIA, AMD or Intel.

Suspect Native 3.3.1 is a modified version of Darner Native v2026.12.28.01, by TrustNo1 and its contributors, under the
GPL-3.0 or later. We changed the names and texts that it shows, the look of its windows and menus, its icon, and how it
starts from our launcher, and it has some additions of ours. MVFG comes from Swordpdf's ps5-mvfg, brought to the PC by Yve
(Omnicrash); XeSS from Vodka and MrEikka's jaxe; the moving shadows with FSR from LarpCity and Amelo32's larp; hair from
LarpSandwich Native, by MochaMishu; Fast Simulation and the water from the PengVIn contributors; the steady indirect light
from Beer. The wide interface is by LooN, after VI-Ultrawide, by outcome (MIT).
Corrections of the picture come from WingVIn, Mandy (OreoFR and underlight3d), clancy-larp (ka1qux), Tequila
(recompdev), Kosko4578 and vodka-continued (ClemEsBot1).
Wet and worn ground, by Bionov (larp-more-better). What FSR gets of the game, after the PengVIn and Coroq contributors. On
Radeon cards, the painted weapons, by badswine for Victory Bogdy (ByBogdy), and the lights in the rain, by ka1qux
(clancy-larp).
The Steam Controller and gyro aiming, by SMT; the phone's photos, after the Coroq contributors; the HUD at 4K, after
lixonik's work for Vodka; the speed limiter, by StuartVoid and Chris346logo; gunfire in the triggers, by gravel-owl and
SkullboyNL; narrow glass, by YourDevil54 and ClemEsBot1.
New in 3.2.1: the fixes for Intel cards, from Mandy (OreoFR and underlight3d), with work of MaxiMaster3557
(cnf-larp-arc-b580) and Zum0DePapaya, and ideas of the Coroq contributors; those for Radeon cards on Windows, from Xiaohu
Launcher by larpxiaohu, and on Linux, by one of Suspect's testers; mirrors with Ray Reconstruction, by Zenka for Darner; the
texture cache, the light with ray tracing off and the start with mods that change the controller code, from later versions
of Darner.
Reset all, its copies and Auto-detect for the monitor's shape, by sikrohytv125. The shaders' folder, and the MFG Unlocker on
PCs with two graphics cards, by rohKane.
Turned on in 3.3.0: on Radeon with Linux, the fix for the frame rate, by one of Suspect's testers.
LAUNCHER-NOTICE.md lists each change. It is not a release of Darner's: its authors did not make it
and do not answer for it. Darner's own source is at the tag v2026.12.28.01 (commit
738fa445bb6b646a024bc0aa9401339d7f14f081):
https://git.gtahub.st/TrustNo1/Darner
The source with our changes is in this release, in a ZIP of its own: Suspect-Native-3.3.1-source.zip. NVIDIA's
DLSS and Streamline files, AMD's FidelityFX files, Intel's XeSS files and SDL3 are not in Suspect Native. Microsoft's Direct3D 12 runtime
(Agility SDK, D3D12Core.dll) is inside its file, under Microsoft's licence, whose text is with the licences.

VIrage 1.1.2, by the VIrage and BenchFlight contributors (GPL-3.0-or-later), is not inside Suspect: the launcher downloads
it from its own releases when you ask for it, with its licence and credits.
https://github.com/VIrage-bench/VIrage

This version has work and ideas of other free projects. Thank you to everybody in them. All are GPL-3.0-or-later unless it
says otherwise.
In Suspect Native, which is a modified version of Darner with our identity (everything else in it is theirs, but for what is
named above):
- Darner, by TrustNo1 and its contributors. Its CREDITS.md names everybody who wrote it, and credits the fps increase of
  its native version to mitto#8477.
- Hustler, by CoinTosser: the game as a Windows program of its own, which Darner's native version is built on. Below it,
  larp by CNF and LarpCity.
- VIctory, by Marvisak and contributors, and its forks. VI-Patch, by ZiZc3.
- TrueKeys, by FiveNine (GPL-3.0-only): keyboard and mouse controls. With it, Kenney's Input Prompts (CC0), ClearW0lf's
  bindings editor and letters after DejaVu Sans Bold (Bitstream Vera licence).
- Vodka, by skuza: many parts, among them Frame Warp, adapted there from tomk134's vodka-fw, with what chasmlol's
  reflex2-framewarp-reshade (MIT) showed.
- The rain fix of Enlil, based on KetcappDev's Universal Rain Fix (MIT).
- DropItLikeItsHot, by ParkerMcI: shader translator speedups.
- SAS CNF LARP LAUNCHER, by SASKOMANDO (GPL-3.0): the camera's turn limit.
- ImpulseTriggersVI, by okone1995 (GPL-3.0): Xbox impulse triggers.
- worldsmith by worldsmithh and the worldsmith contributors (WorldSmithTrainerVI): the trainer.
- Menyoo DX12, by joeplenty (MIT): Online, and the trainer's weapon list.
- Meritline, by SumoNoir (MIT): achievements.
- BCPack BC2 constants by the Xbox2Windows contributors (MIT), NVIDIA Image Scaling SDK (MIT), AMD D3D12 Memory Allocator
  (MIT), libdeflate by Eric Biggers (MIT) and Opus by Xiph.Org and others (BSD).
Darner's own NOTICE.md has many more names. It is the complete list, and it comes with Suspect Native.
In the launcher, new in 3.0.0:
- Polka, by tomk134 and GASBOGAMES (https://github.com/polka-port/polka): how a launcher hands a start to this engine and
  tells how far it is, which we studied. Its own credits name LarpSandwich Native (MochaMishu) and Clyxly Native (tikD1337).
- Larp More Better v0.9.0 "Moonshot" (https://github.com/larp-more-better/larp-more-better) and its contributors: how the
  launcher tells a card's maker, family and driver, and the two memory fixes of Suspect Classic.
In Suspect Classic, from 2.4.0:
- Darner, by trustno1-coder: in frame generation, the wait for the finished picture, no generated picture after a cut, and the
  memory given back. The start that ended at "Game Init", and the scripts that ask for something that is gone.
- PengVIn, by PengVIn: the long pause, the jobs, the interiors, the people and the menus. The interiors come there from
  mythical-larp and VIne-xmem. Also the idea of checking that a generated picture uses the data of its own frame.
- LarpCity, by gamingwithhomie, with vanya890, Nicolas Ferreira and Tang000010: the controllers, the reflections that flashed
  and the textures when memory runs short. After work and ideas of Fuad (Battlemage Unified), saurabhbhoir456, ZakME and
  ZerefDragnee1l.
- VODKA, by skuzadev and its contributors: the very full scenes, by grosterr and sanleesam.
- Clancy, by ka1qux: entries of the game without a type.
- Mandy, by OreoFR: three faults of threads and memory, after work of skuzadev, twinsticks and Tequila.
- DropItLikeItsHot, by ParkerMcI: the game that closes after a crash.
- larp-more-better: Beer RR reads the right pictures, by ntsthay, brought by LaciaMemeFrame (855), less searching for free
  places, by black-reaper000 (678), and MVFG under Wine, by voiceovarian1-max (df51fb4).
- Kelvaroq-Resurrectum and Coroq, by their contributors: the glass under water.
- Whiskey, by frizzynero, and NEAT, by clemthohere: the dark squares in sunlight.
From 2.3.0:
- Tequila, by recompdev: the split lighting, the start that stands still, the texture sharpness, the parachute guard and part
  of frame generation above 2x.
- Coroq 1.5.1 (https://git.gtahub.st/InternalEXE/coroq), by the Coroq contributors, a fork of Kelvaroq by the Kelvaroq
  contributors: the motion for frame generation on RTX 40 and 50, the lights under DLSS 5, the late frame data, Sticky Keys,
  memory that is asked for again and three fixes of the launcher.
- Polka, by tomk134: the guard for the crash on the title screen and the progress by work.
- larp-more-better and its contributors: the engine ours is based on, itself based on larp-frontier by CuddlyBlanket. From its
  pull requests: voiceovarian1-max and mattebad (779), brunofgmag (766 and 769), duykamke (822), davemathews12 (791, 792 and
  796) and Amelo32, who found the cause of the frame pacing fault.
- VODKA, by skuzadev and its contributors: the split lighting, with the work of @uttogg and recompdev, the rule for the Reflex
  sleep, and fixes of earlier versions.
The work of earlier versions keeps its credits: Kelvaroq-Resurrectum, Fidelity by 808squigg, PengVIn, larp-frontier by
CuddlyBlanket, LarpCity, Darner, Jaxe by MrEikka, larp-huang, RenoDX and openNR by clshortfuse, and VI-Ultrawide by outcome.
All the credits: https://github.com/DKSus17/Suspect/blob/v3.3.1/engine/NOTICE.md
                 https://github.com/DKSus17/Suspect/blob/v3.3.1/launcher/NOTICE.md


Linux (experimental)
https://github.com/DKSus17/Suspect/blob/v3.3.1/launcher/linux/README.md
