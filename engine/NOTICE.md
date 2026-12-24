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
  LionelDerBoven's report in larp-more-better (424).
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
- With DLSS frame generation through Streamline, frames are presented on a queue of their own: after Amelo32's pull request 599
  of larp-more-better (GPL-3.0), with the order between the queues, the drain and the way back added.

The parts taken from VIctory Suspect's earlier engine descend from VIctory Bogdy V2.5.0 (GPL-3.0-or-later), modified by
Suspect since 2026-12-16, and, through it, from other GPL-3.0 programs. Their notice, with every author, is in
`docs/upstream/NOTICE-previous-engine.md` (in the package: `licenses\PREVIOUS-ENGINE-NOTICE.md`). The names of files in it
were brought up to this program's on 2026-12-22; it says there what else was changed.

DLSS 5 on RTX 20, 30 and 40 cards runs with the openNR build of clshortfuse (https://github.com/clshortfuse/openNR). The
engine's calls of it are after Git-Uzair and morphberry, the mark of a session that did not end well after 0xNic11, the
rule for frames of the MFG Unlocker after HombaGay420, and the smaller working size after Jx275.

DLSS 5 over the finished picture, at the present, is after pull requests 444 (dcastell1) and 704 (LooNiEOG,
typewordgorkem) of larp-more-better (GPL-3.0): where it runs, the 8-bit picture it is shown (half floats here where the
game's has 10 bits) and how its change is laid on the game's. They have it from Deepy's custom build (based on Funk
v1.8.0) and Vodka (GPL-3.0-or-later), after bangforyourbuck-sudo, somacoder, Git-Uzair, morphberry, Giuseppe Barchetta
and Jx275.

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

Frame generation's motion of moving shadows (`crates/suspect-gpu/src/shadowmotion.rs` and `.hlsl`) is LarpCity's
`fg_shadow_motion` (GPL-3.0-or-later; b38c5ee2, 2531ab36, 2ea96304) in the form Amelo32 gave it in his larp
(https://github.com/Amelo32/larp, d3b3ea8c3f, GPL-3.0-or-later), adapted by hand on 2026-12-23. The head of the file says
what was changed.

Comments in the source that credit other projects or name their issues are left as their authors wrote them.

## Libraries and runtime files

`packaging/licenses/THIRD-PARTY.txt` (in the package: `licenses\THIRD-PARTY.txt`) lists them with their licences.