# Mod menu

VIctory Suspect's launcher brings [Bogdy Menu](https://git.victorybogdy.com/victory-bogdy/bogdy-menu) 1.0.0 by ByBogdy
(MIT), based on Kerosene by ACDevkit (MIT), with ViceHook by Ethan Aldrich (MIT).

`suspect.patch` is all that is changed. The menu picks its keys by the name of the program it runs in, and it did not know
`victory-suspect.exe`, so it would have used keys that clash with the engine's (F7, F8, F9, F5 and F6). With the patch it uses
the same ones as under VIctory-AMD: F2, F3, F4, F11, F12 and Home. The version says `1.0.0-suspect`.
Without `ViceHook.dll` (an antivirus may take it away) the original ends the game while it is unloaded; with the patch it is just
not loaded.

`scripts/build-menu.ps1 -Source <clone of the menu> -ViceHook <ViceHook.dll>` builds it with Visual Studio 2022 or its Build
Tools. `ViceHook.dll` is the one in the menu's own release; the script checks its SHA-256. The result goes to `dist\menu`, where
`scripts/build-launcher.ps1` takes it from.

## Discord activity in 1.2.0

The bundled F2 menu includes the SUSPECT presence adapter. Its source is already
in this tree. Use the complete source directory to reproduce the shipped menu.
The original patch only documents the earlier changes. See
[the adapter notes](source/SUSPECT-DISCORD.txt) for the privacy and sampling rules.
