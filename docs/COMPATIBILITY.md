![VIctory Suspect · Player guide](media/play.svg)

[Home](../README.md)  ·  [Guides](README.md)  ·  [Releases](https://github.com/DKSus17/Suspect/releases)

# Graphics and display compatibility

[Español](GUIA.md#gráficos) · [Cards](#graphics-cards) · [FSR](#fsr-providers) · [Sharpening](#sharpening) · [Displays](#displays) · [Linux](#linux)

VIctory Suspect 2.4.0 needs 64-bit Windows 10 or 11, a CPU with AVX2 (x86-64-v3), an NVIDIA GTX 16, RTX 20 or newer, and about 10 GB free for the cache.

## Graphics cards

| Card | Upscaling | Ray Reconstruction | Frame generation | DLSS 5 (experimental) |
| --- | --- | --- | --- | --- |
| **RTX 50** | DLSS | Yes | NVIDIA | NVIDIA's model comes with the engine |
| **RTX 40** | DLSS | Yes | NVIDIA | Needs the openNR build, not included |
| **RTX 20 and 30** | DLSS | Yes | The engine's own (MVFG) | Needs the openNR build, not included |
| **GTX 16** | FSR | No | No documented mode | No |

- NVIDIA's files for DLSS, Ray Reconstruction, Frame Generation, Reflex and Streamline come with the engine since 2.2.1. [What DLSS 5 needs](INSTALLATION.md#dlss-and-dlss-5).
- We test on an RTX 3070 with 8 GB. We have no RTX 50, so we have not seen DLSS 5 run there. Multi Frame Generation at 3× or more is also untested by us.
- openNR needs the NVIDIA driver 610.88 or newer.
- **Beer RR** is available on RTX cards. It sets aside up to 384 MB when card memory is short. On 6 GB cards it stays off by itself: one player runs it on an RTX 3060 with 6 GB after adding a variable by hand.
- XeSS is Intel's. Use **F10** to see which upscalers you can choose.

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

The [Linux launcher](../launcher/linux/README.md) runs the same Windows engine through Proton and needs the same NVIDIA GPU as on Windows. Linux support is experimental: releases are tested on Windows only, and nobody had played 2.4.0 on Linux when it was published. The Linux launcher has no NVIDIA driver profile. Its guide lists [its limits and what is untested under Proton](../launcher/linux/README.md#limitations).

---

[Installation](INSTALLATION.md) · [Español](GUIA.md) · [Launcher gallery](GALLERY.md)
