![Suspect · Player guide](media/play.svg)

[Home](../README.md)  ·  [Guides](README.md)  ·  [Releases](https://github.com/DKSus17/Suspect/releases)

# Troubleshooting

For Suspect 3.0.0 and later. Where a section does not name Suspect Native, it is about Suspect Classic and the launcher. En español: [si tienes problemas](GUIA.md#si-tienes-problemas).

[Startup](#the-launcher-will-not-open) · [First launch](#the-first-launch-takes-very-long-or-stops) · [Downloads](#the-engine-download-failed) · [Data folder](#the-data-folder-after-updating-to-300) · [Play](#play-is-unavailable-or-the-wrong-version-starts) · [Crashes](#the-game-closes-by-itself) · [Image quality](#dlss-is-unavailable-or-the-picture-looks-blurry) · [FPS](#the-fps-counters-disagree) · [Mods](#a-problem-started-after-enabling-mods) · [Linux start](#the-game-will-not-start-on-linux) · [Linux lost device](#the-graphics-device-was-lost-on-linux) · [Linux logs](#where-are-the-logs-on-linux) · [Get help](#still-stuck)

## The launcher will not open

- If Windows reports a missing `vcruntime140.dll` or `msvcp140.dll`, install the [Microsoft Visual C++ x64 redistributable](https://aka.ms/vs/17/release/vc_redist.x64.exe).
- If the window never appears on Windows 10, check the [WebView2 Runtime](https://developer.microsoft.com/microsoft-edge/webview2/).
- The executables are unsigned, so SmartScreen or your antivirus may warn about them or block them. Check the [release checksum](INSTALLATION.md#choose-your-download). Keep security software enabled.

## The engine download failed

Download [Suspect-Classic-3.2.1.zip](https://github.com/DKSus17/Suspect/releases/download/v3.3.0/Suspect-Classic-3.2.1.zip). In **Library → Versions → Add local ZIP**, choose it without extracting it. Source and license ZIPs cannot be installed as engines.

## The data folder after updating to 3.0.0

Since 3.0.0 the data folder is `%LOCALAPPDATA%\Suspect`, unless you [chose another one](INSTALLATION.md#choose-the-data-folder). The launcher renames `%LOCALAPPDATA%\VIctorySuspect` to it by itself. Renaming never copies, mixes or deletes anything. **Settings → Folders** shows the folder in use and, while it is still the earlier one, why.

- **It says that your data is now in `%LOCALAPPDATA%\Suspect`.** The folder has changed its name, and nothing was copied or deleted. You see this once. If an antivirus exclusion or another program named the earlier folder, give it the new one.
- **The launcher still uses `VIctorySuspect`.** The folder changes its name only when nothing else uses it: not while another launcher or the game is open, not while a program has a file open inside it, and not in the session in which a 2.x launcher has just updated itself, and not while Spotify Radio is installed in one of your engines. Close them, or [take Spotify Radio out](INSTALLATION.md#if-you-had-the-mods-of-the-2x-launcher), and open the launcher again: it tries at every start.
- **It asks you to take the launcher out of the folder.** The launcher's own file is inside `%LOCALAPPDATA%\VIctorySuspect`. Close it, move the file to another folder and open it from there.
- **You moved the folder to another drive with a junction or a symbolic link.** The launcher does not rename a link, and goes on using `%LOCALAPPDATA%\VIctorySuspect`. You can leave it so. To use the new name, close the game and the launcher and rename the link yourself to `Suspect`, in `%LOCALAPPDATA%`. A junction *inside* the folder that leads to another place in it by its whole earlier path stops answering once the folder is renamed: make it again with the new path.
- **It says that the data folder is on a drive that does not answer.** The folder is a link to a drive that is not there. The launcher makes no new folder. Connect the drive and open the launcher again.
- **It says that the data folder you chose is not there.** You chose it on the first page, and its drive is not connected or the folder was moved. The launcher makes nothing anywhere else. Connect the drive and open the launcher again. To go back to the usual folder, delete `%LOCALAPPDATA%\Suspect\home.txt`: that deletes none of your data. Do the same if it says that the note cannot be read.
- **It says that a folder named `Suspect` is in the way.** There was already a `%LOCALAPPDATA%\Suspect` with no installation in it: of another program, or left by a launcher that was opened before your folder was there. Your data stays in `VIctorySuspect`, and the launcher says so at every start. Open that folder with the button, check that nothing of yours is in it, and delete it or rename it.
- **Both `Suspect` and `VIctorySuspect` have data.** `Suspect` has an installation that no 3.0.0 launcher has used yet: for example, you renamed the folder by hand and a 2.x launcher then made `VIctorySuspect` again. The launcher uses `VIctorySuspect` and changes neither. Close it, look at both, and delete or rename the one you do not want: the launcher uses the one that is left.
- **It says that an earlier launcher has made `VIctorySuspect` again.** A 2.x launcher was opened after the move. What you set or played with it is in that folder, and is not used here. The message goes away when you delete or rename that folder.
- **A 2.x launcher shows an empty installation.** It looks in `%LOCALAPPDATA%\VIctorySuspect`, which now has another name. Nothing is lost: your data is in `%LOCALAPPDATA%\Suspect`. Update that launcher from inside, or replace `VIctory-Suspect-Launcher.exe` with the [new file of that name](https://github.com/DKSus17/Suspect/releases/download/v3.3.0/VIctory-Suspect-Launcher.exe). To go on using a 2.x launcher, see [how to go back](INSTALLATION.md#new-names-in-300).

## The first launch takes very long or stops

The first launch of Suspect Classic prepares the shaders and can take 30 minutes or more. That of Suspect Native is long too, and [may go on in the second one](FAQ.md#why-is-the-first-launch-taking-so-long). After you update Suspect Native from 3.2.0 or earlier, it prepares all the shaders again; with an NVIDIA card that comes from 3.2.0, only a few. If the counter is moving, let it finish. If it stops, send a [session report](FAQ.md#how-do-i-send-a-session-report) with your driver version and the last message you see.

## Play is unavailable or the wrong version starts

Check **Settings → Game folder** for the folder containing `game_scarlett_master.exe`. Review missing files under **Before you play**. In **Library → Versions**, check that the engine you want says **In use**.

If Suspect Native does not start, the launcher says why and offers **Switch to SUSPECT CLASSIC**. If it says that the graphics driver is too old, update the driver and open the launcher again.

If the error is "no low addresses are to be had", update Suspect Native in **Library → Versions**: since 3.1.1 it takes those addresses before anything else. If it still comes up, open **Windows Security → App & browser control → Exploit protection** and turn on **Randomize memory allocations (Bottom-up ASLR)**, also for `suspect-native.exe` if it is in the list of programs there. Then restart the PC. If that does not help, move `winmm.dll` out of the folder of `suspect-native.exe`, if there is one, and close the programs that show something over games. We have not confirmed it on a PC that had it.

Since 3.2.0, if files of the game are missing or have another name, Suspect Native says which ones before it starts and asks whether to go on. Put them right from your own copy of the game.

## The game closes by itself

- In **Tools → Windows & PC → Driver profile**, choose **Set the profile**. Without it the game may close by itself. It changes a single driver value, for the game's own file only (`suspect-classic.exe`, and the names it had before).
- If it began when you updated to 3.0.0, set the profile again. The driver knows the game by its file name, and that name is new in 3.0.0, so the profile has to be set again once. Windows asks for administrator permission.
- If it began after you changed a setting, restore stable settings under **Diagnostics**, or start once with lighter settings and the mods off.

## The screen goes black and the PC has to be restarted (Radeon RX 6000)

In Suspect Native, an RX 6000 card can hang: the screens go black, the fans keep running, and only a restart helps. On Windows such a card starts without what is known to do that:

- **Ray tracing stays off**, whatever the options or the profiles say. Light and reflections are estimated instead, and rooms are darker.
- **Power lines are drawn like everything else.** Far away they can look thinner or have gaps.
- **With 24 GB of memory or more**, the game's memory stays in reach of the card. It takes about 1.8 GB.

To allow ray tracing again, for example after a driver update, close the launcher and set `"native_rx6000_rays": true` in `launcher\config.json` in the data folder. The card may hang again. Without the launcher, set the environment variable `SUSPECT_NATIVE_RX6000_RAYS=1`.

## DLSS is unavailable or the picture looks blurry

Check **F10 → NVIDIA and upscaling → Upscaler**. GTX 16 series cards use FSR. On an RTX card, [NVIDIA's files](INSTALLATION.md#dlss-and-dlss-5) come with the engine since 2.2.1. If the upscaler you want is missing, close the game and install the engine again. **Running now** shows the active settings.

If F9 shows **Not running** next to **Upscaler** or **Neural Rendering (DLSS 5)**, the amber line under it gives the reason. Include that line in your report. With openNR (RTX 20, 30 and 40), Neural Rendering pauses while video memory runs low and comes back by itself once there is room. If it keeps pausing, it waits longer each time: lower the Neural Rendering size or the textures.

If only the road briefly loses detail while driving fast, CPU-limited systems can still show this behavior. A short pause of about one second when the world loads is also a known issue. Report persistent flickering with the location and graphics settings.

## The picture looks too bright

Make sure Windows is using the intended display and check the HDR setting for that display. Use SDR for a screen without HDR. Restart before fine-tuning brightness in **F10**.

## A problem started after switching FSR providers

This can only happen with the 1.2.0 engine: the 2.x engines do not have the optional FSR 4 INT8 provider, an unsigned and uncertified modification by fsr4xyz. Return to **Graphics → FSR provider → Official FSR** and restart the game. Please record the GPU, driver, active upscaler and provider when reporting the issue. [Provider details](COMPATIBILITY.md#fsr-providers).

## Discord activity is missing or unexpected

- To turn off Rich Presence, use **Settings → Show on Discord** with Suspect Native, and **Settings → General → Discord Rich Presence** with Suspect Classic. Also check the activity detection settings in Discord itself.
- To use it, open Discord Desktop with activity sharing on. With Suspect Classic, check too that PowerShell 7 is there by running `Get-Command pwsh.exe` in PowerShell. This integration is optional.
- [What it can show](FAQ.md#what-does-discord-show).

## The FPS counters disagree

**Real FPS** in the window title measures the rendering rate before frame generation. **F9** distinguishes rendered and generated frames. Record both numbers, the cap, resolution, upscaler and scene. For comparisons, repeat the same route with the same save and settings. A dash means the counter could not measure that value.

## A problem started after enabling mods

Make a backup in **Library → Saved games → Make a copy**. Press **Play once without mods** in **Mods** and repeat the same steps. If the problem is gone, turn your mods off one by one to find the one that causes it. With Native, see also whether **Mods** tells you of a `winmm.dll` next to its programs: it can load even with your mods off. If the problem is still there, tell us the engine version and which mods are on.

- **A mod does nothing.** Look at its row in **Mods** after playing. If it did not load, the row says why: for example, it needs another DLL, or it is a 32-bit one. That it loaded does not mean that everything in it works, or that it was made for this engine.
- **A file of a mod is missing.** If you did not take it out, look in the history of your antivirus. The launcher does not put it back. Keep the antivirus on.
- **Insert opens no menu.** That is normal in 3.0.0: [that menu no longer comes with Suspect](INSTALLATION.md#if-you-had-the-mods-of-the-2x-launcher).

## The game will not start on Linux

The [Linux launcher](../launcher/linux/README.md) lists what Proton needs under **Before you play** on the **Play** page. **Play** stays unavailable while a line there blocks it. Below a line is the command that installs what is missing, or the page where it is. The list updates when you open the **Play** page again. `suspect-launcher --doctor` prints the same in a terminal.

- If it says **umu-run is not installed**, install umu-launcher as the [Linux launcher guide](../launcher/linux/README.md#install) describes. The launcher looks for `umu-run` in your `PATH`.
- If it says **No Proton found**, put GE-Proton 11-19 in Steam's `compatibilitytools.d` folder, install Proton Experimental in Steam, or on CachyOS install `proton-cachyos-slr`. The launcher finds these by itself. GE-Proton 11-18 was withdrawn by its author, so the launcher never picks it. For another Proton build, open the **Proton** page, press **Choose…** and pick the folder that contains the `proton` program. **Automatic** returns to the automatic choice.
- If the Proton line says **is older than GE-Proton 11-16: the game may not start**, the launcher found only older GE-Proton builds and no Proton Experimental. Install a newer GE-Proton or Proton Experimental.
- If it says that **NVIDIA’s own driver is not loaded** or **NVIDIA’s driver does not answer**, install the driver as your distribution says and restart the PC. After an update of the driver the PC has to be restarted too.
- If it says that **Vulkan does not list the NVIDIA card**, a part of the driver is missing: on Arch, `nvidia-utils` and `lib32-nvidia-utils`.
- If it says that **the launcher cannot write in its own folder**, look at the owner and the permissions of `~/.local/share/Suspect` (`~/.local/share/VIctorySuspect` if your installation still has the earlier folder), and at the free space.
- If it says **cabextract is not installed**, install `cabextract`. The first start needs it once, to unpack Microsoft's shader compiler.
- If a start ends with **Microsoft’s shader compiler could not be set up**, make sure that `cabextract` is installed and press **Play** again.
- If the download of Microsoft's shader compiler ends with **No connection to the update server**, the launcher could not reach Microsoft's download server. Check your connection and press **Play** again.
- If a start ends with **Wine cannot use this folder**, the path it names has a colon, a backslash or a line break. Rename or move that folder, then choose it again: the game folder under **Settings → Game folder**, the shader cache under **Storage → Shader and data cache → Change location**.

A game folder on another drive, for example under `/mnt` or `/run/media`, needs no extra setting. The launcher lets Proton reach it, also through a symbolic link.

## The graphics device was lost on Linux

This is about Suspect Classic. Suspect Native can lose the graphics device too with an NVIDIA card on Linux, and there is no fix for it.

If a session ends with **Graphics device lost**, check **Descriptor heap** on the **Proton** page. GE-Proton turns `VK_EXT_descriptor_heap` off with the NVIDIA driver, and without the extension the game can lose the graphics device after some minutes. **Automatic**, the default, sets `PROTON_VKD3D_DESCRIPTOR_HEAP=1` there, which keeps the extension on. If the setting is **Off**, the **Play** page and the session under **Diagnostics** suggest it after a lost device: **The device was lost. Turning on “Descriptor heap” on the Proton page may help.** Choose **Automatic** or **On** and play again. The next start prepares the shaders again. If the page says **This Proton does not read the variable with this graphics driver**, the setting changes nothing with that Proton.

After a lost device, the NVIDIA driver can write `Xid` lines to the kernel log. With **Fault report** on the **Proton** page turned on, the launcher keeps the lines of each run up to the process they name: the time and the error number stay, and the id and name of the process and the rest of the line are left out. The report under **Diagnostics → Report to share** lists the first ten under **Kernel Xid lines**. To read the whole lines yourself, run this in a terminal:

```sh
journalctl -k -b | grep 'NVRM: Xid'
```

`-b` reads the log since the PC last started. If you restarted the PC after the crash, use `-b -1`. Some systems let only root and members of groups such as `systemd-journal`, `adm` or `wheel` read the kernel log. There, put `sudo` before `journalctl`. On such a system the launcher's report lists no lines.

The number after `Xid (PCI:…):` is the error. We have seen these with this game:

- `109` with `CTX SWITCH TIMEOUT`: the card took too long to switch between tasks.
- `13` with `Graphics Exception`: the graphics engine reported an error.
- `31` with `MMU Fault`: the card used a memory address that was not valid for it.

Each of these means that the driver reset the game's work on the card (its GPU context). The lines do not name a setting to change, but they belong in your bug report. Each line starts with the time and your PC's name. Remove the name before you share them.

To find out more about a lost device, turn on **Fault report** on the **Proton** page and play until it happens again. After a lost device without the switch, the session under **Diagnostics** suggests it: **Turn on “Fault report” on the Proton page and repeat: the run’s Proton log will name the address that faulted and what was there.** The engine's own crash report (DRED) holds nothing under Proton. With the switch on, vkd3d-proton writes its fault report to the [Proton log](#where-are-the-logs-on-linux) of the run, and **Diagnostics → Report to share → Create ZIP** includes that log.

The first start after you turn the switch on prepares the shaders again, which takes minutes and several GB of disk space. If you turn it off again within two weeks of a run without it, the game needs no new preparation.

## Where are the logs on Linux?

The logs are in `~/.local/share/Suspect/logs`, unless [`XDG_DATA_HOME`, `SUSPECT_HOME` or `VICTORY_SUSPECT_HOME`](../launcher/linux/README.md#configuration) moves the launcher's data folder. An installation that still has `~/.local/share/VIctorySuspect` keeps its logs there. **Settings → Folders → Logs** opens the folder.

- A file ending in `-runtime.log` is the engine's log of one run. A file ending in `-prepare.log` is the log of one shader preparation.
- Beside each one, a file ending in `.proton.log` holds what umu-launcher, Proton and Wine printed. The launcher takes the engine's own lines out of it, because the engine's log already has them.
- **Diagnostics → Report to share → Create ZIP** puts the newest three runs and the newest preparation in a ZIP, with their Proton logs. It removes your user name, PC name and folders.

## Still stuck?

[Open a bug report](https://github.com/DKSus17/Suspect/issues/new?template=01-bug-report.yml) with the shortest steps that reproduce the problem. Remove usernames and personal paths from screenshots and logs. Keep game files, saves and memory dumps out of Issues.

You can also ask on [Fluxer](https://fluxer.gg/yH120KAu).
