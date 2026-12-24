**Windows v2.1.0** · [Setup](v2.1.0/release/README.txt) · [Changes](v2.1.0/release/notes.md) · [Español](v2.1.0/release/notas.md)

**Upgrading from v1.2.0?** Update the launcher first. After it restarts, open **Library → Versions**, install the engine and check that **v2.1.0** is marked **In use**. For a manual install, put the unopened engine ZIP next to the new launcher and choose **Add local ZIP**. Keep the previous engine installed if you want to switch back.

**First launch can take 30 minutes or more.** Let shader preparation finish. Review custom keybinds in F10. Back up your save before trying mods in story mode.

**Controls in 2.1.0** · Insert or RB + D-pad left opens VISE in story mode. F9 cycles through Compact, Advanced, Developer and hidden. In F10, try **Optimize for my PC**. If shadows or map icons jump, compare with Frame Generation disabled.

### Can I play on a controller without accidental mouse input?

**Controller shortcut** — With the game focused and menus closed, press **End** to turn off keyboard and mouse gameplay input. Press it again to restore them. This lasts for the session and leaves your saved controls alone. F6 still controls cursor capture. Third-party input plugins can read keys independently. If you have forced gamepad-only mode, change that setting before using this shortcut.

### My keys changed after updating from 1.x. How do I get them back?

With 2.1.0, open **Controls** in the launcher with the game closed. **Your keys from 1.x** brings them back. If it shows two buttons, choose the one that matches the control setting in the game's own menu, because 1.x moved run, jump, crouch and reload to fit it. **Undo** takes it back.

**Restore keys** goes back to the Standard layout instead. That one is made for the game's **Classic** control setting. The other two layouts are made for its **Default** setting. With the other setting the same key does something else. The key names on screen follow at the next start. To go back to the keys you made in the game, choose **Your own** in **Key layout**.

### Why do I need Alt for fishing or lockpicking?

The mouse turns the camera directly, so the right stick needs a key of its own. Hold Alt and move the mouse. From 2.1.0 the stick stays where you leave it, and pressing Alt twice keeps it on without holding the key. Press it twice again to give the mouse back to the camera.

To try stick emulation throughout the game instead, close the game and launcher, back up your active suspect.toml and add this line **inside the existing [overrides] section**. Create the section once if it is missing.

```toml
SUSPECT_MOUSE_CAMERA = "stick"
```

Restart and try the same minigame. Remove that line and restart to restore direct camera control. This also changes how the mouse feels during normal gameplay. Please mention the minigame and mouse sensitivity when reporting differences in [#24](https://github.com/DKSus17/Suspect/issues/24).

### What if the key cloner needs more mouse travel than I have?

In v2.0.1, stop moving the mouse and try holding **K** for a steady downward pull. When the right stick is idle, **I / J / K / L** send up, left, down and right. This keyboard fallback is worth trying while the [minigame mouse issue](https://github.com/DKSus17/Suspect/issues/24) is open. **End** disables keyboard input as well as mouse input, so leave both enabled for this test.

### Why do I see a missing shader-replace folder or an unknown prepare command?

If the launcher reports `Missing beside the engine: shader-replace` or the log says `unrecognized subcommand 'prepare'` with v2.0.1, check the launcher version separately. Both messages are consistent with the older launch method. The v2.0.1 engine includes its shaders and handles preparation itself.

Update the launcher first. In **Library → Versions**, check which engine is **In use**. If you imported a folder by hand, try **Add local ZIP** with the original [v2.0.1 engine ZIP](https://github.com/DKSus17/Suspect/releases/tag/v2.0.1). Keep your cache and saves. If the error persists, report both versions and how you installed the engine.

### Why do I see shader preparation again?

Keep the same cache directory when updating from 2.0.0 or 2.0.1. The game checks what it can reuse locally. A new GPU or driver, new scenes or different graphics settings can require more work. If the entire preparation repeats on consecutive launches with identical settings, please send reports from both sessions in [#12](https://github.com/DKSus17/Suspect/issues/12). Avoid deleting AppData.

### Where is the Linux profile?

The experimental [Linux launcher](../launcher/linux/README.md) sets up Proton itself. If you start the engine with a Proton command of your own, use the [Proton guide](../launcher/linux/PROTON.md).

### My ultrawide HUD is centered or the output size is wrong

Choose your picture preset first, then **Match monitor** and **Ultrawide → Auto**. Restart the game. To lower the rendering load, pick a smaller 16:9 size and set **Ultrawide → On**. For several screens, Windows must expose one combined display. Series S can reduce the output size. The engine scales very wide outputs to fit the 16,384-pixel texture limit. Available VRAM can limit practical resolutions.

In v2.0.1 the radar defaults to the edges on a native ultrawide output. A saved **Centered** choice takes priority. Try **F10 → Game → HUD Placement → Screen edges**, then restart. If [the HUD is still inset](https://github.com/DKSus17/Suspect/issues/23), tell us which elements are affected and the output size shown in F9.

### Why do bright signs look washed out or multicolored with DLSS 5?

On v2.0.1, try turning off only **F10 → NVIDIA and upscaling → DLSS 5 Neural Rendering (Exp.)**. Restart and check the same lights from the same spot. Leave Beer RR and HDR as they were. [An RTX 5070 user](https://github.com/DKSus17/Suspect/issues/25) reported normal lighting after this change with Beer RR still on. The cause is still under investigation.

In **v2.1.0**, if you want to test the experimental path on an RTX 50, enable Neural Rendering and compare **Where Neural Rendering works → The game’s light** with **The finished picture**. Restart after each change. The second option runs after exposure and tone mapping and may also affect the HUD. A fix for the reported colors is unconfirmed.

### Does turning off Frame Generation help with flicker?

In one v2.0.0 report, disabling Frame Generation reduced [shimmer on the ground while walking](https://github.com/DKSus17/Suspect/issues/21). The same player saw much less shimmer with Ray Reconstruction off and DLSS Super Resolution on, even with 2× Frame Generation. Compare the same walk and check that F9 shows the same render size.

[Distant traffic lights](https://github.com/DKSus17/Suspect/issues/20) still pulsed while driving with Frame Generation off and settled when parked. For [flickering leaves](https://github.com/DKSus17/Suspect/issues/22), check whether the brightness changes even with the camera still.

### How can I report changes in road detail while driving?

For [road detail changes in v2.1.0](https://github.com/DKSus17/Suspect/issues/29), stop the car and keep the camera still for a few seconds. Then tilt the camera without moving the car. Tell us whether the surface sharpens while you wait or the boundary moves with the camera. Include your GPU and the settings code from **F10 → Display**. The code omits memory limits, so mention any custom streaming budget separately.

### Stuck on Preparing with Streamline?

Install the official v2.1.0 engine and confirm it is in use. Keep AppData. If the counter advances, let preparation finish. If it stops, send a session report with the driver version and the last visible message.

### Where is Beer RR?

On RTX, open **F10 → NVIDIA and upscaling** and select **Beer RR (Raw Reflections)**. Restart when prompted. If DLSS is unavailable, import the Streamline SDK 2.14.16 ZIP in the launcher under **Graphics → NVIDIA settings → Advanced settings → NVIDIA’s files**.

**Previous versions** · The following documentation covers the earlier launcher and engine.

---

![VIctory Suspect · Player guide](media/play.svg)

[Home](../README.md)  ·  [Guides](README.md)  ·  [Releases](https://github.com/DKSus17/Suspect/releases)

# Frequently asked questions

**Windows · NVIDIA Edition v1.2.0** · [Español](GUIA.md#preguntas-frecuentes)

[Upgrade](#how-do-i-upgrade-from-v110) · [First person](#how-do-i-get-back-to-third-person) · [Send logs](#how-do-i-send-a-session-report) · [First launch](#why-is-the-first-launch-taking-so-long) · [CPU cores](#should-i-limit-the-game-to-p-cores) · [FPS](#why-do-the-fps-counters-differ) · [Discord](#what-does-discord-show)

[Steam](#can-i-start-from-steam-or-the-desktop) · [Languages](#how-do-i-change-the-language) · [Saves](#will-i-lose-my-saves-when-i-upgrade) · [Shortcuts](#where-are-the-in-game-controls) · [8 GB cards](#which-performance-profile-should-i-pick-on-an-8-gb-card) · [Updates](#does-the-launcher-update-itself) · [Linux](#can-i-play-on-linux)

[Active engine](#which-engine-am-i-running) · [Second launch](#why-is-the-game-preparing-shaders-again) · [Render size](#why-does-f10-show-two-resolutions) · [Shadow flicker](#what-can-i-try-if-shadows-flicker-at-4k) · [Vehicle camera](#how-can-i-check-for-jitter-in-first-person) · [DLSS trails](#how-can-i-check-for-trails-with-dlss) · [Linux update](#how-do-i-update-the-linux-launcher-from-110)

## Which engine am I running?

Open **Library → Versions → Installed engines**. The row marked **In use** tells you which engine will start. The launcher has its own version number. If an option is missing after updating the launcher, check this row first. Choose **Use** beside the engine you want, or **Add local ZIP** if you have its archive. If your download contains a second ZIP alongside the launcher, select that inner ZIP without extracting it.

## How do I upgrade from v1.1.0?

1. Close the game and the old launcher. Keep the existing engine installed.
2. Run the [v1.2.0 Windows launcher](https://github.com/DKSus17/Suspect/releases/download/v1.2.0/VIctory-Suspect-Launcher.exe).
3. Open **Library → Versions → Check GitHub** and choose **Download engine** for v1.2.0.
4. Check that **In use** appears beside v1.2.0 under **Installed engines**. If you see a beta selected, switch to the stable engine before pressing **Play**.

Already have `VIctory-Suspect-v1.2.0.zip`? Choose **Add local ZIP** and select it without extracting it. [See the Versions screen](media/v1.2.0/versions.png).

## How do I get back to third person?

Close the menus and tap **F7** once during gameplay. SUSPECT has its own first-person toggle, so check it even if the F2 menu says first person is off. To cycle through the regular camera views, hold **Down Arrow** and tap **Space**. These are the default keyboard controls.

## How do I send a session report?

1. Exit the game after the session you want to share. The launcher saves logs automatically.
2. Open **Tools → Diagnostics → Report to share** and select **Create ZIP**. Leave out the memory dump.
3. The reports folder opens automatically. Review the ZIP before sharing it privately with support. Include the approximate time of the issue, what you were doing and whether it happens again.

The report can include several recent sessions. The launcher filters personal paths and names. Keep raw logs, memory dumps, saves and game files out of public posts. For a [public bug report](https://github.com/DKSus17/Suspect/issues/new?template=01-bug-report.yml), describe the steps and your hardware. A file named `crash.txt` can include normal exit records too.

## Why is the first launch taking so long?

The engine prepares shaders and graphics pipelines. Let preparation finish while the counter is moving. Compare performance on a repeat run with the same save and route. If progress stops, include the last visible step and how long it stayed there in your report.

## Why is the game preparing shaders again?

Keep the cache intact. A different engine build, game folder, resolution or graphics setting can trigger another preparation. If it repeats, load the same save twice with the same settings, exiting normally between runs. Note how long each start takes, whether the counter goes back to zero and whether it appears in the launcher or the game window. Include your GPU and driver version in a [private report](#how-do-i-send-a-session-report).

## Why does F10 show two resolutions?

With upscaling active, the **F10** header shows the internal render size, the active upscaler and the output size. At 4K, DLSS Quality can render at **2560 × 1440** and output **3840 × 2160**. If the last size differs from what you selected, include both numbers and your window mode when reporting it.

## What can I try if shadows flicker at 4K?

In [issue #14](https://github.com/DKSus17/Suspect/issues/14), a player saw flicker at Quality with both DLSS and FSR. Try Balanced in the same scene with the same upscaler, then switch back to Quality. Note the sizes shown by **F10** for each mode and whether the flicker returns. This is a comparison test. The cause is still under investigation.

## How can I check for trails with DLSS?

To isolate the effect, turn **Frame generation** off in **F10** and pan past a thin object such as an antenna. Stop the camera and check whether the trails disappear. Turn **Motion blur** off, apply the change and repeat the same pan.

If you still see trails with DLSS **Quality**, change only **Upscaler mode** to **Ultra Quality** and apply it. Compare the render sizes in the F10 header. In [issue #16](https://github.com/DKSus17/Suspect/issues/16), report what changed during motion and whether shadows flickered with the camera still. Restore your original settings afterwards. These checks help narrow down the cause.

## How can I check for jitter in first person?

Park the vehicle and keep the camera still. Compare the steering hand with the phone open and put away. Repeat with **Frame generation** off in **F10**, keeping everything else the same. In a [new issue](https://github.com/DKSus17/Suspect/issues), tell us which combination makes the hand or phone jump.

Mention whether you used **F7**, the separate **First Person In Vehicles** option in the mod menu, or another camera mod.

## Should I limit the game to P-cores?

Start with the default CPU affinity and leave Hyper-Threading or SMT enabled if available. When SUSPECT detects suitable performance and efficiency cores, it can use P-cores for gameplay and rendering and E-cores for background work such as decompression. Restricting the whole process to P-cores removes that option. If you test a different setup, change one setting at a time and compare the same route.

## Why do the FPS counters differ?

**Real FPS** in the window title measures frames before Frame Generation. A displayed FPS counter can include generated frames. When reporting low FPS or stutters, include both readings if available, your resolution, DLSS or FSR mode, Frame Generation setting and where it happened. [Check performance and graphics issues](TROUBLESHOOTING.md).

## Can I start from Steam or the desktop?

Complete setup and play once from the launcher. For a desktop shortcut, use **Settings → Start without the launcher → Create shortcut**. For Steam, add `VIctory-Suspect-Launcher.exe` as a non-Steam game and put `--play` in **Properties → Launch Options**. Big Picture uses the same shortcut.

When shaders need preparation, the launcher opens to show progress and starts the game afterward. If the Steam overlay causes problems, disable it for that shortcut.

On Linux, the **Play** action of the launcher's applications menu entry starts the game without the launcher window. To add the game to Steam, close Steam, then press **Settings → Start without the launcher → Add to Steam**.

## How do I change the language?

Open Settings to select a language. The 13 choices are English, Spanish, French, Brazilian Portuguese, Russian, German, Romanian, Arabic, Italian, Turkish, Polish, Simplified Chinese and Japanese. Eleven translations received one review pass after machine translation. For wording corrections, include the screen, language and suggested text.

## Will I lose my saves when I upgrade?

Keep your data folder and make a backup before upgrading. Before using the story mode mod menu, choose **Saved Games → Make a copy**. Changes made in the menu can persist in your save.

## Where are the in-game controls?

- **F2** opens **SUSPECT Menu** in story mode. Enable or disable it in **Mods** before launch.
- **F9** cycles through compact, advanced, developer and hidden views.
- **F10** (or **View + Menu** on a controller) stages changes before applying them. **Optimize for my PC** suggests settings. **Benchmark** records a 60-second run.

## Which performance profile should I pick on an 8 GB card?

Start with the default profile and check memory use in **F9**. If the city stutters or textures arrive late, test one change at a time. Repeat the same route with the same save after the first launch has prepared the cache. [How to compare builds](ROADMAP.md).

## Does the launcher update itself?

Open **Library → Versions → Check GitHub**. Use the launcher update button when an update is available. Engine downloads are separate. [Switch engines](INSTALLATION.md#upgrade-or-switch-engines) to return to a previous installation.

## What does Discord show?

The integration can show that you are playing. With SUSPECT Menu loaded, it can also show the character, travel mode, approximate in-game district and wanted stars, if available. Its text follows the Windows language where supported.

For Rich Presence, open Discord Desktop, allow activity sharing and make sure Windows can find PowerShell 7 as `pwsh.exe` on `PATH`. The game works without Rich Presence.

Choose **Settings → Game → Show on Discord → Off** before playing to disable the SUSPECT integration. Discord also has its own activity detection and sharing controls. [See the privacy switch](media/v1.2.0/discord.png).

## Does the FSR provider change DLSS?

Changing the FSR provider leaves DLSS unchanged. **Official FSR** is the default. The optional **FSR 4 INT8** provider is an unsigned and uncertified modification from fsr4xyz. [Review the limitations and rollback instructions](COMPATIBILITY.md#fsr-providers).

## Can I play on Linux?

Yes, with the experimental Linux launcher. Releases are tested on Windows only and include no Linux executable, so you build the launcher from source. It runs the Windows engine through Proton with umu-launcher. Follow [Installation → Linux](INSTALLATION.md#linux). To update it, pull the repository and run the install script again, as the [Linux launcher guide](../launcher/linux/README.md#update) shows. If the game does not start, see [Troubleshooting](TROUBLESHOOTING.md#the-game-will-not-start-on-linux).

## How do I update the Linux launcher from 1.1.0?

Pull the repository and run the [install script](../launcher/linux/install.sh) again, then restart the launcher. **Settings → About** shows its version. Then choose **Versions → Download engine** and check which engine is marked **In use**.

Keep your Proton prefix and your saved games: both launchers use the same folder. The 2.x engine keeps its settings in a file of its own, so set them once with **F10**. The engines you already have stay installed and you can go back to one with **Use**.

---

[All guides](README.md) · [Español](GUIA.md#preguntas-frecuentes) · [Troubleshooting](TROUBLESHOOTING.md)
