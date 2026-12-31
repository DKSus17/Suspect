// SPDX-License-Identifier: GPL-3.0-or-later
// The options of an engine with suspect.toml: its pages are made from the list the engine's own tables give
// (settings_view), never from a list of here. An option this file does not know goes to the page of its group,
// and every one is in "All options".
'use strict';

/** Whether the engine chosen has its settings in suspect.toml. */
const toml = () => S.boot?.settings_file === 'suspect.toml';

/** Where the options go: page, sections in their order, and their options; `*` ends a common beginning. */
const OPTION_PAGES = {
  graphics: [
    ['picture', ['suspect.picture_mode', 'meta.console', 'suspect.ultrawide', 'graphics.scaling_mode', 'graphics.taa', 'display.exposure', 'display.gamma']],
    ['detail', ['graphics.texture_detail', 'graphics.texture_bias', 'suspect.anisotropy', 'graphics.aniso_16', 'graphics.view_distance', 'graphics.lod_scale', 'graphics.water_quality', 'graphics.reflection_quality', 'graphics.volumetrics_quality']],
    ['shadows', ['graphics.directional_shadow_quality', 'graphics.local_shadow_quality', 'graphics.soft_shadows', 'graphics.hair_tile_shadows']],
    ['rt', ['suspect.ray_tracing', 'suspect.host_ray_tracing', 'graphics.rt_ultra', 'graphics.rt_gi_ultra']],
    ['effects', ['graphics.motion_blur*', 'graphics.depth_of_field', 'graphics.vignette', 'graphics.aim_vignette', 'suspect.dark_edges', 'graphics.heatwave']],
    ['fixes', ['graphics.weather_fix', 'graphics.rain_fix', 'graphics.water_disturber_order']],
    ['raw', ['raw_block.*']],
  ],
  display: [
    ['screen', ['display.resolution', 'display.window_mode', 'display.monitor']],
    ['limits', ['display.frame_rate', 'display.background_fps', 'display.vsync', 'display.no_tearing', 'display.sync_interval']],
    ['hdr', ['display.hdr', 'suspect.hdr_with_windows', 'display.hdr_*', 'suspect.game_hdr_*']],
  ],
  nvidia: [
    ['upscaling', ['graphics.upscaler', 'graphics.upscaler_mode', 'graphics.dlss_preset', 'graphics.sharpening', 'graphics.sharpen_mode', 'graphics.ray_reconstruction', 'graphics.rr_*']],
    ['fg', ['graphics.fg_multiplier', 'graphics.fg_backend', 'graphics.fg_camera', 'graphics.mfg_unlocker']],
    ['latency', ['graphics.latency_mode', 'graphics.frame_warp_with_fg', 'suspect.frame_warp_reach']],
    ['neural', ['graphics.dlss_nr*', 'suspect.neural_rendering_*']],
  ],
  performance: [
    ['world', ['suspect.fps_mode', 'suspect.draw_scale', 'suspect.crowd_density', 'suspect.traffic_density']],
    ['memory', ['graphics.vram_limit', 'suspect.texture_thinning', 'suspect.vram_zones', 'graphics.card_budget', 'graphics.stream_budget', 'suspect.kept_textures_mb', 'suspect.inflate_cache_mb', 'graphics.low_memory', 'graphics.nvapi_cvv']],
    ['shaders', ['graphics.prewarm_tier']],
  ],
  controls: [
    ['keyboard', ['controls.kbm_enabled', 'controls.preset', 'controls.keyboard_driving', 'controls.mixed_input', 'controls.prompts', 'suspect.native_*']],
    ['camera', ['controls.first_person', 'controls.first_person_fov', 'controls.pad_first_person']],
    ['controller', ['controls.ds_*', 'suspect.ds_*']],
    ['sticks', ['suspect.left_stick_*', 'suspect.right_stick_*']],
    ['pad', ['suspect.pad_*']],
  ],
  overlay: [
    ['monitor', ['suspect.monitor', 'suspect.monitor_*']],
    ['interface', ['ui.language', 'suspect.menu_key', 'suspect.compare_key', 'ui.pad_chord', 'ui.reduce_motion']],
  ],
  achievements: [['notices', ['achievements.*']]],
  settings: [
    ['start', ['graphics.movies', 'suspect.discord_presence']],
    ['sound', ['suspect.audio_output']],
    ['addons', ['addons.*']],
  ],
  presets: [['presets', ['meta.profile']]],
};
/** The page of an option none of the lists above names, by its group in the engine's table. */
const GROUP_PAGE = { graphics: 'graphics', display: 'display', controls: 'controls', overlay: 'overlay', experimental: 'graphics', before_start: 'settings', advanced: 'graphics', achievements: 'achievements', monitor: 'overlay', game: 'settings', performance: 'performance', ray_tracing: 'graphics', controller: 'controls', picture: 'graphics', memory: 'performance' };

/** The options of each page's first list, chosen together and applied with one press. */
const QUICK_OPTIONS = {
  graphics: ['suspect.picture_mode', 'graphics.texture_detail', 'suspect.ray_tracing', 'graphics.rt_ultra', 'graphics.dlss_nr', 'graphics.view_distance', 'graphics.motion_blur'],
  display: ['display.resolution', 'display.window_mode', 'display.frame_rate', 'display.vsync', 'display.hdr', 'suspect.ultrawide'],
  nvidia: ['graphics.upscaler', 'graphics.upscaler_mode', 'graphics.sharpening', 'graphics.ray_reconstruction', 'graphics.dlss_nr', 'graphics.latency_mode', 'graphics.fg_multiplier'],
  performance: ['suspect.fps_mode', 'suspect.draw_scale', 'suspect.crowd_density', 'suspect.traffic_density', 'graphics.vram_limit'],
};

/** Whether there is something to choose: an option whose only choice is its default is not shown. */
const offered = (row) => !(row.kind === 'choice' && row.choices.length < 2 && row.default !== '');

const matches = (pattern, id) => (pattern.endsWith('*') ? id.startsWith(pattern.slice(0, -1)) : pattern === id);

/** [page, section] of an option. */
function placeOf(row) {
  for (const exact of [true, false]) {
    for (const [page, sections] of Object.entries(OPTION_PAGES)) {
      for (const [section, ids] of sections) if (ids.some((p) => p.endsWith('*') !== exact && matches(p, row.id))) return [page, section];
    }
  }
  return [GROUP_PAGE[row.group] || 'options', 'more'];
}

/** The options of a page as [section, rows], in the order of the lists above. */
function sectionsOf(page, rows = S.view.rows) {
  const found = new Map((OPTION_PAGES[page] || []).map(([section]) => [section, []]));
  for (const row of rows) {
    const [at, section] = placeOf(row);
    if (at !== page || !offered(row)) continue;
    if (!found.has(section)) found.set(section, []);
    found.get(section).push(row);
  }
  for (const [section, ids] of OPTION_PAGES[page] || []) {
    const order = (row) => ids.findIndex((p) => matches(p, row.id));
    found.get(section).sort((a, b) => order(a) - order(b));
  }
  return [...found].filter(([, list]) => list.length);
}

// ---- words ----

const spanish = () => lang === 'es';
const optionById = (id) => S.view?.rows.find((r) => r.id === id);
/** A text of options.js in a language that has a file of its own (options-tr.js), or undefined. */
const theirs = (list, key) => window.OPTION_WORDS?.[lang]?.[list][key];
const wordText = (word) => theirs('words', word) || WORD_TEXT[word]?.[spanish() ? 1 : 0];
const keyText = (action) => theirs('keys', action) || KEY_TEXT[action]?.[spanish() ? 1 : 0];
// The engine's own names say "(Experimental)" where the page has a mark for it.
const optionName = (row) => knownName(row.id) || theirs('options', row.id)?.[0] || OPTION_TEXT[row.id]?.[spanish() ? 0 : 3] || row.label.replace(/ \(Experimental\)$/, '');
// The names here are in English and Spanish, and in Turkish in options-tr.js. The other languages have those that the earlier engines' options share
// with these (`o_`, `v_` of locales.js): the same option or word, never a near one.
const KNOWN_NAMES = { 'display.resolution': 'resolution', 'display.window_mode': 'display_mode', 'display.vsync': 'vsync', 'display.frame_rate': 'frame_rate', 'display.gamma': 'gamma', 'display.hdr': 'hdr',
  'graphics.texture_detail': 'texture_detail', 'graphics.motion_blur': 'motion_blur', 'graphics.depth_of_field': 'depth_of_field', 'graphics.vignette': 'vignette', 'graphics.heatwave': 'heat_haze',
  'graphics.upscaler': 'upscaler', 'graphics.upscaler_mode': 'upscaler_mode', 'graphics.sharpening': 'upscaler_sharpening', 'graphics.fg_backend': 'frame_generator', 'graphics.fg_multiplier': 'frame_generation',
  'suspect.ultrawide': 'ultrawide', 'suspect.anisotropy': 'anisotropy', 'suspect.ray_tracing': 'ray_tracing', 'suspect.picture_mode': 'picture_mode', 'graphics.rt_ultra': 'rt_quality', 'graphics.view_distance': 'view_distance', 'suspect.crowd_density': 'crowd_density', 'suspect.traffic_density': 'traffic_density', 'suspect.draw_scale': 'draw_scale',
  'suspect.ds_strength_left': 'ds_strength_left', 'suspect.ds_strength_right': 'ds_strength_right', 'controls.ds_triggers': 'ds_triggers', 'controls.first_person': 'first_person', 'controls.first_person_fov': 'first_person_fov' };
const KNOWN_WORDS = ['off', 'on', 'auto', 'low', 'medium', 'high', 'borderless', 'windowed', 'balanced', 'quality', 'strong', 'weak', 'blue', 'red', 'amber', 'magenta', 'white', '1 level down', '2 levels down', 'top-left', 'top-right', 'bottom-left', 'bottom-right'];
// The choices that say one of these, whichever option they are of.
const KNOWN_TEXTS = { 'The game’s own': 'opt_games', 'No limit': 'v_unlimited', 'Same as the monitor': 'v_match_monitor', Custom: 'p_custom', Full: 'v_full', Crisp: 'v_crisp', Max: 'v_max', Off: 'v_off', Auto: 'v_auto', Low: 'v_low', High: 'v_high' };
const otherLanguage = () => lang !== 'en' && !spanish();
const knownName = (id) => otherLanguage() && KNOWN_NAMES[id] && say(`o_${KNOWN_NAMES[id]}`);
const knownWord = (word) => otherLanguage() && KNOWN_WORDS.includes(word) && say(`v_${word.replace('-', ' ')}`);
const optionAbout = (row) => theirs('options', row.id)?.[1] || (spanish() ? OPTION_TEXT[row.id]?.[2] : OPTION_TEXT[row.id]?.[1]) || (row.about || '').replace(' (vanilla)', '').replaceAll("'", '’');
/** The name of an option by its id; the id itself when there is none. */
function nameOf(id) {
  const row = optionById(id);
  return row ? optionName(row) : knownName(id) || theirs('options', id)?.[0] || theirs('game', id) || (OPTION_TEXT[id] ? OPTION_TEXT[id][spanish() ? 0 : 3] : GAME_TEXT[id]?.[spanish() ? 1 : 0]) || (has(`n_${id}`) ? say(`n_${id}`) : id);
}
/** The unit as it is written beside a number. */
const unitOf = (row) => ({ fps: 'FPS', refreshes: '' }[row.unit] ?? row.unit);
function wordOf(row, word) {
  if (word === '') return say('opt_games');
  const own = WORD_TEXT[`${row.id}=${word}`], text = own || WORD_TEXT[word];
  if (own && theirs('words', `${row.id}=${word}`)) return theirs('words', `${row.id}=${word}`);
  if (!own && knownWord(word)) return knownWord(word);
  if (otherLanguage() && KNOWN_TEXTS[text?.[0]]) return say(KNOWN_TEXTS[text[0]]);
  if (text) return (!own && theirs('words', word)) || text[spanish() ? 1 : 0];
  if (row.id === 'display.resolution') return word.replace('x', ' × ');
  if (row.id === 'graphics.view_distance') return percent(100 * word);
  if (row.unit === '%' || (row.id === 'graphics.vram_limit' && /^\d+$/.test(word))) return percent(word);
  if (/^\d+%$/.test(word)) return percent(word.slice(0, -1));
  const decimal = /^([-+]?)\d+\.(\d+)$/.exec(word);
  const figure = decimal ? (decimal[1] === '+' ? '+' : '') + num(word, decimal[2].length) : word;
  const unit = row.kind === 'number' ? unitOf(row) : '';
  return unit ? `${figure}${unit === '°' ? '' : ' '}${unit}` : figure;
}
const reasonOf = (why) => theirs('reasons', why) || REASON_TEXT[why]?.[spanish() ? 1 : 0] || why;

// ---- the file ----

/** The options as they are, or null with the error said. */
async function loadView(again) {
  if (again || !S.view) S.view = (await attempt('settings_view')) || null;
  return S.view;
}
/** Runs a command that answers the options as they are after it. */
async function settingsDo(command, args) {
  const view = await attempt(command, args);
  if (view) S.view = view;
  await draw();
  return !!view;
}
// The default is said by taking the key out, but not an add-on's: without its key one found in the game folder is on.
const setOption = async (row, word) => {
  // A layout chosen here answers the offer of the first page too.
  if (row.id === 'controls.preset' && !cfg().keys_told) await keysTold();
  return settingsDo('settings_change', { changes: [{ id: row.id, value: word === row.default && !(row.section === 'addons' && row.kind === 'switch') ? null : word }] });
};
/** What a new install has: it is no change of the player's to take back. */
const PC_KEYS = { 'controls.preset': 'classic', 'controls.keyboard_driving': 'on' };

// ---- one option ----

/** The word for "on" of an option that is only on or off; '' for the others. */
const switchOn = (row) => (row.kind === 'switch' ? 'on' : row.choices?.join() === 'hardware,off' ? 'hardware' : '');
/** The control of an option. `pick(word)` gets what is chosen; `list`: always a list, never buttons side by side. */
function optionControl(row, now, pick, list) {
  const on = switchOn(row);
  if (on) return h('input', { type: 'checkbox', class: 'switch', checked: now === on, onchange: (e) => pick(e.target.checked ? on : 'off') });
  if (row.id === 'display.monitor') {
    const screens = S.view.monitors.map((m) => [m.device, `${m.device.replace(/^\\\\\.\\/, '')} · ${m.width} × ${m.height}${m.primary ? ` · ${say('opt_main_screen')}` : ''}`]);
    const all = [['primary', wordOf(row, 'primary')], ...screens];
    if (!all.some(([device]) => device === now)) all.push([now, now]);
    return h('select', { onchange: (e) => pick(e.target.value) }, all.map(([v, text]) => h('option', { value: v, selected: v === now }, text)));
  }
  if (row.kind === 'text') return h('input', { type: 'text', value: now, maxlength: 512, placeholder: say('opt_none'), onchange: (e) => pick(e.target.value.trim()) });
  if (row.kind === 'number') {
    const fit = (text) => {
      const n = Math.round(Number(text));
      if (row.choices.includes(String(n))) return String(n);
      return String(Math.min(row.max, Math.max(row.min, row.min + Math.round(((Number.isFinite(n) ? n : row.min) - row.min) / row.step) * row.step)));
    };
    if (!row.choices.length && (row.max - row.min) / row.step <= 120) {
      const out = h('output', null, wordOf(row, now));
      const slider = h('input', { type: 'range', min: row.min, max: row.max, step: row.step, 'aria-valuetext': wordOf(row, now), oninput: (e) => { out.textContent = wordOf(row, e.target.value); e.target.setAttribute('aria-valuetext', out.textContent); }, onchange: (e) => pick(fit(e.target.value)) });
      slider.value = now;
      return h('span', { class: 'g-range o-range' }, slider, out);
    }
    // A 0 that stands for something is said in words: the box is empty then.
    const none = WORD_TEXT[`${row.id}=0`] && wordOf(row, '0');
    return h('span', { class: 'o-number', style: `--unit:${unitOf(row).length}` }, h('input', { type: 'number', min: Math.min(row.min, ...row.choices.map(Number)), max: row.max, step: row.step, value: none && now === '0' ? '' : now, placeholder: none, onchange: (e) => pick(fit(e.target.value)) }), unitOf(row) && h('span', { class: 'note' }, unitOf(row)));
  }
  const words = [...(row.default === '' ? [''] : []), ...row.choices];
  // Buttons side by side, unless their words would not fit in the row.
  if (!list && words.length <= 4 && sideBySide(words.map((w) => wordOf(row, w)), 450)) {
    const seg = h('div', { class: 'seg', role: 'group' });
    seg.append(...words.map((w) => h('button', { type: 'button', 'aria-pressed': String(w === now), onclick: () => pick(w) }, wordOf(row, w))));
    return seg;
  }
  return h('select', { onchange: (e) => pick(e.target.value) }, words.map((w) => h('option', { value: w, selected: w === now }, wordOf(row, w))));
}

/** A text as the search compares it: without capitals, accents or the keys' underscores. */
const plain = (text) => text.normalize('NFD').replace(/[\u0300-\u036f]/g, '').toLowerCase().replaceAll('_', ' ').replaceAll('’', "'");

/** The part of a control that takes the name and the focus. */
const inner = (control) => (control.matches('input,select,.seg') ? control : control.querySelector('input'));

/** What an option says besides what it does: [text, warning] each. */
function optionNotes(row) {
  const notes = [];
  if (row.refused != null) notes.push([say('opt_refused', row.refused, wordOf(row, row.default)), true]);
  if (row.overridden_by) notes.push([say('opt_overridden', row.overridden_by), true]);
  if (row.no_use) notes.push([say(`opt_no_use_${row.no_use}`), true]);
  else if (row.idle) {
    const other = optionById(row.idle[0]);
    notes.push([say('opt_idle', nameOf(row.idle[0]), other ? wordOf(other, row.idle[1]) : row.idle[1]), false]);
  }
  if (row.short_of_memory) notes.push([say('opt_memory'), row.value !== 'off']);
  if (row.id === PICTURE_MODE) notes.push(...modeSizes());
  if (row.set && row.default !== 'default' && row.kind !== 'text' && !switchOn(row)) notes.push([say('opt_default', wordOf(row, row.default)), false]);
  return notes;
}

/** Until when a change waits: "" for one that is seen at once. */
const optionWhen = (row) => (row.launcher_only || row.when === 'restart' ? 'opt_restart' : row.when === 'frame_reset' ? 'opt_reset' : '');

function optionLine(row, extra) {
  const set = row.set && PC_KEYS[row.id] !== row.value;
  const control = optionControl(row, row.value, (word) => setOption(row, word));
  const to = inner(control);
  to.setAttribute('aria-label', optionName(row));
  to.dataset.focus = row.id;
  const when = optionWhen(row);
  const name = h('div', { class: 'name' }, row.id.startsWith('suspect.pad_') ? wordOf(row, row.default) : optionName(row), when && [' ', h('span', { class: 'tag', title: say(`${when}_t`) }, say(when))],
    row.tier === 'experimental' && [' ', h('span', { class: 'tag warn' }, say('opt_experimental'))]);
  // What each button of the controller is for is said once, over all of them.
  const about = row.id.startsWith('suspect.pad_') || optionAbout(row) === `${optionName(row)}.` ? '' : optionAbout(row);
  const line = h('div', { class: `opt o-line ${set ? 'set' : ''} ${row.idle || row.no_use ? 'idle' : ''}`, 'data-option': row.id },
    h('div', null, name, about && h('div', { class: 'hint' }, about),
      optionNotes(row).map(([text, warn]) => h('div', { class: `hint o-note ${warn ? 'warn-t' : ''}` }, text)), extra),
    h('div', { class: 'o-control' }, control, set && h('button', { type: 'button', class: 'o-back', title: say('opt_back'), 'aria-label': `${say('opt_back')}: ${optionName(row)}`, onclick: () => settingsDo('settings_reset', { ids: [row.id], every: false }) }, '↺')));
  line.search = plain(`${optionName(row)} ${row.label} ${row.id} ${optionAbout(row)}`);
  return line;
}

/** Rows that wait while the game is open: the engine is the one that writes the file then. */
const optionRows = (rows, extra = {}) => h('fieldset', { class: 'o-rows', disabled: S.view.running }, rows.map((row) => optionLine(row, extra[row.id])));

const sectionTitle = (section) => say(`sec_${section}`);
/** A page's sections as panels; `below`: what goes under the rows of one ({section: nodes}). */
function optionPanelsOf(page, below = {}) {
  // The picture mode has its cards (picturePanel).
  return sectionsOf(page, S.view.rows.filter((r) => r.id !== PICTURE_MODE)).map(([section, rows]) => (section === 'raw' ? rawPanel(rows) : panel(sectionTitle(section), has(`sec_${section}_sub`) && say(`sec_${section}_sub`), optionRows(rows), below[section])));
}

/** The game's own fields, behind a switch: most were never tried, and some do nothing. */
function rawPanel(rows) {
  const set = rows.filter((r) => r.set).length;
  const open = !!S.raw;
  return panel(sectionTitle('raw'), say('sec_raw_sub'),
    optionRow(say('opt_show_raw'), set ? say('opt_raw_set', set) : null, h('input', { type: 'checkbox', class: 'switch', checked: open, 'data-focus': 'raw', onchange: (e) => { S.raw = e.target.checked; draw(); } })),
    open && optionRows(rows));
}

const optionReset = (page) => btn(say('reset_page'), () => {
  S.draft = null;
  return settingsDo('settings_reset', { ids: sectionsOf(page).flatMap(([, rows]) => rows.map((r) => r.id)), every: false });
}, 'quiet', { disabled: S.view.running });

const runningNote = () => h('div', { class: 'callout', role: 'status', style: 'margin-bottom:2vh' }, say('opt_running'));
/** What has to be said before the options: the game is open (`said`: the page says so already), or its menu changed some of them. */
function optionNews(said) {
  const v = S.view;
  // (Another page was asked for meanwhile and the options were let go: this one is not drawn.)
  if (!v) return [];
  const line = (o) => {
    const row = optionById(o.id);
    const keys = o.id.startsWith('controls.bindings');
    // A key that the file does not name is the one the action had from the start.
    const word = (w) => (row ? wordOf(row, w) : keys && w.toLowerCase() === 'none' ? say('opt_no_key') : wordText(w.toLowerCase()) || w || say(keys ? 'v_default' : 'opt_games'));
    return h('li', { class: 'info-c' }, icon('info'), h('span', null, `${row ? optionName(row) : keys ? say('opt_key_of', keyText(o.label.toLowerCase()) || o.label) : o.label}: ${word(o.before)} → ${word(o.after)}`));
  };
  return [v.running && !said && h('div', { class: 'callout', role: 'status' }, say('opt_running')),
    v.outside.length > 0 && h('section', { class: 'panel o-news' }, h('h2', null, say('opt_outside')), h('ul', { class: 'checks' }, v.outside.slice(0, 12).map(line)),
      v.outside.length > 12 && h('p', { class: 'note' }, say('opt_and_more', v.outside.length - 12)), h('div', { style: 'margin-top:12px' }, btn(say('ok'), () => settingsDo('settings_seen'))))];
}

// ---- the first list of a page ----

/** What keeps DLSS 5 from running on this PC, beside its switch; '' for nothing. */
function dlss5Note() {
  const { open_neural, neural_model, pc } = S.boot;
  const kind = pc.features.neural_rendering, open = kind === 'driver';
  if (!kind) return say('cap_no');
  if (!(open ? open_neural : neural_model)) return say('nr_missing');
  return open && optionById('suspect.neural_rendering_route')?.value !== 'opennr' ? say('nrf_open_next') : '';
}

/** The main options of a page, chosen together: nothing is written until "Apply". */
function optionEditor(page) {
  const draft = (S.draft ??= {});
  const rows = QUICK_OPTIONS[page].map(optionById).filter(Boolean);
  const note = h('div', { class: 'g-notes', 'aria-live': 'polite' });
  const notes = () => {
    const device = draft['display.monitor'] ?? optionById('display.monitor')?.value, screens = S.view?.monitors ?? [];
    const { width, height } = [screens.find((m) => m.device === device), screens.find((m) => m.primary), S.boot.screen].find((m) => m?.width) ?? {};
    const [w, y] = String(draft['display.resolution'] ?? optionById('display.resolution')?.value ?? '').split('x').map(Number);
    const mode = !draft['display.resolution'] && draft[PICTURE_MODE];
    note.textContent = page === 'display' && width && (w > width || y > height) ? say('pro_driver') : (mode && modeSize(mode)?.[0]) || '';
  };
  const lines = rows.map((row) => {
    const control = optionControl(row, draft[row.id] ?? row.value, (word) => {
      if (word === row.value) delete draft[row.id];
      else draft[row.id] = word;
      notes();
      ready();
    }, true);
    inner(control).setAttribute('aria-label', optionName(row));
    const why = row.id === 'graphics.dlss_nr' && dlss5Note();
    return h('label', { class: 'g-row' }, h('span', null, optionName(row), why && h('span', { class: 'note', style: 'display:block' }, why)), control);
  });
  const apply = async () => {
    const changes = Object.entries(draft).map(([id, word]) => ({ id, value: word === optionById(id)?.default ? null : word }));
    const view = changes.length ? await attempt('settings_change', { changes }) : S.view;
    if (!view) return;
    [S.view, S.draft] = [view, null];
    await draw();
    toast(say('done'));
  };
  // It lights up with the first change.
  const press = btn(say('pro_apply'), apply, 'primary');
  const ready = () => { press.disabled = !Object.keys(draft).length; press.setAttribute('title', press.disabled ? say('apply_none') : ''); };
  notes();
  ready();
  if (press.disabled) S.draft = null;
  return h('fieldset', { class: 'quick-rows', disabled: S.view.running, onchange: () => { S.draft = Object.keys(draft).length ? draft : null; } }, lines, note,
    h('div', { class: 'g-actions' }, press, optionReset(page)));
}

// ---- pages ----

const PAGES_TOML = {};

function noOptions(page) {
  return [head(page), h('div', { class: 'stack' }, panel(null, null, h('p', { class: 'note', style: 'margin-bottom:1.5vh' }, say('opt_unread')), btn(say('refresh'), async () => { await loadView(true); draw(); })))];
}
/** A page of options: `more` gives its own panels, before the sections, below one of them and at the end. */
const optionPage = (page, more = () => ({})) => async () => {
  if (!(await loadView())) return noOptions(page);
  const { before, below, end } = await more();
  return [head(page), h('div', { class: page in QUICK_OPTIONS ? 'stack' : 'stack prefs' }, optionNews(page in QUICK_OPTIONS), before, optionPanelsOf(page, below), end)];
};

/** What the card and the player's files make of the choices, as the engine will. */
function givesPanel() {
  const cls = { on: 'on', off: '', adjusted: 'warn', blocked: 'bad', override: 'warn' };
  // "fsr 2x": the generator and how many times.
  const word = (text) => text.split(' ').map((w) => wordText(w) || w).join(' ');
  return panel(say('gives'), say('gives_sub'), h('div', { class: 'tw' }, h('table', null, S.view.pipeline.map((f) => h('tr', null, h('td', null, say(`gives_${f.key}`)),
    h('td', null, h('span', { class: `tag ${cls[f.state]}` }, say(`gives_is_${f.state}`)), !['off', 'blocked'].includes(f.state) && !['on', 'off'].includes(f.gives) && ` ${word(f.gives)}`,
      f.why && h('div', { class: 'note' }, f.state === 'override' ? say('opt_overridden', f.why) : reasonOf(f.why))))))));
}

function picturePanel() {
  const row = optionById(PICTURE_MODE);
  if (!row) return null;
  const sizeNote = (mode) => {
    const [text, changes] = modeSize(mode) ?? [];
    return text && h('span', { class: `p-size ${changes ? 'warn-t' : ''}` }, text);
  };
  const cards = row.choices.filter((p) => p !== 'ps5-pro' || S.boot.pc.features.ray_tracing).map((p) => h('button', { type: 'button', class: 'card', 'data-focus': `picture-${p}`, disabled: S.view.running, 'aria-pressed': String(p === row.value), onclick: () => setOption(row, p) }, h('b', null, say(`p_${p}`)), h('span', null, say(`pd_${p}`)), sizeNote(p)));
  return panel(optionName(row), optionAbout(row), h('div', { class: 'cards', 'data-option': row.id }, cards));
}

function suggestedPanel() {
  const s = S.boot.suggestion;
  if (!S.boot.pc.card || !s.settings?.length) return null;
  const differs = s.settings.filter(([id, word]) => optionById(id) && optionById(id).value !== word);
  const list = (differs.length ? differs : s.settings).map(([id, word]) => `${nameOf(id)}: ${optionById(id) ? wordOf(optionById(id), word) : word}`).join(' · ');
  return h('section', { class: 'panel spread' }, h('div', null, h('h2', null, say('suggested', s.tier)), h('p', { class: 'sub' }, list), h('p', { class: 'note', style: 'margin-top:4px' }, say('suggested_sub'))),
    differs.length ? btn(say('apply'), async () => { if (await settingsDo('settings_change', { changes: s.settings.map(([id, value]) => ({ id, value })) })) toast(say('applied')); }, 'primary', { disabled: S.view.running }) : h('span', { class: 'tag on' }, say('opt_in_use')));
}

PAGES_TOML.graphics = optionPage('graphics', () => ({ before: [suggestedPanel(), picturePanel(), fsrProviderPanel(), optiScalerPanel()] }));
PAGES_TOML.display = optionPage('display');
PAGES_TOML.performance = optionPage('performance');

/** Under the keyboard's options: the way back to the keys of a PC, and to those of 1.x. */
function keysPanel() {
  const { undo, running, old_keys: old } = S.view;
  const keys = (id) => id === 'controls.preset' || id.startsWith('controls.bindings.');
  const restore = async () => {
    if (await ask(say('keys_default_q'), { yes: say('keys_default_do'), danger: true }) && await settingsDo('settings_reset', { ids: ['controls.preset'], every: false })) toast(say('done'));
  };
  const bring = (label, pad) => btn(say(label), async () => {
    if (await ask(say('keys_old_q'), { yes: say('keys_old_do'), danger: true }) && await settingsDo('old_keys_bring', { pad })) toast(say('keys_old_done'));
  }, '', { disabled: running, 'data-focus': `keys-old-${pad}` });
  // 1.x moved the keys with the game's own setting, which this window does not know.
  const about = old && (!old.read ? say('keys_old_unread') : [say(old.follows ? 'keys_old_sub' : 'keys_old_own'), !old.whole && say('keys_old_part')].filter(Boolean).join(' '));
  return h('div', null, optionRow(say('keys_default'), say('keys_default_sub'), h('div', { class: 'row-flex' },
    undo?.[1].some(keys) && btn(say('opt_undo'), () => settingsDo('settings_undo'), 'quiet', { disabled: running, 'data-focus': 'keys-undo' }),
    btn(say('keys_default_do'), restore, '', { disabled: running, 'data-focus': 'keys-default' }))),
  old && optionRow(say('keys_old'), about, h('div', { class: 'row-flex' },
    old.read && (old.follows ? [bring('keys_old_default', 'default'), bring('keys_old_classic', 'classic')] : bring('keys_old_do', 'classic')))));
}
PAGES_TOML.controls = optionPage('controls', () => ({ below: { keyboard: keysPanel() } }));

PAGES_TOML.overlay = optionPage('overlay');
PAGES_TOML.nvidia = optionPage('nvidia', async () => {
  const unlocker = await attempt('mfg_state');
  return { before: [givesPanel(), capsPanel(), filesPanel()], below: { fg: unlockerRow(unlocker) }, end: [driverPanel(), xessPanel()] };
});

PAGES_TOML.settings = async () => {
  if (!(await loadView())) return noOptions('settings');
  const b = S.boot;
  const why = (a) => (a.state === 'installed' ? say('dlc_found_in', a.folder) : !b.game_ok && a.state === 'not_found' ? say('dlc_why_no_game') : say(`dlc_why_${a.state}`));
  const ids = { ultimate: 'addons.ultimate_edition', vice_city: 'addons.vice_city_pack' };
  const extra = Object.fromEntries(b.addons.map((a) => [ids[a.key], h('div', { class: 'hint o-note' }, why(a))]));
  const more = Object.fromEntries(sectionsOf('settings').map(([section, rows]) => [section, panel(sectionTitle(section), has(`sec_${section}_sub`) && say(`sec_${section}_sub`), optionRows(rows, extra), section === 'addons' && h('p', { class: 'note', style: 'margin-top:12px' }, say('dlc_licence')))]));
  const { start, addons, ...others } = more;
  if (start) start.id = 'o-start';
  return [head('settings'), h('div', { class: 'stack prefs' }, optionNews(), launcherPanel(), await importPanel(), start, await quickPanel(), addons, Object.values(others), foldersPanel(), aboutPanel())];
};

// ---- every option, presets and copies ----

/** Shows only what the search and the filter leave, without drawing the page again: the box keeps its focus. */
function filterOptions(root) {
  const words = plain(S.find || '').split(/\s+/).filter(Boolean);
  let shown = 0;
  for (const section of root.querySelectorAll('[data-section]')) {
    let some = 0;
    for (const line of section.querySelectorAll('.o-line')) {
      const on = words.every((w) => line.search.includes(w)) && (S.only !== 'set' || line.classList.contains('set'));
      line.hidden = !on;
      some += on;
    }
    section.hidden = !some;
    shown += some;
  }
  root.querySelector('#o-count').textContent = shown ? say(shown === 1 ? 'opt_count_1' : 'opt_count', shown) : say(words.length ? 'opt_no_match' : 'opt_no_changes');
  for (const news of root.querySelectorAll('.o-news')) news.hidden = words.length > 0;
}

PAGES_TOML.options = async () => {
  if (!(await loadView())) return noOptions('options');
  const v = S.view;
  const box = h('div', { class: 'stack prefs' });
  const raw = (row) => row.tier === 'raw';
  const listed = v.rows.filter((row) => S.raw || !raw(row) || row.set);
  const search = h('input', { type: 'text', id: 'o-find', 'data-focus': 'find', value: S.find || '', placeholder: say('opt_find'), 'aria-label': say('opt_find'), oninput: (e) => { S.find = e.target.value; filterOptions(box); } });
  const only = h('div', { class: 'seg', role: 'group' }, [['', 'opt_all'], ['set', 'opt_changed']].map(([k, text]) => h('button', { type: 'button', 'aria-pressed': String((S.only || '') === k), onclick: () => { S.only = k; draw(); } }, say(text))));
  const lists = [...Object.keys(OPTION_PAGES), 'options'].flatMap((page) => sectionsOf(page, listed).map(([section, rows]) => h('section', { class: 'panel', 'data-section': section }, h('h2', null, say(`nav_${page}`).includes(sectionTitle(section)) ? sectionTitle(section) : `${say(`nav_${page}`)} · ${sectionTitle(section)}`), optionRows(rows))));
  box.append(...[optionNews(), h('section', { class: 'panel' }, h('div', { class: 'o-find' }, search, only), h('div', { class: 'spread o-tools' }, h('span', { class: 'note', id: 'o-count', role: 'status' }), undoRow()),
      optionRow(say('opt_show_raw'), null, h('input', { type: 'checkbox', class: 'switch', checked: !!S.raw, 'data-focus': 'raw', onchange: (e) => { S.raw = e.target.checked; draw(); } }))), lists, variablesPanel()].flat(3).filter(Boolean));
  filterOptions(box);
  return [head('options'), box];
};

function undoButton() {
  const { undo, running } = S.view;
  const what = undo && (undo[0] === 'share' ? say('share_undo') : undo[0] === 'import' ? say('import_undo') : undo[0].startsWith('preset:') ? say('undo_preset', presetName(undo[0].slice(7))) : undo[1].length === 1 ? nameOf(undo[1][0]) : undo[0] === 'keys' ? say('keys_old') : say('undo_many', undo[1].length));
  return btn(undo ? say('opt_undo_do', what) : say('opt_undo'), () => settingsDo('settings_undo'), 'quiet', { disabled: !undo || running, 'data-focus': 'undo' });
}
function undoRow() {
  const { running, path } = S.view;
  return h('div', { class: 'row-flex' }, undoButton(),
    btn(say('opt_reset_all'), async () => {
      if (await ask(say('opt_reset_all_q'), { yes: say('pro_reset'), danger: true })) await settingsDo('settings_reset', { ids: [], every: true });
    }, 'quiet', { disabled: running }), btn(say('opt_file'), () => attempt('settings_file_show'), 'quiet', { title: path }));
}

/** The engine's variables that win over the options, for what has no option. */
function variablesPanel() {
  const { variables, running } = S.view;
  const set = (name, value) => settingsDo('settings_variable', { name, value });
  const name = h('input', { type: 'text', placeholder: 'SUSPECT_…', maxlength: 80, 'aria-label': say('var_name') });
  const value = h('input', { type: 'text', placeholder: say('var_value'), maxlength: 1024, 'aria-label': say('var_value') });
  return h('details', { class: 'panel', open: variables.length > 0 }, h('summary', null, h('h2', { style: 'display:inline' }, say('var_title'))), h('p', { class: 'sub', style: 'margin:8px 0' }, say('var_sub')),
    h('fieldset', { class: 'o-rows', disabled: running }, variables.map(([k, v]) => h('div', { class: 'opt' }, h('div', null, h('div', { class: 'name path' }, k), h('div', { class: 'hint' }, v === '' ? say('var_empty') : v)), btn(say('var_remove'), () => set(k, null), 'quiet'))),
      h('div', { class: 'o-find', style: 'margin-top:12px' }, name, value, btn(say('var_add'), () => { if (name.value.trim()) set(name.value.trim(), value.value.trim()); }))));
}

/** What a copy or a code changes: each option with its word now and the one it would have. `whole`: those after the
 * first ones can be seen too. */
function differences(all, whole) {
  const one = (d) => {
    const row = optionById(d.key);
    const word = (w) => (w === '' ? say('v_default') : wordOf(row || { id: d.key }, { true: 'on', false: 'off' }[w] ?? w));
    return h('li', null, `${nameOf(d.key)}: ${word(d.now)} → ${word(d.then)}`, row?.overridden_by && ` · ${say('opt_overridden', row.overridden_by)}`);
  };
  const more = all.length > 40 && say('opt_and_more', all.length - 40);
  const first = h('ul', { class: 'o-diff' }, all.slice(0, 40).map(one), more && !whole && h('li', null, more));
  return more && whole ? [first, h('details', null, h('summary', null, more), h('ul', { class: 'o-diff' }, all.slice(40).map(one)))] : first;
}

/** What a preset is, and what of it this card's memory may leave off. */
const presetAbout = (p, about) => (p.short_of_memory ? [about, h('div', { class: 'hint o-note warn-t' }, say('opt_memory'))] : about);
const presetName = (name) => (has(`prn_${name}`) ? say(`prn_${name}`) : wordText(name) || name);

PAGES_TOML.presets = async () => {
  if (!(await loadView())) return noOptions('presets');
  const v = S.view;
  const copies = (await attempt('snapshots_list')) || [];
  const again = async (command, args, done) => {
    const got = await attempt(command, args);
    if (got === undefined) return;
    if (done) toast(typeof done === 'function' ? done(got) : done);
    await loadView(true);
    await draw();
  };
  const use = (p) => btn(say(v.preset === p.name ? 'opt_in_use' : 'apply'), () => settingsDo('preset_apply', { name: p.name }), v.preset === p.name ? 'quiet' : '', { disabled: v.running || v.preset === p.name });
  const engines = v.presets.filter((p) => p.kind === 'builtin');
  const own = v.presets.filter((p) => p.kind === 'own');
  const more = sectionsOf('presets').flatMap(([section, rows]) => (section === 'presets' ? rows.filter((r) => r.id !== 'meta.profile') : rows));
  const save = async () => {
    const name = await dialog(say('preset_name'), { input: '' });
    if (name) await again('preset_save', { name }, (got) => say('preset_saved', got.name));
  };
  const bring = async () => {
    const path = await T.dialog.open({ filters: [{ name: 'TOML', extensions: ['toml'] }] });
    if (path) await again('preset_import', { path }, (got) => `${say('preset_saved', got.name)}${got.left.length ? ` ${say('preset_left', got.left.length)}` : ''}`);
  };
  const give = async () => {
    const path = await T.dialog.save({ defaultPath: 'Suspect.toml', filters: [{ name: 'TOML', extensions: ['toml'] }] });
    if (path && (await attempt('preset_export', { name: path.split(/[\\/]/).pop().replace(/\.toml$/i, ''), path })) !== undefined) toast(say('done'));
  };
  return [head('presets'), h('div', { class: 'stack prefs' }, optionNews(), sharePanel(),
    panel(say('presets_engine'), say('presets_engine_sub'), engines.map((p) => optionRow(presetName(p.name), presetAbout(p, has(`prd_${p.name}`) && say(`prd_${p.name}`)), use(p)))),
    panel(say('presets_own'), say('presets_own_sub'), own.map((p) => optionRow(p.name, presetAbout(p, say(p.options === 1 ? 'preset_options_1' : 'preset_options', p.options)), h('div', { class: 'row-flex' }, use(p), btn(say('yes_delete'), async () => { if (await ask(say('preset_q', p.name), { yes: say('yes_delete'), danger: true })) await settingsDo('preset_forget', { name: p.name }); }, 'quiet danger')))),
      !own.length && h('p', { class: 'note' }, say('presets_none')), h('div', { class: 'row-flex', style: 'margin-top:14px' }, btn(say('preset_save'), save, 'primary'), btn(say('preset_import'), bring), btn(say('preset_export'), give))),
    more.length > 0 && panel(sectionTitle('more'), null, optionRows(more)),
    panel(say('copies'), say('copies_sub'), h('div', { class: 'row-flex', style: 'margin-bottom:12px' }, btn(say('copy_make'), async () => {
      const note = await dialog(say('copy_note'), { input: '' });
      if (note != null) await again('snapshot_make', { note }, say('done'));
    })),
      copies.map((c) => h('div', { class: 'opt' }, h('div', null, h('div', { class: 'name' }, when(c.made), ' ', h('span', { class: 'tag' }, say(`copy_${c.kind}`))), h('div', { class: 'hint' }, [c.note, c.differs.length ? say(c.differs.length === 1 ? 'copy_differs_1' : 'copy_differs', c.differs.length) : say('copy_same')].filter(Boolean).join(' · ')),
        c.differs.length > 0 && h('details', { class: 'hint' }, h('summary', null, say('copy_see')), differences(c.differs))),
        h('div', { class: 'row-flex' }, btn(say('copy_use'), async () => { if (await ask(say('copy_q'), { yes: say('copy_use') })) await again('snapshot_restore', { id: c.id }, say('done')); }, '', { disabled: v.running || !c.differs.length }), btn(say('yes_delete'), async () => { if (await ask(say('copy_delete_q'), { yes: say('yes_delete'), danger: true })) await again('snapshot_remove', { id: c.id }); }, 'quiet danger')))),
      !copies.length && h('p', { class: 'note' }, say('copies_none'))),
    broughtPanel())];
};

/** What came from the settings of the earlier engines, once, and what has no place in the new file. */
function broughtPanel() {
  const r = S.view.brought;
  if (!r || (!r.brought.length && !r.left.length)) return null;
  const old = (o) => (has(`o_${o.old}`) ? say(`o_${o.old}`) : has(`x_${o.old}`) ? say(`x_${o.old}`) : o.old);
  const row = (b) => optionById(b.id);
  return h('details', { class: 'panel' }, h('summary', null, h('h2', { style: 'display:inline' }, say('brought'))), h('p', { class: 'sub', style: 'margin:8px 0' }, say('brought_sub', when(r.at))),
    r.left.length > 0 && h('div', null, h('h3', { class: 'o-h3' }, say('brought_left')), h('ul', { class: 'checks' }, r.left.map((l) => h('li', { class: 'warn-c' }, icon('info'), h('span', null, `${old(l)}${l.value ? `: ${value(l.value)}` : ''} · ${say(`left_${l.why}`)}`))))),
    r.brought.length > 0 && h('div', null, h('h3', { class: 'o-h3' }, say('brought_here')), h('ul', { class: 'o-diff' }, r.brought.map((b) => h('li', null, `${nameOf(b.id)}: ${row(b) ? wordOf(row(b), b.word) : b.word}`)))),
    r.copies && h('p', { class: 'path', style: 'margin-top:10px' }, r.copies));
}
