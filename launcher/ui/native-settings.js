// SPDX-License-Identifier: GPL-3.0-or-later
// SUSPECT NATIVE's pages of options: the same pages, sections and rows as Classic's, over the lines of its own two
// files (`native_settings.rs`). The names are in native-words.js.
'use strict';

/** The pages with options of Native's own, and their sections in order. */
const NATIVE_PAGES = {
  graphics: ['picture', 'detail', 'shadows', 'rt', 'effects', 'camera', 'raw'],
  display: ['screen', 'limits', 'hdr'],
  nvidia: ['upscaling', 'fg', 'latency', 'neural'],
  performance: ['world', 'memory', 'start'],
};

const nativeWords = () => window.NATIVE_WORDS[lang] || window.NATIVE_WORDS.en;
/** [name, what it does] of an option; some languages have the name alone, as a plain string. */
const nativeOption = (key) => [nativeWords().labels[key] || key].flat();

/** A word of Native's file as this window says it. */
function nativeWord(key, word) {
  const w = nativeWords().words;
  if (key === 'resolution') return word.replace('x', ' × ');
  if (key === 'tearing') return w[word === '1' ? 'on' : 'off'];
  if (key === 'perf_overlay') return { 0: w.off, mini: w.small, 1: w['medium panel'] }[word] || word;
  if (key === 'aniso') return word === '0' ? w.off : `${word}x`;
  if (key === 'taa') return [w.off, w.low, w.high][word] || word;
  if (key === 'card_budget' || key === 'stream_budget') return `${word} MB`;
  if (key.startsWith('hdr_') && /^\d+$/.test(word)) return `${word} nits`;
  return w[word] || { dlss: 'NVIDIA DLSS', fsr: 'AMD FSR', rcas: 'AMD RCAS', cas: 'AMD CAS', nis: 'NVIDIA NIS', j: 'J', k: 'K', l: 'L', m: 'M', d: 'D', e: 'E' }[word] || word;
}

async function nativeDo(command, args) {
  const done = await attempt(command, args);
  await draw();
  return !!done;
}

function nativeLine(row) {
  const [name, about] = nativeOption(row.id);
  const control = choice(row.value, row.choices, (word) => nativeWord(row.id, word), (value) => nativeDo('native_options_change', { changes: [{ key: row.id, value }] }), say('opt_games'));
  control.dataset.focus = row.id;
  const line = optionRow(name, about, control, !!row.value);
  line.dataset.option = row.id;
  const when = optionWhen(row);
  if (when) line.querySelector('.name').append(' ', h('span', { class: 'tag', title: say(`${when}_t`) }, say(when)));
  return line;
}

/** The PS5 Pro profile as one card: pressed while every option is as it sets it. */
function nativeProfile(view) {
  if (!S.boot.pc.features.ray_tracing) return null;
  const { text } = nativeWords();
  return panel(text.profile, null, h('div', { class: 'cards' }, h('button', { type: 'button', class: 'card', 'data-focus': 'native-ps5', disabled: view.running, 'aria-pressed': String(view.ps5_on), onclick: async () => {
    if (!(await ask(text.ps5q, { yes: say('apply') }))) return;
    // The profile may have changed the console, which every later save of this window sends whole.
    if (await attempt('native_options_ps5')) { await reload(); toast(say('applied')); }
    await draw();
  } }, h('b', null, say('p_ps5-pro')), h('span', null, text.ps5), view.ps5_x && h('span', { class: 'p-size warn-t' }, text.ps5x), view.ps5_short && h('span', { class: 'p-size warn-t' }, say('opt_memory')))));
}

/** All of these pages back to the game's own, and what the last reset replaced, of this window or of F1. */
function nativeResets(view) {
  const { text } = nativeWords();
  const once = (question, yes, then) => async () => { if (await ask(question, { yes, danger: true })) await then(); };
  return h('div', { class: 'row-flex' },
    view.undo && btn(say('opt_undo_do', say('opt_reset_all')), once(text.undoq, say('opt_undo'), () => nativeDo('native_options_undo')), 'quiet', { disabled: view.running, 'data-focus': 'native-undo' }),
    btn(say('opt_reset_all'), once(text.resetq, say('pro_reset'), () => nativeDo('native_options_reset')), 'quiet', { disabled: view.running, 'data-focus': 'native-reset' }));
}

/** What the player should know about frame generation as the file has it: MVFG and DittoSR are Classic's alone, and
 * where FSR generates the frames it takes AMD's files, which the Graphics page also gets. */
async function nativeFgNotes(view) {
  const value = (key) => view.rows.find((r) => r.id === key)?.value || '';
  const { text } = nativeWords();
  const notes = [];
  if (['mvfg', 'ditto'].includes(value('frame_generator'))) notes.push(h('p', { class: 'note' }, text.fgclassic));
  if (!['', 'off'].includes(value('frame_generation')) && (view.fsr_frames || value('frame_generator') === 'fsr')) {
    const files = await call('native_files').catch(() => null);
    if (files && !files.fsr) notes.push(h('div', { class: 'callout', role: 'status' }, h('span', null, text.fgfsr), nativeGet('fsr', 'primary')));
  }
  return notes;
}

const nativePage = (page) => async () => {
  const view = await attempt('native_options');
  const head = h('div', { class: 'head' }, h('div', null, h('h1', null, say(`nav_${page}`)), h('p', null, nativeWords().text.sub)), view && nativeResets(view));
  if (!view) return [head];
  const rows = (list) => h('fieldset', { class: 'o-rows', disabled: view.running }, list.map(nativeLine));
  const fg = page === 'nvidia' ? await nativeFgNotes(view) : [];
  const sections = NATIVE_PAGES[page].map((section) => {
    const list = view.rows.filter((r) => r.page === page && r.section === section);
    if (!list.length) return null;
    if (section !== 'raw') return panel(say(`sec_${section}`), null, rows(list), section === 'fg' && fg);
    const set = list.filter((r) => r.value).length;
    return panel(say('sec_raw'), say('sec_raw_sub'),
      optionRow(say('opt_show_raw'), set ? say('opt_raw_set', set) : null, h('input', { type: 'checkbox', class: 'switch', checked: !!S.raw, 'data-focus': 'raw', onchange: (e) => { S.raw = e.target.checked; draw(); } })),
      S.raw && rows(list));
  });
  return [head, h('div', { class: 'stack prefs' }, view.running && h('div', { class: 'callout', role: 'status' }, say('opt_running')),
    page === 'graphics' && nativeProfile(view), sections, page === 'graphics' && await nativeFilesPanel())];
};
