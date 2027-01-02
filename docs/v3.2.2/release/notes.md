## v3.2.2 · A fix for Suspect Native closing at the start on Radeon

One fix, for Suspect Native. The launcher goes to 3.2.2 with it. Suspect Classic does not change: it stays at 3.2.1.

### What changes

- **Radeon, on Windows** — Suspect Native 3.2.1 could close as it started, with AMD's driver timeout warning. The change that we think causes it is undone: in that part, Radeon cards go as in 3.2.0 again.

On NVIDIA and Intel cards, Suspect Native goes as in 3.2.1. If it works for you there, there is no hurry to update.

### How to update

1. Update the launcher first. It offers the update by itself, as before.
2. In **Library → Versions**, update Suspect Native to 3.2.2. You do not have to download Suspect Classic again.
3. If you come from 3.2.1, the shaders are not made again. If you come from 3.2.0 or earlier, see [How to update](https://github.com/DKSus17/Suspect/releases/tag/v3.2.1) in the notes of 3.2.1.

### Tested

On a PC with Windows 11, a Ryzen 5 5600X and an RTX 3070 with 8 GB: our automatic tests, installing it from nothing, updating from 3.2.1 and going back to it. We have not repeated the tests in the game: the code that changes is for Radeon cards only.

### Not confirmed

- That Suspect Native starts again on the Radeon cards where 3.2.1 closed. We have no Radeon here. If you have one, tell us how it goes, and [send us a session report](https://github.com/DKSus17/Suspect/blob/main/docs/FAQ.md#how-do-i-send-a-session-report) if it still closes.
- What was already not confirmed in [3.2.1](https://github.com/DKSus17/Suspect/releases/tag/v3.2.1).

We promise no performance gain.

### Known problems

Those of [3.2.1](https://github.com/DKSus17/Suspect/releases/tag/v3.2.1), but for the one that this version fixes.

### Credits

Suspect Native 3.2.2 is still a modified version of [Darner](https://git.gtahub.st/TrustNo1/Darner) Native v2026.12.28.01 (GPL-3.0-or-later), by TrustNo1 and its contributors. How other projects do it on Radeon helped us find the cause: Victory Bogdy, by ByBogdy, Hustler-AMD, and Xiaohu Launcher, by larpxiaohu. The complete list is the `NOTICE.md` that comes with Suspect Native.

### Files

| | SHA-256 |
| --- | --- |
| `Suspect-Launcher.exe` | `e112465d9a5d6a06371360249ed0e2a414f1350f5d95db572a50976ea9437af5` |
| `Suspect-Classic-3.2.1.zip` | `4c086e18b1c79493988a29424cbe18f4b1da693ece7e1f534b6a1fe1f88f74d5` |
| `Suspect-Native-3.2.2.exe` | `75f47a304e5ec7cf0302123789b9bef865f8e744dd6d8ba663135f59a4b5f056` |

The others are in `SHA256SUMS.txt`. Everything else is as in the notes of [3.2.1](https://github.com/DKSus17/Suspect/releases/tag/v3.2.1), with its credits.
