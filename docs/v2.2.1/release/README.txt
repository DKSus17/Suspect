VICTORY SUSPECT 2.2.1
=====================
(Español: LEEME.txt)

An engine and launcher for Windows, optimised for NVIDIA, that run your own copy of the game. It is free and open source.
No game files are included here.

v2.2.1 · Best picture, reflections and fixes for saving

- Saved games: if another program, such as an antivirus, has the save open just as the game saves, the engine tries again.
  Before, that save was lost. The launcher no longer gets in the game's way while it saves, either.
- Best picture: a new preset, in F10 > "Display" > "Graphics Preset" and in the launcher, Settings > "Presets & copies". It
  sets the best picture that fits in your card's memory: one for 8 GB, one for 10 or 12 and one for 16 or more. It costs
  frame rate.
- Reflections: Ray Reconstruction gets more data about water, wet ground and cars. They should look sharper and steadier as
  you move.
- Light, shadows, trees and hair: changes to stop dark trails, dots in shadows and blocks that flash in glass.
- Frame generation: changes for the double shadow, the smear while driving and the icons that jump.
- Shadows of street lights: at night, hedges and plants cast their shadow. Best picture turns them on.
- DLSS 5: NVIDIA's model for RTX 50 comes with the engine. An RTX 20, 30 or 40 needs the openNR build, which is not
  included: the launcher looks for it by itself on your PC. There is a new option too, "Neural Rendering style": if DLSS 5
  looks too strong, try "Standard".
- DLSS, Ray Reconstruction, NVIDIA's frame generation and Reflex come with the engine: you no longer have to import them.
- Drop to 2 FPS: fixed. It happened on 8 GB cards when you changed the upscaling or the resolution while playing.
- 8 GB cards: the engine shares out the memory in another way, for less stutter.
- Minigames: the mouse moves the right stick by itself, without holding Alt.
- Crashes: the engine catches four known faults that closed the game.
- Mod menu: if the antivirus takes it away, the launcher tells you.
- Screen: 3840x1080, Windows scaling above 100% and whole loading pictures on ultrawide screens.

We have seen Best picture, the shadows of street lights and the 2 FPS fix in the game, on an RTX 3070 with 8 GB. The rest
is done, but still has to be seen in play: if something looks wrong, tell us.

Everything that is new, and how each thing is used: https://github.com/DKSus17/Suspect/releases/tag/v2.2.1


WHAT YOU NEED
-------------
- 64-bit Windows and an NVIDIA card: GTX 16, RTX 20 or newer.
- Your own copy of the game, best on your fastest drive.
- About 10 GB free on the cache drive. The engine's ZIP is about 371 MB. If you are short of space, you can move the cache in Storage.
- If the launcher says that engine files, vcruntime140.dll or msvcp140.dll are missing, install this from Microsoft,
  open the launcher again and, in Versions, press "Use" on 2.2.1 if it is not "In use":
  https://aka.ms/vs/17/release/vc_redist.x64.exe

In the launcher, Saved games, Storage and Versions are in the "Library" menu; Diagnostics and "Windows & PC" are in
"Tools"; Settings is the gear at the top.


IF YOU USED AN EARLIER VERSION
------------------------------
First make a copy in Library > Saved games > "Make a copy".
From 2.0.0, 2.0.1, 2.1.0 or 2.2.0, your launcher can do it: when it opens, it says that there is a new version. Update the
launcher first and then the engine, in Library > Versions, and check that 2.2.1 says "In use".
Update both: the fixes for saved games are split between them.
By hand: close the game and the launcher. Replace VIctory-Suspect-Launcher.exe with the new one and put
VIctory-Suspect-Engine-2.2.1.zip in that same folder, without extracting it. Open the launcher and go on from step 4.
- Your saved games and settings stay. If your keys changed when you came from 1.x, the launcher can bring them back:
  Controls > "Your keys from 1.x", with the game closed.
- You keep your shaders too: very few are made again, fewer than a hundred in our test with 2.2.0.
- If you used the "High-End PC" preset, choose it again. Once is enough. Your settings hold two earlier values, which hid
  small objects and made textures blurrier. Until then it shows as "Custom". If you already did it in 2.2.0, there is no
  need.
- With an empty cache the first launch can take 30 minutes or more.
- The earlier engine stays in Versions. To go back to it, press "Use" there.


INSTALL
-------
1. If you downloaded everything in one ZIP, extract it first (right-click > "Extract All"); do not open the launcher from
   inside the ZIP. Keep all the files in the same folder. Do not extract VIctory-Suspect-Engine-2.2.1.zip.

2. Open VIctory-Suspect-Launcher.exe. It is not signed, so Windows may show a blue warning. If you want to go on:
   "More info" > "Run anyway". If your antivirus blocks it, do not turn the antivirus off: check the file (see CHECK THE
   FILES) and tell us.

3. Settings > "Game folder" > choose the folder that has game_scarlett_master.exe.

4. Library > Versions > "Download engine". If the engine's ZIP is in the launcher's folder, it takes it from there and
   downloads nothing. If you already had an engine, the button may be called "Update and restart". Check that 2.2.1
   then says "In use". If the version shown above the button is earlier than 2.2.1, do not press it: use "Add local
   ZIP" and choose VIctory-Suspect-Engine-2.2.1.zip.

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
another. We have not repeated that test with 2.2.1.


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
- Beer RR on 8 and 10 GB cards: it stays off. F10 says under "Running now" whether it really runs.
- 7.1 sound: we know nothing about it yet. A player told us that 5.1 works for them. If the voices are missing, go back to
  "Game's own".
- Linux: nobody has tried 2.2.1 there.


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

This version has work and ideas of other free projects. Thank you to everybody in them:
- larp-more-better v0.8.1 and its contributors (GPL-3.0-or-later): the engine ours is based on, with later fixes of
  theirs. It is based on larp-frontier by CuddlyBlanket.
- VODKA, by skuzadev and its contributors (GPL-3.0-or-later): fixes for crashes, memory and loading, the hair colours,
  the water data for Ray Reconstruction and part of DLSS 5.
- Kelvaroq-Resurrectum (https://git.gtahub.st/Resurrectum/Kelvaroq-Resurrectum), by the Kelvaroq contributors
  (GPL-3.0-or-later): the memory wait of DLSS 5 on RTX 50 and, with VODKA, its styles; part of the water and clear
  coat data for Ray Reconstruction; part of the ultra global illumination; hidden graphics settings of the game; the
  idea of the Best picture preset; and the guard against one of the crashes.
- Fidelity 1.7.2, by 808squigg (GPL-3.0-or-later): wet ground and clear coat data for Ray Reconstruction, the indirect
  light and corrections of the game's picture, some of them from PengVIn.
- LarpCity, Amelo32's larp, Darner, Jaxe, Tequila and larp-huang (GPL-3.0): the motion of shadows in frame generation,
  and other fixes.
- VISE 0.9.5, by letilav0 (MIT): the mod menu, with our name and colours.
- RenoDX and openNR, by clshortfuse, and VI-Ultrawide, by outcome (MIT): the HDR method, the DLSS 5 build for RTX 20,
  30 and 40 (not included) and the loading pictures on wide screens.
All the credits: https://github.com/DKSus17/Suspect/blob/v2.2.1/engine/NOTICE.md


Linux (experimental)
https://github.com/DKSus17/Suspect/blob/v2.2.1/launcher/linux/README.md
