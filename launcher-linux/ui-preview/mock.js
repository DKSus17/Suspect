// SPDX-License-Identifier: GPL-3.0-or-later
// For looking at the window in a browser, without the launcher's backend (`serve.mjs`). Never shipped.
// The numbers are made up, to fill the page; they are not measurements.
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
  const config = { lang: q.get('lang') || 'es', game_dir: q.has('new') ? '' : 'D:\\Games\\Example', selected: '', channel: 'stable', picture: 'series-s', options: { upscaler: 'dlss', upscaler_mode: 'quality' }, vram: { profile: q.get('vram') || 'auto', guard: true, target_pct: 0, kept_mips_mb: 0, stream_budget_mb: 0, card_budget_mb: 0, inflate_cache_mb: 0 }, experiments: {}, skip_intro: true, mod_menu: q.has('menu'), measure: true, dred: false, backups_dir: '', check_updates: true, close_to_game: true, news_seen: '' };
  const onoff = ['off', 'on'];
  // ?own2: an engine after 2.0.0-beta is chosen (?before231: one whose automatic frame generator is FSR, not its own).
  // ?card=20|30|40|50 (?rtx50 too; 30 by default); ?uw: a 21:9 screen; ?dlc: an add-on package found; ?nr: the DLSS 5 model there;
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
  const addons = [{ key: 'ultimate', state: q.has('dlc') ? 'installed' : 'not_found', folder: q.has('dlc') ? 'Game\\DLC\\Ultimate' : '' }, { key: 'vice_city', state: 'unknown_id', folder: '' }];
  // ?radeon: a card only Native runs on (?new: with nothing installed); ?native: Native chosen on the NVIDIA card.
  const radeon = q.has('radeon') ? { name: 'AMD Radeon RX 7800 XT', vram_mb: 16368, budget_mb: 15000, driver: '26.3.1', arch_name: '' } : null;
  const nativeThere = !q.has('new') && (!!radeon || q.has('native'));
  const nativeState = { active: radeon || q.has('native') ? 'native' : 'classic', installed: nativeThere, version: nativeThere ? 'v3.2.2' : '', verdict: 'ok', first_start: q.has('first'), offered: nativeThere ? null : { tag: 'v3.2.2', size: 41692672 } };
  const boot = () => ({
    version: '2.1.0', label: 'v2.1', home: 'C:\\Users\\You\\AppData\\Local\\VIctorySuspect', windows_lang: 'es', config, tier: 8, effective_tier: 8, game_ok: !!config.game_dir, busy: false, running: '',
    pc: { card: { name: { 20: 'NVIDIA GeForce RTX 2070', 30: 'NVIDIA GeForce RTX 3070', 40: 'NVIDIA GeForce RTX 4070', 50: 'NVIDIA GeForce RTX 5080' }[series], vram_mb: rtx50 ? 16303 : 8018, budget_mb: rtx50 ? 15200 : 7250, driver: '621.47', arch_name: { 20: 'Turing', 30: 'Ampere', 40: 'Ada Lovelace', 50: 'Blackwell' }[series] }, hybrid: false, width: screen.width, height: screen.height, refresh: 144, cpu: 'AMD Ryzen 5 5600X 6-Core Processor', cores: 6, threads: 12, ram_mb: 16309, free_ram_mb: 6709,
      hags, features },
    neural_model: q.has('nr'), fsr_runtime: !q.has('nofsr'), mfg_unlocker: unlocker, screen, in_game: inGame, addons,
    suggestion: { tier: 8, picture: 'series-s', options: [['upscaler', 'dlss'], ['upscaler_mode', 'balanced'], ['texture_detail', '1 level down'], ['ray_tracing', 'off'], ['draw_scale', '60%'], ['fps_mode', 'on'], ['reflex', 'on']] },
    options: [row('graphics', 'picture', 'resolution', '1280x720', '1920x1080', '2560x1080', '2560x1440', '3440x1440', '3840x2160', '5120x1440'), row('graphics', 'picture', 'ultrawide', 'auto', 'on', 'off'), row('graphics', 'picture', 'display_mode', 'borderless', 'windowed'), row('graphics', 'picture', 'hdr', 'auto', 'off', 'on'), row('graphics', 'detail', 'texture_detail', 'full', '1 level down', '2 levels down'), row('graphics', 'detail', 'anisotropy', '2x', '4x', '8x', '16x'), row('graphics', 'rt', 'ray_tracing', 'off', 'lite', 'full'), row('graphics', 'effects', 'motion_blur', ...onoff),
      row('nvidia', 'upscaling', 'upscaler', 'off', 'dlss'), row('nvidia', 'upscaling', 'upscaler_mode', 'native', 'ultra quality', 'quality', 'balanced', 'performance', 'ultra performance'), row('nvidia', 'upscaling', 'ray_reconstruction', ...onoff), row('nvidia', 'neural', 'neural_rendering', ...onoff), row('nvidia', 'neural', 'neural_rendering_scale', '100%', '75%', '50%'), row('nvidia', 'latency', 'reflex', 'off', 'on', 'boost'), fgRow,
      row('performance', 'limits', 'frame_rate', '20', '30', '40', '60', '120', 'unlimited'), row('performance', 'limits', 'vsync', ...onoff), row('performance', 'world', 'fps_mode', 'off', 'on', 'max'), row('performance', 'world', 'crowd_density', '25%', '50%', '75%', '100%', '125%'), row('settings', 'game', 'first_person', ...onoff), row('settings', 'game', 'monitor_corner', 'top left', 'top centre', 'top right', 'bottom left', 'bottom right'), row('settings', 'controller', 'ds_triggers', 'on', 'off', 'auto')],
    pictures: ['series-s', 'series-s-upscaled', '1080p-to-1440p', '1080p-upscaled', 'native-1440p', 'series-x'],
    experiments: [['SUSPECT_NV_SKIP_EMPTY_DRAWS', ['1'], 'fps'], ['SUSPECT_NV_CORE_THREADS', ['main', 'busiest'], 'fps'], ['SUSPECT_DSTORAGE_WORKERS', ['4', '6'], 'stutter'], ['SUSPECT_NV_DSTORAGE_PRIORITY', ['above', 'normal', 'below'], 'stutter'], ['SUSPECT_HEAP_KIND_LOCKS', ['1'], 'stutter'], ['SUSPECT_VSYNC_HOLD', ['1'], 'stutter'], ['SUSPECT_NV_RESIDENCY_PRIORITY', ['1'], 'vram'], ['SUSPECT_DLSS_KEEP_SR', ['auto'], 'vram'], ['SUSPECT_ASYNC_COMPUTE', ['0'], 'stability'], ...['SUSPECT_SHADER_PACK_101', 'SUSPECT_STREAM_BUDGET_FIFTHS', 'SUSPECT_COMPACT_TIGHT', 'SUSPECT_KEPT_MIPS_TIGHT', 'SUSPECT_UPLOAD_SPARES_TWO', 'SUSPECT_DSTORAGE_FEW_WORKERS', 'SUSPECT_DSTORAGE_IO_HINT'].map((k, i) => [k, ['1'], i ? 'vram' : 'fps', '1.0.1'])].map(([key, values, aim, since = '']) => ({ key, values, aim, since })),
    profiles: [['current', []], ['shader_pack', ['SUSPECT_SHADER_PACK_101']], ['vram8', ['SUSPECT_STREAM_BUDGET_FIFTHS', 'SUSPECT_COMPACT_TIGHT', 'SUSPECT_KEPT_MIPS_TIGHT', 'SUSPECT_UPLOAD_SPARES_TWO', 'SUSPECT_DSTORAGE_FEW_WORKERS', 'SUSPECT_DSTORAGE_IO_HINT']], ['max', ['SUSPECT_SHADER_PACK_101', 'SUSPECT_STREAM_BUDGET_FIFTHS', 'SUSPECT_COMPACT_TIGHT', 'SUSPECT_KEPT_MIPS_TIGHT', 'SUSPECT_UPLOAD_SPARES_TWO', 'SUSPECT_DSTORAGE_FEW_WORKERS', 'SUSPECT_DSTORAGE_IO_HINT']]].map(([key, keys]) => ({ key, set: Object.fromEntries(keys.map((k) => [k, '1'])) })),
    engine_online: q.has('new') ? { tag: 'v1.0.0', size: 51981190 } : null, engines: q.has('new') ? [] : q.has('v100') ? [engine('v1.0.0')] : [engine('v1.0.1'), engine('v1.0.0')], chosen: q.has('new') ? '' : q.has('v100') ? 'v1.0.0' : 'v1.0.1', own_shaders: q.has('own2'), own_generator: q.has('own2') && !q.has('before231'), prepared: true, nvidia_files: nvidiaFiles, mods: { available: !q.has('nomenu'), placed: q.has('placed'), own: q.has('own') ? ['trainer.asi'] : [] }, last_bad: q.has('bad') ? sessions[1] : null, stable: q.has('stable') ? 1765900000 : null, updates_configured: q.has('updates'), update_failed: null, cache: 'C:\\Users\\You\\AppData\\Local\\VIctorySuspect\\suspect-cache', backups: 'C:\\Users\\You\\Documents\\Suspect Backups',
    quick_command: '"C:\\Users\\You\\Games\\VIctory-Suspect-Launcher.exe" --play',
    ...(q.has('linux') && { os: 'linux', quick_command: '"/home/you/.local/bin/suspect-launcher" --play' }),
    native: nativeState,
    ...(radeon && { chosen: '', engines: [], prepared: false, nvidia_files: null, pc: { card: null, native_card: radeon, hybrid: false, width: 2560, height: 1440, refresh: 165, cpu: 'AMD Ryzen 5 5600X 6-Core Processor', cores: 6, threads: 12, ram_mb: 16309, free_ram_mb: 6709, hags, features: { ...features, verdict: 'no_nvidia' } } }),
  });
  const side = (median) => ({ runs: 2, median, least: median - 0.4, most: median + 0.4 });
  const answers = {
    boot: () => { const b = boot(); b.pc.native_card ??= b.pc.card; return b; }, save_config: ({ config: c }) => Object.assign(config, c), mfg_unlocker_set: ({ path }) => ({ path, there: true, why: '', sha256: '9f2c'.repeat(16), signed: false, signer: '' }), session_list: () => (q.has('new') ? [] : sessions), report_text: () => '## Version / Versión\n- Suspect (NVIDIA Edition) preview\n',
    get_checks: () => (q.has('new') ? [{ code: 'gpu', level: 'ok', value: 'NVIDIA GeForce RTX 3070' }, { code: 'folder', level: 'block', value: '' }, { code: 'no_engine', level: 'block', value: '' }] : [['gpu', 'ok', 'NVIDIA GeForce RTX 3070'], ['folder', 'ok', ''], [q.has('own2') ? 'own_shaders' : 'prepared', q.has('own2') ? 'info' : 'ok', ''], ...(q.has('linux') ? [['umu', 'block', '', 'sudo pacman -Syu --needed umu-launcher'], ['proton', 'ok', 'GE-Proton11-19']] : []), ['nvidia_files', 'info', '12'], ['driver_profile', q.has('noprofile') ? 'warn' : 'ok', ''], ...(config.mod_menu ? [['menu', 'info', '']] : []), ['disk', 'ok', '212'], ['ram', 'warn', '5']].map(([code, level, value, fix = '']) => ({ code, level, value, fix }))),
    session_curve: () => Array.from({ length: 600 }, (_, i) => 29 + 4 * Math.sin(i / 30) + ((i * 7919) % 13) / 4 + (i % 151 === 0 ? 120 : 0)),
    session_compare: () => ({ lines: [{ key: 'real_fps', a: 31.2, b: 33.6, change_pct: 7.7, higher_is_better: true }, { key: 'p95_ms', a: 41, b: 39.5, change_pct: -3.7, higher_is_better: false }], different: [['upscaler', 'fsr', 'dlss']], same_engine: true, same_driver: true }),
    bench_list: () => [{ plan: { id: 1, name: 'Preview', route: '', variants: [{ name: 'A', set: { SUSPECT_SHADER_PACK_101: '', SUSPECT_COMPACT_TIGHT: '' }, engine: 'v1.0.1', tag: 'v1.0.1-local-283ec7ed', exe_sha256: '283ec7ed' + 'a'.repeat(56) }, { name: 'B', set: { SUSPECT_SHADER_PACK_101: '1', SUSPECT_COMPACT_TIGHT: '1' }, engine: 'v1.0.1', tag: 'v1.0.1-local-283ec7ed', exe_sha256: '283ec7ed' + 'a'.repeat(56) }], order: 'abba', cache: 'warm', skip_s: 60, length_s: 180, driver: '621.47', settings: {}, runs: [0, 1, 1, 0].map((s, i) => ({ side: s, session: i < 3 ? i + 1 : null, stats: i < 3 ? stats(31 + s) : null, excluded: i === 2 ? 'short' : i === 1 ? 'engine' : '', engine: i < 3 ? (i === 1 ? 'v1.0.1-local-0f1e2d3c' : 'v1.0.1-local-283ec7ed') : '', exe_sha256: i < 3 ? (i === 1 ? '0f1e2d3c' : '283ec7ed') + 'a'.repeat(56) : '' })) }, next: 3, results: [{ key: 'real_fps', a: side(31), b: side(32), change_pct: 3.2, verdict: 'few' }, { key: 'p95_ms', a: side(42), b: side(41), change_pct: -2.4, verdict: 'unclear' }] }],
    saves_list: () => ({ slots: [{ name: 'Example game', id: 'a', bytes: 5400000, modified: now - 5000 }], copies: [{ id: 'c', name: 'Before update', automatic: true, created: now - 90000, slots: 1 }], other: [{ name: 'Example game', id: 'b', bytes: 5400000, modified: now - 9000 }] }),
    storage_state: () => ({ caches: [{ id: 'engine', path: '', exists: true, bytes: 9.1e9, files: 1, modified: now, parts: [['shaders', 5.2e9], ['images', 3.9e9]] }, { id: 'engine2', path: '', exists: q.has('own2'), bytes: 4.2e9, files: 1, modified: now, parts: [] }], saves: { path: 'C:\\...\\saves', exists: true, bytes: 5e6, parts: [] }, settings: { path: 'C:\\...\\settings.ini', exists: true, bytes: 9000, parts: [] }, backups: 'C:\\Users\\You\\Documents\\Suspect Backups' }),
    import_look: () => ({ there: true, game_dir: 'D:\\Games\\Example', settings: true, saves: true, nvidia_files: true, own_saves: false }), log_problems: () => ({ name: 'example-runtime.log', lines: [] }),
    // ?shortcut: the desktop shortcut is there; ?quick=prepare_first|no_game: the window opened by a start without it (?going: which goes on).
    shortcut_look: () => (q.has('shortcut') ? 'Suspect' : null), shortcut_make: () => ({ state: 'created', name: 'Suspect' }), shortcut_remove: () => ({ state: 'removed', name: 'Suspect' }), steam_add: () => ({ state: q.has('steam_there') ? 'updated' : 'added', accounts: 1 }), quick_reason: () => (q.has('quick') ? { why: q.get('quick'), going: q.has('going') } : null),
  };
  window.__TAURI__ = {
    core: { invoke: async (name, args) => structuredClone((answers[name] || (() => null))(args || {})) },
    event: { listen: async (name, f) => { (window.say_ ??= {})[name] = (payload) => f({ payload }); } },
    window: { getCurrentWindow: () => ({ minimize() {}, toggleMaximize() {}, close() {} }) },
    dialog: { open: async () => null },
  };
}
