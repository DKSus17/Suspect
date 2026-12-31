// SPDX-License-Identifier: GPL-3.0-or-later
// Pictures of the window, to look at: `node ui-preview/shots.mjs --out <folder> [--set pages,sizes,langs,modes,texts,intro,play,measure,place]
// [--only <regex of names>] [--port 4310]`. The window's files are served by serve.mjs with mock.js for the backend, and
// drawn by a headless Edge with the PC's own GPU (the scene of the S is WebGL). Nothing is shown on any screen, and only
// the two processes started here are stopped. Never shipped.
import { spawn, execFileSync } from 'node:child_process';
import { mkdirSync, writeFileSync, existsSync, rmSync } from 'node:fs';
import { fileURLToPath, pathToFileURL } from 'node:url';
import { join } from 'node:path';
import { tmpdir } from 'node:os';

const arg = (name, or) => { const i = process.argv.indexOf(`--${name}`); return i < 0 ? or : process.argv[i + 1]; };
const OUT = arg('out', join(tmpdir(), 'suspect-shots'));
const SETS = arg('set', 'pages,sizes,langs,modes,intro,play').split(',');
const ONLY = new RegExp(arg('only', '.'));
const PORT = Number(arg('port', 4310)), CDP = PORT + 5100;
const here = fileURLToPath(new URL('.', import.meta.url));
const sleep = (ms) => new Promise((r) => setTimeout(r, ms));
mkdirSync(OUT, { recursive: true });

const PAGES = ['play', 'graphics', 'display', 'nvidia', 'performance', 'boost', 'bench', 'mods', 'saves', 'achievements', 'storage', 'versions', 'diag', 'pc', 'news', 'community', 'servers', 'settings', 'controls', 'overlay', 'options', 'presets'];
const NATIVE = 'engines=native&later', CLASSIC = 'engines&later';
// The first page is shown with SUSPECT NATIVE; Graphics with Classic, whose options are the many (Native has its files alone).
const Q = (page) => (page === 'play' ? NATIVE : CLASSIC);
const SIZES = [[980, 620, 1], [1920, 1080, 1], [2560, 1440, 1], [3840, 2160, 1], [3440, 1440, 1], [1268, 794, 1.25], [1057, 661, 1.5], [793, 496, 2]];

// ---- the two processes of this run ----
const server = spawn(process.execPath, [join(here, 'serve.mjs')], { env: { ...process.env, PORT: String(PORT) }, stdio: 'ignore' });
const edgePath = ['C:\\Program Files (x86)\\Microsoft\\Edge\\Application\\msedge.exe', 'C:\\Program Files\\Microsoft\\Edge\\Application\\msedge.exe'].find(existsSync);
if (!edgePath) throw new Error('Microsoft Edge is not installed');
const profile = join(tmpdir(), `suspect-shots-${process.pid}`);
const edge = spawn(edgePath, ['--headless=new', `--remote-debugging-port=${CDP}`, `--user-data-dir=${profile}`, '--no-first-run', '--no-default-browser-check',
  '--force-color-profile=srgb', '--disable-features=Translate', '--use-angle=d3d11', '--enable-gpu', '--window-position=-1800,40', 'about:blank'], { stdio: 'ignore' });
function stop() {
  try { server.kill(); } catch { /* already gone */ }
  try { execFileSync('taskkill', ['/PID', String(edge.pid), '/T', '/F'], { stdio: 'ignore' }); } catch { /* already gone */ }
  try { rmSync(profile, { recursive: true, force: true, maxRetries: 8, retryDelay: 150 }); } catch { /* still held: the system's temp folder */ }
}
process.on('exit', stop);
process.on('SIGINT', () => process.exit(1));

// ---- the browser's own protocol, as much as this needs ----
async function browser() {
  for (let i = 0; i < 80; i++) {
    try { return (await (await fetch(`http://127.0.0.1:${CDP}/json/version`)).json()).webSocketDebuggerUrl; } catch { await sleep(150); }
  }
  throw new Error('Edge did not open its debugging port');
}
const ws = new WebSocket(await browser());
await new Promise((ok, no) => { ws.onopen = ok; ws.onerror = no; });
let serial = 0;
const waiting = new Map();
ws.onmessage = ({ data }) => { const m = JSON.parse(data); if (m.id && waiting.has(m.id)) { const [ok, no] = waiting.get(m.id); waiting.delete(m.id); m.error ? no(new Error(m.error.message)) : ok(m.result); } };
const send = (method, params = {}, sessionId) => new Promise((ok, no) => { const id = ++serial; waiting.set(id, [ok, no]); ws.send(JSON.stringify({ id, method, params, sessionId })); });

async function tab() {
  const { targetId } = await send('Target.createTarget', { url: 'about:blank' });
  const { sessionId } = await send('Target.attachToTarget', { targetId, flatten: true });
  const cdp = (method, params) => send(method, params, sessionId);
  await cdp('Page.enable');
  await cdp('Runtime.enable');
  await cdp('Emulation.setFocusEmulationEnabled', { enabled: true });
  // Every frame the page asks for is counted, for the measures.
  await cdp('Page.addScriptToEvaluateOnNewDocument', { source: 'window.__raf=0;{const r=requestAnimationFrame;window.requestAnimationFrame=(f)=>{window.__raf++;return r(f)}}' });
  const run = async (expression) => {
    const r = await cdp('Runtime.evaluate', { expression, awaitPromise: true, returnByValue: true });
    if (r.exceptionDetails) throw new Error(`${r.exceptionDetails.text} ${r.exceptionDetails.exception?.description || ''}\n${expression.slice(0, 200)}`);
    return r.result.value;
  };
  return {
    cdp, run,
    async size(w, h, scale = 1) { await cdp('Emulation.setDeviceMetricsOverride', { width: w, height: h, deviceScaleFactor: scale, mobile: false }); },
    async open(query, { ready = true } = {}) {
      await cdp('Page.navigate', { url: `http://127.0.0.1:${PORT}/?${query}` });
      if (!ready) return;
      for (let i = 0; i < 200; i++) {
        if (await run(`!!document.querySelector('#splash.gone') && !document.documentElement.classList.contains('is-intro') && (window.SuspectStage?.info().scene?.frames > 2 || !window.SuspectStage?.info().scene)`).catch(() => false)) break;
        await sleep(100);
      }
      await run('document.fonts.ready.then(() => true)');
    },
    async shot(name) {
      const { data } = await cdp('Page.captureScreenshot', { format: 'png' });
      writeFileSync(join(OUT, `${name}.png`), Buffer.from(data, 'base64'));
      taken.push(name);
    },
    close: () => send('Target.closeTarget', { targetId }),
  };
}
const taken = [];
const errors = [];

/** The pictures of one folder, small and side by side, in one more picture. */
async function sheet(t, title, names, columns = 5) {
  if (!names.length) return;
  const cells = names.map((n) => `<figure><img src="${pathToFileURL(join(OUT, `${n}.png`)).href}"><figcaption>${n}</figcaption></figure>`).join('');
  const html = `<!doctype html><meta charset="utf-8"><style>body{margin:0;padding:18px;background:#111;color:#ddd;font:13px Segoe UI,sans-serif}h1{font-size:18px;margin:0 0 12px}div{display:grid;grid-template-columns:repeat(${columns},1fr);gap:12px}figure{margin:0}img{width:100%;display:block;border:1px solid #333}figcaption{padding:4px 0 0}</style><h1>${title}</h1><div>${cells}</div>`;
  const file = join(OUT, `_${title}.html`);
  writeFileSync(file, html);
  await t.size(2200, 1200);
  await t.cdp('Page.navigate', { url: pathToFileURL(file).href });
  await sleep(1200);
  const height = await t.run('document.documentElement.scrollHeight');
  await t.size(2200, Math.min(16000, height));
  await sleep(300);
  const { data } = await t.cdp('Page.captureScreenshot', { format: 'png' });
  writeFileSync(join(OUT, `_${title}.png`), Buffer.from(data, 'base64'));
  rmSync(file);
}
const go = (t, page, wait = 1100) => t.run(`go(${JSON.stringify(page)}).then(() => new Promise((r) => setTimeout(r, ${wait})))`);
const want = (name) => ONLY.test(name);
const watch = (t) => t.run(`(window.__errors ??= [], addEventListener('error', (e) => window.__errors.push(String(e.message))), addEventListener('securitypolicyviolation', (e) => window.__errors.push('CSP ' + e.violatedDirective + ' ' + e.blockedURI)), addEventListener('unhandledrejection', (e) => window.__errors.push(String(e.reason))), true)`);
const said = async (t, name) => { for (const e of await t.run('(window.__errors || []).splice(0)')) errors.push(`${name}: ${e}`); };

const t = await tab();
try {
  // The twenty pages with each engine, in Spanish, at the design's own size.
  if (SETS.includes('pages')) {
    for (const [engine, query] of [['native', NATIVE], ['classic', CLASSIC]]) {
      await t.size(1585, 992);
      await t.open(`lang=es&${query}&version=3.0.0`);
      await watch(t);
      const names = [];
      for (const page of PAGES) {
        const name = `page-${engine}-${page}`;
        if (!want(name)) continue;
        await go(t, page);
        const at = await t.run('S.page');
        await t.shot(name);
        names.push(name);
        if (at !== page) errors.push(`${name}: the window went to "${at}"`);
        await said(t, name);
      }
      await sheet(t, `pages-${engine}`, names);
    }
  }
  // The first page and Graphics at other sizes and Windows scales.
  if (SETS.includes('sizes')) {
    const names = [];
    for (const [w, h, scale] of SIZES) {
      for (const page of ['play', 'display']) {
        const name = `size-${w}x${h}${scale === 1 ? '' : `@${scale}`}-${page}`;
        if (!want(name)) continue;
        await t.size(w, h, scale);
        await t.open(`lang=es&${Q(page)}&version=3.0.0`);
        await go(t, page);
        await t.shot(name);
        names.push(name);
      }
    }
    await sheet(t, 'sizes', names, 4);
  }
  if (SETS.includes('langs')) {
    const names = [];
    await t.size(1585, 992);
    for (const lang of ['de', 'ru', 'ar', 'ja', 'pl']) {
      for (const page of ['play', 'graphics', 'display', 'settings']) {
        const name = `lang-${lang}-${page}`;
        if (!want(name)) continue;
        await t.open(`lang=${lang}&${Q(page)}&version=3.0.0`);
        await go(t, page);
        await t.shot(name);
        names.push(name);
      }
    }
    await sheet(t, 'langs', names, 3);
  }
  // The light form, high contrast and reduced motion; the states the first page can be in; the window's own parts.
  if (SETS.includes('modes')) {
    const names = [];
    await t.size(1585, 992);
    const one = async (name, query, page, before = '', media = []) => {
      if (!want(name)) return;
      await t.cdp('Emulation.setEmulatedMedia', { features: media });
      await t.open(`${query}&lang=es&version=3.0.0`);
      await watch(t);
      await go(t, page);
      if (before) { await t.run(before); await sleep(700); }
      await t.shot(name);
      names.push(name);
      await said(t, name);
    };
    for (const page of ['play', 'display']) {
      await one(`mode-light-${page}`, `${Q(page)}&ui=light`, page);
      await one(`mode-contrast-${page}`, Q(page), page, '', [{ name: 'prefers-contrast', value: 'more' }]);
      await one(`mode-still-${page}`, `${Q(page)}&still`, page);
    }
    // Suspect Boost: off as it comes, each mode, no figures, the light form, contrast, right to left and a small window.
    for (const [name, query, media] of [['off', ''], ['smart', '&boost=smart'], ['custom-enough', '&boost=custom&enough'], ['nodata', '&boost=smart&nodata'], ['light', '&boost=smart&ui=light'], ['ar', '&boost=smart&lang=ar'], ['de', '&boost=smart&lang=de'], ['contrast', '&boost=smart', [{ name: 'prefers-contrast', value: 'more' }]]]) {
      await one(`boost-${name}`, NATIVE + query, 'boost', '', media);
    }
    await one('boost-list', `${NATIVE}&boost=smart`, 'boost', `document.querySelector('.bo-kept').open = true, document.querySelector('.g-scroll').scrollTo(0, 9999)`);
    await one('boost-play', `${NATIVE}&boost=smart`, 'play', `say_.engine({ state: 'preparing', engine: 'native', stage: 'boost' })`);
    await one('boost-said', `${NATIVE}&boost=smart`, 'boost', `document.querySelector('[data-focus=boost-go]').click()`);
    // Native's options with their names whole, in the language they are kept in and in one of the longest.
    for (const lang of ['es', 'ja']) for (const page of ['graphics', 'display', 'nvidia', 'performance']) await one(`native-${lang}-${page}`, `${NATIVE}&lang=${lang}`, page);
    await one('boost-ja', `${NATIVE}&boost=smart&lang=ja`, 'boost');
    await t.size(980, 620);
    await one('boost-small', `${NATIVE}&boost=smart`, 'boost');
    await t.size(1585, 992);
    await one('home-classic', CLASSIC, 'play');
    await one('home-old-engine', 'later', 'play');
    await one('home-new', 'new', 'play');
    await one('home-notices', `${CLASSIC}&updates=kept&bad&import`, 'play');
    await one('home-native-blocked', `${NATIVE}&nativeno=no_mesh_shaders`, 'play');
    await one('home-native-old', `${NATIVE}&nativeold&offered`, 'play');
    await one('home-info', NATIVE, 'play', `document.getElementById('vs-status').click()`);
    await one('home-more', NATIVE, 'play', `document.querySelector('.vs-menu').click()`);
    await one('graphics-select', CLASSIC, 'display', `document.querySelector('#main .sel').click()`);
    await one('graphics-advanced', CLASSIC, 'display', `(document.querySelector('details.g-more').open = true, document.querySelector('details.g-more').scrollIntoView())`);
    await one('dialog', NATIVE, 'play', `(ask('¿Descartar los cambios pendientes?', { yes: 'Descartar' }), toast('Hecho'), toast('No se ha podido guardar el archivo.', true), true)`);
    await one('focus', CLASSIC, 'display', `(document.querySelector('.g-tabs button').focus(), true)`);
    await t.cdp('Emulation.setEmulatedMedia', { features: [] });
    await sheet(t, 'modes', names, 4);
  }
  // What the review of the shell found, each in the state that showed it, with a measure where there is one to take.
  if (SETS.includes('fixes')) {
    const names = [];
    const fix = async (name, query, page, { before = '', check = '', media = [], size = [1585, 992], lang = 'es', wait = 700 } = {}) => {
      if (!want(name)) return;
      await t.size(...size);
      await t.cdp('Emulation.setEmulatedMedia', { features: media });
      await t.open(`lang=${lang}&version=3.0.0&${query}`);
      await watch(t);
      await go(t, page);
      if (before) await t.run(before);
      await sleep(before ? wait : 400);
      await t.shot(name);
      names.push(name);
      if (check) console.log(`check ${name}: ${JSON.stringify(await t.run(check))}`);
      await said(t, name);
    };
    const engine = (p) => `(say_.engine(${JSON.stringify({ engine: 'classic', step: 0, part: 0, parts: 0, done: 0, total: 0, percent: null, rate: null, eta_s: null, message: '', ...p })}), true)`;
    const over = (sel) => `(() => { const e = document.querySelector(${JSON.stringify(sel)}); return e && { scrollW: e.scrollWidth, clientW: e.clientWidth, scrollH: e.scrollHeight, clientH: e.clientHeight }; })()`;
    const rename = `document.querySelector('[data-focus=launcher-rename]')`;
    const forced = [{ name: 'forced-colors', value: 'active' }];
    await fix('fix-home-moved', `${NATIVE}&home=moved`, 'play', { check: `document.querySelector('.vs-warnings').innerText` });
    await fix('fix-home-old-twin', `${NATIVE}&home=old_again&twin`, 'play', { check: `[...document.querySelectorAll('.vs-warnings .btn')].map((b) => b.innerText)` });
    await fix('fix-home-twin-replaced', `${NATIVE}&twin`, 'play', { before: `(document.querySelector('[data-home=twin] .btn').click(), true)`, check: `({ calls: window.PREVIEW_CALLS.filter((c) => /twin|open_folder/.test(c[0] || c)).length, twin: !!document.querySelector('[data-home=twin]') })` });
    await fix('fix-home-both', `${CLASSIC}&home=both_exist`, 'play');
    // The first start: where the data goes, alone, beside other notices and at the least size, and the question before it is changed.
    for (const lang of ['es', 'en', 'de', 'ar', 'ru']) {
      const place = { lang, check: `({ line: document.querySelector('.vs-place')?.innerText, flow: ${over('.vs-flow')} })` };
      await fix(`fix-place-${lang}`, 'new&fresh&engines=native&nativeno=no_engine&offered', 'play', place);
      await fix(`fix-place-notices-${lang}`, 'new&fresh&engines&twin&import', 'play', { ...place, size: [980, 620] });
      await fix(`fix-place-ask-${lang}`, 'new&fresh&engines', 'play', { lang, before: `(window.__TAURI__.dialog.open = async () => 'D:\\\\Games', document.querySelector('.vs-place .btn').click(), true)` });
    }
    // What to play with, and the keys of a PC offered once to who played before.
    const controls = { check: `({ cut: [...document.querySelectorAll('.vs-controls .seg > button')].filter((b) => b.scrollWidth > b.clientWidth).length, row: ${over('.vs-controls .seg')}, flow: ${over('.vs-flow')} })` };
    for (const lang of ['es', 'en', 'fr', 'pt', 'ru', 'de', 'ro', 'ar', 'it', 'tr', 'pl', 'zh', 'ja']) {
      await fix(`fix-controls-${lang}`, CLASSIC, 'play', { ...controls, lang });
      await fix(`fix-controls-keys-${lang}`, `${CLASSIC}&pckeys`, 'play', { ...controls, lang, size: [980, 620] });
    }
    for (const lang of ['es', 'en']) await fix(`fix-controls-native-${lang}`, NATIVE, 'play', { ...controls, lang });
    // Spotify Radio, still in a version: the notice, the reason on the Folders page and the question before that version is deleted.
    const home = `({ close: document.querySelector('[data-home=radio] .btn')?.innerText, play: document.querySelector('.play')?.disabled, over: ${over('[data-home=radio]')}, flow: ${over('.vs-flow')} })`;
    for (const lang of ['es', 'en', 'de', 'ru', 'ar']) {
      await fix(`fix-radio-${lang}`, `${CLASSIC}&home=radio`, 'play', { lang, check: home });
      await fix(`fix-radio-980-${lang}`, `${NATIVE}&home=radio`, 'play', { lang, size: [980, 620], check: home });
      await fix(`fix-radio-delete-${lang}`, `${CLASSIC}&home=radio`, 'versions', { lang, before: `([...document.querySelectorAll('#main tr')].find((r) => r.textContent.includes('v1.0.0')).querySelector('.danger').click(), true)`, check: `document.querySelector('#modal .dialog')?.innerText` });
      await fix(`fix-winmm-${lang}`, `${NATIVE}&winmm`, 'mods', { lang, before: `(document.querySelector('.g-scroll').scrollTop = 1e6, true)`, check: over('.g-scroll') });
    }
    // At 200 %, where the page has the least room: the notice with its buttons, and the foot with the longest words.
    for (const lang of ['es', 'de', 'ru', 'ar', 'ja', 'fr', 'pl']) await fix(`fix-radio200-${lang}`, `${CLASSIC}&home=radio`, 'play', { lang, size: [793, 496, 2], check: home });
    for (const lang of ['ru', 'de', 'es', 'ro']) await fix(`fix-foot200-${lang}`, CLASSIC, 'play', { lang, size: [793, 496, 2], check: `({ foot: ${over('.vs-foot')}, heights: [...document.querySelectorAll('.vs-foot > *')].map((e) => e.offsetHeight), as: document.querySelector('.vs-foot').className })` });
    for (const lang of ['es', 'en', 'de', 'ru', 'ar', 'ja']) await fix(`fix-news-${lang}`, CLASSIC, 'news', { lang, check: over('.g-scroll') });
    await fix('fix-radio-why',`${CLASSIC}&home=radio`, 'settings', { before: `([...document.querySelectorAll('#main *')].find((e) => !e.childElementCount && e.textContent.includes('Spotify')).scrollIntoView({ block: 'center' }), true)` });
    await fix('fix-winmm-own', `${NATIVE}&own&also&winmm`, 'mods', { before: `(document.querySelector('.g-scroll').scrollTop = 1e6, true)` });
    await fix('fix-winmm-980', `${NATIVE}&winmm`, 'mods', { size: [980, 620], lang: 'de', before: `(document.querySelector('.g-scroll').scrollTop = 1e6, true)` });
    await fix('fix-folders-why', `${CLASSIC}&homewhy=locked:5&rename`, 'settings', { before: `(${rename}.scrollIntoView({ block: 'center' }), true)` });
    await fix('fix-rename-ask', `${CLASSIC}&rename`, 'settings', { before: `(${rename}.scrollIntoView({ block: 'center' }), ${rename}.click(), true)`, check: `document.querySelector('#modal .dialog')?.innerText` });
    await fix('fix-quick-prepare', `${CLASSIC}&quick=prepare_first`, 'play', { before: engine({ state: 'preparing', stage: '', message: 'loading_cache', done: 412, total: 1610 }), wait: 1200, check: `({ quick: document.querySelector('.vs-quick')?.getClientRects().length, line: document.querySelector('.progress .note')?.innerText, pane: (({ left, top, width, height }) => [left, top, width, height].map(Math.round))(document.getElementById('pane').getBoundingClientRect()) })` });
    // A preparation alone (not a start of the game) stays inside the panel of the first page.
    await fix('fix-prepare-in-pane', CLASSIC, 'play', { before: `(prep.after = 'nothing', ${engine({ state: 'preparing', stage: 'making', step: 1, part: 1, parts: 2, done: 120, total: 400, rate: 3.4, eta_s: 95 }).slice(1)}`, wait: 1200, check: `({ launch: document.documentElement.classList.contains('is-launch'), note: document.querySelector('.progress .note')?.innerText, over: [...document.querySelectorAll('.progress *')].filter((e) => e.scrollWidth > e.clientWidth + 1).length })` });
    await fix('fix-engine-dot', CLASSIC, 'settings', { before: engine({ state: 'preparing', stage: 'making', message: 'prewarm', done: 12, total: 400 }), check: `({ dot: !!document.querySelector('.rail [data-view=play] .dot'), name: document.querySelector('.rail [data-view=play]').getAttribute('aria-label') || document.querySelector('.rail [data-view=play]').dataset.tip })` });
    await fix('fix-fail', NATIVE, 'play', { before: `(say_.engine({ engine: 'native', state: 'preparing', stage: 'native_files' }), setTimeout(() => say_.engine({ engine: 'native', state: 'failed', message: 'native:start_failed:The device was removed (0x887A0005)' }), 900), true)`, wait: 2600, check: `({ led: document.querySelector('.vs-led').className, status: document.getElementById('play-text').innerText, button: document.querySelector('.play').innerText, suspended: document.documentElement.classList.contains('is-suspended') })` });
    await fix('fix-run-then-fail', NATIVE, 'play', { before: `(say_.engine({ engine: 'native', state: 'preparing', stage: 'native_files' }), setTimeout(() => say_.engine({ engine: 'native', state: 'running' }), 700), setTimeout(() => say_.engine({ engine: 'native', state: 'failed', message: 'native:ended_early' }), 950), true)`, wait: 4500, check: `({ suspended: document.documentElement.classList.contains('is-suspended'), game: SuspectStage.info().game, paused: SuspectStage.info().scene.paused })` });
    await fix('fix-ext-game', `${NATIVE}&extgame=2500`, 'play', { before: 'true', wait: 6500, check: `({ suspended: document.documentElement.classList.contains('is-suspended'), status: document.getElementById('play-text').innerText })` });
    await fix('fix-display', CLASSIC, 'display', { check: `({ scroll: ${over('.g-scroll')}, rows: [...document.querySelectorAll('.g-row')].map((r) => r.getBoundingClientRect().height), tabs: [...document.querySelectorAll('.g-tabs button')].map((b) => Math.round(b.getBoundingClientRect().width)), tabTop: Math.round(document.querySelector('.g-tabs').getBoundingClientRect().top), rule: Math.round(document.querySelector('.g-rule').getBoundingClientRect().top) })` });
    await fix('fix-display-advanced', CLASSIC, 'display', { before: `(document.querySelector('.g-more-key').click(), true)`, check: `({ open: document.querySelector('details.g-more').open, expanded: document.querySelector('.g-more-key').getAttribute('aria-expanded'), scroll: ${over('.g-scroll')} })` });
    await fix('fix-quality', CLASSIC, 'graphics', { check: over('.g-scroll') });
    await fix('fix-overlay', CLASSIC, 'overlay', { check: `[...document.querySelectorAll('#main button.sel > span')].filter((s) => s.scrollWidth > s.clientWidth).length + ' of ' + document.querySelectorAll('#main button.sel').length + ' values cut'` });
    await fix('fix-controls', CLASSIC, 'controls', { check: `({ cut: [...document.querySelectorAll('#main button.sel > span')].filter((s) => s.scrollWidth > s.clientWidth).length, twoLines: [...document.querySelectorAll('#main .seg')].filter((s) => s.getBoundingClientRect().height > 70).length, segs: document.querySelectorAll('#main .seg').length })` });
    await fix('fix-options-end', CLASSIC, 'options', { before: `(document.querySelector('.g-scroll').scrollTop = 1e6, true)`, check: `({ cut: [...document.querySelectorAll('#main button.sel > span')].filter((s) => s.scrollWidth > s.clientWidth).length, twoLines: [...document.querySelectorAll('#main .seg')].filter((s) => s.getBoundingClientRect().height > 70).length })` });
    // The number boxes that say a word when empty, whole in every language.
    const boxes = `(async () => { const cut = []; let seen = 0; for (const page of ['display', 'performance', 'controls']) { await go(page); document.querySelectorAll('details').forEach((d) => { d.open = true; }); await new Promise((r) => setTimeout(r, 300)); for (const e of document.querySelectorAll('.o-number input')) if (e.placeholder && !e.value) { const s = getComputedStyle(e), g = document.createElement('canvas').getContext('2d'); g.font = s.font; g.letterSpacing = s.letterSpacing; const need = g.measureText(e.placeholder).width, room = parseFloat(s.width) - parseFloat(s.paddingLeft) - parseFloat(s.paddingRight) - 2; seen++; if (need > room + 1) cut.push([e.placeholder, Math.round(need), Math.round(room)]); } const box = document.querySelector('.g-scroll'); if (box.scrollWidth > box.clientWidth) cut.push([page, 'wider than its box']); } return { seen, cut }; })()`;
    for (const lang of ['en', 'es', 'fr', 'pt', 'ru', 'de', 'ro', 'ar', 'it', 'tr', 'pl', 'zh', 'ja']) await fix(`fix-numbers-${lang}`, CLASSIC, 'display', { lang, check: boxes });
    await fix('fix-lang-list', CLASSIC, 'settings', { before: `(document.querySelector('#launcher-language + .sel').click(), true)` });
    await fix('fix-achievements', CLASSIC, 'achievements', { check: `[...document.querySelectorAll('.trophy-side')].slice(0, 3).map((e) => e.innerText)` });
    await fix('fix-versions-end', CLASSIC, 'versions', { before: `(document.querySelector('.g-scroll').scrollTop = 1e6, true)` });
    await fix('fix-storage-end', CLASSIC, 'storage', { before: `(document.querySelector('.g-scroll').scrollTop = 1e6, true)` });
    await fix('fix-diag', CLASSIC, 'diag');
    const cut = `({ cut: [...document.querySelectorAll('#main *')].filter((e) => e.childElementCount === 0 && e.textContent.trim() && e.scrollWidth > e.clientWidth + 1 && getComputedStyle(e).display !== 'inline').map((e) => e.textContent), scrolls: document.querySelector('.g-scroll').scrollHeight - document.querySelector('.g-scroll').clientHeight })`;
    await fix('fix-mods', CLASSIC, 'mods', { check: cut });
    await fix('fix-mods-own', `${CLASSIC}&own&oldmenu=on`, 'mods', { check: cut });
    for (const lang of ['de', 'ru', 'ar', 'ja']) await fix(`fix-mods-own-${lang}`, `${CLASSIC}&own&oldmenu=off`, 'mods', { lang, check: cut });
    for (const lang of ['es', 'de']) await fix(`fix-mods-end-${lang}`, `${CLASSIC}&own&oldmenu=on`, 'mods', { lang, check: cut, before: `(document.querySelector('.g-scroll').scrollTop = 1e6, true)` });
    await fix('fix-native-performance', NATIVE, 'performance');
    await fix('fix-native-mods', NATIVE, 'mods', { check: cut });
    await fix('fix-native-mods-own', `${NATIVE}&own&oldmenu=on`, 'mods', { check: cut });
    await fix('fix-native-graphics', NATIVE, 'graphics');
    await fix('fix-music', `${NATIVE}&song`, 'play', { before: `(document.querySelector('.vs-menu').click(), document.getElementById('music-key').click(), true)`, check: over('#music-box') });
    await fix('fix-danger', CLASSIC, 'presets', { before: `(ask('¿Eliminar esta copia? No se puede deshacer.', { yes: 'Eliminar', danger: true }), true)`, check: `({ focus: document.activeElement?.innerText, inert: document.getElementById('stage').inert })` });
    await fix('fix-forced-play', NATIVE, 'play', { media: forced });
    await fix('fix-forced-display', CLASSIC, 'display', { media: forced });
    await fix('fix-forced-mods', CLASSIC, 'mods', { media: forced });
    await fix('fix-over-play', CLASSIC, 'play', { before: `(say_['tauri://drag-enter']({}), true)` });
    await fix('fix-over-card', `${CLASSIC}&own&look=card&drop=none`, 'mods', { before: `(dropped(['C:\\\\a.zip']).then(() => say_['tauri://drag-enter']({})), true)` });
    for (const [lang, size] of [['es', [1585, 992]], ['de', [980, 620]]]) await fix(`fix-bad-mods-${lang}`, `${CLASSIC}&rich&bad&own`, 'play', { lang, size });
    await fix('fix-de-settings', CLASSIC, 'settings', { lang: 'de', check: over('.g-tabs') });
    await fix('fix-ru-home', CLASSIC, 'play', { lang: 'ru', check: `[...document.querySelectorAll('.vs-foot > *')].map((e) => Math.round(e.getBoundingClientRect().height))` });
    await fix('fix-3440-play', NATIVE, 'play', { size: [3440, 1440], check: `({ brand: Math.round(document.querySelector('.brand').getBoundingClientRect().left), rail: Math.round(document.querySelector('.rail').getBoundingClientRect().left) })` });
    await fix('fix-980-diag', CLASSIC, 'diag', { size: [980, 620], check: `Math.min(...[...document.querySelectorAll('#main *')].filter((e) => e.children.length === 0 && e.innerText?.trim() && e.getClientRects().length).map((e) => parseFloat(getComputedStyle(e).fontSize) * SuspectStage.info().scale)).toFixed(2) + ' px is the smallest text'` });
    await fix('fix-980-settings', CLASSIC, 'settings', { size: [980, 620] });
    // Without the sequence nothing says "press any key": the window half a second after it is asked for.
    if (want('fix-no-intro-hint')) {
      await t.size(1585, 992);
      await t.cdp('Emulation.setEmulatedMedia', { features: [] });
      await t.open(`lang=es&version=3.0.0&${NATIVE}&ui=light`, { ready: false });
      await sleep(900);
      await t.shot('fix-no-intro-hint');
      names.push('fix-no-intro-hint');
      console.log('check fix-no-intro-hint: ' + JSON.stringify(await t.run(`({ hint: getComputedStyle(document.getElementById('intro-skip')).opacity, intro: document.documentElement.className })`)));
    }
    await t.cdp('Emulation.setEmulatedMedia', { features: [] });
    await sheet(t, 'fixes', names, 4);
  }
  // The line of a first start (where the data goes) in every state it is in, language and length of path: measured, whole in the
  // card and over the main button, without scrolling. pages.test.mjs runs this set; a line that is cut makes it fail.
  if (SETS.includes('place')) {
    const NONE = 'new&fresh&engines&nativeno=no_engine&classicno=no_engine&offered', LONG = 'D:\\Juegos\\Una carpeta bastante larga\\Suspect';
    const STATES = [['none', NONE], ['none-native', NONE.replace('engines', 'engines=native')], ['nofolder', 'later&fresh&engines&nogame'], ['nofolder-native', 'later&fresh&engines=native&nogame'],
      ['nogame', 'new&fresh&engines&offered'], ['classic', 'later&fresh&engines'], ['native', 'later&fresh&engines=native'], ['notice', 'new&fresh&engines&twin&import'], ['controls-notice', 'later&fresh&engines&pckeys&twin'],
      ['native-notice', 'later&fresh&engines=native&nativeno=no_mesh_shaders&twin'], ['down', NONE, `S.down = { what: 'SUSPECT NATIVE', done: 24e6, total: 61e6, native: true };`]];
    const LANGS = ['es', 'en', 'fr', 'pt', 'ru', 'de', 'ro', 'ar', 'it', 'tr', 'pl', 'zh', 'ja'];
    const measured = `(() => {
      const line = document.querySelector('.vs-place'), wrong = [];
      if (!line) return ['there is no line'];
      const box = (e) => e.getBoundingClientRect(), pane = box(document.getElementById('pane')), end = box(document.getElementById('play-slot')).top, flow = line.closest('.vs-flow');
      const text = line.querySelector('.vs-place-text') || line.firstChild, path = line.querySelector('bdi');
      for (const [name, e] of [['line', line], ['text', text], ['path', path], ['button', line.querySelector('.btn')]]) {
        if (!e) continue;
        const r = box(e), low = Math.min(end, pane.bottom, flow ? box(flow).bottom : end);
        if (!r.width || r.left < pane.left || r.right > pane.right || r.top < pane.top || r.bottom > low + .5) wrong.push(name + ' is out of sight: ends at ' + Math.round(r.bottom) + ', sight at ' + Math.round(low));
        else for (const y of [r.top + 3, r.bottom - 3]) for (const x of [r.left + 12, r.right - 12]) if (!line.contains(document.elementFromPoint(x, y))) wrong.push(name + ' is covered');
      }
      if (path && path.lastChild.scrollWidth > path.lastChild.clientWidth + 1) wrong.push('the end of the path is cut');
      if (path && text.firstChild.scrollWidth > text.firstChild.clientWidth + 1) wrong.push('the words are cut');
      if (!text.textContent.replace(/[\u2066-\u2069]/g, '').includes(S.boot.home)) wrong.push('the path is not said whole');
      // The card and what to play with keep their place; a notice may scroll.
      const rest = document.querySelector('.vs-flow');
      if (!rest.querySelector('.callout, .vs-notice') && rest.scrollHeight > rest.clientHeight + 1) wrong.push('what is over the line does not fit');
      return wrong;
    })()`;
    const names = [];
    for (const [state, query, before = ''] of STATES) for (const [w, h] of [[1601, 1001], [980, 620]]) {
      await t.size(w, h);
      await t.open(`${query}&lang=es&version=3.0.0`);
      await watch(t);
      const short = await t.run('S.boot.home');
      for (const lang of LANGS) for (const [length, path] of [['short', short], ['long', LONG]]) {
        const name = `place-${state}-${w}-${lang}-${length}`;
        for (const e of await t.run(`(async () => { ${before} S.boot.home = ${JSON.stringify(path)}; applyLanguage(${JSON.stringify(lang)}); await draw(); return ${measured}; })()`)) errors.push(`${name}: ${e}`);
        if (!want(name) || !['es', 'en', 'de', 'ru', 'ar'].includes(lang)) continue;
        await sleep(300);
        await t.shot(name);
        names.push(name);
      }
      await said(t, `place-${state}-${w}`);
    }
    await sheet(t, 'place', names, 4);
    if (errors.length) process.exitCode = 1;
  }
  // The Mods page: each state with both engines, and the ones with most words in five languages, small and at 200 %.
  if (SETS.includes('mods')) {
    const names = [];
    const give = `(dropped(['C:\\\\Downloads\\\\Trainer 1.5.zip']), true)`, end = `(document.querySelector('.g-scroll').scrollTop = 1e6, true)`;
    const all = [[1585, 992], [980, 620], [793, 496, 2]];
    const cut = `({ cut: [...document.querySelectorAll('#main *')].filter((e) => e.childElementCount === 0 && e.textContent.trim() && e.scrollWidth > e.clientWidth + 1 && getComputedStyle(e).display !== 'inline').map((e) => e.textContent), wide: document.querySelector('.g-scroll') ? document.querySelector('.g-scroll').scrollWidth - document.querySelector('.g-scroll').clientWidth : 0, focus: document.activeElement?.id || document.activeElement?.dataset.focus || document.activeElement?.tagName })`;
    const one = async (name, query, { page = 'mods', before = '', langs = ['es'], sizes = [all[0]] } = {}) => {
      for (const lang of langs) for (const size of sizes) {
        const file = `mods-${name}-${lang}${size === all[0] ? '' : `-${size[0]}${size[2] ? '@2' : ''}`}`;
        if (!want(file)) continue;
        await t.size(...size);
        await t.open(`lang=${lang}&version=3.0.0&drop=none&${query}`);
        await watch(t);
        await go(t, page, 900);
        for (const step of [before].flat().filter(Boolean)) { await t.run(step); await sleep(700); }
        await t.shot(file);
        names.push(file);
        const found = await t.run(cut);
        if (found.cut.length || found.wide > 0) console.log(`check ${file}: ${JSON.stringify(found)}`);
        await said(t, file);
      }
    };
    const five = ['es', 'en', 'de', 'ru', 'ar'];
    for (const [engine, query] of [['classic', CLASSIC], ['native', NATIVE]]) {
      await one(`${engine}-empty`, query, { langs: engine === 'classic' ? five : ['es'], sizes: all });
      await one(`${engine}-own`, `${query}&own`, { langs: engine === 'classic' ? five : ['es'], sizes: all });
      await one(`${engine}-own-end`, `${query}&own&elsewhere&also&oldmenu=on&mfg`, { before: end, langs: engine === 'classic' ? five : ['es'], sizes: all });
      await one(`${engine}-card`, `${query}&own&look=card`, { before: give, langs: engine === 'classic' ? five : ['es'], sizes: all });
      await one(`${engine}-bases`, `${query}&look=bases`, { before: give, langs: ['es', 'de', 'ar'], sizes: engine === 'classic' ? all : [all[0]] });
      await one(`${engine}-told`, `${NATIVE.replace('native', engine)}&before`, { page: 'play', langs: engine === 'native' ? five : ['es'], sizes: engine === 'native' ? all : [all[0]], before: engine === 'classic' ? `(S.boot.engines[0].version = '3.0.0', draw(), true)` : '' });
    }
    await one('added', `${CLASSIC}&own`, { before: give });
    await one('replaced', `${CLASSIC}&look=card`, { before: [give, `(document.querySelector('.mo-card .btn.primary').click(), true)`] });
    await one('adding', `${CLASSIC}&look=card&addslow`, { before: [give, `(document.querySelector('.mo-card .btn.primary').click(), true)`] });
    await one('loader', `${CLASSIC}&look=loader&oldmenu=on`, { before: give, langs: five });
    await one('oldmenu-off', `${CLASSIC}&oldmenu=off`, { before: end });
    await one('remove', `${CLASSIC}&own`, { before: `(document.querySelector('[aria-label="Quitar Trainer 1.4"]').click(), true)` });
    await one('over', CLASSIC, { before: `(say_['tauri://drag-enter']({}), true)` });
    await one('focus', `${CLASSIC}&own`, { before: `(document.querySelector('[data-focus="mod-1798335600"]').focus(), true)` });
    await one('running', `${CLASSIC}&own`, { before: `(S.boot.running = 'suspect', draw(), true)` });
    for (const code of ['missing', 'archive', 'several', 'inside', 'zip:invalid Zip archive', 'path:CON.asi', 'twice:Trainer.asi', 'link:Trainer.asi', 'many', 'big', 'none', 'luau', 'nvidia', 'not_dll:Trainer.asi', 'not_x64:Trainer.asi', 'taken:Trainer.asi', 'half:mods_write:Access is denied. (os error 5)', 'write:Access is denied. (os error 5)']) {
      await one(`error-${code.split(':')[0]}`, `${CLASSIC}&look=${encodeURIComponent(`mods_${code}`)}`, { before: give, langs: ['archive', 'nvidia', 'half'].includes(code.split(':')[0]) ? five : ['es'] });
    }
    await one('error-running', CLASSIC, { before: [`(S.boot.running = 'suspect', true)`, give] });
    await sheet(t, 'mods', names, 5);
  }
  // What is said of the engines and the cards they are for, and the longest words of Mods, with each engine in every language.
  if (SETS.includes('texts')) {
    const cut = `[...document.querySelectorAll('#main *')].filter((e) => e.childElementCount === 0 && e.textContent.trim() && e.scrollWidth > e.clientWidth + 1 && getComputedStyle(e).display !== 'inline').map((e) => e.textContent)`;
    const about = `(document.querySelector('.g-scroll').scrollTop = 1e6, true)`, give = `(dropped(['C:\\\\a.zip']), true)`;
    for (const [engine, query] of [['classic', CLASSIC], ['native', NATIVE]]) {
      for (const [name, page, more, before] of [['versions', 'versions', ''], ['about', 'settings', '', about], ['card', 'mods', '&own&look=card', give], ['mods', 'mods', '&own'], ['end', 'mods', '&own&also&oldmenu=on', about],
        ['bases', 'mods', '&look=bases', give], ...engine === 'classic' ? [['menu', 'mods', '&oldmenu=on', `(document.querySelector('[data-focus=old-menu]').click(), true)`]] : [],
        ['checks', 'play', '&amd&norebar&olddriver', `document.getElementById('vs-status').click()`]]) {
        const names = [];
        for (const lang of ['es', 'en', 'de', 'ru', 'ar', 'ja', 'fr', 'pt', 'it', 'pl', 'ro', 'tr', 'zh']) for (const size of [[1585, 992], [793, 496, 2]]) {
          const file = `texts-${engine}-${name}-${lang}${size[2] ? '@2' : ''}`;
          if (!want(file)) continue;
          await t.size(...size);
          await t.open(`lang=${lang}&version=3.0.0&drop=none&${query}${more}`);
          await watch(t);
          await go(t, page, 700);
          if (before) { await t.run(before); await sleep(700); }
          await t.shot(file);
          names.push(file);
          const found = await t.run(cut);
          if (found.length) console.log(`check ${file}: ${JSON.stringify(found)}`);
          await said(t, file);
        }
        await sheet(t, `texts-${engine}-${name}`, names, 4);
      }
    }
  }
  // VIrage on the benchmarks page, in each of its states. The runs are mock.js's own: synthetic.
  if (SETS.includes('virage')) {
    const names = [];
    const click = (focus) => `(document.querySelector('[data-focus="${focus}"]').click(), true)`;
    const pick = (row, at) => `(document.querySelectorAll('[data-focus="${row}"] button')[${at}].click(), true)`;
    const to = (sel) => `(document.querySelector('${sel}')?.scrollIntoView({ block: 'start' }), true)`;
    const engine = (p) => `(say_.engine(${JSON.stringify({ engine: 'classic', step: 0, part: 0, parts: 0, done: 0, total: 0, percent: null, rate: null, eta_s: null, message: '', ...p })}), true)`;
    const result = to('.m-list > section:nth-of-type(2)');
    const one = async (name, query, { before = [], lang = 'es', size = [1585, 992] } = {}) => {
      if (!want(name)) return;
      await t.size(...size);
      await t.open(`lang=${lang}&version=3.1.0&${query}`);
      await watch(t);
      await go(t, 'bench');
      for (const step of before) { await t.run(step); await sleep(600); }
      await t.shot(name);
      names.push(name);
      const wide = await t.run(`[...document.querySelectorAll('.g-scroll, .vg-table')].map((b) => b.scrollWidth - b.clientWidth)`);
      if (wide.some((w) => w > 0)) errors.push(`${name}: wider than its box by ${wide}`);
      await said(t, name);
    };
    // The table of the seven passes, whole, at 100 % and 125 % in the longest languages.
    for (const lang of ['es', 'de', 'ru']) {
      for (const [w, h, scale] of [[1585, 992, 1], [1268, 794, 1.25]]) {
        await one(`virage-table-${lang}-${scale * 100}`, `${CLASSIC}&virage=done`, { lang, size: [w, h, scale], before: [to('.vg-table')] });
      }
    }
    // With the keyboard alone: from the first key of the page, Tab reaches every report and the export, each in sight.
    if (want('virage-keys')) {
      await t.size(1268, 794, 1.25);
      await t.open(`lang=es&version=3.1.0&${CLASSIC}&virage=done`);
      await watch(t);
      await go(t, 'bench');
      await t.run(`(document.querySelector('[data-focus="vg-engine"] button').focus(), true)`);
      const reached = [];
      for (let i = 0; i < 60 && !reached.at(-1)?.export; i++) {
        for (const type of ['keyDown', 'keyUp']) await t.cdp('Input.dispatchKeyEvent', { type, key: 'Tab', code: 'Tab', windowsVirtualKeyCode: 9 });
        await sleep(150);
        reached.push(await t.run(`(() => { const e = document.activeElement, r = e.getBoundingClientRect(), box = e.closest('.g-scroll')?.getBoundingClientRect(); return { name: e.getAttribute('aria-label') || e.textContent.trim(), report: !!e.closest('.vg-table'), export: (e.dataset.focus || '').startsWith('vg-export'), seen: !box || (r.top >= box.top - 1 && r.bottom <= box.bottom + 1 && r.right <= box.right + 1) }; })()`));
        if (reached.at(-1).report && reached.filter((r) => r.report).length === 7) { await t.shot('virage-keys-last-report'); names.push('virage-keys-last-report'); }
      }
      await t.shot('virage-keys-export');
      names.push('virage-keys-export');
      const reports = reached.filter((r) => r.report).length, hidden = reached.filter((r) => !r.seen).map((r) => r.name);
      console.log(`check virage-keys: ${reports} reports and ${reached.at(-1)?.export ? 'the export' : 'NOT the export'} reached in ${reached.length} presses, out of sight: ${hidden.length ? hidden.join(' | ') : 'none'}`);
      if (reports !== 7 || !reached.at(-1)?.export || hidden.length) errors.push('virage-keys: see the check above');
      await said(t, 'virage-keys');
    }
    await one('virage-01-start-classic', CLASSIC);
    await one('virage-02-start-native', NATIVE);
    await one('virage-03-series-x-portwatch', NATIVE, { before: [pick('vg-console', 1), pick('vg-kind', 2)] });
    await one('virage-04-start-foot', NATIVE, { before: [to('.vg-credit')] });
    const start = [pick('vg-kind', 2), click('vg-go')];
    await one('virage-05-getting-package', CLASSIC, { before: [...start, engine({ state: 'preparing', stage: 'virage_package', done: 1_400_000, total: 3_527_629 })] });
    await one('virage-06-engine-preparing', CLASSIC, { before: [...start, engine({ state: 'preparing', stage: 'making', done: 180, total: 400 })] });
    await one('virage-07-pass-3-of-7', `${CLASSIC}&pass=3`, { before: [...start, engine({ state: 'running' }), 'new Promise((r) => setTimeout(r, 1800))'] });
    await one('virage-08-done', `${CLASSIC}&virage=done`, { before: [result] });
    await one('virage-09-done-settings', `${CLASSIC}&virage=done`, { before: [to('.vg-exported, .m-list > section:nth-of-type(2) .m-keys')] });
    await one('virage-10-not-validated', `${CLASSIC}&virage=invalid`, { before: [result] });
    await one('virage-11-cut', `${CLASSIC}&virage=cut`, { before: [result] });
    await one('virage-12-export-incomplete-ask', `${CLASSIC}&virage=cut`, { before: [click('vg-export-cut')] });
    await one('virage-13-exported', `${CLASSIC}&virage=done`, { before: [click('vg-export-good'), to('#vg-exported')] });
    let n = 14;
    const codes = ['virage:not_loaded', 'virage:crash:0xC0000005', 'virage:hash', 'virage:download:offline', 'virage:refused:a mod folder is on', 'virage:setup_failed', 'virage:run_invalid', 'virage:other_module', 'virage:module_missing', 'cancelled',
      // What the start of either engine answers with.
      'virage:no_upscaler', 'native:gpu:no_mesh_shaders', 'native:start_failed:The device was removed (0x887A0005)', 'native:ended_early', 'native:no_engine', 'native:no_game', 'no_engine', 'no_game'];
    for (const code of codes) {
      const name = code.split(' ')[0].replace(/:(0x\w+)$/, '').replace(/[^\w]+/g, '-');
      await one(`virage-${n}-error-${name}`, `${CLASSIC}&virage=error&code=${encodeURIComponent(code)}`, { before: [result] });
      // The toast of the same failure, as the end of the run says it.
      await one(`virage-${n++}-toast-${name}`, `${CLASSIC}&virage=done`, { before: [start[1], engine({ state: 'failed', message: code })] });
    }
    await one('virage-24-older-runs', `${CLASSIC}&virage=many`, { before: [`(document.querySelector('.vg-older').open = true, true)`, to('.vg-older')] });
    await one('virage-25-comparator-below', `${CLASSIC}&virage=done`, { before: [to('.vg-older, .m-list > .note')] });
    for (const lang of ['en', 'de', 'ru', 'ar', 'ja']) {
      await one(`virage-lang-${lang}-start`, NATIVE, { lang });
      await one(`virage-lang-${lang}-result`, `${CLASSIC}&virage=invalid`, { lang, before: [result] });
    }
    for (const [w, h, scale] of [[980, 620, 1], [793, 496, 2]]) {
      await one(`virage-size-${w}-start`, NATIVE, { size: [w, h, scale] });
      await one(`virage-size-${w}-result`, `${CLASSIC}&virage=done`, { size: [w, h, scale], before: [result] });
    }
    await sheet(t, 'virage', names, 5);
  }
  // The opening, as it goes.
  if (SETS.includes('intro')) {
    const names = [];
    await t.size(1585, 992);
    await t.open(`lang=es&${NATIVE}&version=3.0.0&intro`, { ready: false });
    const from = Date.now();
    for (const ms of [250, 600, 900, 1200, 1500, 1800, 2200, 3000]) {
      await sleep(Math.max(0, ms - (Date.now() - from)));
      const name = `intro-${String(ms).padStart(4, '0')}`;
      await t.shot(name);
      names.push(name);
    }
    await sheet(t, 'intro', names, 4);
  }
  // The way into the game, with the engine's messages said by hand as the program sends them.
  if (SETS.includes('play')) {
    const names = [];
    await t.size(1585, 992);
    const say = (p) => t.run(`(say_.engine(${JSON.stringify({ engine: 'native', step: 0, part: 0, parts: 0, done: 0, total: 0, percent: null, rate: null, eta_s: null, message: '', ...p })}), true)`);
    const step = async (name, wait) => { await sleep(wait); await t.shot(name); names.push(name); };
    await t.open(`lang=es&${NATIVE}&version=3.0.0`);
    await watch(t);
    await say({ state: 'preparing', stage: 'native_files' });
    await step('play-1-files', 1300);
    await say({ state: 'preparing', stage: 'native_programs', part: 1, parts: 2, percent: 42 });
    await step('play-2-programs', 900);
    await say({ state: 'preparing', stage: 'native_pipelines', part: 2, parts: 2, done: 412, total: 1610, percent: 25.6, rate: 3.4, eta_s: 352 });
    await step('play-3-pipelines', 900);
    await say({ state: 'preparing', stage: 'native_pipelines', part: 2, parts: 2, done: 1540, total: 1610, percent: 95.7, rate: 3.6, eta_s: 19 });
    await step('play-4-almost', 900);
    await say({ state: 'running' });
    await step('play-5-running-0300', 300);
    await step('play-5-running-1000', 700);
    await step('play-5-running-3000', 2000);
    names.push('| frozen: ' + JSON.stringify(await t.run(`(() => { const a = window.__raf, f = SuspectStage.info().scene.frames; return new Promise((r) => setTimeout(() => r({ rafIn2s: window.__raf - a, framesIn2s: SuspectStage.info().scene.frames - f, suspended: document.documentElement.classList.contains('is-suspended'), blurs: [...document.querySelectorAll('.glass')].filter((e) => getComputedStyle(e).backdropFilter !== 'none').length }), 2000)); })()`)));
    await say({ state: 'ended', message: 'clean' });
    await step('play-6-ended', 1500);
    await say({ state: 'preparing', stage: 'native_files' });
    await step('fail-1-files', 1300);
    await say({ state: 'failed', message: 'native:start_failed:The device was removed (0x887A0005)' });
    await step('fail-2-0300', 300);
    await step('fail-3-2000', 1700);
    await said(t, 'play');
    console.log(names.filter((n) => n.startsWith('|')).join('\n'));
    await sheet(t, 'play', names.filter((n) => !n.startsWith('|')), 4);
  }
  // At rest: the frames the scene draws and the page asks for in five seconds, and the GPU's work meanwhile.
  if (SETS.includes('measure')) {
    await t.size(1585, 992);
    await t.open(`lang=es&${NATIVE}&version=3.0.0`);
    const { processInfo } = await send('SystemInfo.getProcessInfo');
    const gpu = processInfo.find((p) => p.type === 'GPU')?.id;
    const usage = (seconds) => { try { return execFileSync('powershell', ['-NoProfile', '-Command', `$s=(Get-Counter '\\GPU Engine(pid_${gpu}_*engtype_3D)\\Utilization Percentage' -SampleInterval 1 -MaxSamples ${seconds} -ErrorAction Stop).CounterSamples; [math]::Round(($s | Measure-Object CookedValue -Sum).Sum / ${seconds}, 2)`], { encoding: 'utf8' }).trim(); } catch { return 'n/a'; } };
    const rest = async (label) => {
      await sleep(1500);
      const before = await t.run('({ raf: window.__raf, frames: SuspectStage.info().scene.frames, t: performance.now() })');
      const gpuUse = usage(5);
      const after = await t.run('({ raf: window.__raf, frames: SuspectStage.info().scene.frames, t: performance.now(), info: SuspectStage.info() })');
      const s = (after.t - before.t) / 1000;
      console.log(`measure ${label}: scene ${(after.frames - before.frames) / s | 0} fps (${after.frames - before.frames} frames in ${s.toFixed(1)} s), rAF asked ${((after.raf - before.raf) / s).toFixed(1)}/s, GPU 3D ${gpuUse} %, canvas ${after.info.scene.width}x${after.info.scene.height}, suspended ${after.info.game || !after.info.visible}`);
    };
    await go(t, 'play');
    await rest('home, focused');
    await go(t, 'display');
    await rest('graphics, focused');
    await t.cdp('Emulation.setFocusEmulationEnabled', { enabled: false });
    await t.run('(dispatchEvent(new Event("blur")), true)');
    await rest('graphics, without focus');
    await t.run(`(say_.engine({ state: 'running', engine: 'native' }), true)`);
    await rest('game running (suspended)');
    await t.cdp('Emulation.setFocusEmulationEnabled', { enabled: true });
    await t.open(`lang=es&${NATIVE}&version=3.0.0`);
    await t.run('(SuspectStage.windowState({ visible: false, focused: false }), true)');
    await rest('window hidden (event window)');
    console.log('hidden: ' + JSON.stringify(await t.run(`({ suspended: document.documentElement.classList.contains('is-suspended'), blurs: [...document.querySelectorAll('.glass')].filter((e) => getComputedStyle(e).backdropFilter !== 'none').length, animations: document.getAnimations().filter((a) => a.playState === 'running').length })`)));
    await t.run('(SuspectStage.windowState({ visible: true, focused: true }), true)');
    await rest('window back');
    console.log('back: ' + JSON.stringify(await t.run(`({ suspended: document.documentElement.classList.contains('is-suspended'), blurs: [...document.querySelectorAll('.glass')].filter((e) => getComputedStyle(e).backdropFilter !== 'none').length })`)));
  }
  // What is blurred on screen in each state (the design allows three surfaces at rest), and what the page reports.
  if (SETS.includes('probe')) {
    await t.size(1585, 992);
    await t.open(`lang=es&${CLASSIC}&version=3.0.0`);
    await watch(t);
    const blurred = `[...document.querySelectorAll('*')].filter((e) => e.getClientRects().length && getComputedStyle(e).backdropFilter !== 'none').map((e) => e.id || e.className).join(' | ')`;
    console.log('probe home: ' + await t.run(blurred));
    await t.run(`(document.querySelector('.vs-menu').click(), true)`); await sleep(500);
    console.log('probe more: ' + await t.run(blurred));
    await go(t, 'display');
    console.log('probe graphics: ' + await t.run(blurred));
    await t.run(`(document.querySelector('#main .sel').click(), true)`); await sleep(500);
    console.log('probe select: ' + await t.run(blurred) + ' :: ' + await t.run(`JSON.stringify({ role: document.querySelector('.sel-list')?.getAttribute('role'), options: document.querySelectorAll('.sel-opt[role=option]').length, active: document.querySelector('#main .sel').getAttribute('aria-activedescendant'), expanded: document.querySelector('#main .sel').getAttribute('aria-expanded'), focus: document.activeElement?.className })`));
    const key = (k) => t.cdp('Input.dispatchKeyEvent', { type: 'keyDown', key: k, code: k, windowsVirtualKeyCode: { ArrowDown: 40, Enter: 13, Escape: 27 }[k] }).then(() => t.cdp('Input.dispatchKeyEvent', { type: 'keyUp', key: k, code: k }));
    const before = await t.run(`document.querySelector('#main select').value`);
    await key('ArrowDown'); await key('Enter'); await sleep(500);
    console.log('probe keys: ' + await t.run(`JSON.stringify({ before: ${JSON.stringify(before)}, after: document.querySelector('#main select').value, open: !!document.querySelector('.sel-pop'), focus: document.activeElement?.className, draft: !!S.draft, apply: [...document.querySelectorAll('.g-foot button')].map((b) => b.disabled) })`));
    console.log('probe info: ' + await t.run('JSON.stringify(SuspectStage.info())'));
    console.log('probe fonts: ' + await t.run(`JSON.stringify({ loaded: [...document.fonts].filter((f) => f.status === 'loaded').map((f) => f.family + ' ' + f.weight), csp: (window.__csp || []).length, scale: getComputedStyle(document.documentElement).getPropertyValue('--s'), dir: document.documentElement.dir })`));
    await said(t, 'probe');
  }
} finally {
  await t.close().catch(() => {});
  ws.close();
}
console.log(`${taken.length} pictures in ${OUT}`);
if (errors.length) console.log(`errors:\n${errors.join('\n')}`);
process.exit();
