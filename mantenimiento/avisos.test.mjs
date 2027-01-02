// SPDX-License-Identifier: GPL-3.0-or-later
// `node mantenimiento/avisos.test.mjs`: what the window says and does about a new launcher or engine, with a made-up
// home and list (launcher/ui-preview's document and backend). Nothing is opened, downloaded or installed.
import assert from 'node:assert/strict';
import { readFileSync } from 'node:fs';
import { fileURLToPath } from 'node:url';
import vm from 'node:vm';
import { Element_, makeDocument } from '../launcher/ui-preview/dom.mjs';

const text = (path) => readFileSync(fileURLToPath(new URL(`../launcher/${path}`, import.meta.url)), 'utf8');
const plain = (o) => JSON.parse(JSON.stringify(o));
const installed = (tag) => ({ tag, version: tag.slice(1), source: 'signed', installed: 1, missing: [] });
const release = (v, more = {}) => ({ version: v, tag: `v${v}`, size: 145544503, ...more });

/** `list`: what update_check answers (a string: its error). `chosen`: '' without an engine. */
async function open({ version = '2.0.0', engines = [], chosen = '', pinned = null, list = 'offline', running = '', closed = null }) {
  const document = makeDocument();
  const context = vm.createContext({ document, console, URLSearchParams, structuredClone, setTimeout: () => 0, clearTimeout, CSS: { escape: (s) => s }, navigator: { language: 'en' }, location: { search: '?later&updates' }, localStorage: { getItem: () => null, setItem() {} }, Image: class { decode() { return Promise.resolve(); } } });
  context.window = context;
  context.addEventListener = () => {};
  context.SuspectMotion = { capture() {}, mount() {} };
  context.PREVIEW_OPTIONS = JSON.parse(text('ui-preview/options.json'));
  for (const id of ['nav', 'main', 'toasts', 'modal', 'vs-settings', 'tb-version', 'music-key', 'music-box', 'splash', 'splash-text']) {
    const el = new Element_('div');
    el.id = id;
    document.body.append(el);
  }
  const run = (name, source = text(name)) => vm.runInContext(source, context, { filename: name });
  run('ui-preview/mock.js');
  const answer = context.__TAURI__.core.invoke;
  context.__TAURI__.core.invoke = async (name, args) => {
    if (name === 'update_check') {
      context.PREVIEW_CALLS.push([name, args]);
      if (typeof list === 'string') throw list;
      return structuredClone(list);
    }
    const kept = await answer(name, args);
    if (name === 'boot') Object.assign(kept, { version, label: `v${version}`, engines: engines.map(installed), chosen, engine_online: pinned, running });
    if (name === 'boot' && closed) kept.config.update_closed = closed;
    return kept;
  };
  for (const name of ['i18n.js', 'options.js', 'locales.js', 'settings.js', 'share.js', 'import.js', 'tools.js', 'prepare.js']) run(`ui/${name}`);
  run('ui/app.js', `${text('ui/app.js').split('\nstart().catch(')[0]}\nglobalThis.app = { S, TEXT, go, draw, reload, checkUpdates, applyLanguage };`);
  const { app } = context;
  app.S.musicInit = true;
  context.PREVIEW_LANG = 'en';
  await app.reload();
  await app.go('play');
  await app.checkUpdates(true);
  const main = document.getElementById('main');
  return {
    ...app, main, asked: (name) => context.PREVIEW_CALLS.filter((c) => c[0] === name).map((c) => plain(c[1] ?? {})),
    notice: () => main.querySelector('.vs-notice')?.querySelector('span').textContent ?? '',
    dot: () => !!document.getElementById('nav').querySelector('[data-view=versions]').querySelector('.dot'),
    card: (which) => main.querySelector(`[data-component=${which}]`),
  };
}
const view = (launcher, engine, more = []) => ({ manifest: { channel: 'stable', launcher: release(launcher), engines: [release(engine), ...more], news: [] }, launcher_newer: launcher !== '2.0.0', engine_newer: false, engine_tag: null, shaders: {} });
const old = release('1.2.0');

// ---- 2.0.1 is published: both, only the launcher, only the engine ----
for (const [launcher, engine, said] of [['2.0.1', '2.0.1', 'New launcher (v2.0.1) and new engine (v2.0.1)'], ['2.0.1', '2.0.0', 'New launcher: v2.0.1'], ['2.0.0', '2.0.1', 'New engine: v2.0.1'], ['2.0.0', '2.0.0', '']]) {
  const list = view(launcher, engine, [old]);
  if (engine !== '2.0.0') Object.assign(list, { engine_newer: true, engine_tag: `v${engine}` });
  const w = await open({ engines: ['v2.0.0'], chosen: 'v2.0.0', list });
  assert.equal(w.notice(), said);
  // 1.2.0 stays in the list to go back to: not having it is no news.
  assert.equal(w.dot(), said !== '');
  await w.go('versions');
  const actions = ['engine', 'launcher'].map((c) => w.card(c).querySelector('[data-action]')?.getAttribute('data-action') ?? '');
  assert.deepEqual(actions, [engine === '2.0.0' ? '' : 'engine_update', launcher === '2.0.0' ? '' : 'launcher_update']);
}

// ---- its button, and closing it ----
{
  const list = { ...view('2.0.1', '2.0.1'), engine_newer: true, engine_tag: 'v2.0.1' };
  const w = await open({ engines: ['v2.0.0'], chosen: 'v2.0.0', list });
  await w.main.querySelector('.vs-notice-x').fire('click');
  assert.equal(w.notice(), '');
  // (SUSPECT NATIVE's own version is kept beside them since 3.0.0; this list has none.)
  assert.deepEqual(w.asked('save_config').at(-1).config.update_closed, { launcher: 'v2.0.1', engine: 'v2.0.1', native: '' });
  await w.draw();
  await w.checkUpdates(true);
  assert.equal(w.notice(), '', 'closed for those versions');
  assert.ok(w.dot(), 'the dot stays');
  // The launcher is now the new one: the engine that was closed with it does not come back.
  w.S.update.launcher_newer = false;
  await w.draw();
  assert.equal(w.notice(), '');
  // Another version does.
  w.S.update.manifest.engines[0].tag = w.S.update.engine_tag = 'v2.0.2';
  await w.draw();
  assert.equal(w.notice(), 'New engine: v2.0.2');
  await w.main.querySelector('.vs-notice').querySelector('.btn').fire('click');
  assert.equal(w.S.page, 'versions');
}

// ---- closed, and opened again: with no list yet, the launcher's own older engine is not news either ----
for (const [shut, tag, said] of [['v2.0.1', 'offline', ''], ['v2.0.1', '2.0.1', ''], ['v2.0.1', '2.0.2', 'New engine: v2.0.2'], ['v2.0.1-beta.1', '2.0.1-beta.2', 'New engine: v2.0.1-beta.2'], ['v2.0.1-beta.1', '2.0.1', 'New engine: v2.0.1']]) {
  const list = tag === 'offline' ? tag : { ...view('2.0.0', tag), engine_newer: true, engine_tag: `v${tag}` };
  const w = await open({ engines: ['v1.2.0'], chosen: 'v1.2.0', pinned: release('2.0.0'), closed: { launcher: '', engine: shut }, list });
  assert.equal(w.notice(), said, `${shut} closed, ${tag}`);
}

// ---- not over the game nor while it is prepared ----
{
  const list = { ...view('2.0.1', '2.0.0') };
  const w = await open({ engines: ['v2.0.0'], chosen: 'v2.0.0', list });
  for (const state of ['preparing', 'running']) {
    w.S.engine = { state };
    await w.draw();
    assert.equal(w.notice(), '', state);
  }
  w.S.engine = { state: 'idle' };
  await w.draw();
  assert.equal(w.notice(), 'New launcher: v2.0.1');
  assert.equal((await open({ engines: ['v2.0.0'], chosen: 'v2.0.0', list, running: 'suspect' })).notice(), '');
}

// ---- the launcher's own engine is newer than the list's and than the one here ----
for (const [engines, chosen] of [[['v1.1.0'], 'v1.1.0'], [['v1.2.0'], 'v1.2.0'], [[], '']]) {
  const list = view('1.2.0', '1.2.0');
  list.launcher_newer = false;
  const w = await open({ engines, chosen, pinned: release('2.0.0'), list });
  assert.equal(w.notice(), chosen ? 'New engine: v2.0.0' : '');
  assert.ok(w.dot());
  await w.go('versions');
  const main = w.card('engine').querySelector('[data-action]');
  assert.equal(main.getAttribute('data-action'), 'engine_download', 'the newest is the main button');
  assert.ok(w.card('engine').textContent.includes('v2.0.0'));
  assert.equal(w.main.querySelectorAll('[data-engine]').filter((b) => b.getAttribute('data-engine') === 'v2.0.0').length, 0, 'and not among the others too');
}

// ---- no list, an expired or older one, no connection ----
for (const why of ['channel_unpublished', 'manifest_expired', 'manifest_older', 'offline', 'server:503']) {
  const w = await open({ engines: ['v2.0.0'], chosen: 'v2.0.0', list: why });
  assert.equal(w.notice(), '', why);
  const play = w.main.querySelector('#play-slot').querySelector('button');
  assert.ok(play.textContent === w.TEXT.play[0] && !play.disabled, `${why}: the game still opens`);
  await w.go('versions');
  const code = why.split(':')[0];
  const said = code === 'channel_unpublished' ? w.TEXT.v_unpublished[0] : w.TEXT[`e_${code}`][0].replace('{0}', '503');
  assert.ok(w.main.textContent.includes(said), why);
  // Without an engine, the launcher's own is still there with one press.
  const none = await open({ pinned: release('2.0.0'), list: why });
  await none.main.querySelector('#play-slot').querySelector('button').fire('click');
  assert.equal(none.asked('engine_download').length, 1, why);
}

// ---- an engine that needs a newer launcher (what 1.2.0 sees of 2.0.0, and 2.0.0 of a later one) ----
{
  const list = { ...view('2.1.0', '2.1.0'), engine_newer: true, engine_tag: 'v2.1.0' };
  list.manifest.engines[0].min_launcher = '2.1.0';
  const w = await open({ engines: ['v2.0.0'], chosen: 'v2.0.0', list });
  await w.go('versions');
  assert.ok(w.card('engine').textContent.includes(w.TEXT.e_launcher_old[0]) && w.card('engine').querySelector('[data-action]').disabled);
  assert.ok(!w.card('launcher').querySelector('[data-action]').disabled);
}
console.log('the notices of new versions are right');
