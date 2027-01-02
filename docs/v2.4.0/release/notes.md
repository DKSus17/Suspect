## v2.4.0 · Beer RR on cards with less memory

An update over [2.3.0](https://github.com/DKSus17/Suspect/releases/tag/v2.3.0). It has everything of that version, and what follows. The changes pass their automatic tests. What has a ✔ we have also seen or measured in the game, on a Ryzen 5 5600X with an RTX 3070 with 8 GB. The rest is done, but still has to be seen in play: if something looks wrong, tell us.

### Beer RR (Raw Reflections)

- **Cards with 8 and 10 GB** — Beer RR stayed off on them, even with the option on. To save memory, many of the game's textures share the same space there, and Beer RR cannot use a texture that shares. The ones it needs now have memory of their own, up to 384 MB. The others go on sharing. ✔ On our RTX 3070 with 8 GB it runs along the whole test route, by day and at night, with 178 MB for its textures. The engine uses about 140 MB more of the card's memory than 2.3.0 (6.6 GB against 6.5). In nine still views of that route (the sea, wet ground by day and at night, puddles in the rain) the picture is right, and the puddles show the lit windows more clearly.
- **Cards with 12 and 16 GB** — They start without sharing, but the engine turns it on when memory runs short. Beer RR could then stop working in the middle of a game. It now keeps its textures there too.
- **You may see it without having turned it on** — The **PS5 Pro** and **High-End PC** presets have Beer RR on, and so does **Best picture** on cards with 10 GB. With 8 or 10 GB the engine left it off until now. If you do not like how it looks or the game stutters, turn it off in **F10 → NVIDIA and upscaling** and restart.
- **Cards with 6 GB** — It stays off by itself.
- **Frames without it** — Beer RR could drop out for a frame while the game was busy. That should happen less.

**F10 → Running now** says whether Beer RR is really running and, if not, why. At very large render sizes it can stay off: choose a lower DLSS mode.

### Frame rate

- **Processors with 6 cores and 12 threads** ✔ — The picture is now recorded with six threads, not five. On a Ryzen 5 5600X with an RTX 3070 with 8 GB, at 1080p with DLSS Balanced and ray tracing on, our test route gave 27.5 FPS with this engine and 25.5 with that of 2.3.0, and the slowest frame in a hundred went from 68 to 53 ms. It is one run of each. Beer RR was running in this one; in 2.3.0 it could not. Frame generation was off. Processors with fewer than 12 threads and those with P and E cores stay as they were. `SUSPECT_SUBRENDER_WORKERS=5` goes back.

### Frame generation

- **Auto uses the engine's own generator** — Where **Auto** used AMD FSR, as on RTX 20 and 30, it now uses MVFG, the engine's own. FSR stopped at 2x; a saved 3x to 6x now takes effect, except with VSync at 60 Hz or below. If you chose AMD FSR by name, you keep it. To go back, choose it as the frame generator (`SUSPECT_FRAME_GENERATOR=fsr`).
- **It waits for the finished picture** — The generated picture could be made while the card was still drawing the real one or the icons over it, so it could show parts of an earlier frame. It now waits.
- **After a cut** — No generated picture is shown when the camera jumps to another place and the earlier frame is of no use.
- These two changes do not affect NVIDIA's generation through Streamline, the usual one on RTX 40 and 50, or XeSS.
- **The camera** — FSR and DLSS were told that the camera never moves. They now get the one the frame was drawn with.
- **Auto (VRR) on 60 Hz screens** — It turned frame generation off there. It now leaves your multiplier as it is. With frame generation on, it does not limit the FPS there.
- **Memory** — If you turn NVIDIA's frame generation off while you play, the card gets its memory back.
- **MVFG's picture** — Changes for fewer specks beside painted lines, and for the ground, the shadow and the lines under a fast car. It is not solved: on our RTX 3070, the generated pictures still trail beside the car when you drive fast, more the faster it goes. If it bothers you, choose AMD FSR as the frame generator or turn frame generation off.
- **The car's shadow with AMD FSR** — It stays under the car.

### Crashes

These are faults of the game's own code that other projects found. We have not met each of them in play ourselves.

- **The start** — It could end at "Game Init".
- **Very full scenes** — The game keeps a list of the objects it sees and never checked whether it was full. What does not fit is now left out of that frame.
- **Leaving a long pause** — A vehicle could note its position hundreds of times during the pause, and the game closed on coming back.
- **Missions** — A script that asked for an object that is gone closed the game. It now goes on. If the mission is stuck afterwards, load an earlier save.
- **Waits in missions** — Without a frame-rate limit, the game's scripts were told that it runs at 1,000 FPS, and one that counts its waits in frames could leave you standing for a long time. They are now told 60. A limit you set is told as it is. `SUSPECT_SCRIPT_RATE=0` goes back.
- **Interiors, people and menus** — Three more places where the game used something that was not there.
- **The title screen** — The guard against that crash covers one more place.
- **Many jobs at once** — The game lost count of the ones it was waiting for.
- **Closing after a crash** — The game could stay open without doing anything. It now closes once its report is written, after 15 seconds at most.
- **The engine's own** — Four faults of threads and memory, which could close the game or hold it up, are corrected.

### Picture

- **Dark squares in sunlight** — Two of the game's shaders are corrected.
- **Glass under water** — It shows what is behind it, instead of black.
- **Reflections** — Objects in ray-traced reflections no longer flash another colour.
- **Textures when memory runs short** — One that does not fit is left empty, and the game goes on.

### Controls

- **PlayStation controllers** — A rumble that was lost on the way is sent again, and so is the order to stop it.
- **Worn sticks** — A stick that does not rest in the centre no longer makes the game think you are using the controller.

### When you update

- **You keep your shaders and your saved games.** ✔ With the shaders of 2.3.0 on our PC, this engine made 2 of 19,325 again, and 2 of 88,668 pipelines.
- Update the launcher and the engine.

### Not confirmed

- **The crash fixes**: they pass their tests, but a crash that does not come back is hard to prove. If the game closes, send us the ZIP of **Diagnostics**.
- **The generated pictures**: the wait for the finished picture, the cut, the camera and the car's shadow with AMD FSR still have to be seen in the game. MVFG at 3x to 6x has not been tested.
- **Waits in missions**: we have not seen in the game that it was the cause of the long waits.
- **The frame rate**: it is one run of each engine on one PC. Other processors with 6 cores and 12 threads can gain more or less.
- **Beer RR on 10, 12 and 16 GB cards**: we only have an RTX 3070 with 8 GB. Tell us what F10 says under **Running now**, and how water, glass and wet ground look.
- **To go back**: open **Settings → All options → Variables for testing** in the launcher, add `SUSPECT_RR_RAW_SHARED_POOL` with the value `0` and restart the game.
- **6 GB**: a player told us that Beer RR runs well on their RTX 3060 with 6 GB. If you want to try it, use the variable `SUSPECT_ALIAS_SHARE` with the value `0`. No texture shares memory then, so the game uses much more of it and can stutter. Remove it if that happens.
- What was not confirmed in [2.3.0](https://github.com/DKSus17/Suspect/blob/v2.3.0/docs/v2.3.0/release/notes.md#not-confirmed) is still so: frame generation on RTX 40 and 50, 3x with NVIDIA's generation on an RTX 30, borderless on ultrawide screens, import with real folders, and Linux.

### Install

Make a copy in **Library → Saved games**. Update the launcher first, then use **Library → Versions** to install the **v2.4.0** engine and check that it says **In use**. Keep your AppData folder: it has your saves, your settings and your shaders. To install by hand, put `VIctory-Suspect-Engine-2.4.0.zip` beside the new launcher, without extracting it. To go back, press **Use** on the version you had. The steps are in `README.txt`.

[Fluxer](https://fluxer.gg/yH120KAu)

### Credits

This version has work and ideas of other free projects. Thank you to everybody in them. All are GPL-3.0-or-later unless it says otherwise.

New in 2.4.0:

- **[Darner](https://radicle.network/nodes/oak.radicle.garden/rad:z3ULDktgDAGeQZNxJa1e6gfoNzFzt)**, by trustno1-coder — In frame generation: the wait for the finished picture, no generated picture after a cut, and the memory given back. The start that ended at "Game Init", and the scripts that ask for something that is gone.
- **[PengVIn](https://seed.radicle.garden/z2K8fticzSEZb5PF9YDFk2GHY3V3b)**, by PengVIn — The long pause, the jobs, the interiors, the people and the menus. The interiors come there from **mythical-larp** and **VIne-xmem**. Also the idea of checking that a generated picture uses the data of its own frame.
- **[LarpCity](https://git.larpcity.xyz/larpcity/larp)**, by gamingwithhomie, with vanya890, Nicolas Ferreira and Tang000010 — The controllers, the reflections that flashed and the textures when memory runs short. After work and ideas of Fuad (Battlemage Unified), saurabhbhoir456, ZakME and ZerefDragnee1l.
- **VODKA**, by skuzadev and its contributors — The very full scenes, by grosterr and sanleesam.
- **[Clancy](https://github.com/ka1qux/clancy-larp)**, by ka1qux — Entries of the game without a type.
- **[Mandy](https://git.leonida.now/leonida/mandy)**, by OreoFR — Three faults of threads and memory, after work of skuzadev, twinsticks and Tequila.
- **[DropItLikeItsHot](https://github.com/RicerBoy/DropItLikeItsHot)**, by ParkerMcI — The game that closes after a crash.
- **[larp-more-better](https://github.com/larp-more-better/larp-more-better)** — Beer RR reads the right pictures, by ntsthay, brought by LaciaMemeFrame (855), less searching for free places, by black-reaper000 (678), and MVFG under Wine, by voiceovarian1-max (df51fb4).
- **[Kelvaroq-Resurrectum](https://git.gtahub.st/Resurrectum/Kelvaroq-Resurrectum)** and **[Coroq](https://git.gtahub.st/InternalEXE/coroq)**, by their contributors — The glass under water. From Coroq, also the FPS that the scripts are told.
- **[Whiskey](https://github.com/nerofrizzy/Whiskey)**, by frizzynero, and **[NEAT](https://github.com/clemthohere/NEAT-Xbox-compatibility-layer)**, by clemthohere — The dark squares in sunlight.

From 2.3.0:

- **[Tequila](https://github.com/recompdev/tequila)**, by recompdev — The split lighting, the start that stands still, the texture sharpness, the parachute guard and part of frame generation above 2x.
- **Coroq 1.5.1**, a fork of Kelvaroq by the Kelvaroq contributors — The motion for frame generation on RTX 40 and 50, the lights under DLSS 5, the late frame data, Sticky Keys, the memory that is asked for again and three fixes of the launcher.
- **[Polka](https://github.com/tomk134/polka)**, by tomk134 — The guard for the crash on the title screen and the progress bar that goes by the work.
- **larp-more-better** and its contributors — The engine ours is based on. From its pull requests: voiceovarian1-max and mattebad (779), brunofgmag (766 and 769), duykamke (822), davemathews12 (791, 792 and 796) and Amelo32, who found the cause of the frame pacing fault.
- **VODKA** — The split lighting, with the work of @uttogg and recompdev, and the rule for the Reflex sleep.
- **[VISE 0.9.5](https://github.com/letilav0/VISE)**, by letilav0 (MIT) — The mod menu, with our name and colours.

The work of earlier versions keeps its credits: Fidelity by 808squigg, larp-frontier by CuddlyBlanket, Jaxe, larp-huang, RenoDX and openNR by clshortfuse, and VI-Ultrawide by outcome.

GPL-3.0-or-later · VISE 0.9.5 by letilav0 (MIT) · All the credits are in [NOTICE.md](https://github.com/DKSus17/Suspect/blob/v2.4.0/engine/NOTICE.md)
