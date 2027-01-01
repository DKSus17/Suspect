// SPDX-License-Identifier: GPL-3.0-or-later
// For looking at the window in a browser, without the launcher's backend (`serve.mjs`). Never shipped.
// The numbers are made up, to fill the page; they are not measurements. The options of an engine with
// suspect.toml (?later) are the engine's own tables: PREVIEW_OPTIONS, written by the launcher's test
// `the_options_for_the_preview`.
'use strict';
{
  const q = new URLSearchParams(location.search);
  const now = Math.floor(Date.now() / 1000);
  const row = (page, group, key, ...values) => ({ page, group, key, values });
  const engine = (tag, source = 'local') => ({ tag, version: tag.slice(1), source, exe_sha256: '0', installed: now - 86400, missing: [] });
  const stats = (f) => ({ avg_fps: f, low1_fps: f * 0.7, low01_fps: f * 0.5, mean_ms: 1000 / f, median_ms: 980 / f, p95_ms: 1300 / f, p99_ms: 1600 / f, seconds: 900, frames: 30000, over_50: 40 });
  const session = (id, f, outcome = 'clean', more = {}) => ({ id, engine: 'v1.0.0', exe_sha256: '0', gpu: 'RTX 3070', driver: '621.47', label: '', log: 'x', outcome, exit_code: 0, settings: { upscaler: 'dlss' }, stats: stats(f), advice: [], vram_state: 'ok',
    summary: { real_fps: f, world_fps: f * 0.95, minutes: 15.2, prep_ms: 7.8, gpu_ms: 27.1, gpu_wait_ms: 0.2, draws: 3473, hitches_100: 12, vram_peak_mb: 6210, vram_budget_mb: 7250, shared_peak_mb: 300, device_error: '' }, ...more });
  const sessions = [session(now - 3600, 33.6), session(now - 90000, 31.2, 'gpu', { vram_state: 'over', advice: ['textures', 'close_programs', 'dred'] }), session(now - 200000, 30.1)];
  sessions[1].summary = { ...sessions[1].summary, vram_peak_mb: 7600, device_error: 'DXGI_ERROR_DEVICE_REMOVED' };
  // ?nativelost: the last session was SUSPECT NATIVE's, and its card was lost; SUSPECT CLASSIC's lost one has all of its advice.
  if (q.has('nativelost')) {
    sessions[1].advice.push('async_compute');
    sessions.unshift(session(now - 600, 0, 'gpu', { engine: 'native-v3.3.0', stats: null, advice: ['native_again', 'driver'] }));
  }
  // ?later: an engine with suspect.toml (?running: with the game open; ?rich: presets, copies, changes made in F10 and
  // what came from the earlier engine; ?before231: one whose automatic frame generator is FSR, not its own).
  const later = q.has('later');
  const config = { fsr4xyz_enabled: false, lang: q.get('lang') || 'es', game_dir: q.has('new') || q.has('nogame') ? '' : 'D:\\Games\\Example', selected: '', channel: 'stable', picture: 'series-s', options: { upscaler: 'dlss', upscaler_mode: 'quality' }, vram: { profile: q.get('vram') || 'auto', guard: true, target_pct: 0, kept_mips_mb: 0, stream_budget_mb: 0, card_budget_mb: 0, inflate_cache_mb: 0 }, experiments: {}, skip_intro: true, measure: true, dred: false, backups_dir: '', check_updates: true, close_to_game: true, news_seen: '',
    // The window's own: ?intro (its opening plays), ?still (reduced motion), ?ui=full|light (else automatic; ?nogpu: a PC the program calls light).
    intro: q.has('intro'), reduced_motion: q.has('still'), ui_quality: q.get('ui') || 'auto' };
  const onoff = ['off', 'on'];
  // ?card=20|30|40|50 (?rtx50 too; 30 by default); ?uw: a 21:9 screen; ?dlc: an add-on package found; ?nr: the DLSS 5 model there;
  // ?opennr: the openNR build of it there and chosen (=off: there alone);
  // ?mfg: an MFG Unlocker chosen (?mfggone: chosen, then moved away); ?nohags: GPU scheduling off; ?nofsr: no FidelityFX runtime;
  // ?files: all of NVIDIA's files there (?somefiles: three still missing; else none).
  const series = q.has('rtx50') ? 50 : Number(q.get('card')) || 30;
  const rtx50 = series === 50;
  const uw = q.has('uw');
  const hags = !q.has('nohags');
  const unlocker = q.has('mfg') || q.has('mfggone') ? { path: 'D:\\Downloads\\MFGUnlocker.dll', there: !q.has('mfggone'), why: q.has('mfggone') ? 'mfg_missing' : '', sha256: q.has('mfggone') ? '' : '9f2c'.repeat(16), signed: false, signer: '' } : null;
  const native = !hags && series >= 40 ? 1 : { 50: 6, 40: 2 }[series] || 1;
  const features = { verdict: 'ok', dlss: true, dlaa: true, ray_reconstruction: true, reflex: true, frame_generation: native, frame_generation_why: native >= 2 ? '' : series >= 40 ? 'hags' : 'card', ray_tracing: true, neural_rendering: rtx50 ? 'native' : 'driver', native_can: ['ray_tracing', 'fsr_sr', 'fsr_fg'] };
  // `options::generation` of the backend, for the preview.
  const generation = (v) => {
    const n = parseInt(v, 10);
    if (!n || native >= n) return '';
    if (unlocker?.there && features.frame_generation_why !== 'hags') return 'unlocker';
    return n === 2 ? 'fsr' : 'stays_2x';
  };
  const fgValues = ['off', '2x', '3x', '4x', '6x'];
  const fgRow = { ...row('nvidia', 'fg', 'frame_generation', ...fgValues), notes: Object.fromEntries(fgValues.map((v) => [v, generation(v)]).filter(([, n]) => n)) };
  const screen = { width: uw ? 3440 : 1920, height: uw ? 1440 : 1080, aspect: uw ? '21:9' : '16:9', wide: uw, will: { auto: uw ? 'wide' : 'off', on: 'wide', off: 'off' }, size: '1920x1080', picked: false,
    sizes: { '1280x720': '16:9', '1920x1080': '16:9', '2560x1080': '21:9', '2560x1440': '16:9', '3440x1440': '21:9', '3840x2160': '16:9', '5120x1440': '32:9' } };
  const inGame = { values: { resolution: '1920x1080', ultrawide: 'auto', picture_mode: 'series-s', upscaler: 'default', upscaler_mode: 'quality', ray_tracing: 'full', motion_blur: 'on', reflex: 'on', ray_reconstruction: 'off', neural_rendering: 'off' }, profile: [] };
  // `nvfiles::FILES` by their place in a version; no `nvidia_files` without an engine, as the backend.
  const nvNames = ['dlss/nvngx_dlss.dll', 'streamline/nvngx_dlssg.dll', 'streamline/sl.interposer.dll', 'streamline/sl.common.dll', 'streamline/sl.dlss.dll', 'streamline/sl.dlss_g.dll', 'streamline/sl.reflex.dll', 'streamline/sl.pcl.dll', 'dlss/nvngx_dlss.license.txt', 'streamline/license.txt', 'streamline/reflex.license.txt', 'dlss/nvngx_dlssd.dll'];
  const nvMissing = q.has('files') ? [] : q.has('somefiles') ? [nvNames[1], nvNames[5], nvNames[11]] : nvNames;
  const nvidiaFiles = q.has('new') ? null : { present: nvNames.length - nvMissing.length, total: nvNames.length, missing: nvMissing, model: q.has('nr') };
  // The Mods page. ?own: mods of the player's, one in each state; ?oldmenu=on|off: the menu an earlier launcher put into the engine;
  // ?elsewhere: some in a version's own folder; ?also: some where an engine reads besides; ?before: a version with an earlier launcher's mods.
  const mod = (id, name, state, more = {}) => ({ id, name, on: true, added: 1798335600, files: [name], missing: [], last: { state, file: state === 'failed' ? name : '', error: 0 }, ...more });
  const mods = { mods: q.has('own') ? [mod('1798335600', 'Trainer 1.4', 'loaded', { files: ['Trainer.asi', 'Trainer.ini'] }), mod('trainer.asi', 'trainer.asi', 'failed', { added: 0, last: { state: 'failed', file: 'trainer.asi', error: 126 } }), mod('1798335601', 'Weather', '', { files: ['weather.asi'] }), mod('ViceHook.dll', 'ViceHook.dll', 'loaded', { added: 0, on: false }), mod('1798335602', 'Camera', 'left', { last: { state: 'left', file: 'ViceHook.dll', error: 0 } }),
    mod('1798335603', 'a-mod-with-a-rather-long-name-of-its-own-1.4.2', 'failed', { files: ['long.asi', 'long.dll'], missing: ['long.dll'], last: { state: 'failed', file: 'long.asi', error: 225 } })] : [], menu: q.get('oldmenu') || '', before: q.has('before') ? ['v1.0.0'] : [],
    elsewhere: q.has('elsewhere') ? [{ tag: 'v1.0.0', mods: ['old-trainer.asi', 'radar.asi'] }] : [], also: q.has('also') ? [{ engine: 'classic', dir: 'C:\\Users\\You\\AppData\\Local\\VIctorySuspect\\mods', mods: ['other.asi'] }] : [], unlocker: q.has('mfg') ? { file: 'MFGUnlocker.dll', last: { state: 'loaded', file: '', error: 0 } } : null,
    // ?winmm: a winmm.dll beside each of SUSPECT NATIVE's two programs; ?xinput: an xinput1_4.dll beside the second; ?home=radio: a version that still has Spotify Radio.
    beside: [...(q.has('winmm') ? ['native\\winmm.dll', 'native\\native\\winmm.dll'] : []), ...(q.has('xinput') ? ['native\\native\\xinput1_4.dll'] : [])].map((file) => `C:\\Users\\You\\AppData\\Local\\Suspect\\${file}`), radio: q.get('home') === 'radio' ? ['v1.0.0'] : [] };
  // ?look=card|bases|loader|<an error's code and detail>: what comes of looking at what was given (else a mod with nothing to say).
  // ?addfail=<code>: adding it fails. ?addslow: it takes four seconds.
  const lookAt = (base) => {
    const how = q.get('look') || '', look = { name: 'Trainer 1.5', bases: [], files: ['Trainer.asi', 'Trainer.ini', 'Trainer/data.bin'], replaces: [], kept: [], skipped: [], outside: 0, loader: false };
    if (!how) return look;
    if (how === 'bases') return base ? { ...look, name: base } : { ...look, name: 'Trainer pack', bases: ['Trainer pack/For SUSPECT', 'Trainer pack/Alternative version with a longer name', 'Trainer pack/x64'], files: [] };
    if (how === 'loader') return { ...look, loader: true };
    if (how === 'card') return { ...look, files: [...look.files, 'Trainer/menu.js'], replaces: [{ file: 'Trainer.asi', of: 'Trainer 1.4' }, { file: 'Trainer/data.bin', of: '' }], kept: ['Trainer.ini'], outside: 4, loader: true,
      skipped: [['setup.exe', 'program'], ['install.bat', 'program'], ['nvngx_dlss.dll', 'nvidia'], ['Extra.asi.off', 'off']].map(([file, why]) => ({ file: `Trainer 1.5/${file}`, why })) };
    throw how;
  };
  const addons = [{ key: 'ultimate', state: q.has('dlc') ? 'installed' : 'not_found', folder: q.has('dlc') ? 'Game\\DLC\\Ultimate' : '' }, { key: 'vice_city', state: 'unknown_id', folder: '' }];
  // ?find=none|sha|read|size|nvidia|opennr: what "Look for DLSS 5 on this PC" answers; else it finds the file in Downloads and it is there from then on.
  let found = '';
  // Contract v4, section 10. ?home=moved|old_again|old_other|both_exist|both_data|launcher_inside|radio: the program's notice on the data
  // folder. ?homewhy=env|chosen|link|other_launcher|game_running|locked:5: why the folder in use is not the one of 3.0.0.
  // ?fresh: nothing is in the data folder yet; ?nogame: an engine is there and the game's folder is not chosen; ?homefail=<code>: another one cannot be used.
  // ?twin: an older launcher beside this one. ?rename: this launcher still has its old name and can take the new one.
  const HOME_NEW = 'C:\\Users\\You\\AppData\\Local\\Suspect', HOME_OLD = 'C:\\Users\\You\\AppData\\Local\\VIctorySuspect';
  const homeNotice = q.get('home') || '', homeWhy = q.get('homewhy') || (['both_exist', 'both_data', 'launcher_inside', 'radio'].includes(homeNotice) ? homeNotice : '');
  const HOME_NOW = homeWhy ? HOME_OLD : HOME_NEW, launcherFile = q.has('rename') ? 'VIctory-Suspect-Launcher.exe' : 'Suspect-Launcher.exe';
  let twinGone = false;
  // ?extgame=<ms>: the game was opened without this window, and closes by itself after that long (6000).
  const extGame = () => q.has('extgame') && performance.now() < (Number(q.get('extgame')) || 6000);
  const boot = () => ({
    settings_file: q.has('new') ? '' : later ? 'suspect.toml' : 'settings.ini',
    // ?shaders=none|partly: nothing prepared yet, or a first start that has some left to make. ?poweroff=<how the countdown ends>.
    // ?before210: an engine that does not say at the end of a preparation whether everything was saved.
    // ?nativeprep=none|again|partly|ready: SUSPECT NATIVE can make its shaders without the game, and what there is of them; &nolist: the game has not run with it yet, and may use more.
    shaders: q.get('shaders') || '', native_prepare: q.has('nativeprep') ? { shaders: q.get('nativeprep').replace('ready', ''), listed: !q.has('nolist') } : null, says_whole: later && !q.has('before210'), own_generator: later && !q.has('before231'),
    version: q.get('version') || '2.0.0', label: `v${q.get('version') || '2.0.0'}`, home: HOME_NOW, home_why: homeWhy, home_notice: homeNotice, home_other: homeNotice === 'radio' ? `${HOME_OLD}\\versions\\v1.0.0\\community` : ['old_again', 'old_other'].includes(homeNotice) ? HOME_OLD : ['both_exist', 'both_data'].includes(homeNotice) ? HOME_NEW : '', home_fresh: q.has('fresh'), launcher_file: launcherFile, launcher_rename: q.has('rename'), launcher_twin: q.has('twin') && !twinGone ? { name: 'VIctory-Suspect-Launcher.exe', version: '2.4.0' } : null, windows_lang: 'es', config, tier: 8, effective_tier: 8, game_ok: !!config.game_dir, busy: false, running: extGame() ? 'suspect' : '', ui_light: config.ui_quality === 'light' || (config.ui_quality !== 'full' && q.has('nogpu')),
    pc: { card: { name: { 20: 'NVIDIA GeForce RTX 2070', 30: 'NVIDIA GeForce RTX 3070', 40: 'NVIDIA GeForce RTX 4070', 50: 'NVIDIA GeForce RTX 5080' }[series], vram_mb: rtx50 ? 16303 : 8018, budget_mb: rtx50 ? 15200 : 7250, driver: '621.47', arch_name: { 20: 'Turing', 30: 'Ampere', 40: 'Ada Lovelace', 50: 'Blackwell' }[series] }, hybrid: false, width: screen.width, height: screen.height, refresh: Number(q.get('hz')) || 144, cpu: 'AMD Ryzen 5 5600X 6-Core Processor', cores: 6, threads: 12, ram_mb: 16309, free_ram_mb: 6709,
      hags, features },
    neural_model: q.has('nr') || found === 'model', open_neural: q.has('opennr') || found === 'open', fsr4xyz_available: !q.has('new') && !q.has('v100') && !q.has('nofsr') && !q.has('noint8'), fsr_runtime: !q.has('nofsr'), mfg_unlocker: unlocker, screen, in_game: inGame, addons, native_addons: addons.filter((a) => config.native_addons?.[a.key] ?? a.state === 'installed').map((a) => a.key), native_discord: config.native_discord ?? true,
    suggestion: { tier: 8, picture: 'series-s', options: [['upscaler', 'dlss'], ['upscaler_mode', 'balanced'], ['texture_detail', '1 level down'], ['ray_tracing', 'off'], ['draw_scale', '60%'], ['fps_mode', 'on'], ['reflex', 'on']], settings: [['graphics.upscaler_mode', 'balanced'], ['graphics.texture_detail', '1 level down'], ['suspect.fps_mode', 'on'], ['meta.console', 'series-s']] },
    options: [row('graphics', 'picture', 'resolution', '1280x720', '1920x1080', '2560x1080', '2560x1440', '3440x1440', '3840x2160', '5120x1440'), row('graphics', 'picture', 'ultrawide', 'auto', 'on', 'off'), row('graphics', 'picture', 'display_mode', 'borderless', 'windowed'), row('graphics', 'picture', 'hdr', 'auto', 'off', 'on'), row('graphics', 'detail', 'texture_detail', 'full', '1 level down', '2 levels down'), row('graphics', 'detail', 'anisotropy', '2x', '4x', '8x', '16x'), row('graphics', 'rt', 'ray_tracing', 'off', 'lite', 'full'), row('graphics', 'effects', 'motion_blur', ...onoff),
      row('nvidia', 'upscaling', 'upscaler', 'off', 'dlss'), row('nvidia', 'upscaling', 'upscaler_mode', 'native', 'ultra quality', 'quality', 'balanced', 'performance', 'ultra performance'), row('nvidia', 'upscaling', 'ray_reconstruction', ...onoff), row('nvidia', 'neural', 'neural_rendering', ...onoff), row('nvidia', 'neural', 'neural_rendering_scale', '100%', '75%', '50%'), row('nvidia', 'latency', 'reflex', 'off', 'on', 'boost'), fgRow,
      row('performance', 'limits', 'frame_rate', '20', '30', '40', '60', '120', 'unlimited'), row('performance', 'limits', 'vsync', ...onoff), row('performance', 'world', 'fps_mode', 'off', 'on', 'max'), row('performance', 'world', 'crowd_density', '25%', '50%', '75%', '100%', '125%'), row('settings', 'game', 'first_person', ...onoff), row('settings', 'game', 'discord_presence', 'off', 'on'), row('settings', 'game', 'monitor_corner', 'top left', 'top centre', 'top right', 'bottom left', 'bottom right'), row('settings', 'controller', 'ds_triggers', 'on', 'off', 'auto')],
    pictures: ['series-s', 'series-s-upscaled', '1080p-to-1440p', '1080p-upscaled', 'native-1440p', 'series-x'],
    experiments: [['SUSPECT_NV_SKIP_EMPTY_DRAWS', ['1'], 'fps'], ['SUSPECT_NV_CORE_THREADS', ['main', 'busiest'], 'fps'], ['SUSPECT_DSTORAGE_WORKERS', ['4', '6'], 'stutter'], ['SUSPECT_NV_DSTORAGE_PRIORITY', ['above', 'normal', 'below'], 'stutter'], ['SUSPECT_HEAP_KIND_LOCKS', ['1'], 'stutter'], ['SUSPECT_VSYNC_HOLD', ['1'], 'stutter'], ['SUSPECT_NV_RESIDENCY_PRIORITY', ['1'], 'vram'], ['SUSPECT_DLSS_KEEP_SR', ['auto'], 'vram'], ['SUSPECT_ASYNC_COMPUTE', ['0'], 'stability'], ...['SUSPECT_SHADER_PACK_101', 'SUSPECT_STREAM_BUDGET_FIFTHS', 'SUSPECT_COMPACT_TIGHT', 'SUSPECT_KEPT_MIPS_TIGHT', 'SUSPECT_UPLOAD_SPARES_TWO', 'SUSPECT_DSTORAGE_FEW_WORKERS', 'SUSPECT_DSTORAGE_IO_HINT'].map((k, i) => [k, ['1'], i ? 'vram' : 'fps', '1.0.1'])].map(([key, values, aim, since = '']) => ({ key, values, aim, since })),
    profiles: [['current', []], ['shader_pack', ['SUSPECT_SHADER_PACK_101']], ['vram8', ['SUSPECT_STREAM_BUDGET_FIFTHS', 'SUSPECT_COMPACT_TIGHT', 'SUSPECT_KEPT_MIPS_TIGHT', 'SUSPECT_UPLOAD_SPARES_TWO', 'SUSPECT_DSTORAGE_FEW_WORKERS', 'SUSPECT_DSTORAGE_IO_HINT']], ['max', ['SUSPECT_SHADER_PACK_101', 'SUSPECT_STREAM_BUDGET_FIFTHS', 'SUSPECT_COMPACT_TIGHT', 'SUSPECT_KEPT_MIPS_TIGHT', 'SUSPECT_UPLOAD_SPARES_TWO', 'SUSPECT_DSTORAGE_FEW_WORKERS', 'SUSPECT_DSTORAGE_IO_HINT']]].map(([key, keys]) => ({ key, set: Object.fromEntries(keys.map((k) => [k, '1'])) })),
    engine_online: q.has('new') ? { tag: 'v1.0.0', size: 51981190 } : null, engines: q.has('new') ? [] : q.has('v100') ? [engine('v1.0.0')] : [...(later ? [engine('v2.0.0', 'signed')] : []), engine('v1.2.0'), engine('v1.0.0')], chosen: q.has('new') ? '' : later ? 'v2.0.0' : q.has('v100') ? 'v1.0.0' : 'v1.2.0', prepared: true, nvidia_files: nvidiaFiles, mods, last_bad: q.has('bad') ? sessions[1] : null, stable: q.has('stable') ? 1765900000 : null, updates_configured: q.has('updates'), update_failed: null, cache: HOME_NOW + '\\suspect-cache' + (later ? '-2' : ''), backups: 'C:\\Users\\You\\Documents\\Suspect Backups',
    quick_command: '"C:\\Users\\You\\Games\\Suspect-Launcher.exe" --play',
  });
  // ---- suspect.toml ----
  const rows = structuredClone(window.PREVIEW_OPTIONS || []);
  const set = (id, word) => {
    const row = rows.find((r) => r.id === id);
    if (!row) throw `settings_unknown:${id}`;
    [row.value, row.set] = word == null ? [row.default, false] : [word, true];
  };
  if (later && q.has('rich')) for (const [id, word] of [['graphics.upscaler_mode', 'balanced'], ['suspect.monitor', 'compact'], ['raw_block.tree_quality', 'high'], ['display.hdr_peak_nits', '900']]) if (rows.length) set(id, word);
  if (later && rows.length && q.has('opennr') && q.get('opennr') !== 'off') set('suspect.neural_rendering_route', 'opennr');
  const own = q.has('rich') ? [{ name: 'Night drive', kind: 'own', options: 9 }] : [];
  let undo = q.has('rich') ? ['change', ['graphics.upscaler_mode', 'suspect.monitor']] : null;
  const variables = q.has('rich') ? [['SUSPECT_REFLEX', ''], ['SUSPECT_UPSCALER', 'fsr']] : [];
  /** What a picture mode does with the output's size (src-tauri/src/settings/picture.rs): a size of the player's stays where the mode names none. */
  if (later && rows.length && q.has('size')) set('display.resolution', q.get('size'));
  const sizes = (now) => [['series-s-upscaled'], ['series-s'], ['1080p-to-1440p', '2560x1440'], ['1080p-upscaled', '2560x1440'], ['native-1440p', '2560x1440'], ['series-x']].map(([mode, asks]) => ({ mode, now, then: asks || now, kept: !asks && now !== 'match_monitor' }));
  const view = () => {
    const word = (id) => rows.find((r) => r.id === id)?.value;
    if (rows.length && q.has('rich')) {
      rows.find((r) => r.id === 'graphics.upscaler').overridden_by = 'SUSPECT_UPSCALER';
      rows.find((r) => r.id === 'display.gamma').refused = 'banana';
    }
    for (const r of rows) if (r.id === 'graphics.rr_raw') r.short_of_memory = !rtx50;
    for (const r of rows) if (r.id === 'graphics.rr_mode') r.idle = word('graphics.ray_reconstruction') === 'off' ? ['graphics.ray_reconstruction', 'off'] : null;
    return {
      path: 'C:\\Users\\You\\AppData\\Local\\VIctorySuspect\\data\\suspect.toml', running: q.has('running'), rows, variables, preset: 'custom',
      presets: [...['ps5_pro', 'series_x', 'series_s', 'low_spec_8gb', 'high_end_pc', 'best_picture'].map((name) => ({ name, kind: 'builtin', options: 20, short_of_memory: !rtx50 && ['ps5_pro', 'high_end_pc'].includes(name) })), ...own],
      outside: q.has('rich') ? [{ id: 'suspect.monitor', label: 'Performance monitor', before: 'off', after: 'compact' }, { id: 'controls.bindings.Jump', label: 'Jump', before: '', after: 'Space' }] : [], undo,
      pipeline: [['upscaler', 'dlss', 'dlss', 'on', ''], ['ray_reconstruction', 'off', 'off', 'off', ''], q.has('before231') ? ['frame_generation', '4x', 'fsr 2x', 'adjusted', 'This backend supports up to 2x'] : ['frame_generation', '4x', 'mvfg 4x', 'on', ''], ['mfg_unlocker', 'auto', 'off', 'off', ''], ['dlss_nr', 'on', 'off', 'blocked', 'Install the model in bin/dlssnr/fp8 or bin/dlssnr/fp16'], ['latency', 'reflex', 'reflex', 'on', ''], ['frame_warp', 'off', 'off', 'off', ''], ['hdr', 'off', 'off', 'override', 'SUSPECT_HDR']].map(([key, asked, gives, state, why]) => ({ key, asked, gives, state, why })),
      brought: q.has('rich') ? { at: now - 3600, brought: [{ old: 'reflex', value: 'boost', id: 'graphics.latency_mode', word: 'reflex_boost' }], left: [{ old: 'SUSPECT_NV_FEED_QUEUES', value: '1', why: 'none' }, { old: 'bindings.ini', value: '', why: 'keys' }], copies: 'C:\\...\\before-suspect-toml' } : null,
      old_keys: q.has('rich') ? { read: !q.has('badkeys'), follows: !q.has('ownkeys'), whole: !q.has('ownkeys') } : null,
      monitors: [{ device: '\\\\.\\DISPLAY1', width: screen.width, height: screen.height, primary: true }, { device: '\\\\.\\DISPLAY2', width: 1920, height: 1080, primary: false }],
      picture_sizes: rows.length ? sizes(word('display.resolution')) : [],
    };
  };
  const trophy = (id, title, tier, percent, more = {}) => ({ id, title, description: 'What it asks for.', gamerscore: 15, tier, hidden: false, percent, count: Math.round(percent / 10), max: 10, unlocked: percent === 100, unlocked_at: percent === 100 ? now - 9000 : null, imported: false, ...more });
  const mfg = unlocker ? { name: 'MFGUnlocker.dll', why: unlocker.why, sha256: unlocker.sha256, release: '1.7.3', signed: false, signer: '' } : null;
  const side = (median) => ({ runs: 2, median, least: median - 0.4, most: median + 0.4 });
  const SHARED = 'VS10ZVTFPV813';
  // ?engines: the two engines of 3.0.0, with Classic in use (=native: SUSPECT NATIVE in use);
  // ?nativeno=<code>, ?classicno=<code>: why one cannot run on this PC (no_engine: it is not installed). The events of a
  // start are said by hand: say_.engine({ state: 'preparing', engine: 'native', stage: 'native_pipelines', percent: 40, done: 120, total: 300 }).
  // ?nativegpu=<code>: the card's own answer for one that is not installed (nativeno=no_engine); ?offered: the program has a
  // SUSPECT NATIVE to fetch, the first one or a newer one (?slow: its download takes four seconds, to look at it);
  // ?amd: SUSPECT NATIVE's card is AMD's; ?norebar, ?olddriver: what it warns of and goes on with; ?rebar=<code>: what else it says of
  // Resizable BAR (rebar, rebar_unoffered, rebar_none, rebar_unknown); ?gtx16: Classic's card has no ray tracing for it;
  // ?nativesaves: Classic has saved games and SUSPECT NATIVE none yet; ?nativebefore=<version>: the one before SUSPECT NATIVE's last update is kept.
  let active = q.get('engines') === 'native' ? 'native' : 'classic';
  const nativeFiles = { dlss: q.has('nativefiles') || q.has('nvfiles'), fsr: q.has('nativefiles'), xess: q.has('nativefiles'), model: q.has('nativefiles') };
  const nativeHas = { no: q.get('nativeno'), offered: q.has('offered'), version: q.get('nativeversion') || (q.has('offered') ? '1.0.0' : '3.1.0'), before: q.get('nativebefore') || '', saves: q.has('nativesaves') };
  const engineInfo = (version, no, gpu, offered = false) => ({ installed: no !== 'no_engine', version: no === 'no_engine' ? '' : version, verdict: no || 'ok', gpu: (no === 'no_engine' ? gpu : no) || 'ok', offered });
  const engines = () => (q.has('engines') ? { active, native: { ...engineInfo(nativeHas.version, nativeHas.no, q.get('nativegpu'), nativeHas.offered || q.has('nativeold')), old: q.has('nativeold'), before: nativeHas.before }, classic: engineInfo(q.get('engineold') || '3.1.0', q.get('classicno')) } : null);
  const nativeCard = (card = boot().pc.card) => (q.has('amd') ? { name: 'AMD Radeon RX 7800 XT', maker: 'amd', vram_mb: 16310, budget_mb: 15400, driver: q.has('olddriver') ? '25.5.1' : '25.9.1', arch_name: 'RDNA 3' } : { ...card, maker: 'nvidia' });
  // The list before playing is the engine's in use: SUSPECT NATIVE's has its card of any maker and none of Classic's files.
  const nativeChecks = () => [[nativeHas.no && nativeHas.no !== 'no_engine' ? nativeHas.no : 'gpu', nativeHas.no && nativeHas.no !== 'no_engine' ? 'block' : 'ok', nativeCard().name], ...gtx16.map(Object.values), ['folder', 'ok', ''], ['prepared', 'ok', ''], ['disk', 'ok', '212'], ['ram', 'warn', '5'],
    ...(q.has('norebar') ? [['no_rebar', 'warn', nativeCard().name]] : []), ...(q.has('rebar') ? [[q.get('rebar'), q.get('rebar') === 'rebar' ? 'ok' : 'info', nativeCard().name]] : []), ...(q.has('olddriver') ? [['driver_old', 'warn', '25.5.1', '25.6.1 (32.0.21013.1000)']] : [])].map(([code, level, value, of = '']) => ({ code, level, value, of }));
  const gtx16 = q.has('gtx16') ? [{ code: 'no_ray_tracing', level: 'warn', value: 'NVIDIA GeForce GTX 1660' }] : [];
  const VIRAGE_PASSES = ['abismo-key-road-day-night', 'vice-city-downtown-1-day-night', 'atlantic-coast-day-night', 'port-gellhorn-road-day-night', 'jason-house-day-night', 'fast-drive-150kmh-day-night', 'fast-drive-220kmh-day-night'];
  let virageLive = null;
  const virageView = (run, state, more = {}) => ({ created: now - 600, route: 'tracks/virage-reference.toml', preset: 'custom', passes: run.kind === 'quick' ? 1 : 7, version: '3.1.0', error: '', state, pass: 0, unverified: 'ray_reconstruction', port: { console: run.console, render_width: '1280', render_height: '720', output_width: '1920', output_height: '1080', upscaler: 'dlss', upscaler_mode: 'quality', ray_tracing: 'true', frame_generation: 'false', motion_blur: 'false' }, ...run, ...more });
  const viragePass = (i, over = {}) => ({ number: i + 1, name: VIRAGE_PASSES[i], dir: `pass_0${i + 1}_${VIRAGE_PASSES[i]}`, verified: true, avg_fps: 58.4 - i * 2.3, low1_fps: 41.2 - i * 1.6, p99_ms: 22.4 + i * 1.3, stutters: 2 + i, over_50: i % 3, seal: 'CUSTOM / UNRANKED', report: true, ...over });
  const virageRun = (id, check, more = {}) => virageView({ engine: 'classic', console: 'series-s', kind: 'portwatch', id, ended: true, ...more }, more.ended === false ? 'cut' : 'ended', { check });
  const virageRuns = (which) => {
    const all = VIRAGE_PASSES.map((_, i) => viragePass(i));
    const good = virageRun('good', { completed: true, validated: true, reasons: [], fg: 'off', passes: all });
    if (which === 'done') return [good];
    if (which === 'many') return [good, virageRun('old', good.check, { engine: 'native', created: now - 90000 })];
    if (which === 'invalid') return [virageRun('invalid', { completed: true, validated: false, reasons: ['verify:3:csv_sha256 the CSV differs from the recorded hash', 'render:0:960x540'], fg: 'unverified', passes: all.map((p, i) => (i === 2 ? viragePass(i, { verified: false, avg_fps: null, low1_fps: null, p99_ms: null, stutters: null, over_50: null }) : p)) })];
    if (which === 'cut') return [virageRun('cut', { completed: false, validated: false, reasons: ['cut:0', 'missing:4', 'missing:5', 'missing:6', 'missing:7'], fg: 'unverified', passes: all.map((p, i) => (i > 2 ? viragePass(i, { verified: false, avg_fps: null, low1_fps: null, p99_ms: null, stutters: null, over_50: null, report: false }) : p)) }, { ended: false })];
    if (which === 'error') return [virageRun('error', { completed: false, validated: false, reasons: ['missing:1'], fg: 'unverified', passes: [viragePass(0, { verified: false, report: false })] }, { kind: 'quick', error: q.get('code') || 'virage:not_loaded' })];
    return [];
  };
  // ?gen=, ?fg= and ?vsync: SUSPECT NATIVE's frame generator, its multiplier and its Tearing off; ?sync: its sync interval at 1; ?others: another maker's unlocker; ?mfgoff: its MFG Unlocker off, ?nosl: what keeps Streamline out; ?nvfiles: NVIDIA's files alone; ?hz=: the screen's rate; ?limit=: its frame limit.
  const nativeValues = { resolution: '1920x1080', lighting_quality: 'high', frame_generation: q.get('fg') || '2x', frame_generator: q.get('gen') ?? 'mvfg', tearing: q.has('vsync') ? '0' : '', sync_interval: q.has('sync') ? '1' : '', frame_rate: q.get('limit') || '', pc_controls: q.get('keys') === 'off' ? 'external' : '' };
  let nativeConsole = '', nativeBefore = null;
  // What SUSPECT NATIVE's recommendation would change, one of each reason; ?nocard: there is no card to go by.
  const NATIVE_BEST = [['console', 'series-s', 'memory'], ['resolution', '1920x1080', 'screen'], ['upscaler', 'dlss', 'card'], ['ray_tracing', 'off', 'rays'], ['frame_generation', 'off', 'fg'], ['crowd_density', '50%', 'processor'], ['lighting_quality', '', 'console']];
  const nativeBest = () => (q.has('nocard') ? null : NATIVE_BEST.map(([id, value, why]) => ({ id, was: id === 'console' ? nativeConsole || (q.has('series-x') ? 'series-x' : 'series-s') : nativeValues[id] || '', value, why })).filter((c) => c.was !== c.value));
  const nativeOptions = () => ({ path: 'C:\\...\\settings.ini', running: q.has('running'), undo: !!nativeBefore, undo_recommended: !!nativeBefore?.recommended, recommended: nativeBest(), ps5_on: nativeValues.upscaler === 'dlss', ps5_short: false, ps5_x: q.has('series-s'), s_x: q.has('series-x'), s_size: nativeValues.resolution === '3840x2160' ? '1920x1080' : '', console: nativeConsole, fsr_frames: series < 40, unlocker: series < 40 && !!unlocker?.there && !q.has('mfgoff') && /^v?3\.2/.test(nativeHas.version), unlocker_off: q.has('mfgoff'), streamline: !q.has('nosl'), rtx40: series !== 40 || q.has('others') ? '' : q.has('mfgoff') || !/^v?3\.2/.test(nativeHas.version) ? 'off' : q.has('sync') ? 'vsync' : 'on', rows: [
    ['upscaler', 'nvidia', 'upscaling', ['off', 'dlss', 'fsr', 'xess'], 'frame_reset'], ['resolution', 'display', 'screen', ['3840x2160', '3840x1200', '3840x1080', '1920x1080'], 'restart'], ['frame_rate', 'display', 'limits', ['30', '60', 'unlimited'], ''], ['sync_interval', 'display', 'limits', ['1', '2', '3', '4'], 'frame_reset'], ['tearing', 'display', 'limits', ['1', '0'], 'restart'],
    ['texture_detail', 'graphics', 'detail', ['full', '1 level down', '2 levels down'], 'live'], ['aniso', 'graphics', 'detail', ['16', '8', '0'], 'restart'], ['lighting_quality', 'graphics', 'raw', ['low', 'medium', 'high', 'ultra'], 'live'],
    ['crowd_density', 'performance', 'world', ['0%', '50%', '100%'], 'live'],
    ['frame_generation', 'nvidia', 'fg', ['off', '2x', '3x', '4x', '5x', '6x'], 'live'], ['frame_generator', 'nvidia', 'fg', ['dlss', 'fsr', 'xess', 'mvfg'], 'live'],
    ['mod_keys', 'mods', 'keys', ['1', '0'], 'restart'], ['f10_key', 'mods', 'keys', ['1', '0'], 'restart'], ['pc_controls', 'mods', 'keys', ['truekeys', 'suspect', 'external'], 'restart'],
  ].map(([id, page, section, choices, when]) => ({ id, page, section, choices, when, value: nativeValues[id] || '' })) });
  // SUSPECT NATIVE's keys: a few of each part, as `native_keys.rs` answers them. ?keys=none: it has not started yet; ?keys=off: another program has the keyboard.
  const KEY_ROWS = [['walk_up', 'foot', 'foot', 'W'], ['sprint', 'foot', 'foot vehicle', 'LShift'], ['cover', 'foot', 'foot', 'Q'], ['reload', 'foot', 'foot', 'R'], ['melee', 'foot', 'foot', 'R'], ['holster', 'foot', 'foot', 'X'], ['weapon_prev', 'foot', 'foot', 'WheelUp'], ['weapon_1', 'foot', 'foot', '1'], ['phone', 'foot', 'foot vehicle', 'N'],
    ['accelerate', 'vehicle', 'vehicle', 'W'], ['radio', 'vehicle', 'vehicle', 'Q'], ['station_prev', 'vehicle', 'vehicle', 'Comma'], ['lean_forward', 'vehicle', 'vehicle', 'Num8', ['LShift'], 'vehicle'], ['view', 'camera', 'foot vehicle', 'V'], ['behind', 'camera', 'foot vehicle', 'C', ['Mouse3'], 'foot'], ['shoulder', 'camera', 'foot', 'X'], ['menu_accept', 'menu', 'menu', 'Space', ['Enter', 'Mouse1'], 'menu'], ['pause', 'menu', 'foot vehicle', 'Esc', ['P'], 'foot vehicle']];
  const KEY_CODES = [...'0123456789ABCDEFGHIJKLMNOPQRSTUVWXYZ'].map((name) => ({ code: name.charCodeAt(0), name, sign: '' })).concat([['Mouse1', 1], ['Mouse2', 2], ['Mouse3', 4], ['Mouse4', 5], ['Mouse5', 6], ['Tab', 9], ['Enter', 13], ['CapsLock', 20], ['Space', 32], ['Left', 37], ['Up', 38], ['Right', 39], ['Down', 40], ['Num5', 101], ['Num8', 104], ['LShift', 160], ['RShift', 161], ['LCtrl', 162], ['RCtrl', 163], ['LAlt', 164], ['RAlt', 165], ['Comma', 188, ','], ['Grave', 192, 'Ñ']].map(([name, code, sign = '']) => ({ code, name, sign })));
  let keysNow = Object.fromEntries(KEY_ROWS.map(([id, , , key, also = []]) => [id, { key, also }])), keysBefore = null;
  const nativeKeys = () => {
    const missing = q.get('keys') === 'none';
    const rows = KEY_ROWS.map(([id, group, uses, stock, stand = [], at = '']) => ({ id, group, uses: uses.split(' '), ...keysNow[id], stock, at: at.split(' ').filter(Boolean), lost: stand.some((k) => k !== keysNow[id].key && !keysNow[id].also.includes(k)), wheel: id.includes('weapon_') }));
    const other = { foot: ['K', 'LAlt', 'Space', 'Tab'], menu: ['Delete'], vehicle: ['LAlt'] };
    for (const r of rows) for (const at of r.at) other[at].push(...r.also);
    return { path: 'C:\\...\\truekeys.ini', missing, undo: !!keysBefore, rows: missing ? [] : rows, other: missing ? {} : other, keys: KEY_CODES };
  };
  const keysChange = ({ changes }) => {
    keysBefore = keysNow;
    keysNow = { ...keysNow };
    for (const { id, key, drop } of changes) {
      const [, , , stock, stand = []] = KEY_ROWS.find((r) => r[0] === id), now = keysNow[id];
      const also = (!drop && key === stock ? stand : now.also).filter((k) => k !== key);
      keysNow[id] = { key: drop ? now.key : key, also };
    }
    return nativeKeys();
  };
  const answers = {
    settings_view: view, settings_change: ({ changes }) => { for (const c of changes) set(c.id, c.value); undo = ['change', changes.map((c) => c.id)]; return view(); }, settings_reset: ({ ids, every }) => { for (const r of rows) if (every || ids.includes(r.id)) set(r.id, null); if (every || ids.includes('controls.preset')) { set('controls.preset', 'classic'); set('controls.keyboard_driving', 'on'); } undo = ['reset', ids]; return view(); },
    // ?pckeys: who played before the keys of a PC and never chose any.
    controls_look: () => { const word = (id) => rows.find((r) => r.id === id)?.value; return { mode: word('controls.kbm_enabled') === 'off' ? 'pad' : word('controls.prompts') === 'keys' ? 'keys' : 'auto', prompts: word('controls.prompts'), offer: q.has('pckeys') && !config.keys_told }; },
    settings_undo: () => { undo = null; return view(); }, old_keys_bring: () => { undo = ['keys', ['controls.preset', 'controls.bindings.jump']]; return view(); }, settings_seen: view, settings_variable: ({ name, value }) => { const at = variables.findIndex(([k]) => k === name); if (at >= 0) variables.splice(at, 1); if (value != null) variables.push([name, value]); return view(); },
    preset_apply: view, preset_forget: view, preset_save: ({ name }) => { own.push({ name, kind: 'own', options: 12 }); return { name, options: 12, left: [] }; }, preset_import: () => ({ name: 'Imported', options: 4, left: ['controls.kbm_enabled'] }), preset_export: () => null,
    share_make: () => ({ code: SHARED, left: q.has('rich') ? ['graphics.game.hud_scale'] : [], fixed: q.has('rich') ? ['graphics.upscaler'] : [] }),
    share_look: ({ text }) => {
      if (!/VS1/i.test(text)) throw 'share_none';
      const changes = [{ key: 'graphics.upscaler', now: 'dlss', then: 'fsr' }, { key: 'suspect.crowd_density', now: '100%', then: '50%' }, { key: 'graphics.game.hud_placement', now: 'default', then: 'screen edges' }];
      return { changes: text.includes(SHARED) ? [] : changes, kept: q.has('rich') ? ['graphics.ray_reconstruction', 'graphics.game.rr_preset'] : [], unknown: q.has('rich') ? 2 : 0 };
    },
    share_use: () => { set('graphics.upscaler', 'fsr'); set('suspect.crowd_density', '50%'); undo = ['share', ['graphics.upscaler', 'suspect.crowd_density']]; return view(); },
    // ?import: other launchers on this PC, one of them with a broken file; ?import=keys: its keys went by the game's own setting; ?import=changed: something moved meanwhile;
    // ?import=many: sixty options; ?import=slow: the looks without the picture, and the import, take their time; ?import=empty: one with nothing that has a place here.
    import_find: async ({ asked }) => (q.get('import') === 'slow' && !asked && await new Promise((done) => setTimeout(done, 30)), { offer: q.has('import') && q.get('import') !== 'empty' && !config.import_seen, found: q.get('import') === 'empty' ? [{ source: 'lmb', path: 'L', version: '0.8.1', at: now, problem: '', brings: false }] : q.has('import') && (asked || !config.import_seen) ? [{ source: 'vodka', path: 'V', version: '', at: now - 86400, problem: '', brings: true }, { source: 'lmb', path: 'L', version: '0.8.1', at: now - 9 * 86400, problem: '', brings: true }, { source: 'bogdy', path: 'B', version: '', at: 0, problem: 'import_broken', brings: false }] : [] }),
    import_look: async ({ path, ask }) => {
      if (q.get('import') === 'slow' && !ask.picture) await new Promise((done) => setTimeout(done, 30));
      if (path === 'bad') throw 'import_unknown';
      const asks = q.get('import') === 'keys';
      const picture = [{ key: 'graphics.upscaler', now: 'dlss', then: 'xess' }, { key: 'display.frame_rate', now: '0', then: '60' }, ...(q.get('import') === 'many' ? rows.slice(0, 58).map((r) => ({ key: r.id, now: '', then: '1' })) : [])];
      const keys = ['jump|Space|J', 'melee|R|none', 'headlights|H|', 'cover|Q|Q, Mouse5', 'reload|R|T', 'sprint|Shift|CapsLock', 'map|M|L'].map((k) => k.split('|')).map(([key, was, then]) => ({ key: `controls.bindings.${key}`, now: was, then }));
      const controls = [{ key: 'controls.sensitivity', now: '', then: '1.5' }];
      return { source: path === 'L' ? 'lmb' : path === 'V' ? 'vodka' : 'file', version: path === 'L' ? '0.8.1' : '', at: now - 86400, changes: [...(ask.picture ? picture : []), ...(ask.controls ? controls : [])], kept: ask.picture && q.has('rich') ? ['graphics.dlss_preset'] : [],
        left: [{ old: 'perf_alerts', value: 'always', why: 'none' }, { old: 'panel_opacity', value: '65%', why: 'value' }], keys: { there: true, asks, whole: false, changes: ask.controls && (!asks || ask.pad) ? keys : [] }, game: { there: true, path: 'E:\\Games\\Example VI', ours: !!config.game_dir }, notes: q.has('rich') ? ['newer', 'lines', 'options_broken', 'data_elsewhere', 'keys_elsewhere', 'file_broken'] : [], stamp: JSON.stringify(ask) };
    },
    import_use: async ({ ask, stamp }) => {
      if (q.get('import') === 'slow') await new Promise((done) => setTimeout(done, 30));
      if (stamp !== JSON.stringify(ask) || q.get('import') === 'changed') throw 'import_changed';
      if (ask.picture) { set('graphics.upscaler', 'xess'); set('display.frame_rate', '60'); }
      config.import_seen = true;
      if (ask.game) config.game_dir = 'E:\\Games\\Example VI';
      undo = ['import', ['graphics.upscaler', 'display.frame_rate']];
      return view();
    },
    snapshots_list: () => (q.has('rich') ? [{ id: '2-0', made: now - 600, kind: 'settings', note: '', sha256: '', differs: [{ key: 'graphics.upscaler_mode', now: 'balanced', then: '' }, { key: 'display.vsync', now: 'false', then: 'true' }] }, { id: '1-0', made: now - 90000, kind: 'own', note: 'Before the trip', sha256: '', differs: [] }] : []), snapshot_make: () => ({}), snapshot_restore: () => null, snapshot_remove: () => null, settings_file_show: () => null,
    pc_notices: () => (q.has('bad') || q.has('rich') ? [{ code: 'power_saver', level: 'warn', value: '', open: 'power' }, { code: 'hags', level: 'warn', value: '', open: 'graphics' }, { code: 'developer_mode', level: 'info', value: '', open: 'developer' }, { code: 'ram_speed', level: 'info', value: '2133', open: '' }, { code: 'driver_old', level: 'warn', value: '572.42', open: '' }] : []), open_windows_page: () => null,
    large_pages_state: () => ({ status: q.has('bad') ? 'admin_start' : q.has('rich') ? 'missing' : 'ready', granted: false, right: 'SeLockMemoryPrivilege' }), large_pages_allow: () => ({ status: 'missing', granted: true, right: 'SeLockMemoryPrivilege' }),
    pagefile_state: () => (q.has('rich') ? { status: 'low', ram_mb: 16309, commit_mb: 18432, wanted_mb: 24576, now: ['?:\\pagefile.sys'], change: { drive: 'C', initial_mb: 16384, max_mb: 32768 }, full: null } : q.has('bad') ? { status: 'low', ram_mb: 8192, commit_mb: 12288, wanted_mb: 24576, now: [], change: null, full: { drive: 'C', free_mb: 20480, needed_mb: 40960 } } : { status: 'ok', ram_mb: 32768, commit_mb: 40960, wanted_mb: 24576, now: [], change: null, full: null }), pagefile_fix: () => null,
    achievements_list: () => ({ items: [trophy(1, 'First steps', 'bronze', 100), trophy(2, 'Halfway', 'silver', 50), trophy(3, 'The ending', 'gold', 0, { hidden: true, max: 1, count: 0 }), trophy(4, 'Everything', 'mythic', 100, { imported: true, unlocked_at: null })], unlocked: 2, total: 58, gamerscore: 30, max_gamerscore: 1000, all_done: false, hide_secrets: true, own_catalog: q.has('rich'), notifier: q.has('rich') ? 'ViceTrack.dll' : null, broken: q.has('bad') }), achievements_import: () => ({ added: 2, raised: 1, read: 9, from: [] }), achievements_reset: () => ({ copy: '', cleared: true }),
    shader_cache_state: () => ({ path: boot().cache, chosen: q.has('rich'), bytes: 9.1e9, files: 40, parts: [{ name: 'shaders', bytes: 5.2e9 }, { name: 'game_data', bytes: 3.9e9 }], free_gb: 212, left: q.has('rich') ? 2.1e9 : null, beside: 'C:\\Users\\You\\Games' }), shader_cache_clear: () => 5.2e9, shader_cache_move: () => 9.1e9,
    nvidia_model_find: ({ open }) => {
      // (cut, cut-sha: a limit ended the search before all was looked at; write, full: the copy could not be written;
      // throw: the command itself fails)
      const how = q.get('find');
      if (how === 'throw') throw 'Access is denied. (os error 5)';
      if (!how) found = open ? 'open' : 'model';
      const [cut, none, failed] = [!!how && how.startsWith('cut'), how === 'none' || how === 'cut', how === 'write' || how === 'full'];
      return { what: !how ? 'placed' : none ? 'none' : failed ? 'failed' : 'refused', place: none ? '' : 'downloads', why: how && !none ? how.replace('cut-', '') : '', open, cut };
    },
    // ?made: the launcher prepares the openNR build, and has it chosen; ?auto: the launcher's own search finds it; ?drop=none|sha|size: what comes of what is dropped (else it is taken).
    nvidia_model_auto: ({ open }) => {
      if (q.has('made')) {
        found = 'open';
        rows.find((r) => r.id === 'suspect.neural_rendering_route').value = 'opennr';
        return { what: 'made', place: '', why: '', open };
      }
      if (!q.has('auto')) return { what: 'none', place: '', why: '', open };
      found = open ? 'open' : 'model';
      return { what: 'placed', place: 'downloads', why: '', open };
    },
    nvidia_model_take: ({ open }) => {
      const how = q.get('drop');
      if (!how) found = open ? 'open' : 'model';
      return { what: !how ? 'placed' : how === 'none' ? 'none' : 'refused', place: how === 'none' ? '' : 'given', why: how && how !== 'none' ? how : '', open };
    },
    mfg_state: () => ({ installed: mfg, other: !mfg && q.has('rich') ? 'C:\\...\\versions\\v2.0.0\\mfg\\winmm.dll' : null, use_here: { 20: 'needed', 30: 'needed', 40: 'extra' }[series] || 'no' }), mfg_install: () => ({ file: 'MFGUnlocker.dll', settings: [], settings_failed: '' }), mfg_remove: () => ({ file: 'MFGUnlocker.dll', settings: [['graphics.fg_backend', 'auto']], settings_failed: '' }),
    get_engines: engines, set_engine: ({ engine }) => { active = engine; return engines(); },
    // SUSPECT NATIVE's own options: a few of each page, as `native_settings.rs` answers them.
    native_options: () => nativeOptions(),
    native_options_change: ({ changes }) => { for (const c of changes) nativeValues[c.key] = c.value; return nativeOptions(); },
    native_options_ps5: () => { Object.assign(nativeValues, { upscaler: 'dlss', lighting_quality: 'high' }); return nativeOptions(); },
    native_options_console: ({ which }) => { nativeConsole = which; if (which === 'series-s' && nativeValues.resolution === '3840x2160') nativeValues.resolution = '1920x1080'; return nativeOptions(); },
    native_options_recommended: () => { const all = nativeBest(); nativeBefore = { values: { ...nativeValues }, console: nativeConsole, recommended: true }; for (const c of all) if (c.id === 'console') nativeConsole = c.value; else nativeValues[c.id] = c.value; return nativeOptions(); },
    native_options_reset: () => { nativeBefore = { values: { ...nativeValues }, console: nativeConsole }; for (const key of Object.keys(nativeValues)) delete nativeValues[key]; return nativeOptions(); },
    native_options_undo: () => { for (const key of Object.keys(nativeValues)) delete nativeValues[key]; Object.assign(nativeValues, nativeBefore.values); nativeConsole = nativeBefore.console; nativeBefore = null; return nativeOptions(); },
    // ?badshare: another player's file with nothing for this PC.
    native_share_save: () => null, native_share_read: () => (q.has('badshare') ? { changes: [], kept: ['reflex'], left: 3 } : { changes: [{ key: 'lighting_quality', value: 'low' }, { key: 'aniso', value: '8' }, { key: 'texture_detail', value: '' }], kept: ['reflex'], left: 0 }),
    native_keys: () => nativeKeys(), native_keys_change: keysChange, native_keys_undo: () => { [keysNow, keysBefore] = [keysBefore, keysNow]; return nativeKeys(); },
    // ?nativefiles: NVIDIA's, AMD's and Intel's files for SUSPECT NATIVE are there.
    native_files: () => (q.has('engines') ? { ...nativeFiles } : null), native_fetch: ({ what }) => { nativeFiles[what] = true; return { ...nativeFiles }; },
    native_update: async () => {
      if (!nativeHas.offered) throw 'no_release';
      window.say_?.download?.({ what: 'native', done: 24000000, total: 61000000 });
      if (q.has('slow')) await new Promise((r) => setTimeout(r, 4000));
      Object.assign(nativeHas, { no: nativeHas.no === 'no_engine' ? null : nativeHas.no, offered: false, version: '1.0.1' });
      return engines();
    },
    // (As the program does: the newer one is offered again, and is then not one to go back to.)
    native_back: () => { Object.assign(nativeHas, { version: nativeHas.before, before: '', offered: true }); return engines(); },
    boot: () => { const b = boot(); if (q.has('engines')) b.pc.native_card = nativeCard(b.pc.card); return b; }, save_config: ({ config: c }) => Object.assign(config, c), session_list: () => (q.has('new') ? [] : sessions), report_text: () => '## Version / Versión\n- Suspect preview\n',
    get_checks: () => (q.has('engines') && active === 'native' ? nativeChecks() : q.has('new') ? [{ code: 'gpu', level: 'ok', value: 'NVIDIA GeForce RTX 3070' }, ...gtx16, { code: 'folder', level: 'block', value: '' }, { code: 'no_engine', level: 'block', value: '' }] : [['gpu', 'ok', 'NVIDIA GeForce RTX 3070'], ...gtx16.map(Object.values), ['folder', 'ok', ''], ...(later ? [] : [['prepared', 'ok', '']]), ['nvidia_files', 'info', '12'], ['driver_profile', q.has('noprofile') ? 'warn' : 'ok', ''], ['disk', 'ok', '212'], q.has('rich') ? ['commit', 'warn', '11', '18'] : ['ram', 'warn', '5'], ...(q.has('microcode') ? [['microcode', 'warn', '0x129', '0x12B']] : [])].map(([code, level, value, of = '']) => ({ code, level, value, of }))),
    session_curve: ({ id }) => !sessions.find((s) => s.id === id)?.stats ? [] : Array.from({ length: 600 }, (_, i) => 29 + 4 * Math.sin(i / 30) + ((i * 7919) % 13) / 4 + (i % 151 === 0 ? 120 : 0)),
    session_compare: () => ({ lines: [{ key: 'real_fps', a: 31.2, b: 33.6, change_pct: 7.7, higher_is_better: true }, { key: 'p95_ms', a: 41, b: 39.5, change_pct: -3.7, higher_is_better: false }], different: [['upscaler', 'fsr', 'dlss'], ['graphics.upscaler_mode', 'quality', 'balanced']], same_engine: true, same_driver: true }),
    bench_list: () => [{ plan: { id: 1, name: 'Preview', route: '', variants: [{ name: 'A', set: { SUSPECT_SHADER_PACK_101: '', SUSPECT_COMPACT_TIGHT: '' }, engine: 'v1.0.1', tag: 'v1.0.1-local-283ec7ed', exe_sha256: '283ec7ed' + 'a'.repeat(56) }, { name: 'B', set: { SUSPECT_SHADER_PACK_101: '1', SUSPECT_COMPACT_TIGHT: '1' }, engine: 'v1.0.1', tag: 'v1.0.1-local-283ec7ed', exe_sha256: '283ec7ed' + 'a'.repeat(56) }], order: 'abba', cache: 'warm', skip_s: 60, length_s: 180, driver: '621.47', settings: {}, runs: [0, 1, 1, 0].map((s, i) => ({ side: s, session: i < 3 ? i + 1 : null, stats: i < 3 ? stats(31 + s) : null, excluded: i === 2 ? 'short' : i === 1 ? 'engine' : '', engine: i < 3 ? (i === 1 ? 'v1.0.1-local-0f1e2d3c' : 'v1.0.1-local-283ec7ed') : '', exe_sha256: i < 3 ? (i === 1 ? '0f1e2d3c' : '283ec7ed') + 'a'.repeat(56) : '' })) }, next: 3, results: [{ key: 'real_fps', a: side(31), b: side(32), change_pct: 3.2, verdict: 'few' }, { key: 'p95_ms', a: side(42), b: side(41), change_pct: -2.4, verdict: 'unclear' }] }],
    saves_list: ({ native }) => ({ slots: native && !nativeHas.saves ? [] : [{ name: 'Example game', id: 'a', bytes: 5400000, modified: now - 5000 }], other: q.has('engines') && (native || nativeHas.saves) ? [{ name: 'Example game', id: 'a', bytes: 5400000, modified: now - 90000 }] : [], copies: q.has('new') || native ? [] : [
      ...(q.has('rich') ? [['play-3-0', 'After playing', 'played', 0, 2], ['auto-2-0', 'Before choosing another saved game', 'safety', 0, 2], ['play-2-0', 'After playing', 'played', 1, 2], ['copy-1-0', 'Before the bank', 'own', 1, 1]] : []), ['play-1-0', 'After playing', 'played', 3, 1], ['auto-1-0', 'Before update', 'safety', 9, 1],
    ].map(([id, name, kind, days, slots], i) => ({ id, name, kind, automatic: kind !== 'own', created: Math.floor(new Date(new Date().setHours(0, 30 - i, 0, 0)).setDate(new Date().getDate() - days) / 1000), slots })), failed: q.has('bad') ? 'There is not enough space on the disk. (os error 112)' : '' }),
    // ?ports: other ports on this PC have saved games.
    saves_elsewhere: () => (q.has('ports') ? [{ name: 'VODKA', path: 'C:\\Users\\You\\AppData\\Roaming\\app.skuza.vodka\\data\\7952987A\\saves', slots: 3, modified: now - 7200 }, { name: 'Other', path: 'D:\\Other\\data\\7952987A\\saves', slots: 1, modified: now - 90000 }] : []),
    storage_state: () => ({ caches: [{ id: 'engine', path: '', exists: true, bytes: 9.1e9, files: 1, modified: now, parts: [['shaders', 5.2e9], ['images', 3.9e9]] }], saves: { path: 'C:\\...\\saves', exists: true, bytes: 5e6, parts: [] }, settings: { path: 'C:\\...\\settings.ini', exists: true, bytes: 9000, parts: [] }, settings_toml: { path: 'C:\\...\\suspect.toml', exists: true, bytes: 2000, parts: [] }, backups: 'C:\\Users\\You\\Documents\\Suspect Backups', virage: { path: 'C:\\...\\virage', exists: true, bytes: 8.4e9, parts: [] } }),
    poweroff_count: () => q.get('poweroff') || 'cancelled',
    old_menu: ({ on }) => { mods.menu = on ? 'on' : 'off'; return null; },
    // ?several: of several mods given one after another, `bad.7z` cannot be read and `ask.zip` has something to say.
    mods_look: ({ paths, base }) => {
      if (q.has('several') && paths[0].endsWith('bad.7z')) throw 'mods_archive';
      const look = lookAt(base);
      return q.has('several') && paths[0].endsWith('ask.zip') ? { ...look, outside: 2 } : look;
    },
    mods_add: async ({ base, replace }) => {
      if (q.has('addslow')) await new Promise((r) => setTimeout(r, 4000));
      if (q.has('addfail') && !(replace && q.get('addfail').startsWith('mods_replace'))) throw q.get('addfail');
      const look = lookAt(base);
      mods.mods.push(mod('1798335699', look.name, '', { files: look.files }));
      return { ...look, id: '1798335699', backup: look.replaces.length ? 'C:\\...\\backups\\mods-1798335699' : '' };
    },
    // ?shared: what it turns off is another's too.
    mods_set: ({ id, on }) => { mods.mods.find((m) => m.id === id).on = on; return q.has('shared') && !on ? ['ViceHook.dll'] : []; },
    mods_remove: ({ id }) => { mods.mods.splice(mods.mods.findIndex((m) => m.id === id), 1); return 'C:\\...\\backups\\mods-1798335700'; },
    mods_bring: () => { mods.elsewhere = []; mods.mods.push(mod('radar.asi', 'radar.asi', '', { added: 0 })); return { moved: ['radar.asi'], left: ['old-trainer.asi'] }; },
    // ?song: a song of the player's is there: ten seconds of a low note.
    music_song: () => (q.has('song') ? { name: 'My song with a rather long name, longer than the box is wide', kind: 'audio/wav', from: Number(q.get('from')) || 0, fixed: q.has('fixed') } : null),
    music_remove: () => null, music_from: () => null, game_on: () => (q.has('ongame') && performance.now() > 9000) || extGame(),
    // Contract v4, section 10: the older launcher beside this one is replaced; this one takes its new name (?renamefail=<code>: it cannot).
    launcher_twin_replace: () => { twinGone = true; return null; }, launcher_rename: () => { if (q.has('renamefail')) throw q.get('renamefail'); return new Promise((done) => setTimeout(done, 2500)); },
    home_choose: () => { if (q.has('homefail')) throw q.get('homefail'); return new Promise((done) => setTimeout(done, 2500)); },
    music_bytes: () => {
      const n = 80000, view = new DataView(new ArrayBuffer(44 + n));
      [['RIFF', 0], ['WAVEfmt ', 8], ['data', 36]].forEach(([text, at]) => [...text].forEach((c, i) => view.setUint8(at + i, c.charCodeAt(0))));
      [[4, 36 + n], [16, 16], [24, 8000], [28, 8000], [40, n]].forEach(([at, v]) => view.setUint32(at, v, true));
      [[20, 1], [22, 1], [32, 1], [34, 8]].forEach(([at, v]) => view.setUint16(at, v, true));
      for (let i = 0; i < n; i++) view.setUint8(44 + i, 128 + 12 * Math.sin(i / 12));
      return view.buffer;
    },
    log_problems: () => ({ name: 'example-runtime.log', lines: [] }),
    // ?virage=done|invalid|cut|error|many: runs of VIrage kept (synthetic, like every number here). virage_run starts
    // one, whose events are said by hand (say_.engine) and whose pass is ?pass=<n>.
    virage_list: () => virageRuns(q.get('virage')),
    virage_run: ({ engine, console, kind }) => { virageLive = virageView({ engine, console, kind, id: 'now', ended: false }, 'running', { pass: Number(q.get('pass')) || 0, check: null }); return null; },
    virage_status: () => virageLive, virage_cancel: () => { virageLive = null; return null; }, virage_report: () => null,
    virage_export: ({ id }) => ({ folder: `C:\\Users\\You\\AppData\\Local\\Suspect\\virage\\exports\\${id}`, files: VIRAGE_PASSES.flatMap((n, i) => [`pass_0${i + 1}_${n}/run_01.json`, `pass_0${i + 1}_${n}/series_summary.json`]), incomplete: id.startsWith('cut') }),
    // ?updates=kept|again: newer programs, and what the engine does to the player's shaders.
    update_check: () => ({
      manifest: { channel: config.channel, launcher: { version: '9.0.1', tag: 'v9.0.1', size: 45913600 }, engines: [{ version: '9.0.1', tag: 'v9.0.1', size: 153064047, notes: {} }], native: nativeHas.offered ? { version: '1.0.1', tag: 'native-v1.0.1', size: 61000000 } : null, news: [], links: {} },
      launcher_newer: !q.has('nativeonly'), engine_newer: !q.has('nativeonly'), native_newer: nativeHas.offered, engine_tag: q.has('nativeonly') ? '' : 'v9.0.1', shaders: q.get('updates') ? { 'v9.0.1': q.get('updates') === 'kept' } : {},
    }),
    // ?shortcut: the desktop shortcut is there; ?quick=prepare_first|no_game: the window opened by a start without it (&clean: asked without mods; &going: that start goes on).
    shortcut_look: () => (q.has('shortcut') ? 'Suspect' : null), shortcut_make: () => ({ state: 'created', name: 'Suspect' }), shortcut_remove: () => ({ state: 'removed', name: 'Suspect' }), quick_reason: () => (q.has('quick') ? { why: q.get('quick'), safe: false, clean: q.has('clean'), going: q.has('going') } : null),
  };
  // ?boost=off|smart|custom: Suspect Boost, a PC short of memory (?enough: one with plenty; ?nodata: no figures).
  const boost = { mode: q.get('boost') || 'off', before_play: true, reopen: false, apps: q.has('boost') ? { 'c:\\web\\web.exe': 'Navegador', 'c:\\chat\\chat.exe': 'Chat de voz', 'c:\\old\\old.exe': 'Editor de fotos' } : {} };
  const program = (key, name, ram_mb, vram_mb, more = {}) => ({ key, name, ram_mb, vram_mb, commit_mb: ram_mb, count: 1, shield: '', note: '', cannot: '', chosen: key in boost.apps, ...more });
  answers.boost_look = ({ set } = {}) => {
    if (set) Object.assign(boost, set);
    const none = q.has('nodata'), enough = q.has('enough');
    const list = [program('c:\\web\\web.exe', 'Navegador', 2140, 612, { note: 'browser', count: 14 }), program('c:\\chat\\chat.exe', 'Chat de voz', 684, 218, { note: 'voice' }), program('c:\\music\\music.exe', 'Música', 412, 96, { cannot: 'tray' }), program('c:\\notes\\notes.exe', 'Notas', 180, 0),
      program('c:\\store\\store.exe', 'Tienda', 520, 140, { shield: 'store' }), program('c:\\windows\\explorer.exe', 'Explorador', 240, 88, { shield: 'windows' }), program('c:\\rgb\\rgb.exe', 'Luces', 160, 12, { shield: 'driver' })];
    if (boost.apps['c:\\old\\old.exe']) list.push(program('c:\\old\\old.exe', 'Editor de fotos', 0, 0, { cannot: 'away' }));
    return { ...boost, engine: 'native', elevated: false, short: none || enough ? [] : ['ram', 'vram'], list,
      ram: none ? null : { total_mb: 16310, free_mb: enough ? 10800 : 4870, commit_mb: 14100 },
      card: { name: 'NVIDIA GeForce RTX 3070', integrated: false, total_mb: 8192, used_mb: none ? null : enough ? 640 : 1910, shared_total_mb: 8155, shared_mb: none ? null : 174, by_program: !none && !q.has('igpu') } };
  };
  answers.boost_free = () => ({ what: 'done', short: [], closed: ['Navegador'], left: [{ name: 'Chat de voz', why: 'asks' }], ram_mb: 2011, commit_mb: 2300, vram_mb: 598, took_ms: 1240 });
  // What the window asked for, for the test of its pages.
  window.PREVIEW_CALLS = [];
  window.__TAURI__ = {
    core: {
      invoke: async (name, args) => {
        window.PREVIEW_CALLS.push([name, args]);
        if (window.PREVIEW_LANG != null) config.lang = window.PREVIEW_LANG;
        return structuredClone(await (answers[name] || (() => null))(args || {}));
      },
    },
    event: { listen: async (name, f) => { (window.say_ ??= {})[name] = (payload) => f({ payload }); } },
    window: { getCurrentWindow: () => ({ minimize() {}, toggleMaximize() {}, close() {} }) },
    dialog: { open: async () => null, save: async () => null },
    path: { downloadDir: async () => 'C:\\Users\\You\\Downloads' },
  };
}
