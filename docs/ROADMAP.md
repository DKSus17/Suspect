![Suspect · Testing roadmap](media/roadmap.svg)

[Home](../README.md)  ·  [Guides](README.md)  ·  [Releases](https://github.com/DKSus17/Suspect/releases)

# What still has to be tested

We test on an RTX 3070 with 8 GB. These are open questions that you can help with. For 2.4.0, see also [what is not confirmed](v2.4.0/release/notes.md#not-confirmed) and the [test results](../TEST_RESULTS.md).

| Area | Current evidence | What to record next |
| --- | --- | --- |
| **Display selection** | One SDR monitor | Check primary and secondary screens with SDR, HDR and mixed configurations. |
| **Your own mods in 3.0.0** | `Untested in the game` | Name and version of the mod, engine, what its row in **Mods** says after playing, and whether it works in story mode. |
| **DLSS 5 on RTX 50** | `Untested by the team` | GPU, driver, style, strength, and how lights and faces look with it on and off. |
| **Best picture on cards with more than 8 GB** | `Untested by the team` | GPU, resolution, real FPS and video memory in **F9**. |
| **Texture streaming** | `Single sessions` | Repeat the same route at least three times per build. Keep the save, settings and stutter threshold fixed. |
| **Frame generation at 3× or higher** | `Untested by the team` | GPU, driver, active multiplier, rendered FPS, displayed FPS and visible artifacts. |
| **Linux compatibility** | `Experimental launcher, no results yet` | Distribution, NVIDIA driver, Proton build, launcher commit and the **Descriptor heap** setting. Steps from installation to gameplay, and the kernel's [`Xid` lines](TROUBLESHOOTING.md#the-graphics-device-was-lost-on-linux) after a lost graphics device. |
| **Long sessions** | `More runs needed` | Duration, memory use over time, audio, controller behavior and any reproducible stalls. |

## Share a result

1. Check active settings with **F10** and record the engine version.
2. Read **F9** for rendered and displayed FPS. Leave unavailable values as a dash.
3. [Share your benchmark](https://github.com/DKSus17/Suspect/issues/new?template=04-benchmark.yml) or [report a slowdown](https://github.com/DKSus17/Suspect/issues/new?template=03-performance.yml).

[Report another issue](https://github.com/DKSus17/Suspect/issues/new?template=01-bug-report.yml) · [Suggest an improvement](https://github.com/DKSus17/Suspect/issues/new?template=02-feature-request.yml)
