# Source of the Spotify Radio setup that the launcher carries

This is the corresponding source (GPL-3.0, section 6) of `SUSPECT-SpotifyRadioSetup-2.0.1.exe`, the setup that the
VIctory Suspect launcher puts together when the player asks for Spotify Radio.

## Whose it is

Spotify Radio is by **Alex Guale Muñoz** and its contributors, who are all named in [CREDITS.md](source/CREDITS.md).
Its licence is GPL-3.0-or-later: [LICENSE](source/LICENSE). The interface of the VISE SDK in it is by letilav0, MIT:
[its notice](source/src/vise-sdk/LICENSE).

- Project: https://github.com/alexguale0508/LARP-SpotifyRadio
- Version 2.0.1, commit `d7382919bfb677a1d6003213f1e493e30a26e146`

The setup is a build modified by VIctory Suspect, under the same licence and with no warranty. It is not the author's
build and he does not endorse it. Please do not report its problems to him.

## What is here

`source/` is the author's whole tree at that commit, 87 files. 83 of them have exactly his bytes. These 4 are changed, each
with a notice at the top, so that the setup knows `victory-suspect.exe`:

| File | Change of 2026-12-21 |
| --- | --- |
| `Install.mjs` | `victory-suspect` is one of the programs that must be closed before installing. |
| `src/common/RunnerIdentity.cs` | `victory-suspect.exe` is a known runner. |
| `src/radio-trial/RadioDesktop.cs` | The self-test covers `victory-suspect.exe`. |
| `installer/src/Setup.cs` | The window says `SUSPECT (unofficial)`, and the self-test covers `victory-suspect.exe` and that the launcher is not taken for a runner. |

`source/.gitattributes` is ours too. It only keeps Git from converting the line endings of these files.

## These changes were reconstructed

The modified files that the setup was built from on 2026-12-21 were not kept. On 2026-12-25 the changes were written again
from the setup itself: `Install.mjs` is the very file inside it, and the three C# files were changed until they gave the
same programs. What was checked, against the setup with SHA-256
`276861e6b08d74280bb5cd5405c5316af8b01f5f622d5eca5a63012848286e4d`:

- The four C++ programs (`audio-check.exe`, `SpotifySpatialAudio.exe`, `SpotifyRadioVise.asi`, `zSpotifyRadioTrial.dll`),
  compiled from this source, are the same byte for byte except for the time of the build. Their source is the author's.
- `SpotifyRadioMetadata.exe` and the setup, the latter compiled around the package taken from the distributed one, are the same
  byte for byte except for the time of the build and the random identifier (MVID) that the C# compiler gives each build.
- The other files in the package are the ones here, byte for byte. Only `tools/setup-transaction.mjs` and
  `NODE-LICENSE.txt` have other line endings (CRLF in the setup, LF here).

What cannot be shown: the comments and layout that the three C# files had, and whether a file that does not go into the
setup (the tests in `tools/`, for example) was changed as well. Those are given as the author wrote them.
For that check the compilers were called with the options of the author's scripts. The scripts themselves, the programs they
make and their tests were not run.

## How to build it

On Windows x64, with Visual Studio 2022 (C++ x64 tools), the Windows SDK, .NET Framework 4 and the official `node.exe` 26.15.0
([its SHA-256](source/installer/third-party/Node-runtime.txt)). The distributed one was made with MSVC 14.44; the check used
MSVC 14.44.35207 and SDK 10.0.26100. From `source/`:

```powershell
powershell -ExecutionPolicy Bypass -File installer\Build.ps1 -Node C:\path\to\node.exe -OutputName SUSPECT-SpotifyRadioSetup-2.0.1.exe
```

It writes the setup in `installer\dist` and the package in `installer\build-<id>\payload.zip`, and runs the self-tests. The
author explains it in [installer/README.md](source/installer/README.md) (Spanish).

## What the launcher takes from it

`launcher/src-tauri/src/community/radio-suspect.dat` is that setup without the bytes of `node.exe`.
[radio_bundle.py](../../src-tauri/src/community/radio_bundle.py) makes it from the setup, its `payload.zip` and the author's own
`SpotifyRadioSetup.exe` 2.0.1. The launcher downloads that last file from the author's release, takes the same `node.exe` from it
and checks the SHA-256 of the result (`assemble_radio` in [packages.rs](../../src-tauri/src/community/packages.rs)). A new build has
another SHA-256, so the ones fixed in those two files have to be changed with it.

Node.js is not changed. Its licence and notices are in
[NODE-LICENSE.txt](source/installer/third-party/NODE-LICENSE.txt) and its source is at
https://github.com/nodejs/node/tree/v26.15.0.
