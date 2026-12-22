VICTORY SUSPECT 2.0.0
=====================
(Español: LEEME.txt)

An engine and launcher for Windows, optimised for NVIDIA, that run your own copy of the game. It is free and open source.
No game files are included here.


WHAT YOU NEED
-------------
- 64-bit Windows and an NVIDIA card: GTX 16, RTX 20 or newer.
- Your own copy of the game, best on your fastest drive.
- About 10 GB free on the cache drive. If you are short of space, you can move the cache in Storage.
- If the launcher says that engine files, vcruntime140.dll or msvcp140.dll are missing, install this from Microsoft,
  open the launcher again and, in Versions, press "Use" on 2.0.0 if it is not "In use":
  https://aka.ms/vs/17/release/vc_redist.x64.exe

In the launcher, Saved games, Storage and Versions are in the "Library" menu; Diagnostics and "Windows & PC" are in
"Tools"; Settings is the gear at the top.


IF YOU USED AN EARLIER VERSION
------------------------------
Close the game and the launcher. Replace VIctory-Suspect-Launcher.exe with the new one and put
VIctory-Suspect-Engine-2.0.0.zip in that same folder, without extracting it. Open the launcher and go on from step 4.
- Your saved games and settings stay. If you had changed any keys, check them in F10 > "Mouse and keyboard": you may have
  to choose them again.
- All the shaders are made again the first time: it can take half an hour or more. That is normal, and so are some
  stutters.
- The earlier engine stays in Versions, in case you want to go back to it.


INSTALL
-------
1. If you downloaded everything in one ZIP, extract it first (right-click > "Extract All"); do not open the launcher from
   inside the ZIP. Keep all the files in the same folder. Do not extract VIctory-Suspect-Engine-2.0.0.zip.

2. Open VIctory-Suspect-Launcher.exe. It is not signed, so Windows may show a blue warning. If you want to go on:
   "More info" > "Run anyway". If your antivirus blocks it, do not turn the antivirus off: check the file (see CHECK THE
   FILES) and tell us.

3. Settings > "Game folder" > choose the folder that has game_scarlett_master.exe.

4. Library > Versions > "Download engine". If the engine's ZIP is in the launcher's folder, it takes it from there and
   downloads nothing. If you already had an engine, the button may be called "Update and restart". Check that 2.0.0
   then says "In use". If the version shown above the button is earlier than 2.0.0, do not press it: use "Add local
   ZIP" and choose VIctory-Suspect-Engine-2.0.0.zip.

5. DLSS and Reflex (RTX only). These files are NVIDIA's and we cannot include them:
   - Graphics > "NVIDIA settings" tab > open "Advanced settings" > "NVIDIA's files" > "NVIDIA's download page".
     Download the Streamline SDK 2.14.16 ZIP (263 MB), not the "Source code" one.
   - In the same place, press "Choose ZIP" and pick it without extracting it.
   - If you already had them in an earlier version, the launcher copies them from it.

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
- F10 > "Optimize for my PC": suggests values for your PC.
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
- An add-on car can fail or close the game. If that happens, remove it and tell us.


PERFORMANCE
-----------
The engine is built with PGO: the compiler was trained with real play. In the same place, with the same camera and a
similar load, we measured 27.1 FPS, against 26.1 without PGO. That is
one measurement per engine, with an earlier build of 2.0.0 and on one PC (Ryzen 5 5600X, RTX 3070, 1080p with DLSS, no
frame generation). Results vary from one PC to another.


WHAT WE ALREADY KNOW
--------------------
- With frame generation on, shadows and map icons can jump a little. If it bothers you, turn it off in F10 > "NVIDIA and
  upscaling" > "Frame Generation".


IF SOMETHING GOES WRONG
-----------------------
- The first start seems stuck: it can take a long time. Leave it open.
- The picture is blurry on an RTX card: look in F10 > "NVIDIA and upscaling" to see whether DLSS is running. If it is not,
  do step 5 again.
- The game does something odd: turn the mod menu off first and try again.
- It does not start after changing a setting: Diagnostics > "Restore stable settings". It works if you had already
  played for five minutes without changing anything.
- The last session ended badly: in Play, use "Start once with gentle settings". It lowers the graphics and loads no mods,
  for that run only.
- It stutters or runs short of memory: close the browser and other programs before playing.


REPORT A PROBLEM
----------------
1. Launcher > Diagnostics > "Create ZIP". It is not sent by itself: you send it. The launcher removes your user name, PC
   name and folders. Do not use "Create ZIP with memory dump" unless we ask for it: it can contain personal data.
2. Say what you were doing, your card and your processor. For picture problems, a photo or a video helps a lot.
3. Write to us wherever you like. The launcher has a button for each:
   Discord: https://discord.gg/fN5pAaDZgJ
   Fluxer:  https://fluxer.gg/JFDI8D1K
   Patreon: https://www.patreon.com/suspectproject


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
VIctory Suspect is free software under the GPL-3.0 or later. It is built on other free projects,
which are named in NOTICE.md. The mod menu is a modified version of VISE 0.9.5 by letilav0 (MIT
licence). The full credits (NOTICE.md) and the licences of third parties are in the licences ZIP. The source code is in
its own ZIP. It is not related to Rockstar Games, Take-Two, Microsoft or NVIDIA.
