![Suspect · Player guide](media/play.svg)

[Home](../README.md)  ·  [Guides](README.md)  ·  [Releases](https://github.com/DKSus17/Suspect/releases)

# Graphics and display compatibility

[Español](GUIA.md#gráficos) · [Engines](#the-two-engines) · [Cards](#graphics-cards) · [FSR](#fsr-providers) · [Sharpening](#sharpening) · [Displays](#displays) · [Linux](#linux)

Suspect has two engines, and each one asks its own things of the PC. Suspect Native is a modified version of another free project (GPL-3.0-or-later), named in [the credits](../README.md#license-and-notices). Suspect Classic is the engine of the versions before 3.0.0. You do not have to look your card up: the launcher asks it, and says for each engine whether it can run and, if not, why.

## The two engines

| | Suspect Classic | Suspect Native |
| --- | --- | --- |
| **PC** | 64-bit Windows 10 or 11, and a CPU with AVX2 (x86-64-v3) | 64-bit Windows. We have tried it on Windows 11 only |
| **Graphics card** | NVIDIA GTX 16, RTX 20 or newer. On a GTX 16 the light indoors comes out wrong: use Native | NVIDIA GTX 16, RTX 20 or newer; AMD RX 6000 or newer; Intel Arc. These do not work: GTX 10 and older, RX 5000, RX 500 and older. What it asks of the card: Direct3D 12 feature level 12_0, Shader Model 6.6, resource binding tier 3, tiled resources tier 2, mesh shaders and enhanced barriers (a recent driver) |
| **Ray tracing** | Off, lite or full | Optional. It needs DXR 1.1 |
| **Upscaling and frame generation** | By card: see [Graphics cards](#graphics-cards) | On NVIDIA RTX cards: DLSS Super Resolution, DLAA, Ray Reconstruction and Reflex, and DLSS frame generation on RTX 40 and 50. On any card: FSR upscaling, and frame generation with FSR (2x, experimental), Intel XeSS (2x, and up to 4x on Intel's) or MVFG, which is built in (2x to 6x, experimental). XeSS SR is optional with a separate `libxess.dll` on supported hardware |
| **Disk** | About 10 GB free for the cache | Room for its own caches |

Suspect Native does not require Resizable BAR: without it you get a warning only. It has code for NVIDIA, AMD and Intel cards. We have no RTX 40 or 50, so we have not seen DLSS frame generation in Native.

Frame generation in Suspect Native, by card. Choose it in **F1 → Picture → Frame gen type**, or in the launcher, in **Graphics → Advanced**:

| Card | DLSS | FSR | Intel XeSS | MVFG (experimental) |
| --- | --- | --- | --- | --- |
| **RTX 50** | Yes. Not tried by us | 2x | 2x | 2x to 6x |
| **RTX 40** | 2x. For 3x or more, with VSync off, the unlock built into Suspect Native, which comes from Darner and is not NVIDIA's official way. Not tried by us | 2x | 2x | 2x to 6x |
| **RTX 20 and 30** | Only with your own MFG Unlocker, which Suspect neither includes nor downloads | 2x | 2x | 2x to 6x |
| **Intel** | No | 2x | 2x, and up to 4x. Not tried by us | 2x to 6x |
| **Other cards that can run Native** | No | 2x | 2x. Not tried on AMD | 2x to 6x |

- FSR needs AMD's files and XeSS frame generation needs Intel's: the launcher and F1 get them when you ask. MVFG needs none, but it needs DLSS, FSR or XeSS SR as the upscaler.
- In builds with XeSS SR, put Intel's `libxess.dll` beside the inner `native/suspect-native.exe` and select **XeSS** in F1 or set `upscaler = xess`. This is separate from Intel's frame generator and its download. Auto still tries DLSS then FSR. If the library is missing, F1 keeps your choice and shows the game's own scaler under **This run**.
- If DLSS is chosen on a card that does not have it, FSR makes the frames, at 2x.
- With MVFG, edges and thin things can blur or flicker. The higher the number, the more of the card's time it takes: at 4K your real frame rate can drop.
- At 3840x2160, restart the game once after you turn frame generation on: until then the HUD can flicker.
- FSR frame generation at 4K on a card with 8 GB lowers the frame rate a lot.

Suspect Native has its own menu inside the game, on **F1**. From here on, this page is about Suspect Classic.

## Graphics cards

What each NVIDIA card gets in Suspect Classic:

| Card | Upscaling | Ray Reconstruction | Frame generation | DLSS 5 (experimental) |
| --- | --- | --- | --- | --- |
| **RTX 50** | DLSS | Yes | NVIDIA | NVIDIA's model comes with the engine |
| **RTX 40** | DLSS | Yes | NVIDIA | With the openNR build, which the launcher prepares |
| **RTX 20 and 30** | DLSS | Yes | MVFG, built in | With the openNR build, which the launcher prepares |
| **GTX 16** | FSR | No | No documented mode | No |

- NVIDIA's files for DLSS, Ray Reconstruction, Frame Generation, Reflex and Streamline come with the engine since 2.2.1. In a new installation with an RTX card, Ray Reconstruction is on from the start. [What DLSS 5 needs](INSTALLATION.md#dlss-and-dlss-5).
- We test on an RTX 3070 with 8 GB. We have no RTX 50, so we have not seen DLSS 5 run there. We have not tried DLSS 5 in the game with the openNR build in this version either. Multi Frame Generation at 3× or more is also untested by us.
- openNR needs the NVIDIA driver 610.88 or newer. DLSS 5 pauses there while an external MFG Unlocker generates frames.
- **Beer RR** is available on RTX cards. It sets aside up to 384 MB when card memory is short. On 6 GB cards it stays off by itself: one player runs it on an RTX 3060 with 6 GB after adding a variable by hand.
- XeSS is Intel's. In Classic, use **F10** to see which upscalers you can choose.

## Check what is active

1. Open **F10 → NVIDIA and upscaling**. **Running now** shows what is really working and, if something is not, why.
2. Check **Real FPS** in the window title. **F9** gives more detail, including displayed FPS. A dash means the counter could not measure that value.
3. For comparisons, use the same save, route, resolution, upscaler, frame cap and settings, with frame generation off. Let the first launch finish preparing shaders before timing a run.

## FSR providers

**Graphics → FSR provider** in the launcher controls the FSR runtime. **Official FSR** is the default. Changing this setting leaves DLSS unchanged.

**FSR 4 INT8** is an optional, unsigned and uncertified modification from fsr4xyz. It came with the 1.2.0 engine and does not come with the 2.x engines. With those, the launcher says that the optional file is missing and uses Official FSR.

## Sharpening

RCAS is the default. To try NIS with DLSS or FSR, set **DLSS sharpener** to **NIS** in **F10** and raise **Upscaler sharpening** above zero. Start at 0.1 and compare fine edges while moving the camera. Set it to zero to disable sharpening.

## Displays

- **HDR** — The engine reads the HDR state and brightness of the monitor that shows the game. If the picture looks too bright or washed out, check HDR in Windows for that monitor. On a screen without HDR, use SDR.
- **Ultrawide** — Choose your picture preset first, then **Match monitor** and **Ultrawide → Auto**, and restart the game. [Ultrawide questions](FAQ.md#my-ultrawide-hud-is-centered-or-the-output-size-is-wrong).
- **Several monitors** — The game opens on the monitor chosen in the launcher.

Software tests cover resolutions and HUD positions up to 64:9. Physical displays that wide still need testing.

## Linux

The [Linux launcher](../launcher/linux/README.md) runs the Windows engines through Proton: Suspect Classic with the same NVIDIA GPU as on Windows, and Suspect Native also with a Radeon or an Intel card that has mesh shaders. Linux support is experimental: releases are tested on Windows only. Testers have tried Suspect Native on Linux, started by hand, and it has [problems with both NVIDIA and Radeon](INSTALLATION.md#linux). The Linux launcher has no NVIDIA driver profile. Its guide lists [its limits and what is untested under Proton](../launcher/linux/README.md#limitations).

---

[Installation](INSTALLATION.md) · [Español](GUIA.md) · [Launcher gallery](GALLERY.md)
