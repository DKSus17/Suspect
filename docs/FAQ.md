![VIctory Suspect · Player guide](media/play.svg)

[Home](../README.md)  ·  [Guides](README.md)  ·  [Releases](https://github.com/DKSus17/Suspect/releases)

# Frequently asked questions

[Steam](#can-i-start-from-steam-or-the-desktop) · [Languages](#how-do-i-change-the-language) · [Saves](#will-i-lose-my-saves-when-i-upgrade) · [Shortcuts](#where-are-the-in-game-controls) · [8 GB cards](#which-performance-profile-should-i-pick-on-an-8-gb-card) · [Updates](#does-the-launcher-update-itself)

## Can I start from Steam or the desktop?

Complete setup and play once from the launcher. For a desktop shortcut, use **Settings → Start without the launcher → Create shortcut**. For Steam, add `VIctory-Suspect-Launcher.exe` as a non-Steam game and put `--play` in **Properties → Launch Options**. Big Picture uses the same shortcut.

When shaders need preparation, the launcher opens to show progress and starts the game afterward. If the Steam overlay causes problems, disable it for that shortcut.

## How do I change the language?

Open Settings to select a language. The sidebar also offers a language selector when there is room. The 13 choices are English, Spanish, French, Brazilian Portuguese, Russian, German, Romanian, Arabic, Italian, Turkish, Polish, Simplified Chinese and Japanese. Eleven translations received one review pass after machine translation. For wording corrections, include the screen, language and suggested text.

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

---

[All guides](README.md) · [Español](GUIA.md) · [Troubleshooting](TROUBLESHOOTING.md)
