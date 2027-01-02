**Windows v3.3.1** · [Setup](docs/v3.3.1/release/README.txt) · [Changes](docs/v3.3.1/release/notes.md) · [Español](docs/v3.3.1/release/notas.md)

## v3.3.1

Suspect Classic is the same file as in 3.2.1, and its results are below. One PC: Windows 11, a Ryzen 5 5600X and an RTX 3070 with 8 GB, with a 16:9 screen.

| What | Result |
| --- | --- |
| Suspect Native: first start on an installation of 3.3.0, with its shaders already made | 658 of 115,063 made, in 62 seconds. The next start made none. In a copy of that installation in another folder it took 5 minutes, because Windows keeps part of it by folder |
| Suspect Native in the game | 14 runs with VIrage 1.1.2, Series S at 1080p with DLSS Quality, in the city, over the water and at night in fog: it did not close, and its log has no errors |
| Suspect Native: frame rate against 3.3.0 | The same: 34.8 FPS on average with both, and a 1% low of 25.8 against 24.5, which is within what two equal runs differ by. City route, no frame generation, no Resizable BAR, four runs of each in turns, on two new copies of the same installation. One more run of 3.3.0 does not count: it made a shader in the middle of the test. Before that, with an installation of 3.3.0 that had been in use for longer than that of 3.3.1, six runs of each gave 35.4 FPS with 3.3.0 and 34.8 with 3.3.1 |
| Suspect Native: the stops with see-through objects | None in those 14 runs. With 3.3.0, 3 in 24 runs, of 657, 1006 and 1033 ms. The runs are too few to prove it: with 3 in 24, none in 14 comes by chance 15% of the times. What does is that the shader of the 657 ms is among the 658 that 3.3.1 makes before play. Both versions waited 4.1 to 4.6 seconds in some starts, 12 seconds after opening, for one shader that was already on disk |
| Launcher: installing, updating from 3.3.0 and going back to it | With its commands and made-up data: it ends well, launcher 3.3.1 keeps the earlier Suspect Native, and saved games and settings stay as they were. From its window, **Go back to v3.3.0** and then **Update** put each version in place, from what was kept and with no download |
| Launcher: **Recommended for your PC** and **Saved games of other launchers**, from its window | The changes are shown, applied and undone, and the settings end as they were. A made-up saved game is copied, and the one of the other launcher stays as it was |
| Launcher: **Share these settings**, from its window | Not tried from the window. Its automatic tests pass |
| A saved game of another launcher, loaded in the game | Not tried |
| Automatic tests of the launcher | 667 pass, 0 fail, 17 not run |
| Automatic tests of Suspect Native | Its main part: 1608 pass, 0 fail, 75 not run |
| Launcher: the button that updates both | It cannot be tried with published versions until the next one |
| Radeon, Intel, RTX 40 and 50 | Not tried: we have none of them |
| Linux | Not tried |

## v3.3.0

Suspect Classic is the same file as in 3.2.1, and its results are below. One PC: Windows 11, a Ryzen 5 5600X and an RTX 3070 with 8 GB, with a 16:9 screen. The frame rates are of this PC only.

| What | Result |
| --- | --- |
| Suspect Native: first start on an installation of 3.2.2, with its shaders already made | 401 of 114,401 made again, in 4 minutes. The next start made none |
| Suspect Native: **Prepare shaders now** | The command the launcher uses ends well, and no game opens. Not tried with the button |
| Suspect Native: frame rate against 3.2.2 | 34.5 FPS against 34.0 on average, 1% low of 23.2 against 19.8, and 3 frames of more than 50 ms against 19 over all runs. City route of VIrage 1.1.2, Series S at 1080p with DLSS Quality, no frame generation, no Resizable BAR, three runs of each in turns. One more run of 3.3.0 does not count: it made a shader in the middle of the test |
| Suspect Native: VIrage 1.1.2 | The Series S quick test, run by the launcher's code, ends and is valid: 34.7 FPS, one run. Not started from the window |
| The corrections of the picture, seen in the game | Seen: the shadows beside a spotlight, the thin cables, and the FPS panel without frame generation. The others have automatic tests only |
| Launcher: the page of the keys, from its window | Not tried from the window. Its automatic tests pass |
| Automatic tests of the launcher | 659 pass, 0 fail, 17 not run |
| Automatic tests of Suspect Native | Its main part: 1597 pass, 0 fail, 75 not run |
| Radeon, Intel, RTX 40 and 50 | Not tried: we have none of them |
| Linux | Not tried in the game or on Linux. The part of the launcher for Linux alone was only read and is not built yet. Its other automatic tests, on Windows: 293 pass, 0 fail, 2 not run |

## v3.2.2
Suspect Classic is the same file as in 3.2.1, and its results are below. One PC: Windows 11, a Ryzen 5 5600X and an RTX 3070 with 8 GB.

| What | Result |
| --- | --- |
| Suspect Native on Radeon cards: that it starts | Not tried: we have no Radeon |
| Suspect Native in the game, on our RTX 3070 | Not repeated. The code that changes is for Radeon cards only |
| Automatic tests of the launcher | 638 pass, 0 fail, 16 not run |
| Automatic tests of Suspect Native's renderer | 782 pass, 0 fail, 53 are not run by themselves. We left out the one that already failed in 3.2.1: nothing in it changes. The tests of the rest of Suspect Native were not repeated |

## v3.2.1

One PC: Windows 11, a Ryzen 5 5600X and an RTX 3070 with 8 GB, with a 16:9 screen, December 30, 2026. The frame rates are of this PC only.

| What | Result |
| --- | --- |
| Both engines: first start on an installation of 3.2.0, with its shaders already made | Neither engine made them again |
| Both engines: VIrage 1.0.1 quick test, Series S, from the launcher's window | Completed and validated. Both looked right and closed with no errors. 18.8 FPS with Suspect Native and 21.0 with Suspect Classic, one run of each, with VIrage's own settings. One of them, `disable_dof`, slows Suspect Native down |
| Suspect Native: the seven passes of PortWatch, Series S, from the launcher's window | Completed and validated. From 29.5 to 41.9 FPS, by pass |
| Suspect Native: frame rate against 3.2.0, at 1080p with DLSS Quality | 31.7 FPS with 3.2.1 and 31.6 with 3.2.0. 1% low: 20.3 and 19.7. One run of each, same conditions, with VIrage 1.0.0 and `disable_dof` off |
| Suspect Native on an Arc B580, in a test build of 3.2.1 | 14 minutes of play with the whole screen lit, by the tester's account and log. It closed with no problems |
| MVFG under the player's car | Our tests with saved pictures get it right. Not seen while driving in the game |
| Automatic tests of the launcher | 638 pass, 0 fail, 16 not run |
| Automatic tests of Suspect Native | 1,501 pass, 1 fails, 68 are not run by themselves. The one that fails is the one of 3.2.0: it only compares a small shader's file with what its source gives today, and they are not the same byte for byte |
| The changes for Radeon, on Windows and on Linux | Not confirmed in the game |
| VIrage 1.0.1: PortWatch with Suspect Classic, and on Series X | Not tried |
| Linux, on our PC | Not tried |

## v3.2.0

Suspect Classic is the same file as in 3.1.0, and its results are below. One PC: Windows 11, a Ryzen 5 5600X and an RTX 3070 with 8 GB, with a 16:9 screen.

| What | Result |
| --- | --- |
| Suspect Native: first start over 3.1.1 | The game opened in about two minutes, went through the whole VIrage route and closed with no errors. One run, with 3.1.1's shaders already made |
| Suspect Native: VIrage at 4K with DLSS Quality | 20.5 FPS with 3.2.0 and 19.8 with 3.1.1. 1% low: 9.6 and 10.2. Stutters a minute: 1.4 and 0.5. One run of each, same conditions |
| Suspect Native: frame generation with MVFG, FSR and XeSS in the game | At 1920x1080, in short tests: FSR and XeSS at 2x, and MVFG at 2x, 3x and 4x. With DLSS chosen, FSR took its place. No errors when it is turned on, off or changed while playing |
| Suspect Native: the HUD at 3840x2160 and the car's shadow with FSR frame generation | FSR at 2x ran with no errors. Whether the HUD stands still and the shadow of a moving car holds together is not confirmed |
| Launcher: several mods at once, 7z and rar, from its window | Not tried from its window, only by the automatic tests |
| Launcher: a start from Steam or from a shortcut with shaders to make | Not tried from Steam, only by the automatic tests |
| Automatic tests of the launcher | 635 pass, 0 fail, 16 not run |
| Automatic tests of Suspect Native | 1,471 pass, 1 fails, 68 are not run by themselves. The one that fails only compares a small shader's file with what its source gives today, and they are not the same byte for byte |
| Suspect Native: blue dots in fog on an RX 9070 XT, in a private test build with this fix | Gone, by the tester's account. The same tester saw light flicker on the glass of some cars, and shadows under cars that sometimes disappear |
| Suspect Native: breaking glass on RTX 50, in the same private build | Two RTX 5080, about 20 minutes each, with no errors in their logs. One tester says a car's windshield looks odd |
| RTX 40, other AMD cards, Intel cards, an MFG Unlocker on RTX 20 and 30, the new options for controllers | Not tried |
| Suspect Native: the fields of view for third person and for first person in vehicles, the phone's photos, the trunk's new key, an `xinput1_4.dll` beside the program, and Ctrl+F12 | Not tried |
| Linux | Not tried |

## v3.1.1

Suspect Classic is the same file as in 3.1.0, and its results are below. One PC: Windows 11, a Ryzen 5 5600X and an RTX 3070 with 8 GB, with a 16:9 screen.

| What | Result |
| --- | --- |
| Suspect Native: ray-traced sun shadows on high, two places by day | 3.1.0 shows the rows of squares, the fix does not. Same places, same settings |
| Suspect Native: HUD, menus and map at 2560x1080 and 3840x1080, on a 16:9 screen with black bars | The pause menu and the map reach both sides. At 3840x1080 the HUD's money lies at the right end. The strip behind the map's tabs does not reach the sides. The minimap and the marks in the world were not seen |
| Suspect Native: the map's cursor and the menus' pointer with a wide resolution | The map's cursor starts in the middle of the picture, on the player. Not tried with a mouse |
| Suspect Native: first start over 3.1.0 and over 3.0.1 | Both ended with no errors |
| Suspect Native: VIrage at 4K with DLSS Quality | 20.1 FPS in one run; 3.1.0 had 19.5 and 19.9 in the same conditions. Not lower; one run does not show a gain |
| Launcher: Suspect Native updated from 3.1.0 and from 3.0.1, and back to 3.0.1 | Saved games and settings made for the test stayed the same. The launcher updating itself was not tried |
| Launcher: the ZIP of Diagnostics and the problems in the last log, with Suspect Native | Only the automatic tests; not tried from its window |
| Automatic tests of the launcher | 620 pass, 0 fail, 16 are not run by themselves |
| Automatic tests of Suspect Native | 1,075 pass, 9 fail, 56 are not run by themselves. Eight are the ones of 3.1.0; the ninth failed with all of them at once and passes by itself, three times of three |
| A real ultrawide screen | Not tried |
| The blue dots on a Radeon RX 9000 | Not tried |
| The error at the start "no low addresses are to be had", on a PC that had it | Not tried |
| Linux | Not tried |

## v3.1.0

One PC: Windows 11, a Ryzen 5 5600X and an RTX 3070 with 8 GB, December 28, 2026. The frame rates below are of this PC only.

| What | Result |
| --- | --- |
| VIrage quick test, Series S, Suspect Classic, from the launcher's window | Completed and validated |
| VIrage quick test, Series S, Suspect Native, from the launcher's window | Completed and validated |
| First test of Classic with no VIrage cache | The player's cache was copied (4.4 GB, 15 s), the test ended and was validated |
| VIrage quick test, Series X, both engines, on a 1080p screen | Ends, not validated. Not tried on a 4K screen |
| VIrage seven passes (PortWatch), Series S, each engine, from the launcher's window | Completed and validated |
| VIrage seven passes (PortWatch), Series X, each engine, on a 1080p screen | Ends, not validated |
| VIrage Reference test (seven passes), Series S, Suspect Classic | Completed, profile validated; VIrage's seal NON-COMPLIANT only because frame generation could not be checked |
| VIrage Reference test, Suspect Native | Not tried |
| The published Suspect Classic 3.1.0 ZIP | Its program is the one tested here. Of 83,513 shaders, players keep all those already prepared but one |
| Clean install, update from 3.0.1 and going back, with test data | Saved games, settings, mods and screenshots stay the same. The download from GitHub was not tried before publishing |
| Automatic tests of the launcher | 617 pass, none fail, 16 are not run by themselves |
| Automatic tests of Suspect Classic | 7,006 pass, 2 fail, 234 are not run by themselves. One failed in 3.0.1 too; the other fails now and then, on code that has not changed since 3.0.0 |
| Automatic tests of Suspect Native | 1,062 pass, 8 fail, 56 are not run by themselves. Six failed in 3.0.1 too; two expected an older size and pass with it |
| Shaders for Radeon and NVIDIA cards, Suspect Classic, a sample of 2,117 against the published engine | All the same with the default settings. No Radeon was at hand |
| Frame generation, Suspect Classic, 1080p, DLSS quality, ray tracing, Series X | MVFG 2x: 59 to 61 pictures a second from about 30, 43 ms at its first start. FSR 2x: 60 to 61, 751 ms at its first start. A slow camera; the game's HUD was not looked at |
| Frame generation, Suspect Native, FSR 2x, 1080p | 65 to 70 pictures a second from about 33. Small remains under a moving car |
| Frame generation, Suspect Native, FSR 2x, 4K with 8 GB | Lowers the frame rate a lot. Not advised |
| Suspect Boost, with test programs | Closed and opened again only what was ticked. Not tried in a real game session |
| Linux | Not tried |

### Frame rate, against the version before

VIrage's seven reference passes, Series X, 3840x2160 on a 1080p screen, DLSS Quality, ray tracing, no frame generation. Two sessions per version, one after another, with the shaders already prepared.

| | Before | 3.1.0 |
| --- | --- | --- |
| Suspect Native (before: 3.0.1), average | 15.98 and 16.49 FPS | 19.88 and 19.51 FPS |
| Suspect Native, 1 % low | 5.54 and 6.93 FPS | 7.92 and 7.33 FPS |
| Suspect Classic (before: 3.0.0), average | 18.81 and 18.73 FPS | 18.99 and 19.10 FPS |
| Suspect Classic, 1 % low | 3.26 and 2.83 FPS | 2.56 and 3.61 FPS |

- **Suspect Native**: 21 % more on average, with the default settings of each version. They are not the same: on an RTX 20 or 30, 3.1.0 uses DLSS model K at Quality where 3.0.1 used M, and on a card with 8 GB at 3840x2160 it reads surfaces one level less fine. How much comes from each was not measured. Other cards may gain less, and at 1080p a build from earlier that day was level with 3.0.1.
- **Suspect Classic**: no conclusion. Three of its four sessions, both of 3.0.0 and one of 3.1.0, were not valid: the game paused too long loading the city at 150 or 220 km/h. The averages are level.

### Suspect Native: pauses on the way back

The first pass over five zones, on a cache that had already been through them; three starts before the change and four after it.

| | Before | After |
| --- | --- | --- |
| Frames over 100 ms, per start | 4 / 3 / 4 | 0 / 0 / 0 / 0 |
| Longest frame | 307 to 782 ms | 48 to 84 ms |
| 1 % low | 19.4 to 21.1 FPS | 23.7 to 26.1 FPS |
| Average | 35.15 FPS | 35.20 FPS |

It takes about 160 MB more memory. Places the game has not been through before may still pause.

### Suspect Classic: driving very fast, 3.0.0 and 3.1.0

The fast-drive passes of VIrage's reference track, Series S, VIrage loaded as a mod in both (3.0.0 has no exclusive mode), prepared cache, one session per version. FPS / 1 % low / frames over 50 ms:

| Pass | Classic 3.0.0 | Classic 3.1.0 |
| --- | --- | --- |
| 150 km/h | 27.40 / 6.4 / 275 | 26.76 / 6.1 / 300 |
| 220 km/h | 28.11 / 7.4 / 196 (VIrage marked this run invalid: a streaming pause too long) | 27.99 / 7.5 / 194 |

## v3.0.1

Suspect Classic is the same file as in 3.0.0, and its results are below. The automatic tests of the launcher pass: 565, with no failure. Another 10 are not run by themselves. No frame rate was measured.

These were done in the game on December 27, 2026, on our one PC: Windows 11, a Ryzen 5 5600X and an RTX 3070 with 8 GB.

| What | Result |
| --- | --- |
| Suspect Native: update from 3.0.0 | From the launcher's window. The game was not prepared again, the 3,365 textures of earlier runs were used, and what had been chosen was kept. |
| Saved games from Classic to Native, and from Native to Classic | A game well into the story, both ways. The files were byte for byte the same after the copy, and each engine loaded it at the same point. |
| The character's skin in that saved game | Not drawn, in either engine. Suspect Native 3.0.0 does the same with it, without mods, without add-ons and with Ray Reconstruction off. The cause is not known. A new game, with Lucia, was drawn whole. |
| Copies of Native's saved games | One was made after each session. |
| Add-ons with Suspect Native | With the switch on, the game asked for Ultimate Edition and was told that it is owned. With it off, that it is not. Whether its content shows was not checked. |
| A mod from a ZIP | Added in the launcher and loaded by Suspect Native. |
| Discord with Suspect Native | Discord took the game's name, the engine and the picture. |
| Vibration of Xbox controllers | Checked against the game's own program, with a test. Nobody has tried it with the controller in the hand. |

## v3.0.0

No frame rate was measured for 3.0.0, with either engine. The numbers of [v2.4.0](#v240) below are of that engine, which Suspect Classic 3.0.0 is, with two memory fixes and its new name. They were not taken again.

The automatic tests of the launcher pass: 506, with no failure. Another 14 are not run by themselves. Of the engine we ran the tests of its graphics part, where the two memory fixes are, on the card of the PC below: 2,986 pass one at a time, with no failure, and another 166 are not run by themselves. Run all together, one to three of them fail because they get in each other's way; they pass alone. The engine's other tests were not run again.

**These are not tests of the final files.** All of this section is of December 26, 2026, with builds that are no longer the ones to be published, and Suspect Native was still the project it comes from, without our changes. It has to be repeated with the final ones.

We have one PC: Windows 11, a Ryzen 5 5600X and an RTX 3070 with 8 GB.

| What | Result |
| --- | --- |
| Suspect Classic 3.0.0: start, play and save | Started from the launcher's window and closed, with exit code 0 and the session recorded as clean. The saved games were byte for byte the same afterwards. Nobody has played on or saved a game with it yet. |
| Suspect Native: download, first preparation and start | Installed from the file on the PC, not downloaded: nothing is published yet. The first preparation and the start worked. |
| Suspect Native: play, close, and the pipelines made afterwards | Started and closed several times, each with exit code 0. The compiling after the game closes began after the first session and we stopped it: nobody watched it to its end. Nobody has played on with it yet. |
| Changing engine, and **Switch to SUSPECT CLASSIC** after a failed start | Classic, Native, Classic and Native again in the window: each started, and the other engine could not be chosen while the game was open. The failed start was forced in a test folder, with a starter that ends at once: the message and the button came up, and the button changed to Classic. |
| Copy of Classic's saved games to Native, and loading one | Copied in a test folder with real saved games: 14 files, all the same as Classic's, which stayed as they were. Loading one in Native: not tried yet. |
| Update from 2.3.0: launcher, Classic's settings, saved games and shaders | Rehearsed with the 2.3.0 and 2.4.0 launchers and a test list: both take launcher 3.0.0, and leave the 3.0.0 engine to it. On this PC, launcher 3.0.0 over an installation with engine 2.2.1 kept the settings and the saved games, and Classic 3.0.0, tried on a copy of its shaders, made 2 shaders and 2 pipelines again, of 19,318 and 88,659. Not tried over the published release: there is none yet. |

Suspect Native's first preparation took about 12 minutes on that PC, measured once. Later starts are short: about 8 seconds on that PC once everything was compiled. The second start took about 13 minutes more, because we had stopped the background compiling after the first session.

## v2.4.0

The automatic tests of the engine and of both launchers pass: 7,798, with no failure. Another 248 are not run by themselves, because they need the game, a certain card or a file of the user. The engine's graphics tests were run on the card of the PC below, not on the software card of the automatic builds.

### This engine against that of 2.3.0

The two engines as they are released, one run of each, one after the other, on the PC below: at 1080p with DLSS Balanced, Ray Reconstruction and ray tracing on, frame generation off, warm shader cache, the player's own settings. Beer RR is on in those settings. One run differs from the next by about 1 FPS.

| Engine | Runs | Average | 1% low | 0.1% low | 95% of frames under | 99% under | Day | Fast flight | Night | Card's memory |
| --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| 2.3.0 | 1 | 25.5 FPS | 13.0 FPS | 8.4 FPS | 54.6 ms | 67.6 ms | 24.8 FPS | 29.7 FPS | 20.7 FPS | 6,501 MiB |
| 2.4.0 | 1 | 27.5 FPS | 17.8 FPS | 14.6 FPS | 48.5 ms | 53.0 ms | 27.9 FPS | 31.2 FPS | 22.2 FPS | 6,638 MiB |

Beer RR on the RTX 3070 with 8 GB: the engine of 2.3.0 leaves it off (`reason=alias_pool_shared`); that of 2.4.0 turns it on with 178 MiB of its own, of 384 at most, and it stays on along the route. Its glass layer was left out of 2,924 of 10,197 frames and its water layer out of 237. In nine still views (the sea, a beach by day, lamps at night, wet ground by day and at night, puddles in the rain) the picture is right, with no blocks or wrong light, and the puddles show the lit windows more clearly than in 2.3.0. It was not compared while the camera moves, and nobody has played with it.

Not seen in the game: the changes of frame generation, the crash fixes, the controllers, and the waits in missions.

### The shaders of 2.3.0

With the shaders that the 2.3.0 engine made on the PC below, `scripts\check-shader-reuse.ps1` found 19,325 shaders and translated 2 again, and made 2 new pipelines of 88,668. They are the shaders of our test route, not of a whole game.

### Recording threads on a processor of 6 cores and 12 threads

These numbers were taken on the 2.3.0 engine with this one change, in builds without PGO: their frame rates are lower than those of a released engine and are only compared with each other. The released engine of 2.4.0 is in the table above.

One PC with a Ryzen 5 5600X and an RTX 3070 with 8 GB, at 1080p with DLSS Balanced, Ray Reconstruction and ray tracing on, frame generation off, warm shader cache, the player's own settings. `scripts\measure-engine.py` flies its route by day, in fast flight and at night. A browser and chat programs were open.

| Engine | Runs | Average | 1% low | 0.1% low | 95% of frames under | 99% under | Day | Fast flight | Night |
| --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| 2.3.0, five threads | 4 | 24.9 FPS | 13.3 FPS | 9.3 FPS | 56.6 ms | 66.0 ms | 24.3 FPS | 29.3 FPS | 19.6 FPS |
| 2.3.0 with the change, six threads by default | 4 | 27.3 FPS | 16.4 FPS | 11.5 FPS | 49.5 ms | 54.7 ms | 27.2 FPS | 31.2 FPS | 22.1 FPS |

The runs were taken in turns (old, new, new, old, new, old, old, new). The card's memory is the same, about 6.5 GB for the engine, and so is the memory of the PC. The processor goes from 95% to 98% busy and the card from 78% to 82%.

Six, seven and eight threads, by `SUSPECT_SUBRENDER_WORKERS`, on the 2.3.0 engine:

| Threads | Runs | Average | 1% low | 0.1% low |
| --- | ---: | ---: | ---: | ---: |
| Six | 6 | 27.7 FPS | 17.1 FPS | 12.8 FPS |
| Seven | 2 | 28.5 FPS | 17.7 FPS | 13.1 FPS |
| Eight | 6 | 27.7 FPS | 16.0 FPS | 9.3 FPS |

The three are the same within what one run differs from the next (about 1 FPS), and six has the best lows. The picture with six threads was compared with five in ten still views (lamps and trees at night, dry and in the rain, sun shadows, a wet road by day, the sea) and is the same; with eight, in five of them. It was not compared while the camera moves. `SUSPECT_RR_RAW_DIRECT=1`, in the same ten views with six threads, two runs with and two without: no difference to see in the wet road or the sea, the same frame rate (25.8 FPS both) and the same memory of the card. It stays off.

These are numbers of one PC: they say nothing about a processor with P and E cores or one with fewer than 12 threads, which stay as they were.

## v2.3.0

The automatic tests of the engine and of both launchers pass: 7,756, with no failure. Another 245 are not run by themselves, because they need the game, a certain card or a file of the user.

### Lighting on processors with 8 cores or more

One PC with a Ryzen 5 5600X and an RTX 3070 with 8 GB, at 1080p with DLSS Quality, Ray Reconstruction and the Best picture preset, frame generation off. The camera stood still in one place of the map, by day and at night. This PC records with five threads: we also made it record with eight, as a PC of 8 cores does, with the lighting in parts and in one part.

| Start | 16:30 | 23:00 |
| --- | ---: | ---: |
| Five threads | 21.4 FPS | 20.2 FPS |
| Eight threads, lighting in parts | 24.8 FPS | 24.7 FPS |
| Eight threads, lighting in one part | 26.2 FPS | 25.9 FPS |

The picture is right in the three, and it flickers the same. These are single runs on a processor with 6 cores: they say nothing about the frame rate of one with 8.

### Upgrading

With the shaders of an earlier installation, the 2.3.0 engine makes 27 of 83,532 again.

## v2.0.1 startup checks

On an RTX 3070, a standalone test using the engine's graphics code requested Streamline 2× and loaded the NVIDIA libraries. Direct3D device initialization completed in two fresh processes, with the DLSS 5 Neural Rendering setting off and on. The test stops before presentation. It does not confirm in-game frame generation, model output or HDR on an RTX 5080.

The automated display tests cover aspect ratios up to 64:9. Physical extreme-width displays still need testing. Five control tests passed, including the End shortcut, held input and saved F10 settings.

### Upgrading from v2.0.0

A preliminary run on a partial cache needed one shader translation and one new pipeline. We prepared a fresh copy of the same cache with the official v2.0.0 executable and passed a copy of that warmed cache to the final v2.0.1 engine on the same PC and driver. All 83,532 pipeline entries were already warm. The engine skipped translation and added zero pipelines. This checks cache compatibility on a warm installation. It does not measure first-launch time.

## v2.0.0 PGO comparison

Profile-guided optimization (PGO) uses data from real gameplay. In an earlier 2.0.0 build we measured **27.1 FPS with PGO and 26.1 FPS without it**. One run per build on a Ryzen 5 5600X and RTX 3070 at 1080p with DLSS enabled and Frame Generation disabled. Results vary. The results below cover earlier releases.

![VIctory Suspect · Test sessions](docs/media/lab.svg)

[Home](README.md)  ·  [Guides](docs/README.md)  ·  [Releases](https://github.com/DKSus17/Suspect/releases)

# VIctory Suspect · Test results

[v1.2.0](#v120) / [v1.0.1 release notes](https://github.com/DKSus17/Suspect/releases/tag/v1.0.1) · [Changelog](CHANGELOG.md) · [Earlier tests](#earlier-tests)

## v1.2.0

### Engine download size compared with v1.1.0

| Windows engine path | Transfer | What is included |
| --- | ---: | --- |
| [v1.1.0 launcher](https://github.com/DKSus17/Suspect/blob/v1.1.0/launcher/src-tauri/engine-release.json) | 81,750,427 bytes | One complete engine ZIP |
| [v1.2.0 launcher](legacy/1.x/launcher/src-tauri/engine-release.json), fresh installation | **50,006,870 bytes** | 23,643,364 bytes of engine files plus 26,363,506 bytes of shared libraries |
| v1.2.0 launcher, five verified libraries available | **23,643,364 bytes** | Engine files only |
| v1.2.0 manual ZIP | 101,395,471 bytes | Engine and libraries together for local import |

The fresh installation transfers 31,743,557 fewer bytes of engine packages, a **38.8% reduction**. These figures exclude the launcher, update metadata, game data and NVIDIA downloads. They describe transfer size. The performance table below compares three engines and cannot establish an FPS change from v1.1.0.

### Focused checks against the v1.2.0 source

The upgrade review ran 28 distinct tests successfully, including a separate Windows-only direct-read test using a temporary file. The groups below are independent of the FPS comparison.

| Group | Passed | Coverage |
| --- | ---: | --- |
| Shader code | 11 | Sun shadow data, point sampling, light profiles, shadow masks, reflection defaults and valid triangle hits |
| Engine services | 15 | Direct storage retries, scheduling, cache accounting, controller centers and endpoints, mouse ownership, prompt styles, draw distance, sharpening and rain override |
| Game settings | 2 | Existing rain override and 120 FPS option |
| **Total** | **28** | **All selected checks passed** |

These tests check code and defaults. They do not measure screen flicker, ghosting or an FPS change from v1.1.0. See the [complete upgrade guide](docs/UPGRADE-1.2.0.md) for affected settings and hardware.

### Windows checks

**Windows startup and feature checks.** The release executable reached an active game scene on one Windows PC with a Ryzen 5 5600X, GeForce RTX 3070 8 GB and 16 GB of DDR4 RAM. The first launch prepared shaders and pipelines. We excluded it from performance measurements.

| Check | Evidence | Limit |
| --- | --- | --- |
| Display and title | The window opened on the selected secondary BenQ display in SDR. The title reported Real FPS. | HDR and other monitor layouts were outside this check. |
| Image processing | The engine reported DLSS at 1920 × 1080 input and output, preset K, with RCAS sharpening at 0.20. Frame generation and ray tracing were off. | The logs confirm the active path. They do not measure perceived image quality. |
| Story mode menu | The loaded ViceHook DLL and SUSPECT Menu ASI matched the package by SHA-256, including the temporary ASI copy. | This verifies module loading. Menu actions still need interactive testing. |
| Discord | Rich Presence was disabled for the game run. A separate local simulation checked the connection signal and its release after disconnect. | No activity was posted to a live profile during this check. |
| Exit | The test requested a normal close after entering the world. The engine returned exit code 0. | The original test wrapper expected its own completion marker. We confirmed the normal close independently. |

The selected GPU and input test groups passed **843 tests**. Another **16 tests** in those groups were marked as ignored. This count excludes a nested test process. The checks include F9/F10 controls, keyboard and mouse handling, DLSS and the Discord ID parser.

We have no verified performance claim for FSR 4 INT8 from this run. [See the test plan](docs/ROADMAP.md) and [report your own results](https://github.com/DKSus17/Suspect/issues/new?template=04-benchmark.yml).

### Nine-interval comparison

We ran each engine once with a warm cache on the same PC with an AMD Ryzen 5 5600X (6 cores, 12 threads), an NVIDIA GeForce RTX 3070 with 8 GB of VRAM and 16 GB of DDR4-3200 RAM (2 × 8 GB). We used the same scene on a 1920 × 1080 SDR display with DLSS at native resolution, preset K, full texture detail, VSync off, frame generation off and mods disabled. We excluded loading and the first three gameplay intervals, then compared the next nine complete intervals of roughly five seconds each.

| Engine | Frames | Seconds | Real FPS ↑ | Large frame time swings ↓ | Frames over 65 ms ↓ |
| --- | ---: | ---: | ---: | ---: | ---: |
| **SUSPECT v1.2.0** | 1,190 | 45.807 | **25.98** | 24.70 ms | **4** |
| VODKA 0.8.1 | 1,167 | 46.013 | 25.36 | 32.60 ms | 12 |
| LMB 0.7.0 Experimental | 1,039 | 46.189 | 22.49 | **8.30 ms** | Unavailable |

- **Real FPS** equals the total frame count divided by total elapsed time. We used unrounded rates to compute SUSPECT’s lead of **2.43% over VODKA** and **15.49% over LMB**. LMB’s duration comes from the interval timestamps. The other engines reported elapsed microseconds.
- **Large frame time swings** measure consistency. For each interval, take the 95th percentile of the absolute differences in duration between consecutive frames. Report the median of the nine percentiles in milliseconds. Lower is steadier.
- **Frames over 65 ms** counts individual frames across all nine intervals. SUSPECT’s frame records showed 4 and VODKA’s hitch log showed 12, a **66.7% lower count** for SUSPECT. LMB lacked comparable individual frame records, so its count is unknown.

**Limits.** The amount of drawing work varied within the scene. The median draw counts sampled at the ends of the intervals were 6,567 for SUSPECT, 6,639 for VODKA and 7,443 for LMB. SUSPECT and VODKA used RCAS sharpening and LMB used CAS. The SUSPECT run had no browser, Discord or peripheral apps open. Discord and peripheral apps were present during the LMB run. A complete process list was unavailable for VODKA. One run per engine cannot establish how consistent these differences are across runs or PCs.

[Source bundle for v1.2.0](https://github.com/DKSus17/Suspect/releases/download/v1.2.0/VIctory-Suspect-v1.2.0-source.zip) · [Release files and notices](https://github.com/DKSus17/Suspect/releases/tag/v1.2.0)

## v1.0.1 · December 18, 2026

We recorded **one gameplay session per PC**. Rendered FPS excludes generated frames, including on the RTX 5080 with 2× frame generation enabled. The two systems used different settings and different stutter metrics.

| Measurement | RTX 3070 | RTX 5080 |
| :--- | :--- | :--- |
| CPU | Ryzen 5 5600X | Ryzen 7 9850X3D |
| Resolution | 1080p | 4K |
| DLSS | Quality | Balanced |
| Frame generation | Not recorded | 2× |
| FPS cap | Not recorded | 40 FPS |
| **Rendered FPS** | **26–30**, depending on scene complexity | **38** |
| Stutters | 20 per minute | One longer than 100 ms in 12 minutes |
| First-launch shader preparation | 8 minutes | 3 minutes |

![RTX 3070 stutters per minute, 47 in the first v1.0.1 beta and 20 in the release](docs/media/stutters.svg)

**RTX 3070.** The first v1.0.1 beta recorded 47 stutters per minute on this system and performed similarly to v1.0.0. The figure of 47 belongs to the beta. We did not run a controlled comparison against the published v1.0.0 build.

**RTX 5080.** The count covers only stalls longer than 100 ms. Shorter interruptions are outside that count. The 38 FPS reading measures rendered frames, so it cannot tell us the displayed frame rate.

### Limits and open questions

- Roads can still blur briefly when the CPU is the bottleneck. Loading the world can cause a pause of about one second.
- We have not tested Multi Frame Generation at 3× or higher.
- These sessions do not establish an FPS gain across systems. A repeatable comparison needs the same route, save and settings, with at least three runs per build.

## Earlier tests

These records cover earlier builds. The first internal engine and the later public v1.0.0 release both used the version string `1.0.0`. The tables identify them separately.

Unless noted otherwise, the December 17, 2026 test PC ran Windows 11 with an RTX 3070 (8 GB, driver 621.47), a Ryzen 5 5600X and 16 GB of RAM. Commit IDs refer to the original test builds.

### v1.0.0 · Public release · `df5c3e93`

All four sessions (21:08, 21:22, 21:28 and 21:42) exited cleanly and used the full 1920 × 1080 viewport. The first lasted 6.6 minutes with DLSS Quality, full textures and FPS mode. The table counts in-world time only.

| In-world metric | Beta 2 · 20:06 | v1.0.0 · 21:08 |
| --- | --- | --- |
| Rendered FPS | 26.8 | 27.5 |
| Frame time, median / P95 / P99 | 35.4 / 52.8 / 65.7 ms | 34.2 / 50.4 / 65.6 ms |
| Stalls over 500 ms | 2 | 1 during world entry |
| Stalls over 100 ms | 20 in 12.7 min | 16 in 6.3 min |

The routes differed and Beta 2 used textures one level lower. These runs cannot establish a performance improvement.

#### Texture streaming and memory

- Of 512,215 reads in 3.5 minutes, 135,334 (26%) took over 250 ms. The longest took 1.6 seconds. Most of the delay came from a queue of roughly 2,000 requests. On CPUs with up to 12 threads the engine uses two readers and two low-priority helpers.
- Only 0.9–1.5 GB of RAM remained free. The engine skipped 11,185 pipelines at startup. Most stalls over 100 ms in this run involved waiting for a pipeline.
- GPU utilization reached 93%. The game used an average of 10 of the 12 CPU threads.

**Reader threads.** One run per setting, same save and settings. Measurement began when the GPU came under load.

| Metric | 2 threads · 21:22 | 4 threads · 21:28 |
| --- | --- | --- |
| Reads taking over 250 ms | 21.3% of 280,958 | 18.9% of 229,404 |
| Longest read | 1.28 s | 1.88 s |
| Mean FPS across 5-second windows | 28.7 | 26.7 |
| Stalls over 100 ms | 6, including 5 shader waits | 3, no shader waits |
| Pipelines skipped at startup due to low RAM | 11,131 | 0 |

Route variation could explain the small change in late reads. Four readers remained experimental. At 21:42 the engine skipped 8,937 pipelines but recorded only two stalls over 100 ms and no shader waits. Startup memory pressure alone did not explain the stalls.

#### Storage profile

At 21:42 we profiled four readers for 5.5 minutes. Profiling affects FPS, so we excluded that run from FPS comparisons. The readers consumed 176 CPU seconds combined (13% of their available time), about 0.25 ms per read, mostly in zlib. During busy periods they spent 42% waiting for disk, 31% working and 25% waiting for requests. BCPack decompression accounted for less than 0.1%.

Random reads from previously unread locations on the game’s SATA SSD, summed across threads:

| Read size | 2 threads | 4 threads | 8 threads | 16 threads |
| --- | --- | --- | --- | --- |
| 34 KB, game average | 3,262/s | 4,003/s | 4,310/s | 4,276/s · 142 MB/s |
| 128 KB | 1,662/s | 1,674/s | 1,625/s | 1,642/s · 205 MB/s |
| 512 KB | 923/s | 957/s | 898/s | 913/s · 457 MB/s |
| 2 MB | 257/s | 262/s | 259/s | 262/s · 524 MB/s |

Windows caching made little difference. Small read volume saturated the drive. One 512 KB read took about as long as five 34 KB reads. During slow periods the game averaged 2,400–2,750 requests per second, in bursts of nearly 2,000.

#### Build and installation checks

| Check | Result |
| --- | --- |
| Engine | 1,112 graphics, 496 system and menu, 94 gameplay, 30 core and 74 application tests passed. One thread sampler test failed, as in the original build. The later fix was absent. |
| Launcher | 91 passed, 0 failed, 2 manual |
| Install over Beta 2 with the internal build present | All builds coexisted. NVIDIA files copied automatically in a temporary folder and on the test PC. |
| Shader preparation | 33 min on the beta, 12 min on the first v1.0.0 run with Beta 2 shaders trusted, 3 min 47 s on an unchanged repeat |

**Mod menu follow-up · December 18 at 20:14.** With a v1.0.1 beta candidate and the beta launcher, the hook loaded, F2 opened the menu in story mode and the session exited cleanly. The launcher supplies the menu.

### Beta 2 · `1.0.0-beta.2` · `9e458133`

One session at 20:06 lasted about 13 minutes at 1920 × 1080 in FPS mode. DLSS worked with Balanced and then Quality. The game exited cleanly. Black bars reduced the viewport to 1920 × 1049. Fast driving still caused blurry roads and stalls.

- Engine tests passed with no failures across graphics (1,106), system and menus (495), gameplay (94) and core (30). Launcher tests recorded 84 passes, 0 failures and 2 manual checks.
- We reviewed the F9 missing-upscaler warning with simulated data. Installing over a DLSS-enabled build copied NVIDIA files both in a temporary folder and on the test PC.
- The tester ZIP passed checksum verification and contained no NVIDIA files or personal data.

### Beta 1 · RTX 5070 Ti

On December 17 a tester ran six sessions and ten 60-second benchmarks on an RTX 5070 Ti (16 GB, driver 617.14), Ryzen 7 9800X3D and 32 GB of RAM. Settings included 2560 × 1440, DLSS Quality (1712 × 960), Ray Reconstruction, full textures and no frame generation. Lighting, reflections, particles and shadows exceeded console settings.

Values are **average rendered FPS (1% low)**. Most scenes had one pass without a fixed route. The differences between ray tracing modes fall within the uncertainty of those runs.

| Scene | RT Off | RT Lite | RT Full |
| --- | --- | --- | --- |
| City driving | 38.7 (21.9) | 37.6 (20.9) | 38.3 (20.6) |
| Downtown on foot | 42.7 (33.0) and 43.8 (22.2) | 45.5 (24.9) | 44.7 (25.2) |
| Firefight | 42.4 (20.6) | 39.7 (22.8) | 37.9 (22.5) |

- GPU utilization was 97–98% at about 170 W. CPU preparation took 3–4 ms per frame, indicating a GPU limit. The lowest RT setting still allocated 370–690 MB for tracing structures.
- A separate 2× DLSS Frame Generation check averaged 69.3 displayed FPS and 37.3 rendered FPS.
- All six sessions exited cleanly. World entry paused for 500–600 ms, with zero to three additional stalls over 100 ms per session. Peak VRAM use reached 11.1 of 15.2 GB.
- Black bars reduced the viewport to 2560 × 1410. We verified the v1.0.0 fix only at 1920 × 1080.

**Six additional passes, 20:38–20:55.** Full ray tracing, Ray Reconstruction off, same above-console settings. Each row represents one pass without a fixed route. GPU utilization reached 95–98%. All sessions exited cleanly.

| Scene | Rendering | FPS (1% low) | P99 | VRAM |
| --- | --- | --- | --- | --- |
| Firefight, distance, crowds and traffic at 150%, ultra shadows | Native DLAA | 28.5 (20.3) | 43.2 ms | 12.1 GB |
| Driving | Native | 30.2 (21.9) | 41.0 ms | 11.7 GB |
| Downtown on foot | Native | 32.8 (25.3) | 37.6 ms | 11.8 GB |
| Firefight | Native | 31.7 (22.1) | 38.8 ms | 11.8 GB |
| Downtown on foot | DLSS Ultra Quality (1968 × 1104) | 40.8 (27.3) | 32.6 ms | 10.1 GB |
| Driving | DLSS Ultra Quality (1968 × 1104) | 33.6 (19.6) | 41.0 ms | 11.0 GB |

### Beta 1 · RTX 3070 · `1.0.0-beta.1` · `04d25f66`

At 19:02 we played for about seven minutes at 1920 × 1080. DLSS failed to start, so the game scaled a blurry 1280 × 720 image. Beta 2 fixed this issue.

| City driving · 2.5 min | Internal 1.0.0 | Beta 1 |
| --- | --- | --- |
| Average FPS | 20.9 | 29.9 |
| Worst 5 seconds, FPS | 14.3 | 24.6 |
| Stutters | 276 | 3 |
| GPU time per frame | 38.9 ms | 32.2 ms |

The route and save differed. Beta 1 also used lower ray tracing, texture, distance and FPS mode settings. These results cannot isolate the effect of the engine changes.

- Engine tests passed with no failures across graphics (1,105), system and menus (494), gameplay (94) and core (30). Launcher tests recorded 84 passes, 0 failures and 2 manual checks.
- All three RTX 3070 memory tests passed with per-heap locking both off and on. The packaged profile check worked and exposed no local names or paths.
- Both engines installed side by side in a temporary directory with no missing files. The launcher report omitted the username and computer name.
- We reviewed F9 and F10 with simulated data in English and Spanish at 720p, 1080p, 1440p, 3440 × 1440 and a 4:3 aspect ratio.

#### Measurements outside the game

| Check | Result |
| --- | --- |
| Windows power throttling | Previously only the timer restriction was removed (4). Both were removed in this build (5). |
| Four threads allocating and releasing different memory types | 401–422 ns with the shared lock, 46–60 ns with per-heap locking, off by default |
| F9 overhead per frame | 0.4–0.6 ns hidden, 5.7–8.0 ns visible |
| F9 drawing on a dedicated thread, four updates per second | Compact 1.9 ms (0.76% of one thread), advanced 1.4 ms (0.57%), developer 1.8 ms (0.73%) |

The lock test deliberately maximized contention. Gameplay rarely produces that pattern. These checks did not measure overlay GPU cost, gameplay stutters, P99 frame time, long-session memory use or latency.

### Between the initial build and Beta 1

- Reflex 2 Frame Warp compiled and passed its tests, including GPU rotation calculations on the RTX 3070. In-game testing required the missing `nvngx_latewarp.dll`. The combination with DLSS Frame Generation remained untested and required the driver profile setting.
- `nvprofile --check` detected the configured profile for `victory-suspect.exe` and a missing profile for a control application without changing either. The launcher warning passed testing and visual review in English and Spanish. The initial engine could not report profile status, so no warning appeared.
- The same thread sampler test failed. The launcher recorded 79 passes, 0 failures and 2 manual checks.

### Initial internal 1.0.0

At 13:31 on December 17, the prologue ran at an average of 30.7 rendered FPS, dropping to 14–17 FPS while driving. Some objects flickered black. This single baseline session had no comparison run.

| Check | Result |
| --- | --- |
| Engine | One failure, `prof::tests::the_sampler_sees_a_thread_that_waits_and_one_that_runs`, also present in the original engine |
| Launcher | 77 passed, 0 failed, 2 required the test PC or a real log |
| DLSS Quality, DLSS Performance and DLAA | All produced correct images outside the game on the RTX 3070 |
| Ray Reconstruction | Available on this GPU. Rendering was not tested. |
| Reflex | The driver accepted On, On + Boost and Off |
| Streamline | Libraries loaded and signatures passed verification. The RTX 30 series reported DLSS Frame Generation unavailable, and the engine continued with driver Reflex. |
| FSR | Image test passed on the RTX 3070 |
| Hardware | Copy, memory, texture, barrier and queue checks passed, with three exclusions below |
| Interface | F10, F9 and shader preparation screens reviewed in English and Spanish |
| Packaged launcher | Opened with an empty folder and again with the engine installed. GPU, game and engine detection worked. |
| ZIP installation and packaging | No missing files. The executable matched its SHA-256 checksum. Packages excluded game files and NVIDIA libraries. Neither executable contained test PC paths. |

**Hardware test exclusions**

- `packaged_shadow_variant_for_blackwell_616_92` expected a different shader build. The tested shader matched the reference distribution byte for byte.
- `failed_publication_survives_preparation_and_live_shader_use` and `warp_preparation_keeps_drawn_history_without_opening_hardware` required a sample shader absent from the source.

### Gaps in the earlier test record

The archived tests left open questions about black object flicker, audio, controllers, long sessions, in-game DLAA, Reflex, FSR frame generation, extended DLSS frame generation, regional VRAM management and experimental graphics settings. Coverage did not include the public v1.0.0 build on the RTX 5070 Ti, RTX 20 or 40 series cards, GTX 16 series cards, dual-GPU laptops or HDR displays. The launcher downloaded the engine assigned to its version without checking for newer releases.
