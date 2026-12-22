# VIctory Suspect v1.2.0 · Changes since v1.1.0

[Español](CAMBIOS-1.2.0.md) · [Install or upgrade](INSTALLATION.md) · [Test results](../TEST_RESULTS.md#v120) · [Compare the two releases on GitHub](https://github.com/DKSus17/Suspect/compare/v1.1.0...v1.2.0)

**What you can see.** Look for changes to sun shadows, distant lights, reflections and SDR output on mixed displays. The title now shows real FPS. Discord can show what you are doing in the game. The optional rain fix and the menus you know are still included.

**What the evidence covers.** This guide compares the code, defaults and packages of the two releases. It separates automatic changes, optional settings, hardware-specific behavior and returning features. The 28 focused tests include 11 graphics code tests. A matched in-game comparison of v1.1.0 and v1.2.0 for FPS or flicker is still missing. The 38.8% figure refers to the engine download through the Windows launcher.

1. [Image quality and lighting](#image-quality-and-lighting)
2. [DLSS, FSR, frame generation and Reflex](#dlss-fsr-frame-generation-and-reflex)
3. [Rendering and CPU work](#rendering-and-cpu-work)
4. [Video memory, textures and stability](#video-memory-textures-and-stability)
5. [Startup, streaming and audio](#startup-streaming-and-audio)
6. [Controls, overlay and Discord](#controls-overlay-and-discord)
7. [Launcher and installation on Windows](#launcher-and-installation-on-windows)
8. [Rain and returning features](#rain-and-returning-features)
9. [Delivery, compatibility and documentation](#delivery-compatibility-and-documentation)

## Image quality and lighting

- **Sun shadows.** The engine corrects a sampling error that could put dark squares on sunlit ground. A separate fix for packing the sun shadow data, previously optional, is now on by default.
- **Reflections.** An optimization associated with trails in reflections is now disabled by default. The shader translator also keeps reads in the correct order across synchronization points.
- **Distant lights.** Six specific lighting programs now select the right lamp profile on surfaces, in mist and underwater. Three shadow passes use a specialized path on GPUs that execute groups of 32 threads, including hair and ray-traced shadows.
- **Underwater effects.** Adjacent groups use consistent boundaries when filling a volume underwater. This targets gaps and overlaps. Small levels of 3D textures also use corrected storage depths.
- **Ray tracing.** The engine reads triangle details only after confirming a valid hit. This check also applies to the matching replacement shaders.
- **Draw distance.** At very low draw distance settings the engine now protects object detail from dropping as far as before. With a base of 1.0, a 20% draw distance gives object detail a floor of 0.5. Grass and small-object culling still scale independently. Explicit overrides take priority.
- **SDR and HDR.** Display detection follows the selected output or the screen containing the game window. With mixed displays the engine can start in SDR until it identifies the correct one. The overexposed whites were resolved in the SDR check on a BenQ monitor. HDR needs its own visual check.
- **HDR sharpening.** The RCAS and CAS paths for DLSS adjust highlight handling and limit excessive peaks. This change only applies to the relevant HDR processing path.
- **Optional NIS.** Choose **F10 → Picture → DLSS sharpener → NIS** and set **Upscaler sharpening** above zero. It works after DLSS or FSR. The menu may still display “DLSS only”. RCAS remains the DLSS default and CAS is available with DLSS. Turning sharpening off releases its work buffer.

*Source files* · [rounded_point_samples.rs](../legacy/1.x/engine/crates/bogdy-shader/src/emit/by_hash/rounded_point_samples.rs) · [cube_arrays.rs](../legacy/1.x/engine/crates/bogdy-shader/src/emit/by_hash/cube_arrays.rs) · [lower.rs](../legacy/1.x/engine/crates/bogdy-shader/src/emit/lower.rs) · [rayquery.rs](../legacy/1.x/engine/crates/bogdy-shader/src/emit/rayquery.rs) · [hdr.rs](../legacy/1.x/engine/crates/bogdy-gpu/src/hdr.rs) · [sharpen.rs](../legacy/1.x/engine/crates/bogdy-gpu/src/sharpen.rs) · [settings.rs](../legacy/1.x/engine/crates/bogdy-hle/src/settings.rs)

## DLSS, FSR, frame generation and Reflex

- **DLSS.** When Ray Reconstruction resets, the engine considers memory and the current state before preparing Super Resolution again. A manual NVIDIA file import checks file contents even when the file size matches and can repair damaged copies from a valid source.
- **FSR.** The engine orders mask copies and restores graphics resource states after a failed operation. If NIS cannot be prepared with FSR, the built-in sharpening path remains available.
- **Experimental INT8.** Official FSR remains the default. **Graphics → FSR provider** offers FSR4xyz 4.1.1b INT8, an unsigned community modification. Restart the game after changing providers. On RTX, select FSR in F10 to try it. Switching providers leaves DLSS selected if you use it. Compatibility and performance of INT8 were not tested on the reference RTX 3070.
- **Frame generation.** Availability checks and active-state reporting now distinguish which generator can run. XeSS frame generation changes that require startup are treated as such. Frame generation and upscaling remain separate choices.
- **NVIDIA Reflex.** Timing markers now distinguish game presentation from presentation on the generation thread. Streamline can avoid an extra wait in uncapped frame generation. The stable build keeps its normal CPU wait policy. Automatic load-based CPU sleep is an advanced opt-in for the eligible NVAPI path.
- **Timing and limits.** After a delayed frame, the engine resets the schedule instead of shortening the next interval to catch up. Handling of the existing 120 FPS setting changes when the game requests 60, while cutscenes retain their timing. Invalid manual frame-rate values produce a clearer warning.
- **Advanced tuning.** Additional controls for presentation queue depth, swap buffers and Direct3D background work are available to developers. Reflex marker placement is consolidated. The old `SUSPECT_REFLEX_MARKERS` and `SUSPECT_REFLEX_FG_OPTIMIZE` switches are retired.

*Source files* · [dlss.rs](../legacy/1.x/engine/crates/bogdy-gpu/src/dlss.rs) · [live.rs](../legacy/1.x/engine/crates/bogdy-gpu/src/dlssfg/live.rs) · [fsr.rs](../legacy/1.x/engine/crates/bogdy-gpu/src/fsr.rs) · [reflex.rs](../legacy/1.x/engine/crates/bogdy-gpu/src/reflex.rs) · [frame.rs](../legacy/1.x/engine/crates/bogdy-gpu/src/frame.rs) · [nvfiles.rs](../legacy/1.x/launcher/src-tauri/src/nvfiles.rs)

## Rendering and CPU work

- **Parallel lighting.** On supported game build 1.0.2.1 the engine enables parallel lighting work, a second split render pass and a faster task queue by default. It balances jobs by estimated cost and keeps mirror rendering data with the correct view.
- **Command lists.** Idle workers can take pending work. The submitting thread favors short lists. In compatible deferred submissions, completed commands can reach the GPU in order before the entire batch finishes. Dependencies still have to be satisfied.
- **Repeated draws.** The engine reuses valid resource views, descriptor tables, pipeline flags and prior lookups. It skips redundant copies, hashes and invalidations when the underlying data is unchanged.
- **Resource updates.** Already written blocks can be used without waiting for unrelated writes. The engine groups transfers, tracks changed ranges and uses optimized copies when supported. Writes to the same block remain ordered.
- **Render records.** Compatible memory layouts can hold 40,000 records by default, with separate temporary storage per thread if space runs out. This is rendering capacity. The population logic remains unchanged.

*Source files* · [subrender.rs](../legacy/1.x/engine/apps/bogdy/src/subrender.rs) · [hooks.rs](../legacy/1.x/engine/apps/bogdy/src/hooks.rs) · [record_room.rs](../legacy/1.x/engine/apps/bogdy/src/record_room.rs) · [thin.rs](../legacy/1.x/engine/crates/bogdy-gpu/src/list/thin.rs) · [queue.rs](../legacy/1.x/engine/crates/bogdy-gpu/src/queue.rs) · [stage.rs](../legacy/1.x/engine/crates/bogdy-gpu/src/descriptor/stage.rs) · [draw.rs](../legacy/1.x/engine/crates/bogdy-gpu/src/draw.rs)

## Video memory, textures and stability

- **Memory budget.** When Windows reports a budget, the engine uses it as a ceiling. It reduces pressure when space runs low and raises its budget gradually as space returns. Local diagnostics can track memory use across resource groups. The base wait before easing one level of memory pressure falls from 450 to 150 calm frames. Repeated pressure can extend this wait.
- **Cards below 10 GiB.** Without a manual cap, the Windows texture budget starts from half the lower of dedicated VRAM and the available budget, with safeguards for smaller cards and specific memory ranges. NVIDIA under Proton follows a separate policy. Compatible small uploads can use directly mapped memory.
- **Textures and geometry.** The engine groups texture uploads while preserving their detail levels, handles incomplete reads and spreads checks over time. Geometry allocation uses smaller blocks where appropriate. Resources stay alive until the GPU has finished using them.
- **Ray tracing memory.** Compacted structures are allocated separately. Temporary memory is reused and can be released under pressure. Disabling Frame Warp also frees its temporary resources.
- **Recovery.** More checks guard resource transitions, failed memory waits and cleanup after submission. GPU error reporting uses bounded waits. Extra windows opened by mods are less likely to be mistaken for the game window.
- **Advanced options.** Adaptive splitting of indirect work, asynchronous texture upload, additional memory packing and some ray tracing caches or barriers require explicit selection. Their presence in the source does not establish a default performance gain.
- **Diagnostics.** The engine adds detail to local measurements of command queues, texture transfers, memory groups and latency. It also distinguishes supported frame generation multipliers and the actual generator in use.

*Source files* · [cardmem.rs](../legacy/1.x/engine/crates/bogdy-gpu/src/cardmem.rs) · [pager.rs](../legacy/1.x/engine/crates/bogdy-gpu/src/pager.rs) · [directslab.rs](../legacy/1.x/engine/crates/bogdy-gpu/src/directslab.rs) · [texevents.rs](../legacy/1.x/engine/crates/bogdy-gpu/src/texevents.rs) · [rt.rs](../legacy/1.x/engine/crates/bogdy-gpu/src/rt.rs) · [host.rs](../legacy/1.x/engine/crates/bogdy-gpu/src/host.rs)

## Startup, streaming and audio

- **Pipeline cache.** The engine checks the GPU, driver, settings and a sample of preparation speed before skipping work. It prioritizes interrupted preparation and can locate a relocated driver cache. First launch and significant changes can still require a long preparation step.
- **Shader history.** Size, scope and checksum checks detect damaged records. Temporary files protect updates. Shader keys include relevant translation rules, avoiding needless rebuilds for some unrelated changes.
- **Preparation workers.** Extra workers for an existing cache depend on available CPU and RAM. They are withdrawn for a cold cache. The preparation step can attempt to release shared memory under pressure. The startup screen follows the selected Series S or X profile.
- **Streaming.** The automatic reader pool protects urgent reads from being starved on certain CPUs with up to 12 logical threads and no efficiency cores. Empty submissions avoid unnecessary wakeups while queued reads still get attention.
- **File recovery.** Failed decompression can trigger a fresh, unbuffered read on supported Windows volumes. A fallback remains for drives that reject it. The disk writer can share verified decompressed data with the RAM cache and accounts for the entire allocation until it is released.
- **Audio.** Faster XMA code reading and optimized Opus decoding on CPUs with AVX2 and FMA. Other CPUs keep the baseline path. Audio workers avoid a redundant lock on untimed queues.

*Source files* · [prepare.rs](../legacy/1.x/engine/apps/bogdy/src/translate/prepare.rs) · [make.rs](../legacy/1.x/engine/crates/bogdy-gpu/src/pipeline/make.rs) · [dstorage.rs](../legacy/1.x/engine/crates/bogdy-hle/src/modules/dstorage.rs) · [inflate_cache.rs](../legacy/1.x/engine/crates/bogdy-hle/src/modules/dstorage/inflate_cache.rs) · [xma.rs](../legacy/1.x/engine/crates/bogdy-formats/src/xma.rs) · [lib.rs](../legacy/1.x/engine/crates/bogdy-opus/src/lib.rs)

## Controls, overlay and Discord

- **Real FPS.** The game window now shows NVIDIA Edition, v1.2.0 and rendered frames per second before frame generation. F9 keeps its detailed view. F9 and F10 retain the familiar layout.
- **Keyboard and mouse.** The open F10 menu stops taking gameplay input when the window loses focus. Mouse look releases capture while the menu is open. Resetting bindings preserves the saved button prompt style if a temporary override is active.
- **PlayStation controllers.** On USB and Bluetooth, both sticks now report exactly zero at the hardware center and reach both endpoints. This corrects the conversion of the signal. Physical stick drift can still occur.
- **Localization.** The English and Spanish engine resources expand the text for F10, the performance overlay and startup. The launcher retains support for 13 languages.
- **Discord Rich Presence.** SUSPECT now has an active application and VS artwork. On a supported game build the loaded story mode menu can identify Jason, Lucia or Mandy and show walking, driving or riding as a passenger. It can add an approximate district and one to five wanted stars when known.
- **Privacy.** The district comes from nearby built-in points. The menu uses a list of 59 zone labels and leaves off the district when the match is ambiguous. Coordinates and custom labels stay inside the menu. Missing or stale data falls back to general activity. Use **Settings → Game → Show on Discord** before playing or the control in F10 to turn sharing off.
- **Discord setup.** Use Discord desktop with activity sharing enabled and PowerShell 7 available as `pwsh.exe`. The text follows Windows in English, Spanish, French, Portuguese, German, Italian, Russian, Polish, Turkish, Chinese, Japanese and Korean, with English fallback. Discord controls its own interface language. The game runs without the integration.

*Source files* · [branding.rs](../legacy/1.x/engine/crates/bogdy-gpu/src/branding.rs) · [gameinput.rs](../legacy/1.x/engine/crates/bogdy-hle/src/modules/gameinput.rs) · [playstation.rs](../legacy/1.x/engine/crates/bogdy-hle/src/modules/gameinput/playstation.rs) · [mnk.rs](../legacy/1.x/engine/crates/bogdy-hle/src/modules/gameinput/mnk.rs) · [discord_presence.ps1](../legacy/1.x/engine/crates/bogdy-hle/src/discord_presence.ps1) · [suspect_presence.cpp](../legacy/1.x/menu/source/src/suspect_presence.cpp)

## Launcher and installation on Windows

- **First upgrade.** Close the v1.1.0 launcher and open the new **VIctory-Suspect-Launcher.exe** from GitHub. Keep the existing engine installed. Then open **Library → Versions**. The first step matters because the previous build did not ship with the active update key.
- **Design.** A green VS mark identifies both apps. The transparent VS fill animation leads into the new cover screen, with launch options, navigation and links to X, TikTok and Patreon. Compact dropdowns open with an animation. Rounded selectors follow the selection and support keyboard navigation.
- **Navigation.** Home shows status, version, GPU and last-session FPS. Library groups saves, storage, versions and news. Tools includes NVIDIA, benchmarks, diagnostics and Discord. The layout adapts to narrow windows and reduced motion.
- **Versions.** The interface distinguishes installed and available versions, checks launcher requirements and shows progress, cancellation and extra download size when libraries are missing. The first engine can also be installed from the main button.
- **Separate updates.** The launcher can check GitHub for its own updates and engine updates independently. It verifies the signed list and the files, restarts after applying changes and checks that the new instance is ready. If the restart fails, recovery can restore the previous launcher or engine selection. It checks the expected version and process within 30 seconds.
- **Download size.** A fresh install through the launcher goes from **81.75 MB to 50.01 MB** of engine data, a **38.8% reduction**. With the five shared libraries already verified, only the **23.64 MB** core is needed. Those libraries are separate from NVIDIA’s DLSS files.
- **Manual installation.** The complete **101.40 MB** ZIP includes the engine, shared libraries and story mode menu. Select it intact with **Add local ZIP**. The sizes above use decimal MB and exclude the launcher, game data and NVIDIA downloads.
- **Verification.** The launcher can use an embedded installation record for the initial download. Cached files are checked again before use. Engine selection checks the installed program, menu and shared libraries. A signed update list is distinct from a Windows publisher signature.
- **Provider isolation.** The launcher stages the optional INT8 files for a separate session, with their own preparation key. If files are missing or fail verification, the official provider remains available. A matching checksum confirms the expected file, without certifying the third-party modification. Safe mode and older engines keep the standard provider. The launcher now reserves `SUSPECT_FSR_PATH`, so custom launch options cannot replace this path.
- **Update safeguards.** Downloads are limited to the expected GitHub sources and named components. The launcher checks the channel, expiry and release order, prevents conflicting installs during play or another update, and can activate an already verified engine without downloading it again.

*Source files* · [vs-intro.js](../legacy/1.x/launcher/ui/vs-intro.js) · [motion.js](../legacy/1.x/launcher/ui/motion.js) · [component.rs](../legacy/1.x/launcher/src-tauri/src/component.rs) · [component_runtime.rs](../legacy/1.x/launcher/src-tauri/src/component_runtime.rs) · [selfupdate.rs](../legacy/1.x/launcher/src-tauri/src/selfupdate.rs) · [update.rs](../legacy/1.x/launcher/src-tauri/src/update.rs) · [fsr4xyz.rs](../legacy/1.x/launcher/src-tauri/src/fsr4xyz.rs)

## Rain and returning features

- **Rain fix.** The optional fix for missing open-world rain in game 1.0.2.1 was present in v1.1.0. Use **Settings → Game → Rain fix** or **F10 → Picture → Rain Fix**. The F10 switch takes effect immediately. Default restores the launcher choice. Missions and cutscenes keep their scripted rain.
- **Menus.** F2 still opens the bundled SUSPECT Menu in story mode when enabled. The Discord bridge is new. F9, F10, key rebinding, DLSS, HDR controls, the 120 FPS choice and field-of-view preview were already available.
- **Scope.** The upgrade keeps your selected resolution and visual preset. The comparison found no new reduction to NPC activity or traffic density. Unconnected menu helpers and internal experiments are excluded from the list of available controls.

*Source files* · [settings.rs](../legacy/1.x/engine/crates/bogdy-game/src/settings.rs) · [menu.rs](../legacy/1.x/engine/crates/bogdy-hle/src/settings/menu.rs) · [options.rs](../legacy/1.x/launcher/src-tauri/src/options.rs) · [README.md](../legacy/1.x/menu/README.md)

## Delivery, compatibility and documentation

- **GitHub release.** The Windows release includes component indexes, a signed update channel, SHA-256 checksums, a complete manual ZIP, sources and notices. This release uses GitHub only. The cross-publishing workflow excludes v1.2.0.
- **Build and verification.** The project adds release validation, offline signing support, path cleanup, separate component checks and test coverage for update recovery. The build also avoids double-counting merged optimization profiles.
- **Wine and Proton.** Resource lifetimes, ray tracing copy barriers and conversion for Ray Reconstruction have compatibility adjustments. The experimental Linux launcher has a separate source tree, remains at v1.1.0 and uses the Windows engine through Proton. Use manual ZIP import for this engine. The Windows launcher update flow applies to Windows only.
- **Experimental Linux setup.** The separate Linux client supports user installation, desktop launchers, Proton discovery, GPU and display checks, dependency checks and a dedicated prefix. Removing the client preserves local game data, engines and caches.
- **Proton diagnostics and Steam.** Preparation tracks the Proton version, driver and descriptor option. Linux support includes separate logs, reports with personal data removed, an optional descriptor mode and local Steam shortcuts with a backup. Windows-specific update and INT8 options are absent from this client.
- **Documentation.** Updated launcher screenshots, installation and compatibility guides, troubleshooting, English and Spanish notes and a website comparison with real FPS, frame-time swings and slow frames. The site uses the published catalog for downloads and identifies missing results.

*Source files* · [release_files.py](../.github/ci/release_files.py) · [signed_components.py](../.github/ci/signed_components.py) · [README.md](../launcher/linux/README.md) · [GALLERY.md](../docs/GALLERY.md) · [TROUBLESHOOTING.md](../docs/TROUBLESHOOTING.md) · [index.html](../site/index.html) · [linux.rs](../launcher-linux/src-tauri/src/linux.rs) · [steam.rs](../launcher-linux/src-tauri/src/steam.rs)
