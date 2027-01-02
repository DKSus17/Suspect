# Suspect Launcher for Linux

The launcher runs the Windows engine through Proton with umu-launcher. **Linux support is experimental.** Releases are tested on Windows only.

The installer builds the [Linux client](../../launcher-linux/PLATFORM.md) from `launcher-linux/` on your PC. It downloads the same engines as the Windows launcher, Suspect Native and Suspect Classic, from this project's GitHub releases, and checks their size and SHA-256. Keep the full checkout: the build also reads files of `launcher/src-tauri` and `legacy/1.x/engine`.

To run the engine with a Proton command of your own instead, see the [optional NVIDIA profile, SDK import and HDR guide](PROTON.md).

## Install

1. Install the dependencies:

   ```sh
   # Arch: enable the multilib repository in /etc/pacman.conf first
   sudo pacman -Syu --needed base-devel git rust webkit2gtk-4.1 cabextract vulkan-tools xorg-xrandr umu-launcher nvidia-utils lib32-nvidia-utils

   # CachyOS: with its own Proton
   sudo pacman -Syu --needed base-devel git rust webkit2gtk-4.1 cabextract vulkan-tools xorg-xrandr umu-launcher proton-cachyos-slr

   # Fedora 44
   sudo dnf install gcc git pkgconf-pkg-config rust cargo webkit2gtk4.1-devel cabextract vulkan-tools xrandr

   # Debian 13, Ubuntu 24.04 or newer (their own Rust is older than the 1.98 the build needs)
   sudo apt install build-essential git pkg-config libwebkit2gtk-4.1-dev cabextract vulkan-tools x11-xserver-utils rustup
   rustup default stable
   ```

   On Fedora, Debian and Ubuntu, install umu-launcher from [its releases](https://github.com/Open-Wine-Components/umu-launcher/releases).

   The launcher reads the primary monitor's resolution and refresh rate with `xrandr`, and without it falls back to the first connected monitor's preferred resolution, with no refresh rate.

   Keep the NVIDIA driver that your distribution set up. If pacman asks which package gives the Vulkan driver, choose NVIDIA's.

   With a Radeon or an Intel card, leave out the `nvidia-utils` packages. You need Mesa's Vulkan driver, 64-bit and 32-bit, which most distributions already set up (on Arch, `vulkan-radeon lib32-vulkan-radeon` or `vulkan-intel lib32-vulkan-intel`).

2. Install a Proton, if you have none:

   - GE-Proton 11-19: from [its releases](https://github.com/GloriousEggroll/proton-ge-custom/releases), unpacked in Steam's `compatibilitytools.d` folder, or on Arch from the AUR as [`proton-ge-custom-bin`](https://aur.archlinux.org/packages/proton-ge-custom-bin). Do not use GE-Proton 11-18: its author withdrew it.
   - `proton-cachyos-slr` on CachyOS (in the command above).
   - Proton Experimental, installed from Steam.

3. Build and install the launcher. The installer says everything that is missing and the command that installs it:

   ```sh
   git clone https://github.com/DKSus17/Suspect.git
   cd Suspect
   bash launcher/linux/install.sh
   ```

   If you have the source as a ZIP, extract it and run only the last line, in the folder you get.

4. Start **Suspect Launcher** from the applications menu:

   1. In **Versions**, install the engine for your card. Suspect Classic runs on NVIDIA cards only: **Download engine**, or **Add local ZIP** if you were given it as a ZIP. Suspect Native also runs on Radeon and Intel cards with mesh shaders (Radeon RX 6000, Intel Arc or newer): **Install**. With both installed, **Use** chooses the one that PLAY starts.
   2. **Play → Choose game folder**: the folder with `game_scarlett_master.exe`.
   3. DLSS and Reflex come with the engine. Only if files are missing: **NVIDIA Settings**, with NVIDIA's Streamline SDK ZIP.
   4. **PLAY**. Make this first start from the window. It downloads Steam's runtime, sets up Proton and makes the shaders, so it takes much longer than the next ones. Suspect Native makes the game's programs from your files and part of its shaders before the game opens. Suspect Classic also downloads Microsoft's shader compiler (9.5 MB), and makes the shaders behind the engine's own loading screen.

   In the game, F10 opens the settings of Suspect Classic and F1 the menu of Suspect Native. Later you can also start with the menu entry's **Play** action or add the launcher to Steam in **Settings**.

## Update

```sh
cd Suspect
git pull
bash launcher/linux/install.sh
```

Then restart the launcher.

Since 3.0.0 the project is called Suspect, and the installer uses the new names: the command is `suspect-launcher` (it was `victory-suspect-launcher`) and the data folder is `~/.local/share/Suspect` (it was `~/.local/share/VIctorySuspect`). Close the game and the launcher before you run the installer. It then renames the earlier data folder, without copying anything, and replaces the earlier command and menu entry. If you had added the launcher to Steam, add it again in **Settings**: the entry you have is brought up to date. A shortcut, pinned icon or script of your own that starts `victory-suspect-launcher` has to be made again. It leaves the folder as it is, and says so, when a launcher or the game is still running or when it cannot check that (it needs `pgrep`). It also leaves it when there is a `Suspect` folder already, when the earlier one is a link, or when `SUSPECT_HOME` or `VICTORY_SUSPECT_HOME` is set. The launcher itself never renames the folder: it uses `Suspect` if it exists, and `VIctorySuspect` if only that one does. To put your data in place of a `Suspect` folder that was there before, move that one away and run the installer again.

## Remove

```sh
cd Suspect
bash launcher/linux/install.sh --remove
```

Then delete the `Suspect` folder. Saved games, engine versions and the Proton prefix stay in `~/.local/share/Suspect` (in `~/.local/share/VIctorySuspect` if the folder still has its earlier name). Deleting that folder removes them for good.

## Configuration

- Data folder: `~/.local/share/Suspect` (follows `XDG_DATA_HOME`). A folder from before 3.0.0 is called `VIctorySuspect`, and the launcher goes on using it until the installer renames it. Set `SUSPECT_HOME` to use another one. `VICTORY_SUSPECT_HOME` still works, and when both are set `SUSPECT_HOME` wins.
- The launcher's settings and the logs: `launcher/config.json` and `logs/` in the data folder.
- The game's settings: `data/suspect.toml`, which F10 writes in the game. An engine up to 2.0.0-beta uses the launcher's own pages instead.
- Cache: `suspect-cache-2` in the data folder (`suspect-cache` for engines up to 2.0.0-beta). **Storage** shows, moves and deletes it.
- Window: the launcher draws its window on the CPU, so the card's memory stays free for the game. To draw it on the card as before, set `WEBKIT_DISABLE_DMABUF_RENDERER=0` before you start the launcher.
- Proton: the launcher looks in the folders of Steam (native, Flatpak and Snap) and in `/usr/share/steam`. It takes the newest GE-Proton from 11-16 on, else Proton Experimental, else `proton-cachyos-slr`, else an older GE-Proton. The 1.x client was tested with GE-Proton 11-19; nothing was tested yet with 3.0.0. To use a Proton from elsewhere, choose its folder on the Proton page (kept as `linux_proton` in `config.json`) or set `PROTONPATH`.
- Descriptor heap: GE-Proton turns `VK_EXT_descriptor_heap` off on NVIDIA's driver, and without the extension the game can lose the graphics device. With GE-Proton on NVIDIA's driver, the launcher sets `PROTON_VKD3D_DESCRIPTOR_HEAP=1`, which keeps the extension on. To decide yourself, choose On or Off on the Proton page (kept as `linux_descriptor_heap` in `config.json`).
- Fault report: the switch on the Proton page (kept as `linux_fault_report` in `config.json`) adds `fault` to `VKD3D_CONFIG` and sets `VKD3D_DEBUG=err`, or keeps a level you set other than `none`. When the game then loses the graphics device, vkd3d-proton writes its fault report to the run's `logs/*-runtime.log.proton.log`. Turning it on prepares the shaders again on the next start, which takes minutes and several GB. With it on, the launcher also keeps the NVIDIA driver's Xid lines from the kernel log of the run, read with `journalctl -k` when the run ends, up to the process they name. The id and name of the process and the rest of the line are left out, because a process name can hold a comma and text that reads like the driver's own. The report on the Diagnostics page lists them.
- NVIDIA shader cache: the game keeps its own in `proton/shadercache/nvidiav1` in the data folder, where one set of the game's shaders takes about 1.2 GB and an engine update adds a new set. The driver cannot index a cache file past 4 GiB. When a file there reaches that size, the launcher empties the folder before the next start, and the driver compiles the shaders once more at that start. In the shared `~/.cache/nvidia/GLCache` it was often trimmed or lost, and the loading screen then waited while the driver compiled every shader again. After you update from a launcher that used `GLCache`, two of the first three starts compile them again (about 2.5 and 2 minutes on the test PC). **Storage → NVIDIA driver cache → Delete** empties both folders. To use another folder, set `__GL_SHADER_DISK_CACHE_PATH`. The launcher never empties that folder.
- Radeon: for Suspect Native, the launcher sets `radv_wait_for_vm_map_updates=true`. Without it, a tester got a black screen soon after the world loaded. If you set that variable yourself, your value stays.
- Suspect Native: its program, what it makes, its saved games and its logs are in `native/` in the data folder. Each engine has its own saved games. **Saved games** in the launcher brings those of the other to the one you use, and keeps a copy of what it replaces.
- Xalia: the launcher sets `PROTON_USE_XALIA=0`, because Proton's Xalia helper can take the game's shader cache file. To keep Xalia on, set `PROTON_USE_XALIA=1`.

## Limitations

- Suspect Native has problems on Linux: with a Radeon, testers found it very slow up to 3.2.2, and the fix in 3.3.0 is not confirmed. With an NVIDIA card it can stop the graphics card: there, Suspect Classic is the safer choice. **Performance**, **Mods**, **Benchmarks**, **Storage** and **NVIDIA Settings** are for Suspect Classic only.
- No self-update or NVIDIA driver profile. The launcher answers the engine's question about NVIDIA's shader heap through dxvk-nvapi instead.
- The choices of the launcher's 1.x pages are not carried over to `suspect.toml`: set them once with F10. Saved games are kept.
- **Start once with gentle settings** uses a copy of your settings: what you change with F10 in that run is not kept.
- Under Proton, Streamline logs Reflex sync errors because the translation layer does not implement Reflex sync. Frame generation still presents.
- Bogdy Menu is only for engines up to 2.0.0-beta, and it is untested under Proton. The menu that the Windows launcher puts in later engines is not in this client.

## If something does not work

- Run `suspect-launcher --doctor` in a terminal (`~/.local/bin/suspect-launcher --doctor` if the command is not found). It says what is missing and what installs it. It prints no folders and no names, so you can paste it in a [report](https://github.com/DKSus17/Suspect/issues).
- **Diagnostics → Create ZIP** makes a report with the logs of the last runs. Your user name, the PC's name and your folders are removed from it, and so is what other players wrote online. Look at it before you share it.
- After an update of the NVIDIA driver, restart the PC before you play.
- These lines in the logs are harmless: `unable to use parent for game drive`, `Cleaning streamline files` and `ntsync: up and running`.
- NTSync needs Linux 6.14 or newer. `PROTON_NO_NTSYNC=1` turns it off.
- HDR on Wayland: start the launcher with `PROTON_ENABLE_WAYLAND=1`. In gamescope leave that off and use gamescope's own HDR.
- Do not combine GameMode with CachyOS' `ananicy-cpp`. `game-performance` is CachyOS' own wrapper.
- To try one engine variable, start the game from a terminal with `suspect-launcher --play --set SUSPECT_NAME=value`. The launcher takes no `SUSPECT_` variable from the environment.
