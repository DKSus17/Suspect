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
  // ?later: an engine with suspect.toml (?running: with the game open; ?rich: presets, copies, changes made in F10 and
  // what came from the earlier engine; ?before231: one whose automatic frame generator is FSR, not its own).
  const later = q.has('later');
  const config = { fsr4xyz_enabled: false, lang: q.get('lang') || 'es', game_dir: q.has('new') ? '' : 'D:\\Games\\Example', selected: '', channel: 'stable', picture: 'series-s', options: { upscaler: 'dlss', upscaler_mode: 'quality' }, vram: { profile: q.get('vram') || 'auto', guard: true, target_pct: 0, kept_mips_mb: 0, stream_budget_mb: 0, card_budget_mb: 0, inflate_cache_mb: 0 }, experiments: {}, skip_intro: true, mod_menu: q.has('menu'), measure: true, dred: false, backups_dir: '', check_updates: true, close_to_game: true, news_seen: '' };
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
  const features = { verdict: 'ok', dlss: true, dlaa: true, ray_reconstruction: true, reflex: true, frame_generation: native, frame_generation_why: native >= 2 ? '' : series >= 40 ? 'hags' : 'card', ray_tracing: true, neural_rendering: rtx50 ? 'native' : 'driver' };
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
  // The Mods page. ?menu: its switch is on; ?vise: the menu is in the engine's folder; ?menuproblem=<code>: what the last
  // start could not do with it; ?radio, ?emotes, ?kerosene: there and on (=off: there; ?keroown: the player's own; ?kerostate=<state>;
  // ?kerohidden; ?kerooutside); ?setup: the radio's setup; ?vehicles; ?own: a mod of the player's.
  const mod = (key) => (q.has(key) ? { state: 'ready', loader: 'VISE', enabled: q.get(key) !== 'off', can_toggle: true } : { state: 'missing', loader: '', enabled: false, can_toggle: false });
  const vise = q.has('vise');
  // The line of the menu before PLAY, as `mods::before_play`: on with its file in the engine, a warning when another
  // program took it, and nothing while it is not there.
  const menuCheck = () => (!config.mod_menu ? [] : (q.get('menuproblem') || '').startsWith('menu_blocked') ? [['menu', 'warn', '']] : vise && !q.get('menuproblem') ? [['menu', 'info', '']] : []);
  const kerosene = mod('kerosene');
  if (q.has('keroown')) Object.assign(kerosene, { state: 'own', can_toggle: false });
  if (q.has('kerostate')) Object.assign(kerosene, { state: q.get('kerostate'), can_toggle: kerosene.enabled });
  const kerosene_info = { ours: q.has('kerosene') && !q.has('keroown'), key: 'F4', hidden: q.has('kerohidden'), outside: q.has('kerooutside') ? 'C:\\Users\\You\\AppData\\Local\\VIctorySuspect\\mods\\ViceHook.dll' : '' };
  const community = { radio: mod('radio'), emotes: mod('emotes'), kerosene, kerosene_info, setup: q.has('setup'), vise_on: vise, shared: vise, vehicles: q.has('vehicles'), licences: vise };
  const addons = [{ key: 'ultimate', state: q.has('dlc') ? 'installed' : 'not_found', folder: q.has('dlc') ? 'Game\\DLC\\Ultimate' : '' }, { key: 'vice_city', state: 'unknown_id', folder: '' }];
  // ?find=none|sha|read|size|nvidia|opennr: what "Look for DLSS 5 on this PC" answers; else it finds the file in Downloads and it is there from then on.
  let found = '';
  const boot = () => ({
    settings_file: q.has('new') ? '' : later ? 'suspect.toml' : 'settings.ini',
    // ?shaders=none|partly: nothing prepared yet, or a first start that has some left to make. ?poweroff=<how the countdown ends>.
    // ?before210: an engine that does not say at the end of a preparation whether everything was saved.
    shaders: q.get('shaders') || '', says_whole: later && !q.has('before210'), own_generator: later && !q.has('before231'),
    version: '2.0.0', label: 'v2.0.0', home: 'C:\\Users\\You\\AppData\\Local\\VIctorySuspect', windows_lang: 'es', config, tier: 8, effective_tier: 8, game_ok: !!config.game_dir, busy: false, running: '',
    pc: { card: { name: { 20: 'NVIDIA GeForce RTX 2070', 30: 'NVIDIA GeForce RTX 3070', 40: 'NVIDIA GeForce RTX 4070', 50: 'NVIDIA GeForce RTX 5080' }[series], vram_mb: rtx50 ? 16303 : 8018, budget_mb: rtx50 ? 15200 : 7250, driver: '621.47', arch_name: { 20: 'Turing', 30: 'Ampere', 40: 'Ada Lovelace', 50: 'Blackwell' }[series] }, hybrid: false, width: screen.width, height: screen.height, refresh: 144, cpu: 'AMD Ryzen 5 5600X 6-Core Processor', cores: 6, threads: 12, ram_mb: 16309, free_ram_mb: 6709,
      hags, features },
    neural_model: q.has('nr') || found === 'model', open_neural: q.has('opennr') || found === 'open', fsr4xyz_available: !q.has('new') && !q.has('v100') && !q.has('nofsr') && !q.has('noint8'), fsr_runtime: !q.has('nofsr'), mfg_unlocker: unlocker, screen, in_game: inGame, addons,
    suggestion: { tier: 8, picture: 'series-s', options: [['upscaler', 'dlss'], ['upscaler_mode', 'balanced'], ['texture_detail', '1 level down'], ['ray_tracing', 'off'], ['draw_scale', '60%'], ['fps_mode', 'on'], ['reflex', 'on']], settings: [['graphics.upscaler_mode', 'balanced'], ['graphics.texture_detail', '1 level down'], ['suspect.fps_mode', 'on'], ['meta.console', 'series-s']] },
    options: [row('graphics', 'picture', 'resolution', '1280x720', '1920x1080', '2560x1080', '2560x1440', '3440x1440', '3840x2160', '5120x1440'), row('graphics', 'picture', 'ultrawide', 'auto', 'on', 'off'), row('graphics', 'picture', 'display_mode', 'borderless', 'windowed'), row('graphics', 'picture', 'hdr', 'auto', 'off', 'on'), row('graphics', 'detail', 'texture_detail', 'full', '1 level down', '2 levels down'), row('graphics', 'detail', 'anisotropy', '2x', '4x', '8x', '16x'), row('graphics', 'rt', 'ray_tracing', 'off', 'lite', 'full'), row('graphics', 'effects', 'motion_blur', ...onoff),
      row('nvidia', 'upscaling', 'upscaler', 'off', 'dlss'), row('nvidia', 'upscaling', 'upscaler_mode', 'native', 'ultra quality', 'quality', 'balanced', 'performance', 'ultra performance'), row('nvidia', 'upscaling', 'ray_reconstruction', ...onoff), row('nvidia', 'neural', 'neural_rendering', ...onoff), row('nvidia', 'neural', 'neural_rendering_scale', '100%', '75%', '50%'), row('nvidia', 'latency', 'reflex', 'off', 'on', 'boost'), fgRow,
      row('performance', 'limits', 'frame_rate', '20', '30', '40', '60', '120', 'unlimited'), row('performance', 'limits', 'vsync', ...onoff), row('performance', 'world', 'fps_mode', 'off', 'on', 'max'), row('performance', 'world', 'crowd_density', '25%', '50%', '75%', '100%', '125%'), row('settings', 'game', 'first_person', ...onoff), row('settings', 'game', 'discord_presence', 'off', 'on'), row('settings', 'game', 'monitor_corner', 'top left', 'top centre', 'top right', 'bottom left', 'bottom right'), row('settings', 'controller', 'ds_triggers', 'on', 'off', 'auto')],
    pictures: ['series-s', 'series-s-upscaled', '1080p-to-1440p', '1080p-upscaled', 'native-1440p', 'series-x'],
    experiments: [['SUSPECT_NV_SKIP_EMPTY_DRAWS', ['1'], 'fps'], ['SUSPECT_NV_CORE_THREADS', ['main', 'busiest'], 'fps'], ['SUSPECT_DSTORAGE_WORKERS', ['4', '6'], 'stutter'], ['SUSPECT_NV_DSTORAGE_PRIORITY', ['above', 'normal', 'below'], 'stutter'], ['SUSPECT_HEAP_KIND_LOCKS', ['1'], 'stutter'], ['SUSPECT_VSYNC_HOLD', ['1'], 'stutter'], ['SUSPECT_NV_RESIDENCY_PRIORITY', ['1'], 'vram'], ['SUSPECT_DLSS_KEEP_SR', ['auto'], 'vram'], ['SUSPECT_ASYNC_COMPUTE', ['0'], 'stability'], ...['SUSPECT_SHADER_PACK_101', 'SUSPECT_STREAM_BUDGET_FIFTHS', 'SUSPECT_COMPACT_TIGHT', 'SUSPECT_KEPT_MIPS_TIGHT', 'SUSPECT_UPLOAD_SPARES_TWO', 'SUSPECT_DSTORAGE_FEW_WORKERS', 'SUSPECT_DSTORAGE_IO_HINT'].map((k, i) => [k, ['1'], i ? 'vram' : 'fps', '1.0.1'])].map(([key, values, aim, since = '']) => ({ key, values, aim, since })),
    profiles: [['current', []], ['shader_pack', ['SUSPECT_SHADER_PACK_101']], ['vram8', ['SUSPECT_STREAM_BUDGET_FIFTHS', 'SUSPECT_COMPACT_TIGHT', 'SUSPECT_KEPT_MIPS_TIGHT', 'SUSPECT_UPLOAD_SPARES_TWO', 'SUSPECT_DSTORAGE_FEW_WORKERS', 'SUSPECT_DSTORAGE_IO_HINT']], ['max', ['SUSPECT_SHADER_PACK_101', 'SUSPECT_STREAM_BUDGET_FIFTHS', 'SUSPECT_COMPACT_TIGHT', 'SUSPECT_KEPT_MIPS_TIGHT', 'SUSPECT_UPLOAD_SPARES_TWO', 'SUSPECT_DSTORAGE_FEW_WORKERS', 'SUSPECT_DSTORAGE_IO_HINT']]].map(([key, keys]) => ({ key, set: Object.fromEntries(keys.map((k) => [k, '1'])) })),
    engine_online: q.has('new') ? { tag: 'v1.0.0', size: 51981190 } : null, engines: q.has('new') ? [] : q.has('v100') ? [engine('v1.0.0')] : [...(later ? [engine('v2.0.0', 'signed')] : []), engine('v1.2.0'), engine('v1.0.0')], chosen: q.has('new') ? '' : later ? 'v2.0.0' : q.has('v100') ? 'v1.0.0' : 'v1.2.0', prepared: true, nvidia_files: nvidiaFiles, mods: { own: q.has('own') ? ['trainer.asi'] : [], problem: config.mod_menu === q.has('menu') ? q.get('menuproblem') || '' : '' }, last_bad: q.has('bad') ? sessions[1] : null, stable: q.has('stable') ? 1765900000 : null, updates_configured: q.has('updates'), update_failed: null, cache: 'C:\\Users\\You\\AppData\\Local\\VIctorySuspect\\suspect-cache' + (later ? '-2' : ''), backups: 'C:\\Users\\You\\Documents\\VIctory Suspect Backups',
    quick_command: '"C:\\Users\\You\\Games\\VIctory-Suspect-Launcher.exe" --play',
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
  const answers = {
    settings_view: view, settings_change: ({ changes }) => { for (const c of changes) set(c.id, c.value); undo = ['change', changes.map((c) => c.id)]; return view(); }, settings_reset: ({ ids, every }) => { for (const r of rows) if (every || ids.includes(r.id)) set(r.id, null); undo = ['reset', ids]; return view(); },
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
    // ?auto: the launcher's own search finds it; ?drop=none|sha|size: what comes of what is dropped (else it is taken).
    nvidia_model_auto: ({ open }) => {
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
    boot, save_config: ({ config: c }) => Object.assign(config, c), session_list: () => (q.has('new') ? [] : sessions), report_text: () => '## Version / Versión\n- VIctory Suspect (NVIDIA Edition) preview\n',
    get_checks: () => (q.has('new') ? [{ code: 'gpu', level: 'ok', value: 'NVIDIA GeForce RTX 3070' }, { code: 'folder', level: 'block', value: '' }, { code: 'no_engine', level: 'block', value: '' }] : [['gpu', 'ok', 'NVIDIA GeForce RTX 3070'], ['folder', 'ok', ''], ...(later ? [] : [['prepared', 'ok', '']]), ['nvidia_files', 'info', '12'], ['driver_profile', q.has('noprofile') ? 'warn' : 'ok', ''], ...menuCheck(), ['disk', 'ok', '212'], q.has('rich') ? ['commit', 'warn', '11', '18'] : ['ram', 'warn', '5'], ...(q.has('microcode') ? [['microcode', 'warn', '0x129', '0x12B']] : [])].map(([code, level, value, of = '']) => ({ code, level, value, of }))),
    session_curve: () => Array.from({ length: 600 }, (_, i) => 29 + 4 * Math.sin(i / 30) + ((i * 7919) % 13) / 4 + (i % 151 === 0 ? 120 : 0)),
    session_compare: () => ({ lines: [{ key: 'real_fps', a: 31.2, b: 33.6, change_pct: 7.7, higher_is_better: true }, { key: 'p95_ms', a: 41, b: 39.5, change_pct: -3.7, higher_is_better: false }], different: [['upscaler', 'fsr', 'dlss'], ['graphics.upscaler_mode', 'quality', 'balanced']], same_engine: true, same_driver: true }),
    bench_list: () => [{ plan: { id: 1, name: 'Preview', route: '', variants: [{ name: 'A', set: { SUSPECT_SHADER_PACK_101: '', SUSPECT_COMPACT_TIGHT: '' }, engine: 'v1.0.1', tag: 'v1.0.1-local-283ec7ed', exe_sha256: '283ec7ed' + 'a'.repeat(56) }, { name: 'B', set: { SUSPECT_SHADER_PACK_101: '1', SUSPECT_COMPACT_TIGHT: '1' }, engine: 'v1.0.1', tag: 'v1.0.1-local-283ec7ed', exe_sha256: '283ec7ed' + 'a'.repeat(56) }], order: 'abba', cache: 'warm', skip_s: 60, length_s: 180, driver: '621.47', settings: {}, runs: [0, 1, 1, 0].map((s, i) => ({ side: s, session: i < 3 ? i + 1 : null, stats: i < 3 ? stats(31 + s) : null, excluded: i === 2 ? 'short' : i === 1 ? 'engine' : '', engine: i < 3 ? (i === 1 ? 'v1.0.1-local-0f1e2d3c' : 'v1.0.1-local-283ec7ed') : '', exe_sha256: i < 3 ? (i === 1 ? '0f1e2d3c' : '283ec7ed') + 'a'.repeat(56) : '' })) }, next: 3, results: [{ key: 'real_fps', a: side(31), b: side(32), change_pct: 3.2, verdict: 'few' }, { key: 'p95_ms', a: side(42), b: side(41), change_pct: -2.4, verdict: 'unclear' }] }],
    saves_list: () => ({ slots: [{ name: 'Example game', id: 'a', bytes: 5400000, modified: now - 5000 }], copies: q.has('new') ? [] : [
      ...(q.has('rich') ? [['play-3-0', 'After playing', 'played', 0, 2], ['auto-2-0', 'Before choosing another saved game', 'safety', 0, 2], ['play-2-0', 'After playing', 'played', 1, 2], ['copy-1-0', 'Before the bank', 'own', 1, 1]] : []), ['play-1-0', 'After playing', 'played', 3, 1], ['auto-1-0', 'Before update', 'safety', 9, 1],
    ].map(([id, name, kind, days, slots], i) => ({ id, name, kind, automatic: kind !== 'own', created: Math.floor(new Date(new Date().setHours(0, 30 - i, 0, 0)).setDate(new Date().getDate() - days) / 1000), slots })), failed: q.has('bad') ? 'There is not enough space on the disk. (os error 112)' : '' }),
    storage_state: () => ({ caches: [{ id: 'engine', path: '', exists: true, bytes: 9.1e9, files: 1, modified: now, parts: [['shaders', 5.2e9], ['images', 3.9e9]] }], saves: { path: 'C:\\...\\saves', exists: true, bytes: 5e6, parts: [] }, settings: { path: 'C:\\...\\settings.ini', exists: true, bytes: 9000, parts: [] }, settings_toml: { path: 'C:\\...\\suspect.toml', exists: true, bytes: 2000, parts: [] }, backups: 'C:\\Users\\You\\Documents\\VIctory Suspect Backups' }),
    poweroff_count: () => q.get('poweroff') || 'cancelled',
    community_state: () => ({ ...community, elsewhere: q.has('elsewhere') ? 'v2.0.1' : '' }), community_set: ({ which, enable }) => { community[which].enabled = enable; return null; },
    community_bundle: ({ action }) => { if (action === 'shared') community.vise_on = community.shared = community.licences = true; return null; },
    community_install: ({ which }) => { Object.assign(community[which], { state: 'ready', loader: 'VISE', enabled: false, can_toggle: true }); if (which === 'kerosene') kerosene_info.ours = true; return null; },
    community_remove: () => { Object.assign(kerosene, { state: 'missing', loader: '', enabled: false, can_toggle: false }); kerosene_info.ours = false; return null; },
    // ?song: a song of the player's is there: ten seconds of a low note.
    music_song: () => (q.has('song') ? { name: 'My song with a rather long name, longer than the box is wide', kind: 'audio/wav', from: Number(q.get('from')) || 0, fixed: q.has('fixed') } : null),
    music_remove: () => null, music_from: () => null, game_on: () => q.has('ongame') && performance.now() > 9000,
    music_bytes: () => {
      const n = 80000, view = new DataView(new ArrayBuffer(44 + n));
      [['RIFF', 0], ['WAVEfmt ', 8], ['data', 36]].forEach(([text, at]) => [...text].forEach((c, i) => view.setUint8(at + i, c.charCodeAt(0))));
      [[4, 36 + n], [16, 16], [24, 8000], [28, 8000], [40, n]].forEach(([at, v]) => view.setUint32(at, v, true));
      [[20, 1], [22, 1], [32, 1], [34, 8]].forEach(([at, v]) => view.setUint16(at, v, true));
      for (let i = 0; i < n; i++) view.setUint8(44 + i, 128 + 12 * Math.sin(i / 12));
      return view.buffer;
    },
    log_problems: () => ({ name: 'example-runtime.log', lines: [] }),
    // ?updates=kept|again: newer programs, and what the engine does to the player's shaders.
    update_check: () => ({
      manifest: { channel: config.channel, launcher: { version: '9.0.1', tag: 'v9.0.1', size: 45913600 }, engines: [{ version: '9.0.1', tag: 'v9.0.1', size: 153064047, notes: {} }], news: [], links: {} },
      launcher_newer: true, engine_newer: true, engine_tag: 'v9.0.1', shaders: q.get('updates') ? { 'v9.0.1': q.get('updates') === 'kept' } : {},
    }),
    // ?shortcut: the desktop shortcut is there; ?quick=prepare_first|no_game: the window opened by a start without it.
    shortcut_look: () => (q.has('shortcut') ? 'VIctory Suspect' : null), shortcut_make: () => ({ state: 'created', name: 'VIctory Suspect' }), shortcut_remove: () => ({ state: 'removed', name: 'VIctory Suspect' }), quick_reason: () => q.get('quick'),
  };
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
  };
}
