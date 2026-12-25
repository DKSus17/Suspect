# NOTICE

VIctory Suspect's engine is free software under the GNU General Public License, version 3 or later (`LICENSE`).

## What it is based on

This is a modified version of **larp-more-better v0.8.1** (commit 82a3657a, engine ec5b73a), GPL-3.0-or-later:
https://github.com/larp-more-better/larp-more-better. That program is based on **larp-frontier** by CuddlyBlanket
(commit 3355eda, GPL-3.0-or-later): https://git.gtahub.st/cuddlyblanket/larp-frontier.

Their own credits, with everyone who worked on each release, are kept word for word in
`docs/upstream/CREDITS.md` (in the package: `licenses\UPSTREAM-CREDITS.md`).

## What was changed

Modified by Suspect since 2026-12-22:

- The program, its crates, switches, settings file, folders and texts carry VIctory Suspect's names.
  `mantenimiento/importar_motor.py` in the source makes that change and lists it.
- The F9 monitor and the F10 menu are VIctory Suspect's, over the engine's own settings.
- Functions of VIctory Suspect 1.2.0 and 2.0.0 beta that this engine did not have were added, off or neutral until
  the player chooses them. Their options are the `[suspect]` section of `suspect.toml`.
- Two workarounds for NVIDIA cards under Wine and Proton, which VIctory Suspect 1.x had, are back in ray tracing:
  structures that take updates are not compacted, and builds wait for the position copies. They are lysergia25's work in
  larp (the first also dekrom's), in the form Bionov gave them in larp-more-better (pull request 463, GPL-3.0), with this
  program's switches and its own check of the card's maker.
- On NVIDIA cards under Wine and Proton, long lists of compute dispatches get a full barrier every 64 of them: after
  Bionov's pull request 551 of larp-more-better (GPL-3.0), which has it from OpusOfRivia's change in VODKA.
- The raw reflections' work at each present is done too when frame generation shows the frame itself: after spartaque12's
  pull request 452 of larp-more-better (GPL-3.0).
- Under Wine and Proton the in-game monitor keeps the descriptor heap of a renderer it replaces until its queue has drawn
  with a newer one: after dazedanon's change in larp-more-better (441, GPL-3.0).
- DLSS Ray Reconstruction keeps the guides of every G-buffer of the frame, with a mirror on screen too: after
  LionelDerBoven's cause and fix in larp-more-better's issue 424, which kamcoi opened.
- Ray Reconstruction with raw reflections, when it finds no slot for its read back, first takes back those the card is
  done with: after isitrunningonounce's pull request 531 of larp-more-better (GPL-3.0).
- The pipeline cache tries again when another program holds a shard file for a moment: after mjanda0815's pull request 341
  of larp-more-better (GPL-3.0).
- The streaming pool is no longer held to the card's free memory in the game's loading pause: after MrEikka's change in
  Jaxe (92ca932, GPL-3.0).
- A frame that Ray Reconstruction with raw reflections misses no longer restarts the history of the upscaler and of frame
  generation: after isitrunningonounce's pull request 531 of larp-more-better (GPL-3.0).
- Under Wine the start no longer asks for a setting of NVIDIA's Windows driver: after Bionov's pull request 467 of
  larp-more-better (GPL-3.0).
- The thread that shows the generated frames no longer keeps a processor core busy while the card makes them, after Bionov's
  pull request 469 of larp-more-better, and the card wakes it when one is made, after EmanuelErnesto's 304 (GPL-3.0).
- With the camera of frame generation set to `synced`, a frame without the card's camera takes the game's and keeps the
  generator's history: JD-Espinoza's pull request 534 of larp-more-better (GPL-3.0).
- The tiles of render targets that share memory keep their place across addresses with no memory and memory shown twice:
  recompdev/tequila's fd7a1c7 (GPL-3.0-or-later), by way of davemathews12's pull request 614 of larp-more-better (GPL-3.0).
- A sampler the game makes in the plain form of D3D12 is made from the game's words: after mjanda0815's pull request 350 of
  larp-more-better (GPL-3.0).
- The use of a view is noted often enough that one in use every frame is not let go and made again: davemathews12's pull
  request 613 of larp-more-better (GPL-3.0).
- Streamed archives are read at normal disk priority: davemathews12's pull request 623 of larp-more-better (GPL-3.0).
- With DLSS frame generation through Streamline, frames are presented on a queue of their own: after Amelo32's pull request 599
  of larp-more-better (GPL-3.0), with the order between the queues, the drain and the way back added.
- With HDR10 output, the interface is told from the picture by the shaders the game lays it with there, for frame generation,
  Frame Warp and DLSS 5 on the finished picture: the pair of shaders is known from the Kelvaroq contributors' engine
  (GPL-3.0-or-later), whose notes say that larp-frontier (cuddlyblanket and contributors) first found that draw.
- Frame Warp follows the right stick of the pads read through SDL, and counts its turn from the game's last look: after
  typewordgorkem's pull request 671 of larp-more-better (GPL-3.0).
- An object that had no place the frame before is no longer given its whole position on the map as its speed, which had the
  ray-traced sun shadows of still things show dots: manupa14's pull request 578 of larp-more-better (GPL-3.0).
- The two halves of a group of the far trees' and models' culling wait for each other before they read each other's list:
  manupa14's pull request 571 of larp-more-better (GPL-3.0).
- Six programs of the reflections' cut-out surfaces judge each pixel by its own opacity: ZakME's pull request 459 of
  larp-more-better (GPL-3.0).
- The filter of the lamps' ray-traced shadows divides the sum of its nine samples by nine, and the pixels it finishes early keep
  their own value: MaximiliumM's pull request 683 of larp-more-better, with PegasusVI's division (GPL-3.0). The same pull
  request found that these shadows were added up by half tiles, that one of their programs read memory nobody had written, and
  that another asked for a lamp's flag pixel by pixel, so that most of them went without one of its rays.
- The two halves of a lamp shadow tile wait before the tile's marks are cleared: hodenbaer's pull request 2460 of VODKA and
  Kelvaroq (GPL-3.0-or-later).
- The noise at the edge of the reflections' reach takes the whole number of the frame: Bionov's pull request 552 of
  larp-more-better (GPL-3.0).
- The lamps' shadow mask holds the visibility and not its square root: found by Fidelity (808squigg), which larp-dilih and
  Kelvaroq took up (GPL-3.0-or-later).
- Behind an upscaler, streamed textures keep the distances of the output's size: after davemathews12's pull request 673 of
  larp-more-better (GPL-3.0), with the look at the game's own correction and the giving way for memory added.
- A card under its memory target keeps some of the streamed textures the game let go: after davemathews12's pull request 622 of
  larp-more-better (GPL-3.0).
- The record of the streamed textures trimmed last keeps its newer half when it is full: after davemathews12's pull request
  498 of larp-more-better (GPL-3.0).
- The card memory trim no longer takes a busy look for an idle card: after davemathews12's pull request 497 of
  larp-more-better (GPL-3.0).
- A part of the card's memory is asked of Windows for the game: after davemathews12's pull request 740 of larp-more-better
  (GPL-3.0), which has the idea from clancy-larp 1.10 (GPL-3.0-or-later).
- With little PC memory free, the driver's mapped shader cache is taken out of the working set again: after davemathews12's
  pull request 504 of larp-more-better (GPL-3.0).
- An update of a ray tracing structure that is missing is built in full with working memory of the engine's own where the
  game's is too small: after ExzoTikStyle's and vanya890's pull request 373 of LarpCity, by way of 808squigg's Fidelity
  (cb89e71, GPL-3.0-or-later).
- The ray traces of the indirect light's probes run in parts where they are too large for one dispatch, and what runs in
  parts is not charged to the budget of the list's indirect work: after 808squigg's Fidelity (9785735, GPL-3.0-or-later). The
  budget and the parts of the final gather at 5120x2160 are there after trustno1-coder's pull request 983 of Darner and
  skuza's VODKA.
- Ray Reconstruction can be given the reflections' rays as they are, without textures for it: the rules for the title's two
  spatial filters and their blur are those of 808squigg's Fidelity (GPL-3.0-or-later), and how the engine hands them their
  word is after Kelvaroq-Resurrectum (GPL-3.0-or-later).
- With raw reflections, very bright samples stay bright instead of turning black: after Bionov's pull request 554 of
  larp-more-better (GPL-3.0), with a way back added.
- With raw reflections, the log line about a frame's stamp comes when it changes, not every frame: after davemathews12's pull
  request 491 of larp-more-better (GPL-3.0).
- With raw reflections, the title's own dither picks the pixels a reflection is traced for: after luoshengjin's change in
  Darner (1161), as 808squigg's Fidelity (GPL-3.0-or-later) has it.
- A buffer table the game fills again in place with a view of another length gets a view of that length: after
  voiceovarian1-max's pull request 779 of larp-more-better (GPL-3.0). The cause and the test are mattebad's.
- With raw reflections, the render targets an option makes again keep memory of their own where there is room once the ones they
  replace are gone: after brunofgmag's pull request 769 of larp-more-better (GPL-3.0), which found the cause.
- Small buffers go on being packed together while the card is past its memory target but not its budget, and the empty heaps of
  the buffers' copies are given back when memory is short: after duykamke's pull request 822 of larp-more-better (GPL-3.0).
- Translated shader code made after the warmup is let go too, where the PC has little memory: after davemathews12's pull
  request 796 of larp-more-better (GPL-3.0).
- The look for streamed textures to move out of sparse heaps reads the texture slots in parts: after davemathews12's pull
  request 792 of larp-more-better (GPL-3.0).
- The frame pacing Auto (VRR) caps the shown frames just under the display's refresh rate, except with XeSS Frame Generation:
  after davemathews12's pull request 791 of larp-more-better (GPL-3.0). Amelo32 found the cause.
- A press of View let go just after the wait for Menu stays down long enough for the game to read it: the case is of brunofgmag's
  pull request 766 of larp-more-better (GPL-3.0); the change is in Suspect's own chord.

The parts taken from VIctory Suspect's earlier engine descend from VIctory Bogdy V2.5.0 (GPL-3.0-or-later), modified by
Suspect since 2026-12-16, and, through it, from other GPL-3.0 programs. Their notice, with every author, is in
`docs/upstream/NOTICE-previous-engine.md` (in the package: `licenses\PREVIOUS-ENGINE-NOTICE.md`). The names of files in it
were brought up to this program's on 2026-12-22; it says there what else was changed.

DLSS 5 on RTX 20, 30 and 40 cards runs with the openNR build of clshortfuse (https://github.com/clshortfuse/openNR,
MIT, Copyright (c) 2026 Carlos Lopez Jr.), which is not in the package. The engine's calls of it are after Git-Uzair and
morphberry, the mark of a session that did not end well after 0xNic11, the rule for frames of the MFG Unlocker after
HombaGay420, and the smaller working size after Jx275.

DLSS 5 over the finished picture, at the present, is after pull requests 444 (dcastell1) and 704 (LooNiEOG,
typewordgorkem) of larp-more-better (GPL-3.0): where it runs, the 8-bit picture it is shown (half floats here where the
game's has 10 bits) and how its change is laid on the game's. They have it from Deepy's custom build (based on Funk
v1.8.0) and Vodka (GPL-3.0-or-later), after bangforyourbuck-sudo, somacoder, Git-Uzair, morphberry, Giuseppe Barchetta
and Jx275.

NVIDIA's own DLSS 5 model is made with the parameters that VODKA v0.9.2 (after somacoder and Git-Uzair) and the Kelvaroq
contributors' engine make it with on RTX 50 cards, both GPL-3.0-or-later; pull requests 444, 642, 645 and 704 of
larp-more-better (642 and 645 are LooNiEOG's) give the same ones. The wait for Windows' memory before that model is made
(`crates/suspect-gpu/src/nr/room.rs`) is the Kelvaroq contributors' too (Copyright (C) 2026, GPL-3.0-or-later), changed
here. That this model may keep the look it was made with, and so is made anew when the player changes it, is after
dcastell1's pull request 444 of larp-more-better; the quarter of a second a change has to stand first is VODKA's and the
Kelvaroq contributors'. The names of its three styles as an option are theirs too.

That openNR waits longer after each shortage of the card's memory that follows its return
(`crates/suspect-gpu/src/nr/pause.rs`) is hombagay's pull request 132 of VODKA (v0.9.2, 2fd4ae3; GPL-3.0-or-later),
changed here.

Fixes of VODKA v0.9.0 (GPL-3.0-or-later), a sibling of the engine this one is based on, adapted by hand on 2026-12-23:

- Zeros instead of old upload memory where a piece's system copy cannot be read: skuzadev (a9ddea7).
- Short waits before a DirectStorage read refused for lack of memory fails: VGLALALA (PR 4657), over the recovery of
  Elijah-J (PR 2619).
- The barrier before the distant windows' draws: BUZZARDGTA (PR 4360), after a design by Obuk0 (ae22008).
- One thread at a time for the first bind of a pipeline: HombaGay420 (PR 2656; 42d8d12, faade50).
- The reflection lighting after the part that sets its shared block: skuzadev, reported by Baboi2 (7de8424).
- The switch that skips a `Sleep(0)` in the middle of a recording task: skuzadev (d16acab).
- The mip readback that keeps its resources until the copy has finished: harkis123 (PR 4841; 2757e8c).
- The clean exit under Wine that lets NVIDIA's driver keep its shader cache: HombaGay420 (PR 3844; 479e0db).

The catch at the end of the game's pool of render records (`apps/suspect/src/poolend.rs`) is sanleesam's, of VODKA (PR 3802,
GPL-3.0-or-later), which VIctory Suspect 1.x had too: brought to this engine on 2026-12-24.

The guard in the game's check of a model that an object does not have (`apps/suspect/src/model_check.rs`) is the Kelvaroq
contributors' work, of build 9 of Kelvaroq-Resurrectum 0.4.0 (https://git.gtahub.st/Resurrectum/Kelvaroq-Resurrectum,
e7ba556, GPL-3.0-or-later), adapted by hand on 2026-12-24. The head of the file says what was changed.

From VODKA v0.9.2 (GPL-3.0-or-later), adapted by hand on 2026-12-24: the hair's colour tables read where the title
records their copy (`crates/suspect-gpu/src/hairtables.rs`), by sanleesam, pedrovl97-netizen, fromthemoonx and 1tsethan
(issue 4932, PR 1881; 31c12b6, 2d2073b, 67ab19f), put into VODKA by skuzadev. Changed here: a copy whose rows cannot be
read there, or which its own list writes first, is left to the submission instead of dropped; the pass is known by a mark
its pipeline gets when it is made; and there is a switch.

Of VODKA v0.9.1 (GPL-3.0-or-later), adapted by hand on 2026-12-24:

- The memory that the render targets share ranked high on every card: skuzadev (05c43d6, e82676a, 7ace602), after LarpCity's.
- Geometry whose first upload found no memory is not shown from the card: Ibn_batutta (322b6ac).
- The game's streaming ring read in the order the game filled it, and before it what the game waits for: skuzadev (e06be48,
  ab92a48), after LarpCity's (#3791).

What DLSS Ray Reconstruction is told of the scene, adapted by hand on 2026-12-24 from siblings of this engine
(GPL-3.0-or-later):

- The sign of the camera's position in the reflection resolve's constants: skuzadev, in VODKA (ddbaffe).
- The choice to leave the exposure texture out: 808squigg's Fidelity 1.7.2 and Kelvaroq (build 18).
- Neutral guides where nothing wrote a surface: Kelvaroq (build 8).
- The roughness that bumps add (Toksvig): larp-huang 0.60.5, by way of 808squigg's Fidelity 1.7.2 and Kelvaroq (build 19).
- The motion of reflections: the pass is an earlier port's. Its check for things that move by themselves and its mean of
  inverse distances are skuzadev's, in VODKA 0.9.2.
- The water's surface in the guides: skuzadev, in VODKA 0.9.2 (a7faaf5, f00685b), after larp-more-better's water guide.
- Wet films and clear coats in the guides: 808squigg's Fidelity 1.7.2 (cb89e71) and Kelvaroq (build 19).
- That the card, and not the processor, tells which frame's water and films it holds: Kelvaroq (build 19).

Frame generation's motion of moving shadows (`crates/suspect-gpu/src/shadowmotion.rs` and `.hlsl`) is LarpCity's
`fg_shadow_motion` (GPL-3.0-or-later; b38c5ee2, 2531ab36, 2ea96304) in the form Amelo32 gave it in his larp
(https://github.com/Amelo32/larp, d3b3ea8c3f, GPL-3.0-or-later), adapted by hand on 2026-12-23. How it tells a moving
shadow was written anew by Suspect on 2026-12-24. The head of the file says what is theirs and what was changed.

DLSS frame generation through Streamline (`crates/suspect-gpu/src/slfg.rs`, `reflex.rs`, `hudless.rs`, `dlssfg.rs`), written anew
by hand on 2026-12-25 after siblings of this engine (GPL-3.0-or-later):

- A number of generated frames that is refused with an external unlocker goes down one by one: recompdev's tequila. That a
  lower one is let go when the player asks for another is Suspect's.
- The warning that the card's memory is full does not count as a refusal of a frame's constants and tags: the Coroq
  contributors' `streamline/recovery.rs`.
- Copies of depth and motion vectors that a busy moment left over are released in play: recompdev's tequila (e34fc02).
- The choice to leave the driver's sleep out with an external unlocker (`SUSPECT_SL_REFLEX_SLEEP`): the rule of VIctory
  Suspect 1.2.0, which tequila (bbcd7a5) and Coroq also had, after VODKA v0.8.0.

Fixes of play and of the picture on other screens, adapted by hand on 2026-12-24 (GPL-3.0-or-later). The numbers with # are
pull requests of larp-more-better, unless another program is named:

- The monitor's size is only taken when the game can draw it: davemathews12's #484.
- The program tells Windows itself that it handles the screen's scaling: davemathews12's #738.
- The presenter takes the game's window by its making, and not one that a mod opened: davemathews12's #742.
- HDR refused by the screen's mode goes back to SDR instead of a washed picture: man4red's 4134 in VODKA (72eb435, 39d5729).
- Loading pictures whole on screens wider than 16:9 (`apps/suspect/src/loading_art.rs`): UnknownSafe's #721, after
  VI-Ultrawide by outcome (MIT, `licenses/VI-Ultrawide-LICENSE.txt`).
- 3840x1080 in the list of sizes: Harsh Agarwal's #603.
- What the mouse does in minigames (`crates/suspect-hle/src/modules/gameinput/own/minigame.rs`): from VIctory Suspect 1.2.0,
  whose scan and lists it shares with VODKA; the drill's controls are @Strykus' (VODKA's 1084).
- The mouse buttons in an open weapon or radio wheel at the wheel of a car: reported by @Lucas_M54, VODKA 9339e18.
- A map marker where the cursor is (`crates/suspect-hle/src/mapmark.rs`): @twinsticks' 19 in VODKA (27988e9).
- Two crashes of the game's scripts that are recovered from (`crates/suspect-loader/src/script_guard.rs`): VODKA (824373f,
  1d09592, 99fc71d), after LinkoArts and ka1qux, with @sanleesam's 3781.
- Phone photos read at the row pitch of their copy: Aintor (VGLALALA/vodka-rdna 118), in VODKA since 0.8.1, in the port of
  recompdev/tequila (5caa26f) and davemathews12's #605.

The lighting recorded in parts (`apps/suspect/src/subrender.rs`) and the tables that the recording threads share
(`apps/suspect/src/hooks.rs`), adapted by hand on 2026-12-25 (GPL-3.0-or-later), most of it by way of VIctory Suspect 1.x:

- A viewport of its own for each part of the lighting: @uttogg's 3051 in VODKA, also in recompdev/tequila (738e80b).
- The mirror's constants bound after the wait, from the bytes that the first part sent: recompdev's 3543 in VODKA, and
  recompdev/tequila (b46acf2, 9c5a9bd).
- The last part held until the first one's task has returned, its epilogue too: recompdev/tequila (65bd3a5).
- The order of the parts in the queue, the waits left out of their weights, and no new split while a part of the last one
  runs: VODKA v0.8.0 and recompdev/tequila. The order was written anew here for the parts this engine has.
- The gate that lets no thread read a shared table before it is whole: VODKA v0.8.0 and recompdev/tequila (738e80b); its way
  past the locks for a table that is whole is recompdev/tequila's f519449.

Three small fixes, adapted by hand on 2026-12-25 from recompdev's Tequila (recompdev/tequila, GPL-3.0-or-later):

- The recovery from the crash of the parachute stage is on without being asked for
  (`crates/suspect-loader/src/parachute_guard.rs`): 3914159, after VODKA v0.7.0.
- The game's own Series S texture sharpness is left out under DLSS, FSR and XeSS (`crates/suspect-hle/src/settings.rs`): e314476.
- A start whose pipelines stand still goes on without them (`crates/suspect-gpu/src/pipeline/make.rs`): 87c5686, over
  larp-more-better 0.8.1. The switch and the end of the hold at the menu are from VIctory Suspect 1.x.

The guard for a search of a type that finds nothing (`crates/suspect-loader/src/kind_lookup.rs`) is adapted on 2026-12-25 from
tomk134's Polka (tomk134/polka, `native/crates/darner-pc/src/engine/kind_lookup.rs`, GPL-3.0-or-later). The crash was reported in
VODKA's #206; Coroq (InternalEXE/coroq) cures the same one by another way, and its list of the bytes there agreed. The progress of
the pipelines by their work and not by their number (`crates/suspect-gpu/src/pipeline/make.rs`), and what each stage's code costs
next to the others, are Polka's too (`native/crates/darner-pc/src/render/pipelines.rs`).

The engine's own resolve of the indirect light over the frames (`crates/suspect-gpu/src/shader_replace/probe_resolve.rs`, the
`.hlsl` and the tests beside it) is adapted on 2026-12-24 from 808squigg's Fidelity (9785735, GPL-3.0-or-later). Fidelity has it
from dariusnv's claude-project (ce8876e), over sanleesam's work in VODKA (PR 3801 and 4006), with earlier work by LarpCeption
(793253853), hako (7356eea21) and moritz-eckhard-nickel (VI-M, 108eaa596), a check KrakeKrip suggested, and luoshengjin's in
Darner (PR 1161). That it is part of the engine, chosen before the folder's files, and most of its tests are after build 19 of
Kelvaroq-Resurrectum (copyright (C) 2026 the Kelvaroq contributors, GPL-3.0-or-later). The heads of the files say what was
changed.

The settings of the game's block, adapted by hand on 2026-12-24:

- The three light levels that the game's own settings never raise, written only over a value that is one of their levels
  (`crates/suspect-hle/src/settings/hidden.rs`): the Kelvaroq contributors' `hidden.rs` of Kelvaroq-Resurrectum
  (https://git.gtahub.st/Resurrectum/Kelvaroq-Resurrectum, e7ba556, GPL-3.0-or-later). The fields were found by fever308,
  in RicerBoy/DropItLikeItsHot 406, their levels by 808squigg (Fidelity 1.7.2, GPL-3.0-or-later).
- The count that keeps the screen probes of Ultra's global illumination within what the game can tell apart
  (`crates/suspect-hle/src/rtultra.rs`): the Kelvaroq contributors' `raytracing/reflections.rs`, of the same version.
- The graphics preset Best picture, whose values go by the memory of the card
  (`crates/suspect-settings-core/src/presets.rs`): the idea is the Kelvaroq contributors', and which fields the game
  reads and what each level does come from the trace by 808squigg (Fidelity 1.7.2). The values are DKSuspect's.

Brought by hand on 2026-12-25 from Coroq 1.5.1 (https://git.gtahub.st/InternalEXE/coroq, ebbf1040, GPL-3.0-or-later),
Copyright (C) 2026 the Coroq contributors. Coroq is a fork of Kelvaroq by the Kelvaroq contributors; its own notice names
nobody else for these parts:

- The frame's heaps sent to the card by a present that comes before the game's job that writes them back, and a heap marked
  as written back only if it was closed before its bytes were taken (`apps/suspect/src/heap_events.rs`,
  `crates/suspect-gpu/src/queue.rs` and `heapfeed.rs`, `crates/suspect-game/src/hooks.rs`): cbf675cc and c46e1383. Heaps the
  game is already filling again and what the job has already sent are left out here, the byte that says so is trusted only
  once it has been seen to change, and the time it takes is counted.
- A heap of the PC's memory refused for lack of memory is asked for again after five seconds
  (`crates/suspect-gpu/src/heaps.rs`): the rule of its `memory/heaps/pool.rs`.
- The thread that copies buffers ahead at normal priority (`crates/suspect-gpu/src/bufahead.rs`): a7403fcf.
- The lights of the picture that keep their brightness under DLSS 5 (`keep_lights` in
  `crates/suspect-gpu/src/nr/present.hlsl` and `scale.hlsl`): 7ee90311 and e59e7c88. Its use on the picture before the
  game's exposure, by the light metered there, is DKSuspect's.
- Windows' Sticky Keys question kept from opening over the game (`crates/suspect-core/src/shortcuts.rs`): 8b28a0c2. What a
  killed run left is put back by the next one, which is DKSuspect's, in place of Coroq's watcher process.
- DLSS frame generation called directly gets the motion vectors in pixels (`crates/suspect-gpu/src/dlssfg.rs`): 7e47c551. That
  this is the unit was checked in NVIDIA's dxvk-remix (`rtx_dlfg.cpp`, `rtx_dlss.cpp`), of which nothing was taken.

Corrections of the game's own picture, brought by hand on 2026-12-24 from Fidelity 1.7.2 by 808squigg
(`9785735`, GPL-3.0-or-later), which has them from PengVIn (unstable `ca1766e`, GPL-3.0-or-later):

- The far corners of the area of full detail in double precision (`crates/suspect-game/src/cull_area.rs`,
  `apps/suspect/src/hooks/cull_area.rs`).
- The phone without a step of the exposure (`crates/suspect-game/src/phone_exposure.rs`,
  `apps/suspect/src/hooks/phone_exposure.rs`).

Other work in the source, most of which came with larp-more-better v0.8.1. The comments of these files name it; the licence is
given where they do:

- The trim of the card's memory (`crates/suspect-gpu/src/cardmem/trim.rs` and `trim/rules.rs`): Kelvaroq's
  `card_budget/trim.rs` and `trim/rules.rs` (GPL-3.0-or-later).
- The pressure on the card's memory (`crates/suspect-gpu/src/cardmem.rs`): LarpCity's 6865 and livingprism.
- The varied weather (`crates/suspect-weather`): Beer 0.13.0 by Foxhound (GPL-3.0-or-later). View and Menu on one pad
  (`crates/suspect-hle/src/modules/gameinput/menu.rs`) is after the same program (58ac30e).
- The queue the generated frames are presented on (`crates/suspect-gpu/src/present_queue.rs`) and the mean of their times
  (`dlssfg.rs`): AMER v5.2.5 (43caa0d) and v5.2.3. The late release of frame generation's resources: VODKA 2918 (0e53bc9).
- The engine's own frame generation, MVFG (`crates/suspect-gpu/src/mvfg.rs` and `.hlsl`): the frame generator of the PS5
  version, from the ps5-mvfg fork (`native/m3b3/mvfg.comp`).
- The view heaps made ahead and read in place (`crates/suspect-gpu/src/heapahead.rs`, `inplace.rs`): bandaid/jaxe.
- The hit distance for Ray Reconstruction (`crates/suspect-gpu/src/rrhit.rs`) and its list of reflection shaders:
  rickestrickster/larp v1.3.0-rr-release (GPL-3.0-or-later).
- DLSS 5 on the picture after the upscaler (`crates/suspect-gpu/src/nr/scale.hlsl`): first described by intergalactic-pirate
  (larp-more-better's issue 367). The order of its passes, and how the lights and the camera's jitter are given, are after
  NVIDIA's RTX Remix (MIT).
- Windows' HDR turned on for the game (`crates/suspect-gpu/src/hdrauto.rs`): after RHI's HDR Auto-Toggle by RankFTW (GPL-3.0).
- The shader translator (`crates/suspect-shader`): guarded operations of @frizzynero (nerofrizzy/Whiskey v0.1.1, GPL-3.0)
  and VODKA (`emit/bitcode/opt/guarded.rs`); bounded loops and FLM3 of Native-Runtime-AMD (`bounded_loops.rs`, `flm3.rs`); the walk of
  the registers in use, slatefield's (`ir.rs`); the strict operations, Arkenoz's (VODKA 1141); wide tiles, jhonboy123's
  (VODKA 303) and plt-ops' (2534); and the modes put back after a failure, hodenbaer's (1505).
- The switch that skips the opening films (`crates/suspect-hle/src/modules/bink.rs`): C-GDev, with the idea of XCL's pull
  request 1053 (GPL-3.0-or-later).
- What Discord shows (`crates/suspect-hle/src/discord.rs`): victory-beta22's `discord_presence.rs`.
- The route of the benchmark (`apps/suspect/src/bench_route.rs`): written again after larp-frontier's `bench.rs`.
- Read as references, with no code taken: ChuangHoward902's gta6-fov-wheel and erfet's VI-FirstPerson, both MIT
  (`apps/suspect/src/first_person_fov.rs`).
- Code of FFmpeg, bcpack-rs, fast-bcpack, silicon-rans, Mesa and AMD: `packaging/licenses/Ported-code-NOTICE.txt` (in the
  package: `licenses\Ported-code-NOTICE.txt`), with their notices.

Comments in the source that credit other projects or name their issues are left as their authors wrote them.

## Libraries and runtime files

`packaging/licenses/THIRD-PARTY.txt` (in the package: `licenses\THIRD-PARTY.txt`) lists them with their licences. NVIDIA's files
in the package are not under the GPL: they are NVIDIA's own, unmodified, under the licences beside them. The licences of the
Rust libraries in the program are in `crates-engine.txt`, in the licences ZIP of each release.

VIctory Suspect is not affiliated with, sponsored or endorsed by NVIDIA, AMD, Intel, Microsoft or any game publisher, nor by
the projects named here.
