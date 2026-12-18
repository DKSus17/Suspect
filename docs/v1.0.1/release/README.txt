VICTORY SUSPECT v1.0.1
======================
(Español: LEEME.txt)

VIctory Bogdy for NVIDIA cards only, with its own launcher. This engine has been played on an RTX 3070 and an RTX 5080,
and its first beta on an RTX 4090 and two RTX 5070 Ti. On other cards it may fail, close by itself or look wrong: tell us.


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


COMING FROM v1.0
----------------
Close the launcher, replace VIctory-Suspect-Launcher.exe with the new one and open it. Then Versions > "Download engine".
Your settings, saved games and NVIDIA's files stay, and v1.0 stays installed: you can go back to it in Versions.
If you played the v1.0.1 beta 2, you already have this engine: there is nothing to download.


INSTALL
-------
1. Put VIctory-Suspect-Launcher.exe in a folder. It is downloaded from:
   https://git.victorybogdy.com/victory-bogdy/victory-suspect/releases

2. Open it. It is not signed, so Windows may show a blue warning. If you want to go on:
   "More info" > "Run anyway". If your antivirus blocks it, do not turn the antivirus off: tell us.

3. Settings > "Game folder" > choose the folder that has game_scarlett_master.exe.

4. Versions > "Download engine" (70 MB). It is downloaded, checked and installed by itself. It should then say "In use".
   - Offline: download VIctory-Suspect-v1.0.1.zip separately and add it with "Add local ZIP", without extracting it.

5. DLSS and Reflex (RTX only). These files are NVIDIA's and we cannot include them:
   - Download streamline-sdk-v2.14.16.zip (263 MB) from NVIDIA's official page:
     https://github.com/NVIDIA-RTX/Streamline/releases/tag/v2.14.16
   - In the launcher: NVIDIA Settings > "NVIDIA's files" > "Choose ZIP".
   - If you already have VIctory Bogdy with those files, you can use "Copy from VIctory Bogdy".

6. Graphics > "Starting point" for your card > "Apply".

7. Recommended: NVIDIA Settings > "Set the profile". It changes a single driver value, for victory-suspect.exe only.
   Windows asks for permission.

8. PLAY. The first start of a new version prepares the shaders: 3 minutes on an RTX 5080 with a Ryzen 7 9850X3D, 8 on an
   RTX 3070 with a Ryzen 5 5600X. Let it finish. The next starts skip it.

9. In the game, F10 > "NVIDIA and upscaling" > "Upscaler". With an RTX it must say "DLSS is upscaling" (with a GTX 16,
   FSR). If it says that DLSS is not available, the picture will look blurry: close the game and do step 5 again.


START WITHOUT THE LAUNCHER
--------------------------
First set everything up and play once from the launcher. Then:
- Desktop: Settings > "Start without the launcher" > "Create shortcut". One click starts the game with your settings.
- Steam and Big Picture: in Steam, "Add a Game" (bottom left) > "Add a Non-Steam Game" > choose
  VIctory-Suspect-Launcher.exe. Then in its Properties,
  write --play in "Launch options". The launcher's Settings page has a "Copy" button with the exact command.
- If a new engine version first needs its shader preparation, the launcher window opens to show it and the game starts
  when it ends. If something stops the start, the window opens and says why.
- If Steam's overlay causes trouble in the game, turn it off in that shortcut's Properties in Steam.


IN THE GAME
-----------
- F2: mod menu (see below).
- F9: performance monitor. Each press goes through compact, advanced, developer and hidden.
- F10: settings menu. Changes are staged and applied together.
- F10 > "Optimize for my PC": suggests values for your card and screen.
- F10 > Benchmark: records 60 seconds and compares results.


MOD MENU
--------
It comes with the launcher and is on. It is Bogdy Menu 1.0.0, by ByBogdy, with a change of ours so that it knows this
engine.
- In the game, F2, or RB and d-pad left on a controller. To turn it off: launcher > Mods > "Mod menu in the game".
- For story mode only. First make a copy in Saved Games > "Make a copy": what you change is kept in your save.
- Your own mods (.asi and .dll) go in the folder that Mods > "Open mods folder" opens.
- If the game does something odd, turn it off and try again. If it fails with the menu on, tell us, not ByBogdy.


WHAT TO EXPECT
--------------
Only what we have measured, in real FPS without frame generation's frames (one session per PC):
- RTX 3070 with a Ryzen 5 5600X, 1920x1080, DLSS Quality: 26 to 30 depending on how busy the scene is.
- RTX 5080 with a Ryzen 7 9850X3D, 3840x2160, DLSS Balanced, frame generation 2x, capped at 40: 38.


WHAT WE ALREADY KNOW
--------------------
- On PCs whose processor is the limit, the road may still look blurry for a moment when you drive fast, less than in v1.0.
- There is usually a freeze of about a second when the world loads.
- Some objects may flicker black. If you see it, tell us where.
- Multi Frame Generation (3x or more) has not been tried by us.
- DLSS 5 only works on RTX 50: NVIDIA's driver refuses it on the others.
- DLSS Frame Generation on RTX 20, 30 and 40 only with the optional MFG Unlocker, which is not NVIDIA's and is not
  included.
- Reflex 2 Frame Warp is experimental and needs another NVIDIA file (nvngx_latewarp.dll) that we do not include. Leave it
  off.
- XeSS is not included: you would need Intel's files.
- The launcher downloads engine v1.0.1, but does not tell you about new versions yet: look at the download page.


IF SOMETHING GOES WRONG
-----------------------
- The game does something odd: turn the mod menu off first (Mods) and try again.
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
VIctory-Suspect-v1.0.1-licenses.zip. By using it you accept the Microsoft and AMD licences in it. It is not related to
Rockstar Games, Take-Two, Microsoft or NVIDIA.
