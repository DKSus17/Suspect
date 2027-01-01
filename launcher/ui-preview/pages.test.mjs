// SPDX-License-Identifier: GPL-3.0-or-later
// `node ui-preview/pages.test.mjs <options.json>`: draws every page of the window with the engine's present
// options (the launcher's test `every_option_is_on_a_page_of_the_window` writes them and runs this) and checks
// that each option is reached, that nothing lacks its words, and that a choice asks for what it should.
import assert from 'node:assert/strict';
import { spawnSync } from 'node:child_process';
import { existsSync, mkdtempSync, readFileSync, readdirSync, rmSync } from 'node:fs';
import { tmpdir } from 'node:os';
import { join } from 'node:path';
import { fileURLToPath } from 'node:url';
import vm from 'node:vm';
import { Element_, makeDocument } from './dom.mjs';

const at = (path) => fileURLToPath(new URL(path, import.meta.url));
const text = (path) => readFileSync(at(path), 'utf8');
const rows = JSON.parse(readFileSync(process.argv[2] || at('options.json'), 'utf8'));

/** A window with the scripts loaded and a home that answers as `query` says (mock.js). */
async function open(query) {
  const document = makeDocument();
  const copied = [];
  const clipboard = { writeText: async (t) => { if (query.includes('noclipboard')) throw new Error('refused'); copied.push(t); } };
  const context = vm.createContext({ document, console, URLSearchParams, structuredClone, setTimeout, clearTimeout, performance, CSS: { escape: (s) => s }, navigator: { language: 'es', clipboard }, location: { search: query }, localStorage: { getItem: () => null, setItem() {} }, Image: class { decode() { return Promise.resolve(); } } });
  context.window = context;
  context.addEventListener = () => {};
  context.SuspectMotion = { capture() {}, mount() {} };
  context.PREVIEW_OPTIONS = rows;
  for (const id of ['nav', 'main', 'toasts', 'modal', 'vs-settings', 'tb-version', 'music-key', 'music-box', 'splash', 'splash-text', 'btn-min', 'btn-max', 'btn-close']) {
    const el = new Element_('div');
    el.id = id;
    if (id === 'modal') el.hidden = true;
    document.body.append(el);
  }
  const run = (name, source = text(name)) => vm.runInContext(source, context, { filename: name });
  run('mock.js');
  for (const name of ['i18n.js', 'options.js', 'locales.js', 'picture.js', 'settings.js', 'native-words.js', 'native-settings.js', 'keys-words.js', 'keys.js', 'share.js', 'import.js', 'tools.js', 'boost-words.js', 'boost.js', 'prepare.js']) run(`../ui/${name}`);
  // The window's own start needs its page; here each part is asked for by itself.
  run('../ui/app.js', `${text('../ui/app.js').split('\nstart().catch(')[0]}\nglobalThis.app = { NATIVE_PAGES, S, PAGES, ORDER, TOML_ONLY, TEXT, OPTION_TEXT, WORD_TEXT, REASON_TEXT, pageOf, pageThere, go, draw, reload, prep, prepareEnded, countTo, playText, playButton, doPlay, initMusic, applyLanguage, errorText, loadView, placeOf, offered, modeSize, dlss5ByItself, dropped, refreshChecks, checkUpdates, nativeNext };`);
  const missing = new Set();
  const words = context.TEXT;
  context.TEXT = new Proxy(words, { get: (o, k) => { if (!(k in o)) missing.add(String(k)); return o[k]; } });
  const { app } = context;
  app.S.musicInit = true;
  await app.reload();
  return { ...app, app, window: context, missing, document, copied, words, locales: context.SUSPECT_LOCALES, calls: context.PREVIEW_CALLS, core: context.window.__TAURI__.core, boost: vm.runInContext('({ BOOST, boostSet, boostNext })', context), dialog: context.window.__TAURI__.dialog, main: document.getElementById('main'), use: (lang) => { context.PREVIEW_LANG = lang; app.applyLanguage(lang); } };
}
const drawn = (main) => main.querySelectorAll('[data-option]').map((el) => el.getAttribute('data-option'));

// ---- every option is reached ----

// Keep the upscaler preference separate from both frame generation settings.
{
  for (const version of ['3.2.0', '3.2.1', '3.2.2', '3.3.0', '3.3.1']) {
    const stock = await open(`?later&engines=native&nativeversion=v${version}`);
    stock.use('en');
    await stock.go('nvidia');
    const old = stock.main.querySelectorAll('[data-option]').find((el) => el.getAttribute('data-option') === 'upscaler');
    assert.ok(!['button', 'option'].some((tag) => old.querySelectorAll(tag).some((el) => el.textContent.includes('XeSS'))));
    await stock.core.invoke('native_options_change', { changes: [{ key: 'upscaler', value: 'xess' }] });
    await stock.go('nvidia');
    const saved = stock.main.querySelectorAll('[data-option]').find((el) => el.getAttribute('data-option') === 'upscaler');
    assert.ok(saved.textContent.includes('XeSS SR ≥ 3.3.2'));
    assert.ok(!['button', 'option'].some((tag) => saved.querySelectorAll(tag).some((el) => el.textContent.includes('XeSS'))));
    const { rows } = await stock.core.invoke('native_options');
    assert.equal(rows.find((r) => r.id === 'upscaler').value, 'xess');
  }
  const w = await open('?later&engines=native&nativeversion=v3.3.2');
  w.use('en');
  await w.go('nvidia');
  const row = (key) => w.main.querySelectorAll('[data-option]').find((el) => el.getAttribute('data-option') === key);
  // The generator's help mentions compatible upscalers. Check the choices, not the help.
  const intelChoices = (key) => ['button', 'option'].flatMap((tag) => Array.from(row(key).querySelectorAll(tag), (el) => el.textContent))
    .filter((label) => label.includes('XeSS'));
  assert.deepEqual(intelChoices('upscaler'), ['Intel XeSS SR (libxess.dll)']);
  assert.deepEqual(intelChoices('frame_generator'), ['Intel XeSS']);
  assert.ok(row('frame_generation').textContent.includes('XeSS SR'));
  const choices = [
    ['frame_generation', 'off'], ['frame_generator', 'fsr'], ['upscaler', 'xess'], ['upscaler', ''],
    ['upscaler', 'fsr'], ['frame_generation', '2x'], ['frame_generator', 'xess'],
    ['frame_generation', 'off'], ['frame_generation', '2x'], ['upscaler', 'xess'],
    ['frame_generation', 'off'], ['upscaler', ''], ['frame_generator', ''],
  ];
  const expected = new Map();
  for (const [key, value] of choices) {
    const control = row(key);
    const list = control.querySelector('select');
    if (list) {
      assert.ok(list.querySelectorAll('option').some((o) => o.value === value), `${key}: ${value}`);
      list.value = value;
      await list.fire('change');
    } else {
      const label = w.window.nativeWord(key, value);
      await control.querySelectorAll('button').find((b) => value ? b.textContent === label : b.classList.contains('def')).fire('click');
    }
    expected.set(key, value);
    const { rows } = await w.core.invoke('native_options');
    for (const [id, want] of expected) assert.equal(rows.find((r) => r.id === id).value, want, id);
  }
  const sent = w.calls.filter(([name]) => name === 'native_options_change');
  assert.deepEqual(Array.from(sent, ([, { changes }]) => {
    assert.equal(changes.length, 1);
    return [changes[0].key, changes[0].value];
  }), choices);
}

// Each of Native's options (native_settings.rs) is on a section of its page and has a name in the thirteen languages.
{
  const w = await open('?later&engines=native');
  const defs = [...text('../src-tauri/src/native_settings.rs').matchAll(/^\s+d\("(\w+)", "(\w+)", "(\w+)",/gm)];
  assert.ok(defs.length > 90, 'the options of Native were not found');
  assert.equal(Object.keys(w.window.NATIVE_WORDS).length, 13);
  for (const [lang, words] of Object.entries(w.window.NATIVE_WORDS)) for (const key of Object.keys(w.window.NATIVE_WORDS.en.text)) assert.ok(words.text[key], `${lang}: no ${key}`);
  for (const [, key, page, section] of defs) {
    // (Those of the Mods page are a part of it, tried below.)
    assert.ok(page === 'mods' || w.NATIVE_PAGES[page]?.includes(section), `${key} is on no section`);
    for (const [lang, words] of Object.entries(w.window.NATIVE_WORDS)) assert.ok([words.labels[key]].flat()[0]?.length > 1, `${lang}: no name for ${key}`);
  }
}

// SUSPECT NATIVE's keys have a page of their own: each row takes the key or the button that is pressed, says who has it already, and goes back.
{
  const w = await open('?later&engines=native');
  const table = [...text('../src-tauri/src/native_keys.rs').matchAll(/^ {4}k\("(\w+)", "(\w+)", /gm)];
  assert.ok(table.length > 50, 'the rows of the keys were not found');
  for (const [, id, group] of table) assert.ok((/^weapon_\d$/.test(id) || `kb_${id}` in w.words) && ['foot', 'vehicle', 'camera', 'menu'].includes(group), id);
  w.use('en');
  const modal = w.document.getElementById('modal'), shown = (el, words) => el.textContent.includes(words);
  const line = (id) => w.main.querySelectorAll('[data-key]').find((el) => el.getAttribute('data-key') === id);
  const sent = () => JSON.parse(JSON.stringify(w.calls.filter((c) => c[0] === 'native_keys_change').at(-1)?.[1].changes ?? null));
  const on = async (el, name, more) => { for (const f of el.listeners[name] || []) await f({ type: name, target: el, location: 0, button: 0, preventDefault() {}, stopPropagation() {}, ...more }); };
  const ask = (id) => line(id).querySelector('.btn').fire('click');
  const press = async (keyCode, more) => { for (const type of ['keydown', 'keyup']) await on(w.document, type, { keyCode, ...more }); };
  const button = (words) => modal.querySelectorAll('button').find((b) => b.textContent === words);
  await w.go('controls');
  assert.equal(w.S.page, 'controls');
  assert.deepEqual(w.main.querySelectorAll('h2').map((el) => el.textContent), ['On foot', 'Driving and flying', 'Camera', 'Menus']);
  assert.ok(shown(w.main, 'press the new one') && shown(line('cover'), 'Q') && shown(line('menu_accept'), 'Also: Enter, Left button') && shown(line('station_prev'), ',') && !w.main.querySelector('.warn-t'), 'the keys as they come clash with none');
  assert.ok(shown(line('lean_forward'), 'Also: Left Shift') && !line('sprint').querySelector('.o-back'), 'Shift runs, and leans a motorbike');
  // A free key goes at once; left and right are two; those of Native's own are refused, and Escape changes nothing.
  await ask('cover');
  await press(116);
  assert.ok(!modal.hidden && shown(modal, 'cannot be used') && sent() === null);
  // (A click on the box beside its buttons takes the keyboard from it; the whole window is listened to, and only while it is open.)
  w.document.body.focus();
  await press(27, { key: 'Escape' });
  await press(74);
  assert.ok(modal.hidden && sent() === null);
  await ask('cover');
  // (The key that opened the box is let go inside it; the right Alt of many keyboards comes with a left Ctrl.)
  for (const [name, keyCode, location] of [['keyup', 13, 0], ['keydown', 17, 1], ['keydown', 18, 2], ['keyup', 17, 1]]) await on(w.document, name, { keyCode, location });
  assert.equal(sent(), null);
  await on(w.document, 'keyup', { keyCode: 18, location: 2 });
  assert.deepEqual(sent(), [{ id: 'cover', key: 'RAlt' }]);
  assert.ok(modal.hidden && shown(line('cover'), 'Right Alt'));
  // The mouse counts inside the box, and the wheel only for what it can do.
  await ask('cover');
  let zone = modal.querySelector('.key-zone');
  await on(zone, 'wheel', { deltaY: -1 });
  await on(zone, 'mousedown', { button: 3 });
  await on(zone, 'mouseup', { button: 3 });
  assert.deepEqual(sent(), [{ id: 'cover', key: 'Mouse4' }]);
  await ask('weapon_prev');
  zone = modal.querySelector('.key-zone');
  await on(zone, 'mousedown', { button: 2 });
  await on(zone, 'mouseup', { button: 2 });
  assert.ok(!modal.hidden);
  await on(zone, 'contextmenu', { button: 2 });
  assert.deepEqual(sent(), [{ id: 'weapon_prev', key: 'Mouse2' }]);
  await line('weapon_prev').querySelector('.o-back').fire('click');
  assert.deepEqual(sent(), [{ id: 'weapon_prev', key: 'WheelUp' }]);
  // One that is taken says by whom, and can be swapped or shared. What counts elsewhere is not in the way.
  await ask('cover');
  await press(82);
  assert.ok(shown(modal, '“R” is already used for: Reload, Punch, kick and grab') && sent()[0].id === 'weapon_prev');
  await button('Swap the keys').fire('click');
  assert.deepEqual(sent(), [{ id: 'cover', key: 'R' }, { id: 'reload', key: 'Mouse4' }, { id: 'melee', key: 'Mouse4' }]);
  assert.ok(!w.main.querySelector('.warn-t'), 'reload and punch share a key as they come');
  await ask('cover');
  await press(87);
  assert.ok(shown(modal, '“W” is already used for: Forward') && !shown(modal, 'Accelerate'));
  await button('Use it anyway').fire('click');
  assert.deepEqual(sent(), [{ id: 'cover', key: 'W' }]);
  assert.ok(shown(line('cover'), 'The same key as: Forward') && shown(line('walk_up'), 'The same key as: Take cover') && !line('accelerate').querySelector('.warn-t'));
  // No swap that would leave another in the way of a third: the view on Q would be on the radio's key.
  await ask('cover');
  await press(81);
  await ask('cover');
  await press(86);
  assert.ok(shown(modal, '“V” is already used for: Change the view') && button('Use it anyway') && !button('Swap the keys') && !button('Use it only for this'));
  await button('Cancel').fire('click');
  // A key that stands for another's can be taken from it, and comes back with that one's arrow.
  await ask('cover');
  await on(modal.querySelector('.key-zone'), 'mousedown', { button: 1 });
  await on(modal.querySelector('.key-zone'), 'mouseup', { button: 1 });
  assert.ok(shown(modal, 'is already used for: Look behind') && !button('Swap the keys'));
  await button('Use it only for this').fire('click');
  assert.deepEqual(sent(), [{ id: 'cover', key: 'Mouse3' }, { id: 'behind', key: 'Mouse3', drop: true }]);
  assert.ok(!w.main.querySelector('.warn-t') && shown(line('behind'), 'C') && !shown(line('behind'), 'Also'));
  await line('behind').querySelector('.o-back').fire('click');
  assert.deepEqual(sent(), [{ id: 'behind', key: 'C' }]);
  assert.ok(shown(line('behind'), 'Also: ') && shown(line('cover'), 'The same key as: Look behind') && !line('behind').querySelector('.o-back'));
  await ask('cover');
  await press(87);
  await button('Use it anyway').fire('click');
  // A key with something that is on no row: said, and there is nobody to swap with.
  await ask('reload');
  await press(75);
  assert.ok(shown(modal, 'something else there') && !button('Swap the keys'));
  await button('Cancel').fire('click');
  assert.ok(modal.hidden && shown(line('reload'), 'Mouse button 4'));
  // All back: after a yes, and only the ones that moved.
  const reset = w.main.querySelectorAll('button').find((b) => b.getAttribute('data-focus') === 'keys-reset').fire('click');
  await modal.querySelectorAll('button')[1].fire('click');
  await reset;
  assert.deepEqual(sent(), [{ id: 'cover', key: 'Q' }, { id: 'reload', key: 'R' }, { id: 'melee', key: 'R' }]);
  assert.ok(w.main.querySelectorAll('button').find((b) => b.getAttribute('data-focus') === 'keys-reset').disabled && !w.main.querySelector('.o-back'));
  await w.main.querySelectorAll('button').find((b) => b.getAttribute('data-focus') === 'keys-undo').fire('click');
  assert.ok(shown(line('cover'), 'W'));
  // Before Native's first start there is no file, and with the keyboard left to another program these keys do nothing: both are said.
  for (const [query, words] of [['none', 'the first time it starts'], ['off', 'These keys do nothing now']]) {
    const one = await open(`?later&engines=native&keys=${query}`);
    for (const lang of ['es', ...Object.keys(one.locales), 'en']) { one.use(lang); await one.go('controls'); }
    assert.ok(one.main.textContent.includes(words) && !/undefined|\{\d\}/.test(one.main.textContent) && !one.missing.size, query);
  }
}

const later = await open('?later&bad&updates');
assert.equal(later.S.boot.settings_file, 'suspect.toml');
later.S.raw = true;
const place = new Map();
for (const page of later.ORDER) {
  await later.go(page);
  assert.equal(later.S.page, page);
  assert.ok(later.main.textContent.length > 40, `${page} is empty`);
  if (page === 'options') {
    assert.deepEqual([...drawn(later.main)].sort(), rows.filter(later.offered).map((r) => r.id).sort(), 'every option is in the search');
    continue;
  }
  for (const id of drawn(later.main)) {
    assert.ok(!place.has(id), `${id} is on ${place.get(id)} and on ${page}`);
    place.set(id, page);
  }
}
// The graphics presets are a list of their own, with what each one is.
const lost = rows.filter((r) => later.offered(r) && !place.has(r.id) && r.id !== 'meta.profile').map((r) => r.id);
assert.deepEqual(lost, [], 'options on no page');
for (const r of rows) assert.ok(later.pageThere(later.placeOf(r)[0]) && later.ORDER.includes(later.placeOf(r)[0]), `${r.id}: a page that is there`);
// One that this window does not know yet is on the page of its group.
assert.deepEqual([...later.placeOf({ id: 'graphics.something_new', group: 'graphics' })], ['graphics', 'more']);
assert.deepEqual([...later.placeOf({ id: 'other.thing', group: 'a new group' })], ['options', 'more']);

// ---- words ----

for (const r of rows) {
  const words = later.OPTION_TEXT[r.id];
  assert.ok(words?.[0] && words[2] && (words[1] || r.about), `${r.id} lacks its name or words in ui/options.js`);
  for (const w of r.choices) {
    const plain = /^[-+]?[\d./]+(x\d*|%)?$/.test(w) || /^\d+x\d+$/.test(w) || /^([A-Z\d]|[LR]B|F\d+)$/.test(w);
    assert.ok(plain || later.WORD_TEXT[w] || later.WORD_TEXT[`${r.id}=${w}`], `${r.id}: the word "${w}" lacks its text in ui/options.js`);
  }
}
// What changes nothing in the engine is not offered, and has its name all the same: a file or a copy may have it.
const offeredBy = text('../../engine/crates/suspect-settings-core/src/offered.rs').split('const WORDS')[0];
const hidden = [...offeredBy.matchAll(/^\s*\("([\w.]+)", "(\w+)"\),$/gm)].map((m) => `${m[1]}.${m[2]}`);
assert.ok(hidden.includes('graphics.shader_replace') && hidden.length >= 10, 'the options left out were not found');
for (const id of hidden) {
  assert.ok(!rows.some((r) => r.id === id) && later.OPTION_TEXT[id], `${id}: not offered, with its name`);
  assert.ok(!text('../ui/settings.js').includes(`'${id}'`), `${id} is on no page`);
}
for (const [id] of Object.entries(later.OPTION_TEXT)) assert.ok(rows.some((r) => r.id === id) || hidden.includes(id), `${id} is no option any more`);
const resolver = text('../../engine/crates/suspect-settings-core/src/pipeline.rs').split('#[cfg(test)]')[0];
const reasons = [...resolver.matchAll(/^\s*(?:Some\(|\(?.*, Some\(|return FeatureTruth::blocked\(requested, )?"([A-Z][^"]{20,})"/gm)].map((m) => m[1]);
assert.ok(reasons.length > 20, 'the reasons of the resolver were not found');
for (const r of reasons) assert.ok(later.REASON_TEXT[r], `the reason "${r}" lacks its text in ui/options.js`);
for (const [k, pair] of Object.entries(later.words)) assert.ok(Array.isArray(pair) && pair.length === 2 && pair.every((t) => typeof t === 'string' && t), `${k}: English and Spanish`);
// The other languages have the same texts each, none that the window does not know, with the same places to fill.
const translated = Object.keys(later.locales.fr).sort();
const fills = (t) => [...new Set(t.match(/\{\d\}/g))].sort().join();
for (const [lang, texts] of Object.entries(later.locales)) {
  assert.deepEqual(Object.keys(texts).sort(), translated, lang);
  for (const [k, t] of Object.entries(texts)) assert.ok(t && later.words[k] && fills(t) === fills(later.words[k][0]), `${lang} ${k}`);
}

// "Darner" is named in the credits (About), in every language, and in no other text of the window.
for (const [lang, texts] of [['en, es', later.words], ...Object.entries(later.locales)]) for (const [k, t] of Object.entries(texts)) for (const one of [t].flat()) assert.equal(/darner/i.test(one), k === 'about_2', `${lang} ${k}: Darner is for the credits alone`);

// The codes the program answers a failure with.
const rust = '../src-tauri/src/';
const copies = ['saves.rs', 'saves/safe.rs', 'saves/played.rs', 'storage.rs', 'selfupdate.rs', 'component.rs'];
const sources = ['elsewhere.rs', 'elsewhere/reading.rs', 'mods.rs', 'old_keys.rs', ...copies, 'settings.rs', 'settings/share.rs', 'toml_start.rs', 'toml_start/ready.rs', 'unlocker.rs', ...readdirSync(at(`${rust}tools`)).filter((f) => f.endsWith('.rs')).map((f) => `tools/${f}`)];
const inside = new Set(['no folder', 'encoding', 'no name']);
for (const file of sources) {
  const code = text(rust + file).split('#[cfg(test)]')[0];
  for (const m of code.matchAll(/(?:Err|ok_or|map_err\(\|\w*\|)\s*\(?\s*(?:format!\()?"([a-z][a-z_ ]+?)(?::\{?[^"]*)?"/g)) {
    if (!inside.has(m[1])) assert.ok(`e_${m[1]}` in later.words, `${file}: the error "${m[1]}" has no text`);
  }
}
// What goes wrong with the saved games, their backups, the caches and the launcher's own file is a code with words in every language, in the
// launcher for Linux too, and no English sentence.
{
  const linux = '../../launcher-linux/';
  const other = vm.createContext({ window: {} });
  for (const name of ['i18n.js', 'locales.js']) vm.runInContext(text(`${linux}ui/${name}`), other);
  for (const [from, files, words, locales] of [[rust, copies, later.words, later.locales], [`${linux}src-tauri/src/`, ['saves.rs', 'storage.rs'], other.window.TEXT, other.window.SUSPECT_LOCALES]]) {
    const answers = files.map((file) => text(from + file).split('#[cfg(test)]')[0]).join('\n');
    const codes = new Set([...answers.matchAll(/"((?:saves|backup|cache|launcher|import)_[a-z_]+)(?:"|:\{)/g)].map((m) => m[1]));
    assert.ok(codes.size >= 21, `the codes of the saved games were not found: ${[...codes]}`);
    assert.equal(Object.keys(locales).length, 11);
    for (const code of codes) for (const [lang, said] of [['es', words[`e_${code}`]?.[1]], ...Object.entries(locales).map(([lang, texts]) => [lang, texts[`e_${code}`]])]) assert.ok(said && said !== words[`e_${code}`][0], `${from} ${lang}: the error "${code}" has no text`);
    assert.deepEqual([...answers.matchAll(/(?:Err|ok_or|map_err)\((?:\|\w+\| )?(?:format!\()?"([^"]*[a-z] [a-z][^"]*)"/g)].map((m) => m[1]).filter((t) => t !== 'no folder'), [], 'said in English');
    for (const code of Object.keys(words).filter((k) => /^e_(saves|backup)_|^e_launcher_(name|back|lost|engine|gone|ended|slow)/.test(k))) assert.ok(codes.has(code.slice(2)), `${code} is no error any more`);
  }
  // Why it failed is said in words too, and what Windows says stays as it came: also what an earlier launcher wrote down.
  later.use('es');
  const said = (code) => later.words[`e_${code}`][1];
  assert.equal(later.errorText('saves_copy:saves_link'), said('saves_copy').replace('{0}', said('saves_link')));
  assert.equal(later.errorText('saves_start:Acceso denegado. (os error 5)'), said('saves_start').replace('{0}', 'Acceso denegado. (os error 5)'));
  assert.equal(later.errorText('launcher_lost:launcher_ended:3\nlauncher_gone'), said('launcher_lost').replace('{0}', `${said('launcher_ended').replace('{0}', '3')} ${said('launcher_gone')}`));
  assert.equal(later.errorText('launcher_engine_lost:launcher_slow\nconfig.json: Acceso denegado. (os error 5)'), said('launcher_engine_lost').replace('{0}', `${said('launcher_slow')} config.json: Acceso denegado. (os error 5)`));
  for (const [failed, why] of [['saves_busy', said('saves_busy').slice(0, -1)], ['the saves folder holds a link', 'the saves folder holds a link']]) {
    const ask = later.core.invoke;
    later.core.invoke = async (name, args) => (name === 'saves_list' ? { ...(await ask(name, args)), failed } : ask(name, args));
    await later.go('saves');
    later.core.invoke = ask;
    assert.ok(later.main.textContent.includes(later.words.saves_play_failed[1].replace('{0}', why)), failed);
  }
}
// The mods' own are written in one place of their own.
const modCodes = [...text(`${rust}mods/add.rs`).split('#[cfg(test)]')[0].matchAll(/=> (?:"mods_(\w+)"\.into\(\)|with\("(\w+)")/g)].map((m) => `mods_${m[1] || m[2]}`).filter((c) => c !== 'mods_running');
assert.ok(modCodes.length >= 20, `the codes of the mods were not found: ${modCodes}`);
modCodes.push(...[...text(`${rust}mods.rs`).split('#[cfg(test)]')[0].matchAll(/Err\("(mods_\w+)"/g)].map((m) => m[1]));
for (const code of modCodes) assert.ok(`e_${code}` in later.words, `the error "${code}" has no text`);
// No text of the page is left without a use, and none is English under another language's name.
{
  const used = ['app.js', 'tools.js'].map((f) => text(`../ui/${f}`)).join('\n');
  const page = Object.keys(later.words).filter((k) => /^(mo_|e_mods_|old_menu)/.test(k));
  for (const k of page.filter((k) => !k.startsWith('e_') && !/^mo_why_\d+$/.test(k))) assert.ok(used.includes(`'${k}'`), `${k} is not used`);
  for (const k of page.filter((k) => k.startsWith('e_mods_') && k !== 'e_mods_old_menu')) assert.ok(modCodes.includes(k.slice(2)), `${k} is no error any more`);
  for (const [lang, texts] of Object.entries(later.locales)) for (const k of page) assert.notEqual(texts[k], later.words[k][0], `${lang} ${k} is the English`);
}

// ---- languages, and the engines of before ----

for (const query of ['?later&own&oldmenu=on&rich&updates&stable', '?later&engines=native&own&elsewhere&also&before&winmm', '?later&home=radio', '?later&own&elsewhere&also&before&mfg', '?later&files&card=50&nr&dlc&mfg', '?later&running', '?later&import&rich', '?later&shaders=none', '?later&shaders=partly', '?bad&stable', '?new', '?new&updates', '?new&fresh&homewhy=chosen', '?mfggone&uw&nohags']) {
  const w = await open(query);
  for (const lang of ['en', 'es', 'ar']) {
    w.use(lang);
    for (const page of w.ORDER.filter(w.pageThere)) {
      await w.go(page);
      assert.equal(w.S.page, page, `${query} ${lang}`);
      const said = w.main.textContent;
      assert.ok(!/undefined|\[object|NaN|\{\d\}/.test(said), `${query} ${lang} ${page}: ${said.match(/.{0,60}(undefined|\[object|NaN|\{\d\}).{0,60}/)?.[0]}`);
    }
  }
  assert.deepEqual([...w.missing].filter((k) => k !== 'undefined'), [], `${query}: keys without a text`);
  if (!query.includes('later')) {
    for (const page of w.TOML_ONLY) assert.ok(!w.pageThere(page), `${page} is of the later engines`);
    await w.go('graphics');
    assert.equal(drawn(w.main).length, 0);
    const old = w.main.textContent.includes(w.words.o_heat_haze[1]) || w.main.textContent.includes(w.words.o_heat_haze[0]) || w.main.querySelectorAll('.g-row').length > 0;
    assert.equal(old, !query.includes('new'), `${query}: the rows of the earlier engines only with one of them`);
  }
}
{
  // An Intel processor that needs its BIOS update: said before PLAY with both numbers in every language, and PLAY is as it was.
  for (const lang of ['en', 'es', ...Object.keys(later.locales)]) {
    const said = [];
    for (const query of ['?later&microcode', '?later']) {
      const w = await open(query);
      w.use(lang);
      await w.go('play');
      const text = { en: w.words.c_microcode[0], es: w.words.c_microcode[1] }[lang] ?? w.locales[lang].c_microcode;
      const line = w.main.querySelectorAll('li').find((li) => li.textContent === text.replace('{0}', '0x129').replace('{1}', '0x12B'));
      assert.equal(line?.getAttribute('class'), query.includes('microcode') ? 'warn-c' : undefined, `${lang} ${query}`);
      said.push([w.S.checks.some((c) => c.level === 'block'), [...w.main.querySelectorAll('button')].find((b) => /\bplay\b/.test(b.getAttribute('class') ?? ''))?.getAttribute('disabled') ?? null]);
    }
    assert.deepEqual(said[0], said[1], `${lang}: a warning, never a stop`);
    assert.equal(said[0][0], false, lang);
  }
}
{
  // No row of the earlier engines beside the later ones' options.
  await later.go('performance');
  assert.ok(!later.main.textContent.includes(later.words.exp[1]) && !later.main.textContent.includes(later.words.vram_guard[1]));
}

// ---- what the card can do ----

for (const [query, mfg, dlss5, file] of [
  // RTX 40 passes 2x without a file, RTX 20 and 30 with it, and DLSS 5 is there with the openNR build.
  ['?later&files&card=40', 'cap_mfg_builtin', 'cap_nr_open', 'mfg_here_extra_later'],
  ['?later&files&card=40&mfg', 'cap_mfg_unlocker', 'cap_nr_open', 'mfg_here_extra_later'],
  ['?later&card=40', 'cap_files', 'cap_nr_open', 'mfg_here_extra_later'],
  ['?later&files&card=30', 'cap_mfg_why_later', 'cap_nr_open', 'mfg_here_needed_later'],
  ['?later&files&card=30&mfg&opennr', 'cap_mfg_unlocker', 'cap_yes', 'mfg_here_needed_later'],
  ['?later&files&card=30&opennr=off', 'cap_mfg_why_later', 'cap_nr_open', 'mfg_here_needed_later'],
  ['?later&files&card=50', 'cap_yes', 'cap_nr_model', 'mfg_here_no'],
  ['?later&files&card=50&nr', 'cap_yes', 'cap_yes', 'mfg_here_no'],
  ['?later&files&card=30&before231', 'cap_mfg_why_later', 'cap_nr_open', 'mfg_here_needed'],
  // An engine of before: the unlocker is always a file, and the driver decides on DLSS 5.
  ['?files&card=40', 'cap_mfg_why', 'cap_nr_model', 'mfg_here_extra'],
  ['?files&card=40&nr&mfg', 'cap_mfg_unlocker', 'cap_nr_driver', 'mfg_here_extra'],
]) {
  const w = await open(query);
  w.use('en');
  await w.go('nvidia');
  const cap = (name) => w.main.querySelectorAll('div.cap').find((c) => c.querySelector('b').textContent === w.words[`cap_${name}`][0]).querySelector('span').textContent;
  assert.deepEqual([cap('mfg'), cap('dlss5')], [w.words[mfg][0], w.words[dlss5][0]], query);
  assert.ok(w.main.textContent.includes(w.words[file][0]), `${query}: the unlocker's file`);
  // The shaders of a later engine are made in its own window.
  await w.go('settings');
  assert.equal(w.main.textContent.includes(w.words.sc_prepare_note[0]), !query.includes('later'), `${query}: a preparation before the start`);
}

// Where NVIDIA's generation cannot run: the engine's own, FSR's up to 2.3.0.
for (const [query, text] of [
  ['?later&files&card=30', 'cap_fg_own'],
  ['?later&files&card=40&nohags', 'cap_fg_own_hags'],
  ['?later&files&card=40', 'cap_yes'],
  ['?later&files&card=30&before231', 'cap_fg_fsr'],
  ['?later&files&card=40&nohags&before231', 'cap_fg_hags'],
  ['?files&card=30', 'cap_fg_fsr'],
]) {
  const w = await open(query);
  w.use('en');
  await w.go('nvidia');
  const cap = w.main.querySelectorAll('div.cap').find((c) => c.querySelector('b').textContent === w.words.cap_fg[0]).querySelector('span').textContent;
  assert.equal(cap, w.words[text][0], query);
}

// ---- DLSS 5: the model the player already has on this PC ----

{
  const words = later.words;
  const press = (w, key) => w.main.querySelectorAll('button').find((b) => b.textContent === words[key][0]);
  const asked = (w, name) => [...w.calls].filter((c) => c[0] === name).map((c) => JSON.parse(JSON.stringify(c[1] ?? null)));
  const fill = (key, place) => words[key][0].replace('{0}', place ? words[`nrf_at_${place}`][0] : '').replace(/(\d) (?=MB)/, '$1\u00a0');
  // ?find=none|sha|read|size|nvidia|opennr|cut|cut-sha|write|full|throw: what the search answers (else it finds the file in
  // Downloads and puts it in its place).
  for (const [query, build, said, cap] of [
    // RTX 50 and the engines of before: NVIDIA's own model.
    ['?later&files&card=50', false, fill('nrf_placed', 'downloads'), 'cap_yes'],
    ['?later&files&card=50&find=none', false, fill('nrf_none'), 'cap_nr_model'],
    ['?later&files&card=50&find=sha', false, fill('nrf_refused_sha', 'downloads'), 'cap_nr_model'],
    ['?later&files&card=50&find=read', false, fill('nrf_refused_read', 'downloads'), 'cap_nr_model'],
    ['?later&files&card=50&find=size', false, fill('nrf_refused_size', 'downloads'), 'cap_nr_model'],
    ['?files&card=40&find=none', false, fill('nrf_none'), 'cap_nr_model'],
    // The file of the same name that is the other card's.
    ['?later&files&card=50&find=opennr', false, fill('nrf_refused_opennr', 'downloads'), 'cap_nr_model'],
    ['?later&files&card=30&find=nvidia', true, fill('nrf_refused_nvidia', 'downloads'), 'cap_nr_open'],
    // RTX 20 to 40 with a later engine: the openNR build, which then has to be chosen.
    ['?later&files&card=30', true, `${fill('nrf_placed', 'downloads')} ${words.nrf_open_next[0]}`, 'cap_nr_open'],
    ['?later&files&card=30&find=none', true, fill('nrf_none'), 'cap_nr_open'],
    // The search itself failed, or the copy could not be written: said in the panel, with the way out as when not found.
    ['?later&files&card=50&find=throw', false, fill('nrf_failed'), 'cap_nr_model'],
    ['?later&files&card=50&find=write', false, fill('nrf_failed_write', 'downloads'), 'cap_nr_model'],
    ['?later&files&card=30&find=full', true, fill('nrf_failed_full', 'downloads'), 'cap_nr_open'],
    // A limit ended the search before every place was looked at: it does not say the file is not there.
    ['?later&files&card=50&find=cut', false, fill('nrf_cut'), 'cap_nr_model'],
    ['?later&files&card=50&find=cut-sha', false, `${fill('nrf_refused_sha', 'downloads')} ${fill('nrf_cut')}`, 'cap_nr_model'],
  ]) {
    const w = await open(query);
    w.use('en');
    await w.go('nvidia');
    const helped = !query.includes('find=');
    assert.ok(w.main.textContent.includes(words[build ? 'nrf_sub_open' : 'nrf_sub'][0]), `${query}: what the file is`);
    assert.ok(press(w, 'nrf_find') && !press(w, 'nrf_help_open') && !press(w, 'nrf_join'), `${query}: one button, and no way out before the search`);
    assert.ok(!w.main.querySelector('details.g-more')?.contains(press(w, 'nrf_find')), `${query}: not inside what is folded`);
    await press(w, 'nrf_find').fire('click');
    assert.deepEqual(asked(w, 'nvidia_model_find'), [{ open: build }], query);
    assert.ok(w.main.textContent.includes(said), `${query}: ${said}`);
    assert.equal(w.main.textContent.includes(words.nrf_none[0]), query.endsWith('find=none'), `${query}: "not in the usual places" only when all of them were looked at`);
    const row = w.main.querySelectorAll('div.cap').find((c) => c.querySelector('b').textContent === words.cap_dlss5[0]).querySelector('span').textContent;
    assert.equal(row, words[cap][0], `${query}: the card's row after it`);
    assert.equal(!!press(w, 'nrf_find'), !helped, `${query}: nothing left to look for once it is there`);
    assert.deepEqual([!!press(w, 'nrf_help_open'), !!press(w, 'nrf_join'), w.main.textContent.includes(words.nrf_help[0])], [!helped, !helped, !helped], `${query}: the community's channel only when it was not found`);
    if (!helped) {
      // The channel the owner named, and the invitation beside it for who is not on the server; no other address.
      await press(w, 'nrf_help_open').fire('click');
      await press(w, 'nrf_join').fire('click');
      assert.deepEqual(asked(w, 'open_link'), [{ which: 'dlss5_help' }, { which: 'fluxer' }], query);
    }
    // Another page and back: the answer of the search is not kept.
    await w.go('play');
    await w.go('nvidia');
    assert.ok(!w.main.textContent.includes(said) && !press(w, 'nrf_help_open'), `${query}: asked anew`);
  }
  // With the file there, without an engine, or on a card that cannot: nothing to look for.
  for (const query of ['?later&files&card=50&nr', '?files&card=40&nr', '?later&files&card=30&opennr', '?new']) {
    const w = await open(query);
    w.use('en');
    await w.go('nvidia');
    assert.ok(!press(w, 'nrf_find') && !w.main.textContent.includes(words.nrf_sub[0]), query);
  }
}

// ---- DLSS 5 by itself: at the start, on coming back to the window, and dropped on it ----

{
  const words = later.words;
  const asked = (w, name) => [...w.calls].filter((c) => c[0] === name).map((c) => JSON.parse(JSON.stringify(c[1] ?? null)));
  const said = (w) => w.document.getElementById('toasts').textContent;
  for (const [query, build] of [['?later&files&card=50&auto', false], ['?later&files&card=30&auto', true]]) {
    const w = await open(query);
    w.use('en');
    await w.go('nvidia');
    await w.app.dlss5ByItself(false);
    assert.deepEqual(asked(w, 'nvidia_model_auto'), [{ open: build, quick: false }], query);
    assert.ok(said(w).includes(words.nrf_placed[0].replace('{0}', words.nrf_at_downloads[0])), `${query}: it says it did`);
    assert.equal(said(w).includes(words.nrf_open_next[0]), build, `${query}: the step that is the player's`);
    assert.ok(!w.main.querySelectorAll('button').some((b) => b.textContent === words.nrf_find[0]), `${query}: the page shows it is there`);
    await w.app.dlss5ByItself(false);
    assert.equal(asked(w, 'nvidia_model_auto').length, 1, `${query}: there, and not looked for again`);
  }
  // Prepared by the launcher: said as what it is, not as found somewhere, and nothing is left to choose.
  const made = await open('?later&files&card=30&made');
  made.use('en');
  await made.go('graphics');
  const beside = () => made.main.querySelectorAll('.g-row').find((r) => r.textContent.startsWith('DLSS 5')).textContent;
  assert.ok(beside().includes(words.nr_missing[0]), 'the quick list has DLSS 5, and says that its file is missing');
  await made.app.dlss5ByItself(false);
  assert.ok(said(made).includes(words.nrf_made[0]) && !said(made).includes(words.nrf_open_next[0]));
  assert.ok(!beside().includes(words.nr_missing[0]) && !beside().includes(words.nrf_open_next[0]), 'nothing keeps it from running');
  // Not found: not a word, and on coming back not more than once a minute.
  const none = await open('?later&files&card=50');
  none.use('en');
  await none.app.dlss5ByItself(false);
  await none.app.dlss5ByItself(true);
  assert.deepEqual([asked(none, 'nvidia_model_auto').length, said(none)], [1, '']);
  // Nothing to look for: it is there, an engine and a card that cannot, or no engine.
  for (const query of ['?later&files&card=50&nr', '?later&files&card=30&opennr', '?files&card=40', '?new']) {
    const w = await open(query);
    await w.app.dlss5ByItself(false);
    assert.equal(asked(w, 'nvidia_model_auto').length, 0, query);
  }
  // Dropped on the first page: DLSS 5's file goes to its place and the page stays; what is not that is let by without a
  // word, and is a mod.
  for (const [query, file, text] of [['', 'a.zip', words.nrf_placed[0].replace('{0}', words.nrf_at_given[0])], ['&drop=none', 'a.zip', null], ['&drop=sha', 'a.zip', words.nrf_refused_sha[0].replace('{0}', words.nrf_at_given[0])], ['&nr', 'nvngx_dlssnr.dll', words.nrf_there[0]], ['&nr', 'a.zip', null], ['&nr', 'DLSS5 menu.zip', null]]) {
    const w = await open(`?later&files&card=50${query}`);
    w.use('en');
    await w.go('play');
    await w.app.dropped([`C:\\${file}`]);
    assert.equal(asked(w, 'nvidia_model_take').length, query === '&nr' ? 0 : 1, query);
    assert.equal(asked(w, 'mods_look').length, text ? 0 : 1, `dropped ${query} ${file}`);
    assert.equal(w.S.page, text ? 'play' : 'mods');
    assert.ok(said(w).includes(text || words.mo_added[0]) && (text || !/DLSS/.test(said(w))), `dropped ${query}: ${said(w)}`);
  }
}

// ---- the copies of the saved games ----

// What is imported is a copy like the others: it is offered at once, and only the player's yes puts it in use.
for (const yes of [true, false]) {
  const w = await open('?later&rich');
  w.use('en');
  await w.go('saves');
  const invoke = w.core.invoke;
  let imported = false;
  w.core.invoke = async (name, args) => {
    const r = await invoke(name, args);
    imported ||= name === 'saves_do' && args.what === 'import';
    return name === 'saves_list' && imported ? { ...r, copies: [{ id: 'copy-9-0', name: 'Imported: mine', kind: 'own', automatic: false, created: 9, slots: 1 }, ...r.copies] } : r;
  };
  w.dialog.open = async () => 'D:\\Saves';
  const done = [...w.main.querySelectorAll('button')].find((b) => b.textContent === w.words.saves_import[0]).fire('click');
  await new Promise((r) => setTimeout(r, 20));
  assert.ok(w.document.getElementById('modal').textContent.includes('Imported: mine'));
  await [...w.document.querySelectorAll('#modal button')].find((b) => b.textContent === w.words[yes ? 'v_use' : 'cancel'][0]).fire('click');
  await done;
  assert.deepEqual([...w.calls].filter(([name]) => name === 'saves_do').map(([, { what, id }]) => [what, id]), [['import', 'D:\\Saves'], ...(yes ? [['restore', 'copy-9-0']] : [])]);
}

// Those of other ports are listed with where they are, and come the same way; the folder opened is that of the engine in use.
for (const native of [false, true]) {
  const w = await open(`?later&ports${native ? '&engines=native' : ''}`);
  w.use('en');
  await w.go('saves');
  const press = (key) => w.main.querySelectorAll('button').find((b) => b.getAttribute('data-focus') === key).fire('click');
  assert.ok(['VODKA', '3 games', 'D:\\Other\\data\\7952987A\\saves', w.words.so_more[0].split('{0}')[1]].every((t) => w.main.textContent.includes(t)));
  await press('saves-D:\\Other\\data\\7952987A\\saves');
  await press('saves-open');
  await w.go('settings');
  await press('folder-settings');
  const sent = (name) => JSON.parse(JSON.stringify(w.calls.filter((c) => c[0] === name).map((c) => c[1])));
  assert.deepEqual(sent('saves_do'), [{ native, what: 'import', id: 'D:\\Other\\data\\7952987A\\saves' }]);
  assert.deepEqual(sent('open_folder'), [{ which: 'saves', native }, { which: 'settings', native }]);
}

{
  const w = await open('?later&rich&bad');
  w.use('en');
  await w.go('saves');
  const days = w.main.querySelectorAll('tbody');
  const lines = days.map((d) => d.querySelectorAll('tr').slice(1).map((r) => r.querySelector('td').textContent));
  const [played, automatic] = [w.words.saves_played[0], w.words.saves_auto[0]];
  assert.deepEqual(lines, [[played, `Before choosing another saved game${automatic}`], [played, 'Before the bank'], [played], [`Before update${automatic}`]], 'by day, the newest first');
  const titles = days.map((d) => d.querySelector('th').textContent);
  assert.deepEqual(titles.slice(0, 2), [w.words.saves_today[0], w.words.saves_yesterday[0]]);
  assert.ok(titles.slice(2).every((t) => new RegExp(`\\b20\\d\\d$`).test(t)), `older days by their date: ${titles}`);
  assert.ok(w.main.textContent.includes('(os error 112)'), 'why the last one could not be made');

  // Going back is asked first, says of when the copy is, and hands over that one.
  const back = days[1].querySelector('button');
  assert.equal(back.textContent, w.words.saves_back[0]);
  const answered = back.fire('click');
  const modal = w.document.getElementById('modal');
  assert.match(modal.textContent, new RegExp(`${played}, .*20\\d\\d.*\\d:\\d\\d`));
  await modal.querySelectorAll('button').at(-1).fire('click');
  await answered;
  assert.deepEqual(JSON.parse(JSON.stringify(w.calls.filter(([name]) => name === 'saves_do'))), [['saves_do', { native: false, what: 'restore', id: 'play-2-0' }]]);

  await w.go('play');
  assert.ok(w.main.textContent.includes('11\u00a0GB free and the game takes about 18\u00a0GB'), 'the memory that is left and what the game takes');
  const none = await open('?new');
  await none.go('saves');
  assert.equal(none.main.querySelectorAll('tbody').length, 0);
}

// ---- mods ----

{
  const words = later.words;
  const mods = async (query) => {
    // (What is dropped is no DLSS 5.)
    const w = await open(`${query}&drop=none`);
    w.use('en');
    await w.go('mods');
    const asked = (name) => [...w.calls].filter((c) => c[0] === name).map((c) => JSON.parse(JSON.stringify(c[1])));
    return { ...w, asked, key: (label) => w.main.querySelectorAll('button').find((b) => b.textContent === words[label][0]), titles: () => w.main.querySelectorAll('h2').map((t) => t.textContent) };
  };
  // The player's own, with either engine; the menu of an earlier launcher only where it is, and it is Classic's.
  for (const [query, old] of [['?later', ''], ['?later&own&oldmenu=on', 'old_menu_off'], ['?later&oldmenu=off', 'old_menu_on'], ['?new', ''], ['?later&engines=native', ''], ['?later&engines=native&own&oldmenu=on', '']]) {
    const w = await mods(query);
    assert.deepEqual(w.titles(), [...(query.includes('own') ? ['mo_title'] : []), ...(old ? ['old_menu'] : []), 'clean_title'].map((k) => words[k][0]), query);
    for (const key of ['old_menu_off', 'old_menu_on']) assert.equal(!!w.key(key), key === old, `${query}: ${key}`);
    const said = w.main.textContent;
    assert.equal(said.includes(words.mo_empty[0]), !query.includes('own'), query);
    assert.equal(said.includes('trainer.asi'), query.includes('own'), query);
    assert.equal(!!w.key('clean_do').disabled, query === '?new', `${query}: once without mods`);
    await w.key('mo_open').fire('click');
    assert.deepEqual(w.asked('open_folder'), [{ which: 'mods' }], query);
  }
  // It is turned off and on again, and not with the game open.
  const w = await mods('?later&oldmenu=on');
  await w.key('old_menu_off').fire('click');
  assert.equal(w.document.getElementById('toasts').textContent, words.old_menu_is_off[0]);
  await w.key('old_menu_on').fire('click');
  assert.deepEqual(w.asked('old_menu'), [{ tag: 'v2.0.0', on: false }, { tag: 'v2.0.0', on: true }]);
  w.S.boot.running = 'suspect';
  await w.draw(false);
  assert.ok(w.key('old_menu_off').disabled);
  // The launcher names no mod, in no language, but for what its own earlier versions put in and it no longer brings.
  for (const [key, t] of [...Object.entries(words), ...Object.values(later.locales).flatMap(Object.entries)]) {
    const no = ['mo_gone', 'old_menu_sub', 'home_radio', 'home_why_radio', 'v_q_radio'].includes(key) ? /\bVISE\b|SUSPECT Menu|https?:/ : /\bVISE\b|Kerosene|Spotify|VI Emotes|SUSPECT Menu/;
    assert.ok(!no.test([t].flat().join(' ')), `${key}: ${t}`);
  }

  const said = (w) => w.document.getElementById('toasts').textContent;
  const FILE = 'C:\\Downloads\\Trainer 1.5.zip';
  for (const engine of ['', '&engines=native']) {
    // Nothing to replace, leave out or choose: added at once, from the first page.
    const plain = await mods(`?later${engine}`);
    await plain.go('play');
    await plain.app.dropped([FILE]);
    assert.equal(plain.S.page, 'mods');
    assert.deepEqual([plain.asked('mods_look'), plain.asked('mods_add')], [[{ paths: [FILE], base: '' }], [{ paths: [FILE], base: '', replace: false }]]);
    assert.ok(said(plain).includes(words.mo_added[0]) && plain.main.textContent.includes('Trainer 1.5') && plain.main.textContent.includes(words.mo_nodata[0]));

    // With something to say, nothing is copied until the player says so.
    const card = await mods(`?later&own${engine}&look=card`);
    await card.app.dropped([FILE]);
    const text = card.main.textContent;
    for (const part of [words.mo_files[0].replace('{0}', '4'), words.mo_scripts[0].replace('{0}', 'Trainer/menu.js'), 'Trainer.asi (Trainer 1.4), Trainer/data.bin', words.mo_kept[0].replace('{0}', 'Trainer.ini'), 'setup.exe', 'install.bat', 'nvngx_dlss.dll', 'Extra.asi.off', words.mo_outside[0].replace('{0}', '4'), words.mo_loader[0]]) assert.ok(text.includes(part), `${engine}: ${part}: ${text}`);
    assert.equal(card.asked('mods_add').length, 0);
    await card.key('cancel').fire('click');
    assert.ok(card.key('mo_add') && !card.key('mo_put') && card.asked('mods_add').length === 0, 'called off');
    await card.app.dropped([FILE]);
    await card.key('mo_put').fire('click');
    assert.deepEqual(card.asked('mods_add'), [{ paths: [FILE], base: '', replace: true }]);
    assert.ok(said(card).includes(words.mo_replaced[0].replace('{0}', 'Trainer.asi, Trainer/data.bin')), said(card));
  }
  // A folder to choose, and the one chosen is what is added.
  const bases = await mods('?later&look=bases');
  await bases.app.dropped([FILE]);
  await bases.main.querySelectorAll('button').find((b) => b.textContent === 'x64').fire('click');
  assert.deepEqual(bases.asked('mods_add'), [{ paths: [FILE], base: 'Trainer pack/x64', replace: false }]);
  // What brings its own loader waits for the earlier launcher's menu to be off.
  const loader = await mods('?later&look=loader&oldmenu=on');
  await loader.app.dropped([FILE]);
  assert.ok(loader.key('mo_put').disabled && loader.main.textContent.includes(words.e_mods_old_menu[0]));
  await loader.key('old_menu_off').fire('click');
  assert.deepEqual([loader.asked('old_menu'), !!loader.key('mo_put').disabled], [[{ tag: 'v2.0.0', on: false }], false]);
  // Every reason it can be refused for is said, and the place to drop another stays.
  for (const code of modCodes) {
    const no = await mods(`?later&look=${code}${words[`e_${code}`][0].includes('{0}') ? ':some.dll' : ''}`);
    await no.app.dropped([FILE]);
    const alert = no.main.querySelector('#mods-given');
    assert.ok(alert?.textContent.includes(no.errorText(words[`e_${code}`][0].includes('{0}') ? `${code}:some.dll` : code)) && no.key('mo_add'), code);
    assert.equal(!!no.key('nav_nvidia'), code === 'mods_nvidia', code);
    await no.key('close').fire('click');
    assert.ok(!no.main.querySelector('#mods-given'), code);
  }
  assert.ok(later.errorText('mods_half:mods_taken:a.dll').includes('a.dll'), 'the first reason is said too');
  // NVIDIA's files have a page with SUSPECT NATIVE too.
  const files = await mods('?later&engines=native&look=mods_nvidia');
  await files.app.dropped([FILE]);
  await files.key('nav_graphics').fire('click');
  assert.equal(files.S.page, 'graphics');
  // Several at once: one after another, each with its own look, and one word at the end of which went in and which not.
  const all = await mods('?later&several');
  const [good, odd, stop, dll, ini] = ['a.zip', 'ask.zip', 'bad.7z', 'x.dll', 'x.ini'].map((f) => `C:\\D\\${f}`);
  const going = all.app.dropped([good, dll, odd, stop, ini]);
  await going;
  assert.deepEqual(all.asked('mods_add').map((a) => a.paths), [[good]]);
  assert.ok(all.main.textContent.includes(words.mo_nth[0].replace('{0}', '2').replace('{1}', '4')) && all.key('mo_put'), 'the second one asks');
  await all.app.dropped([FILE]);
  assert.ok(said(all).includes(words.mo_later[0]) && !all.asked('mods_look').some((a) => a.paths[0] === FILE), 'what is under way goes first');
  await all.key('cancel').fire('click');
  assert.deepEqual(all.asked('mods_look').map((a) => a.paths), [[good], [odd], [stop], [dll, ini]]);
  assert.deepEqual(all.asked('mods_add').map((a) => a.paths), [[good], [dll, ini]]);
  const sum = all.main.querySelector('#mods-given').textContent;
  for (const part of [words.mo_in[0].replace('{0}', '2'), words.mo_out[0].replace('{0}', '2'), 'a.zip', `ask.zip: ${words.mo_skip[0]}`, `bad.7z: ${words.e_mods_archive[0]}`, 'x.dll, x.ini']) assert.ok(sum.includes(part), `${part}: ${sum}`);
  assert.ok(all.key('mo_add'), 'and there is place for more');
  await all.key('close').fire('click');
  assert.ok(!all.main.querySelector('#mods-given'));
  // The page is left in the middle: what did not go in is said.
  await all.app.dropped([good, odd, stop]);
  await all.app.go('play');
  assert.ok(said(all).includes(`${words.mo_in[0].replace('{0}', 'a.zip')} ${words.mo_out[0].replace('{0}', 'ask.zip, bad.7z')}`), said(all));
  assert.ok(!all.S.given);

  // The keys that SUSPECT NATIVE leaves to mods: with one that reads them, and as its file has them.
  const keys = await mods('?later&engines=native&nativeversion=v3.2.0-beta1');
  assert.ok(keys.titles().includes(words.mo_keys[0].replace('{0}', 'SUSPECT NATIVE')));
  const [leave, f10] = ['mod_keys', 'f10_key'].map((k) => () => keys.main.querySelector(`[data-focus="keys-${k}"]`));
  for (const [el, on] of [[leave, true], [f10, true], [f10, false]]) {
    el().checked = on;
    await el().fire('change');
  }
  const whose = keys.main.querySelector('[data-focus="keys-pc_controls"]');
  assert.deepEqual(whose.querySelectorAll('option').map((o) => o.textContent), ['TrueKeys', 'Suspect', words.mo_keys_other[0]]);
  whose.value = 'external';
  await whose.fire('change');
  assert.deepEqual(keys.asked('native_options_change').map((a) => a.changes[0]), [{ key: 'mod_keys', value: '0' }, { key: 'f10_key', value: '0' }, { key: 'f10_key', value: '' }, { key: 'pc_controls', value: 'external' }]);
  assert.ok(leave().checked && !f10().checked);
  for (const query of ['?later&engines=native&nativeversion=v3.1.1', '?later&engines&nativeversion=v3.2.0', '?later']) {
    const w = await mods(query);
    assert.ok(!w.main.querySelector('[data-focus="keys-mod_keys"]') && w.asked('native_options').length === 0, query);
  }

  // Of two dropped one after the other the last counts, even if the first is looked at for longer.
  const turns = await mods('?later&files&card=50&own&look=card');
  const first = turns.app.dropped(['C:\\First.zip']), second = turns.app.dropped(['C:\\Second.zip']);
  await Promise.all([first, second]);
  assert.deepEqual(turns.asked('mods_look').map((a) => a.paths[0]), ['C:\\Second.zip']);
  // While something waits for an answer or is being added, what is dropped is not taken, and that is said.
  turns.document.getElementById('modal').hidden = false;
  await turns.app.dropped([FILE]);
  turns.document.getElementById('modal').hidden = true;
  assert.ok(said(turns).includes(words.mo_later[0]) && turns.asked('mods_look').length === 1);
  // After a session that ended badly: once without mods, when there are any on.
  for (const own of ['', '&own']) {
    const bad = await mods(`?later&rich&bad${own}`);
    await bad.go('play');
    assert.equal(!!bad.main.querySelector('.vs-warnings')?.querySelectorAll('button').some((b) => b.textContent === words.clean_do[0]), !!own, `bad${own}`);
  }
  // The guide stays as the player left it.
  const guide = await mods('?later&own');
  guide.main.querySelector('.lib-more').open = false;
  await guide.main.querySelector('.lib-more').querySelector('summary').fire('click');
  await guide.draw(false);
  assert.ok(guide.main.querySelector('.lib-more').open || guide.main.querySelector('.lib-more').getAttribute('open') != null);
  // The folder changed after the look: it is looked at again and asked, and not tried without end.
  const again = await mods('?later&addfail=mods_replace:a.asi');
  await again.app.dropped([FILE]);
  assert.deepEqual([again.asked('mods_look').length, again.asked('mods_add').length, !!again.key('mo_put')], [2, 1, true]);
  await again.key('mo_put').fire('click');
  assert.deepEqual(again.asked('mods_add').map((a) => a.replace), [false, true]);
  // With the game open nothing is looked at, and nothing can be pressed but the folder.
  const open_ = await mods('?later&own&elsewhere');
  open_.S.boot.running = 'suspect';
  await open_.app.dropped([FILE]);
  assert.ok(open_.main.textContent.includes(words.e_running[0]) && open_.asked('mods_look').length === 0);
  for (const key of ['mo_add', 'mo_folder', 'mo_remove', 'mo_bring']) assert.ok(open_.key(key).disabled, key);
  assert.ok(!open_.key('mo_open').disabled);

  // Without dropping: the two pickers, and calling them off.
  const pick = await mods('?later');
  const options = [];
  pick.dialog.open = async (o) => { options.push(o); return o.directory ? 'C:\\Mods\\A' : ['C:\\a.asi', 'C:\\a.ini']; };
  await pick.key('mo_add').fire('click');
  await pick.key('mo_folder').fire('click');
  assert.deepEqual(pick.asked('mods_look').map((a) => a.paths), [['C:\\a.asi', 'C:\\a.ini'], ['C:\\Mods\\A']]);
  assert.ok(options[0].multiple && options[1].directory);
  assert.equal(options[0].defaultPath, 'C:\\Users\\You\\Downloads');
  pick.dialog.open = async () => null;
  await pick.key('mo_add').fire('click');
  assert.equal(pick.asked('mods_look').length, 2);

  // A row for each, with what the last game said of it, and the controls say which one they are of.
  const list = await mods('?later&own&shared&elsewhere&also&mfg');
  const shown = list.main.textContent;
  for (const part of [words.mo_loaded[0], words.mo_failed[0].replace('{0}', words.mo_why_126[0]), words.mo_failed[0].replace('{0}', `long.asi: ${words.mo_why_225[0]}`), words.mo_nodata[0], words.mo_off[0], words.mo_handed[0].replace('{0}', 'ViceHook.dll'), words.mo_missing[0].replace('{0}', 'long.dll'), words.mo_there[0].replace('{0}', 'v1.0.0'), 'other.asi']) assert.ok(shown.includes(part), part);
  list.S.boot.mods.mods.find((m) => m.last.error === 126).last.needs = 'd3dx9_43.dll';
  await list.draw(false);
  assert.ok(list.main.textContent.includes(words.mo_needs[0].replace('{0}', 'd3dx9_43.dll')), 'the library that is missing is named');
  const labelled = (text) => list.main.querySelectorAll('[aria-label]').find((el) => el.getAttribute('aria-label') === text);
  const turn = labelled('Load Trainer 1.4');
  turn.checked = false;
  await turn.fire('change');
  assert.deepEqual(list.asked('mods_set'), [{ id: '1798335600', on: false }]);
  assert.ok(said(list).includes(words.mo_shared[0].replace('{0}', 'ViceHook.dll')));
  const removing = labelled('Remove Weather').fire('click');
  const modal = list.document.getElementById('modal');
  assert.ok(modal.textContent.includes(words.mo_q_remove[0].replace('{0}', 'Weather')) && list.asked('mods_remove').length === 0);
  await modal.querySelectorAll('button').at(-1).fire('click');
  await removing;
  assert.deepEqual(list.asked('mods_remove'), [{ id: '1798335601' }]);
  assert.ok(!list.main.textContent.includes('Weather'));
  await list.key('mo_bring').fire('click');
  assert.deepEqual(list.asked('mods_bring'), [{ tag: 'v1.0.0' }]);
  assert.ok(said(list).includes('radar.asi') && said(list).includes('old-trainer.asi') && !list.key('mo_bring'));
  await list.key('nav_nvidia').fire('click');
  assert.equal(list.S.page, 'nvidia');
  assert.ok(!(await mods('?later&engines=native&mfg')).key('nav_nvidia'), 'the MFG Unlocker is Classic\'s');

  // Who comes from the mods of an earlier launcher is told once, with an engine of 3.0.0 only.
  const told = (w) => w.main.querySelector('[data-home=mods]');
  for (const [query, there] of [['?later&engines=native&before', true], ['?later&engines&before', false], ['?later&engines=native', false]]) {
    const w = await mods(query);
    await w.go('play');
    assert.equal(!!told(w), there, query);
    if (!there) continue;
    assert.ok(told(w).textContent.includes(words.mo_gone[0].replace('{0}', 'v1.0.0')));
    await told(w).querySelector('button').fire('click');
    assert.ok(!told(w) && w.S.boot.config.mods_told);
    await w.reload();
    await w.draw();
    assert.ok(!told(w), 'and not again');
  }
  const third = await mods('?later&engines&before');
  third.S.boot.engines.find((e) => e.tag === 'v2.0.0').version = '3.0.0';
  await third.go('play');
  assert.ok(told(third), 'with a Classic of 3.0.0 too');

  // A loader that a start without mods may have all the same: said by its name with SUSPECT NATIVE alone, under that start.
  for (const [query, names, ...files] of [['?later&engines=native&winmm', 'winmm.dll', 'winmm.dll', 'native\\winmm.dll'], ['?later&engines=native&xinput', 'xinput1_4.dll', 'native\\xinput1_4.dll'],
    ['?later&engines=native&winmm&xinput', 'winmm.dll, xinput1_4.dll', 'winmm.dll', 'native\\winmm.dll', 'native\\xinput1_4.dll'], ['?later&engines&winmm&xinput'], ['?later&engines=native']]) {
    const w = await mods(query);
    assert.equal(w.titles().at(-1), names ? words.mo_winmm[0].replace('{0}', 'SUSPECT NATIVE').replace('{1}', names) : words.clean_title[0], query);
    if (!names) continue;
    const text = w.main.textContent;
    assert.ok(text.includes(words.mo_winmm_t[0].replace('{0}', words.clean_do[0])) && files.every((file) => text.includes(`Suspect\\native\\${file}`)), text);
  }

  // Spotify Radio still in a version: the folder waits, PLAY does not, and the notice goes once it is read.
  const radio = (w) => w.main.querySelector('[data-home=radio]');
  const press = (el, label) => el.querySelectorAll('button').find((b) => b.textContent === words[label][0]).fire('click');
  const w3 = await mods('?later&home=radio');
  await w3.go('play');
  assert.ok(radio(w3).textContent.includes(words.home_radio[0]) && w3.S.boot.home.endsWith('VIctorySuspect'));
  assert.ok(!w3.main.querySelectorAll('button').find((b) => /\bplay\b/.test(b.getAttribute('class') ?? '')).disabled, 'PLAY is as it was');
  await press(radio(w3), 'open_folder');
  assert.deepEqual(w3.asked('open_folder'), [{ which: 'home_other' }]);
  await press(radio(w3), 'close');
  assert.ok(!radio(w3) && w3.S.boot.config.radio_told);
  await w3.reload();
  await w3.draw();
  assert.ok(!radio(w3), 'and not again');
  await w3.go('settings');
  assert.ok(w3.main.textContent.includes(words.home_why_radio[0]), 'but on the Folders page');
  // Deleting that version is asked with what it does to the game; any other as always.
  await w3.go('versions');
  for (const e of w3.S.boot.engines) {
    const asking = w3.main.querySelectorAll('tr').find((r) => r.textContent.startsWith(e.tag)).querySelectorAll('button').at(-1).fire('click');
    const modal = w3.document.getElementById('modal');
    assert.equal(modal.textContent.includes(words.v_q_radio[0]), e.tag === 'v1.0.0', e.tag);
    await press(modal, 'cancel');
    await asking;
  }
  assert.equal(w3.asked('engine_remove').length, 0);
}

// ---- the data folder the player may choose at the first start ----

{
  const place = (w) => w.main.querySelector('.vs-place');
  const modal = (w) => w.document.getElementById('modal');
  const tick = () => new Promise((r) => setTimeout(r));
  const asked = (w) => [...w.calls].filter((c) => c[0] === 'home_choose').map((c) => c[1].path);
  // Only while the program says that nothing is there, in every language, and beside other notices it is in sight.
  assert.equal(place(await (async () => { const w = await open('?new'); await w.go('play'); return w; })()), null);
  const w = await open('?new&fresh&home=both_exist&twin&engines&homefail=home_place_taken:D:\\Games\\Suspect');
  for (const lang of ['es', 'ar', 'en']) {
    w.use(lang);
    await w.go('play');
    const said = (key) => ({ en: w.words[key][0], es: w.words[key][1] })[lang] ?? w.locales[lang][key];
    const plain = place(w).textContent.replace(/[\u2066-\u2069]/g, '');
    assert.ok(plain.includes(said('home_place_here').slice(0, 12)) && plain.includes(w.S.boot.home), lang);
    const title = place(w).querySelector('.vs-place-text').getAttribute('title');
    assert.ok(title.includes(said('home_place').split('{0}')[0].slice(0, 12)) && title.includes(w.S.boot.home), `${lang}: the title says it whole`);
    assert.ok(!place(w).classList.contains('is-rest') && w.main.querySelector('.is-rest'), 'the notices are folded and this is not');
  }
  // No folder picked, or a no to the question: nothing is asked of the program.
  const key = () => place(w).querySelector('button');
  await key().fire('click');
  assert.ok(modal(w).hidden);
  w.dialog.open = async () => 'D:\\Games';
  let going = key().fire('click');
  await tick();
  assert.ok(modal(w).textContent.includes('D:\\Games') && modal(w).textContent.includes('AppData'), 'what stays where it was is said before');
  await modal(w).querySelectorAll('button')[0].fire('click');
  await going;
  assert.deepEqual(asked(w), []);
  // Refused: why, with the folder as it is, and the window goes on.
  going = key().fire('click');
  await tick();
  await modal(w).querySelectorAll('button')[1].fire('click');
  await going;
  assert.deepEqual(asked(w), ['D:\\Games']);
  assert.ok(modal(w).hidden && w.document.getElementById('toasts').textContent.includes(w.words.e_home_place_taken[0].replace('{0}', 'D:\\Games\\Suspect')));
  // Taken: the window stays under the wait, with nothing to press.
  const taken = await open('?new&fresh');
  await taken.go('play');
  taken.dialog.open = async () => 'D:\\Games';
  going = place(taken).querySelector('button').fire('click');
  await tick();
  await modal(taken).querySelectorAll('button')[1].fire('click');
  await going;
  assert.ok(!modal(taken).hidden && modal(taken).textContent === taken.words.home_place_wait[1] && !modal(taken).querySelector('button'));
  // A start without the folder says which file to delete, in every language.
  for (const lang of ['en', 'es', ...Object.keys(taken.locales)]) {
    taken.use(lang);
    for (const code of ['home_note_gone:E:\\Suspect', 'home_note_bad']) assert.ok(taken.errorText(code).includes('%LOCALAPPDATA%\\Suspect\\home.txt') && (code === 'home_note_bad' || taken.errorText(code).includes('E:\\Suspect')), `${lang} ${code}`);
    // Why the launcher did not open in the new folder is said in words, inside the brackets.
    for (const why of ['launcher_ended:1', 'launcher_slow', 'launcher_slow\nhome.txt: (os error 5)']) assert.doesNotMatch(taken.errorText(`home_restart:${why}`), /launcher_|\n|[.\u3002][)\uff09]/, `${lang} ${why}`);
  }
  taken.use('es');
  assert.equal(taken.errorText('home_restart:launcher_ended:1'), 'El launcher no se ha abierto en la carpeta nueva, así que se sigue usando la de antes (El launcher se ha cerrado nada más abrirse (código 1)).');
}

// The same line, measured in a real page: whole over the main button in every state, language and size (shots.mjs, set `place`).
// Only when run by hand: the launcher's own test gives the options' file, and must not depend on a browser.
const EDGE = ['C:\\Program Files (x86)\\Microsoft\\Edge\\Application\\msedge.exe', 'C:\\Program Files\\Microsoft\\Edge\\Application\\msedge.exe'];
if (!process.argv[2] && EDGE.some(existsSync)) {
  const out = mkdtempSync(join(tmpdir(), 'suspect-place-'));
  const { status, stdout, stderr } = spawnSync(process.execPath, [at('shots.mjs'), '--set', 'place', '--only', '^$', '--port', '4330', '--out', out], { encoding: 'utf8', timeout: 180000 });
  rmSync(out, { recursive: true, force: true });
  assert.equal(status, 0, `the line of the data folder is not in sight\n${stdout}${stderr}`);
}

// ---- preparing the shaders, and the PC turned off afterwards ----

{
  const words = later.words;
  const calls = (w, name) => [...w.calls].filter((c) => c[0] === name).map((c) => JSON.parse(JSON.stringify(c[1] ?? null)));
  const press = (el, label) => el.querySelectorAll('button').find((b) => b.textContent === label);
  const tick = () => new Promise((r) => setTimeout(r));
  const start = async (query, after) => {
    const w = await open(query);
    w.use('en');
    await w.go('play');
    const modal = w.document.getElementById('modal');
    const asking = press(w.main, words.prepare_now[0]).fire('click');
    await tick();
    const picks = modal.querySelectorAll('[data-after]');
    if (picks.length) {
      // Asked every time, with none of them chosen beforehand.
      assert.deepEqual(picks.map((b) => b.getAttribute('data-after')), ['tell', 'off', 'nothing']);
      assert.ok(picks.every((b) => b.getAttribute('aria-pressed') == null && !b.classList.contains('primary')));
      assert.equal(w.document.activeElement.textContent, words.cancel[0], 'Enter alone starts nothing');
      await (after ? picks.find((b) => b.getAttribute('data-after') === after) : press(modal, words.cancel[0])).fire('click');
    }
    await asking;
    return w;
  };
  const end = async (w, more) => {
    const ended = w.prepareEnded({ payload: { after: 'tell', made: 0, missing: null, error: '', off: false, ...more } });
    const box = w.document.getElementById('poweroff');
    if (more.off) {
      assert.ok(box, 'the countdown is on the screen before it is asked for');
      w.countTo({ payload: 41 });
      assert.equal(w.document.getElementById('poweroff-left').textContent, '41');
      const cancel = w.document.getElementById('poweroff-stop');
      assert.equal(cancel.textContent, words.poweroff_stop[0]);
      assert.ok(cancel.classList.contains('prep-stop'));
    } else assert.equal(box, null);
    await ended;
    w.S.engine = { state: 'idle' };
    await w.go('play');
    return w.main.querySelector('[role=status]')?.querySelector('span').textContent ?? '';
  };

  // A cancelled question starts nothing, and what was picked goes with that one preparation.
  let w = await start('?later&shaders=none', '');
  assert.equal(calls(w, 'prepare').length, 0);
  for (const after of ['off', 'nothing', 'tell']) {
    w = await start('?later&shaders=none', after);
    assert.deepEqual(calls(w, 'prepare'), [{ after }]);
    assert.equal(calls(w, 'save_config').length, 0, 'kept in no setting');
    assert.equal(w.playText(), words.prepare_running[0]);
    assert.equal(!!press(w.main, words.prepare_keep_on[0]), after === 'off');
  }
  // The PC can be left on while the shaders are still being made.
  w = await start('?later&shaders=partly', 'off');
  await press(w.main, words.prepare_keep_on[0]).fire('click');
  assert.deepEqual([calls(w, 'poweroff_cancel').length, w.prep.after, !!press(w.main, words.prepare_keep_on[0])], [1, 'tell', false]);

  // How it ended, and the countdown only when the program says so.
  w = await start('?later&shaders=none', 'tell');
  assert.equal(await end(w, { made: 60619, missing: 0 }), words.prepared_done[0].replace('{0}', '60,619'));
  assert.equal(calls(w, 'poweroff_count').length, 0);
  w = await start('?later&shaders=none', 'off');
  assert.equal(await end(w, { after: 'off', made: 60619, missing: 7 }), `${words.prepared_missing[0].replace('{0}', '60,619').replace('{1}', '7')} ${words.poweroff_stays[0]}`);
  assert.equal(calls(w, 'poweroff_count').length, 0);
  w = await start('?later&shaders=none', 'off');
  assert.ok((await end(w, { after: 'off', error: 'prepare_failed:0x00000001' })).endsWith(words.poweroff_stays[0]));
  assert.equal(calls(w, 'poweroff_count').length, 0);
  w = await start('?later&shaders=none', 'off');
  assert.equal(await end(w, { after: 'off', error: 'cancelled' }), '', 'who stopped it needs no word on it');
  assert.ok(w.main.textContent.includes(words.shaders_none[0]));
  assert.equal(calls(w, 'poweroff_count').length, 0);
  for (const [answer, said] of [['cancelled', 'poweroff_stays'], ['start', 'poweroff_busy'], ['game', 'poweroff_busy'], ['download', 'poweroff_busy'], ['work', 'poweroff_busy'], ['launcher', 'poweroff_launcher'], ['refused', 'poweroff_refused']]) {
    w = await start(`?later&shaders=none&poweroff=${answer}`, 'off');
    assert.ok((await end(w, { after: 'off', made: 9, missing: 0, off: true })).endsWith(words[said][0]), answer);
    assert.deepEqual([calls(w, 'poweroff_count').length, w.document.getElementById('poweroff')], [1, null]);
  }
  // Its large Cancel, and Escape.
  w = await start('?later&shaders=none', 'off');
  const counting = w.prepareEnded({ payload: { after: 'off', made: 9, missing: 0, error: '', off: true } });
  const stopped = w.document.getElementById('poweroff-stop').fire('click');
  for (const f of w.document.listeners.keydown) f({ key: 'Escape' });
  await Promise.all([counting, stopped]);
  assert.ok(calls(w, 'poweroff_cancel').length >= 2);

  // The game's window closed halfway: not prepared, whatever had been made.
  w = await start('?later&shaders=none', 'off');
  assert.equal(await end(w, { after: 'off', error: 'prepare_closed' }), `${words.prepared_failed[0].replace('{0}', words.e_prepare_closed[0])} ${words.poweroff_stays[0]}`);
  // The PC slept while they were being made: it stays on, and the window says when they are ready.
  w = await start('?later&shaders=none', 'off');
  w.countTo({ payload: null });
  assert.deepEqual([w.prep.after, !!press(w.main, words.prepare_keep_on[0])], ['tell', false]);

  // What was picked goes with that preparation alone: the game started after it says nothing of it.
  const said = () => [w.playText(), !!press(w.main, words.prepare_keep_on[0]), w.main.textContent.includes(words.prepare_then_off[0])];
  w = await start('?later&shaders=none', 'off');
  assert.deepEqual(said(), [words.prepare_running[0], true, true]);
  w.S.engine = { state: 'idle' };
  await w.doPlay(false);
  assert.deepEqual(said(), [words.play_build[0], false, false], 'an earlier preparation that never said how it ended');
  w = await start('?later&shaders=none&rich', 'off');
  await end(w, { after: 'off', error: 'prepare_closed' });
  await w.doPlay(false);
  assert.equal(w.prep.ended, null, 'and what is said of the last one goes away');
  w = await start('?later&shaders=none', 'off');
  w.S.engine = { state: 'idle' };
  await w.go('bench');
  await press(w.main, words.bench_run[0].replace('{0}', '4').replace('{1}', '4')).fire('click');
  assert.deepEqual(said(), [words.play_build[0], false, false], 'a run of a comparison neither');
  assert.match(text('../ui/app.js'), /S\.engine = \{ state: 'idle' \};\r?\n\s*prep\.after = '';\r?\n\s*S\.quick = null;/, 'the end of whatever ran ends it');

  // The engines from before 2.1.0 do not say whether everything was saved: the PC would stay on, so it is not offered.
  w = await open('?later&shaders=none&before210');
  w.use('en');
  await w.go('play');
  const modal = w.document.getElementById('modal');
  const asking = press(w.main, words.prepare_now[0]).fire('click');
  await tick();
  const off = modal.querySelector('[data-after=off]');
  assert.ok(off.disabled && off.textContent.includes(words.prepare_off_old[0]) && !off.textContent.includes(words.prepare_off_about[0]));
  await off.fire('click');
  assert.ok(!modal.hidden, 'pressing it chooses nothing');
  assert.ok(!modal.querySelector('[data-after=tell]').disabled);
  await modal.querySelector('[data-after=tell]').fire('click');
  await asking;
  assert.deepEqual(calls(w, 'prepare'), [{ after: 'tell' }]);
  // No text of the first page promises steps that the engine does not take.
  for (const key of ['shaders_none', 'prepare_first']) {
    for (const t of [...words[key], ...Object.values(w.locales).map((l) => l[key])]) assert.ok(!/\btwo\b|dos pasos|deux|duas|два|zwei|doi pa|خطوتين|due passi|iki|dwóch|两步|2つ/i.test(t), `${key}: ${t}`);
  }
  // One that did start in steps says what is left, on the first page.
  w = await open('?later&shaders=partly');
  w.use('en');
  await w.go('play');
  const left = w.main.querySelectorAll('.callout').find((c) => c.textContent.includes(words.shaders_partly[0]));
  assert.ok(press(left, words.prepare_now[0]));

  // An engine of before has its own preparation, followed by nothing.
  w = await open('?later&shaders=none');
  w.use('en');
  w.S.boot.shaders = '';
  await w.go('play');
  assert.ok(!w.main.querySelector('.callout')?.textContent.includes(words.shaders_none[0]), 'nothing to say about a cache like any other');
  assert.ok(press(w.main, words.prepare_now[0]), 'and it can be asked for all the same');
  w = await open('');
  w.use('en');
  w.S.boot.prepared = false;
  await w.go('play');
  await press(w.main, words.prepare_now[0]).fire('click');
  assert.deepEqual(calls(w, 'prepare'), [{ after: 'nothing' }]);

  // SUSPECT NATIVE's own, where it can make them without the game: what is missing by its own word, and never Classic's.
  for (const [how, key] of [['none', 'shaders_none'], ['again', 'shaders_native_again'], ['partly', 'native_left'], ['ready', '']]) {
    w = await open(`?later&engines=native&shaders=partly&nativeprep=${how}`);
    w.use('en');
    await w.go('play');
    const callout = w.main.querySelectorAll('.callout').find((c) => press(c, words.prepare_now[0]));
    assert.equal(callout?.querySelector('span').textContent ?? '', key && words[key][0], how);
    assert.ok(press(w.main, words.prepare_now[0]) && !w.main.textContent.includes(words.shaders_partly[0]), `${how}: it can be asked for at any time`);
  }
  for (const [query, about] of [['', false], ['&nolist', true]]) {
    w = await open(`?later&before210&engines=native&nativeprep=none${query}`);
    w.use('en');
    await w.go('play');
    const asked = press(w.main, words.prepare_now[0]).fire('click');
    await tick();
    const dialog = w.document.getElementById('modal');
    assert.ok(dialog.textContent.includes(words.prepare_native_about[0]) && !dialog.textContent.includes(words.prepare_about[0]), 'no window of the game opens');
    assert.equal(dialog.textContent.includes(words.prepare_native_first[0]), about);
    assert.ok(!dialog.querySelector('[data-after=off]').disabled, 'it says whether everything was kept, whatever Classic\'s version does');
    await press(dialog, words.cancel[0]).fire('click');
    await asked;
  }
  w = await start('?later&engines=native&nativefiles&nativeprep=none', 'tell');
  assert.deepEqual(calls(w, 'prepare'), [{ after: 'tell' }]);
  assert.equal(w.playText(), words.prepare_native_running[0]);
  // Its pipelines without a game to open: a way out, and no "Play now" nor what a game would stop for.
  const making = () => { w.S.engine = { state: 'preparing', stage: 'native_pipelines', message: '', short: '', done: 10, total: 400 }; const box = w.document.createElement('div'); box.append(...w.playButton()); return [!!press(box, words.play_now[0]), !!press(box, words.cancel[0]), box.querySelector('.vs-quick')?.textContent || '']; };
  assert.deepEqual(making(), [false, true, '']);
  assert.equal(await end(w, { made: 2682, missing: 0, first: true }), `${words.prepared_done[0].replace('{0}', '2,682')} ${words.prepare_native_first[0]}`);
  assert.deepEqual(making(), [true, true, words.native_left[0]], 'a start after it has both again');
  w = await start('?later&engines=native&nativefiles&nativeprep=none', 'tell');
  // Its own words are folded under ours, and where there is no room for its files ours say so.
  for (const [detail, key] of [['the card was lost', 'eng_fail_prepare_failed'], ['that takes 7.5 GB on the disk of C:\\x, and 3.1 GB are free', 'native_room'], ['making its files takes 3.2 GB on the disk of C:\\x, and 1.1 GB are free', 'native_room']]) {
    const said = await end(w, { error: `native:prepare_failed:${detail}` }), fold = w.main.querySelector('[role=status]').querySelector('details');
    assert.equal(fold.querySelector('bdi').textContent, detail);
    assert.equal(said.replaceAll('\u00a0', ' '), words.prepared_failed[0].replace('{0}', words[key][0]) + fold.textContent);
  }
  // Not with the game open, not with a Native that cannot, and not without the game's folder.
  for (const [query, be] of [['&nativeprep=none&extgame=60000', () => {}], ['', () => {}], ['&nativeprep=none&nativeold', () => {}], ['&nativeprep=none&nativeno=no_engine', () => {}], ['&nativeprep=none', () => { w.S.boot.game_ok = false; }]]) {
    w = await open(`?later&engines=native&shaders=none${query}`);
    w.use('en');
    be();
    await w.go('play');
    assert.ok(!press(w.main, words.prepare_now[0]), query || 'one that cannot');
  }

  // The first of two steps says so, without a time; no other start does.
  const line = (e) => { w.S.engine = { state: 'preparing', stage: 'making', done: 10, total: 400, eta_s: null, ...e }; const box = w.document.createElement('div'); box.append(...w.playButton()); return box.querySelector('.note').textContent; };
  assert.equal(line({ step: 1 }), `${words.step_first[0]}\u00a0\u00b7 10 / 400`);
  assert.equal(line({ step: 0 }), `${words.stage_making[0]}: 10 / 400`);
  // The bar goes by the work where the engine says it, and the count stays the count.
  const bar = (e) => { w.S.engine = { state: 'preparing', stage: 'making', done: 10, total: 400, eta_s: null, ...e }; const box = w.document.createElement('div'); box.append(...w.playButton()); return box.querySelector('.fill').getAttribute('style'); };
  assert.equal(bar({ percent: 79 }), 'width:79%');
  assert.equal(bar({ percent: null }), 'width:2.5%');
  for (const key of ['step_first', 'prepare_about', 'prepare_first', 'shaders_none', 'shaders_partly', 'play_first', 'play_build', 'prepare_running', 'prepare_native_about', 'prepare_native_running', 'prepare_native_first', 'shaders_native_again']) {
    for (const t of [...words[key], ...Object.values(w.locales).map((l) => l[key])]) assert.ok(!/\d+\s*(min|мин|dakik|دق|分|h\b|hour|hora)/i.test(t), `${key} promises no time: ${t}`);
  }
}

// ---- what the card's memory may leave off is said beforehand ----

for (const [query, short] of [['?later', true], ['?later&card=50', false]]) {
  const w = await open(query);
  for (const lang of ['en', 'es', 'fr']) {
    w.use(lang);
    const words = { en: w.words.opt_memory[0], es: w.words.opt_memory[1], fr: w.locales.fr.opt_memory }[lang];
    const noted = () => w.main.querySelectorAll('.opt').filter((o) => o.textContent.includes(words)).map((o) => o.querySelector('.name').textContent);
    await w.go('presets');
    assert.equal(noted().length, short ? 2 : 0, `${query} ${lang}: PS5 Pro and the high-end PC, ${noted()}`);
    await w.go(w.placeOf({ id: 'graphics.rr_raw', group: 'graphics' })[0]);
    assert.equal(noted().length, short ? 1 : 0, `${query} ${lang}: the option itself, ${noted()}`);
  }
}

// ---- the settings as a short code ----

for (const query of ['?later&rich', '?later&running', '?later&noclipboard']) {
  const w = await open(query);
  w.use('en');
  await w.go('presets');
  const panel = () => w.main.querySelectorAll('section.panel').find((s) => s.querySelector('h2')?.textContent === w.words.share_title[0]);
  const press = (key, ...fill) => panel().querySelectorAll('button').find((b) => b.textContent === w.words[key][0].replace('{0}', fill[0]));
  const said = (name) => [...w.calls].filter((c) => c[0] === name).map((c) => JSON.parse(JSON.stringify(c[1] ?? null)));
  assert.equal(w.main.querySelectorAll('section.panel').filter((s) => !s.classList.contains('o-news')).indexOf(panel()), 0, 'the first of its page');

  // The code is on the panel whether or not the clipboard takes it.
  await press('share_copy').fire('click');
  const code = panel().querySelector('pre').textContent;
  assert.match(code, /^VS1[0-9A-Z]+$/);
  assert.deepEqual(w.copied, query.includes('noclipboard') ? [] : [code]);
  assert.equal(w.document.getElementById('toasts').textContent.includes(code), !query.includes('noclipboard'));
  assert.equal(panel().textContent.includes('HUD scale'), query.includes('rich'), 'an option of F10 alone by its name');

  // Another player's: a whole message goes to the program as it was pasted.
  const look = async (text) => {
    const done = press('share_paste').fire('click');
    const modal = w.document.getElementById('modal');
    const field = modal.querySelector('input');
    assert.ok(Number(field.getAttribute('maxlength')) >= text.length, 'the field cuts nothing');
    field.value = text;
    await modal.querySelectorAll('button').at(-1).fire('click');
    await done;
  };
  const message = `${'try mine, '.repeat(29)}VS1CF7`.padEnd(300, '!');
  await look(message);
  assert.deepEqual(said('share_look'), [{ text: message }]);
  const list = panel().querySelectorAll('li').map((l) => l.textContent);
  assert.equal(list.length, 3);
  assert.ok(list[0].startsWith('Upscaler: ') || list[0].startsWith(`${w.OPTION_TEXT['graphics.upscaler'][3] || rows.find((r) => r.id === 'graphics.upscaler').label}: `), list[0]);
  assert.equal(list[0].includes('SUSPECT_UPSCALER'), query.includes('rich'), 'a variable that wins over it is said');
  assert.equal(list[2], 'HUD placement: Default → Screen edges');
  assert.ok(!/undefined|\{\d\}|graphics\./.test(panel().textContent), panel().textContent);
  assert.equal(panel().querySelector('pre'), null, 'one thing at a time');

  // With the game open it can only be looked at.
  assert.equal(!!press('apply').disabled, query.includes('running'));
  assert.equal(w.main.textContent.includes(w.words.opt_running[0]), query.includes('running'));
  if (query.includes('running')) continue;
  await press('apply').fire('click');
  assert.deepEqual(said('share_use'), [{ text: message }]);
  assert.equal(panel().querySelectorAll('li').length, 0);
  await press('opt_undo_do', w.words.share_undo[0]).fire('click');
  assert.equal(said('settings_undo').length, 1);

  // The same settings, a wrong code, and no code at all.
  await look(code);
  // With something of it left out, the player does not have the settings of the code.
  const [here, other] = query.includes('rich') ? ['share_no_change', 'share_same'] : ['share_same', 'share_no_change'];
  assert.ok(panel().textContent.includes(w.words[here][0]) && !panel().textContent.includes(w.words[other][0]) && !press('apply'));
  await press('ok').fire('click');
  assert.ok(!panel().textContent.includes(w.words[here][0]));
  await look('hello');
  assert.ok(w.document.getElementById('toasts').textContent.includes(w.words.e_share_none[0]));
  const looked = said('share_look').length;
  await look('  ');
  assert.equal(said('share_look').length, looked);

  // A code made before a change is not shown after it.
  await press('share_copy').fire('click');
  await w.main.querySelectorAll('button').find((b) => b.textContent === w.words.apply[0]).fire('click');
  assert.equal(panel().querySelector('pre'), null);
}

// ---- the settings of another launcher ----

const soon = (ms) => new Promise((done) => setTimeout(done, ms));
for (const query of ['?later&import', '?later&import&rich', '?later&import=keys', '?later&import=changed', '?later&import&running', '?later']) {
  const w = await open(query);
  w.use('en');
  const said = (name) => [...w.calls].filter((c) => c[0] === name).map((c) => JSON.parse(JSON.stringify(c[1] ?? null)));
  const toasts = () => w.document.getElementById('toasts').textContent;
  const on = (key) => w.main.querySelectorAll('button').find((b) => b.getAttribute('data-focus') === key);

  // Offered on the first page, and never again once it is refused.
  await w.go('play');
  await soon();
  assert.equal(!!on('import-later'), query.includes('import'), query);
  assert.deepEqual(said('import_find'), [{ asked: false }]);
  if (query.includes('import')) {
    assert.ok(w.main.textContent.includes(w.words.import_offer[0].replace('{0}', 'VODKA, larp-more-better')), 'the ones that can be read');
    await on('import-later').fire('click');
    assert.equal(said('save_config').at(-1).config.import_seen, true);
    assert.ok(!on('import-later'));
    await w.go('play');
    await soon();
    assert.ok(!on('import-later') && said('import_find').length === 1, 'and nothing is read for it');
  }
  assert.deepEqual([said('import_look'), said('import_use')], [[], []], 'nothing by itself');

  await w.go('settings');
  const panel = () => w.main.querySelectorAll('section.panel').find((s) => s.querySelector('h2')?.textContent === w.words.import_title[0]);
  const tick = (key) => panel().querySelectorAll('input').find((i) => i.getAttribute('data-focus') === `import-${key}`);
  const button = (key) => panel().querySelectorAll('button').find((b) => b.getAttribute('data-focus') === key);
  const turn = (key, checked) => { const el = tick(key); el.checked = checked; return el.fire('change'); };
  assert.equal(panel().textContent.includes(w.words.import_none[0]), !query.includes('import'));
  if (!query.includes('import')) {
    // Chosen by hand: a folder without settings, a file, and nothing.
    const dialogs = [];
    const picked = [null, 'bad', 'mine.toml'];
    w.dialog.open = async (what) => { dialogs.push(what); return picked.shift(); };
    await button('import-folder').fire('click');
    assert.equal(said('import_look').length, 0);
    await button('import-folder').fire('click');
    assert.ok(toasts().includes(w.words.e_import_unknown[0]) && !tick('picture'));
    await button('import-file').fire('click');
    assert.ok(tick('picture') && dialogs[1].directory && dialogs[2].filters[0].extensions.includes('toml'));
    continue;
  }
  assert.ok(panel().textContent.includes('larp-more-better 0.8.1') && panel().textContent.includes(w.words.e_import_broken[0]) && button('import-B').disabled);
  await button('import-V').fire('click');
  assert.deepEqual(said('import_look'), [{ path: 'V', ask: { picture: true, controls: true, game: false, pad: null } }], 'the folder of the game stays where there is one');
  const list = () => panel().querySelectorAll('ul.o-diff')[0].querySelectorAll('li').map((l) => l.textContent);
  assert.equal(list().length, 3);
  assert.equal(list()[2], `${w.words['n_controls.sensitivity'][0]}: Default → 1.5`);
  assert.ok(panel().textContent.includes('perf_alerts: always') && !/undefined|\{\d\}|controls\.[a-z]/.test(panel().textContent), panel().textContent);
  if (query.includes('rich')) for (const n of ['newer', 'lines', 'options_broken', 'data_elsewhere', 'keys_elsewhere', 'file_broken']) assert.ok(panel().textContent.includes(w.words[`import_n_${n}`][0]), n);

  // The game's control setting has to be said for keys that went by it.
  const say = async (key) => {
    await panel().querySelectorAll('button').find((b) => b.textContent === w.words[key][0]).fire('click');
    await new Promise((done) => setTimeout(done));
  };
  const keys = query.includes('=keys');
  assert.equal(!!button('import-apply').disabled, keys || query.includes('running'));
  if (keys) {
    await say('keys_old_classic');
    assert.equal(said('import_look').at(-1).ask.pad, 'classic');
    assert.ok(!button('import-apply').disabled);
  }
  const parts = () => panel().querySelectorAll('details').map((d) => [d.querySelector('summary').textContent, d.querySelectorAll('li').map((l) => l.textContent)]);
  const byKey = parts().find(([name]) => name === w.words.import_keys[0].replace('{0}', '7'))[1];
  assert.deepEqual([byKey.length, ...byKey.slice(0, 3)], [7, 'Jump (X): Space → J', `Another key for X: R → ${w.words.opt_no_key[0]}`, 'Headlights: H → Default'], 'each key can be seen');
  // Each group can be left out, and the look is made again.
  await turn('picture', false);
  assert.equal(list().length, 1);
  await turn('controls', false);
  assert.ok(panel().textContent.includes(w.words.import_same[0]) && !button('import-apply'));
  await turn('picture', true);
  assert.ok(!panel().textContent.includes(w.words.import_game_undo[0]) && tick('game').parentNode.parentNode.textContent.includes('E:\\Games\\Example VI'), 'which folder it is');
  await turn('game', true);
  assert.ok(panel().textContent.includes(w.words.import_game_undo[0]));
  assert.deepEqual(said('import_look').at(-1).ask, { picture: true, controls: false, game: true, pad: keys ? 'classic' : null });
  assert.equal(said('import_use').length, 0);
  if (query.includes('running')) { assert.ok(button('import-apply').disabled && panel().textContent.includes(w.words.opt_running[0])); continue; }

  // Cancelled, nothing is asked for.
  await button('import-close').fire('click');
  assert.ok(!tick('picture') && said('import_use').length === 0);
  assert.equal(w.document.activeElement, button('import-V'), 'the keyboard goes on from the one that was looked at');
  await button('import-L').fire('click');
  if (keys) await say('keys_old_default');
  await turn('game', true);
  await button('import-apply').fire('click');
  assert.equal(said('import_use').length, 1);
  assert.equal(said('import_use')[0].stamp, JSON.stringify(said('import_use')[0].ask), 'what was looked at');
  if (query.includes('changed')) { assert.ok(toasts().includes(w.words.e_import_changed[0]) && tick('picture') && w.document.activeElement === button('import-apply')); continue; }
  assert.ok(!tick('picture') && panel().textContent.includes(w.words.import_done[0].replace('{0}', 'larp-more-better 0.8.1')) && list().length === 3);
  assert.equal(w.S.boot.config.game_dir, 'E:\\Games\\Example VI', 'the window knows the new folder');
  assert.equal(w.S.boot.config.import_seen, true);
  assert.ok(panel().textContent.includes(w.words.import_game_undo[0]), 'an undo does not reach the folder');
  assert.ok(w.main.contains(w.document.activeElement) && w.document.activeElement.localName === 'button');
  await panel().querySelectorAll('button').find((b) => b.textContent === w.words.opt_undo_do[0].replace('{0}', w.words.import_undo[0])).fire('click');
  assert.equal(said('settings_undo').length, 1);
  assert.ok(!panel().textContent.includes(w.words.import_done[0].replace('{0}', 'larp-more-better 0.8.1')), 'the result is of what was');
}

/** The settings page of a window where one of them is being looked at. */
async function importing(query) {
  const w = await open(query);
  w.use('en');
  await w.go('settings');
  const box = () => w.document.getElementById('o-import');
  const part = (key) => box().querySelectorAll('button, input').find((el) => el.getAttribute('data-focus') === key);
  const turn = (key, checked) => { const el = part(`import-${key}`); el.checked = checked; return el.fire('change'); };
  await part('import-L').fire('click');
  return { ...w, box, part, turn, used: () => [...w.calls].filter((c) => c[0] === 'import_use').map((c) => JSON.parse(JSON.stringify(c[1]))) };
}
{
  // The first page is there before anybody knows what the other launchers have, and the offer comes to it later.
  const w = await open('?later&import=slow');
  await w.go('play');
  assert.ok(w.main.textContent.length > 40 && !w.main.querySelector('[data-focus=import-later]'));
  await soon(60);
  assert.ok(w.main.querySelector('[data-focus=import-later]'));
  await w.draw();
  assert.ok(w.main.querySelector('[data-focus=import-later]'), 'and stays when the page is drawn again');
  assert.equal([...w.calls].filter((c) => c[0] === 'import_find').length, 1);
}
{
  // Two switches, one after the other, before the first look comes back: the later one takes both into account.
  const w = await importing('?later&import=slow');
  const slow = w.turn('picture', false);
  assert.ok(w.part('import-apply').disabled, 'what is on screen is not what would be done');
  await w.part('import-apply').fire('click');
  assert.equal(w.used().length, 0);
  const quick = w.turn('game', true);
  await Promise.all([slow, quick]);
  assert.ok(!w.part('import-picture').checked && w.part('import-game').checked && !w.part('import-apply').disabled);
  // An older look that comes back last says nothing any more.
  const older = w.turn('controls', false);
  await w.turn('picture', true);
  await w.turn('controls', true);
  await older;
  assert.ok(w.part('import-picture').checked && w.part('import-controls').checked && w.box().textContent.includes('60'), w.box().textContent);
  // Cancelled in the middle of a look, it does not come back.
  const gone = w.turn('picture', false);
  await w.part('import-close').fire('click');
  await gone;
  assert.ok(!w.part('import-picture'));
  // Pressed twice, it is brought once.
  await w.part('import-L').fire('click');
  const apply = w.part('import-apply');
  const both = [apply.fire('click'), apply.fire('click')];
  assert.ok(w.part('import-V').disabled && w.part('import-picture').disabled, 'nothing else meanwhile');
  await Promise.all(both);
  assert.equal(w.used().length, 1);
}
{
  // Every option that changes can be seen, also after the first forty.
  const w = await importing('?later&import=many');
  assert.equal(w.box().querySelectorAll('ul.o-diff').slice(0, 2).flatMap((l) => l.querySelectorAll('li')).length, 61);
  assert.ok(w.box().querySelectorAll('summary').some((s) => s.textContent === w.words.opt_and_more[0].replace('{0}', '21')));
}
{
  // Only the folder of the game: no copy is made and there is nothing to undo, and that is not said.
  const w = await importing('?later&import');
  await w.turn('picture', false);
  await w.turn('controls', false);
  await w.turn('game', true);
  assert.ok(!w.box().textContent.includes(w.words.import_copy[0]) && w.box().textContent.includes(w.words.import_game_undo[0]));
  const was = w.S.boot.config.game_dir;
  await w.part('import-apply').fire('click');
  assert.ok(was && w.box().textContent.includes(w.words.import_game_was[0].replace('{0}', was)), 'how to go back');
  assert.ok(!w.part('undo') && w.document.activeElement === w.part('import-L'), w.box().textContent);
}
{
  // One with nothing for here is listed and not offered. An older engine has no such page, and says why.
  const w = await open('?later&import=empty');
  await w.go('play');
  await soon();
  assert.ok(!w.main.querySelector('[data-focus=import-later]'));
  const old = await open('?import');
  old.use('en');
  await old.go('settings');
  assert.ok(old.main.textContent.includes(old.words.import_title[0]) && old.main.textContent.includes(old.words.import_engine[0]));
  await old.main.querySelector('[data-focus=import-versions]').fire('click');
  assert.equal(old.S.page, 'versions');
  assert.deepEqual([...old.calls].filter((c) => c[0].startsWith('import_')), []);
}

// ---- what a picture mode does with the player's resolution ----

{
  const changes = (w, from, to) => w.words.p_size[0].replace('{0}', from).replace('{1}', to);
  const keeps = (w, size) => w.words.p_size_own[0].replace('{0}', size);
  const said = (w) => Object.fromEntries(w.main.querySelectorAll('.card').filter((c) => c.getAttribute('data-focus')?.startsWith('picture-')).map((c) => [c.getAttribute('data-focus').slice(8), c.querySelector('.p-size')?.textContent ?? '']));
  const pick = async (w, mode) => {
    const list = w.main.querySelectorAll('.g-row').map((r) => r.querySelector('select')).filter(Boolean)[0];
    list.value = mode;
    await list.fire('change');
    return w.main.querySelector('.g-notes').textContent;
  };
  const sized = ['1080p-to-1440p', '1080p-upscaled', 'native-1440p'];
  for (const [query, change, keep] of [
    // The player's own size, on a monitor of 1920 × 1080.
    ['?later&size=1680x1050', ['1680 × 1050', '2560 × 1440'], '1680 × 1050'],
    // The monitor's, in pixels: a size nobody chose is not said to stay.
    ['?later', ['1920 × 1080', '2560 × 1440'], ''],
    // What it writes is what there is.
    ['?later&size=2560x1440', null, '2560 × 1440'],
  ]) {
    const w = await open(query);
    w.use('en');
    await w.go('graphics');
    const cards = said(w);
    for (const mode of sized) assert.equal(cards[mode], change ? changes(w, ...change) : '', `${query} ${mode}`);
    for (const mode of ['series-s', 'series-s-upscaled', 'series-x']) assert.equal(cards[mode], keep ? keeps(w, keep) : '', `${query} ${mode}`);
    assert.deepEqual([cards.custom, cards['ps5-pro']], ['', ''], `${query}: they say nothing of the size`);
    // In the first list it is said before "Apply".
    assert.equal(w.main.querySelector('.g-notes').textContent, '');
    assert.equal(await pick(w, 'native-1440p'), change ? changes(w, ...change) : '', query);
    assert.equal(await pick(w, 'series-x'), keep ? keeps(w, keep) : '', query);
    assert.equal(w.calls.filter((c) => c[0] === 'settings_change').length, 0, 'said before anything is written');
    // Beside its list among all the options, by what each one does.
    w.S.draft = null;
    await w.go('options');
    const line = w.main.querySelector('[data-option=suspect.picture_mode]').textContent;
    const names = (modes) => modes.map((m) => w.words[`p_${m}`][0]).join(' · ');
    if (change) assert.ok(line.includes(`${names(sized)}. ${changes(w, ...change)}`), line);
    assert.equal(line.includes(keep ? `${names(['series-s-upscaled', 'series-s', 'series-x'])}. ${keeps(w, keep)}` : w.words.p_size_own[0].split('{0}')[0]), !!keep, line);
    for (const lang of [...Object.keys(w.locales), 'es']) {
      w.use(lang);
      await w.go('graphics');
      const own = said(w)['series-x'];
      assert.ok(!keep || (own.includes(keep) && !own.includes('{0}')), `${lang}: ${own}`);
    }
  }
  // The monitor of the player's choice, not the main one.
  const w = await open('?later');
  w.use('en');
  await w.go('graphics');
  const { monitors, rows: options } = w.S.view;
  monitors[0] = { ...monitors[0], width: 3840, height: 2160 };
  monitors[1] = { ...monitors[1], width: 2560, height: 1440 };
  assert.equal(w.modeSize('native-1440p')[0], changes(w, '3840 × 2160', '2560 × 1440'));
  options.find((r) => r.id === 'display.monitor').value = monitors[1].device;
  assert.equal(w.modeSize('native-1440p'), null, 'it has 2560 × 1440 already');
  // A screen the game has no size for: the one the engine gives it (monitor.rs of suspect-gpu has the same list).
  for (const [width, height, drawn] of [
    [1366, 768, '1280 × 720'], [1600, 900, '1280 × 720'], [2880, 1620, '2560 × 1440'], [5120, 2880, '3840 × 2160'], [2256, 1504, '1920 × 1080'],
    [2880, 1800, '2560 × 1440'], [1024, 768, '1280 × 720'], [2560, 1600, '2560 × 1600'], [1920, 1200, '1920 × 1200'], [3440, 1440, '3440 × 1440'], [5120, 1440, '5120 × 1440'],
  ]) {
    monitors[1] = { ...monitors[1], width, height };
    assert.equal(w.modeSize('native-1440p')?.[0], drawn === '2560 × 1440' ? undefined : changes(w, drawn, '2560 × 1440'), `${width}x${height}`);
  }
}

// ---- what a press asks for ----
const asked = (name) => later.calls.filter((c) => c[0] === name).map((c) => JSON.parse(JSON.stringify(c[1])));
const button = (label) => later.main.querySelectorAll('button').find((b) => b.textContent === label);
{
  later.use('en');
  await later.go('graphics');
  const line = later.main.querySelector('[data-option=graphics.vignette]');
  const box = line.querySelector('input');
  box.checked = false;
  await box.fire('change');
  assert.deepEqual(asked('settings_change').at(-1), { changes: [{ id: 'graphics.vignette', value: 'off' }] });
  // Its default is no choice: the key leaves the file.
  const again = later.main.querySelector('[data-option=graphics.vignette]').querySelector('input');
  again.checked = true;
  await again.fire('change');
  assert.deepEqual(asked('settings_change').at(-1), { changes: [{ id: 'graphics.vignette', value: null }] });
  // But an add-on's off is said: without its key one that is in the game folder comes back on.
  await later.go('settings');
  const addon = later.main.querySelector('[data-option=addons.ultimate_edition]').querySelector('input');
  addon.checked = false;
  await addon.fire('change');
  assert.deepEqual(asked('settings_change').at(-1), { changes: [{ id: 'addons.ultimate_edition', value: 'off' }] });
  const more = later.main.querySelector('[data-option=addons.extra_ids]').querySelector('input');
  more.value = '';
  await more.fire('change');
  assert.deepEqual(asked('settings_change').at(-1), { changes: [{ id: 'addons.extra_ids', value: null }] });
  await later.go('graphics');

  // The first list of a page is written with one press, together.
  const before = asked('settings_change').length;
  const list = later.main.querySelectorAll('.g-row').map((r) => r.querySelector('select')).filter(Boolean);
  list[0].value = 'series-s';
  await list[0].fire('change');
  assert.equal(asked('settings_change').length, before, 'not before it is applied');
  assert.deepEqual({ ...later.S.draft }, { 'suspect.picture_mode': 'series-s' });
  await button(later.words.pro_apply[0]).fire('click');
  assert.deepEqual(asked('settings_change').at(-1), { changes: [{ id: 'suspect.picture_mode', value: 'series-s' }] });
  assert.equal(later.S.draft, null);

  // The search leaves what it finds.
  later.S.raw = false;
  await later.go('options');
  const find = later.main.querySelector('#o-find');
  find.value = 'motion blur';
  await find.fire('input');
  const left = later.main.querySelectorAll('.o-line').filter((l) => !l.hidden).map((l) => l.getAttribute('data-option'));
  assert.deepEqual(left.sort(), ['graphics.motion_blur', 'graphics.motion_blur_limit', 'graphics.motion_blur_scale']);
  assert.ok(!drawn(later.main).some((id) => id.startsWith('raw_block.')), 'the raw fields wait for their switch');
  later.use('es');
  await later.go('options');
  const spanish = later.main.querySelector('#o-find');
  spanish.value = 'nivel de NEGRO hdr';
  await spanish.fire('input');
  assert.deepEqual(later.main.querySelectorAll('.o-line').filter((l) => !l.hidden).map((l) => l.getAttribute('data-option')), ['suspect.game_hdr_black_level']);
  spanish.value = 'videos';
  await spanish.fire('input');
  assert.ok(later.main.querySelectorAll('.o-line').filter((l) => !l.hidden).some((l) => l.getAttribute('data-option') === 'graphics.movies'), 'with or without accents');
  later.use('en');

  // A number stays within its range.
  await later.go('display');
  const limit = later.main.querySelector('[data-option=display.frame_rate]').querySelector('input');
  limit.value = '5000';
  await limit.fire('change');
  assert.deepEqual(asked('settings_change').at(-1), { changes: [{ id: 'display.frame_rate', value: '1000' }] });

  // The standard keys come back from the page of the keys, with a question and a way back beside them.
  await later.go('controls');
  assert.equal(button(later.words.opt_undo[0]), undefined, 'the last change was no key');
  const restored = button(later.words.keys_default_do[0]).fire('click');
  const question = later.document.getElementById('modal');
  assert.ok(question.textContent.includes(later.words.keys_default_q[0]));
  await question.querySelectorAll('button').at(-1).fire('click');
  await restored;
  assert.deepEqual(asked('settings_reset').at(-1), { ids: ['controls.preset'], every: false });
  await button(later.words.opt_undo[0]).fire('click');
  assert.equal(later.calls.filter((c) => c[0] === 'settings_undo').length, 1);
  // Those of 1.x: which setting the game had is asked only when it decided them.
  for (const [query, buttons, about, pads] of [
    ['?later&rich', ['keys_old_default', 'keys_old_classic'], ['keys_old_sub'], ['default', 'classic']],
    ['?later&rich&ownkeys', ['keys_old_do'], ['keys_old_own', 'keys_old_part'], ['classic']],
    ['?later&rich&badkeys', [], ['keys_old_unread'], []],
    ['?later', [], [], []],
  ]) {
    const w = await open(query);
    w.use('en');
    await w.go('controls');
    const words = ['keys_old_default', 'keys_old_classic', 'keys_old_do', 'keys_old_sub', 'keys_old_own', 'keys_old_part', 'keys_old_unread', 'keys_old'];
    const shown = words.filter((k) => w.main.querySelectorAll('.opt').some((o) => o.textContent.includes(w.words[k][0])));
    assert.deepEqual(shown, words.filter((k) => [...buttons, ...about, ...(about.length ? ['keys_old'] : [])].includes(k)), query);
    for (const [at, label] of buttons.entries()) {
      const answered = w.main.querySelectorAll('button').find((b) => b.textContent === w.words[label][0]).fire('click');
      const modal = w.document.getElementById('modal');
      assert.ok(modal.textContent.includes(w.words.keys_old_q[0]), label);
      await modal.querySelectorAll('button').at(-1).fire('click');
      await answered;
      assert.deepEqual(JSON.parse(JSON.stringify(w.calls.filter((c) => c[0] === 'old_keys_bring').at(-1)[1])), { pad: pads[at] });
      assert.ok(w.main.querySelectorAll('button').some((b) => b.textContent === w.words.opt_undo[0]), 'and it can be undone there');
    }
  }
  // The settings the engine played well with can be put back: from Diagnostics, and beside the notice of a crash.
  const kept = await open('?later&bad&stable');
  kept.use('en');
  for (const page of ['diag', 'play']) {
    await kept.go(page);
    const press = kept.main.querySelectorAll('button').find((b) => b.textContent === kept.words.stable_go[0]);
    assert.ok(press && press.getAttribute('disabled') == null, `${page}: the way back to the stable settings`);
    const answered = press.fire('click');
    const modal = kept.document.getElementById('modal');
    assert.ok(modal.textContent.includes(kept.words.stable_q_later[0].split('{0}')[1]), `${page}: it says where the present ones stay`);
    await modal.querySelectorAll('button').at(-1).fire('click');
    await answered;
  }
  assert.equal(kept.calls.filter(([name]) => name === 'stable_restore').length, 2);
  // Diagnostics with SUSPECT NATIVE: neither of Classic's two switches, and nothing sends to them. With Classic both are there.
  for (const engine of ['native', 'classic']) {
    const w = await open(`?engines=${engine}&nativelost`);
    w.use('en');
    await w.go('diag');
    const said = (key) => w.main.textContent.includes(w.words[key][0]), native = engine === 'native';
    for (const key of ['d_measure', 'd_dred']) assert.equal(said(key), !native, `${engine}: ${key}`);
    // Of a session of Native's, whichever engine is chosen now.
    for (const key of ['ad_native_again', 'ad_driver', 'd_no_curve_native']) assert.ok(said(key), `${engine}: ${key}`);
    for (const key of ['ad_dred', 'ad_async_compute', 'd_no_curve']) assert.ok(!said(key), `${engine}: ${key} is not said`);
    // And of one of Classic's: DRED and asynchronous compute only where their switches are.
    await w.main.querySelectorAll('tr').find((row) => row.textContent.includes(w.words.end_gpu[0]) && row.textContent.includes('v1.0.0')).fire('click');
    await w.draw();
    assert.ok(said('ad_textures'), engine);
    for (const key of ['ad_dred', 'ad_async_compute']) assert.equal(said(key), !native, `${engine}: ${key} for a session of Classic's`);
  }

  await later.go('pc');
  assert.equal(asked('large_pages_allow').length + asked('pagefile_fix').length + asked('driver_profile').length, 0, 'looking at a page changes nothing of Windows');
}

// ---- the two engines of 3.0.0 ----
{
  const NAMES = ['SUSPECT NATIVE', 'SUSPECT CLASSIC'];
  const switches = (w) => w.main.querySelectorAll('.vs-engine');
  const inUse = (w) => switches(w).filter((b) => b.getAttribute('aria-pressed') === 'true').map((b) => b.getAttribute('data-engine'));
  const pressOf = (w, key) => w.main.querySelectorAll('button').find((b) => b.textContent === w.words[key][0]);
  const chosen = (w) => [...w.calls].filter(([name]) => name === 'set_engine').map(([, args]) => args.engine);
  // A program that has one engine alone: no switch, and the window as it was.
  await later.go('play');
  assert.equal(later.S.engines, null);
  assert.equal(switches(later).length, 0);
  for (const code of ['no_gpu', 'no_dx12', 'sm_old', 'no_mesh_shaders', 'no_dxr', 'driver_old', 'vram_low', 'gpu_old', 'no_nvidia', 'no_engine']) assert.ok(later.words[`eng_why_${code}`], `the verdict "${code}" has no text`);
  for (const stage of ['native_files', 'native_programs', 'native_pipelines']) assert.ok(later.words[`stage_${stage}`], `the stage "${stage}" has no text`);
  // The lines of the list before playing that are SUSPECT NATIVE's (`checks.rs`, `checks_for`).
  for (const code of ['gpu', 'no_gpu', 'no_dx12', 'no_mesh_shaders', 'gpu_old', 'sm_old', 'driver_old', 'driver_old_low', 'no_rebar', 'rebar', 'rebar_unoffered', 'rebar_none', 'rebar_unknown']) assert.ok(later.words[`c_${code}`], `the check "${code}" has no text`);
  const count = (w, name) => [...w.calls].filter((c) => c[0] === name).length;

  // Why SUSPECT NATIVE has work before the game, what the game will stop for if it opens before all of it is made, and both by every word of the program's.
  {
    const w = await open('?later&engines=native');
    w.use('en');
    const said = (e) => { w.S.engine = { state: 'preparing', stage: 'native_files', message: '', short: '', done: 0, total: 0, ...e }; const box = w.document.createElement('div'); box.append(...w.playButton()); return box.querySelector('.vs-quick')?.textContent || ''; };
    const en = (key) => w.words[key][0];
    const codes = [...text('../src-tauri/src/native.rs').split('#[cfg(test)]')[0].matchAll(/"native_(new|update|card|first|left|next|room)"/g)].map((m) => m[1]);
    assert.equal(new Set(codes).size, 7, 'the words of native.rs were not found');
    assert.equal(said({}), '');
    assert.equal(said({ message: 'native_new' }), en('play_build_native'));
    for (const code of ['native_update', 'native_card']) {
      assert.equal(said({ message: code }), en(code));
      assert.equal(w.playText(), en(code));
    }
    assert.equal(said({ message: 'native_card', stage: 'native_pipelines' }), `${en('native_card')} ${en('native_left')}`, 'said beside "Play now", before it is pressed');
    assert.equal(said({ message: 'native_new', stage: 'native_pipelines', short: 'native_first' }), en('native_first'));
    // While the game is open, and (no room on the disk) until a start has it.
    const notice = async (engine, noRoom) => { Object.assign(w.S, { engine, noRoom }); await w.go('play'); return (w.main.querySelector('.vs-notice')?.textContent || '').replaceAll('\u00a0', ' '); };
    for (const short of ['native_first', 'native_left', 'native_next', 'native_room']) assert.equal(await notice({ state: 'running', short }, short === 'native_room'), en(short));
    assert.equal(await notice({ state: 'idle' }, true), en('native_room'));
    assert.equal(await notice({ state: 'running', short: '' }, false), '');
    assert.equal(await notice({ state: 'idle' }, false), '');
    w.S.engines.active = 'classic';
    assert.equal(await notice({ state: 'idle' }, true), '', 'it was said of the other engine');
  }
  // A start from a shortcut that opened the window: begun here as it was asked, or, where it goes on, only followed.
  for (const [query, begun] of [['prepare_first&clean', [{ safe: false, clean: true }]], ['prepare_first', [{ safe: false, clean: false }]], ['prepare_first&going', []], ['no_game', []]]) {
    const w = await open(`?later&engines=native&quick=${query}`);
    await w.window.openedQuick();
    await new Promise((r) => setTimeout(r, 0));
    assert.deepEqual([...w.calls].filter((c) => c[0] === 'play').map((c) => ({ ...c[1] })), begun, query);
    assert.equal(w.S.quick, query.split('&')[0]);
  }
  // Every page, in every language, with either engine in use and with one that cannot run here.
  for (const query of ['?engines', '?engines=native', '?later&engines=native&nativefiles', '?engines=native&nativeno=driver_old', '?engines&nativeno=no_engine', '?engines=native&nativeno=some_new_code', '?new&engines=native',
    '?engines=native&offered&updates&nativeonly&nativesaves&amd&norebar&olddriver', '?engines&nativeno=no_engine&offered&updates', '?engines&nativeno=no_engine&nativegpu=sm_old&offered', '?engines=native&nativeno=gpu_old']) {
    const w = await open(query);
    await w.refreshChecks();
    if (query.includes('updates')) await w.checkUpdates(true);
    for (const lang of ['en', 'es', ...Object.keys(w.locales)]) {
      w.use(lang);
      for (const page of w.ORDER.filter(w.pageThere)) {
        await w.go(page);
        assert.equal(w.S.page, page, `${query} ${lang}`);
        const said = w.main.textContent;
        assert.ok(said.length > 40 && !/undefined|\[object|NaN|\{\d\}|\b(eng|nf|ns|stage)_\w/.test(said), `${query} ${lang} ${page}: ${said.match(/.{0,60}(undefined|\[object|NaN|\{\d\}|\b(eng|nf|ns|stage)_\w).{0,60}/)?.[0]}`);
      }
    }
    assert.deepEqual([...w.missing].filter((k) => k !== 'undefined'), [], `${query}: keys without a text`);
    w.use('en');
    await w.go('play');
    // The selector of the first page says them short, and whole to who cannot see it; Versions says them whole.
    assert.deepEqual(switches(w).map((b) => b.querySelector('span').textContent), ['Native', 'Classic'], query);
    assert.ok(switches(w).every((b, i) => b.getAttribute('aria-label').startsWith(NAMES[i])), query);
    assert.deepEqual(inUse(w), [query.includes('engines=native') ? 'native' : 'classic'], query);
    await w.go('versions');
    assert.ok(NAMES.every((name) => w.main.textContent.includes(name)), `${query}: both engines are in Versions`);
  }

  // SUSPECT NATIVE in use: what is Classic's is away or says so, and nothing of Classic's is asked for or changed.
  const native = await open('?later&engines=native&shaders=none&bad&import');
  native.use('en');
  for (const page of ['achievements', 'overlay', 'options', 'presets']) assert.ok(!native.pageThere(page), `${page} is Classic's`);
  await native.go('settings');
  assert.equal(drawn(native.main).length, 0, 'settings: no option of Classic\'s');
  assert.ok(native.main.textContent.includes(native.words.eng_classic_only[0]), 'settings says whose it is');
  // Native's own options: each page shows its rows (the game's own fields behind their switch), and a choice writes that one.
  for (const [page, ids] of [['graphics', ['texture_detail', 'aniso']], ['display', ['resolution', 'frame_rate', 'sync_interval', 'tearing']], ['nvidia', ['upscaler', 'frame_generation', 'frame_generator']], ['performance', ['crowd_density']]]) {
    assert.ok(native.pageThere(page), page);
    await native.go(page);
    assert.equal(native.S.page, page);
    assert.deepEqual(drawn(native.main), ids, page);
  }
  await native.go('nvidia');
  assert.ok(native.main.textContent.includes(native.window.NATIVE_WORDS.en.text.fgclassic.replace('{0}', 'MVFG (experimental)')), 'a generator this version lacks is said to be');
  // The frame limit nobody chose: 60 since 3.2.0, the game's own before.
  for (const [version, word] of [['v3.1.1', 'opt_games'], ['v3.2.0', 'opt_default_60']]) {
    const one = await open(`?later&engines=native&nativeversion=${version}`);
    one.use('en');
    await one.go('display');
    const limit = one.main.querySelectorAll('[data-option]').find((el) => el.getAttribute('data-option') === 'frame_rate');
    for (const w of ['opt_games', 'opt_default_60']) assert.equal(limit.textContent.includes(one.words[w][0]), w === word, `${version}: ${w}`);
  }
  const sent = (name) => JSON.parse(JSON.stringify(native.calls.filter((c) => c[0] === name).map((c) => c[1] ?? null)));
  await native.go('performance');
  await native.main.querySelectorAll('button').find((b) => b.textContent === '50%').fire('click');
  assert.deepEqual(sent('native_options_change'), [{ changes: [{ key: 'crowd_density', value: '50%' }] }]);
  await native.go('graphics');
  // PS5 Pro takes the place of the player's options: it asks first, and does nothing without a yes.
  const asked = native.document.getElementById('modal');
  const ps5 = () => native.main.querySelectorAll('button').find((b) => b.getAttribute('data-focus') === 'native-ps5').fire('click');
  let done = ps5();
  assert.ok(asked.textContent.includes('.before-ps5'));
  await asked.querySelectorAll('button')[0].fire('click');
  await done;
  assert.equal(sent('native_options_ps5').length, 0);
  done = ps5();
  await asked.querySelectorAll('button').at(-1).fire('click');
  await done;
  assert.equal(sent('native_options_ps5').length, 1);
  // The two consoles beside it, the same way; a resolution that Series S has not is told before it is changed.
  const card = (which) => native.main.querySelector(`[data-focus="native-${which}"]`);
  const { text: said } = native.window.NATIVE_WORDS.en;
  const larger = said.consize.replace('{0}', '3840 × 2160').replace('{1}', '1920 × 1080');
  const take = async (which, yes) => { const going = card(which).fire('click'), question = asked.textContent; await asked.querySelectorAll('button').at(yes ? -1 : 0).fire('click'); await going; return question; };
  assert.ok(card('series-s').textContent.includes(said.constay) && !card('series-s').textContent.includes(larger));
  await native.core.invoke('native_options_change', { changes: [{ key: 'resolution', value: '3840x2160' }] });
  await native.go('graphics');
  assert.ok(card('series-s').textContent.includes(larger) && !card('series-s').textContent.includes(said.constay) && card('series-x').textContent.includes(said.constay));
  assert.ok((await take('series-x', false)).includes('.before-ps5'));
  assert.equal(sent('native_options_console').length, 0);
  assert.ok(!(await take('series-x', true)).includes(larger) && card('series-x').getAttribute('aria-pressed') === 'true');
  assert.ok((await take('series-s', true)).includes(larger));
  assert.deepEqual(sent('native_options_console'), [{ which: 'series-x' }, { which: 'series-s' }]);
  assert.deepEqual(['series-x', 'series-s'].map((which) => card(which).getAttribute('aria-pressed')), ['false', 'true']);
  // "Reset all" asks first too, and has its undo on every page of these until it is used.
  const pressed = (key) => native.main.querySelectorAll('button').find((b) => b.getAttribute('data-focus') === key);
  const answer = async (key, yes) => {
    const going = pressed(key).fire('click');
    await asked.querySelectorAll('button').at(yes ? -1 : 0).fire('click');
    await going;
  };
  const setOn = async (page) => { await native.go(page); return native.main.querySelectorAll('[data-option]').filter((el) => el.className.split(' ').includes('set')).length; };
  assert.ok(!pressed('native-undo'), 'nothing was reset yet');
  await answer('native-reset', false);
  assert.equal(sent('native_options_reset').length, 0);
  const [before, resolution] = [await setOn('performance'), await setOn('display')];
  await answer('native-reset', true);
  assert.equal(sent('native_options_reset').length, 1);
  assert.ok(before + resolution > 0);
  for (const page of Object.keys(native.NATIVE_PAGES)) assert.equal(await setOn(page), 0, `${page}: all of it is reset`);
  assert.ok(pressed('native-undo').textContent.includes(native.words.opt_reset_all[0]));
  await answer('native-undo', true);
  assert.deepEqual([sent('native_options_undo').length, await setOn('performance'), await setOn('display')], [1, before, resolution]);
  assert.ok(!pressed('native-undo'), 'one step back');
  // "Recommended for your PC" shows each change with what it was and why, writes nothing without a yes, and has its own undo.
  const best = await open('?later&engines=native&nativeversion=v3.3.0&series-x');
  best.use('en');
  await best.go('graphics');
  {
    const modal = best.document.getElementById('modal'), button = (key) => best.main.querySelector(`[data-focus="${key}"]`);
    const press = async (key, yes) => { const going = button(key).fire('click'), question = modal.textContent; await modal.querySelectorAll('button').at(yes ? -1 : 0).fire('click'); await going; return question; };
    const shown = await press('native-recommended', false);
    const labels = best.window.NATIVE_WORDS.en.labels;
    for (const part of ['Console profile: Series X → Series S', `${labels.frame_generation[0]}: 2x → off`, `: ${best.words.opt_games[0]} → NVIDIA DLSS`, best.words.rec_why_memory[0], best.window.NATIVE_WORDS.en.text.consx]) assert.ok(shown.includes(part), `${part}: ${shown}`);
    assert.ok(!shown.includes(labels.resolution[0]), 'what stays is not in the list');
    assert.equal(best.calls.filter((c) => c[0] === 'native_options_recommended').length, 0);
    await press('native-recommended', true);
    assert.equal(best.calls.filter((c) => c[0] === 'native_options_recommended').length, 1);
    assert.ok(button('native-undo').textContent.includes(best.words.rec_title[0]));
    // Nothing is left to change: it says so and asks nothing.
    await button('native-recommended').fire('click');
    assert.ok(modal.hidden && best.document.getElementById('toasts').textContent.includes(best.words.rec_same[0]));
    const boots = () => best.calls.filter((c) => c[0] === 'boot').length, before = boots();
    assert.equal(await press('native-undo', true).then((question) => question.includes(best.words.rec_undoq[0])), true);
    assert.equal(boots(), before + 1, 'the console of the window is read again');
    assert.ok(!button('native-undo') && (await press('native-recommended', false)).includes('2x → off'));
    // Every reason the program gives has its text.
    const source = text('../src-tauri/src/native_settings/recommended.rs').split('#[cfg(test)]')[0];
    const reasons = ['memory', 'ram', 'card', 'screen', 'rays', 'fg', 'processor', 'console'];
    for (const why of reasons) assert.ok(source.includes(`\"${why}\"`) && best.words[`rec_why_${why}`], why);
    const none = await open('?later&engines=native&nocard');
    await none.go('graphics');
    assert.ok(!none.main.querySelector('[data-focus="native-recommended"]') && none.main.querySelector('[data-focus="native-reset"]'));
  }
  // In a file for another player, and another's: what it changes is seen first, and only then done.
  await native.go('graphics');
  const { words: en } = native, changed = sent('native_options_change').length;
  native.dialog.save = async () => 'D:\\mine.ini';
  await pressed('native-share-save').fire('click');
  assert.deepEqual(sent('native_share_save'), [{ path: 'D:\\mine.ini' }]);
  native.dialog.open = async () => null;
  await pressed('native-share-open').fire('click');
  assert.equal(sent('native_share_read').length, 0, 'no file was chosen');
  native.dialog.open = async () => 'D:\\theirs.ini';
  await pressed('native-share-open').fire('click');
  assert.ok(native.main.textContent.includes(en.share_changes[0].replace('{0}', '2')) && native.main.textContent.includes('high → low') && native.main.textContent.includes(en.share_kept[0].split('{0}')[0]), 'one of the three is so already');
  assert.equal(sent('native_options_change').length, changed, 'not before the answer');
  await pressed('native-share-use').fire('click');
  assert.deepEqual(sent('native_options_change').at(-1), { changes: [{ key: 'lighting_quality', value: 'low' }, { key: 'aniso', value: '8' }] });
  assert.ok(!pressed('native-share-use'));
  const useless = await open('?later&engines=native&badshare');
  useless.use('en');
  await useless.go('graphics');
  useless.dialog.open = async () => 'D:\\theirs.ini';
  await useless.main.querySelectorAll('button').find((b) => b.getAttribute('data-focus') === 'native-share-open').fire('click');
  assert.ok(useless.main.textContent.includes(en.nx_none[0]) && useless.main.textContent.includes(en.nx_left[0].replace('{0}', '3')) && !useless.main.querySelector('[data-focus=native-share-use]'));
  assert.equal(sent('settings_view').length + sent('settings_change').length, 0, 'nothing of Classic\'s file');
  // The benchmarks are of both engines: VIrage, without Classic's A/B comparison.
  await native.go('bench');
  assert.equal(native.S.page, 'bench');
  assert.ok(native.main.textContent.includes('Powered by VIrage') && !native.main.textContent.includes(native.words.bench_sub[0]));

  // VIrage: the engine chosen here is not Play's, the run asks for what is chosen, and a cut run is exported with a warning.
  {
    const w = await open('?later&engines&virage=cut');
    w.use('en');
    await w.go('bench');
    const said = (name) => [...w.calls].filter((c) => c[0] === name).map((c) => JSON.parse(JSON.stringify(c[1] ?? null)));
    const key = (text) => w.main.querySelectorAll('button').find((b) => b.textContent === text);
    await key('Series X').fire('click');
    await key('Native').fire('click');
    await key(w.words.vg_k_reference[0]).fire('click');
    await key(w.words.vg_start[0]).fire('click');
    assert.deepEqual(said('virage_run'), [{ engine: 'native', console: 'series-x', kind: 'reference' }]);
    assert.deepEqual(said('set_engine'), []);
    await new Promise((r) => setTimeout(r, 50));
    assert.ok(w.main.textContent.includes(w.words.cancel[0]) && !key(w.words.vg_start[0]), 'the run going on is shown instead');
    await key(w.words.cancel[0]).fire('click');
    assert.equal(said('virage_cancel').length, 1);
    w.S.vgRun = null;
    await w.draw();
    assert.ok(w.main.textContent.includes(w.words.vg_cut[0]) && w.main.textContent.includes(w.words.vg_unconfirmed[0]) && w.main.textContent.includes(w.words.vg_fg_unverified[0]));
    const asked = key(w.words.vg_export[0]).fire('click');
    await new Promise((r) => setTimeout(r));
    const modal = w.document.getElementById('modal');
    assert.ok(!modal.hidden && said('virage_export').length === 0, 'an incomplete run is warned of first');
    await modal.querySelectorAll('button').find((b) => b.textContent === w.words.vg_export_yes[0]).fire('click');
    await asked;
    assert.deepEqual(said('virage_export'), [{ id: 'cut' }]);
    assert.ok(w.main.textContent.includes('pass_07_fast-drive-220kmh-day-night/run_01.json') && w.main.textContent.includes(w.words.vg_upload[0]));
  }
  await native.go('play');
  const home = native.main.textContent;
  for (const key of ['prepare_now', 'play_safe']) assert.ok(!home.includes(native.words[key][0]), `${key} is Classic's`);
  assert.ok(home.includes(native.words.clean_do[0]), 'once without mods is of both');
  assert.ok(!native.main.querySelector('.vs-options'), 'how the game starts is Classic\'s');
  assert.ok(native.playButton()[0].disabled !== true && native.playText() === native.words.play_ready[0]);
  for (const name of ['settings_view', 'import_find', 'driver_profile', 'mfg_state', 'nvidia_model_auto']) assert.equal(native.calls.filter((c) => c[0] === name).length, 0, `${name} is asked of Classic alone`);
  // The other one is the player's to choose: the program is asked, and the window follows what it answers.
  await switches(native)[1].fire('click');
  assert.deepEqual(chosen(native), ['classic']);
  assert.deepEqual(inUse(native), ['classic']);
  assert.ok(native.main.querySelector('.vs-options') && native.pageThere('display'));
  await native.go('display');
  await switches(native)[0]?.fire('click');
  await native.go('versions');
  await native.main.querySelector('[data-engine=native]').fire('click');
  assert.deepEqual(chosen(native), ['classic', 'native']);
  assert.ok(native.S.engines.active === 'native' && native.S.page === 'versions');

  // One that cannot run on this PC says why and is never chosen; PLAY does not start it.
  const cannot = await open('?engines&nativeno=no_mesh_shaders');
  cannot.use('en');
  await cannot.go('play');
  assert.ok(switches(cannot)[0].textContent.includes(cannot.words.eng_no[0]) && switches(cannot)[1].textContent.includes(cannot.words.eng_safe[0]));
  await switches(cannot)[0].fire('click');
  assert.deepEqual(chosen(cannot), []);
  assert.ok(cannot.document.getElementById('toasts').textContent.includes(cannot.words.eng_why_no_mesh_shaders[0]));
  await cannot.go('versions');
  assert.ok(cannot.main.textContent.includes(cannot.words.eng_why_no_mesh_shaders[0]) && cannot.main.querySelector('[data-engine=native]').disabled === true);
  const old = await open('?engines=native&nativeno=driver_old');
  old.use('en');
  await old.go('play');
  assert.equal(old.playButton()[0].disabled, true);
  assert.equal(old.playText(), old.words.eng_why_driver_old[0]);
  assert.ok(old.main.querySelector('.vs-warnings').textContent.includes(old.words.eng_why_driver_old[0]));
  await pressOf(old, 'eng_to_classic').fire('click');
  assert.deepEqual(chosen(old), ['classic']);

  // A start that failed: its code in words, the engine's own words after them, and Classic offered only where it runs.
  assert.equal(old.errorText('native:gpu:no_dxr'), old.words.eng_why_no_dxr[0]);
  assert.equal(old.errorText('native:start_failed:suspect-native.exe: Access is denied. (os error 5)'), `${old.words.eng_fail_start_failed[0]} suspect-native.exe: Access is denied. (os error 5)`);
  // The program it makes on this PC, blocked by the antivirus: said as such, in whatever language Windows says it.
  for (const code of [225, 226]) assert.ok(old.errorText(`native:start_failed:starting C:\\Data\\native\\native\\suspect-native.exe: No se pudo completar. (os error ${code}) El registro`).startsWith(old.words.eng_fail_blocked[0]));
  assert.ok(old.errorText('native:start_failed:suspect-native.exe: (os error 225)').startsWith(old.words.eng_fail_start_failed[0]), 'its own, not the one it makes');
  assert.equal(old.errorText('native:no_game'), old.words.play_no_game[0]);
  assert.ok(old.errorText('native:a_new_code').includes('a_new_code'));
  // Why VIrage's download failed is said in words, and what is no code of ours as it came.
  for (const [detail, said] of [['offline', old.words.e_offline[0].slice(0, -1)], ['server:503', '(503)'], ['invalid Zip archive', 'invalid Zip archive']]) assert.ok(old.errorText(`virage:download:${detail}`).startsWith('VIrage') && old.errorText(`virage:download:${detail}`).includes(said) && !old.errorText(`virage:download:${detail}`).includes('(offline'), detail);
  for (const [query, offered] of [['?engines=native', true], ['?engines=native&classicno=no_nvidia', false], ['?engines=native&classicno=no_engine', false]]) {
    const w = await open(query);
    w.use('en');
    w.S.nativeFail = { text: w.words.eng_fail_ended_early[0], detail: 'exit code 3' };
    await w.go('play');
    const notice = w.main.querySelector('.vs-warnings').textContent;
    assert.ok(notice.includes(w.words.eng_fail_ended_early[0]) && notice.includes('exit code 3'), query);
    assert.equal(!!pressOf(w, 'eng_to_classic'), offered, `${query}: the way to Classic`);
    assert.deepEqual(chosen(w), [], 'and it is never taken by itself');
  }

  // Each cause the program names has its words, and a start that failed says them; one it does not name is said as not known.
  const causes = new Set([...text('../src-tauri/src/logscan.rs').split('const CAUSES')[1].split('pub fn cause')[0].matchAll(/, "(\w+)"\)|: &str = "(\w+)"/g)].map((m) => m[1] || m[2]));
  assert.ok(causes.size > 10, [...causes].join());
  for (const cause of causes) {
    assert.ok(old.words[`eng_fail_${cause}`], cause);
    assert.equal(old.errorText(`native:${cause}:exit code: 1`).replaceAll('\u00a0', ' '), `${old.words[`eng_fail_${cause}`][0]} exit code: 1`);
    for (const t of old.words[`eng_fail_${cause}`]) assert.ok(!/BIOS|(disable|turn off|desactiva|apaga) (your|the|tu|el) antivirus/i.test(t), t);
  }
  // A start that went on without its pipelines for want of room ended for something else.
  assert.ok(old.errorText('native:game_files:native pipelines are not made before play: that takes 7.5 GB on the disk of C:\\x, and 3.1 GB are free native C:\\x\\suspect-native.exe Error: the game ended while starting: y').replaceAll('\u00a0', ' ').startsWith(old.words.eng_fail_game_files[0]));
  assert.ok(old.errorText('native:start_failed:making its files takes 3.2 GB on the disk of C:\\x, and 1.1 GB are free 2026 INFO').replaceAll('\u00a0', ' ').startsWith(old.words.eng_fail_no_room[0]));
  // The last session of Native's that ended badly says why on the first page, with what mends it and the report, until it is closed.
  for (const [outcome, cause, key, mends] of [['gpu', '', 'eng_fail_card_lost'], ['crash', 'picture_room', 'eng_fail_picture_room', 'nav_graphics'], ['crash', 'pc_memory', 'eng_fail_pc_memory', 'nav_pc'], ['crash', '', 'native_unknown'], ['error', '', 'native_unknown'], ['clean', 'pc_memory', null], ['closed', '', null]]) {
    for (const engine of ['native', 'classic']) {
      const w = await open(`?later&bad&nativelost&nativefiles&engines=${engine}`);
      w.use('en');
      const last = (await w.core.invoke('session_list'))[0];
      Object.assign(last, { outcome, advice: [], summary: { ...last.summary, cause, ending: 'the game ends here: x' } });
      w.S.boot.last_bad = key && last;
      const invoke = w.core.invoke;
      w.core.invoke = (name, args) => (name === 'session_list' ? Promise.resolve([last]) : invoke(name, args));
      await w.go('play');
      const box = w.main.querySelector('[data-home=native_ended]'), said = `${engine} ${outcome} ${cause}`;
      assert.equal(!!box, engine === 'native' && !!key, said);
      assert.ok(!w.main.querySelector('.vs-warnings').textContent.includes(w.words.play_safe_why[0].split('{0}')[1]), `${said}: no advice of Classic's`);
      if (!box) continue;
      assert.ok(box.textContent.includes(w.words[key][0]) && box.textContent.includes('the game ends here: x'), `${said}: ${box.textContent}`);
      const labels = box.querySelectorAll('button').map((b) => b.textContent);
      assert.ok(labels.includes(w.words.d_zip[0]) && (!mends || labels.includes(w.words[mends][0])), `${said}: ${labels}`);
      await box.querySelectorAll('button').find((b) => b.textContent === w.words.close[0]).fire('click');
      await w.go('play');
      assert.ok(!w.main.querySelector('[data-home=native_ended]'), `${said}: closed`);
    }
  }

  // Without NVIDIA's files the first page says so, and one press gets them; nothing is fetched before.
  const bare = await open('?engines=native');
  bare.use('en');
  await bare.go('play');
  const fetched = () => [...bare.calls].filter((c) => c[0] === 'native_fetch').map((c) => c[1].what);
  const lacks = () => bare.main.querySelector('.vs-warnings').textContent.includes(bare.words.nf_missing[0]);
  assert.ok(lacks() && bare.main.textContent.includes(bare.words.nf_dlss5[0]) && !fetched().length);
  await bare.main.querySelector('[data-focus=native-dlss]').fire('click');
  await bare.go('play');
  assert.deepEqual([fetched(), lacks()], [['dlss'], false]);
  for (const query of ['?engines=native&nativefiles', '?engines=native&amd', '?engines', '?engines=native&nativeno=no_engine']) {
    const w = await open(query);
    w.use('en');
    await w.go('play');
    assert.ok(!w.main.textContent.includes(w.words.nf_missing[0]), query);
  }

  // Another maker's card without AMD's FSR hears it the same way, and one press gets them.
  const radeon = await open('?engines=native&amd');
  radeon.use('en');
  await radeon.go('play');
  const noFsr = () => radeon.main.textContent.includes(radeon.words.nf_missing_fsr[0]);
  assert.ok(noFsr());
  await radeon.main.querySelector('[data-focus=native-fsr]').fire('click');
  await radeon.go('play');
  assert.deepEqual([[...radeon.calls].filter((c) => c[0] === 'native_fetch').map((c) => c[1].what), noFsr()], [['fsr'], false]);
  // The PS5 Pro profile goes by the rays of the card that draws, not by those of Classic's, which may be another or none.
  for (const [ray_tracing, native_can] of [[false, ['ray_tracing', 'fsr_sr', 'fsr_fg']], [true, ['fsr_sr', 'fsr_fg']]]) {
    Object.assign(radeon.S.boot.pc.features, { ray_tracing, native_can });
    await radeon.go('graphics');
    assert.equal(!!radeon.main.querySelector('[data-focus=native-ps5]'), !ray_tracing);
  }
  // The cache that Storage shows and empties is the engine's in use: what was measured of the other one goes with the change.
  await radeon.go('settings');
  radeon.S.cache = { path: 'the other engine', parts: [], bytes: 1 };
  await radeon.main.querySelector('[data-focus=engine-classic]').fire('click');
  assert.deepEqual(chosen(radeon), ['classic']);
  assert.notEqual(radeon.S.cache?.path, 'the other engine');

  // What its page says of frame generation, by card, generator and number; what came with 3.2.0 is not there before.
  const NEW = '&nativeversion=v3.2.0', OLD = '&nativeversion=v3.1.1', fill = (s, ...v) => v.reduce((t, x, i) => t.replaceAll(`{${i}}`, x), s);
  for (const [query, ...wants] of [
    ['card=30&gen=&fg=2x&nativefiles'],
    ['card=30&gen=&fg=2x', 'fgfsr'],
    ['card=30&gen=&fg=3x&nativefiles', 'fgmost:AMD FSR:2'],
    ['card=30&gen=&fg=off&nohags'],
    [`card=30&gen=&fg=3x&mfg&nativefiles${NEW}`, 'fg_unlocked'],
    [`card=30&gen=fsr&fg=3x&mfg&nativefiles${NEW}`, 'fgmost:AMD FSR:2'],
    [`card=30&gen=&fg=3x&mfg&nativefiles&vsync&hz=60${NEW}`, 'fg_unlocked', 'fgvsync:60:3:20'],
    // One before 3.2.0 is not given the unlocker; and one that has it does not load it without Streamline or where the player turned it off.
    [`card=30&gen=&fg=3x&mfg&nativefiles${OLD}`, 'fgmost:AMD FSR:2'],
    [`card=30&gen=&fg=2x&mfg&nvfiles${NEW}`, 'fg_unlocked', 'fgspare'],
    // At 2x too, where the frame limit asks for more than half the screen's rate; it is 60 where the player chose none, and 30 before 3.2.0.
    [`card=30&gen=&fg=2x&mfg&nativefiles&vsync&hz=60${NEW}`, 'fg_unlocked', 'fgvsync:60:2:30'],
    [`card=30&gen=&fg=2x&mfg&nativefiles&vsync&hz=59&limit=30${NEW}`, 'fg_unlocked'],
    [`card=50&gen=&fg=2x&vsync&nvfiles&hz=60${OLD}`],
    [`card=50&gen=&fg=2x&vsync&nvfiles&hz=60&limit=60${OLD}`, 'fgvsync:60:2:30'],
    [`card=50&gen=&fg=2x&vsync&nvfiles&limit=unlimited${NEW}`, 'fgvsync:144:2:72'],
    [`card=30&gen=&fg=2x&mfg${NEW}`, 'fgfsr'],
    [`card=30&gen=&fg=2x&mfg&nvfiles&nohags${NEW}`, 'fgfsr', 'notice_hags_t'],
    [`card=30&gen=&fg=2x&mfg&nvfiles&nosl${NEW}`, 'fgfsr'],
    [`card=30&gen=&fg=2x&mfg&nvfiles&mfgoff${NEW}`, 'fgfsr'],
    // NVIDIA's by name on a card without it: FSR's since 3.2.0, and none before.
    [`card=30&gen=dlss&fg=2x${NEW}`, 'fgfsr'],
    [`card=30&gen=dlss&fg=2x${OLD}`, 'fgnone:NVIDIA DLSS'],
    ['card=40&gen=&fg=2x&nohags', 'notice_hags_t'],
    ['card=50&gen=dlss&fg=4x&nohags', 'notice_hags_t'],
    ['card=50&gen=fsr&fg=2x&nohags&nativefiles'],
    ['card=40&gen=&fg=2x&vsync'],
    [`card=40&gen=&fg=3x&vsync${NEW}`, 'fg40'],
    [`card=40&gen=&fg=6x&vsync${NEW}`, 'fg40'],
    // Its own unlock off: 2x, and why where that is VSync; not where another maker's is there. One before 3.2.0 makes 2x.
    [`card=40&gen=&fg=4x&mfgoff${NEW}`, 'fgmost:NVIDIA DLSS:2'],
    [`card=40&gen=&fg=3x&sync${NEW}`, 'fgmost:NVIDIA DLSS:2', 'fg40sync:Sync interval:Screen & HDR:The game’s own'],
    [`card=40&gen=&fg=2x&sync${NEW}`],
    [`card=40&gen=&fg=3x&sync&others${NEW}`],
    [`card=40&gen=&fg=3x${OLD}`, 'fgmost:NVIDIA DLSS:2'],
    [`card=40&gen=&fg=3x&others${OLD}`],
    [`card=40&gen=&fg=6x${NEW}`, 'fg40'],
    [`card=40&gen=&fg=6x&vsync${OLD}`, 'fgmost:NVIDIA DLSS:2'],
    // At 2x an RTX 40's wait for the screen like those of an RTX 50, also where it was asked for more and has 2x; what Native makes does not.
    [`card=40&gen=&fg=2x&vsync&nvfiles&hz=60${NEW}`, 'fgvsync:60:2:30'],
    [`card=40&gen=&fg=2x&vsync&nvfiles&hz=60&nosl${NEW}`],
    [`card=40&gen=&fg=3x&sync&nvfiles&hz=60${NEW}`, 'fgmost:NVIDIA DLSS:2', 'fg40sync:Sync interval:Screen & HDR:The game’s own', 'fgvsync:60:2:30'],
    [`card=40&gen=&fg=3x&vsync&nvfiles&hz=60${NEW}`, 'fg40'],
    [`card=40&gen=&fg=3x&sync&nvfiles&hz=60&others${NEW}`, 'fgvsync:60:3:20'],
    ['card=50&gen=&fg=5x&vsync&nvfiles', 'fgvsync:144:5:29'],
    // At 3x and more by the same rule as at 2x, which is the game's own.
    [`card=50&gen=&fg=3x&vsync&nvfiles&hz=120${NEW}`, 'fgvsync:120:3:40'],
    [`card=50&gen=&fg=3x&vsync&nvfiles&hz=120&limit=30${NEW}`],
    ['card=50&gen=&fg=5x&sync&nvfiles', 'fgvsync:144:5:29'],
    ['card=50&gen=&fg=5x&vsync&nvfiles&nosl'],
    [`card=40&gen=xess&fg=4x&vsync${NEW}`, 'fgxess', 'fgmost:Intel XeSS:2'],
    [`card=30&gen=xess&fg=2x${OLD}`, 'fgnone:Intel XeSS'],
    // MVFG: of any card, up to 6x and without files; one before 3.2.0 takes the word for the automatic one, as any does DittoSR's.
    [`card=30&gen=mvfg&fg=6x&vsync${NEW}`, 'fgmvfg'],
    [`card=30&gen=mvfg&fg=off${NEW}`],
    [`card=30&gen=mvfg&fg=2x${OLD}`, 'fgclassic:MVFG (experimental)', 'fgfsr'],
    [`card=50&gen=ditto&fg=2x${NEW}`, 'fgclassic:DittoSR'],
  ]) {
    const w = await open(`?engines=native&${query}`);
    w.use('en');
    await w.go('nvidia');
    const { text } = w.window.NATIVE_WORDS.en, all = w.main.textContent;
    const says = (want) => { const [k, ...v] = want.split(':'); return fill(text[k] || w.words[k][0], ...v); };
    for (const want of wants) assert.ok(all.includes(says(want)), `${query}: ${want}`);
    for (const k of ['fgfsr', 'fgxess', 'fg40', 'fg40sync', 'fgmost', 'fgvsync', 'fgclassic', 'fgnone', 'fgspare', 'fgmvfg', 'fg_unlocked', 'notice_hags_t']) assert.ok(wants.some((x) => x.split(':')[0] === k) || !all.includes(says(k).split(/\{\d\}/).sort((a, b) => b.length - a.length)[0]), `${query}: ${k} is not said`);
    // XeSS and MVFG, their words and XeSS's files: with one that has them alone, or where the file already names them.
    assert.ok(all.includes(text.xess) === query.includes(NEW) && all.includes(text.mvfg) === query.includes(NEW), query);
    assert.equal(all.includes('MVFG (experimental)'), query.includes(NEW) || query.includes('gen=mvfg'), query);
    assert.equal(all.includes('Intel XeSS'), query.includes(NEW) || query.includes('gen=xess'), query);
    await w.go('graphics');
    assert.equal(!!w.main.textContent.includes('Intel XeSS'), query.includes(NEW), `${query}: its files`);
  }
  const intel = await open(`?engines=native&gen=xess${NEW}`);
  await intel.go('nvidia');
  await intel.main.querySelector('[data-focus=native-xess]').fire('click');
  assert.deepEqual([...intel.calls].filter((c) => c[0] === 'native_fetch').map((c) => c[1].what), ['xess']);
  for (const [lang, { text }] of Object.entries(intel.window.NATIVE_WORDS)) {
    for (const [k, n] of [['xess', 0], ['fgxess', 0], ['fgmost', 2], ['fg40', 0], ['fg40sync', 3], ['fgvsync', 3], ['fgclassic', 1], ['fgnone', 1], ['mvfg', 0], ['fgmvfg', 0], ['fgspare', 0], ['mfgdlss', 0], ['mfgboth', 0], ['mfgq', 0], ['mfgoff', 0]]) assert.ok(text[k] && new Set(text[k].match(/\{\d\}/g)).size === n, `${lang}: ${k}`);
  }
  // Two of the resolutions came with 3.1.1: one before it shows them only where its file has them.
  for (const [query, there] of [['&nativeversion=v3.1.0', false], [OLD, true], [NEW, true]]) {
    const w = await open(`?engines=native${query}`);
    await w.go('display');
    for (const size of ['3840 × 1200', '3840 × 1080']) assert.equal(w.main.textContent.includes(size), there, `${query}: ${size}`);
  }
  // MVFG is the last of the generators, and is written by its word.
  const own = await open(`?engines=native&card=30&gen=${NEW}`);
  own.use('en');
  await own.go('nvidia');
  const generators = own.main.querySelectorAll('[data-option]').find((el) => el.getAttribute('data-option') === 'frame_generator');
  assert.ok(generators.textContent.indexOf('MVFG (experimental)') > generators.textContent.indexOf('Intel XeSS'));

  // The player's MFG Unlocker on SUSPECT NATIVE's page: for the cards that need it, with 3.2.0, and one choice with Classic's where that is installed.
  for (const [query, there] of [[`card=30${NEW}`, true], [`card=20${NEW}`, true], [`card=30${OLD}`, false], [`card=40${NEW}`, false], [`card=50${NEW}`, false], [`card=30&amd${NEW}`, false]]) {
    const w = await open(`?engines=native&later&${query}`);
    w.use('en');
    await w.go('nvidia');
    assert.equal(w.main.textContent.includes(w.words.h_mfg_file[0]), there, query);
  }
  for (const [query, both, off] of [['', true, false], ['&classicno=no_engine', false, false], ['&mfg&mfgoff', true, true]]) {
    const w = await open(`?engines=native&card=30${both ? '&later' : ''}${query}${NEW}`);
    w.use('en');
    await w.go('nvidia');
    const { text } = w.window.NATIVE_WORDS.en, all = w.main.textContent;
    assert.ok(all.includes(text.mfgdlss) && all.includes(w.words.mfg_here_needed[0]) && all.includes(text.mfgboth) === both && all.includes(text.mfgoff) === off, query);
    assert.ok(!all.includes(w.words.h_mfg_unlocker[0]), 'the words of the first engines are not said');
    w.dialog.open = async () => 'D:\\Downloads\\MFGUnlocker.dll';
    const asked = w.document.getElementById('modal'), installs = () => w.calls.filter((c) => c[0] === 'mfg_install').length;
    const press = w.main.querySelectorAll('button').find((b) => [w.words.mfg_choose[0], w.words.mfg_change[0]].includes(b.textContent)).fire('click');
    while (asked.hidden) await new Promise((done) => setTimeout(done, 1));
    assert.ok(asked.textContent.includes(both ? w.words.mfg_q[0] : text.mfgq) && asked.textContent.includes(text.mfgboth) === both && installs() === 0, `${query}: asked first`);
    await asked.querySelectorAll('button').find((b) => b.textContent === w.words.mfg_use[0]).fire('click');
    await press;
    assert.equal(installs(), 1, query);
  }

  // NVIDIA's and AMD's files for SUSPECT NATIVE: DLSS on NVIDIA's cards alone, and fetched when the player asks.
  const files = await open('?engines=native');
  files.use('en');
  await files.go('graphics');
  assert.ok(files.main.textContent.includes(files.words.v_dlss[0]) && files.main.textContent.includes('AMD FSR'));
  await files.main.querySelector('[data-focus=native-fsr]').fire('click');
  assert.deepEqual([...files.calls].filter((c) => c[0] === 'native_fetch').map((c) => c[1].what), ['fsr']);
  files.S.boot.pc.native_card = { ...files.S.boot.pc.card, name: 'AMD Radeon RX 7800 XT', maker: 'amd' };
  await files.go('graphics');
  assert.ok(!files.main.textContent.includes(files.words.v_dlss[0]) && files.main.textContent.includes('AMD FSR'));
  await files.go('play');
  assert.ok(files.main.querySelector('.vs-device').textContent.includes('Radeon RX 7800 XT'));

  // SUSPECT NATIVE to install: said under its name, and got in Versions when the player asks there. The first page downloads nothing.
  const caption = (w) => switches(w)[0].querySelector('small').textContent;
  const getIt = (w) => w.main.querySelector('[data-action=native_update]');
  const fresh = await open('?engines&nativeno=no_engine&offered&updates');
  fresh.use('en');
  await fresh.go('play');
  assert.equal(caption(fresh), `${fresh.words.v_not_installed[0]} \u00b7 ${fresh.words.v_install[0]}`);
  await switches(fresh)[0].fire('click');
  assert.equal(fresh.S.page, 'versions');
  assert.equal(count(fresh, 'native_update') + chosen(fresh).length, 0, 'the first page downloads nothing');
  assert.equal(getIt(fresh).textContent, fresh.words.v_install[0]);
  // Its download is said in its own row, as the engine's download is said.
  fresh.S.down = { what: 'SUSPECT NATIVE', done: 24000000, total: 61000000, native: true };
  await fresh.draw();
  assert.equal(fresh.main.querySelectorAll('[role=progressbar]').length, 1);
  assert.ok(fresh.main.querySelector('.opt').querySelector('[role=progressbar]') && getIt(fresh).disabled === true);
  fresh.S.down = null;
  await fresh.draw();
  await getIt(fresh).fire('click');
  assert.equal(count(fresh, 'native_update'), 1);
  assert.ok(fresh.S.engines.native.installed && !getIt(fresh) && fresh.main.querySelector('[data-engine=native]').disabled !== true, 'installed, it can be chosen');
  assert.deepEqual(chosen(fresh), [], 'and choosing it stays the player\'s');
  assert.equal(count(fresh, 'update_check'), 0, 'nor is the list asked for by an install, where the player has not looked');
  // None to fetch, or a card that could not run it: nothing to install, and the reason of the card.
  for (const [query, why] of [['?engines&nativeno=no_engine', ''], ['?engines&nativeno=no_engine&nativegpu=sm_old&offered', 'eng_why_sm_old']]) {
    const w = await open(query);
    w.use('en');
    await w.go('play');
    assert.equal(caption(w), w.words[why ? 'eng_no' : 'v_not_installed'][0], query);
    await switches(w)[0].fire('click');
    assert.equal(w.S.page, 'play', query);
    await w.go('versions');
    assert.ok(!getIt(w) && (!why || w.main.textContent.includes(w.words[why][0])), query);
    assert.equal(count(w, 'native_update'), 0);
  }
  // A newer one than the one installed: news as a newer engine is, and the update is asked for in Versions.
  const tag = 'native-v1.0.1';
  const up = await open('?engines=native&offered&updates&nativeonly');
  up.use('en');
  await up.checkUpdates(true);
  await up.go('play');
  assert.ok(up.main.textContent.includes(up.words.v_news_native[0].replace('{0}', tag)));
  await up.go('versions');
  assert.ok(getIt(up).textContent === up.words.v_update[0] && up.main.textContent.includes(tag) && up.main.textContent.includes(up.words.v_in_use[0]));
  await getIt(up).fire('click');
  assert.ok(count(up, 'native_update') === 1 && !getIt(up) && up.S.engines.native.version === '1.0.1');
  // With a launcher to get as well, its button is still there after Native's update, without asking the server for the list again.
  const two = await open('?engines=native&offered&updates');
  two.use('en');
  await two.checkUpdates(true);
  await two.go('versions');
  assert.ok(getIt(two) && two.main.querySelector('[data-action=launcher_update]'));
  await getIt(two).fire('click');
  const still = two.main.querySelector('[data-action=launcher_update]');
  assert.ok(!getIt(two) && still && !still.disabled, 'the launcher can still be updated');
  assert.deepEqual([...two.calls].filter((c) => c[0] === 'update_check').map((c) => c[1].known), [false, true]);
  // Both with one press: the launcher now, and SUSPECT NATIVE by the one that opens then, once. The launcher that asked does not go on with it.
  const both = await open('?engines=native&offered&updates');
  both.use('en');
  await both.checkUpdates(true);
  await both.go('versions');
  await both.main.querySelector('[data-action=update_both]').fire('click');
  assert.deepEqual([count(both, 'launcher_update'), count(both, 'native_update'), both.S.boot.config.native_next], [1, 0, both.S.boot.version]);
  await both.nativeNext();
  assert.deepEqual([count(both, 'native_update'), both.S.boot.config.native_next], [0, '']);
  both.S.boot.config.native_next = '1.9.9';
  await both.nativeNext();
  await both.nativeNext();
  assert.deepEqual([count(both, 'native_update'), both.S.boot.config.native_next, both.S.page], [1, '', 'versions']);
  // One that could not be replaced leaves nothing to do for a later start.
  const stays = await open('?engines=native&offered&updates');
  await stays.checkUpdates(true);
  await stays.go('versions');
  const asks = stays.core.invoke;
  stays.core.invoke = async (name, args) => { if (name === 'launcher_update') throw 'launcher_slow'; return asks(name, args); };
  await stays.main.querySelector('[data-action=update_both]').fire('click');
  assert.equal(stays.S.boot.config.native_next, '');
  assert.equal(up.main.querySelector('[data-action=update_both]'), null, 'with nothing newer of the launcher there is no such row');

  // Back to the one before the last update: asked first, by its version, and the newer one is offered again and not put there by itself.
  const went = await open('?engines=native&nativeversion=v3.3.1&nativebefore=v3.3.0');
  went.use('en');
  await went.go('versions');
  const backTo = () => went.main.querySelector('[data-action=native_back]');
  assert.equal(backTo().textContent, went.words.v_back[0].replace('{0}', 'v3.3.0'));
  for (const yes of [false, true]) {
    const modal = went.document.getElementById('modal'), press = backTo().fire('click');
    while (modal.hidden) await new Promise((done) => setTimeout(done, 1));
    assert.ok(modal.textContent.includes('v3.3.0') && modal.textContent.includes('v3.3.1'));
    await modal.querySelectorAll('button').find((b) => b.textContent === (yes ? went.words.v_back[0].replace('{0}', 'v3.3.0') : went.words.cancel[0])).fire('click');
    await press;
    assert.equal(count(went, 'native_back'), yes ? 1 : 0);
  }
  assert.ok(went.S.engines.native.version === 'v3.3.0' && !backTo() && getIt(went).textContent === went.words.v_update[0] && count(went, 'native_update') === 0);
  const none = await open('?engines=native');
  await none.go('versions');
  assert.equal(none.main.querySelector('[data-action=native_back]'), null, 'none is kept');
  const same = await open('?engines=native&updates');
  same.use('en');
  await same.checkUpdates(true);
  await same.go('play');
  assert.ok(same.main.textContent.includes(same.words.v_news_both[0].split('{0}')[0]) && !same.main.textContent.includes(same.words.v_news_native[0].split('{0}')[0]));

  // Each engine has its own saved games, and those of the other are brought when the player asks: at once where there are
  // none, and after a question where some are replaced.
  for (const [query, native, here, there, asks] of [['?engines=native', true, 'NATIVE', 'CLASSIC', false], ['?engines=native&nativesaves', true, 'NATIVE', 'CLASSIC', true], ['?engines&nativesaves', false, 'CLASSIC', 'NATIVE', true]]) {
    const w = await open(query);
    w.use('en');
    await w.go('saves');
    const text = (key) => w.words[key][0].replaceAll('{0}', `SUSPECT ${there}`).replaceAll('{1}', `SUSPECT ${here}`);
    assert.ok(w.main.textContent.includes(text('ns_sub').split('(')[0]) && w.main.textContent.includes(`SUSPECT ${here}`), query);
    assert.deepEqual({ ...w.calls.filter(([name]) => name === 'saves_list').at(-1)[1] }, { native }, query);
    const done = [...w.main.querySelectorAll('button')].find((b) => b.textContent === text('ns_bring')).fire('click');
    if (asks) {
      await new Promise((r) => setTimeout(r));
      assert.ok(w.document.getElementById('modal').textContent.includes(text('ns_q')), query);
      assert.ok(w.document.getElementById('modal').textContent.includes(w.words.ns_newer[0].split('(')[0].replace('{0}', `SUSPECT ${here}`)), `${query}: those that go are the newer ones`);
      assert.equal(count(w, 'saves_do'), 0, 'not before the answer');
      await [...w.document.querySelectorAll('#modal button')].find((b) => b.textContent === text('ns_bring')).fire('click');
    }
    await done;
    assert.deepEqual({ ...w.calls.filter(([name]) => name === 'saves_do').at(-1)[1] }, { native, what: 'bring', id: '' }, query);
    assert.equal(w.document.getElementById('toasts').textContent.includes(text('ns_before')), asks, `${query}: where the replaced ones are`);
  }
  // The other way without changing the engine first: those here go to the other engine.
  for (const [query, there, native] of [['?engines&nativesaves', 'NATIVE', true], ['?engines=native&nativesaves', 'CLASSIC', false]]) {
    const w = await open(query);
    w.use('en');
    await w.go('saves');
    const send = w.words.ns_send[0].replace('{0}', `SUSPECT ${there}`);
    const done = [...w.main.querySelectorAll('button')].find((b) => b.textContent === send).fire('click');
    await new Promise((r) => setTimeout(r));
    const asked = w.document.getElementById('modal').textContent;
    assert.ok(asked.includes(`Replace the saved games of SUSPECT ${there}`) && !asked.includes(w.words.ns_newer[0].split(':')[0]), asked);
    await [...w.document.querySelectorAll('#modal button')].find((b) => b.textContent === send).fire('click');
    await done;
    assert.deepEqual({ ...w.calls.filter(([name]) => name === 'saves_do').at(-1)[1] }, { native, what: 'bring', id: '' }, query);
  }
  const alone = await open('?engines');
  alone.use('en');
  await alone.go('saves');
  assert.ok(!alone.main.querySelector('[data-focus=other-saves]'), 'Native has none');

  // Before playing with SUSPECT NATIVE: the program's line of its card, of any maker, and what it warns of and goes on with.
  const warned = await open('?engines=native&amd&norebar&olddriver');
  warned.use('en');
  warned.S.boot.pc.card = null;
  await warned.refreshChecks();
  await warned.go('play');
  const amd = 'AMD Radeon RX 7800 XT';
  const list = warned.main.querySelector('.checks').textContent;
  for (const said of [warned.words.c_gpu[0].replace('{0}', amd), warned.words.c_no_rebar[0].replace('{0}', amd), warned.words.c_driver_old_low[0].replace('{0}', '25.5.1').replace('{1}', '25.6.1 (32.0.21013.1000)'), warned.words.c_folder_ok[0]]) assert.ok(list.includes(said), said);
  assert.ok(warned.playButton()[0].disabled !== true, 'a warning stops nothing');
  assert.ok(warned.main.querySelector('.vs-device').textContent.includes('Radeon') && warned.main.querySelector('#vs-info').textContent.includes('RDNA 3'), 'the card said is the engine\'s');
  for (const [code, said] of [['sm_old', 'c_sm_old'], ['no_dx12', 'c_no_dx12'], ['no_mesh_shaders', 'c_no_mesh_shaders'], ['driver_old', 'c_driver_old'], ['gpu_old', 'eng_why_gpu_old']]) {
    const w = await open(`?engines=native&nativeno=${code}`);
    w.use('en');
    await w.refreshChecks();
    await w.go('play');
    const lines = w.main.querySelector('.checks').textContent;
    assert.ok(lines.includes(w.words[said][0].replace('{0}', 'NVIDIA GeForce RTX 3070')), code);
    // (The cards with mesh shaders are named, those of every maker.)
    assert.ok(code === 'no_mesh_shaders' ? /RX 6000/.test(lines) && /Intel Arc/.test(lines) : !/GTX|RTX 20/.test(lines.replace('RTX 3070', '')), `${code}: NVIDIA's models alone are Classic's to name`);
    assert.equal(w.playButton()[0].disabled, true, code);
  }
}
{
  // Resizable BAR on, on for nothing, never there or not known: each is said, and none of them sends anybody to the BIOS.
  const amd = 'AMD Radeon RX 7800 XT';
  const inWords = (w, key, lang) => (({ en: w.words[key][0], es: w.words[key][1] })[lang] ?? w.locales[lang][key]);
  for (const code of ['rebar', 'rebar_unoffered', 'rebar_none', 'rebar_unknown']) {
    const w = await open(`?engines=native&amd&rebar=${code}`);
    for (const lang of ['en', 'es', ...Object.keys(w.locales)]) {
      w.use(lang);
      await w.go('play');
      const line = w.main.querySelectorAll('.checks li').find((li) => li.textContent === inWords(w, `c_${code}`, lang).replace('{0}', amd));
      assert.equal(line?.getAttribute('class'), code === 'rebar' ? 'ok-c' : 'info-c', `${lang} ${code}`);
      assert.ok(!w.main.querySelector('.checks').textContent.includes(inWords(w, 'c_no_rebar', lang).replace('{0}', amd)), `${lang} ${code}`);
    }
    assert.ok(w.playButton()[0].disabled !== true, code);
  }
  // A GTX 16 with nothing installed: SUSPECT NATIVE is advised over the button that downloads Classic, which stays, and in
  // Versions; with Classic there, or SUSPECT NATIVE in use, the first page is as it was.
  const advised = (w) => w.main.querySelector('[data-home=no_ray_tracing]');
  const about = (w, lang) => inWords(w, 'c_no_ray_tracing', lang).replace('{0}', 'NVIDIA GeForce GTX 1660');
  const fresh = await open('?engines&new&gtx16&nativeno=no_engine&offered&updates');
  for (const lang of [...Object.keys(fresh.locales), 'es', 'en']) {
    fresh.use(lang);
    await fresh.go('play');
    assert.ok(advised(fresh).textContent.includes(about(fresh, lang)), lang);
  }
  assert.ok(fresh.playButton()[0].disabled !== true, 'advice stops nothing');
  const looking = fresh.checkUpdates(true);
  await advised(fresh).querySelector('button').fire('click');
  assert.equal(fresh.S.page, 'versions', 'where SUSPECT NATIVE is got, also while the launcher looks for what is new');
  await looking;
  // SUSPECT NATIVE alone: its own list says nothing of it, and who goes for Classic is told where it is downloaded.
  const alone = await open('?engines=native&classicno=no_engine&new&gtx16');
  alone.use('en');
  await alone.refreshChecks();
  await alone.go('play');
  assert.ok(!advised(alone) && !alone.main.querySelector('.checks').textContent.includes(about(alone, 'en')));
  await alone.main.querySelector('[data-focus=engine-classic]').fire('click');
  assert.equal(alone.S.page, 'versions');
  assert.ok(advised(alone).textContent.includes(about(alone, 'en')) && !advised(alone).querySelector('button'));
  const kept = await open('?engines&gtx16');
  kept.use('en');
  await kept.go('play');
  assert.equal(advised(kept), null);
  assert.ok(kept.main.querySelector('.checks').textContent.includes(about(kept, 'en')));
  await kept.go('versions');
  assert.equal(advised(kept), null);
}
{
  // What to play with, on the first page: Classic's is a view of its options, SUSPECT NATIVE's is the launcher's to keep.
  const at = (w, focus) => w.main.querySelector(`[data-focus=${focus}]`);
  const pressed = (w) => ['auto', 'keys', 'pad'].filter((m) => at(w, `controls-${m}`)?.getAttribute('aria-pressed') === 'true').join();
  const last = (w, command) => { const c = w.calls.filter(([name]) => name === command).at(-1); return c && JSON.parse(JSON.stringify(c[1])); };
  const classic = await open('?engines&later');
  classic.use('en');
  await classic.go('play');
  assert.deepEqual([pressed(classic), at(classic, 'keys-use')], ['auto', null], 'the keys are not offered to who has them or chose others');
  for (const [mode, changes] of [
    ['keys', [['controls.kbm_enabled', null], ['controls.prompts', 'keys']]],
    ['pad', [['controls.kbm_enabled', 'off'], ['controls.prompts', null]]],
    ['auto', [['controls.kbm_enabled', null]]],
  ]) {
    await at(classic, `controls-${mode}`).fire('click');
    assert.deepEqual(last(classic, 'settings_change'), { changes: changes.map(([id, value]) => ({ id, value })) }, mode);
    assert.equal(pressed(classic), mode);
  }
  const native = await open('?engines=native&later');
  native.use('en');
  await native.go('play');
  assert.equal(pressed(native), 'auto');
  for (const [mode, kept] of [['keys', 'keys'], ['pad', 'pad'], ['auto', '']]) {
    await at(native, `controls-${mode}`).fire('click');
    assert.deepEqual([last(native, 'save_config').config.native_controls, pressed(native)], [kept, mode]);
  }
  assert.ok(!native.calls.some((c) => c[0] === 'controls_look' || c[0] === 'settings_change'), 'Classic is not touched');
  // SUSPECT NATIVE's add-ons have a switch each, kept by the launcher: the one found is on, and says so only while it is.
  const owned = await open('?engines=native&later&dlc');
  owned.use('en');
  await owned.go('settings');
  const on = () => ['ultimate', 'vice_city'].filter((key) => at(owned, `dlc-${key}`).checked);
  assert.deepEqual(on(), ['ultimate']);
  assert.ok(owned.main.textContent.includes('The game is told that you own it.'));
  for (const [key, to] of [['vice_city', true], ['ultimate', false]]) {
    at(owned, `dlc-${key}`).checked = to;
    await at(owned, `dlc-${key}`).fire('change');
  }
  assert.deepEqual(last(owned, 'save_config').config.native_addons, { vice_city: true, ultimate: false });
  await owned.go('settings');
  assert.deepEqual(on(), ['vice_city']);
  // What Discord shows of it is said here too: on, until it is turned off.
  assert.equal(at(owned, 'native-discord').checked, true);
  at(owned, 'native-discord').checked = false;
  await at(owned, 'native-discord').fire('change');
  assert.equal(last(owned, 'save_config').config.native_discord, false);
  await owned.go('settings');
  assert.ok(!at(owned, 'native-discord').checked);
  assert.ok(!owned.main.textContent.includes('The game is told that you own it.') && !owned.calls.some((c) => c[0] === 'settings_change'));
  const older = await open('?engines');
  await older.go('play');
  assert.equal(at(older, 'controls-auto'), null, 'an engine of before these options');

  // The keys of a PC, offered once: either answer is the last.
  for (const [focus, changes] of [['keys-use', { changes: [{ id: 'controls.preset', value: 'classic' }, { id: 'controls.keyboard_driving', value: 'on' }] }], ['keys-keep', undefined]]) {
    const w = await open('?engines&later&pckeys');
    w.use('en');
    await w.go('play');
    assert.ok(w.main.querySelector('.vs-warnings').textContent.includes(w.words.keys_pc_offer[0]));
    await at(w, focus).fire('click');
    assert.deepEqual([last(w, 'settings_change'), last(w, 'save_config').config.keys_told], [changes, true], focus);
    await w.go('play');
    assert.equal(at(w, focus), null);
  }
  const elsewhere = await open('?engines=native&later&pckeys');
  await elsewhere.go('play');
  assert.equal(at(elsewhere, 'keys-use'), null);
}
// ---- Suspect Boost ----
{
  const off = await open('?later');
  await off.go('boost');
  assert.ok(!off.main.querySelectorAll('.bo-app').some((a) => a.querySelector('input')), 'off by itself: nothing to tick');
  const w = await open('?later&boost=smart');
  w.use('es');
  await w.go('boost');
  const row = (key) => w.main.querySelectorAll('.bo-app').find((a) => a.getAttribute('data-app') === key), box = (key) => row(key).querySelector('input');
  assert.ok(box('c:\\web\\web.exe').checked && !box('c:\\notes\\notes.exe').checked, 'only what the player allowed');
  assert.ok(box('c:\\music\\music.exe').disabled && !box('c:\\old\\old.exe').disabled, 'one without a window cannot be ticked; one allowed before can be taken back');
  assert.ok(!box('c:\\store\\store.exe') && row('c:\\store\\store.exe').textContent.includes(w.words.bo_s_store[1]), 'a protected one says why');
  // Two taken back one right after the other, before the program answers the first: neither comes back.
  const both = ['c:\\web\\web.exe', 'c:\\chat\\chat.exe'].map(box);
  for (const b of both) b.checked = false;
  await Promise.all(both.map((b) => b.fire('change')));
  await new Promise((r) => setTimeout(r, 30));
  const kept = w.calls.filter(([name, args]) => name === 'boost_look' && args.set).at(-1)[1].set.apps;
  assert.deepEqual(Object.keys(kept), ['c:\\old\\old.exe'], 'what the player takes back stays so');
  // Taken back and PLAY at once, with a program that takes its time: it is kept before the game's start reads it.
  {
    const quick = await open('?engines=native&later&boost=smart');
    await quick.go('boost');
    const ask = quick.core.invoke, order = [];
    quick.core.invoke = async (name, args) => {
      if (name === 'boost_look') await new Promise((r) => setTimeout(r, 40));
      const got = await ask(name, args);
      if (name === 'boost_look' || name === 'play') order.push(args?.set ? `kept ${Object.keys(args.set.apps).includes('c:\\web\\web.exe')}` : name);
      return got;
    };
    const off = quick.main.querySelectorAll('.bo-app').find((a) => a.getAttribute('data-app') === 'c:\\web\\web.exe').querySelector('input');
    // (A reading was on its way as well.)
    quick.boost.boostNext(() => quick.core.invoke('boost_look', { set: null }));
    off.checked = false;
    off.fire('change');
    await quick.doPlay(false);
    assert.deepEqual(order, ['boost_look', 'kept false', 'play']);
    // One that fails does not keep the next from being kept.
    quick.S.engine = { state: 'idle' };
    await assert.rejects(quick.boost.boostSet(() => { throw new Error('a fault'); }));
    await quick.boost.boostSet((set) => { set.mode = 'off'; });
    assert.equal(quick.calls.filter(([name, args]) => name === 'boost_look' && args.set).at(-1)[1].set.mode, 'off');
    await quick.go('pc');
  }
  const none = await open('?later&boost=smart&nodata');
  none.use('es');
  await none.go('boost');
  assert.equal(none.main.querySelectorAll('.bo-figure').filter((f) => f.textContent === none.words.bo_nodata[1]).length, 2, 'no figure is not a zero');
  // (The page asks again for as long as it is the one in sight.)
  for (const one of [off, w, none]) await one.go('pc');
}
console.log(`${rows.length} options on ${new Set(place.values()).size} pages`);
