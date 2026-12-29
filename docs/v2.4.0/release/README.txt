VICTORY SUSPECT 2.4.0
=====================
(Español: LEEME.txt)

An engine and launcher for Windows, optimised for NVIDIA, that run your own copy of the game. It is free and open source.
No game files are included here.

v2.4.0 · Beer RR on cards with less memory

- Beer RR (Raw Reflections) stayed off on cards with 8 and 10 GB. It now runs there: the textures it needs have up to 384 MB
  of their own.
- On cards with 12 and 16 GB, it could stop working when memory ran short. It now goes on.
- The "PS5 Pro" and "High-End PC" presets have it on, so you may see it without having turned it on. If you do not
  like it or the game stutters, turn it off in F10 > "NVIDIA and upscaling" and restart.
- Frame generation on "Auto": where NVIDIA's cannot run (RTX 20 and 30, or GPU scheduling off), the engine's own (MVFG) now
  makes the frames instead of AMD FSR, with 2x to 6x. If you had 3x or more saved, it now takes effect, except with VSync at
  60 Hz or below. To go back, choose AMD FSR as the frame generator (SUSPECT_FRAME_GENERATOR=fsr).
- Processors with 6 cores and 12 threads: the picture is now recorded with six threads, not five. On a Ryzen 5 5600X with an
  RTX 3070 the frame rate went from 24.9 to 27.3 FPS, measured on the 2.3.0 engine with this one change. To go back:
  SUSPECT_SUBRENDER_WORKERS=5.
- Crashes, picture and controls: more fixes, listed in the release notes.

Seen on our PC (Ryzen 5 5600X, RTX 3070 with 8 GB): Beer RR runs along our whole test route, and the route gave 27.5 FPS
with this engine and 25.5 with that of 2.3.0, one run of each. With MVFG, the generated pictures still trail beside the car
when you drive fast: if it bothers you, choose AMD FSR as the frame generator. The rest has not been seen in play yet.

It also has everything of 2.3.0:

- Broken lighting on processors with 8 cores or more: the parts of the lighting that the engine records at the same time no
  longer write over each other's data.
- RTX 40 and 50: NVIDIA's frame generation got the motion in the wrong unit, and what moves fast left a trail. We have none
  of these cards: tell us how it looks.
- 3x and 4x with NVIDIA's generation on RTX 20 and 30: they still need an external MFG Unlocker, which is not included. The
  engine keeps the multiplier you ask for when it can, and goes down one step at a time when it cannot.
- Import from another launcher: in Settings, bring your options and keys from VODKA, Tequila, larp-more-better, VIctory
  Bogdy, Coroq or Kelvaroq. You see every change first and you can undo it.
- Borderless on ultrawide screens: a 16:9 picture is no longer blurry there.
- Crashes: fixes for the title screen and for the parachute part of a mission.
- Shaders: the progress bar and the time left go by the work that is left. A start that stands still for 240 seconds goes on.
- DLSS 5: lamps and signs keep their brightness at night.
- Shift five times: Windows no longer opens its Sticky Keys question over the game.
- Intel 13th and 14th generation: the launcher warns you if your processor does not have the microcode that corrects its
  instability.

Everything that is new, and how each thing is used: https://github.com/DKSus17/Suspect/releases/tag/v2.4.0


WHAT YOU NEED
-------------
- 64-bit Windows and an NVIDIA card: GTX 16, RTX 20 or newer.
- Your own copy of the game, best on your fastest drive.
- About 10 GB free on the cache drive. The engine's ZIP is about 371 MB. If you are short of space, you can move the cache in Storage.
- If the launcher says that engine files, vcruntime140.dll or msvcp140.dll are missing, install this from Microsoft,
  open the launcher again and, in Versions, press "Use" on 2.4.0 if it is not "In use":
  https://aka.ms/vs/17/release/vc_redist.x64.exe

In the launcher, Saved games, Storage and Versions are in the "Library" menu; Diagnostics and "Windows & PC" are in
"Tools"; Settings is the gear at the top.


IF YOU USED AN EARLIER VERSION
------------------------------
First make a copy in Library > Saved games > "Make a copy".
From 2.0.0 or newer, your launcher can do it: when it opens, it says that there is a new version. Update the
launcher first and then the engine, in Library > Versions, and check that 2.4.0 says "In use".
Update both.
By hand: close the game and the launcher. Replace VIctory-Suspect-Launcher.exe with the new one and put
VIctory-Suspect-Engine-2.4.0.zip in that same folder, without extracting it. Open the launcher and go on from step 4.
- Your saved games and settings stay. If your keys changed when you came from 1.x, the launcher can bring them back:
  Controls > "Your keys from 1.x", with the game closed.
- You keep your shaders too: very few are made again (2 of 19,325 on our PC).
- If you used the "High-End PC" preset, choose it again. Once is enough. Your settings hold two earlier values, which hid
  small objects and made textures blurrier. Until then it shows as "Custom". If you already did it in 2.2.0, there is no
  need.
- With an empty cache the first launch can take 30 minutes or more.
- The earlier engine stays in Versions. To go back to it, press "Use" there.


INSTALL
-------
1. If you downloaded everything in one ZIP, extract it first (right-click > "Extract All"); do not open the launcher from
   inside the ZIP. Keep all the files in the same folder. Do not extract VIctory-Suspect-Engine-2.4.0.zip.

2. Open VIctory-Suspect-Launcher.exe. It is not signed, so Windows may show a blue warning. If you want to go on:
   "More info" > "Run anyway". If your antivirus blocks it, do not turn the antivirus off: check the file (see CHECK THE
   FILES) and tell us.

3. Settings > "Game folder" > choose the folder that has game_scarlett_master.exe.

4. Library > Versions > "Download engine". If the engine's ZIP is in the launcher's folder, it takes it from there and
   downloads nothing. If you already had an engine, the button may be called "Update and restart". Check that 2.4.0
   then says "In use". If the version shown above the button is earlier than 2.4.0, do not press it: use "Add local
   ZIP" and choose VIctory-Suspect-Engine-2.4.0.zip.

5. DLSS and Reflex (RTX only) come with the engine: there is nothing to download or import. They are NVIDIA's files,
   unmodified, under its own licence.
   DLSS 5 is experimental, you can play without it, and it stays off until you turn it on in F10 > "NVIDIA and upscaling":
   - RTX 50: NVIDIA's model comes with the engine. There is nothing to look for.
   - RTX 20, 30 or 40: you need the openNR build of nvngx_dlssnr.dll, which is not NVIDIA's and is not included. It has the
     same name as NVIDIA's file, but the launcher does not take one in place of the other.
   - If you already have the openNR build on the PC, the launcher looks for it by itself when it opens, checks that it is
     the right one and copies it to its place. It downloads nothing. You can also drop the file, its ZIP or its folder on
     the window.
   - To look again: Graphics > "NVIDIA settings" tab > "Look for DLSS 5 on this PC". The button is shown while the file
     is missing.

6. Graphics > open "Advanced settings" > "Starting point" for your card > "Apply". If it says "In use", it is done.

7. Recommended: Tools > "Windows & PC" > "Driver profile" > "Set the profile". Without it the game may close by itself.
   It changes a single driver value, for victory-suspect.exe only. Windows asks for administrator permission.


FIRST START
-----------
Press PLAY. The engine makes its shaders, and the first start takes the longest. Do not close it while it prepares: the
game opens by itself when they are ready. There may be stutters at first; that is normal.


WHERE THE OPTIONS ARE
---------------------
- Launcher: it has all the engine's options, in English and Spanish. The language is changed in Settings.
- Updates: when it opens, the launcher looks at our GitHub (github.com/DKSus17/Suspect) for a new version of the launcher
  or the engine. If there is one, the first page says so: press "See the update" and then "Update and restart". You can
  also look yourself in Library > Versions > "Check GitHub".
- F10: settings menu inside the game, with an explanation of each option. On a controller, View and Menu together.
  Change what you like and press "Apply". Some options take effect at the next start, and the menu says so.
- F10 > "Optimize for my PC": measures your PC and proposes settings for the FPS you choose.
- F9: performance monitor. Each press goes through compact, advanced, developer and hidden.
- Launcher music: the note button at the top. Choose a song of yours, its volume and the minute it starts at. It plays
  when you open the launcher and fades out as the game opens.
- Insert: mod menu. On a controller, RB and d-pad left.


MOD MENU
--------
It is VISE 0.9.5 by letilav0, with Suspect's name and colours. It comes with the launcher and it is on. The old F2 menu is
gone.
- For story mode only. Before you use it, make a copy in Saved games > "Make a copy": what you change is kept in your
  save.
- To turn it off: launcher > Mods > "Mod menu in the game". It takes effect at the next start.
- If your antivirus takes it away, the launcher says so in Play and in Mods. The game still starts, without the menu. Do
  not turn your antivirus off: tell us about it. The launcher tries by itself now and then. To try at once, press "Put it
  in now" in Mods.
- An add-on car can fail or close the game. If that happens, remove it and tell us.
- Mods has another mod menu, as an optional download. It is not in these files and it starts turned off. We have not tried
  it in the game.


PERFORMANCE
-----------
The engine is built with PGO: the compiler was trained with real play. In the same place, with the same camera and a
similar load, we measured 27.1 FPS, against 26.1 without PGO. That is one measurement per engine, with an earlier build
of 2.0.0 and on one PC (Ryzen 5 5600X, RTX 3070, 1080p with DLSS, no frame generation). Results vary from one PC to
another. We have not repeated that test with 2.4.0.


WHAT WE ALREADY KNOW
--------------------
Not all of this version has been tried in the game. Nobody has confirmed yet:
- Best picture: we can only try it on an RTX 3070 with 8 GB. If you have 10 GB or more, tell us how it runs.
- DLSS 5 Neural Rendering on an RTX 50: we do not have one. If you do, please confirm how it looks. NVIDIA's
  file comes with the engine.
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
- Linux: nobody has tried 2.4.0 there.


IF SOMETHING GOES WRONG
-----------------------
- The first start seems stuck: it can take a long time. Leave it open.
- The picture is blurry on an RTX card: look in F10 > "NVIDIA and upscaling" to see whether DLSS is running. If it is not,
  do step 5 again.
- The game does something odd: turn the mod menu off first and try again.
- The mod menu does not open with Insert: see what the launcher's Mods page says.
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
2. Say what you were doing, your card and your processor. For picture problems, a photo or a video helps a lot.
3. Write to us on Fluxer. The launcher has a button for it:
   Fluxer:  https://fluxer.gg/yH120KAu


CHECK THE FILES
---------------
SHA256SUMS.txt has the SHA-256 of each file. To check one, open PowerShell in the folder where you have it and write, for
example:
  Get-FileHash .\VIctory-Suspect-Launcher.exe
The "Hash" it shows must be the same as the one in SHA256SUMS.txt. It does not matter if its letters are capitals.


UNINSTALL
---------
Almost everything is kept in %LOCALAPPDATA%\VIctorySuspect, including your saved games and the copies you made in Saved
games. If you want to keep your saved games, before you delete anything go to Storage > "Backups" > "Back up now" and
check that the ZIP is in the folder shown there (Documents\VIctory Suspect Backups, unless you changed it). It holds the
games in use, not the copies in Saved games. Your screenshots (screenshots folder) and your mods (mods folder) are in
VIctorySuspect too: copy out what you want to keep.
Then close the launcher and delete %LOCALAPPDATA%\VIctorySuspect, %LOCALAPPDATA%\com.suspect.victory.launcher and the
launcher. To reach those folders, type %LOCALAPPDATA% in File Explorer's address bar. If you moved the cache, it is where
you put it. If you did step 7, the driver profile stays; it does not affect other games.


LICENCE AND CREDITS
-------------------
VIctory Suspect is free software under the GPL-3.0 or later. It is built on other free projects, which are named in
NOTICE.md. The mod menu is a modified version of VISE 0.9.5 by letilav0 (MIT licence). The full credits (NOTICE.md) and
the licences of third parties are in the licences ZIP. The source code is in its own ZIP.
This project is not affiliated with the game’s developers, its publishers,
Microsoft or NVIDIA.

This version has work and ideas of other free projects. Thank you to everybody in them. All are GPL-3.0-or-later unless it
says otherwise.
New in 2.4.0:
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
- VISE 0.9.5, by letilav0 (MIT): the mod menu, with our name and colours.
The work of earlier versions keeps its credits: Kelvaroq-Resurrectum, Fidelity by 808squigg, PengVIn, larp-frontier by
CuddlyBlanket, LarpCity, Darner, Jaxe, larp-huang, RenoDX and openNR by clshortfuse, and VI-Ultrawide by outcome.
All the credits: https://github.com/DKSus17/Suspect/blob/v2.4.0/engine/NOTICE.md


Linux (experimental)
https://github.com/DKSus17/Suspect/blob/v2.4.0/launcher/linux/README.md
