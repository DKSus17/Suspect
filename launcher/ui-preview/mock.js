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
  const boot = () => ({
    version: '1.0', home: 'C:\\Users\\You\\AppData\\Local\\VIctorySuspect', windows_lang: 'es', config, tier: 8, effective_tier: 8, game_ok: !!config.game_dir, busy: false, running: '',
    pc: { card: { name: 'NVIDIA GeForce RTX 3070', vram_mb: 8018, budget_mb: 7250, driver: '621.47', arch_name: 'Ampere' }, hybrid: false, width: 1920, height: 1080, refresh: 144, cpu: 'AMD Ryzen 5 5600X 6-Core Processor', cores: 6, threads: 12, ram_mb: 16309, free_ram_mb: 6709,
      features: { verdict: 'ok', dlss: true, dlaa: true, ray_reconstruction: true, reflex: true, frame_generation: 1, frame_generation_why: 'card', ray_tracing: true } },
    suggestion: { tier: 8, picture: 'series-s', options: [['upscaler', 'dlss'], ['upscaler_mode', 'balanced'], ['texture_detail', '1 level down'], ['ray_tracing', 'off'], ['draw_scale', '60%'], ['fps_mode', 'on'], ['reflex', 'on']] },
    options: [row('graphics', 'picture', 'resolution', '1280x720', '1920x1080', '2560x1440', '3840x2160', '3440x1440'), row('graphics', 'picture', 'display_mode', 'borderless', 'windowed'), row('graphics', 'picture', 'hdr', 'auto', 'off', 'on'), row('graphics', 'detail', 'texture_detail', 'full', '1 level down', '2 levels down'), row('graphics', 'detail', 'anisotropy', '2x', '4x', '8x', '16x'), row('graphics', 'rt', 'ray_tracing', 'off', 'lite', 'full'), row('graphics', 'effects', 'motion_blur', ...onoff),
      row('nvidia', 'upscaling', 'upscaler', 'off', 'dlss'), row('nvidia', 'upscaling', 'upscaler_mode', 'native', 'ultra quality', 'quality', 'balanced', 'performance', 'ultra performance'), row('nvidia', 'upscaling', 'ray_reconstruction', ...onoff), row('nvidia', 'latency', 'reflex', 'off', 'on', 'boost'),
      row('performance', 'limits', 'frame_rate', '20', '30', '40', '60', '120', 'unlimited'), row('performance', 'limits', 'vsync', ...onoff), row('performance', 'world', 'fps_mode', 'off', 'on', 'max'), row('performance', 'world', 'crowd_density', '25%', '50%', '75%', '100%', '125%'), row('settings', 'game', 'first_person', ...onoff), row('settings', 'controller', 'ds_triggers', 'on', 'off', 'auto')],
    pictures: ['series-s', 'series-s-upscaled', '1080p-to-1440p', '1080p-upscaled', 'native-1440p', 'series-x'],
    experiments: [['BOGDY_NV_SKIP_EMPTY_DRAWS', ['1'], 'fps'], ['BOGDY_NV_CORE_THREADS', ['main', 'busiest'], 'fps'], ['BOGDY_NV_UPLOAD_PREFILL', ['1'], 'stutter'], ['BOGDY_DSTORAGE_WORKERS', ['4', '6'], 'stutter'], ['BOGDY_NV_DSTORAGE_PRIORITY', ['above', 'normal', 'below'], 'stutter'], ['BOGDY_HEAP_KIND_LOCKS', ['1'], 'stutter'], ['BOGDY_VSYNC_HOLD', ['1'], 'stutter'], ['BOGDY_NV_RESIDENCY_PRIORITY', ['1'], 'vram'], ['BOGDY_DLSS_KEEP_SR', ['auto'], 'vram'], ['BOGDY_ASYNC_COMPUTE', ['0'], 'stability']].map(([key, values, aim]) => ({ key, values, aim })),
    engine_online: q.has('new') ? { tag: 'v1.0.0', size: 51981190 } : null, engines: q.has('new') ? [] : [engine('v1.0.0')], chosen: q.has('new') ? '' : 'v1.0.0', prepared: true, nvidia_files: { present: q.has('files') ? 12 : 0, total: 12, missing: [] }, mods: { included: !q.has('nomenu'), own: q.has('own') ? ['trainer.asi'] : [] }, last_bad: q.has('bad') ? sessions[1] : null, stable: q.has('stable') ? 1765900000 : null, updates_configured: q.has('updates'), update_failed: null, cache: 'C:\\Users\\You\\AppData\\Local\\VIctorySuspect\\suspect-cache', backups: 'C:\\Users\\You\\Documents\\VIctory Suspect Backups',
  });
  const side = (median) => ({ runs: 2, median, least: median - 0.4, most: median + 0.4 });
  const answers = {
    boot, save_config: ({ config: c }) => c, has_link: () => false, session_list: () => (q.has('new') ? [] : sessions), report_text: () => '## Version / Versión\n- VIctory Suspect (NVIDIA Edition) preview\n',
    get_checks: () => (q.has('new') ? [{ code: 'gpu', level: 'ok', value: 'NVIDIA GeForce RTX 3070' }, { code: 'folder', level: 'block', value: '' }, { code: 'no_engine', level: 'block', value: '' }] : [['gpu', 'ok', 'NVIDIA GeForce RTX 3070'], ['folder', 'ok', ''], ['prepared', 'ok', ''], ['nvidia_files', 'info', '12'], ['driver_profile', q.has('noprofile') ? 'warn' : 'ok', ''], ...(config.mod_menu ? [['menu', 'info', '']] : []), ['disk', 'ok', '212'], ['ram', 'warn', '5']].map(([code, level, value]) => ({ code, level, value }))),
    session_curve: () => Array.from({ length: 600 }, (_, i) => 29 + 4 * Math.sin(i / 30) + ((i * 7919) % 13) / 4 + (i % 151 === 0 ? 120 : 0)),
    session_compare: () => ({ lines: [{ key: 'real_fps', a: 31.2, b: 33.6, change_pct: 7.7, higher_is_better: true }, { key: 'p95_ms', a: 41, b: 39.5, change_pct: -3.7, higher_is_better: false }], different: [['upscaler', 'fsr', 'dlss']], same_engine: true, same_driver: true }),
    bench_list: () => [{ plan: { id: 1, name: 'Preview', route: '', variants: [{ name: 'A', set: {}, engine: '' }, { name: 'B', set: { BOGDY_NV_SKIP_EMPTY_DRAWS: '1' }, engine: '' }], order: 'abba', cache: 'warm', skip_s: 60, length_s: 180, driver: '621.47', settings: {}, runs: [0, 1, 1, 0].map((s, i) => ({ side: s, session: i < 3 ? i + 1 : null, stats: i < 3 ? stats(31 + s) : null, excluded: i === 2 ? 'short' : '' })) }, next: 3, results: [{ key: 'real_fps', a: side(31), b: side(32), change_pct: 3.2, verdict: 'few' }, { key: 'p95_ms', a: side(42), b: side(41), change_pct: -2.4, verdict: 'unclear' }] }],
    saves_list: () => ({ slots: [{ name: 'Example game', id: 'a', bytes: 5400000, modified: now - 5000 }], copies: [{ id: 'c', name: 'Before update', automatic: true, created: now - 90000, slots: 1 }] }),
    storage_state: () => ({ caches: [{ id: 'engine', path: '', exists: true, bytes: 9.1e9, files: 1, modified: now, parts: [['shaders', 5.2e9], ['images', 3.9e9]] }], saves: { path: 'C:\\...\\saves', exists: true, bytes: 5e6, parts: [] }, settings: { path: 'C:\\...\\settings.ini', exists: true, bytes: 9000, parts: [] }, backups: 'C:\\Users\\You\\Documents\\VIctory Suspect Backups' }),
    import_look: () => ({ there: true, game_dir: 'D:\\Games\\Example', settings: true, saves: true, nvidia_files: true, own_saves: false }), log_problems: () => ({ name: 'example-runtime.log', lines: [] }),
  };
  window.__TAURI__ = {
    core: { invoke: async (name, args) => structuredClone((answers[name] || (() => null))(args || {})) },
    event: { listen: async (name, f) => { (window.say_ ??= {})[name] = (payload) => f({ payload }); } },
    window: { getCurrentWindow: () => ({ minimize() {}, toggleMaximize() {}, close() {} }) },
    dialog: { open: async () => null },
  };
}
