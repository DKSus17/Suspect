## v2.0.1 · Streamline, HDR and ultrawide

- **Startup** — Fixed a deadlock that could leave the launcher on *Preparing* when Streamline looked for DLSS 5 Neural Rendering files during graphics initialization.
- **HDR** — The engine reads the selected monitor's HDR state and brightness. It falls back to SDR if it cannot identify that output reliably.
- **Controller shortcut** — With the game focused and menus closed, press **End** to turn off keyboard and mouse gameplay input. Press it again to restore them. This lasts for the session and leaves your saved controls alone. F6 still controls cursor capture.
- **Ultrawide** — Match monitor now accepts custom wide resolutions beyond the fixed list. On supported Series X layouts the HUD follows the wide frame by default. You can still select **Centered** in F10. The launcher recognizes 32:10, 48:9 and 64:9 displays.
- **Linux / Proton** — [Optional NVIDIA profile](https://github.com/DKSus17/Suspect/blob/v2.0.1/launcher/linux/PROTON.md) with a verified SDK importer, shader heap settings, native compiler, HDR and foliage options. Experimental.

**Cache reuse** — A fully warmed v2.0.0 cache passed all 83,532 pipeline checks on our test PC with zero new shader translations. Keep your cache. A new driver or missing entries can still require preparation.

**Streamline 2× stuck on Preparing?** Keep your cache. Try one launch with Frame Generation off. If that works, report your GPU, driver, DLSS 5 setting and the last progress message. Attach the session report privately.

Update the launcher, then use **Library → Versions** to install and select the official **v2.0.1** engine. If you tried a local workaround, check which engine says **In use**. Keep your AppData folder and saves.

Choose your picture preset first, then **Match monitor** and **Ultrawide → Auto**. Restart the game. To lower the rendering load, pick a smaller 16:9 size and set **Ultrawide → On**. For several screens, Windows must expose one combined display. Series S can reduce the output size. The engine scales very wide outputs to fit the 16,384-pixel texture limit. Available VRAM can limit practical resolutions.

Software tests cover resolution and HUD calculations through 64:9. We still need confirmation on physical extreme displays and on an RTX 5080 with HDR. If the image looks washed out, please report the monitor, Windows HDR state, F10 settings and a session report. A first launch with an empty cache can take 30 minutes or more.

[Discord](https://discord.gg/fN5pAaDZgJ) · [Fluxer](https://fluxer.gg/JFDI8D1K) · [Patreon](https://www.patreon.com/suspectproject)

GPL-3.0-or-later · larp-more-better v0.8.1 · VISE 0.9.5 by letilav0 (MIT) · NOTICE.md
