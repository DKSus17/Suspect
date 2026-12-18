VICTORY SUSPECT v1.0
====================
(Español: LEEME.txt)

VIctory Bogdy for NVIDIA cards only, with its own launcher. It has been played on two PCs: this version on an RTX 3070
with 8 GB, and the first beta on an RTX 5070 Ti with 16 GB. On other cards it may fail, close by itself or look wrong.


WHAT YOU NEED
-------------
- 64-bit Windows 10 or 11 and a GTX 16, RTX 20 or newer card.
- A processor with AVX2: any Ryzen, or Intel from the 4th generation on.
- 16 GB of RAM. 16 is tight: close the browser, Discord and the like before playing.
- Your own copy of the game (version 1.0.2.1), best on your fastest drive. No game files are included here.
- About 10 GB free on drive C.
- If the launcher says that vcruntime140.dll or msvcp140.dll is missing, install this from Microsoft:
  https://aka.ms/vs/17/release/vc_redist.x64.exe
- If the window does not open on Windows 10, install WebView2, from Microsoft:
  https://developer.microsoft.com/microsoft-edge/webview2/


INSTALL
-------
1. Put VIctory-Suspect-Launcher.exe in a folder. It is downloaded from:
   https://git.victorybogdy.com/victory-bogdy/victory-suspect/releases

2. Open it. It is not signed, so Windows may show a blue warning. If you want to go on:
   "More info" > "Run anyway". If your antivirus blocks it, do not turn the antivirus off: tell us.

3. Settings > "Game folder" > choose the folder that has game_scarlett_master.exe.

4. Versions > "Download engine" (50 MB). It is downloaded, checked and installed by itself. It should then say "In use".
   - Offline: download VIctory-Suspect-v1.0.0.zip separately and add it with "Add local ZIP", without extracting it.

5. DLSS and Reflex (RTX only). These files are NVIDIA's and we cannot include them:
   - Download streamline-sdk-v2.14.16.zip (263 MB) from NVIDIA's official page:
     https://github.com/NVIDIA-RTX/Streamline/releases/tag/v2.14.16
   - In the launcher: NVIDIA Settings > "NVIDIA's files" > "Choose ZIP".
   - If you already have VIctory Bogdy with those files, you can use "Copy from VIctory Bogdy".

6. Graphics > "Starting point" for your card > "Apply".

7. Recommended: NVIDIA Settings > "Set the profile". It changes a single driver value, for victory-suspect.exe only.
   Windows asks for permission.

8. PLAY. The first start prepares the shaders. On our RTX 3070 with a Ryzen 5 5600X that took 33 minutes with
   the beta. It only takes that long once: later versions only prepare what has changed.

9. In the game, F10 > "NVIDIA and upscaling" > "Upscaler". With an RTX it must say "DLSS is upscaling" (with a GTX 16,
   FSR). If it says that DLSS is not available, the picture will look blurry: close the game and do step 5 again.


IN THE GAME
-----------
- F9: performance monitor. Each press goes through compact, advanced, developer and hidden.
- F10: settings menu. Changes are staged and applied together.
- F10 > "Optimize for my PC": suggests values for your card and screen.
- F10 > Benchmark: records 60 seconds and compares results.


MOD MENU (OPTIONAL)
-------------------
It comes with the launcher and is off. It is Bogdy Menu 1.0.0, by ByBogdy, with a change of ours so that it knows this
engine.
- To turn it on: launcher > Mods > "Mod menu in the game". In the game, F2, or RB and d-pad left on a controller.
- For story mode only. First make a copy in Saved Games > "Make a copy": what you change is kept in your save.
- Your own mods (.asi and .dll) go in the folder that Mods > "Open mods folder" opens.
- If the game does something odd, turn it off and try again. If it fails with the menu on, tell us, not ByBogdy.


WHAT TO EXPECT
--------------
Only what we have measured, in real FPS on average:
- RTX 3070, 1920x1080, DLSS, FPS mode, this version: about 27.
- RTX 5070 Ti, 2560x1440, the first beta: 28 to 46, with several settings above the console's.


WHAT WE ALREADY KNOW
--------------------
- When you drive fast, the road may look blurry for a moment and the game may freeze briefly. The game asks for
  thousands of small reads a second and, on our PC, a SATA SSD does not keep up. We are working on it.
- Some objects may flicker black. We do not know the cause yet: if you see it, tell us where.
- There is usually a freeze of half a second or more when the world loads.
- DLSS Frame Generation has only been tried for a few minutes, at 2x on an RTX 5070 Ti with the first beta. Multi Frame
  Generation (3x or more) has not been tried.
- The mod menu has not been tried in play with this engine yet.
- Ray Reconstruction also works with ray tracing off. If you want more FPS, try turning it off.
- Reflex 2 Frame Warp needs another NVIDIA file that we do not include. Leave it off.
- Latency says "no data": it is not measured.
- The launcher downloads engine v1.0, but does not tell you about new versions yet: look at the download page.


IF SOMETHING GOES WRONG
-----------------------
- It does not start after changing a setting: Diagnostics > "Go back to the stable ones". It works if you had already
  played for five minutes without changing anything.
- It is very slow: F10 > "Optimize for my PC" > profile "Performance" > "Prepare every change" > "Apply".
- If you are going to play with a saved game you care about, first: Saved Games > "Make a copy".


REPORT A PROBLEM
----------------
1. Launcher > Diagnostics > "Create ZIP". It is not sent by itself: you send it. The launcher removes your user name, PC
   name and folders. Do not use "Create ZIP with memory dump" unless we ask for it: it can contain personal data.
2. Say what you were doing, your card and your processor. For picture problems, a photo or a video helps a lot.
3. Write to us at https://www.patreon.com/suspectproject. You can support the project there too.


UNINSTALL
---------
Everything is kept in %LOCALAPPDATA%\VIctorySuspect, including your saved games of this version: copy them first if you
want them. Then delete that folder, %LOCALAPPDATA%\com.suspect.victory.launcher and the launcher. Copies of saved
games made with the launcher stay in Documents. If you did step 7, the driver profile stays too; it does not affect other
games.


LICENCE
-------
VIctory Suspect is a modified version of VIctory Bogdy, under GPL-3.0 or later (LICENSE.txt). The source code is on the
same download page, the credits are in NOTICE.md and the licences of third parties are in
VIctory-Suspect-v1.0-licenses.zip. By using it you accept the Microsoft and AMD licences in it. It is not related to Rockstar Games, Take-Two, Microsoft or
NVIDIA.
