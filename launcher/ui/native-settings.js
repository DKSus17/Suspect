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
  if (key === 'upscaler' && word === 'xess') return 'Intel XeSS SR (libxess.dll)';
  const w = nativeWords().words;
  if (key === 'resolution') return word.replace('x', ' × ');
  if (key === 'tearing') return w[word === '1' ? 'on' : 'off'];
  if (key === 'perf_overlay') return { 0: w.off, mini: w.small, 1: w['medium panel'] }[word] || word;
  if (key === 'aniso') return word === '0' ? w.off : `${word}x`;
  if (key === 'taa') return [w.off, w.low, w.high][word] || word;
  if (key === 'card_budget' || key === 'stream_budget') return `${word} MB`;
  if (key.startsWith('hdr_') && /^\d+$/.test(word)) return `${word} nits`;
  return w[word] || { dlss: 'NVIDIA DLSS', fsr: 'AMD FSR', xess: 'Intel XeSS', ditto: 'DittoSR', rcas: 'AMD RCAS', cas: 'AMD CAS', nis: 'NVIDIA NIS', j: 'J', k: 'K', l: 'L', m: 'M', d: 'D', e: 'E' }[word] || word;
}

async function nativeDo(command, args) {
  const done = await attempt(command, args);
  await draw();
  return !!done;
}

/** Words that an option has only since a version. */
const NATIVE_LATER = { upscaler: ['3.3.2', 'xess'], frame_generator: ['3.2.0', 'xess', 'mvfg'], resolution: ['3.1.1', '3840x1200', '3840x1080'] };

function nativeLine(row) {
  const [since, ...later] = NATIVE_LATER[row.id] || [];
  const sr = nativeWords().sr?.[row.id] && nativeSince(NATIVE_LATER.upscaler[0]);
  const savedSR = row.id === 'upscaler' && row.value === 'xess' && !nativeSince(since);
  const [name, about] = sr ? nativeWords().sr[row.id] : nativeOption(row.id);
  const more = row.id === 'frame_generator' && nativeSince(since);
  // Not chosen, the frame limit is 60 since 3.2.0; before, the game's own 30.
  const sixty = row.id === 'frame_rate' && nativeSince('3.2.0');
  const control = choice(row.value, row.choices.filter((c) => !later.includes(c) || nativeSince(since) || (c === row.value && !savedSR)), (word) => nativeWord(row.id, word), (value) => nativeDo('native_options_change', { changes: [{ key: row.id, value }] }), say(sixty ? 'opt_default_60' : 'opt_games'));
  control.dataset.focus = row.id;
  const note = savedSR ? `XeSS SR ≥ ${since}` : more ? `${nativeWords().text.xess} ${nativeWords().text.mvfg}` : '';
  const line = optionRow(name, note ? [about, h('p', { class: 'note' }, note)] : about, control, !!row.value);
  line.dataset.option = row.id;
  const when = optionWhen(row);
  if (when) line.querySelector('.name').append(' ', h('span', { class: 'tag', title: say(`${when}_t`) }, say(when)));
  return line;
}

/** The PS5 Pro profile and the two consoles by themselves, each a card: pressed while the options are as it sets them. */
function nativeProfile(view) {
  const { text } = nativeWords();
  const card = (focus, name, about, on, question, apply, warnings) => h('button', { type: 'button', class: 'card', 'data-focus': focus, disabled: view.running, 'aria-pressed': String(on), onclick: async () => {
    if (!(await ask(question, { yes: say('apply') }))) return;
    // The profile may have changed the console, which every later save of this window sends whole.
    if (await apply()) { await reload(); toast(say('applied')); }
    await draw();
  } }, h('b', null, name), h('span', null, about), warnings.map((words) => words && h('span', { class: 'p-size warn-t' }, words)));
  const larger = view.s_size && text.consize.replace('{0}', nativeWord('resolution', view.rows.find((r) => r.id === 'resolution').value)).replace('{1}', nativeWord('resolution', view.s_size));
  const of = (which, about, size, classic) => {
    const name = say(`p_${which}`);
    return card(`native-${which}`, name, `${about}${size ? '' : ` ${text.constay}`}`, view.console === which, `${text.conq.replace('{0}', name)}${size ? ` ${size}` : ''}`, () => attempt('native_options_console', { which }), [size, classic]);
  };
  return panel(text.profile, null, h('div', { class: 'cards' },
    S.boot.pc.features.native_can.includes('ray_tracing') && card('native-ps5', say('p_ps5-pro'), `${text.ps5}${S.boot.pc.features.native_can.includes('dlss_sr') ? '' : ` ${text.ps5own}`}`, view.ps5_on, text.ps5q, () => attempt('native_options_ps5'), [view.ps5_x && text.ps5x, view.ps5_short && say('opt_memory')]),
    of('series-x', text.conx, '', view.ps5_x && text.ps5x), of('series-s', text.cons, larger, view.s_x && text.consx)));
}

/** The options in a file for another player, and another's: `S.nativeShare` holds what that one would change, which is seen before it is done. */
function nativeShare(view) {
  const look = S.nativeShare, is = (key) => view.rows.find((r) => r.id === key)?.value ?? '';
  const changes = (look?.changes || []).filter((c) => is(c.key) !== c.value);
  const name = (key) => nativeOption(key)[0], word = (key, w) => (w ? nativeWord(key, w) : say('opt_games'));
  const filters = [{ name: say('nx_file'), extensions: ['ini'] }];
  const give = async () => {
    const path = await T.dialog.save({ defaultPath: 'Suspect-Native.ini', filters });
    if (path && (await attempt('native_share_save', { path })) !== undefined) toast(say('nx_saved'));
  };
  const see = async () => {
    const path = await T.dialog.open({ filters });
    const got = path && (await attempt('native_share_read', { path }));
    if (!got) return;
    S.nativeShare = got;
    await draw();
  };
  const close = () => { S.nativeShare = null; return draw(); };
  const use = async () => {
    if (!(await attempt('native_options_change', { changes }))) return;
    toast(say('done'));
    await close();
  };
  return panel(say('nx_title'), say('nx_sub'), h('p', { class: 'note' }, say('share_not')),
    h('div', { class: 'row-flex', style: 'margin-top:14px' }, btn(say('nx_save'), give, '', { 'data-focus': 'native-share-save' }), btn(say('nx_open'), see, '', { 'data-focus': 'native-share-open' })),
    look && h('div', { class: 'share-look', role: 'status' }, changes.length ? [h('h3', { class: 'o-h3' }, say('share_changes', changes.length)), h('ul', { class: 'o-diff' }, changes.map((c) => h('li', null, `${name(c.key)}: ${word(c.key, is(c.key))} → ${word(c.key, c.value)}`))), h('p', { class: 'note' }, say('nx_before'))] : h('p', { class: 'note' }, say(look.kept.length || look.left ? 'nx_none' : 'share_same')),
      look.kept.length > 0 && h('p', { class: 'note' }, say('share_kept', look.kept.map(name).join(', '))), look.left > 0 && h('p', { class: 'note' }, say('nx_left', look.left)),
      h('div', { class: 'row-flex', style: 'margin-top:12px' }, changes.length > 0 && btn(say('apply'), use, 'primary', { disabled: view.running, 'data-focus': 'native-share-use' }), btn(say(changes.length ? 'cancel' : 'ok'), close))));
}

/** What suits this PC (`native_settings/recommended.rs`): each change is shown with its reason, and nothing is written without a yes. */
function nativeRecommended(view) {
  const list = view.recommended;
  if (!list) return null;
  const { text } = nativeWords();
  const name = (id) => (id === 'console' ? say('vg_console') : nativeOption(id)[0]);
  const word = (id, value) => (!value ? say('opt_games') : id === 'console' ? say(`p_${value}`) : nativeWord(id, value));
  return btn(say('rec_title'), async () => {
    if (!list.length) return toast(say('rec_same'));
    const to = list.find((c) => c.id === 'console')?.value;
    // The window's console is Classic's picture too.
    const classic = to === 'series-x' ? view.ps5_x && text.ps5x : to === 'series-s' && view.s_x && text.consx;
    const body = h('ul', { class: 'rec-list', tabindex: '0', 'aria-label': say('rec_title') }, list.map((c) => h('li', null, h('b', null, name(c.id)), `: ${word(c.id, c.was)} → ${word(c.id, c.value)}`, h('span', { class: 'note' }, say(`rec_why_${c.why}`)))));
    if (!(await ask([say('rec_q'), classic].filter(Boolean).join(' '), { yes: say('apply'), body }))) return;
    // As with a profile: the console may be another now.
    if (await attempt('native_options_recommended')) { await reload(); toast(say('applied')); }
    await draw();
  }, '', { disabled: view.running, 'data-focus': 'native-recommended' });
}

/** What suits this PC, all of these pages back to the game's own, and what the last of the two replaced, of this window or of F1. */
function nativeResets(view) {
  const { text } = nativeWords();
  const once = (question, yes, then) => async () => { if (await ask(question, { yes, danger: true })) await then(); };
  // The undo may bring another console back, and every later save of this window sends its own whole.
  const undo = async () => { if (await attempt('native_options_undo')) await reload(); await draw(); };
  return h('div', { class: 'row-flex' },
    nativeRecommended(view),
    view.undo && btn(say('opt_undo_do', say(view.undo_recommended ? 'rec_title' : 'opt_reset_all')), once(view.undo_recommended ? say('rec_undoq') : text.undoq, say('opt_undo'), undo), 'quiet', { disabled: view.running, 'data-focus': 'native-undo' }),
    btn(say('opt_reset_all'), once(text.resetq, say('pro_reset'), () => nativeDo('native_options_reset')), 'quiet', { disabled: view.running, 'data-focus': 'native-reset' }));
}

/** What the player should know about frame generation as the files have it: which generator is not in this version, which
 * maker's files are missing (AMD's are also on the Graphics page), and what the number chosen comes to on this card. */
async function nativeFgNotes(view) {
  const value = (key) => view.rows.find((r) => r.id === key)?.value || '';
  const { text } = nativeWords(), name = (who) => nativeWord('frame_generator', who);
  const notes = [];
  const note = (words) => notes.push(h('p', { class: 'note' }, words));
  const callout = (words, button) => notes.push(h('div', { class: 'callout', role: 'status' }, h('span', null, words), button));
  const picked = value('frame_generator'), asked = parseInt(value('frame_generation'), 10) || 1, recent = nativeSince('3.2.0');
  // These words are taken for the automatic one; Intel's before 3.2.0, and NVIDIA's on a card without it, make none there.
  const lacks = picked === 'ditto' || (picked === 'mvfg' && !recent);
  if (lacks) note(text.fgclassic.replace('{0}', name(picked)));
  if (asked < 2) return notes;
  if (!recent && (picked === 'xess' || (picked === 'dlss' && view.fsr_frames))) {
    note(text.fgnone.replace('{0}', name(picked)));
    return notes;
  }
  const { hags, refresh } = S.boot.pc, files = await call('native_files').catch(() => null);
  // Through Streamline, without which the MFG Unlocker is not loaded and FSR generates.
  const paced = view.streamline && hags !== false && files?.dlss !== false;
  const named = !lacks && ['fsr', 'xess', 'mvfg'].includes(picked);
  const who = named ? picked : view.fsr_frames && !(view.unlocker && paced) ? 'fsr' : 'dlss';
  const most = { fsr: 2, xess: engineCard()?.maker === 'intel' ? 4 : 2 }[who] || 6;
  if (who !== 'dlss' && files?.[who] === false) callout(text[`fg${who}`], nativeGet(who, 'primary'));
  if (asked > most) note(text.fgmost.replace('{0}', name(who)).replaceAll('{1}', most));
  if (who === 'mvfg') note(text.fgmvfg);
  if (!named && hags === false && (!view.fsr_frames || view.unlocker)) callout(`${say('notice_hags')}. ${say('notice_hags_t')}`, btn(say('open_windows'), () => attempt('open_windows_page', { which: 'graphics' })));
  if (who !== 'dlss') return notes;
  if (view.unlocker) {
    note(say('fg_unlocked'));
    if (files?.fsr === false) callout(text.fgspare, nativeGet('fsr'));
  }
  if (view.rtx40 && asked > 2) note(view.rtx40 === 'on' ? text.fg40 : text.fgmost.replace('{0}', name(who)).replaceAll('{1}', 2));
  if (view.rtx40 === 'vsync' && asked > 2) note(text.fg40sync.replace('{0}', nativeOption('sync_interval')[0]).replace('{1}', say('nav_display')).replace('{2}', say('opt_games')));
  // (Only Streamline has the frames it generates wait for the screen. It is said where the frame limit asks for more than that leaves, as in the game's own menu:
  // kept under the screen's rate that limit never does, and only fewer than 30 are worth a word.)
  // An RTX 40 has 2x from it at most; what is more Native makes, and those do not wait.
  const own = view.rtx40 === 'on' && asked > 2, times = view.rtx40 && !own ? 2 : asked;
  const left = Math.round(refresh / times), rate = value('frame_rate'), limit = rate === 'unlimited' ? Infinity : parseInt(rate, 10) || (recent ? 60 : 30);
  if (paced && !own && (value('tearing') === '0' || value('sync_interval') >= 1) && refresh && left < (value('stay_under_screen') === 'on' ? 30 : Math.max(30, limit))) note(text.fgvsync.replace('{0}', refresh).replace('{1}', times).replace('{2}', left));
  return notes;
}

/** The player's own MFG Unlocker, as on Classic's page, for the cards that need it; one before 3.2.0 is not given it. */
async function nativeUnlocker(view) {
  if (!nativeSince('3.2.0') || !nvidiaCard() || !view.fsr_frames) return null;
  const state = await attempt('mfg_state');
  return state?.use_here === 'needed' && unlockerRow(state, view);
}

const nativePage = (page) => async () => {
  const view = await attempt('native_options');
  const head = h('div', { class: 'head' }, h('div', null, h('h1', null, say(`nav_${page}`)), h('p', null, nativeWords().text.sub)), view && nativeResets(view));
  if (!view) return [head];
  const rows = (list) => h('fieldset', { class: 'o-rows', disabled: view.running }, list.map(nativeLine));
  const fg = page === 'nvidia' ? [await nativeUnlocker(view), ...await nativeFgNotes(view)] : [];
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
    page === 'graphics' && nativeProfile(view), sections, page === 'graphics' && await nativeFilesPanel(), page === 'graphics' && nativeShare(view))];
};
