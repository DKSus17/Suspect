![Suspect · Player guide](media/play.svg)

[Home](../README.md)  ·  [Guides](README.md)  ·  [Releases](https://github.com/DKSus17/Suspect/releases)

# Frequently asked questions

**Suspect 3.1.1 for Windows** · [Español](GUIA.md#preguntas-frecuentes) · [Troubleshooting](TROUBLESHOOTING.md)

Launcher 3.1.1 works with Suspect Native 3.1.1 and Suspect Classic 3.1.0. Open **F1** in Native or **F10** in Classic. Unless an answer names Native, it covers Classic and the launcher.

| | |
| --- | --- |
| **Install and update** | [Which engine should I choose?](#which-engine-should-i-choose)<br>[Which engine am I running?](#which-engine-am-i-running)<br>[How do I upgrade?](#how-do-i-upgrade)<br>[Does the launcher update itself?](#does-the-launcher-update-itself)<br>[Will I lose my saves when I upgrade?](#will-i-lose-my-saves-when-i-upgrade)<br>[Can I bring my settings from another launcher?](#can-i-bring-my-settings-from-another-launcher)<br>[Can I start from Steam or the desktop?](#can-i-start-from-steam-or-the-desktop)<br>[How do I change the language?](#how-do-i-change-the-language)<br>[Can I play on Linux?](#can-i-play-on-linux)<br>[How do I update the Linux launcher from 1.1.0?](#how-do-i-update-the-linux-launcher-from-110) |
| **Mods** | [How do I install a mod?](#how-do-i-install-a-mod)<br>[Do I have to move my mods after an update?](#do-i-have-to-move-my-mods-after-an-update)<br>[Where is the Insert menu from 2.x?](#where-is-the-insert-menu-from-2x) |
| **Native and Classic** | [Why does Native keep running after I exit?](#why-does-native-keep-running-after-i-exit)<br>[Where is the Native settings file?](#where-is-the-native-settings-file)<br>[Can I use frame generation on an RTX 30 card?](#can-i-use-frame-generation-on-an-rtx-30-card)<br>[Should I run a command from a support reply?](#should-i-run-a-command-from-a-support-reply) |
| **Shaders** | [Why is the first launch taking so long?](#why-is-the-first-launch-taking-so-long)<br>[Why is the game preparing shaders again?](#why-is-the-game-preparing-shaders-again)<br>[Why do I see a missing shader-replace folder or an unknown prepare command?](#why-do-i-see-a-missing-shader-replace-folder-or-an-unknown-prepare-command) |
| **Troubleshooting** | [Missing add-ons after a save transfer](#why-are-add-ons-missing-after-i-copy-a-save)<br>[Missing rain audio](#what-can-i-try-if-rain-is-silent)<br>[Antivirus warning about suspect-native](#my-antivirus-warns-about-suspect-native-is-it-a-virus)<br>[Distorted picture in DLSS Balanced](#what-if-only-dlss-balanced-distorts-the-picture) |
| **Launcher and controls** | [Photo Mode PNGs](#where-are-my-photo-mode-pngs)<br>[Jump and sprint are swapped](#why-does-shift-jump-instead-of-sprinting)<br>[MFG Unlocker status](#does-selecting-an-mfg-unlocker-file-mean-it-loaded) |
| **Controls** | [Where are the in-game controls?](#where-are-the-in-game-controls)<br>[Can I play on a controller without accidental mouse input?](#can-i-play-on-a-controller-without-accidental-mouse-input)<br>[My keys changed after updating from 1.x. How do I get them back?](#my-keys-changed-after-updating-from-1x-how-do-i-get-them-back)<br>[Do I need Alt for fishing or lockpicking?](#do-i-need-alt-for-fishing-or-lockpicking)<br>[How do I get back to third person?](#how-do-i-get-back-to-third-person) |
| **Picture** | [What do I need for DLSS 5?](#what-do-i-need-for-dlss-5)<br>[Why do bright signs look washed out or multicolored with DLSS 5?](#why-do-bright-signs-look-washed-out-or-multicolored-with-dlss-5)<br>[Where is Beer RR?](#where-is-beer-rr)<br>[Does the FSR provider change DLSS?](#does-the-fsr-provider-change-dlss)<br>[Why does F10 show two resolutions?](#why-does-f10-show-two-resolutions)<br>[My ultrawide HUD is centered or the output size is wrong](#my-ultrawide-hud-is-centered-or-the-output-size-is-wrong)<br>[Does turning off Frame Generation help with flicker?](#does-turning-off-frame-generation-help-with-flicker)<br>[What can I try if shadows flicker at 4K?](#what-can-i-try-if-shadows-flicker-at-4k)<br>[How can I check for trails with DLSS?](#how-can-i-check-for-trails-with-dlss)<br>[How can I check for jitter in first person?](#how-can-i-check-for-jitter-in-first-person)<br>[How can I report changes in road detail while driving?](#how-can-i-report-changes-in-road-detail-while-driving) |
| **Performance** | [Which performance profile should I pick on an 8 GB card?](#which-performance-profile-should-i-pick-on-an-8-gb-card)<br>[Why do the FPS counters differ?](#why-do-the-fps-counters-differ)<br>[Should I limit the game to P-cores?](#should-i-limit-the-game-to-p-cores) |
| **Privacy and reports** | [What does Discord show?](#what-does-discord-show)<br>[How do I send a session report?](#how-do-i-send-a-session-report) |

## Install and update

### Which engine should I choose?

The first page has **SUSPECT NATIVE** and **SUSPECT CLASSIC**, and the launcher says for each one whether your card can run it. Classic runs on NVIDIA cards only. Native, a modified version of another free project ([credits](../README.md#license-and-notices)), has code for NVIDIA, AMD and Intel cards that have [what it needs](COMPATIBILITY.md#the-two-engines). You can install both and change at any time: each engine keeps its own files, caches, settings and saved games. When Native cannot start, the launcher says why and offers **Switch to SUSPECT CLASSIC**.

### Which engine am I running?

The first page shows which of the two engines is chosen, and the launcher remembers the last one you used. For the version of Classic, open **Library → Versions → Installed engines**. The row marked **In use** tells you which engine will start. The launcher has its own version number. If an option is missing after updating the launcher, check this row first. Choose **Use** beside the engine you want, or **Add local ZIP** if you have its archive. If your download contains a second ZIP alongside the launcher, select that inner ZIP without extracting it.

### How do I upgrade?

Update the launcher first. Then install the Classic engine, Suspect Native or both in **Library → Versions**. Your saves and settings stay. [All the steps, also from 1.x](INSTALLATION.md#upgrade-or-switch-engines).

In 3.0.0 the data folder and the game's files have new names. The launcher renames the folder by itself, and with an NVIDIA card it asks you to set the driver profile again once, for which Windows asks for administrator permission. [What changes](INSTALLATION.md#new-names-in-300).

### Does the launcher update itself?

The launcher tells you when there is a new version. Update it with its button in **Library → Versions**. Engine downloads are separate, and Suspect Native has updates of its own there. To go back, [switch engines](INSTALLATION.md#upgrade-or-switch-engines).

### Will I lose my saves when I upgrade?

No, if you keep your data folder. In 3.0.0 the launcher changes its name from `%LOCALAPPDATA%\VIctorySuspect` to `%LOCALAPPDATA%\Suspect` by itself, without copying anything, with your saves inside. The launcher also backs up new or changed saves after each session. To go back to an earlier copy, open **Library → Saved games** and choose **Use this copy**. Before trying mods, press **Make a copy** there.

Each engine has its own saved games. **Library → Saved games** shows those of the engine in use and can bring those of the other one, from Classic to Native and from Native to Classic. The ones it replaces are copied first, and the other engine's are only read.

### Can I bring my settings from another launcher?

Yes, from 2.3.0. With an engine later than 2.0.0-beta in use and the game closed, open **Settings → Import from another launcher**. It lists the ones it finds on this PC. For a portable one, or a file from another PC, use **Choose folder** or **Choose file**.

| Launcher | What it reads |
| --- | --- |
| **Tequila** 0.6 | Launch options, F10 options, keys, and the file you export with **Share settings** |
| **VODKA** | Launch options, F10 options and keys |
| **larp-more-better** 0.7 and 0.8 | `lmb.toml`, with everything in it |
| **larp-more-better** 0.6 and earlier | Its `.ini` files. Choose the folder of the launcher |
| **VIctory Bogdy** 2.5 | Launch options, F10 options and keys |
| **Coroq** 1.5 | `graphics.json`, `overlay.toml` and the game folder. If several games have their own options, those of the last one played |
| **Kelvaroq** | The same files as Coroq. Not tried with a real one yet: if something comes over wrong, tell us |

You see each change before it is made: what comes over, what stays because your card cannot use it, and what has no place in this engine. Leave out **Graphics and display** or **Controls and keys** if you do not want them. The game folder is only taken if you have none, or if you turn it on.

- If it asks for the control setting of the game, look it up in the game's own settings. Those keys depended on it.
- Options that the other launcher left at its own default are not brought. If it may have written one by itself, the list says so.
- The HDR paper white of Tequila, Coroq and Kelvaroq is not brought: there it only changes the interface, and here the whole picture.
- A key of a native action (switch shoulder, dive, quick throw) stays as you have it here if the key you used has another use in this engine. Choose another in **Controls**.
- From Coroq and Kelvaroq, the keys you changed on foot come over with the rest of that layout. The keys of vehicles, aircraft and menus do not, nor does a frame rate limit used with frame generation: there it counts the frames shown, and here the ones the game makes.
- Environment variables, accounts, saves, add-ons turned on there by themselves, mods and shaders are not brought either.
- The other launcher's files are only read. A copy of your settings is made first, and **Undo** takes the import back. The game folder is not part of it: change it in **Settings → Game folder**.

### Can I start from Steam or the desktop?

Complete setup and play once from the launcher. For a desktop shortcut, use **Settings → Start without the launcher → Create shortcut**. For Steam, add the launcher's file as a non-Steam game and put `--play` in **Properties → Launch Options**. Big Picture uses the same shortcut. The file is `Suspect-Launcher.exe` in a new installation. A launcher that updated itself from an earlier version keeps the name `VIctory-Suspect-Launcher.exe`, so a Steam entry you already had goes on working. If you change the file's name in **Settings → Folders**, make the Steam entry again.

When shaders need preparation, the launcher opens to show progress and starts the game afterward. If the Steam overlay causes problems, disable it for that shortcut.

On Linux, the **Play** action of the launcher's applications menu entry starts the game without the launcher window. To add the game to Steam, close Steam, then press **Settings → Start without the launcher → Add to Steam**.

### How do I change the language?

Open **Settings** and choose one of the 13: English, Spanish, French, Brazilian Portuguese, Russian, German, Romanian, Arabic, Italian, Turkish, Polish, Simplified Chinese and Japanese. The names of the engine's options are in English and Spanish. For a correction, tell us the screen, the language and the text you suggest.

### Can I play on Linux?

Linux support is experimental. A [community test on an RTX 3060](https://github.com/DKSus17/Suspect/issues/73) used a modified Classic build with Proton and an external frame generator. It does not establish how the stock engine performs. Releases are tested on Windows only and include no Linux executable, so you build the launcher from source. It runs the Windows engine of Suspect Classic through Proton with umu-launcher, and does not start Suspect Native. Follow [Installation → Linux](INSTALLATION.md#linux). To update it, pull the repository and run the install script again, as the [Linux launcher guide](../launcher/linux/README.md#update) shows. If the game does not start, see [Troubleshooting](TROUBLESHOOTING.md#the-game-will-not-start-on-linux). If you start the engine with a Proton command of your own, use the [Proton guide](../launcher/linux/PROTON.md).

### How do I update the Linux launcher from 1.1.0?

Pull the repository and run the [install script](../launcher/linux/install.sh) again, then restart the launcher. **Settings → About** shows its version. Then choose **Versions → Download engine** and check which engine is marked **In use**.

Keep your Proton prefix and your saved games: both launchers use the same folder. The 2.x engine keeps its settings in a file of its own, so set them once with **F10**. The engines you already have stay installed and you can go back to one with **Use**.

## Mods

### How do I install a mod?

Drop its ZIP, its folder, or its `.asi` or `.dll` file on the launcher's window, or press **Add mod…** in **Mods**. After you play, its row says whether it loaded. Mods are programs made by other people: use only those you trust, in story mode, and copy your saves first. [All the steps](INSTALLATION.md#mods).

### Do I have to move my mods after an update?

Not if they are in the common folder, `%LOCALAPPDATA%\Suspect\mods` (or `mods` in the [data folder you chose](INSTALLATION.md#choose-the-data-folder)). The launcher puts them there, both engines read it and no update touches it. Mods inside the folder of one version do stay behind: **Mods** tells you and offers **Bring them over**.

### Where is the Insert menu from 2.x?

It no longer comes with Suspect, and neither do Spotify Radio, VI Emotes and Kerosene. They stay in the 2.x engine that had them. [What to do if you used them](INSTALLATION.md#if-you-had-the-mods-of-the-2x-launcher).

## Shaders

### Why is the first launch taking so long?

Suspect Classic prepares the shaders, and it can take 30 minutes or more. Let it finish while the counter is moving. If it stops, tell us the last step you see and how long it stayed there.

Suspect Native makes the game's programs on your PC, from your own game files. It is long, and it may go on in the second start. In the only series we have measured (Ryzen 5 5600X, RTX 3070), the first start took about 12.5 minutes and the second about 13 more, after we had stopped the background compiling. With nothing left to do, the next ones took 7 to 9 seconds. Your PC may take more or less.

## Native and Classic

### Why does Native keep running after I exit?

Look for `suspect-native.exe native-later` in the command line column of Task Manager. After a first session or **Play now**, Native may still have graphics pipelines to prepare. The helper waits until the game has been closed for about ten seconds before it starts that work. You can leave the launcher open to see the status. Starting the game again stops the background work and keeps completed pipelines.

If the [same route still stutters](https://github.com/DKSus17/Suspect/issues/55) after the status clears, keep the cache. Note whether a compilation message appears at each hitch, which engine you selected and whether the same spot stutters on a second pass.

### Where is the Native settings file?

Close the game. With the default Windows data folder, press **Win + R** and open `%LOCALAPPDATA%\Suspect\native\home\data\7952987A`. Look for `settings.ini` beside the `saves` folder. Use **F1** in Native to change settings. Since 3.1.0, select **SUSPECT NATIVE** on the home screen to see its settings and **PS5 Pro** profile in the launcher. For **Series S** or **Series X**, choose the preset in F1 first, then set **Picture → Resolution** again. The preset selects a 16:9 size.

### Can I use frame generation on an RTX 30 card?

In Classic, try **F10 → NVIDIA and upscaling → Frame Generation** at **2×** with the generator on **Auto**. Classic uses MVFG on RTX 20 and 30 cards. You can also select AMD FSR. In Native, check **Graphics → DLSS and FSR files → Download** for missing files, then use **F1** for experimental FSR frame generation. Native 3.1.1 does not include XeSS. DLSS upscaling and DLSS frame generation have different hardware requirements.

If [only 2× appears](https://github.com/DKSus17/Suspect/issues/76), report the engine, graphics card, generator, refresh rate and VSync setting. Say whether a higher multiplier is missing or selectable but inactive.

### Why do moving shadows break up in Native?

With [FSR frame generation at 2×](https://github.com/DKSus17/Suspect/issues/109), moving shadows can shimmer even at 1080p. Keep your upscaler and resolution unchanged and turn off only frame generation. Compare the same drive. For missing **lamp** shadows, update Native to [3.1.1](https://github.com/DKSus17/Suspect/releases/tag/v3.1.1) and restart after changing ray-traced local shadows.

### Why does Diagnostics say zero hitches when I felt a freeze?

Launcher 3.1.1 misses [Native’s long frames](https://github.com/DKSus17/Suspect/issues/114). In the Native log, look for `long frame` followed by a frame number and duration in ms. A later summary may repeat the same frame. Share the frame number, duration and what you were doing. Omit file paths and personal details.

### Should I run a command from a support reply?

Do not paste commands that download and run scripts from a comment, even if it quotes your exact hardware or promises to clear a cache. Report the comment on GitHub. For a crash, use **Tools → Diagnostics → Report to share → Create ZIP**. Review the report before sharing it privately. Keep memory dumps out of public issues.

## Shader troubleshooting

### Why is the game preparing shaders again?

A new engine, GPU or driver, a new resolution or different graphics settings can need more work. Keep the cache folder and do not delete AppData. If everything is prepared again on two launches in a row with the same settings, send us the reports of both sessions in [#12](https://github.com/DKSus17/Suspect/issues/12).

### Why do I see a missing shader-replace folder or an unknown prepare command?

Both messages come from an old launcher with a 2.x engine. Update the launcher. If you added the engine as a folder, install it again with **Add local ZIP** and the original ZIP.

## Troubleshooting

### Why are add-ons missing after I copy a save?

A save carries your progress. The launcher checks the selected game folder for each of the two add-ons separately. Each needs its own installed package. Check the folder and the status of both add-ons before changing the save. You do not need to run PowerShell commands from comments. If the launcher detects both packages but items are missing, report which item is missing in [#32](https://github.com/DKSus17/Suspect/issues/32). Keep your save private.

### My antivirus warns about suspect-native. Is it a virus?

Suspect Native makes its own program on your PC, from your copy of the game: `native\native\suspect-native.exe` in Suspect's folder. While it is written it is called `suspect-native.new`. It happens at the first start and after some updates. The program is not signed and is new on each PC, so an antivirus may not know it and warn.

Keep your antivirus on. Check first that you got the launcher from [our releases](https://github.com/DKSus17/Suspect/releases) and that [its hash is the one in the list](INSTALLATION.md#choose-your-download). If it is not, do not open it. If it is and the antivirus has taken the file, start Suspect Native again: it makes the file anew. If it is taken again, tell us the antivirus and the exact name it gives to the threat.

### What can I try if rain is silent?

Note your current **Sound output**, select **Stereo** and restart the game. Listen outside on foot during rain. Can you hear traffic as well as rain? Stereo uses the two front channels. This comparison checks speaker routing. You can restore your previous mode and restart afterwards. Please share the result and original mode in [#36](https://github.com/DKSus17/Suspect/issues/36).

### What if only DLSS Balanced distorts the picture?

In [#37](https://github.com/DKSus17/Suspect/issues/37), one player on 2.4.0 saw distortion in **Balanced** and cleared it with **Quality** or **Performance**. Another saw it in **Quality** and cleared it with **Balanced** or **Ultra Quality**. Keep the resolution fixed, pick a working mode and restart. If you can reproduce it, tell us which mode fails after a restart and share its settings code. The cause is still open. Keep your shader cache.

### Where are my Photo Mode PNGs?

Open **Settings → Folders → Screenshots**. Classic saves Photo Mode captures there as `photo-*.png`. This folder does not export the existing in-game phone album. The gallery and bulk export request is tracked in [#43](https://github.com/DKSus17/Suspect/issues/43).

### Why does Shift jump instead of sprinting?

The game and Suspect have separate layouts. For Space to jump, Shift to sprint and Ctrl to crouch, use one of these pairs. The names below are from the Windows launcher.

| In-game controller scheme | Suspect 3.0.0 Classic | Suspect 2.4.0 |
| --- | --- | --- |
| Default | PC keys | Classic |
| Classic | Earlier versions’ | Standard |

If you customized Standard in 2.4.0, keep **Your own** and try changing just the game's controller scheme to **Classic** first. Back up your bindings before applying another preset. If a prompt still shows the wrong key after restarting, report the action, the key shown and the key that works in [#45](https://github.com/DKSus17/Suspect/issues/45).

### Does selecting an MFG Unlocker file mean it loaded?

The launcher can show the file's version before the engine runs. On RTX 20 and 30 cards in 2.4.0, check the selected frame generator, the MFG Unlocker setting and whether Frame Warp is on. Frame Warp excludes the external unlocker in the normal launcher setup. The original DLL name works in the engine's `mfg` folder. Avoid duplicate copies. For [#48](https://github.com/DKSus17/Suspect/issues/48), share just the relevant startup message with personal paths removed.

## Controls

### Where are the in-game controls?

- **F9** cycles through the compact, advanced, developer and hidden views.
- **F10**, or View + Menu on a controller, opens the settings and **Optimize for my PC**.
- **End** turns keyboard and mouse gameplay input off and on.

If you changed your keys, check them in F10.

### Can I play on a controller without accidental mouse input?

With the game focused and menus closed, press **End** to turn off keyboard and mouse gameplay input. Press it again to restore them. This lasts for the session and leaves your saved controls alone. F6 still controls cursor capture. Third-party input plugins can read keys independently. If you have forced gamepad-only mode, change that setting before using this shortcut.

### My keys changed after updating from 1.x. How do I get them back?

With 2.1.0 or later, open **Controls** in the launcher with the game closed. **Your keys from 1.x** brings them back. If it shows two buttons, choose the one that matches the control setting in the game's own menu, because 1.x moved run, jump, crouch and reload to fit it. **Undo** takes it back.

**Restore keys** goes to the PC keys instead: Space jumps, Shift runs, Ctrl crouches, R reloads, and W and S accelerate and brake. They and VODKA's are made for the game's **Default** control setting. **Earlier versions'**, in **Key layout**, are those Suspect had before 3.0.0, made for its **Classic** setting. With the other setting the same key does something else. The key names on screen follow at the next start. To go back to the keys you made in the game, choose **Your own** in **Key layout**.

### Do I need Alt for fishing or lockpicking?

No, not since 2.2.1. In the minigames that the engine knows, such as picking locks, opening cars, hotwiring, cracking safes and fishing, the mouse moves the right stick by itself. It goes back to the camera at the end.

Alt still works. If a minigame does not work, hold Alt and move the mouse. The stick stays where you leave it, and pressing Alt twice keeps it on without holding the key. Press it twice again to give the mouse back to the camera.

If the mouse stops turning the camera where there is no minigame, add `SUSPECT_MINIGAME_MOUSE = "0"` to the **[overrides]** section of suspect.toml, as below, and tell us where it happened.

To try stick emulation throughout the game instead, close the game and launcher, back up your active suspect.toml and add this line **inside the existing [overrides] section**. Create the section once if it is missing.

```toml
SUSPECT_MOUSE_CAMERA = "stick"
```

Restart and try the same minigame. Remove that line and restart to restore direct camera control. This also changes how the mouse feels during normal gameplay. Please mention the minigame and mouse sensitivity when reporting differences in [#24](https://github.com/DKSus17/Suspect/issues/24).

When the right stick is idle, you can also use **I / J / K / L** as up, left, down and right.

### How do I get back to third person?

Close the menus and tap **F7** once. SUSPECT has its own first person, apart from any that a mod may add. To change between the game's normal cameras, hold **Down Arrow** and tap **Space**. These are the default keys.

## Picture

### What do I need for DLSS 5?

On an RTX 50, nothing else: NVIDIA's model comes with the engine since 2.2.1. An RTX 20, 30 or 40 needs the openNR build and the NVIDIA driver 610.88 or newer. With the 3.0.0 engine, the launcher prepares that build by itself and chooses it. We have not tried it in the game in this version. DLSS 5 is off until you turn it on in **Graphics** or in F10. A GTX 16 cannot use it. [How to set it up](INSTALLATION.md#dlss-and-dlss-5).

### Why do bright signs look washed out or multicolored with DLSS 5?

Try **Standard** first in the new **Neural Rendering style** option. If it does not help, turn off only **F10 → NVIDIA and upscaling → DLSS 5 Neural Rendering (Exp.)**, restart and look at the same lights again. In 2.0.1, [a player with an RTX 5070](https://github.com/DKSus17/Suspect/issues/25) got normal lighting that way, with Beer RR still on. We do not know if 3.0.0 fixes it: please tell us.

### Where is Beer RR?

On an RTX card, open **F10 → NVIDIA and upscaling**, select **Beer RR (Raw Reflections)** and restart when it asks. On cards with 6 GB it stays off by itself. At very large render sizes it can stay off: choose a lower DLSS mode. **F10 → Running now** says whether it runs. If DLSS is unavailable, a file of NVIDIA's may be missing or damaged: install the engine again.

### Does the FSR provider change DLSS?

Changing the FSR provider leaves DLSS unchanged. **Official FSR** is the default. The optional **FSR 4 INT8** provider, from fsr4xyz, does not come with the 2.x engines, so you cannot choose it with them. [More about it](COMPATIBILITY.md#fsr-providers).

### Why does F10 show two resolutions?

With upscaling active, the **F10** header shows the internal render size, the active upscaler and the output size. At 4K, DLSS Quality can render at **2560 × 1440** and output **3840 × 2160**. If the last size differs from what you selected, include both numbers and your window mode when reporting it.

### My ultrawide HUD is centered or the output size is wrong

**With Suspect Native**, since 3.1.1 the HUD, the menus and the map use the whole width of the picture. In **F1 → Picture**, choose your screen's **Resolution** and leave **Ultrawide compatibility** on **auto**, then restart the game. **Ultrawide UI scale** changes the size of the HUD and menus. If you apply one of the **Presets**, choose your resolution again afterwards: they set a 16:9 one. We have only tried this on a 16:9 screen.

**With Suspect Classic**, choose your picture preset first, then **Match monitor** and **Ultrawide → Auto**. Restart the game. To lower the rendering load, pick a smaller 16:9 size and set **Ultrawide → On**. For several screens, Windows must expose one combined display. Series S can reduce the output size. The engine scales very wide outputs to fit the 16,384-pixel texture limit. Available VRAM can limit practical resolutions.

The radar goes to the edges by default on a native ultrawide output. A saved **Centered** choice takes priority. Try **F10 → Game → HUD Placement → Screen edges**, then restart. If [the HUD is still inset](https://github.com/DKSus17/Suspect/issues/23), tell us which elements are affected and the output size shown in F9.

### Does turning off Frame Generation help with flicker?

It can. Shadows can come out double and icons can jump with it on, so try the same place with **Frame generation** off in F10. Turning Ray Reconstruction off also helped [one player](https://github.com/DKSus17/Suspect/issues/21). For [traffic lights in the distance](https://github.com/DKSus17/Suspect/issues/20) or [leaves](https://github.com/DKSus17/Suspect/issues/22), tell us if the brightness changes with the camera still.

### What can I try if shadows flicker at 4K?

In [issue #14](https://github.com/DKSus17/Suspect/issues/14), a player saw flicker at Quality with both DLSS and FSR. Try Balanced in the same scene with the same upscaler, then switch back to Quality. Note the sizes shown by **F10** for each mode and whether the flicker returns. We are still looking for the cause.

### How can I check for trails with DLSS?

To isolate the effect, turn **Frame generation** off in **F10** and pan past a thin object such as an antenna. Stop the camera and check whether the trails disappear. Turn **Motion blur** off, apply the change and repeat the same pan.

If you still see trails with DLSS **Quality**, change only **Upscaler mode** to **Ultra Quality** and apply it. Compare the render sizes in the F10 header. In [issue #16](https://github.com/DKSus17/Suspect/issues/16), report what changed during motion and whether shadows flickered with the camera still. Restore your original settings afterwards.

### How can I check for jitter in first person?

Park the vehicle and keep the camera still. Compare the steering hand with the phone open and put away. Repeat with **Frame generation** off in **F10**, keeping everything else the same. In a [new issue](https://github.com/DKSus17/Suspect/issues), tell us which combination makes the hand or phone jump.

Mention whether you used **F7** or a camera mod.

### How can I report changes in road detail while driving?

For [road detail changes](https://github.com/DKSus17/Suspect/issues/29), stop the car and keep the camera still for a few seconds. Then tilt the camera without moving the car. Tell us whether the surface sharpens while you wait or the boundary moves with the camera. Include your GPU and the settings code from **F10 → Display**. The code omits memory limits, so mention any custom streaming budget separately.

## Performance

### Which performance profile should I pick on an 8 GB card?

Start with **Graphics → Advanced settings → Starting point**, and check memory use in **F9**. In F10, **Optimize for my PC** measures your PC and proposes settings for the FPS you want. **Best picture** also fits in 8 GB, but it costs frame rate.

### Why do the FPS counters differ?

**Real FPS** in the window title measures frames before Frame Generation. A displayed FPS counter can include generated frames. When reporting low FPS or stutters, include both readings if available, your resolution, DLSS or FSR mode, Frame Generation setting and where it happened. [Check performance and graphics issues](TROUBLESHOOTING.md).

### Should I limit the game to P-cores?

Start with the default CPU affinity and leave Hyper-Threading or SMT enabled if available. When SUSPECT detects suitable performance and efficiency cores, it can use P-cores for gameplay and rendering and E-cores for background work such as decompression. Restricting the whole process to P-cores removes that option. If you test a different setup, change one setting at a time and compare the same route.

## Privacy and reports

### What does Discord show?

If you allow it, Discord shows that you are playing Suspect, with which engine and for how long.

To turn it off in the launcher: **Settings → Show on Discord** with Suspect Native, and **Settings → General → Discord Rich Presence** with Suspect Classic. Discord also has its own activity detection, with its own switch.

It needs Discord Desktop with activity sharing on. Suspect Classic also needs PowerShell 7 as `pwsh.exe` on `PATH`. The game works without it.

### How do I send a session report?

1. Exit the game after the session you want to share. The launcher saves logs automatically.
2. Open **Tools → Diagnostics → Report to share** and select **Create ZIP**. Leave out the memory dump.
3. The reports folder opens automatically. Review the ZIP before sharing it privately. Include the approximate time of the issue, what you were doing and whether it happens again.

The report can include several recent sessions, of Suspect Classic and, since 3.1.1, of Suspect Native too. The launcher filters personal paths and names. Keep raw logs, memory dumps, saves and game files out of public posts. For a [public bug report](https://github.com/DKSus17/Suspect/issues/new?template=01-bug-report.yml), describe the steps and your hardware. A file named `crash.txt` can include normal exit records too.

---

[All guides](README.md) · [Español](GUIA.md#preguntas-frecuentes) · [Troubleshooting](TROUBLESHOOTING.md)
