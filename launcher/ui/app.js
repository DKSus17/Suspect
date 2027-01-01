// SPDX-License-Identifier: GPL-3.0-or-later
// The window. Plain DOM: text always goes in as text, never as markup.
'use strict';
const T = window.__TAURI__;
const win = T.window.getCurrentWindow();
const $ = (id) => document.getElementById(id);

// ---- words ----

// Windows' language until the settings are read.
const languageNames = {
  en: 'English', es: 'Español', fr: 'Français', pt: 'Português (Brasil)', ru: 'Русский',
  de: 'Deutsch', ro: 'Română', ar: 'العربية', it: 'Italiano', tr: 'Türkçe',
  pl: 'Polski', zh: '简体中文', ja: '日本語',
};
let lang;
function applyLanguage(locale) {
  const code = String(locale || '').toLowerCase().split(/[-_]/)[0];
  lang = Object.hasOwn(languageNames, code) ? code : 'en';
  document.documentElement.lang = lang === 'zh' ? 'zh-Hans' : lang === 'pt' ? 'pt-BR' : lang;
  document.documentElement.dir = lang === 'ar' ? 'rtl' : 'ltr';
}
applyLanguage(navigator.language);
const S = { page: 'play', boot: null, engines: null, checks: [], engine: { state: 'idle' }, down: null, update: null, updateError: '', picked: new Set() };

function say(key, ...args) {
  const pair = TEXT[key];
  if (!pair) return key;
  // A number and its unit stay in one line.
  return (window.SUSPECT_LOCALES?.[lang]?.[key] || pair[lang === 'es' ? 1 : 0]).replace(/\{(\d)\}/g, (_, i) => args[i] ?? '').replace(/(\d) (?=(?:[KMG]B|FPS|ms|Hz)\b)/g, '$1\u00a0');
}
const has = (key) => key in TEXT;
const locale = () => (lang === 'en' ? 'en-GB' : document.documentElement.lang);
const num = (v, digits = 0) => (v == null ? '-' : Number(v).toLocaleString(locale(), { minimumFractionDigits: digits, maximumFractionDigits: digits }));
/** Hundredths as the language writes them: "85%", "85 %". */
const percent = (v, digits = 0) => (v == null ? '-' : (Number(v) / 100).toLocaleString(locale(), { style: 'percent', minimumFractionDigits: digits, maximumFractionDigits: digits }));
const gb = (mb) => num(mb / 1024, mb % 1024 && mb < 102400 ? 1 : 0);
const bytes = (n) => (n == null ? '-' : n >= 1 << 30 ? `${num(n / 2 ** 30, 1)} GB` : n >= 1 << 20 ? `${num(n / 2 ** 20)} MB` : `${num(n / 1024)} KB`);
const when = (s) => (s ? new Date(s * 1000).toLocaleString(locale(), { dateStyle: 'medium', timeStyle: 'short' }) : '-');
/** The same in less room: the year only when it is another. */
function whenShort(s) {
  if (!s) return '-';
  const day = new Date(s * 1000);
  return day.toLocaleString(locale(), { day: 'numeric', month: 'short', hour: '2-digit', minute: '2-digit', ...(day.getFullYear() !== new Date().getFullYear() && { year: 'numeric' }) });
}
const words = (o) => (o && (o[lang] || o.en)) || '';
const value = (v) => (has(`v_${v}`) ? say(`v_${v}`) : v);

/** Why something could not be done, as the program tells it: each line is one of its codes, or Windows' own words, which stay as they are. */
const whyFailed = (why) => why.split('\n').map((line) => (line && has(`e_${line.split(':')[0]}`) ? errorText(line) : line)).join(' ');
function errorText(e) {
  const text = String(e?.message ?? e);
  const virage = /^virage:(\w+)(?::([\s\S]*))?$/.exec(text);
  if (virage && has(`e_virage_${virage[1]}`)) {
    const [, code, detail = ''] = virage;
    // Why its download failed is one of our own codes ("offline"): said in words too, inside the brackets of the other.
    return say(`e_virage_${code}`, code === 'download' && has(`e_${detail.split(':')[0]}`) ? errorText(detail).replace(/[.\u3002]$/, '') : detail);
  }
  const native = nativeFailure(text);
  if (native) return [native.text, native.detail].filter(Boolean).join(' ');
  const at = text.indexOf(':');
  const code = at > 0 ? text.slice(0, at) : text;
  // Why the launcher did not open in the other data folder goes inside the brackets of that text.
  if (text.startsWith('home_restart:')) return say('e_home_restart', whyFailed(text.slice(at + 1)).replace(/[.\u3002]$/, ''));
  // What is wrong with the data folder: the folder is said as it is.
  if (/^home_/.test(code) && has(`e_${code}`)) return say(`e_${code}`, text.slice(at + 1));
  // An option is said by its name, not by its key.
  const detail = code === 'mods_half' ? errorText : /^(saves|backup|launcher)_/.test(code) ? whyFailed : nameOf;
  return has(`e_${code}`) && code ? say(`e_${code}`, at > 0 ? detail(text.slice(at + 1)) : '') : say('e_', text);
}

// ---- DOM ----

const AMOUNT = /\d[\d.,]*[ \u00a0]?(?:(?:[KMG]B(?:\/s)?|MT\/s|FPS|ms|Hz|G)(?![A-Za-z])|%)/g;
/** Arabic is read from right to left: in it, what is in our alphabet, an amount with its unit, a file's ending (.dll)
 * and each of the parts between dots keep their own direction. */
function own(text) {
  if (document.documentElement.dir !== 'rtl') return text;
  if (!/[\u0600-\u06ff]/.test(text)) return /[A-Za-z0-9]/.test(text) ? `\u2066${text}\u2069` : text;
  const parts = text.replace(' \u2192 ', ' \u2190 ').replace(AMOUNT, '\u2066$&\u2069').replace(/(?<!\w)\.[a-z]\w*/g, '\u2066$&\u2069').split(' \u00b7 ');
  return parts.length > 1 ? parts.map((p) => `\u2068${p}\u2069`).join(' \u00b7 ') : parts[0];
}

function h(tag, attrs, ...children) {
  const el = document.createElement(tag);
  for (const [k, v] of Object.entries(attrs || {})) {
    if (v == null || v === false) continue;
    if (k.startsWith('on')) el.addEventListener(k.slice(2), v);
    else if (k === 'class') el.className = v;
    else if (k === 'value' || k === 'checked' || k === 'disabled') el[k] = v;
    else el.setAttribute(k, v === true ? '' : v);
  }
  el.append(...children.flat(3).filter((c) => c != null && c !== false).map((c) => (typeof c === 'string' && tag !== 'pre' ? own(c) : c)));
  return el;
}

const ICONS = {
  play: 'M6 4.2q0-1.8 1.5-.9l13 7.8q1.5.9 0 1.8l-13 7.8Q6 21.6 6 19.8Z', home: 'M3 10.1 11 3a1.5 1.5 0 0 1 2 0l8 7.1V20a1 1 0 0 1-1 1h-5v-6a1 1 0 0 0-1-1h-4a1 1 0 0 0-1 1v6H4a1 1 0 0 1-1-1z',
  monitor: 'M3 4h18q1 0 1 1v12q0 1-1 1H3q-1 0-1-1V5q0-1 1-1ZM12 18v3m-5 0h10', gauge: 'M5 20a10 10 0 1 1 14 0m-6-8 3.8-4.8M13.3 13a1.4 1.4 0 1 1-2.8 0 1.4 1.4 0 0 1 2.8 0Z', cube: 'M12 1.8 21.3 7v10L12 22.2 2.7 17V7ZM3 7.2l9 5.2 9-5.2m-9 5.2v9.4',
  gear: 'M14 2l.7 2.3 1.8.8 2.2-1.2 2.4 2.8-1.2 2 .7 1.8L23 11v3l-2.5.8-.8 1.8 1.1 2.1-2.5 2.3-2.1-1.2-1.9.7-.7 2h-3.4l-.6-2-2-.8-2 1.1-2.5-2.4 1.1-2.1-.7-1.8L1 14v-3l2.4-.7.8-1.9-1.1-2L5.5 4l2.2 1 1.7-.7L10 2ZM15.6 12.2a3.6 3.6 0 1 1-7.2 0 3.6 3.6 0 0 1 7.2 0Z',
  gpu: 'M2.5 6h19v12h-19zM4 18v2M1 9h1m-1 6h1m17.400-3a4 4 0 1 1-8 0 4 4 0 0 1 8 0ZM15.400 8v4l3.600 1.600m-3.600-1.600L12 14', next: 'M8 4 16 12 8 20', ne: 'M5 19 19 5M6 5h13v13', more: 'M5 10.300a1.700 1.700 0 1 0 0 3.400 1.700 1.700 0 0 0 0-3.400zm7 0a1.700 1.700 0 1 0 0 3.400 1.700 1.700 0 0 0 0-3.400zm7 0a1.700 1.700 0 1 0 0 3.400 1.700 1.700 0 0 0 0-3.400z',
  graphics: 'M3 5h18v11H3zM9 20h6M12 16v4', nvidia: 'M7 7h10v10H7zM10 3v4M14 3v4M10 17v4M14 17v4M3 10h4M3 14h4M17 10h4M17 14h4',
  performance: 'M4 17a8 8 0 1 1 16 0M12 17l4-6', mods: 'M4 4h7v7H4zM4 13h7v7H4zM13 13h7v7h-7zM16.5 4v7M13 7.5h7', bench: 'M5 20V10M12 20V4M19 20v-7', saves: 'M5 4h11l3 3v13H5zM8 4v5h7V4M8 20v-6h8v6',
  storage: 'M4 6c0-1.7 3.6-3 8-3s8 1.3 8 3-3.6 3-8 3-8-1.3-8-3zM4 6v12c0 1.7 3.6 3 8 3s8-1.3 8-3V6M4 12c0 1.7 3.6 3 8 3s8-1.3 8-3', versions: 'M12 3l9 5-9 5-9-5zM3 12l9 5 9-5M3 16l9 5 9-5',
  diag: 'M3 12h4l3-8 4 16 3-8h4', news: 'M4 5h13v14H6a2 2 0 0 1-2-2zM17 9h3v8a2 2 0 0 1-2 2M7 9h7M7 13h7M7 16h4', settings: 'M4 7h10M18 7h2M4 17h2M10 17h10M14 7a2 2 0 1 0 4 0 2 2 0 1 0-4 0M6 17a2 2 0 1 0 4 0 2 2 0 1 0-4 0',
  community: 'M4 5h16v11H11l-5 4v-4H4zM9 10.5h.01M12 10.5h.01M15 10.5h.01',
  display: 'M3 4h18v12H3zM8 20h8M12 16v4M7 8h4M7 11h7', controls: 'M7 8h10a5 5 0 0 1 5 5c0 3-1 5-3 5s-2.5-3-4-3H9c-1.500 0-2 3-4 3s-3-2-3-5a5 5 0 0 1 5-5zM7 11v3M5.500 12.500h3M16 11.500h.01M18 13.500h.01', overlay: 'M3 5h18v14H3zM6 8h6v4H6zM15 16v-3M17.500 16v-6M12.500 16v-1',
  options: 'M4 6h16M4 12h16M4 18h16M8 4v4M15 10v4M10 16v4', presets: 'M6 3h12v18l-6-4-6 4zM9 8h6M9 11h6', achievements: 'M8 4h8v5a4 4 0 0 1-8 0zM8 5H4v2a4 4 0 0 0 4 4M16 5h4v2a4 4 0 0 1-4 4M12 13v4M8 20h8M9 20l1-3h4l1 3', pc: 'M4 4h10v16H4zM7 8h4M7 11h4M9 16.500h.01M17 8h4v9h-4M17 20h4', ok: 'M4 12.5l5 5L20 6.5', info: 'M12 11v6M12 7h.01M3 12a9 9 0 1 0 18 0 9 9 0 1 0-18 0', warn: 'M12 4l9 16H3zM12 10v5M12 17.5h.01', block: 'M3 12a9 9 0 1 0 18 0 9 9 0 1 0-18 0M8 8l8 8M16 8l-8 8', no: 'M6 12h12',
};
function icon(name) {
  const NS = 'http://www.w3.org/2000/svg';
  const svg = document.createElementNS(NS, 'svg');
  svg.setAttribute('viewBox', '0 0 24 24');
  svg.setAttribute('aria-hidden', 'true');
  const path = document.createElementNS(NS, 'path');
  path.setAttribute('d', ICONS[name]);
  svg.append(path);
  return svg;
}

const btn = (text, onclick, cls = '', more = {}) => h('button', { type: 'button', class: `btn ${cls}`, onclick, ...more }, text);
const panel = (title, sub, ...rest) => h('section', { class: 'panel' }, title && h('h2', null, title), sub && h('p', { class: 'sub' }, sub), rest);
const head = (key, ...actions) => h('div', { class: 'head' }, h('div', null, h('h1', null, say(`nav_${key}`)), has(`${key}_sub`) && h('p', null, say(`${key}_sub`))), actions.length ? h('div', { class: 'row-flex' }, actions) : null);

/** One in sight, the newest (shell.css). An error under it keeps its whole time for when it comes back. */
let toastTimer = 0;
function toast(text, bad, ms = bad ? 9000 : 3200) {
  const el = h('div', { class: `toast glass is-over is-small ${bad ? 'bad' : ''}`, role: bad ? 'alert' : null }, text);
  for (const old of [...$('toasts').children]) if (!old.classList.contains('bad') || old.textContent === el.textContent) old.remove();
  el.ms = ms;
  $('toasts').append(el);
  nextToast();
}
function nextToast() {
  clearTimeout(toastTimer);
  const el = $('toasts').lastElementChild;
  if (el) toastTimer = setTimeout(() => { el.remove(); nextToast(); }, el.ms);
}

/** A question in the window's own dialog, with `body` under it. Resolves to true/false, or with `input` to the text/null, of `max` letters. */
function dialog(text, { input, body, max = 48, yes = say('ok'), no = say('cancel'), danger } = {}) {
  return new Promise((resolve) => {
    const before = document.activeElement;
    const field = input != null ? h('input', { type: 'text', value: input, maxlength: max, 'aria-label': text }) : null;
    const end = (answer) => {
      $('modal').hidden = true;
      $('modal').replaceChildren();
      document.removeEventListener('keydown', keys);
      // What is under the dialog takes the keyboard again once stage.js has seen it closed.
      Promise.resolve().then(() => before?.focus?.());
      resolve(answer);
    };
    const go = () => end(field ? field.value.trim() : true);
    const stop = () => end(field ? null : false);
    const keys = (e) => {
      if (e.key === 'Escape') stop();
      if (e.key === 'Enter' && field) go();
    };
    const first = btn(no, stop, 'quiet');
    $('modal').replaceChildren(h('div', { class: `dialog glass is-over${text.length > 64 ? ' long' : ''}`, role: 'dialog', 'aria-modal': 'true', 'aria-label': text }, h('p', null, text), body, field, h('div', { class: 'row-flex dialog-foot' }, first, btn(yes, go, danger ? 'danger' : 'primary'))));
    $('modal').hidden = false;
    document.addEventListener('keydown', keys);
    (field || first).focus();
  });
}
async function ask(text, options) {
  return dialog(text, options);
}

const call = (name, args) => T.core.invoke(name, args);
/** Runs a command; its error is shown. Undefined when it failed. */
async function attempt(name, args) {
  try {
    return (await call(name, args)) ?? null;
  } catch (e) {
    toast(errorText(e), true);
    return undefined;
  }
}

// ---- state ----

const cfg = () => S.boot.config;

/** The two engines of 3.0.0. Their names are their own in every language. */
const ENGINES = { native: 'SUSPECT NATIVE', classic: 'SUSPECT CLASSIC' };
const ENGINE_SHORT = { native: 'Native', classic: 'Classic' };
/** Both as the program has them; null from a program that has one alone, and the window is then as it was. */
async function readEngines() {
  try {
    const e = await call('get_engines');
    return e?.native && e.classic && e.active in ENGINES ? e : null;
  } catch {
    return null;
  }
}
const nativeOn = () => S.engines?.active === 'native';
/** The card the engine in use draws with: Classic's is NVIDIA's alone, SUSPECT NATIVE's of any maker. */
/** SUSPECT NATIVE, in use, is of version `since` or later; what is tried before a release counts as that release. */
const nativeSince = (since) => nativeOn() && versionAtLeast(String(S.engines.native.version).replace(/^v/, '').split('-')[0], since);
const engineCard = () => (nativeOn() && S.boot.pc?.native_card) || S.boot.pc?.card;
/** The program's code for why an engine cannot be used on this PC; '' when it can. */
function engineBar(which) {
  const info = S.engines[which];
  // The card's answer comes first: one that is not installed and could not run is not offered to be installed.
  if (info.gpu && info.gpu !== 'ok') return info.gpu;
  return info.verdict !== 'ok' ? info.verdict : info.installed ? '' : 'no_engine';
}
/** What the program has of SUSPECT NATIVE to fetch for a card that runs it: 'install', 'update', or '' for nothing. */
/** SUSPECT CLASSIC cannot run on this PC's card: it is neither offered nor fetched. */
const classicBarred = () => !!S.engines && !['', 'no_engine'].includes(engineBar('classic'));
function nativeOffer() {
  const n = S.engines?.native;
  return n?.offered && n.gpu === 'ok' ? (n.installed ? 'update' : 'install') : '';
}
const whyText = (code) => (has(`eng_why_${code}`) ? say(`eng_why_${code}`) : say('eng_why_', code));
/** A start of SUSPECT NATIVE that failed, `native:<code>[:<the engine's own words>]`: what to say, those words, and the code. Null for any other failure. */
function nativeFailure(message) {
  const m = /^native:(\w+)(?::([\s\S]*))?$/.exec(String(message ?? ''));
  if (!m) return null;
  const [, code, detail = ''] = m;
  if (code === 'gpu') {
    const [verdict, ...rest] = detail.split(':');
    return { text: whyText(verdict), detail: rest.join(':') };
  }
  // (Both of its reasons for want of room end so: `no_room` and `can` of its `apps/suspect/src/native`. A start goes on without its pipelines, and says so: that is not what ended it.)
  if ((code === 'prepare_failed' ? / on the disk of [\s\S]* are free\b/ : /making its files takes [\s\S]* are free\b/).test(detail)) return { text: say(code === 'prepare_failed' ? 'native_room' : 'eng_fail_no_room'), detail, code: 'no_room' };
  // Windows' errors 225 and 226 (a virus was found, and the file deleted), with the whole path: the program Native made here, not Native's own.
  if (/[\\/]suspect-native\.exe: [\s\S]*\(os error 22[56]\)/.test(detail)) return { text: say('eng_fail_blocked'), detail, code: 'blocked' };
  return { text: code === 'no_engine' ? whyText(code) : code === 'no_game' ? say('play_no_game') : has(`eng_fail_${code}`) ? say(`eng_fail_${code}`) : say('eng_fail_', code), detail, code };
}
/** The start says no more than that it failed. */
const NATIVE_UNKNOWN = ['start_failed', 'ended_early'];

/** The engine's own words, in its language, are kept folded under ours. */
const folded = (detail) => detail && h('details', { class: 'fold' }, h('summary', null, say('detail')), h('bdi', { class: 'note', dir: 'ltr' }, detail));

async function reload(again = false) {
  const b = await attempt('boot', { again });
  if (b) S.boot = b;
  if (b) S.engines = await readEngines();
  if (b) window.SuspectStage?.apply(b);
  S.view = null;
  applyLanguage(b?.config.lang || S.boot?.windows_lang || 'en');
  return b;
}
async function refreshChecks() {
  S.checks = (await attempt('get_checks')) || [];
}
async function save(change) {
  change(cfg());
  const kept = await attempt('save_config', { config: cfg() });
  if (kept) S.boot.config = kept;
  window.SuspectStage?.apply(S.boot);
}
/** Saves and draws again what depends on it. */
async function saveAndReload(change) {
  await save(change);
  await reload();
  draw();
}

// ---- the options ----

/** Whether these words, as buttons side by side (21 px, 40 px of padding each), take no more than `room` px of the design. */
const sideBySide = (texts, room) => texts.reduce((w, t) => w + 40 + [...String(t)].reduce((n, c) => n + (c.codePointAt(0) > 0x2e7f ? 22 : 12), 0), 10) <= room;
/** `withDefault` null: no "as in the game" entry. */
function choice(current, values, label, onpick, withDefault = say('as_game')) {
  const all = [...(withDefault === null ? [] : [['', withDefault]]), ...values.map((v) => [v, label(v)])];
  // Side by side only while they fit in one line of the row (60 % of it); otherwise a list.
  if (all.length <= 5 && sideBySide(all.map(([, text]) => text), 560)) {
    const seg = h('div', { class: 'seg', role: 'group' });
    seg.append(...all.map(([v, text]) => h('button', {
      type: 'button', class: v === '' ? 'def' : '', 'aria-pressed': String(v === (current || '')),
      onclick: (e) => {
        for (const b of seg.children) b.setAttribute('aria-pressed', String(b === e.currentTarget));
        onpick(v);
      },
    }, text)));
    return seg;
  }
  return h('select', { onchange: (e) => onpick(e.target.value) }, all.map(([v, text]) => h('option', { value: v, selected: v === (current || '') }, text)));
}

function optionRow(name, hint, control, isSet) {
  const label = h('div', null, h('div', { class: 'name' }, name), hint && h('div', { class: 'hint' }, hint));
  control.setAttribute('aria-label', name);
  return h('div', { class: `opt ${isSet ? 'set' : ''}` }, label, control);
}

/** What a frame generation count gives on this card ('': what it says), as `options::generation` puts it. */
function generatorChoice() {
  return cfg().options.frame_generator || S.boot.in_game.values.frame_generator || 'auto';
}
function betaValues(key, values, runtime) {
  if (key === 'upscaler_mode' && !supportsPro()) return values.filter(v=>v!=='70%');
  if (key === 'upscaler' || key === 'frame_generator') {
    const intel = key === 'upscaler' ? runtime.xess_sr : runtime.xess_fg;
    return values.filter(v => (v !== 'xess' || intel) && (v !== 'fsr' || runtime.fsr_runtime));
  }
  return values;
}
const fgNote = (v) => ['xess', 'fsr'].includes(generatorChoice()) ?
  (['off', '2x'].includes(v) ? '' : 'stays_2x') : S.boot.options.find((o) => o.key === 'frame_generation')?.notes?.[v] || '';

/** A value as shown; an output size with its shape ("3440x1440 · 21:9"), a frame generation count with what it gives. */
function optionValue(key) {
  return (v) => {
    if (key === 'frame_generator' && v === 'dlss') return 'DLSS Streamline';
    if (key === 'frame_generator' && v === 'fsr') return 'AMD FSR';
    if (v === 'default') return say('v_default');
    if (key === 'resolution' && S.boot.screen.sizes[v]) return `${v} · ${S.boot.screen.sizes[v]}`;
    if (key === 'frame_generation' && fgNote(v)) return `${value(v)} · ${say(`fgn_${fgNote(v)}`)}`;
    return value(v);
  };
}

/** What generates the frames on this card, and up to what count. */
function fgHint() {
  if (generatorChoice() === 'xess') return say('fg_xess');
  if (generatorChoice() === 'fsr') return say('fg_fsr_selected');
  const b = S.boot;
  const f = b.pc.features;
  if (f.frame_generation >= 6) return say('fg_rtx50');
  if (f.frame_generation_why === 'hags') return say('fg_hags');
  if (b.mfg_unlocker?.there) return [f.frame_generation >= 2 && say('fg_rtx40_own'), say('fg_unlocked')].filter(Boolean).join(' ');
  return say(f.frame_generation >= 2 ? 'fg_rtx40' : 'fg_fsr');
}

/** What a row's words say of this card in particular. */
function cardHint(key) {
  if (key === 'frame_generation') return fgHint();
  if (key === 'neural_rendering' && S.boot.pc.features.neural_rendering === 'driver') return say('nr_driver');
  return '';
}

/** What the game's own file holds for a row left "as in the game": what the next start uses. */
function inGame(key) {
  const g = S.boot.in_game;
  const v = g.values[key];
  return v == null ? '' : say(g.profile.includes(key) ? 'in_game_profile' : 'in_game_now', optionValue(key)(v));
}

/** Why a row cannot do its work with what is set now, by the engine's own rules (null: it can). */
function blocked(key) {
  const b = S.boot;
  const upscaler = cfg().options.upscaler || b.in_game.values.upscaler || 'default';
  const missing = b.nvidia_files?.missing || [];
  if (key === 'rr_raw' && (cfg().options.ray_reconstruction || b.in_game.values.ray_reconstruction) !== 'on') return 'why_raw_rr';
  if (key === 'ray_reconstruction' || key === 'rr_raw') {
    if (!['dlss', 'default'].includes(upscaler)) return 'why_rr_upscaler';
    if (['dlss/nvngx_dlss.dll', 'dlss/nvngx_dlssd.dll'].some((f) => missing.includes(f))) return 'why_rr_files';
  }
  if (key === 'neural_rendering' || key === 'neural_rendering_scale') {
    if (upscaler === 'off') return 'why_nr_upscaler';
    if (!b.neural_model) return 'why_nr_model';
  }
  if (key === 'frame_generation') {
    if (upscaler === 'off') return 'why_fg_upscaler';
    // Where FSR generates (no NVIDIA generation here), its runtime comes with the engine.
    if (fgNote('2x') === 'fsr' && b.chosen && !b.fsr_runtime) return 'why_fg_fsr_files';
  }
  return null;
}

/** The Ultrawide row's words: the screen, and what the choice `pick` does at the next start. */
function ultrawideHint(pick) {
  const s = S.boot.screen;
  const parts = [s.aspect ? say('uw_screen', `${s.width} × ${s.height}`, s.aspect) : say('uw_no_screen'), say('uw_supported')];
  const will = s.will[pick];
  if (will === 'shape') parts.push(say('uw_shape', optionValue('resolution')(s.size)));
  else if (will === 'wide') parts.push(say('uw_will_on'));
  else if (pick === 'auto' && s.aspect) parts.push(say(s.wide ? 'uw_auto_picked' : 'uw_auto_flat'));
  else parts.push(say('uw_will_off'));
  return parts.join(' ');
}

/** Rows whose choice changes what other rows of the window say. */
const REDRAWS = ['resolution', 'upscaler', 'neural_rendering', 'frame_generator', 'ray_reconstruction'];

/** A row that is on but will not do all it says is marked; its words say why. */
function markBlocked(row, key) {
  row.querySelector('.name .tag')?.remove();
  const of = key === 'neural_rendering_scale' ? 'neural_rendering' : key;
  const now = cfg().options[of] || S.boot.in_game.values[of];
  const on = key === 'frame_generation' ? !!now && !['off', 'default'].includes(now) : now === 'on';
  if (!on) return;
  let tag = blocked(key) ? 'why_tag' : '';
  if (!tag && key === 'frame_generation' && fgNote(now) === 'stays_2x') tag = 'fg_tag_2x';
  if (!tag && of === 'neural_rendering' && S.boot.pc.features.neural_rendering === 'driver') tag = 'nr_tag_driver';
  if (tag) row.querySelector('.name').append(' ', h('span', { class: 'tag warn' }, say(tag)));
}

function gameOption(o) {
  const set = o.key in cfg().options;
  const wide = o.key === 'ultrawide';
  // The ultrawide row always shows a value: the game's when nothing is chosen here.
  const current = wide ? cfg().options[o.key] || S.boot.in_game.values[o.key] : cfg().options[o.key];
  const hintText = () => {
    if (current && !betaValues(o.key, o.values, S.boot).includes(current) && ['xess', 'fsr'].includes(current)) {
      return say('why_runtime_missing', value(current));
    }
    const why = blocked(o.key);
    const words = [wide ? ultrawideHint(cfg().options[o.key] || S.boot.in_game.values[o.key]) : has(`h_${o.key}`) && say(`h_${o.key}`), cardHint(o.key), !wide && !(o.key in cfg().options) && inGame(o.key), why && say(why)];
    return words.filter(Boolean).join(' ');
  };
  const row = optionRow(say(`o_${o.key}`), hintText() || null, choice(current, betaValues(o.key, o.values, S.boot), optionValue(o.key), async (v) => {
    row.classList.toggle('set', v !== '');
    await save((c) => {
      if (v) c.options[o.key] = v;
      else delete c.options[o.key];
    });
    if (REDRAWS.includes(o.key)) {
      await reload();
      draw();
      return;
    }
    const text = hintText();
    let hint = row.querySelector('.hint');
    if (!hint && text) row.firstChild.append(hint = h('div', { class: 'hint' }));
    if (hint) hint.textContent = text;
    markBlocked(row, o.key);
  }, wide ? null : say('as_game')), set);
  markBlocked(row, o.key);
  return row;
}

/** `more`: rows of the launcher's own put after a group's game menu rows ({group: () => rows}). */
function optionPanels(page, more = {}) {
  const groups = new Map();
  for (const o of S.boot.options.filter((o) => o.page === page)) {
    if (!groups.has(o.group)) groups.set(o.group, []);
    groups.get(o.group).push(o);
  }
  return [...groups].map(([g, rows]) => panel(say(`g_${g}`), null, rows.map(gameOption), more[g]?.()));
}

function resetButton(page) {
  return btn(say('reset_page'), () => saveAndReload((c) => {
    for (const o of S.boot.options.filter((o) => o.page === page)) delete c.options[o.key];
    if (page === 'graphics') {
      c.picture = '';
      if (S.boot.fsr4xyz_available) c.fsr4xyz_enabled = false;
    }
  }), 'quiet');
}

const toggle = (key, name, sub) => optionRow(say(name), sub && say(sub), h('input', { type: 'checkbox', class: 'switch', checked: cfg()[key], onchange: (e) => save((c) => { c[key] = e.target.checked; }) }));

// ---- pages ----

const PAGES = {};

const working = () => ['preparing', 'running'].includes(S.engine.state) || S.boot.running === 'suspect';
/** The game itself is open. Before that its shaders are made, and the launcher's song may go on. */
const gameOpen = () => S.engine.state === 'running' || (S.engine.state !== 'preparing' && S.boot.running === 'suspect');

function eta(s) {
  if (s == null) return '';
  return say('eta', s >= 90 ? say('minutes', Math.round(s / 60)) : say('seconds', s));
}

/** Without the driver's profile an NVIDIA card may be lost in the middle of a game: offered before the
 * first start of this run, and the game starts whatever the answer is. */
async function offerProfile() {
  if (S.profileOffered || S.checks.find((c) => c.code === 'driver_profile')?.level !== 'warn') return;
  S.profileOffered = true;
  if (!(await ask(say('driver_profile_q'), { yes: say('driver_profile_do'), no: say('driver_profile_skip') }))) return;
  if ((await attempt('driver_profile')) !== undefined) toast(say('driver_profile_done'));
  await refreshChecks();
}

async function doPlay(safe, quick = false, clean = false) {
  if (!quick) S.quick = null;
  // NVIDIA's profile is for Classic's program.
  if (!nativeOn()) await offerProfile();
  // What the player just took back from Suspect Boost is kept before the program reads it.
  await BOOST.queue;
  // (A second click meanwhile.)
  if (working()) return;
  S.nativeFail = S.compiling = null;
  Object.assign(prep, { after: '', ended: null });
  S.engine = { state: 'preparing', stage: '' };
  window.SuspectStage?.engine(S.engine, S.page, true);
  draw();
  if ((await attempt('play', { safe, clean })) === undefined) {
    S.engine = { state: 'idle' };
    window.SuspectStage?.engine({ state: 'cancelled' }, S.page, true);
    draw();
  }
}

/** The last settings the engine played well with; the former ones are kept beside them. */
async function backToStable() {
  if (!(await ask(say(toml() ? 'stable_q_later' : 'stable_q', when(S.boot.stable)), { yes: say('stable_go') }))) return;
  if ((await attempt('stable_restore')) === undefined) return;
  await reload();
  toast(say('stable_done'));
  draw();
}

async function chooseGame() {
  const path = await T.dialog.open({ directory: true });
  if (path && (await attempt('set_game', { path })) !== undefined) {
    await reload();
    await refreshChecks();
    draw();
  }
}

/** Why a start of SUSPECT NATIVE takes longer, by the program's word for it (`native.rs`, `waits`). Its first start and its update write its program too, which an antivirus program may ask about. */
const NATIVE_WAITS = { native_new: 'play_build_native', native_update: 'native_update', native_card: 'native_card' };

function playButton() {
  const b = S.boot;
  const e = S.engine;
  const blocked = S.checks.some((c) => c.level === 'block');
  if (e.state === 'preparing') {
    const pct = e.percent ?? (e.total ? (100 * e.done) / e.total : 0);
    // Nothing counted and no part said: the bar says that it does not know, and no figure is made up.
    const open = e.percent == null && !e.total;
    // The phase by the engine's own word: its `stage`, or the `message` the engines with suspect.toml send in its place.
    const stage = [e.stage, e.message].map((s) => `stage_${s || ''}`).find((k) => k !== 'stage_' && has(k)) || 'stage_';
    // (The line of a first step says already that it is the first of two.)
    const said = e.step && e.part === 1 && e.parts === 2;
    const left = e.eta_s != null && e.parts > 1 && !said ? say('eta_step', eta(e.eta_s)) : eta(e.eta_s);
    // What the engine measured, and only that: its step of how many, its pace and the time it gives.
    const measured = [e.parts > 0 && !said && say('step_of', num(e.part), num(e.parts)), e.rate != null && say('rate_per_s', num(e.rate, e.rate < 10 ? 1 : 0)), left].filter(Boolean).join(' \u00b7 ');
    // Why a start from a shortcut waits, why SUSPECT NATIVE has work first, and, where "Play now" is there, what the game then stops for.
    // (Its own program is written before its pipelines. A preparation asked for has no game behind it, and none of this.)
    const pipes = e.stage === 'native_pipelines' && !prep.after, waits = !(pipes && e.message === 'native_new') && NATIVE_WAITS[e.message];
    const why = [S.quick === 'prepare_first' && say('quick_prepare'), waits && say(waits), pipes && say(e.short || 'native_left')].filter(Boolean).join(' ');
    return [why && h('p', { class: 'vs-quick', role: 'status' }, why),
      h('button', { class: 'play is-busy', disabled: true }, h('i', { class: 'fill', style: `width:${pct}%` }), h('span', null, say('preparing'))),
      h('div', { class: 'progress', role: 'group', 'aria-label': say('preparing') },
        h('div', { class: 'spread num' }, h('span', { class: 'note' }, `${say(e.step ? 'step_first' : stage)}${e.total || e.done ? (e.step ? '\u00a0\u00b7 ' : ': ') : ''}`, e.total ? h('span', { class: 'p-count' }, `${num(e.done)} / ${num(e.total)}`) : e.done ? num(e.done) : ''), h('span', { class: 'p-pct' }, open ? '' : percent(Math.round(pct)))),
        h('div', { class: `meter${open ? ' is-open' : ''}`, role: 'progressbar', 'aria-label': say('preparing'), 'aria-valuemin': '0', 'aria-valuemax': '100', 'aria-valuenow': open ? null : Math.round(pct) }, h('i', { style: `width:${pct}%` })),
        h('div', { class: 'spread' }, h('span', { class: 'measure' }, measured),
          h('div', { class: 'row-flex p-keys' },
            // SUSPECT NATIVE can open the game before all its pipelines are made, and makes the rest once it is closed.
            pipes && btn(say('play_now'), () => attempt('native_play_now'), '', { title: say('play_now_t') }),
            e.stage === 'boost' && btn(say('play_now'), () => attempt('boost_play_now')),
            btn(say('cancel'), () => attempt('cancel_prepare'), 'quiet'))), prepareLine() || '')];
  }
  if (working()) return [h('button', { class: 'play', disabled: true }, h('span', null, say('playing')))];
  if (S.down) return [h('button', {class:'play is-busy',disabled:true},h('span',null,say('v_getting'))),downPanel()];
  // SUSPECT NATIVE needs the game and a PC it can run on; Classic's versions and checks are not its own.
  if (nativeOn()) {
    // An installation of before 3.0.0 is never run: it is brought up to date first, and nothing of the player's is lost.
    if (S.engines.native.old) return [h('button', { class: 'play', disabled: releaseBusy(), 'data-action': 'native_update', onclick: nativeUpdate }, h('span', null, say('v_update')))];
    if (!b.game_ok) return [h('button', { class: 'play', onclick: chooseGame }, h('span', null, say('choose_game')))];
    return [h('button', { class: 'play', disabled: !!engineBar('native'), onclick: () => doPlay(false) }, icon('play'), h('span', null, say(startFailed() ? 'retry' : 'play')))];
  }
  if (classicBarred()) return [h('button', { class: 'play', onclick: () => go('versions') }, h('span', null, say('go_versions')))];
  if (!b.chosen && (b.updates_configured || b.engine_online)) {
    const retry = S.updateError || releases.pending || (S.update && !recommended()) || !compatibleRelease(recommended());
    const redirect = retry && !b.engine_online;
    return [h('button',{class:'play',disabled:releaseBusy(), 'data-vs-get':'true',
      onclick:redirect ? ()=>go('versions') : getEngine},h('span',null,
        say(releases.checking ? 'v_checking' : redirect ? 'go_versions' : 'v_get')))];
  }
  if (!b.game_ok) return [h('button', { class: 'play', onclick: chooseGame }, h('span', null, say('choose_game')))];
  if (!b.chosen) return [h('button', { class: 'play', onclick: () => go('versions') }, h('span', null, say('go_versions')))];
  return [h('button', { class: 'play', disabled: blocked, onclick: () => doPlay(false) }, icon('play'), h('span', null, say('play')))];
}

/** The last start of SUSPECT NATIVE failed, and nothing has been started since. */
const startFailed = () => nativeOn() && !!S.nativeFail && !working() && S.boot.game_ok && !engineBar('native');

/** The preparation, said again in the card that is there: its keys stay, with the press begun on them and the keyboard. */
function tellPrep() {
  const at = $('play-slot'), next = h('div', null, playButton());
  const parts = ['.play .fill', '.note', '.p-pct', '.meter', '.measure'], keys = (el) => [...el.querySelectorAll('.btn')].map((b) => b.textContent).join('|');
  const why = (el) => el.querySelector('.vs-quick')?.textContent;
  if (keys(at) !== keys(next) || why(at) !== why(next) || parts.some((s) => !at.querySelector(s) || !next.querySelector(s))) return at.replaceChildren(...next.childNodes);
  for (const s of ['.note', '.p-pct', '.measure']) at.querySelector(s).replaceChildren(...next.querySelector(s).childNodes);
  const bar = at.querySelector('.meter'), now = next.querySelector('.meter'), n = now.getAttribute('aria-valuenow');
  bar.className = now.className;
  if (n == null) bar.removeAttribute('aria-valuenow'); else bar.setAttribute('aria-valuenow', n);
  bar.firstChild.style.width = now.firstChild.style.width;
  at.querySelector('.play .fill').style.width = now.firstChild.style.width;
}

function playText() {
  const b = S.boot;
  if (S.engine.state === 'preparing') return say(prep.after && nativeOn() ? 'prepare_native_running' : prep.after && toml() ? 'prepare_running' : NATIVE_WAITS[S.engine.message] || (toml() || nativeOn() ? 'play_build' : 'play_first'));
  if (working()) return say('play_running');
  if (S.down) return say('downloading', S.down.what);
  if (nativeOn()) return S.engines.native.old ? say('eng_fail_old_engine') : !b.game_ok ? say('play_no_game') : engineBar('native') ? whyText(engineBar('native')) : S.nativeFail ? say('play_failed') : say('play_ready');
  if (classicBarred()) return whyText(engineBar('classic'));
  if (!b.chosen && (b.updates_configured || b.engine_online)) {
    const release = recommended() || b.engine_online;
    return release ? say('play_get_engine', releaseSizeText(release)) : say('play_no_engine');
  }
  if (!b.game_ok) return say('play_no_game');
  if (!b.chosen) return b.engine_online ? say('play_get_engine', bytes(b.engine_online.size)) : say('play_no_engine');
  if (S.checks.some((c) => c.level === 'block')) return say('play_blocked');
  return b.prepared ? say('play_ready') : say('play_first');
}

/** Two starts out of the ordinary, for that run alone. The second is of Classic's settings. */
function onceButtons() {
  const disabled = working() || !S.boot.game_ok || (nativeOn() ? S.engines.native.old || !!engineBar('native') : !S.boot.chosen || S.checks.some((c) => c.level === 'block'));
  return h('div', { class: 'row-flex', style: 'margin-top:16px' }, btn(say('clean_do'), () => doPlay(false, false, true), 'quiet', { disabled, title: say('clean_sub') }), !nativeOn() && btn(say('play_safe'), () => doPlay(true), 'quiet', { disabled, title: say('play_safe_t') }));
}

function checkLine(c) {
  let key = `c_${c.code}`;
  // Classic's line names NVIDIA's models; SUSPECT NATIVE's card is of any maker.
  if (nativeOn() && c.code === 'gpu_old') return h('li', { class: `${c.level}-c` }, icon(c.level), h('span', null, whyText('gpu_old')));
  if (c.level === 'ok' && has(`${key}_ok`)) key += '_ok';
  if (c.level === 'warn' && has(`${key}_low`)) key += '_low';
  return h('li', { class: `${c.level}-c` }, icon(c.level), h('span', null, say(key, c.value, c.of)));
}

function fact(list, name, text) {
  if (text) list.push(h('dt', null, name), h('dd', null, text));
}

function pcPanel() {
  const { pc } = S.boot;
  const c = engineCard();
  const rows = [];
  if (c) {
    fact(rows, say('pc_arch'), c.arch_name);
    // The class is the one Classic's options go by.
    if (!nativeOn()) fact(rows, say('pc_class'), `${S.boot.effective_tier}${S.boot.effective_tier === 24 ? '+' : ''} GB`);
    fact(rows, say('pc_driver'), c.driver);
  }
  fact(rows, say('pc_screen'), pc.width ? `${pc.width} × ${pc.height}, ${pc.refresh} Hz` : '');
  fact(rows, say('pc_cpu'), [pc.cpu?.replace(/\s+\d+-Core Processor\s*$/i, ''), pc.cores && say('pc_cores', pc.cores, pc.threads)].filter(Boolean).join(' · '));
  fact(rows, say('pc_ram'), pc.ram_mb ? say('pc_free', gb(pc.ram_mb), gb(pc.free_ram_mb)) : '');
  return panel(c ? c.name.replace('NVIDIA ', '') : say('your_pc'), null,
    c && h('div', { style: 'margin:10px 0 16px' },
      h('div', { class: 'meter', role: 'img', 'aria-label': say('pc_budget', gb(c.budget_mb), gb(c.vram_mb)) }, h('i', { style: `width:${Math.min(100, (100 * c.budget_mb) / (c.vram_mb || 1))}%` })),
      h('p', { class: 'note num', style: 'margin-top:6px' }, say('pc_budget', gb(c.budget_mb), gb(c.vram_mb)))),
    h('dl', { class: 'facts' }, rows), pc.hybrid && h('p', { class: 'note', style: 'margin-top:12px' }, say('pc_hybrid')));
}

const stat = (name, text) => h('div', { class: 'stat' }, h('b', null, text), h('span', null, name));
const realFps = (s) => s.stats?.avg_fps ?? s.summary.real_fps;

function lastPanel(s) {
  if (!s) return panel(say('last_session'), say('no_session_yet'));
  const p = panel(say('last_session'), `${when(s.id)} · ${say(`end_${s.outcome}`)}`, h('div', { class: 'stats' },
    stat(say('m_real_fps'), num(realFps(s), 1)), stat(say('m_low1'), num(s.stats?.low1_fps, 1)), stat(say('m_p95_ms'), s.stats ? `${num(s.stats.p95_ms, 1)} ms` : '-'),
    stat(say('m_vram'), s.summary.vram_peak_mb ? `${gb(s.summary.vram_peak_mb)} GB` : '-')));
  p.append(h('div', { style: 'margin-top:14px' }, btn(say('nav_diag'), () => { S.open = s.id; go('diag'); })));
  return p;
}

/** The player's choice of engine, which the program keeps. One that cannot run here says why and is not chosen. */
async function pickEngine(which) {
  if (!S.engines || S.engines.active === which || gameBusy() || releaseBusy()) return;
  const bar = engineBar(which);
  if (bar) {
    // What is not installed is got in Versions, where the player asks for the download.
    const toGet = bar === 'no_engine' && (which === 'classic' || !!nativeOffer());
    if (!toGet || which === 'classic') toast(`${ENGINES[which]}: ${whyText(bar)}`, true);
    if (toGet && S.page !== 'versions') await go('versions');
    return;
  }
  if (S.draft && !(await ask(say('pro_change'), { yes: say('pro_discard') }))) return;
  if (!(await attempt('set_engine', { engine: which }))) return;
  // Storage shows the cache of the engine in use: the other one's sizes, or a measurement still on its way, are not this one's.
  S.draft = S.nativeFail = S.compiling = S.cache = S.measuring = null;
  await reload();
  await refreshChecks();
  // A page that the other engine lacks gives way to one it has.
  if (pageThere(S.page)) await draw();
  else await go(S.page);
}

/** Under each name: that it is the safe one, and its version; or that it is not for this PC. */
function engineWord(which) {
  const e = S.engines;
  const bar = engineBar(which);
  if (bar === 'no_engine' && which === 'native') return nativeOffer() ? `${say('v_not_installed')} \u00b7 ${say('v_install')}` : say('v_not_installed');
  if (bar) return say(bar === 'no_engine' ? 'v_not_installed' : 'eng_no');
  const version = which === 'classic' ? S.boot.chosen || e.classic.version : e.native.version;
  return [which === 'classic' && say('eng_safe'), version].filter(Boolean).join(' \u00b7 ');
}
/** What an engine is and, when it cannot run on this PC, why. */
const engineAbout = (which) => [say(`eng_${which}_about`), engineBar(which) && whyText(engineBar(which))].filter(Boolean).join(' ');

/** The two engines, where the edition's name was: the one in use as the page in use is in the bar above. */
function engineSwitch() {
  const e = S.engines;
  const busy = gameBusy() || releaseBusy();
  // In the selector the engines go by their short names; the whole ones are said to who cannot see it, and in Versions.
  return h('div', { class: 'seg vs-engines', role: 'group', 'aria-label': say('engine') },
    Object.keys(ENGINES).map((k) => h('button', { type: 'button', class: 'vs-engine', 'data-engine': k, 'data-focus': `engine-${k}`, 'aria-pressed': String(e.active === k), disabled: busy && e.active !== k,
      'aria-label': `${ENGINES[k]}${engineWord(k) ? `. ${engineWord(k)}` : ''}`, title: engineAbout(k), onclick: () => pickEngine(k) },
      h('span', { 'data-text': ENGINE_SHORT[k] }, ENGINE_SHORT[k]),
      // In sight under the name: that it cannot run here, or that it is there to be installed. The rest is said, not shown.
      h('small', { class: engineBar(k) ? (k === 'native' && nativeOffer() === 'install' ? 'get' : 'no') : null }, engineWord(k)))));
}

/** The program's own word on the data folder (`home_notice`) and on an older launcher beside this one. The folder was
 * renamed: said once, until it is closed or the page is left. The others stay while what they speak of is there. */
function homeNotices() {
  const b = S.boot, n = b.home_notice || '', twin = b.launcher_twin;
  const text = { moved: !S.movedSaid && say('home_moved', b.home), old_again: say('home_old_again', b.home_other), old_other: say('home_old_other', b.home_other), both_exist: say('home_both_exist'), both_data: say('home_both_data', b.home, b.home_other), launcher_inside: say('home_launcher_inside', b.home), radio: !cfg().radio_told && say('home_radio') }[n];
  const shut = (read) => h('button', { type: 'button', class: 'vs-notice-x', 'aria-label': say('close'), title: say('close'), onclick: async () => { await read(); await draw(); } }, '×');
  const before = modsBefore();
  const replace = async () => {
    if ((await attempt('launcher_twin_replace')) === undefined) return;
    toast(say('done'));
    await reload(true);
    draw();
  };
  const open = n !== 'launcher_inside' && b.home_other && btn(say('open_folder'), () => attempt('open_folder', { which: 'home_other' }));
  // (Spotify Radio may stay as long as the player wants: read once, it is said on the Folders page alone.)
  const read = async () => { await save((c) => { c.radio_told = true; }); await draw(); };
  return [text && h('div', { class: n === 'moved' ? 'vs-notice' : 'callout', role: 'status', 'data-home': n }, h('span', { dir: 'auto' }, text),
    n === 'moved' ? shut(() => { S.movedSaid = true; }) : n === 'radio' ? h('div', { class: 'row-flex', style: 'flex-shrink:0' }, btn(say('close'), read, 'quiet'), open) : open),
    twin && h('div', { class: 'callout', role: 'status', 'data-home': 'twin' }, h('span', { dir: 'auto' }, say('twin_notice', twin.name, twin.version)), btn(say('twin_replace'), replace, '', { disabled: gameBusy() })),
    before.length > 0 && h('div', { class: 'vs-notice', role: 'status', 'data-home': 'mods' }, h('span', { dir: 'auto' }, say('mo_gone', firsts(before))), shut(modsTold))];
}
/** Where the engines, the caches and the saved games go, while nothing is there yet (`home_fresh`), and the way to put
 * them elsewhere. It is no notice: it stands under them, over the main button, and never scrolls away. A long path loses
 * its middle (the last folder stays); it is whole, with what goes there, in the title. */
function homePlace() {
  const b = S.boot;
  if (!b.home_fresh || working()) return null;
  const cut = b.home.lastIndexOf('\\');
  return h('div', { class: 'vs-place' }, h('div', { class: 'vs-place-text', title: say('home_place', b.home) }, h('span', null, say('home_place_here')),
    h('bdi', { dir: 'ltr' }, h('span', null, b.home.slice(0, cut)), h('span', null, b.home.slice(cut)))), btn(say('home_place_do'), chooseHome, 'quiet', { disabled: gameBusy() || releaseBusy(), 'data-focus': 'home-place' }));
}
async function chooseHome() {
  const path = await T.dialog.open({ directory: true });
  if (!path || !(await ask(say('home_place_q', path)))) return;
  // The window waits under this until the new one is open and it is closed; the program saves nothing of it meanwhile.
  const text = say('home_place_wait'), modal = $('modal');
  modal.replaceChildren(h('div', { class: 'dialog glass is-over', role: 'dialog', 'aria-modal': 'true', 'aria-label': text }, h('p', { role: 'status' }, text)));
  modal.hidden = false;
  if ((await attempt('home_choose', { path })) !== undefined) return;
  modal.hidden = true;
  modal.replaceChildren();
}
/** The versions with the mods of an earlier launcher, for who has just gone from them to an engine of 3.0.0; none once it was read. */
function modsBefore() {
  if (cfg().mods_told || !(nativeOn() || versionAtLeast(chosenVersion(), '3.0.0'))) return [];
  return S.boot.mods.before.filter((tag) => nativeOn() || tag !== S.boot.chosen);
}
const modsTold = () => save((c) => { c.mods_told = true; });

const keysTold = () => save((c) => { c.keys_told = true; });

/** The keys of a PC, offered once with Classic to who played before them and never chose any. */
function keysOffer(controls) {
  if (!controls?.offer || cfg().keys_told || gameBusy()) return null;
  const use = async () => {
    if (!await settingsDo('settings_change', { changes: Object.entries(PC_KEYS).map(([id, value]) => ({ id, value })) })) return;
    await keysTold();
    await draw();
    toast(say('keys_pc_done'));
  };
  const keep = async () => { await keysTold(); await draw(); };
  return h('div', { class: 'callout', role: 'status', 'data-home': 'keys' }, h('span', null, say('keys_pc_offer')),
    h('div', { class: 'row-flex', style: 'flex-shrink:0' }, btn(say('keys_pc_keep'), keep, 'quiet', { 'data-focus': 'keys-keep' }), btn(say('keys_pc_use'), use, '', { 'data-focus': 'keys-use' })));
}

/** What to play with. Classic's is a view of its own options; Native's is kept here and said at its start. */
function controlsSwitch(controls) {
  const native = nativeOn();
  if (working() || S.down || (!native && !controls)) return null;
  const now = native ? cfg().native_controls || 'auto' : controls.mode;
  const pick = async (mode) => {
    if (mode === now) return;
    if (native) {
      await save((c) => { c.native_controls = mode === 'auto' ? '' : mode; });
      return draw();
    }
    const changes = [{ id: 'controls.kbm_enabled', value: mode === 'pad' ? 'off' : null }];
    // Other icons the player chose stay.
    if (mode === 'keys' || controls.prompts === 'keys') changes.push({ id: 'controls.prompts', value: mode === 'keys' ? 'keys' : null });
    await settingsDo('settings_change', { changes });
  };
  return h('div', { class: 'vs-controls', title: say(native ? 'ctl_about_native' : 'ctl_about_classic') }, icon('controls'),
    h('div', { class: 'seg', role: 'group', 'aria-label': say('nav_controls') }, [['auto', 'v_auto'], ['keys', 'sec_keyboard'], ['pad', 'ctl_pad']].map(([mode, text]) =>
      h('button', { type: 'button', 'aria-pressed': String(mode === now), disabled: gameBusy(), 'data-focus': `controls-${mode}`, onclick: () => pick(mode) }, say(text)))));
}

/** Several notices at once do not fit over PLAY: the gravest is in sight, and a key shows the others under it. */
function foldNotices(box = document.querySelector('.vs-warnings')) {
  if (!box) return;
  box.querySelector('.vs-rest')?.remove();
  const all = [...box.querySelectorAll('.callout'), ...box.querySelectorAll('.vs-notice')], first = all.find((n) => n.classList.contains('bad')) || all[0];
  for (const n of all) n.classList.toggle('is-rest', n !== first);
  if (all.length < 2) return;
  const key = btn(say('notices_more', num(all.length - 1)), () => key.setAttribute('aria-expanded', String(box.classList.toggle('is-open'))), 'quiet vs-rest', { 'aria-expanded': String(box.classList.contains('is-open')) });
  key.append(h('i', { class: 'vs-chevron' }));
  box.append(key);
}

/** SUSPECT NATIVE goes on making pipelines once the game is closed, or left some to the game: one quiet line, and PLAY stays as it is. */
function compilingNotice() {
  const said = S.compiling ? 'eng_compiling' : working() ? S.engine.short : nativeOn() && S.noRoom && 'native_room';
  return said ? h('div', { class: 'vs-notice', role: 'status' }, h('span', null, say(said))) : null;
}

/** The keys beside why SUSPECT NATIVE ended (`logscan.rs`, `CAUSES`): what mends that cause, where the launcher has it, and the report. */
function endKeys(cause) {
  const page = { picture_room: 'graphics', pc_memory: 'pc', no_room: 'storage' }[cause];
  return [page && btn(say(`nav_${page}`), () => go(page)), cause === 'other_build' && btn(say('choose_game'), chooseGame),
    S.boot.mods.mods.some((m) => m.on) && btn(say('clean_do'), () => doPlay(false, false, true), 'quiet', { title: say('clean_sub') }),
    btn(say('d_zip'), () => makeZip(false), 'quiet', { title: say('d_share_sub') })];
}

/** Of a session of SUSPECT NATIVE's that ended badly: why, by its log, or that its log does not say. */
const ofNative = (s) => !!s?.engine.startsWith('native-');
const badEnd = (s) => ofNative(s) && ['crash', 'gpu', 'error'].includes(s.outcome);
const causeOf = (s) => (s.outcome === 'gpu' && s.summary.cause !== 'other_card' ? 'card_lost' : s.summary.cause || '');
const causeText = (cause) => say(has(`eng_fail_${cause}`) && cause ? `eng_fail_${cause}` : 'native_unknown');
/** What to try after a session. (Classic's two switches are only there with it in use, and what its later engines call them is not for a session of Native's.) */
const adviceOf = (s) => s.advice.filter((a) => !nativeOn() || !['dred', 'async_compute'].includes(a)).map((a) => say(toml() && !ofNative(s) && has(`ad_${a}_later`) ? `ad_${a}_later` : `ad_${a}`));

/** The last session was SUSPECT NATIVE's and ended badly: it says so until it is closed or a later one ends well. */
function nativeEnded(s) {
  if (!nativeOn() || working() || S.nativeFail || S.endSeen === s?.id || !badEnd(s)) return null;
  const cause = causeOf(s);
  return h('div', { class: 'callout bad', role: 'status', 'data-home': 'native_ended' },
    h('span', null, [say('native_ended'), causeText(cause), ...adviceOf(s)].join(' '), folded(s.summary.ending)),
    h('div', { class: 'row-flex', style: 'flex-shrink:0' }, btn(say('close'), () => { S.endSeen = s.id; draw(); }, 'quiet'), endKeys(s.advice.includes('textures') ? 'picture_room' : cause)));
}

/** A start of SUSPECT NATIVE that failed, or that it cannot run on this PC: why, and the way to Classic, which is the player's to take. */
function nativeNotice() {
  if (!nativeOn() || working()) return null;
  const failed = S.nativeFail;
  const bar = engineBar('native');
  if (!failed && !bar) return null;
  const classic = !engineBar('classic') && btn(say('eng_to_classic'), () => pickEngine('classic'), '', { 'data-focus': 'engine-classic' });
  return h('div', { class: 'callout bad', role: 'status' },
    h('span', null, failed ? failed.text : whyText(bar), failed && NATIVE_UNKNOWN.includes(failed.code) && ` ${say('native_unknown')}`, folded(failed?.detail)),
    h('div', { class: 'row-flex', style: 'flex-shrink:0' }, failed && btn(say('close'), () => { S.nativeFail = null; draw(); }, 'quiet'), failed && endKeys(failed.code), classic));
}

/** SUSPECT CLASSIC can be downloaded for a card without the ray tracing its picture needs: SUSPECT NATIVE is advised first, on
 * the first page and in Versions, and the choice is the player's. (Once Classic is there it is said in the list before playing alone.) */
function classicNotice(way) {
  const c = S.checks.find((c) => c.code === 'no_ray_tracing');
  if (!c || !S.engines || S.boot.chosen || working() || S.down) return null;
  return h('div', { class: 'callout', role: 'status', 'data-home': 'no_ray_tracing' }, h('span', null, say('c_no_ray_tracing', c.value)), way);
}

/** SUSPECT NATIVE without its card's upscaler (NVIDIA's files, or AMD's FSR on every other maker's card): what is lost, and the one press
 * that gets them. */
async function nativeFilesNotice() {
  if (!nativeOn() || engineBar('native') || S.engines.native.old || working()) return null;
  const files = await call('native_files').catch(() => null);
  if (!files) return null;
  if (!nvidiaCard()) return files.fsr ? null : h('div', { class: 'callout', role: 'status' }, h('span', null, say('nf_missing_fsr')), nativeGet('fsr', 'primary'));
  if (files.dlss) return null;
  return h('div', { class: 'callout', role: 'status' }, h('span', null, [say('nf_missing'), !files.model && say('nf_dlss5')].filter(Boolean).join(' ')), nativeGet('dlss', 'primary'));
}

/** Before playing with SUSPECT NATIVE: the game's folder and whether this PC can run it. Classic's checks are of its own files. */
function nativeChecks() {
  const bar = engineBar('native');
  const line = (ok, text) => h('li', { class: ok ? 'ok-c' : 'block-c' }, icon(ok ? 'ok' : 'block'), h('span', null, text));
  // The card's line is the program's, with the card's name; that the engine is not installed is ours to say.
  const card = S.checks.find((c) => c.level !== 'warn' && NATIVE_CARD.includes(c.code));
  return [card ? checkLine(card) : line(!bar, bar ? whyText(bar) : say('eng_runs', ENGINES.native)),
    card && bar === 'no_engine' && line(false, whyText(bar)),
    line(S.boot.game_ok, say(S.boot.game_ok ? 'c_folder_ok' : 'c_folder')),
    // What it goes on with all the same: Resizable BAR, an old driver, little room. Classic's own warnings are not SUSPECT NATIVE's.
    // (Resizable BAR is said also when it is on, or when there is nothing to do about it: nobody has to go and look in the BIOS.)
    ...S.checks.filter((c) => c.code.startsWith('rebar') || (c.level === 'warn' && !CLASSIC_WARNS.includes(c.code))).map(checkLine)];
}
const NATIVE_CARD = ['gpu', 'no_gpu', 'no_dx12', 'no_mesh_shaders', 'gpu_old', 'sm_old', 'driver_old'];
const CLASSIC_WARNS = ['engine_files', 'driver_profile', 'menu', 'game_build', 'no_ray_tracing'];

PAGES.play = async () => {
  const b = S.boot;
  if (!b.chosen) await runtimeBytes(recommended() || b.engine_online);
  const sessions = (await attempt('session_list')) || [];
  S.latestSession = sessions[0];
  const native = nativeOn();
  // Classic's own, and not after a session of SUSPECT NATIVE's: its gentle start and what other launchers left for it.
  const controls = !native && !working() && toml() ? await call('controls_look').catch(() => null) : null;
  const bad = !native && b.last_bad && !ofNative(b.last_bad) && !working() && b.game_ok && b.chosen;
  return [
    vsHome(b,sessions[0],controlsSwitch(controls),h('div',{class:'vs-warnings'},
    // First: the room is little, and this is for who has just arrived.
    homeNotices(),
    await nativeFilesNotice(),
    !native && classicNotice(nativeOffer() ? btn(say('go_versions'), () => go('versions'), '', { 'data-focus': 'native-versions' }) : null),
    !native && importOffer(),
    keysOffer(controls),
    h('div',{id:'vs-update'},updateNotice()),
    h('div',{id:'vs-compiling'},compilingNotice()),
    nativeNotice(),
    nativeEnded(sessions[0]),
    prepareNotice(),
    // (Why a start from a shortcut is preparing first is said beside its progress, the one thing in sight then: vsHome.)
    S.quick && S.quick !== 'prepare_first' && h('div', { class: 'callout bad' }, h('span', null, say('quick_failed', errorText(S.quick)))),
    bad && h('div', { class: 'callout bad' }, h('span', null, say('play_safe_why', say(`end_${b.last_bad.outcome}`).toLowerCase())), h('div', { class: 'row-flex', style: 'flex-shrink:0' }, b.stable && btn(say('stable_go'), backToStable, 'quiet'), b.mods.mods.some((m) => m.on) && btn(say('clean_do'), () => doPlay(false, false, true), 'quiet'), btn(say('play_safe'), () => doPlay(true)))),
    ),homePlace()),
    h('div',{id:'vs-info',hidden:true},h('div',{class:'vs-info-inner'},
      h('button',{type:'button',class:'vs-back',onclick:()=>vsToggleInfo(false)},icon('next'),say('nav_play')),
      h('div', { class: 'cols dashboard' },
      h('section', { class: 'panel' }, h('h2', null, say('before_play')), h('ul', { class: 'checks' }, native ? nativeChecks() : S.checks.map(checkLine)),
        prepareBlock(), onceButtons()),
      pcPanel(), lastPanel(sessions[0]))))
,
  ];
};

function fsrProviderPanel() {
  const available = S.boot.fsr4xyz_available === true;
  const active = available && cfg().fsr4xyz_enabled === true;
  const heading = 'vf-heading', help = 'vf-help', missing = 'vf-missing';
  const select = async (enabled) => {
    if (!available || active === enabled) return;
    const buttons = Array.from(group.children);
    buttons.forEach(button => { button.disabled = true; });
    try {
      await saveAndReload(c => { c.fsr4xyz_enabled = enabled; });
      if (S.page === 'graphics' && document.activeElement === document.body) {
        $('vf-options')?.querySelector('[aria-pressed="true"]')?.focus({ preventScroll: true });
      }
    } finally {
      buttons.forEach(button => { button.disabled = false; });
    }
  };
  const group = h('div', {
    class: 'seg', id: 'vf-options', role: 'group', 'aria-labelledby': heading,
    'aria-describedby': available ? help : help + ' ' + missing
  },
    h('button', { type: 'button', id: 'vf-official', 'aria-pressed': String(!active), onclick: () => select(false) },
      say('vf_official')),
    h('button', { type: 'button', id: 'vf-int8', 'aria-pressed': String(active), disabled: !available,
      onclick: () => select(true) }, h('bdi', { dir: 'ltr' }, 'FSR 4 INT8'), ' \u00b7 ', say('vf_experimental')));
  return h('section', { class: 'panel vf-provider', 'aria-labelledby': heading },
    h('div', { class: 'opt' },
      h('div', null, h('h2', { id: heading }, say('vf_provider')),
        h('p', { class: 'hint', id: help }, say('vf_help')),
        !available && h('p', { class: 'note warn-c', id: missing }, say('vf_missing'))),
      group));
}

function optiScalerPanel() {
  const state = S.boot.optiscaler;
  if (!state) return null;
  const labels = { auto: say('v_auto'), dlss: 'DLSS', xess: 'XeSS', ffx: 'FidelityFX', fsr21: 'FSR 2.1', fsr22: 'FSR 2.2' };
  const select = choice(state.current, Object.keys(labels), v => labels[v], async next => {
    if (next !== state.current && !working() && await ask(say('opti_confirm', labels[next]), { yes: say('apply') })) {
      await attempt('set_optiscaler', { tag: state.tag, current: state.current, next });
      await reload();
    }
    draw();
  }, null);
  select.disabled = working() || !!S.boot.busy || !!S.boot.running;
  return panel('OptiScaler · DX12', say('opti_help'), optionRow(say('opti_choice'), 'OptiScaler.ini', select));
}

PAGES.graphics = async () => {
  const b = S.boot;
  const s = b.suggestion;
  const cards = ['', ...b.pictures].filter(p=>p!=='ps5-pro'||canPro()).map((p) => h('button', {
    type: 'button', class: 'card', 'aria-pressed': String(p === cfg().picture),
    onclick: async (e) => {
      for (const c of e.currentTarget.parentNode.children) c.setAttribute('aria-pressed', String(c === e.currentTarget));
      // The rows a profile sets say so: drawn again with it.
      await saveAndReload((c) => { setPicture(c,p); });
    },
  }, h('b', null, say(`p_${p}`)), h('span', null, say(`pd_${p}`))));
  const filePicture = b.in_game.values.picture_mode;
  const list = [say(`p_${s.picture}`), ...s.options.map(([k, v]) => `${say(`o_${k}`)}: ${value(v)}`)].join(', ');
  return [head('graphics', resetButton('graphics')), h('div', { class: 'stack' },
    b.pc.card && h('section', { class: 'panel spread' }, h('div', null, h('h2', null, say('suggested', s.tier)), h('p', { class: 'sub' }, list), h('p', { class: 'note', style: 'margin-top:4px' }, say('suggested_sub'))),
      btn(say('apply'), async () => {
        await saveAndReload((c) => {
          c.picture = s.picture;
          for (const [k, v] of s.options) c.options[k] = v;
        });
        toast(say('applied'));
      }, 'primary')),
    fsrProviderPanel(),
    optiScalerPanel(),
    panel(say('profile'), say('profile_sub'), h('div', { class: 'cards' }, cards),
      !cfg().picture && filePicture && h('p', { class: 'note', style: 'margin-top:10px' }, say('in_game_now', say(`p_${filePicture}`)))), optionPanels('graphics'))];
};

async function addFiles(directory) {
  const path = await T.dialog.open(directory ? { directory: true } : { filters: [{ name: 'ZIP', extensions: ['zip'] }] });
  const now = path && (await attempt('nvidia_files_add', { path }));
  if (now) {
    toast(now.missing.length ? say('files_state', now.present, now.total) : say('done'), now.missing.length > 0);
    await reload();
    draw();
  }
}

/** What the card can do, and what it still lacks for it. */
function capsPanel() {
  const b = S.boot;
  const f = b.pc.features;
  const n = b.nvidia_files;
  const files = n && n.present === n.total;
  // `ready`: the files it needs are there; `need` says which when they are not.
  const cap = (key, works, why, ready = files, need = 'cap_files') => h('div', { class: `cap ${works ? (ready ? 'yes' : 'part') : ''}` }, icon(works ? (ready ? 'ok' : 'warn') : 'no'), h('div', null, h('b', null, say(`cap_${key}`)), h('span', null, works ? say(ready ? 'cap_yes' : need) : why)));
  // NVIDIA's own generation, else the engine's own, or FSR's at 2x up to 2.3.0 (every RTX card); more than NVIDIA's limits only through the player's MFG Unlocker.
  const native = f.frame_generation >= 2;
  const hags = f.frame_generation_why === 'hags';
  const unlocked = b.mfg_unlocker?.there && f.dlss && !hags;
  // A later engine passes 2x on RTX 40 by itself, and has DLSS 5 on RTX 20 to 40 through the openNR build the launcher makes.
  const later = toml();
  const byItself = later && f.frame_generation === 2;
  const openNr = later && f.neural_rendering === 'driver';
  const openReady = openNr && b.open_neural && optionById('suspect.neural_rendering_route')?.value === 'opennr';
  return panel(say('caps'), b.pc.card?.name, h('div', { class: 'caps' },
    cap('dlss', f.dlss, say('cap_no')), cap('dlaa', f.dlaa, say('cap_no')), cap('ray_reconstruction', f.ray_reconstruction, say('cap_no')), cap('reflex', f.reflex, say('cap_no')),
    cap('fg', f.dlss, say('cap_no'), native && files, native ? 'cap_files' : b.own_generator ? (hags ? 'cap_fg_own_hags' : 'cap_fg_own') : hags ? 'cap_fg_hags' : 'cap_fg_fsr'),
    cap('mfg', f.frame_generation >= 3 || byItself || unlocked, hags ? say('cap_hags') : say(later ? 'cap_mfg_why_later' : 'cap_mfg_why'), f.frame_generation >= 3 && files, f.frame_generation >= 3 || (byItself && !files) ? 'cap_files' : byItself && !unlocked ? 'cap_mfg_builtin' : 'cap_mfg_unlocker'),
    cap('dlss5', !!f.neural_rendering, say('cap_no'), openReady || (b.neural_model && f.neural_rendering === 'native'), openNr ? 'cap_nr_open' : b.neural_model ? 'cap_nr_driver' : 'cap_nr_model')));
}

/**
 * "Look for DLSS 5 on this PC", for a version without the model: it is NVIDIA's (the openNR build of it on RTX 20 to 40,
 * which the program makes where it can), and the player often has it already. The program looks in the usual places, takes only the
 * file its pin names and puts it where the engine looks (`nvidia_model_find`). Not found: the community's channel
 * where the way is explained, and the invitation for who is not on the server. Shown while the file is not there.
 */
function dlss5Panel() {
  const b = S.boot;
  const f = b.pc.features;
  const open = toml() && f.neural_rendering === 'driver';
  const there = open ? b.open_neural : b.neural_model;
  const found = S.nrFound;
  if (!b.chosen || !f.neural_rendering || (there && !found)) return null;
  const place = found?.place && say(`nrf_at_${found.place}`);
  const chosen = optionById('suspect.neural_rendering_route')?.value === 'opennr';
  const said = !found ? null : [
    found.what === 'made' ? say('nrf_made') : found.what === 'placed' ? say('nrf_placed', place)
      : found.what === 'already' ? say('nrf_there')
        : found.what === 'refused' ? say(`nrf_refused_${found.why}`, place)
          : found.what === 'failed' ? say(found.why ? `nrf_failed_${found.why}` : 'nrf_failed', place)
            : !found.cut && say('nrf_none'),
    ['placed', 'made'].includes(found.what) && open && !chosen && say('nrf_open_next'),
    // A limit ended the search first: it does not say that the file is nowhere.
    found.cut && say('nrf_cut'),
  ].filter(Boolean).join(' ');
  const helped = found && !there;
  const press = btn(say('nrf_find'), async () => {
    press.disabled = true;
    press.textContent = say('nrf_looking');
    // Whatever stopped the command (its error is shown), the panel says so and keeps the way out.
    S.nrFound = (await attempt('nvidia_model_find', { open })) || { what: 'failed' };
    await reload();
    await draw();
  }, 'primary');
  const link = (key, which, cls) => btn(say(key), () => attempt('open_link', { which }), cls);
  return h('section', { class: 'panel', style: 'margin:1.5vh 0' }, h('h2', null, say('cap_dlss5')), h('p', { class: 'sub' }, say(open ? 'nrf_sub_open' : 'nrf_sub')),
    said && h('p', { class: there ? 'good' : 'note', style: 'margin-bottom:12px', 'aria-live': 'polite' }, said),
    helped && h('p', { class: 'note', style: 'margin-bottom:12px' }, say('nrf_help')),
    !there && h('p', { class: 'note', style: 'margin-bottom:12px' }, say('nrf_drop')),
    !there && h('div', { class: 'row-flex' }, press, helped && link('nrf_help_open', 'dlss5_help', ''), helped && link('nrf_join', 'fluxer', 'quiet')));
}

/** The DLSS 5 file this card and engine use, while it is not there (`open`: the openNR build); else null. */
function dlss5Wanted() {
  const b = S.boot;
  const f = b?.pc.features;
  if (!b?.chosen || nativeOn() || !f.neural_rendering) return null;
  const open = f.neural_rendering === 'driver';
  // An engine of before runs it on RTX 50 alone.
  if (open && !toml()) return null;
  return (open ? b.open_neural : b.neural_model) ? null : { open };
}
/** What came of a file put in its place: said for long enough to read the step that is left, which is the player's. */
async function dlss5Placed(found) {
  const b = await attempt('boot', { again: false });
  if (b) S.boot = b;
  S.nrFound = found;
  // (Read anew: the build is chosen by itself where the player had not.)
  if (found.open) await loadView(true);
  const chosen = optionById('suspect.neural_rendering_route')?.value === 'opennr';
  toast(['DLSS 5:', found.what === 'made' ? say('nrf_made') : say('nrf_placed', say(`nrf_at_${found.place}`)), found.open && !chosen && say('nrf_open_next')].filter(Boolean).join(' '), false, 12000);
  if (['nvidia', 'graphics'].includes(S.page) && !S.draft) await draw();
}
const NR = { busy: false, last: -Infinity };
/**
 * DLSS 5 by itself: at the start, and when the player comes back to the window (`quick`, once a minute at most: perhaps
 * from downloading it), the file is looked for and put in its place. It speaks only when it did; the button says the rest.
 */
async function dlss5ByItself(quick) {
  const wanted = dlss5Wanted();
  if (!wanted || NR.busy || (S.engine && S.engine.state !== 'idle') || (quick && performance.now() - NR.last < 60000)) return;
  NR.busy = true;
  try {
    const found = await call('nvidia_model_auto', { open: wanted.open, quick });
    if (['placed', 'made'].includes(found?.what)) await dlss5Placed(found);
  } catch {
    // The button says what went wrong.
  } finally {
    NR.busy = false;
    NR.last = performance.now();
  }
}
/** The file, its ZIP or its folder dropped on the window, on any page. Whether it was that: anything else is let by unsaid. */
async function dlss5Dropped(paths) {
  const leaves = paths.map((p) => p.split(/[\\/]/).pop());
  const named = leaves.some((n) => /dlssnr|dlss[ _-]?5/i.test(n));
  // Its very file: another one with DLSS 5 in its name may be a mod for it.
  const itself = leaves.some((n) => /^nvngx_dlssnr\.dll$/i.test(n));
  const wanted = dlss5Wanted();
  if (!wanted) {
    if (itself && S.boot?.pc.features.neural_rendering && (S.boot.neural_model || S.boot.open_neural)) return toast(say('nrf_there')), true;
    return false;
  }
  if (NR.busy) return itself && (toast(say('nrf_looking')), true);
  NR.busy = true;
  try {
    if (named) toast(say('nrf_looking'));
    let found = null;
    for (const path of paths.slice(0, 8)) {
      const now = await call('nvidia_model_take', { path, open: wanted.open });
      if (now.what === 'placed' || now.what === 'already') return await dlss5Placed({ ...now, place: 'given' }), true;
      if (now.what === 'refused' || (now.what === 'failed' && !found)) found = now;
    }
    if (!found) return false;
    toast(found.what === 'refused' ? say(`nrf_refused_${found.why}`, say('nrf_at_given')) : say(found.why ? `nrf_failed_${found.why}` : 'nrf_failed', say('nrf_at_given')), true);
    return true;
  } catch (e) {
    if (named) toast(errorText(e), true);
    return named;
  } finally {
    NR.busy = false;
  }
}
/** What is dropped on any page: DLSS 5's file, or else a mod. The last one dropped is the one that counts. */
let drops = 0;
async function dropped(paths) {
  $('main').classList.remove('is-drop');
  if (!paths?.length || !S.boot) return;
  if (!$('modal').hidden || S.given?.adding || S.given?.batch) return toast(say('mo_later'), true, 5000);
  const turn = ++drops;
  if (!(await dlss5Dropped(paths)) && turn === drops) await modsGive(paths);
}

/** NVIDIA's files, which the player brings. */
function filesPanel() {
  const b = S.boot;
  const n = b.nvidia_files;
  const files = n && n.present === n.total;
  // Named only when some are there: with none, the steps of `files_sub` say what to do.
  const partial = n && n.present > 0 && n.missing.length > 0;
  return b.pc.features.dlss && panel(say('files'), say('files_sub'), n && h('p', { class: files ? 'good' : '', style: 'margin-bottom:12px' }, say('files_state', n.present, n.total)),
    partial && h('p', { class: 'note', style: 'margin-bottom:12px' }, say('files_missing', n.missing.map((m) => m.split('/').pop()).join(', '))),
    !files && !b.chosen && h('p', { class: 'note', style: 'margin-bottom:12px' }, say('files_need_engine')),
    // NVIDIA's release page opens in the player's browser; the launcher downloads nothing (`link`).
    !files && h('div', { class: 'row-flex' }, !b.chosen && btn(say('go_versions'), () => go('versions'), 'primary'), btn(say('files_sdk_page'), () => attempt('open_link', { which: 'streamline' })),
      btn(say('files_zip'), () => addFiles(false), b.chosen ? 'primary' : '', { disabled: !b.chosen }), btn(say('files_folder'), () => addFiles(true), '', { disabled: !b.chosen })));
}

/** Where Intel's files go: the launcher sets no SUSPECT_XESS_PATH, so the engine looks in `xess\` beside its program. */
function xessPanel() {
  const b = S.boot;
  return panel(say('v_xess'), say('xess_note'), b.chosen && h('p', { class: 'path', style: 'margin-bottom:12px' }, `${b.home}\\versions\\${b.chosen}\\xess`),
    b.chosen && btn(say('open_folder'), () => attempt('open_folder', { which: 'versions' }), 'quiet'));
}

PAGES.nvidia = async () => {
  const unlocker = await attempt('mfg_state');
  return [head('nvidia', resetButton('nvidia')), h('div', { class: 'stack' }, capsPanel(), filesPanel(), optionPanels('nvidia', { fg: () => unlockerRow(unlocker) }), driverPanel(), xessPanel())];
};

function vramPanel() {
  const v = cfg().vram;
  const set = (change) => save((c) => change(c.vram));
  const number = (key) => optionRow(say(`vram_${key}`), null, h('input', { type: 'number', min: 0, step: 1, value: v[key], onchange: (e) => set((x) => { x[key] = Math.max(0, Math.round(Number(e.target.value) || 0)); }) }));
  const pick = choice(v.profile, ['auto', 'engine', 'custom'], (p) => say(`vram_${p}`), (p) => saveAndReload((c) => { c.vram.profile = p; }), null);
  const row = optionRow(say('bench_w_profile'), say(`vram_${v.profile}_d`), pick);
  row.firstChild.append(h('div', { class: 'hint' }, say('vram_effective', S.boot.effective_tier)));
  return panel(say('vram'), say('vram_sub'), row,
    v.profile === 'custom' && h('div', null, optionRow(say('vram_guard'), null, h('input', { type: 'checkbox', class: 'switch', checked: v.guard, onchange: (e) => set((x) => { x.guard = e.target.checked; }) })),
      ['target_pct', 'kept_mips_mb', 'stream_budget_mb', 'card_budget_mb', 'inflate_cache_mb'].map(number)));
}

PAGES.performance = async () => {
  const aim = { fps: 'on', stutter: '', vram: '', startup: '', stability: 'warn' };
  return [head('performance', resetButton('performance')), h('div', { class: 'stack' }, optionPanels('performance'), vramPanel(), profilePanel(),
    panel(say('exp'), say('exp_sub'), S.boot.experiments.map((x) => {
      const control = choice(cfg().experiments[x.key], x.values, (v) => (has(`ev_${v}`) ? say(`ev_${v}`) : `${v} ms`), async (v) => {
        row.classList.toggle('set', v !== '');
        await save((c) => {
          if (v) c.experiments[x.key] = v;
          else delete c.experiments[x.key];
        });
      }, say('exp_off'));
      const row = optionRow(say(`x_${x.key}`), say(`xd_${x.key}`), control, x.key in cfg().experiments);
      row.querySelector('.name').append(' ', h('span', { class: `tag ${aim[x.aim]}` }, say(`aim_${x.aim}`)));
      if (x.since) row.querySelector('.name').append(' ', h('span', { class: 'tag' }, say('exp_since', x.since)));
      return row;
    })))];
};

// ---- benchmarks ----

// Whether engine version `v` (1.0.1, 1.0.0-beta.2) is `since` or later; a pre-release comes before its release.
function versionAtLeast(v, since) {
  if (v === since) return true;
  const [core, pre] = String(v || '').split('-');
  const a = core.split('.').map((n) => Number(n) || 0), b = since.split('.').map((n) => Number(n) || 0);
  for (let i = 0; i < 3; i++) if ((a[i] || 0) !== (b[i] || 0)) return (a[i] || 0) > (b[i] || 0);
  return !pre;
}

// ---- the performance profiles (`engine::PROFILES`) ----

// Every switch any profile sets.
const profileKeys = () => [...new Set(S.boot.profiles.flatMap((p) => Object.keys(p.set)))];
// The profile the player's experiments make ("current" with none of them); null for another mix.
function profileNow() {
  const ex = cfg().experiments, keys = profileKeys();
  return S.boot.profiles.find((p) => keys.every((k) => (ex[k] || '') === (p.set[k] || '')))?.key ?? null;
}
// The first engine version that reads all of a profile's switches ('' for every one).
const profileSince = (p) => Object.keys(p.set).map((k) => S.boot.experiments.find((e) => e.key === k)?.since || '').reduce((m, s) => (s && (!m || versionAtLeast(s, m)) ? s : m), '');
const chosenVersion = () => S.boot.engines.find((e) => e.tag === S.boot.chosen)?.version;
// A benchmark side: its profile's switches, and the others empty, so that one the player chose is not in that run.
const profileSide = (p) => Object.fromEntries(profileKeys().map((k) => [k, p.set[k] || '']));
const translates = (p) => 'SUSPECT_SHADER_PACK_101' in p.set;

function profilePanel() {
  const now = profileNow();
  const p = S.boot.profiles.find((x) => x.key === now);
  const since = p ? profileSince(p) : '';
  const pick = (key) => (key ? saveAndReload((c) => {
    for (const k of profileKeys()) delete c.experiments[k];
    Object.assign(c.experiments, S.boot.profiles.find((x) => x.key === key).set);
  }) : draw());
  // A mix that is no profile is said as such in the list, and is not something to pick.
  const row = optionRow(say('bench_w_profile'), now ? say(`pfd_${now}`) : say('pf_custom'), choice(now ?? '', S.boot.profiles.map((x) => x.key), (k) => say(`pf_${k}`), pick, now ? null : say('vram_custom')));
  row.firstChild.append(...[p && Object.keys(p.set).length > 0 && h('div', { class: 'path' }, Object.entries(p.set).map(([k, v]) => `${k}=${v}`).join(' ')),
    p && translates(p) && h('div', { class: 'hint' }, say('pf_prep')),
    since && !versionAtLeast(chosenVersion(), since) && h('div', { class: 'hint warn-t' }, say('pf_old', since))].filter(Boolean));
  return panel(say('pf'), say('pf_sub'), row);
}

/** A figure and its unit, which is said lower. Its order is kept in Arabic too. */
const amount = (text, u = '') => h('bdi', { dir: 'ltr', class: 'num m-amount' }, text, u && text !== '-' && h('span', null, `\u00a0${u.trim()}`));
/** A state in few words, after its dot: 'ok', 'warn', 'bad'; '' for one that is neither. */
const stateText = (level, text) => h('span', { class: 'm-state' }, level && h('i', { class: `dot is-${level}` }), h('span', null, text));

/** The comparison of an engine with suspect.toml: one of Suspect's own options by its variable, which takes
 * the option's own words, two engines, or any other variable of the engine. */
function benchFormToml() {
  // What F9 shows and the controllers do not change the measure.
  const rows = S.view.rows.filter((r) => r.variable && !['monitor', 'controller'].includes(r.group));
  const tags = S.boot.engines.map((e) => e.tag);
  const f = S.form?.later ? S.form : (S.form = { later: true, what: 'option', o: rows[0]?.id, a: '', b: '', name: '', x: '', xa: '', xb: '', ea: tags[0], eb: tags[1] || tags[0], order: 'abba', cache: 'warm', rounds: 1, skip_s: 60, length_s: 180, route: '' });
  const row = rows.find((r) => r.id === f.o);
  const again = (change) => { change(); draw(); };
  const { seg, text, number } = benchRows(f, again);
  const pick = (key, label, values, redraw) => optionRow(label, null, h('select', { onchange: (e) => { f[key] = e.target.value; if (redraw) again(redraw); } }, values.map(([v, t]) => h('option', { value: v, selected: v === f[key] }, t))));
  const words = row ? row.choices.map((w) => [w, wordOf(row, w)]) : [];
  if (row && !words.some(([w]) => w === f.a)) [f.a, f.b] = [row.default, row.choices.find((w) => w !== row.default)];
  const create = async () => {
    const A = { name: 'A', set: {}, engine: '' };
    const B = { name: 'B', set: {}, engine: '' };
    let title = '';
    if (f.what === 'option' && row) { A.set[row.variable] = f.a; B.set[row.variable] = f.b; title = `${optionName(row)}: ${wordOf(row, f.a)} / ${wordOf(row, f.b)}`; }
    if (f.what === 'engine') { A.engine = f.ea; B.engine = f.eb; title = `${f.ea} / ${f.eb}`; }
    if (f.what === 'variable') { const x = f.x.trim().toUpperCase(); A.set[x] = f.xa.trim(); B.set[x] = f.xb.trim(); title = x; }
    const plan = { name: f.name.trim() || title, route: f.route.trim(), variants: [A, B], order: f.order, cache: f.cache, skip_s: f.skip_s, length_s: f.length_s };
    if ((await attempt('bench_new', { plan, rounds: f.rounds })) !== undefined) { S.form = null; draw(); }
  };
  return benchFormPanels([seg('what', say('bench_what'), [['option', say('bench_w_option')], ['engine', say('bench_w_engine')], ['variable', say('bench_w_variable')]]),
    f.what === 'option' && [pick('o', say('bench_option'), rows.map((r) => [r.id, optionName(r)]), () => { f.a = ''; }), pick('a', 'A', words), pick('b', 'B', words)],
    f.what === 'engine' && [pick('ea', `${say('engine')} A`, tags.map((v) => [v, v])), pick('eb', `${say('engine')} B`, tags.map((v) => [v, v]))],
    f.what === 'variable' && [text('x', say('var_name'), 'SUSPECT_…'), text('xa', 'A', say('bench_without')), text('xb', 'B', say('bench_without'))]], { seg, text, number }, f, create);
}

/** The rows of a comparison's form: its choices and boxes, as a page of options has them. */
function benchRows(f, again) {
  return {
    seg: (key, label, values, hint) => optionRow(label, hint, choice(f[key], values.map(([v]) => v), (v) => values.find(([k]) => k === v)[1], (v) => again(() => { f[key] = v; }), null)),
    text: (key, label, ph) => optionRow(label, null, h('input', { type: 'text', value: f[key], maxlength: 120, placeholder: ph || '', oninput: (e) => { f[key] = e.target.value; } })),
    number: (key, label, min, max) => optionRow(say(label), null, h('input', { type: 'number', min, max, value: f[key], onchange: (e) => { f[key] = Math.min(max, Math.max(min, Number(e.target.value) || min)); } })),
  };
}
/** The form in its two parts: what is compared (`what`) and how it is measured. "Create" stays at the foot of the panel. */
const benchFormPanels = (what, { seg, text, number }, f, create, disabled) => [panel(say('bench_new'), null, what),
  panel(say('bench_how'), null, seg('order', say('bench_order'), [['abba', 'ABBA'], ['ab', 'AB']]), seg('cache', say('bench_cache'), [['warm', say('bench_warm')], ['cold', say('bench_cold')]], f.cache === 'cold' && say('bench_cold_note')),
    number('rounds', 'bench_rounds', 1, 6), number('skip_s', 'bench_skip', 0, 600), number('length_s', 'bench_length', 30, 1800), text('name', say('bench_name')), text('route', say('bench_route'), say('bench_route_ph'))),
  h('div', { class: 'g-actions' }, btn(say('bench_create'), create, 'primary', { disabled: !!disabled }))];

function benchForm() {
  const b = S.boot;
  const f = S.form && !S.form.later ? S.form : (S.form = { what: 'switch', x: b.experiments[0].key, v: b.experiments[0].values[0], pa: 'current', pb: 'shader_pack', order: 'abba', cache: 'warm', rounds: 1, skip_s: 60, length_s: 180, name: '', route: '' });
  const pa = b.profiles.find((p) => p.key === f.pa), pb = b.profiles.find((p) => p.key === f.pb);
  // The switches of a profile reach only an engine that reads them (the launcher leaves them out of an older one).
  const since = [pa, pb].filter(Boolean).map(profileSince).reduce((m, s) => (s && (!m || versionAtLeast(s, m)) ? s : m), '');
  const profileOld = f.what === 'profile' && since && !versionAtLeast(chosenVersion(), since);
  const profileSame = f.what === 'profile' && (!pa || !pb || pa === pb);
  const again = (change) => { change(f); draw(); };
  const kit = benchRows(f, again);
  const select = (key, label, values) => optionRow(say(label), null, h('select',{ onchange: (e) => again(() => { f[key] = e.target.value; if (key === 'x') f.v = b.experiments.find((x) => x.key === f.x).values[0]; }) }, values.map(([v, t]) => h('option', { value: v, selected: v === f[key] }, t))));
  const x = b.experiments.find((e) => e.key === f.x);
  const tags = b.engines.map((e) => [e.tag, e.tag]);
  const create = async () => {
    const A = { name: 'A', set: {}, engine: '' };
    const B = { name: 'B', set: {}, engine: '' };
    let title = '';
    if (f.what === 'switch') { B.set[f.x] = f.v; title = say(`x_${f.x}`); }
    if (f.what === 'guard') { A.set.SUSPECT_NV_VRAM_GUARD = '0'; B.set.SUSPECT_NV_VRAM_GUARD = '1'; title = 'VRAM Guard'; }
    if (f.what === 'profile' && pa && pb) { A.set = profileSide(pa); B.set = profileSide(pb); title = `${say(`pf_${pa.key}`)} / ${say(`pf_${pb.key}`)}`; }
    if (f.what === 'engine') { A.engine = f.ea || tags[0]?.[0] || ''; B.engine = f.eb || tags[1]?.[0] || ''; title = `${A.engine} / ${B.engine}`; }
    const plan = { name: f.name.trim() || title, route: f.route.trim(), variants: [A, B], order: f.order, cache: f.cache, skip_s: f.skip_s, length_s: f.length_s };
    if ((await attempt('bench_new', { plan, rounds: f.rounds })) !== undefined) { S.form = null; draw(); }
  };
  const note = (text, warn) => h('p', { class: `note ${warn ? 'warn-t' : ''}` }, text);
  return benchFormPanels([kit.seg('what', say('bench_what'), [['switch', say('bench_w_switch')], ['profile', say('bench_w_profiles')], ['guard', say('bench_w_guard')], ['engine', say('bench_w_engine')]]),
    f.what === 'switch' && select('x', 'bench_w_switch', b.experiments.map((e) => [e.key, say(`x_${e.key}`)])), f.what === 'switch' && x.values.length > 1 && select('v', 'm_change', x.values.map((v) => [v, has(`ev_${v}`) ? say(`ev_${v}`) : `${v} ms`])),
    f.what === 'profile' && [['pa', 'A', pa], ['pb', 'B', pb]].map(([k, l, p]) => optionRow(`${say('bench_w_profile')} ${l}`, p && !profileSame && say(`pfd_${p.key}`), h('select', { onchange: (e) => again(() => { f[k] = e.target.value; }) }, b.profiles.map((p) => h('option', { value: p.key, selected: f[k] === p.key }, say(`pf_${p.key}`)))))),
    f.what === 'engine' && [['ea', 'A'], ['eb', 'B']].map(([k, l], i) => optionRow(`${say('engine')} ${l}`, null, h('select', { onchange: (e) => { f[k] = e.target.value; } }, tags.map(([v, t], at) => h('option', { value: v, selected: f[k] ? f[k] === v : at === i }, t))))),
    f.what === 'profile' && !profileSame && (translates(pa) || translates(pb)) && note(say('pf_prep')),
    profileSame && note(say('pf_same'), true), profileOld && note(say('pf_old', since), true)], kit, f, create, profileOld || profileSame);
}

function benchPanel({ plan, next, results }) {
  const ready = results.some((r) => r.a.runs && r.b.runs);
  // A switch given empty is left out of that side's runs (a profile it is not given): not shown.
  // Each side's build is fixed when the plan is made: its tag and the start of its SHA-256.
  const build = (v) => (v.tag ? `${v.tag} (${(v.exe_sha256 || '').slice(0, 8)})` : v.engine);
  const what = plan.variants.flatMap((v, i) => [h('dt', null, 'AB'[i]), h('dd', { class: 'path' }, [build(v), ...Object.entries(v.set).filter(([, x]) => x !== '').map(([k, x]) => `${k}=${x}`)].filter(Boolean).join(' ') || say('exp_off'))]);
  const cell = (s, key) => (s.runs ? amount(num(s.median, key === 'over_50' ? 0 : 1), unit(key)) : '-');
  const cls = { better: 'ok', worse: 'bad', unclear: '', few: 'warn' };
  return panel(plan.name, plan.route, h('p', { class: 'note' }, `${plan.order.toUpperCase()} · ${say(`bench_${plan.cache}`)} · ${plan.length_s} s${plan.driver ? ` · ${say('pc_driver')} ${plan.driver}` : ''}`), h('dl', { class: 'm-sides' }, what),
    h('div', { class: 'tw' }, h('table', null, h('tr', null, h('th', null, say('bench_run_col')), h('th', { class: 'r' }, say('m_real_fps')), h('th', { class: 'r' }, say('m_low1')), h('th', { class: 'r' }, say('m_p95_ms')), h('th', null, ''), h('th', null, '')),
      plan.runs.map((r, i) => h('tr', null, h('td', { title: r.exe_sha256 ? `${r.engine} · SHA-256 ${r.exe_sha256}` : '' }, `${i + 1} ${'AB'[r.side]}`), h('td', { class: 'r' }, num(r.stats?.avg_fps, 1)), h('td', { class: 'r' }, num(r.stats?.low1_fps, 1)), h('td', { class: 'r' }, amount(num(r.stats?.p95_ms, 1), 'ms')),
        h('td', { class: 'note' }, r.excluded ? stateText('warn', say(`ex_${r.excluded}`)) : r.session ? '' : say('pending')), h('td', { class: 'r' }, r.session && btn(say('bench_again'), async () => { await attempt('bench_again', { id: plan.id, run: i }); draw(); }, 'quiet')))))),
    ready && h('div', { class: 'tw' }, h('table', null, h('tr', null, h('th', null, say('m_metric')), h('th', { class: 'r' }, 'A'), h('th', { class: 'r' }, 'B'), h('th', { class: 'r' }, say('m_change')), h('th', null, say('m_result'))),
      results.map((r) => h('tr', null, h('td', null, say(`m_${r.key}`)), h('td', { class: 'r' }, cell(r.a, r.key)), h('td', { class: 'r' }, cell(r.b, r.key)), h('td', { class: 'r' }, r.a.runs && r.b.runs ? `${r.change_pct > 0 ? '+' : ''}${percent(r.change_pct, 1)}` : '-'), h('td', null, stateText(cls[r.verdict], say(`vd_${r.verdict}`))))))),
    h('div', { class: 'row-flex m-keys' }, next != null ? btn(say('bench_run', next + 1, plan.runs.length), async () => {
      if ((await attempt('bench_run', { id: plan.id })) !== undefined) { Object.assign(prep, { after: '', ended: null }); S.engine = { state: 'preparing', stage: '' }; go('play'); }
    }, '', { disabled: working() || !S.boot.game_ok || !S.boot.chosen }) : stateText('ok', say('bench_complete')),
    btn(say('yes_delete'), async () => {
      if (await ask(say('bench_remove_q'), { yes: say('yes_delete'), danger: true })) { await attempt('bench_remove', { id: plan.id }); draw(); }
    }, 'quiet danger')));
}

// ---- VIrage ----

/** What is chosen for the next run; the engine here is not the one Play takes. */
const virageForm = () => (S.vgForm ??= { engine: nativeOn() || (S.engines && engineBar('classic')) ? 'native' : 'classic', console: 'series-s', kind: 'quick' });
const CONSOLES = { 'series-s': 'Series S', 'series-x': 'Series X' };
const virageKind = (kind) => (kind === 'portwatch' ? 'PortWatch' : say(`vg_k_${kind}`));
const virageName = (r) => `${CONSOLES[r.console]} · ${virageKind(r.kind)} · ${ENGINES[r.engine]}`;
const virageSizes = (console) => (console === 'series-x' ? ['2560 × 1440', '3840 × 2160'] : ['1280 × 720', '1920 × 1080']);
/** Label and value pairs, side by side. */
const facts = (pairs, two) => h('dl', { class: `facts vg-facts${two ? ' is-two' : ''}` }, pairs.map(([k, v]) => [h('dt', null, k), h('dd', null, v)]));

/** A setting of `port.json`, by the name the launcher gives it. */
const VIRAGE_SETTINGS = { console: 'vg_console', render_width: 'vg_render', render_height: 'vg_render', output_width: 'vg_output', output_height: 'vg_output', upscaler: 'o_upscaler',
  upscaler_mode: 'o_upscaler_mode', ray_reconstruction: 'o_ray_reconstruction', frame_generation: 'o_frame_generation', motion_blur: 'o_motion_blur', ray_tracing: 'o_ray_tracing' };
const virageNames = (keys) => [...new Set(keys.split(/[\s,]+/).filter(Boolean).map((k) => (VIRAGE_SETTINGS[k] ? say(VIRAGE_SETTINGS[k]) : k)))].join(', ');

/** The settings the engine says are in effect (`port.json`). */
function virageEffective(v) {
  const s = v?.port || {};
  const size = (k) => (s[`${k}_width`] ? `${s[`${k}_width`]} × ${s[`${k}_height`]}` : '-');
  const fg = { true: say('v_on'), false: say('v_off') }[s.frame_generation];
  return [Object.keys(s).length > 0 && facts([[say('vg_render'), size('render')], [say('vg_output'), size('output')],
    [say('o_upscaler'), [s.upscaler, s.upscaler_mode].filter(Boolean).join(' · ') || '-'], [say('o_frame_generation'), fg || say('vg_fg_unverified')]], true),
  v?.unverified && h('p', { class: 'note' }, say('vg_unverified', virageNames(v.unverified)))];
}

/** The run going on: what it is doing, the pass in flight and what the engine set. */
function virageLive(run, live) {
  const e = S.engine;
  const flying = e.state === 'running';
  const total = live?.passes || (run.kind === 'quick' ? 1 : 7);
  const pass = Math.min(total, Math.max(1, live?.pass || 1));
  const pct = flying ? (total > 1 ? (100 * (pass - 1)) / total : null) : e.percent ?? (e.total ? (100 * e.done) / e.total : null);
  const stage = has(`stage_${e.stage || ''}`) && e.stage ? say(`stage_${e.stage}`) : say('stage_');
  return [h('div', { class: 'progress', role: 'group', 'aria-label': say('vg_running') },
    h('div', { class: 'spread num' }, h('span', { class: 'note' }, flying ? say('vg_flying') : stage), h('span', { class: 'p-pct' }, pct == null ? '' : percent(Math.round(pct)))),
    h('div', { class: `meter${pct == null ? ' is-open' : ''}`, role: 'progressbar', 'aria-label': say('vg_running'), 'aria-valuemin': '0', 'aria-valuemax': '100', 'aria-valuenow': pct == null ? null : Math.round(pct) }, h('i', { style: `width:${pct ?? 0}%` })),
    // Until the engine has drawn, there is nothing it has set to show.
    flying && total > 1 && h('span', { class: 'measure' }, say('vg_pass', num(pass), num(total)))), ...live?.port?.render_width ? virageEffective(live) : []];
}

/** The progress said again where it is; only what changed, for who has it read aloud. */
function virageTell() {
  const at = $('vg-live');
  if (!at || !S.vgRun) return;
  const next = h('div', null, virageLive(S.vgRun, S.vgLive));
  if (at.textContent !== next.textContent || at.querySelector('.meter')?.className !== next.querySelector('.meter').className) at.replaceChildren(...next.childNodes);
}
/** The pass and the settings are in the run's folder: asked for while its page is in sight. */
function virageWatch() {
  clearTimeout(S.vgTimer);
  if (!S.vgRun || S.page !== 'bench') return;
  S.vgTimer = setTimeout(async () => {
    S.vgLive = (await call('virage_status').catch(() => null)) || S.vgLive;
    virageTell();
    virageWatch();
  }, 1500);
}

async function virageStart(f) {
  S.vgRun = { ...f };
  S.vgLive = S.vgExport = null;
  Object.assign(prep, { after: '', ended: null });
  S.engine = { state: 'preparing', stage: 'virage_package', engine: f.engine };
  window.SuspectStage?.engine(S.engine, S.page, true);
  draw();
  if ((await attempt('virage_run', { engine: f.engine, console: f.console, kind: f.kind })) === undefined) {
    S.vgRun = null;
    S.engine = { state: 'idle' };
    window.SuspectStage?.engine({ state: 'cancelled' }, S.page, true);
    draw();
  }
}

const virageCredit = () => h('p', { class: 'note vg-credit' },
  h('button', { type: 'button', class: 'btn quiet', 'data-focus': 'vg-credit', onclick: () => attempt('open_link', { which: 'virage' }) }, 'Powered by VIrage'), ' GPL-3.0-or-later');

function viragePanel() {
  if (S.vgRun) {
    return panel(virageName(S.vgRun), ENGINES[S.vgRun.engine] && `${ENGINE_SHORT[S.vgRun.engine]} ${S.engines?.[S.vgRun.engine]?.version || ''}`,
      h('div', { id: 'vg-live', 'aria-live': 'polite' }, virageLive(S.vgRun, S.vgLive)), virageCredit(),
      h('div', { class: 'g-actions' }, btn(say('cancel'), () => attempt('virage_cancel'), '', { 'data-focus': 'vg-go' })));
  }
  const f = virageForm();
  const pick = (key, values, label) => {
    const seg = choice(f[key], values, label, (v) => { f[key] = v; draw(); }, null);
    seg.setAttribute('data-focus', `vg-${key}`);
    return seg;
  };
  const info = S.engines?.[f.engine];
  const bar = S.engines ? engineBar(f.engine) : '';
  // (as virage.rs, before_virage: from 3.1.0 on, a beta of it too)
  const v = /^v?(\d+)\.(\d+)/.exec(info?.installed ? info.version : '');
  const early = !!v && (+v[1] < 3 || (+v[1] === 3 && +v[2] < 1) || +v[1] >= 2000);
  const why = bar ? whyText(bar) : early ? say('e_virage_old_engine') : info?.old ? say('eng_fail_old_engine') : !S.boot.game_ok ? say('play_no_game') : working() || S.down ? say('e_busy') : '';
  const [render, output] = virageSizes(f.console);
  return panel('VIrage', say('vg_sub'),
    optionRow(say('engine'), !S.engines ? ENGINES[f.engine] : info?.installed ? `${ENGINES[f.engine]} ${info.version}` : whyText(bar || 'no_engine'), pick('engine', S.engines ? ['native', 'classic'] : ['classic'], (v) => ENGINE_SHORT[v])),
    optionRow(say('vg_console'), f.console === 'series-x' && say('vg_x_note'), pick('console', ['series-s', 'series-x'], (v) => CONSOLES[v])),
    optionRow(say('vg_kind'), say(`vg_kd_${f.kind}`), pick('kind', ['quick', 'reference', 'portwatch'], virageKind)),
    facts([[say('vg_render'), render], [say('vg_output'), output], [say('o_frame_generation'), say('v_off')], [say('o_motion_blur'), say('v_off')],
      [say('o_ray_tracing'), say('v_on')]], true),
    h('p', { class: 'note' }, say('o_upscaler'), ': ', say('vg_upscaler_yours')),
    h('p', { class: 'note' }, say('vg_first')), why && h('p', { class: 'note warn-t', role: 'status' }, why), virageCredit(),
    h('div', { class: 'g-actions' }, btn(say('vg_start'), () => virageStart(f), 'primary', { disabled: !!why, 'data-focus': 'vg-go' })));
}

/** A reason of the check, `<code>:<pass, 0 for the whole run>[:<detail>]`, in words. */
function virageReason(reason) {
  const [code, pass, ...rest] = reason.split(':');
  const text = has(`vr_${code}`) ? say(`vr_${code}`, rest.join(':').replace(/(\d)x(\d)/, '$1 × $2')) : reason;
  return pass === '0' ? text : `${say('vg_pass_n', num(Number(pass)))}: ${text}`;
}

async function virageExport(run) {
  if (!run.check?.completed && !(await ask(say('vg_export_q'), { yes: say('vg_export_yes') }))) return;
  const done = await attempt('virage_export', { id: run.id });
  if (!done) return;
  S.vgExport = { id: run.id, ...done };
  await draw();
  $('vg-exported')?.scrollIntoView({ block: 'nearest' });
}

function virageExported(x) {
  return h('div', { id: 'vg-exported', class: 'vg-exported', role: 'status' },
    h('p', null, say('vg_exported', num(x.files.length))), h('p', { class: 'path' }, x.folder),
    h('ul', { class: 'path' }, x.files.map((f) => h('li', null, h('bdi', { dir: 'ltr' }, f)))),
    x.incomplete && h('p', { class: 'note warn-t' }, say('vg_incomplete')), h('p', { class: 'note' }, say('vg_upload')));
}

function virageResult(run) {
  const c = run.check;
  const yes = (on) => stateText(on ? 'ok' : 'warn', say(on ? 'vg_yes' : 'vg_no'));
  const shown = c?.passes.filter((p) => p.verified || p.report) || [];
  const cell = (v, digits) => h('td', { class: 'r' }, v == null ? '-' : num(v, digits));
  // Nothing was flown: there is nothing to take.
  const some = !c || c.reasons.filter((r) => r.startsWith('missing:')).length < c.passes.length;
  // VIrage's own seal, as it writes it: a pass without the preset's speaks for the run, which has none while a pass lacks one.
  const seal = c?.passes.find((p) => p.seal && !p.seal.startsWith('VALIDATED'))?.seal || (c?.passes.every((p) => p.seal) && c.passes[0]?.seal) || '';
  // Its reasons are long: in sight, its head.
  const brief = seal.replace(/\(NON-COMPLIANT:.*\)$/s, '(NON-COMPLIANT)');
  return panel(virageName(run), `${when(run.created)} · ${ENGINE_SHORT[run.engine] || run.engine} ${String(run.version).replace(/^v/, '')}`,
    run.state === 'cut' && h('p', { class: 'note warn-t' }, say('vg_cut')),
    run.error && (run.error === 'cancelled' ? h('p', { class: 'note' }, say('e_cancelled')) : h('p', { class: 'note warn-t' }, errorText(run.error))),
    facts([[say('vg_completed'), yes(c?.completed)], [say('vg_validated'), yes(c?.validated)], [say('vg_seal'), seal ? h('bdi', { dir: 'ltr' }, brief) : '-'], ['PortWatch', stateText('', say('vg_unconfirmed'))]]),
    brief !== seal && h('details', { class: 'fold' }, h('summary', null, say('vg_seal_full')), h('bdi', { dir: 'ltr' }, seal)),
    /frame generation not verified .*access denied/.test(seal) && h('p', { class: 'note' }, say('vg_seal_fg')),
    c && !c.validated && c.reasons.length > 0 && h('details', { class: 'vg-why', open: c.completed }, h('summary', null, say('vg_why')), h('ul', null, c.reasons.map((r) => h('li', null, virageReason(r))))),
    shown.length > 0 && h('div', { class: 'tw vg-table' }, h('table', null, h('tr', null, h('th', null, say('vg_col_pass')), h('th', { class: 'r' }, say('m_real_fps')), h('th', { class: 'r' }, say('m_low1')), h('th', { class: 'r' }, say('vg_p99')), h('th', { class: 'r' }, say('vg_stutters')), h('th', { class: 'r' }, '> 50 ms'), h('th', null, '')),
      shown.map((p) => h('tr', null, h('td', { title: p.seal }, `${p.number} `, h('bdi', { dir: 'ltr' }, p.name), !p.verified && h('div', { class: 'note warn-t' }, say('vg_not_verified'))),
        cell(p.avg_fps, 1), cell(p.low1_fps, 1), cell(p.p99_ms, 2), cell(p.stutters, 0), cell(p.over_50, 0),
        h('td', { class: 'r' }, p.report && btn(say('vg_report'), () => attempt('virage_report', { id: run.id, pass: p.number }), 'quiet', { 'aria-label': `${say('vg_report')}, ${say('vg_pass_n', num(p.number))}` })))))),
    shown.length > 0 && h('p', { class: `note ${c.fg === 'on' ? 'warn-t' : ''}` }, say(`vg_fg_${c.fg}`)),
    ...virageEffective(run),
    some && h('div', { class: 'row-flex m-keys' }, btn(say('vg_export'), () => virageExport(run), '', { disabled: working(), 'data-focus': `vg-export-${run.id}` })),
    S.vgExport?.id === run.id && virageExported(S.vgExport));
}

/** VIrage's part of the page: what starts a run or follows it, and the runs kept. */
async function virageParts() {
  const [runs, live] = await Promise.all([attempt('virage_list'), call('virage_status').catch(() => null)]);
  if (live) {
    S.vgRun ??= { engine: live.engine, console: live.console, kind: live.kind };
    S.vgLive = live;
  }
  const done = (runs || []).filter((r) => r.state !== 'running');
  virageWatch();
  return [viragePanel(), done.length > 0 && virageResult(done[0]),
    done.length > 1 && h('details', { class: 'vg-older', open: S.vgOlder, ontoggle: (e) => { S.vgOlder = e.target.open; } }, h('summary', null, say('vg_older', num(done.length - 1))), h('div', { class: 'stack m-list' }, done.slice(1).map(virageResult)))];
}

/** VIrage for both engines; the A/B comparison is Classic's alone. */
PAGES.bench = async () => {
  const virage = await virageParts();
  if (nativeOn()) return [head('bench'), h('div', { class: 'stack m-list' }, virage)];
  const list = (await attempt('bench_list')) || [];
  const form = toml() ? (await loadView()) && benchFormToml() : S.boot.chosen && benchForm();
  return [head('bench'), h('div', { class: 'stack m-list' }, virage, h('p', { class: 'note' }, say('bench_sub')), form || null, list.length ? list.map(benchPanel) : h('section', { class: 'panel state is-empty' }, icon('bench'), h('p', { class: 'note' }, say('bench_empty'))))];
};

// ---- saved games and storage ----

async function savesDo(what, id, question, danger) {
  if (question && !(await ask(question, { danger, yes: say(danger ? 'yes_delete' : what === 'start_over' ? 'saves_start_over' : 'v_use') }))) return;
  if ((await attempt('saves_do', { native: nativeOn(), what, id: id || '' })) !== undefined) toast(say('done'));
  draw();
}

/** Puts the saved games of one engine (`from`) in the place of the other's (`to`), each `[engine, its saved games]`.
 * Asked first where some are replaced, and warned of when those are the newer ones. */
async function savesBring([from, theirs], [to, ours], yes) {
  if (ours.length) {
    const newer = ours[0].modified > theirs[0].modified;
    const warning = newer ? ` ${say('ns_newer', ENGINES[to], when(ours[0].modified), ENGINES[from], when(theirs[0].modified))}` : '';
    if (!(await ask(say('ns_q', ENGINES[from], ENGINES[to]) + warning, { danger: newer, yes }))) return;
  }
  if ((await attempt('saves_do', { native: to === 'native', what: 'bring', id: '' })) !== undefined) {
    if (ours.length) toast(say('ns_done', ENGINES[to], say('ns_before', ENGINES[from])), false, 9000);
    else toast(say('done'));
  }
  draw();
}

/** The title of a part of the library, with what is done to the whole of it at its far end. */
const partHead = (title, ...actions) => h('div', { class: 'lib-head' }, h('h2', null, title), actions.some(Boolean) && h('div', { class: 'row-flex' }, actions));
/** A part that is one thing to do: its name and its words on one side, its button on the other. */
const rowPanel = (...parts) => {
  const el = panel(...parts);
  el.classList.add('is-row');
  return el;
};

/** The copies by the day they were made, the newest first. What the launcher made after a session is said in the
 * window's language; the others have the name they were given. */
function copiesPanel(s) {
  const now = new Date();
  const day = (d) => new Date(d.getFullYear(), d.getMonth(), d.getDate()).getTime();
  const named = (d) => {
    if (day(d) === day(now)) return say('saves_today');
    if (day(d) === day(new Date(now.getFullYear(), now.getMonth(), now.getDate() - 1))) return say('saves_yesterday');
    const text = d.toLocaleDateString(locale(), { dateStyle: 'full' });
    return text.charAt(0).toLocaleUpperCase(locale()) + text.slice(1);
  };
  const [here, there] = nativeOn() ? [ENGINES.native, ENGINES.classic] : [ENGINES.classic, ENGINES.native];
  const row = (c) => {
    const played = c.kind === 'played';
    // The name the program gives the copy it makes before `bring` (saves.rs, BROUGHT).
    const name = c.kind === 'safety' && c.name === "Before bringing the other engine's games" ? say('ns_before', there) : c.name;
    const asked = played ? `${say('saves_played')}, ${when(c.created)}` : name;
    return h('tr', null, h('td', null, played ? say('saves_played') : h('bdi', null, name), c.kind === 'safety' && h('span', { class: 'tag' }, say('saves_auto'))),
      h('td', { class: 'note' }, new Date(c.created * 1000).toLocaleTimeString(locale(), { timeStyle: 'short' })), h('td', { class: 'r note' }, say(c.slots === 1 ? 'saves_slots_1' : 'saves_slots', c.slots)),
      h('td', { class: 'r lib-use' }, btn(say(played ? 'saves_back' : 'v_use'), () => savesDo('restore', c.id, say('saves_q_use', asked)), '', { title: say('saves_use') })),
      h('td', { class: 'r' }, btn(say('yes_delete'), () => savesDo('delete_copy', c.id, say('saves_q_copy', asked), true), 'quiet danger')));
  };
  const days = new Map();
  for (const c of s.copies) {
    const at = new Date(c.created * 1000);
    if (!days.has(day(at))) days.set(day(at), [h('tr', null, h('th', { colspan: 5, scope: 'colgroup' }, named(at)))]);
    days.get(day(at)).push(row(c));
  }
  return panel(S.engines ? `${say('saves_copies')} \u00b7 ${here}` : say('saves_copies'), say('saves_copies_sub'), copyFailed(s),
    days.size ? h('div', { class: 'tw' }, h('table', null, [...days.values()].map((rows) => h('tbody', null, rows)))) : h('p', { class: 'note' }, say('saves_no_copies')));
}

const copyFailed = (s) => s.failed && h('ul', { class: 'checks' }, h('li', { class: 'warn-c' }, icon('warn'), h('span', null, say('saves_play_failed', whyFailed(s.failed).replace(/[.\u3002]$/, '')))));

PAGES.saves = async () => {
  // Those of the engine in use. The other one's are only read, to put them here when the player asks.
  const s = (await attempt('saves_list', { native: nativeOn() })) || { slots: [], copies: [], other: [] };
  const [here, there] = nativeOn() ? [ENGINES.native, ENGINES.classic] : [ENGINES.classic, ENGINES.native];
  const found = (await call('saves_elsewhere').catch(() => null)) || [];
  const pick = async (options) => take(await T.dialog.open(options));
  const take = async (path) => {
    if (!path || (await attempt('saves_do', { native: nativeOn(), what: 'import', id: path })) === undefined) return;
    // It is a copy like the others, and nothing changes in the game until it is chosen: asked at once.
    const made = (await attempt('saves_list', { native: nativeOn() }))?.copies.find((c) => !s.copies.some((o) => o.id === c.id));
    if (made && (await ask(say('saves_q_use', made.name), { yes: say('v_use') }))) return savesDo('restore', made.id);
    toast(say('done'));
    draw();
  };
  const [ours, others] = [[nativeOn() ? 'native' : 'classic', s.slots], [nativeOn() ? 'classic' : 'native', s.other]];
  const other = s.other.length > 0 && rowPanel(there, say('ns_sub', there, here, when(s.other[0].modified)),
    h('div', { class: 'row-flex' },
      btn(say('ns_bring', there), () => savesBring(others, ours, say('ns_bring', there)), s.slots.length ? '' : 'primary', { disabled: gameBusy(), 'data-focus': 'other-saves' }),
      s.slots.length > 0 && btn(say('ns_send', there), () => savesBring(ours, others, say('ns_send', there)), '', { disabled: gameBusy() })));
  // Those of other ports, which are only read: they come as a copy, and the player says whether to use it.
  const outside = panel(say('so_title'), say('so_sub'), found.map((o) => optionRow(o.name, [`${say(o.slots === 1 ? 'saves_slots_1' : 'saves_slots', o.slots)} \u00b7 ${when(o.modified)}`, h('span', { class: 'lib-line' }, h('bdi', { class: 'path', dir: 'ltr' }, o.path))],
    btn(say('so_bring'), () => take(o.path), '', { disabled: gameBusy(), 'data-focus': `saves-${o.path}` }))), h('p', { class: 'note' }, say(found.length ? 'so_more' : 'so_none', say('saves_import'))));
  // Always in sight, at the foot of the panel.
  const keys = h('div', { class: 'g-actions' }, btn(say('saves_keep'), async () => {
    const name = await dialog(say('saves_copy_name'), { input: '' });
    if (name != null) await savesDo('keep', name);
  }, 'primary', { disabled: !s.slots.length }), btn(say('saves_import_zip'), () => pick({ filters: [{ name: 'ZIP', extensions: ['zip'] }] }), 'quiet'), btn(say('saves_import'), () => pick({ directory: true }), 'quiet'),
    btn(say('open_folder'), () => attempt('open_folder', { which: 'saves', native: nativeOn() }), 'quiet', { 'data-focus': 'saves-open' }));
  if (!s.slots.length && !s.copies.length) return [head('saves'), h('div', { class: 'stack lib' },
    h('section', { class: 'panel state is-empty' }, icon('saves'), h('span', { class: 'eyebrow' }, here), h('b', null, say('saves_none').replace(/[.。]$/, '')), h('p', { class: 'note' }, say('saves_copies_sub')), copyFailed(s)), other, outside, keys)];
  return [head('saves'), h('div', { class: 'stack lib' },
    panel(null, null, partHead(`${say('saves_now')} \u00b7 ${here}`, s.slots.length > 0 && btn(say('saves_start_over'), () => savesDo('start_over', '', say('saves_q_start')), 'quiet')),
      s.slots.length ? h('div', { class: 'tw' }, h('table', null, s.slots.map((x) => h('tr', null, h('td', null, h('bdi', null, x.name)), h('td', { class: 'note' }, when(x.modified)), h('td', { class: 'r note' }, bytes(x.bytes)), h('td', { class: 'r' }, btn(say('yes_delete'), () => savesDo('delete_slot', x.id, say('saves_q_slot', x.name), true), 'quiet danger')))))) : h('p', { class: 'note' }, say('saves_none'))),
    other, outside, copiesPanel(s), keys)];
};

/** A folder: where it is, what is said of it, the ways to it, and what is done with it. */
const folderRow = (path, note, links, ...actions) => optionRow(say('st_folder'), [h('bdi', { class: 'path' }, path), note && h('span', { class: 'lib-line' }, note), h('span', { class: 'row-flex lib-links' }, links)], h('div', { class: 'row-flex' }, actions));

PAGES.storage = async () => {
  const s = await attempt('storage_state', { measure: !!S.measured, native: nativeOn() });
  if (!s) return [head('storage')];
  const act = async (what, path = '', question, danger) => {
    if (question && !(await ask(question, { danger, yes: say(danger ? 'yes_delete' : 'st_restore') }))) return;
    const r = await attempt('storage_do', { what, path });
    if (r !== undefined) toast(/^\d+$/.test(r || '') ? say('st_freed', bytes(Number(r))) : say('done'));
    await reload();
    draw();
  };
  const place = (name, p) => optionRow(name, h('bdi', { class: 'path' }, p.path), h('span', { class: 'lib-size num' }, !p.exists ? say('st_empty') : p.bytes == null ? '' : bytes(p.bytes)));
  const settings = toml() && !nativeOn() ? s.settings_toml : s.settings;
  return [head('storage'), h('div', { class: 'stack lib' },
    cachePanel(btn(say('st_measure'), () => { S.measured = true; S.cache = null; draw(); }, 'quiet')),
    rowPanel(say('st_virage'), say('st_virage_sub'), h('div', { class: 'row-flex' }, h('span', { class: 'lib-size num' }, s.virage.bytes ? bytes(s.virage.bytes) : say('st_empty')),
      btn(say('st_delete'), () => act('purge_virage', '', say('st_q_virage'), true), 'quiet danger', { disabled: working() || !s.virage.bytes }))),
    h('section', { class: 'panel' }, place(say('st_saves'), s.saves), place(say('st_settings'), settings)),
    !nativeOn() && panel(say('st_backups'), say('st_backups_sub'), folderRow(s.backups, null,
      [btn(say('st_move'), async () => { const p = await T.dialog.open({ directory: true }); if (p) await saveAndReload((c) => { c.backups_dir = p; }); }, 'quiet'), btn(say('open_folder'), () => attempt('open_folder', { which: 'backups' }), 'quiet')],
      btn(say('st_restore'), async () => { const p = await T.dialog.open({ defaultPath: s.backups, filters: [{ name: 'ZIP', extensions: ['zip'] }] }); if (p) await act('restore', p, say('st_q_restore')); }), btn(say('st_backup'), () => act('backup'), 'primary'))),
    rowPanel(say('st_driver'), say('st_driver_sub'), btn(say('st_delete'), () => act('purge_driver', '', say('st_q_driver'), true), 'quiet danger', { disabled: working() })))];
};

// ---- versions ----

// A check never installs software. The selected engine and launcher have
// different install paths even if their recommended versions share a tag.
const releases = { checking: false, changing: false, pending: false, lastError: '', installing: false };
const releaseBusy = () => releases.checking || releases.changing || releases.installing || Boolean(S.down);
const gameBusy = () => working() || !!S.boot.busy || !!S.boot.running;
const recommended = () => S.update?.manifest?.engines?.find(e => e.tag === S.update?.engine_tag);
// Cache only against the specific release object. Boot, channel and installation
// changes invalidate the quote. The backend checks the local DLLs, never the UI.
let runtimeQuotes = new WeakMap();
const engineInstalled = release => S.boot.engines.some(e => e.tag === release.tag);
async function runtimeBytes(release) {
  if (!release?.runtime || engineInstalled(release)) return 0;
  let quote = runtimeQuotes.get(release);
  if (!quote) {
    quote = { extra:null };
    runtimeQuotes.set(release,quote);
    quote.done = call('runtime_bytes',{tag:release.tag}).then(n => {
      if (Number.isSafeInteger(n) && n >= 0) quote.extra = n;
    }).catch(() => { /* Keep the possible download visible even if inspection failed. */ });
  }
  await quote.done;
  return quote.extra;
}
const packageSize = n => n >= 2**20 && n < 2**30 ? num(n / 2**20, n < 100 * 2**20 ? 1 : 0)+' MB' : bytes(n);
function releaseSizeText(release) {
  const engine = packageSize(release.size);
  if (!release.runtime) return engine;
  if (engineInstalled(release)) return '';
  const extra = runtimeQuotes.get(release)?.extra;
  if (extra == null) return say('v_libs_maybe', engine, packageSize(release.runtime.size));
  if (extra === 0) return say('v_libs_ready', engine);
  return packageSize(release.size+extra)+' · '+say('v_libs_split', engine, packageSize(extra));
}
function resetReleases() {
  runtimeQuotes = new WeakMap();
  S.update = null;
  S.updateError = '';
  releases.pending = false;
  releases.lastError = '';
}
function syncReleases() {
  if (['versions', 'news'].includes(S.page) || (S.page === 'play' && !S.boot.chosen)) draw();
  else {
    $('vs-update')?.replaceChildren(...updateNotice());
    foldNotices();
    nav();
  }
}
/** The launcher and the engine newer than those here, by tag; '' for none. An engine that is installed but not chosen is no news. */
function newer() {
  const launcher = S.update?.launcher_newer && S.update.manifest.launcher;
  const engine = recommended() || S.boot.engine_online;
  // SUSPECT NATIVE: one newer than the one installed. One to install for the first time says so under its name.
  const native = S.update?.native_newer && nativeOffer() === 'update' && S.update.manifest.native;
  return { launcher: launcher ? launcher.tag || launcher.version : '', engine: engine && !engineInstalled(engine) && !classicBarred() ? engine.tag : '', native: native ? native.tag || native.version || '' : '' };
}
/** One quiet line on the first page for what is newer. Closed, it stays away until there is another version. */
function updateNotice() {
  if (gameBusy() || S.down || releases.installing) return [];
  const all = newer(), closed = cfg().update_closed || {};
  // Nor one older than the one closed: without the list, the launcher's own engine is the newest it knows.
  const plain = (tag) => String(tag || '').replace(/^v/, '');
  const unseen = (tag, shut) => (tag === shut || (shut && versionAtLeast(plain(shut), plain(tag).split('-')[0])) ? '' : tag);
  const launcher = unseen(all.launcher, closed.launcher);
  // Without an engine the big button gets it.
  const engine = S.boot.chosen ? unseen(all.engine, closed.engine) : '';
  const native = unseen(all.native, closed.native);
  if (!launcher && !engine && !native) return [];
  const text = [launcher && engine ? say('v_news_both', launcher, engine) : launcher ? say('v_news_launcher', launcher) : engine && say('v_news_engine', engine), native && say('v_news_native', native)].filter(Boolean).join(' \u00b7 ');
  return [h('div', { class: 'vs-notice', role: 'status' }, h('span', { dir: 'auto' }, text),
    btn(say('v_news_see'), async () => { await go('versions'); document.querySelector(launcher || engine ? '.vu-card' : '[data-action=native_update]')?.scrollIntoView({ block: 'center' }); }),
    h('button', { type: 'button', class: 'vs-notice-x', 'aria-label': say('close'), title: say('close'), onclick: async () => {
      $('vs-update')?.replaceChildren();
      foldNotices();
      await save((c) => { c.update_closed = { launcher: launcher || closed.launcher || '', engine: engine || closed.engine || '', native: native || closed.native || '' }; });
    } }, '×'))];
}
/** `known`: after an install, with the list the program already has while that one counts. */
async function checkUpdates(quiet = false, known = false) {
  if (!S.boot.updates_configured || releaseBusy()) return;
  const channel = cfg().channel;
  releases.checking = true;
  resetReleases();
  syncReleases();
  try {
    const next = await call('update_check', { known });
    if (!Array.isArray(next?.manifest?.engines)) throw 'manifest_wrong';
    if (cfg().channel !== channel || next.manifest.channel !== channel) throw 'manifest_changed';
    S.update = next;
    // The list says which SUSPECT NATIVE there is: what is offered is read again with it.
    S.engines = (await readEngines()) || S.engines;
    await runtimeBytes(recommended());
  } catch (e) {
    const error = String(e?.message ?? e);
    if (error.split(':')[0] === 'channel_unpublished') releases.pending = true;
    else {
      S.updateError = error;
      if (!quiet) toast(errorText(e), true);
    }
  } finally {
    releases.checking = false;
    syncReleases();
  }
}
function downPanel() {
  if (!S.down) return null;
  const { what, done, total } = S.down;
  const pct = total > 0 ? Math.min(100, Math.max(0, done * 100 / total)) : 0;
  // The pace and the time left are the backend's measures; two seconds without a message and they are no longer true.
  const fresh = S.down.at && Date.now() - S.down.at < 2000;
  const pace = [fresh && S.down.rate != null && say('rate_per_s', bytes(S.down.rate)), fresh && eta(S.down.eta_s)].filter(Boolean).join(' \u00b7 ');
  // The same card as the preparation's: what and how far, the bar, and what was measured.
  return h('div', { id: 'down', class:'vu-progress progress' },
    h('div', { class:'spread num' }, h('span', { class:'note' }, say('downloading', what)), h('span', { class:'p-pct' }, total > 0 ? percent(Math.floor(pct)) : '')),
    h('div', { class:`meter${total > 0 ? '' : ' is-open'}`, role:'progressbar', 'aria-label':say('downloading', what),
      'aria-valuemin':'0', 'aria-valuemax':'100','aria-valuenow':total ? Math.round(pct) : null },
      h('i', { style:'width:'+pct+'%' })),
    h('div', { class:'spread' }, h('span', { class:'measure num' }, [total > 0 ? bytes(done)+' / '+bytes(total) : bytes(done), pace].filter(Boolean).join(' \u00b7 ')),
      btn(say('cancel'), () => attempt('cancel_download'), 'quiet', { disabled:total>0 && done>=total })));
}
/** The download, said again in the card that is there: its key is not another one at each message, which lost a press
 * begun on the one before and the keyboard's place on it. */
function tellDown() {
  const at = $('down'), next = at && downPanel();
  if (!next) return;
  for (const s of ['.note', '.p-pct', '.measure']) at.querySelector(s).textContent = next.querySelector(s).textContent;
  const bar = at.querySelector('.meter'), now = next.querySelector('.meter');
  bar.className = now.className;
  for (const a of ['aria-label', 'aria-valuenow']) now.hasAttribute(a) ? bar.setAttribute(a, now.getAttribute(a)) : bar.removeAttribute(a);
  bar.firstChild.style.width = now.firstChild.style.width;
  at.querySelector('.btn').disabled = next.querySelector('.btn').disabled;
}
/** What an engine update does to the shaders the player has; '' when it is not known. */
function shadersText(release) {
  const kept = S.update?.shaders?.[release?.tag];
  return kept == null ? '' : say(kept ? 'v_shaders_kept' : 'v_shaders_again');
}
function compatibleRelease(release) {
  return !release?.min_launcher || versionAtLeast(S.boot.version, release.min_launcher.replace(/^v/, ''));
}
async function installRelease(method, release) {
  if (!release || releaseBusy()) return;
  if (gameBusy()) { toast(say('e_running'), true); return; }
  const launcher = method === 'launcher_update';
  const pinned = method === 'engine_download';
  if (!launcher && !pinned && !compatibleRelease(release)) { toast(say('e_launcher_old'), true); return; }
  const args = launcher || pinned ? {} : { tag:release.tag };
  const looked = !!S.update;
  let again = false;
  releases.installing = true;
  releases.lastError = '';
  const extra = launcher ? 0 : await runtimeBytes(release);
  const total = extra == null || (!launcher && engineInstalled(release)) ? 0 : release.size + extra;
  S.down = {what:(launcher ? say('v_launcher') : say('engine'))+' '+(release.tag || release.version), done:0, total};
  draw();
  try {
    await call(method, args);
    resetReleases();
    await reload();
    await refreshChecks();
    again = looked;
    toast(say('done'));
  } catch (e) {
    const error = String(e?.message ?? e);
    if (['manifest_changed','manifest_expired','no_release'].includes(error.split(':')[0])) resetReleases();
    releases.lastError = error;
    toast(errorText(e), true);
  } finally {
    S.down = null;
    releases.installing = false;
    draw();
  }
  // What else is newer: the list went with what was installed, and the other card lost its button.
  if (again) await checkUpdates(true, true);
}
/** SUSPECT NATIVE alone, installed or updated when the player asks for it in Versions. Classic and the saved games stay as they are. */
async function nativeUpdate() {
  if (releaseBusy()) return;
  if (gameBusy()) { toast(say('e_running'), true); return; }
  const looked = !!S.update;
  let again = false;
  releases.installing = true;
  releases.lastError = '';
  S.down = { what: ENGINES.native, done: 0, total: S.update?.manifest?.native?.size || 0, native: true };
  draw();
  try {
    await call('native_update');
    resetReleases();
    await reload();
    await refreshChecks();
    again = looked;
    toast(say('done'));
  } catch (e) {
    const error = String(e?.message ?? e);
    if (error.split(':')[0] === 'no_release') resetReleases();
    releases.lastError = error;
    toast(errorText(e), true);
  } finally {
    S.down = null;
    releases.installing = false;
    draw();
  }
  if (again) await checkUpdates(true, true);
}
/** The SUSPECT NATIVE from before the last update, in place of the one there: it was kept, so nothing is downloaded, and the newer one is kept the same way. */
async function nativeBack() {
  const { before, version } = S.engines.native;
  if (releaseBusy() || gameBusy() || !await ask(say('v_q_back', before, version), { yes: say('v_back', before) })) return;
  await localChange('native_back');
  // (One that had come to harm is gone, and with it the button.)
  S.engines = (await readEngines()) || S.engines;
  draw();
}
/** The launcher and then SUSPECT NATIVE with one press. The launcher that opens again does the second half (`nativeNext`): the settings tell it, with the version that asked. */
async function updateBoth() {
  if (releaseBusy()) return;
  if (gameBusy()) { toast(say('e_running'), true); return; }
  await save((c) => { c.native_next = S.boot.version; });
  await installRelease('launcher_update', S.update.manifest.launcher);
  // (Only where it failed: else the settings are the new launcher's by now.)
  if (releases.lastError) await save((c) => { c.native_next = ''; });
}
/** Once, and never by the launcher that asked: there again, it was not replaced. */
async function nativeNext() {
  const from = cfg().native_next;
  if (!from) return;
  await save((c) => { c.native_next = ''; });
  if (from === S.boot.version || nativeOffer() !== 'update') return;
  await go('versions');
  await nativeUpdate();
}
async function getEngine() {
  if (releaseBusy() || S.boot.chosen) return;
  if (!S.update && S.boot.updates_configured && !S.boot.engine_online) await checkUpdates(true);
  if (releaseBusy() || S.boot.chosen) return;
  const candidate = recommended();
  if (candidate && compatibleRelease(candidate)) return installRelease('engine_install', candidate);
  if (S.boot.engine_online && !candidate) return installRelease('engine_download', S.boot.engine_online);
  go('versions');
}
async function switchChannel(channel) {
  if (releaseBusy() || cfg().channel === channel) return;
  releases.changing = true;
  resetReleases();
  draw();
  try {
    await save(c => { c.channel = channel; });
    await reload();
  } finally {
    releases.changing = false;
  }
  if (cfg().channel === channel) await checkUpdates();
  else draw();
}
function updateCard(launcher) {
  const b=S.boot, m=S.update?.manifest;
  const main=launcher ? m?.launcher : recommended();
  const fallback= !launcher && !main && b.engine_online;
  const release=main || fallback;
  const current=launcher ? (b.label || b.version) : b.chosen;
  const available=!!release && (launcher ? S.update.launcher_newer : (!current || !!fallback || S.update.engine_newer));
  const incompatible=available && !launcher && !fallback && !compatibleRelease(release);
  const restart=launcher || (available && !fallback && !!current);
  const action=launcher ? 'launcher_update' : fallback ? 'engine_download' : restart ? 'engine_update' : 'engine_install';
  const title=say(launcher?'v_launcher':'engine');
  const label=say(restart ? 'v_restart' : 'v_get');
  const tag=release?.tag || release?.version;
  return h('section',{class:'panel vu-card'+(available ? ' vu-available' : ''), 'data-component':launcher?'launcher':'engine'},
    h('div',{class:'vu-text'},h('h2',null,title,' ',h('bdi',{class:'tag'},current || say('v_not_installed'))),
    h('p',{class:'hint'},say(launcher?'v_launcher_only':'v_engine_only')),
    available && h('div',{class:'vu-target'},h('bdi',null,tag),release.size>0 && (launcher || !engineInstalled(release)) &&
      h('span',{class:'note num vu-size'},launcher ? packageSize(release.size) : releaseSizeText(release))),
    incompatible && h('p',{class:'note'},say('e_launcher_old')),
    available && !launcher && shadersText(release) && h('p',{class:'note vu-shaders'},shadersText(release))),
    available && btn(label,()=>installRelease(action,release), 'primary',
      {disabled:releaseBusy() || gameBusy() || incompatible,'data-action':action,'aria-label':title+' · '+label}),
    !available && m && h('p',{class:'note vu-outcome'},say(current && (launcher ? !!m.launcher :
      m.engines.length>0 && S.update.engine_newer===false) ? 'v_up_to_date' : 'v_no_package')));
}
function updateControls() {
  const b=S.boot;
  return h('section',{class:'panel vu-hub'},
    h('div',{class:'spread'},
      h('div',null,h('h2',null,say('v_updates')),h('bdi',{class:'note'},'GitHub · DKSus17/Suspect')),
      b.updates_configured && btn(say(releases.checking ? 'v_checking' : 'v_github'),()=>checkUpdates(), 'primary',
        {id:'vu-check',disabled:releaseBusy()})),
    b.updates_configured && optionRow(say('v_channel'),null,h('div',{class:'seg'},
      ['stable','experimental'].map(c=>h('button',{type:'button','aria-pressed':String(cfg().channel===c),
        disabled:releaseBusy(),onclick:()=>switchChannel(c)},say('v_'+c))))),
    b.preview_mode && h('p',{class:'note'},say('v_demo_updates')),
    h('div',{'aria-live':'polite',class:'vu-result'},
      !b.updates_configured && h('p',{class:'note'},say('v_not_configured')),
      releases.pending && h('p',{class:'note',id:'vu-pending'},say('v_unpublished')),
      S.updateError && h('p',{class:'badt'},errorText(S.updateError)),
      releases.lastError && h('p',{class:'badt'},errorText(releases.lastError)),
      gameBusy() && h('p',{class:'note'},say('e_running'))),
    // SUSPECT NATIVE's download is said beside its own row.
    !S.down?.native && downPanel(),
    S.update?.launcher_newer && S.update.manifest.launcher && nativeOffer()==='update' && optionRow(say('v_both'),say('v_both_about'),
      btn(say('v_restart'),updateBoth,'primary',{disabled:releaseBusy() || gameBusy(),'data-action':'update_both'})),
    h('div',{class:'vu-grid'},updateCard(false),updateCard(true)));
}
async function localChange(command,args) {
  if (releaseBusy() || gameBusy()) return;
  const looked = !!S.update;
  let again = false;
  releases.changing = true;
  draw();
  try {
    const done = await attempt(command,args);
    if (done !== undefined) {
      resetReleases();
      await reload();
      await refreshChecks();
      again = looked;
      if (['engine_add_local', 'native_back'].includes(command)) toast(say('done'));
    }
  } finally { releases.changing = false; draw(); }
  if (again) await checkUpdates(true, true);
}
PAGES.versions = async () => {
  const b=S.boot;
  const disabled = releaseBusy() || gameBusy();
  const add=async options=>{
    if (disabled) return;
    const path = await T.dialog.open(options);
    if (path) await localChange('engine_add_local',{path});
  };
  const extras=(S.update?.manifest?.engines || []).filter(e=>e.tag!==S.update.engine_tag && !b.engines.some(i=>i.tag===e.tag));
  const engineRelease=recommended();
  // A package bundled with the launcher can be offered even without a signed channel.
  const bundled=b.engine_online;
  if (bundled && engineRelease && bundled.tag!==engineRelease.tag && !extras.some(e=>e.tag===bundled.tag)
    && !b.engines.some(e=>e.tag===bundled.tag)) extras.push(bundled);
  for (const release of [engineRelease || bundled, ...extras]) await runtimeBytes(release);
  // The versions below are Classic's; SUSPECT NATIVE has one, and the one before it to go back to.
  const enginesPanel=S.engines&&panel(say('engine'),null,Object.keys(ENGINES).map(k=>{
    const version=!S.engines[k].installed?say('v_not_installed'):String(k==='classic'&&b.chosen||S.engines[k].version||'').replace(/^(?=\d)/,'v');
    const use=S.engines.active===k?h('span',{class:'tag on'},say('v_in_use')):
      btn(say('v_use'),()=>pickEngine(k),'',{disabled:disabled||!!engineBar(k),'data-engine':k,'aria-label':ENGINES[k]+' \u00b7 '+say('v_use')});
    // The program has a SUSPECT NATIVE to fetch for this card: the first one, or one newer than the one here.
    const offer=k==='native'&&nativeOffer();
    const get=offer&&btn(say(offer==='install'?'v_install':'v_update'),nativeUpdate,offer==='install'?'primary':'',
      {disabled,'data-action':'native_update','data-focus':'native-update','aria-label':ENGINES[k]+' \u00b7 '+say(offer==='install'?'v_install':'v_update')});
    const back=k==='native'&&S.engines[k].before&&btn(say('v_back',S.engines[k].before),nativeBack,'quiet',
      {disabled,'data-action':'native_back','aria-label':ENGINES[k]+' \u00b7 '+say('v_back',S.engines[k].before)});
    // "Use" and "In use" have one place, whichever the row has.
    const row=optionRow(ENGINES[k],say('eng_'+k+'_about'),h('div',{class:'row-flex'},back,get,(!get||offer==='update')&&h('span',{class:'lib-use'},use)));
    const next=offer&&S.update?.manifest?.native;
    if(next) row.querySelector('.hint').append(h('div',{class:'note num'},[next.tag||next.version,next.size>0&&packageSize(next.size)].filter(Boolean).join(' \u00b7 ')));
    if(k==='native'&&S.down?.native) {row.classList.add('has-down');row.append(downPanel());}
    const barred=engineBar(k)&&engineBar(k)!=='no_engine';
    row.querySelector('.name').append(...[!barred&&k==='classic'&&h('span',{class:'tag'},say('eng_safe')),version&&h('bdi',{class:'tag'},version)].filter(Boolean).flatMap(t=>[' ',t]));
    if(engineBar(k)&&engineBar(k)!=='no_engine') row.querySelector('.hint').append(h('div',{class:'badt'},whyText(engineBar(k))));
    return row;
  }));
  const localPanel=panel(null,null,
    partHead(S.engines?say('v_installed')+' \u00b7 '+ENGINES.classic.replace(' ','\u00a0'):say('v_installed'),
      btn(say('v_add_folder'),()=>add({directory:true}),'quiet',{disabled}),
      btn(say('v_add_zip'),()=>add({filters:[{name:'ZIP',extensions:['zip']}]}),'quiet',{disabled})),
    b.engines.length ? h('div',{class:'tw'},h('table',null,b.engines.map(e=>h('tr',null,
      h('td',null,h('bdi',null,e.tag)),
      h('td',null,h('span',{class:'tag'},say('v_'+(['signed','official'].includes(e.source)?e.source:'local'))),
        e.tag.includes('-') && h('span',{class:'tag warn'},say('v_prerelease'))),
      h('td',{class:'note'},when(e.installed)),
      h('td',{class:'lib-use'},e.tag===b.chosen ? h('span',{class:nativeOn()?'tag':'tag on'},say(nativeOn()?'v_picked':'v_in_use')) :
        btn(say('v_use'),()=>localChange('engine_select',{tag:e.tag}),'',{disabled})),
      h('td',{class:'r'},
        btn(say('v_remove'),async()=>{
          if(await ask([say('v_q_remove',e.tag),b.mods.radio.includes(e.tag)&&say('v_q_radio')].filter(Boolean).join(' '),{yes:say('yes_delete'),danger:true})) await localChange('engine_remove',{tag:e.tag});
        },'quiet danger',{disabled})))))) :
      h('p',{class:'note'},say('v_not_installed')));
  return [head('versions'),h('div',{class:'stack lib'},
    b.update_failed && h('div',{class:'callout'},say('v_failed',b.update_failed)),
    classicNotice(),
    enginesPanel,
    localPanel,
    updateControls(),
    extras.length>0 && panel(say('v_other_versions'),null,extras.map(e=>optionRow(
      e.tag,!compatibleRelease(e)?say('e_launcher_old'):[releaseSizeText(e),shadersText(e),words(e.notes)].filter(Boolean).join(' · '),
      btn(say('v_install'),()=>installRelease(e===bundled?'engine_download':'engine_install',e),'',
        {disabled:disabled||!compatibleRelease(e),'data-engine':e.tag})))),
    )];
};

// ---- diagnostics ----

function chart(values) {
  const W = 1000, H = 174, L = 62, B = 168;
  const sorted = [...values].sort((a, b) => a - b);
  const max = sorted[sorted.length - 1] || 1;
  const top = Math.min(max, Math.max(50, 2 * sorted[Math.floor(sorted.length * 0.97)]));
  const x = (i) => L + ((W - L) * i) / Math.max(1, values.length - 1);
  const y = (v) => B - ((B - 8) * Math.min(v, top)) / top;
  const NS = 'http://www.w3.org/2000/svg';
  const el = (tag, attrs, text) => {
    const n = document.createElementNS(NS, tag);
    for (const [k, v] of Object.entries(attrs)) n.setAttribute(k, v);
    if (text) n.textContent = own(text);
    return n;
  };
  const svg = el('svg', { viewBox: `0 0 ${W} ${H}`, preserveAspectRatio: 'none', role: 'img', 'aria-label': say('d_curve') });
  const marks = [0, 16.7, 33.3, top].filter((v, i, a) => v <= top && (i === 3 || v < top * 0.9) && a.indexOf(v) === i);
  for (const v of marks) svg.append(el('line', { x1: L, x2: W, y1: y(v), y2: y(v), class: 'c-grid', 'stroke-width': 1, 'vector-effect': 'non-scaling-stroke' }));
  const line = values.map((v, i) => `${i ? 'L' : 'M'}${x(i).toFixed(1)} ${y(v).toFixed(1)}`).join('');
  const fill = el('linearGradient', { id: 'c-fill', x1: 0, x2: 0, y1: 0, y2: 1 });
  fill.append(el('stop', { offset: 0, class: 'c-fill-top' }), el('stop', { offset: 1, class: 'c-fill-end' }));
  svg.append(fill, el('path', { d: `${line}L${W} ${B}L${L} ${B}Z`, class: 'c-area', fill: 'url(#c-fill)' }), el('path', { d: line, class: 'c-line', 'stroke-width': 2, 'vector-effect': 'non-scaling-stroke' }));
  values.forEach((v, i) => { if (v > top) svg.append(el('path', { d: `M${x(i) - 9} 8h18l-9-8z`, class: 'c-over' })); });
  const cross = el('line', { y1: 0, y2: B, class: 'c-cross', 'stroke-width': 1, 'vector-effect': 'non-scaling-stroke', visibility: 'hidden' });
  svg.append(cross);
  const tip = h('div', { class: 'tip', hidden: true });
  // In hundredths of the drawing's height, which the page gives: each figure stays at its line.
  const labels = marks.map((v) => h('span', { class: 'c-mark num', style: `top:${(100 * y(v)) / H}%` }, num(v)));
  const dot = h('i', { class: 'c-dot', hidden: true });
  const box = h('div', { class: 'chart', dir: 'ltr' }, labels, svg, dot, tip);
  box.addEventListener('pointermove', (e) => {
    const r = svg.getBoundingClientRect();
    const i = Math.min(values.length - 1, Math.max(0, Math.round((((e.clientX - r.left) / r.width) * W - L) / ((W - L) / Math.max(1, values.length - 1)))));
    cross.setAttribute('x1', x(i));
    cross.setAttribute('x2', x(i));
    cross.setAttribute('visibility', 'visible');
    tip.hidden = dot.hidden = false;
    dot.style.left = `${(100 * x(i)) / W}%`;
    dot.style.top = `${(100 * y(values[i])) / H}%`;
    tip.textContent = `${num(values[i], 1)} ms · ${num(1000 / (values[i] || 1))} FPS`;
    tip.style.left = `${Math.min(89, Math.max(11, (100 * x(i)) / W))}%`;
  });
  box.addEventListener('pointerleave', () => { tip.hidden = dot.hidden = true; cross.setAttribute('visibility', 'hidden'); });
  return box;
}

const unit = (key) => (key.endsWith('_ms') ? ' ms' : ['vram', 'shared'].includes(key) ? ' MB' : '');
const digits = (key) => (['vram', 'shared', 'draws'].includes(key) ? 0 : 1);

async function sessionPanel(s) {
  const m = s.summary;
  const rows = [];
  const add = (key, v) => { if (v != null && v !== 0) fact(rows, say(`m_${key}`), amount(num(v, digits(key)), unit(key))); };
  // The three a session is judged by go first, as figures; the rest is the list below.
  const figures = [['real_fps', realFps(s)], ['low1', s.stats?.low1_fps], ['p95_ms', s.stats?.p95_ms]].filter(([, v]) => v != null && v !== 0).map(([key, v]) => stat(say(`m_${key}`), amount(num(v, digits(key)), unit(key))));
  add('world_fps', m.world_fps); add('presented_fps', m.presented_fps); add('low01', s.stats?.low01_fps); add('mean_ms', s.stats?.mean_ms); add('p99_ms', s.stats?.p99_ms);
  add('prep_ms', m.prep_ms); add('gpu_ms', m.gpu_ms); add('gpu_wait_ms', m.gpu_wait_ms); add('draws', m.draws); add('shared', m.shared_peak_mb);
  fact(rows, say('m_hitches'), num(m.hitches_100));
  let curve = null;
  try { curve = await call('session_curve', { id: s.id }); } catch { /* said below */ }
  const pct = m.vram_budget_mb ? Math.round((100 * m.vram_peak_mb) / m.vram_budget_mb) : 0;
  const report = (await attempt('report_text', { id: s.id })) || '';
  // (Measuring, DRED and asynchronous compute are turned on and off with SUSPECT CLASSIC in use: with SUSPECT NATIVE no switch of theirs is there.)
  const advice = [badEnd(s) && causeText(causeOf(s)), ...adviceOf(s)].filter(Boolean), unmeasured = nativeOn() || ofNative(s) ? 'd_no_curve_native' : 'd_no_curve';
  return [
    panel(`${when(s.id)} · ${s.engine}`, `${say(`end_${s.outcome}`)}${m.device_error ? ` · ${m.device_error}` : ''}`,
      h('div', { class: 'stats m-figures' }, figures),
      m.vram_budget_mb > 0 && h('div', { class: 'm-memory' }, h('div', { class: 'spread note num' }, h('span', null, say('d_memory', num(m.vram_peak_mb), num(m.vram_budget_mb), pct)), stateText({ ok: 'ok', tight: 'warn', over: 'bad' }[s.vram_state] || '', say(`mem_${s.vram_state}`))), h('div', { class: `meter ${s.vram_state}` }, h('i', { style: `width:${Math.min(100, pct)}%` }))),
      advice.length > 0 && h('ul', { class: 'checks' }, advice.map((text) => h('li', { class: 'warn-c' }, icon('info'), text))),
      h('dl', { class: 'facts is-two' }, rows)),
    panel(say('d_curve'), curve?.length ? say('d_curve_note') : say(unmeasured), curve?.length > 1 && chart(curve)),
    panel(say('d_share'), say('d_share_sub'), h('div', { class: 'row-flex' }, copyButton(report), btn(say('d_zip'), () => makeZip(false)), btn(say('d_zip_dump'), async () => { if (await ask(say('d_q_dump'), { yes: say('d_zip') })) await makeZip(true); }, 'quiet')), report && h('pre', { class: 'm-text' }, report))];
}

function copyButton(text) {
  return btn(say('d_copy_report'), async () => {
    await navigator.clipboard.writeText(text);
    toast(say('copied'));
  }, 'primary');
}
async function makeZip(dump) {
  if (await attempt('report_make', { dump })) {
    toast(say('d_zip_made'));
    attempt('open_folder', { which: 'reports' });
  }
}

/** A setting of a session: an option of suspect.toml by its id, or a row of the earlier engines. */
const settingWord = (key, word) => (OPTION_TEXT[key] ? wordOf(optionById(key) || { id: key }, word) : value(word));

function comparePanel(c, two) {
  const mark = (l) => (l.change_pct == null || l.higher_is_better == null || Math.abs(l.change_pct) < 1 ? '' : (l.change_pct > 0) === l.higher_is_better ? 'good' : 'badt');
  const show = (l, v) => amount(num(v, digits(l.key)), unit(l.key));
  return panel(say('d_compare'), `A: ${when(two[0])} · B: ${when(two[1])}`, h('div', { class: 'tw' }, h('table', null, h('tr', null, h('th', null, say('m_metric')), h('th', { class: 'r' }, 'A'), h('th', { class: 'r' }, 'B'), h('th', { class: 'r' }, say('m_change'))),
    c.lines.map((l) => h('tr', null, h('td', null, say(`m_${l.key}`)), h('td', { class: 'r' }, show(l, l.a)), h('td', { class: 'r' }, show(l, l.b)), h('td', { class: `r ${mark(l)}` }, l.change_pct == null ? '-' : `${l.change_pct > 0 ? '+' : ''}${percent(l.change_pct, 1)}`))),
    c.different.map(([k, a, b]) => h('tr', null, h('td', { class: 'note' }, has(`o_${k}`) ? say(`o_${k}`) : has(`x_${k}`) ? say(`x_${k}`) : nameOf(k)), h('td', { class: 'r note' }, a ? settingWord(k, a) : '-'), h('td', { class: 'r note' }, b ? settingWord(k, b) : '-'), h('td'))))));
}

PAGES.diag = async () => {
  const all = (await attempt('session_list')) || [];
  const open = all.find((s) => s.id === S.open) || all[0];
  S.picked = new Set([...S.picked].filter((id) => all.some((s) => s.id === id)));
  const two = [...S.picked].sort((a, b) => a - b);
  const compared = two.length === 2 ? await attempt('session_compare', { a: two[0], b: two[1] }) : null;
  const log = S.log;
  return [head('diag'), h('div', { class: 'stack m-list' },
    !all.length ? h('section', { class: 'panel state is-empty' }, icon('diag'), h('span', { class: 'eyebrow' }, say('d_sessions')), h('b', null, say('d_none').replace(/[.。]$/, ''))) : panel(say('d_sessions'), all.length > 1 ? say('d_compare_hint') : null, [h('div', { class: 'tw m-sessions' }, h('table', null, h('tr', null, h('th'), h('th', null, say('d_when')), h('th', null, say('d_engine')), h('th', { class: 'r' }, say('m_real_fps')), h('th', { class: 'r' }, say('m_low1')), h('th', { class: 'r' }, say('d_minutes')), h('th', null, say('d_end'))),
      all.map((s) => h('tr', { class: `pick ${s === open ? 'sel' : ''}`, onclick: () => { S.open = s.id; draw(); } }, h('td', null, h('input', { type: 'checkbox', checked: S.picked.has(s.id), 'aria-label': say('d_compare'), onclick: (e) => { e.stopPropagation(); if (S.picked.has(s.id)) S.picked.delete(s.id); else { if (S.picked.size === 2) S.picked.delete([...S.picked][0]); S.picked.add(s.id); } draw(); } })),
        h('td', null, h('span', { class: 'm-when' }, whenShort(s.id)), s.label && h('span', { class: 'note' }, ` ${s.label}`)), h('td', null, s.engine), h('td', { class: 'r' }, num(realFps(s), 1)), h('td', { class: 'r' }, num(s.stats?.low1_fps, 1)), h('td', { class: 'r' }, num(s.summary.minutes, 1)), h('td', null, stateText(['crash', 'gpu', 'error'].includes(s.outcome) ? 'bad' : '', say(`end_${s.outcome}`))))))),
    S.picked.size > 0 && h('div', { class: 'm-keys' }, btn(say('d_forget'), async () => {
      if (!(await ask(say('d_forget_q'), { yes: say('d_forget'), danger: true }))) return;
      await attempt('session_forget', { ids: [...S.picked] });
      S.picked.clear();
      draw();
    }, 'quiet danger'))]),
    compared && comparePanel(compared, two), open && (await sessionPanel(open)),
    !open && panel(say('d_share'), say('d_share_sub'), btn(say('d_zip'), () => makeZip(false), 'primary')),
    !nativeOn() && h('section', { class: 'panel' }, toggle('measure', 'd_measure', 'd_measure_sub'), toggle('dred', 'd_dred', 'd_dred_sub'),
      optionRow(say('stable'), S.boot.stable ? say('stable_sub', when(S.boot.stable)) : say('stable_none'), S.boot.stable ? btn(say('stable_go'), backToStable, '', { disabled: working() }) : h('span'))),
    panel(say('d_log'), log?.name, h('div', { class: 'row-flex' }, btn(say('d_log_read'), async () => { S.log = await attempt('log_problems') || { lines: [] }; draw(); }), btn(say('open_folder'), () => attempt('open_folder', { which: 'logs' }), 'quiet')), log && (log.lines.length ? h('pre', { class: 'm-text' }, log.lines.join('\n')) : h('p', { class: 'note' }, stateText('ok', say('d_log_none'))))))];
};

// ---- mods ----

async function refreshMods() {
  await reload();
  if (S.page === 'mods') await draw(false);
}

/** The menu that an earlier launcher put into SUSPECT CLASSIC's version: this one only turns it off and on. */
function oldMenuPanel() {
  const { menu } = S.boot.mods;
  if (!menu || nativeOn()) return null;
  return rowPanel(say('old_menu'), say('old_menu_sub'), btn(say(menu === 'on' ? 'old_menu_off' : 'old_menu_on'), async () => {
    if ((await attempt('old_menu', { tag: S.boot.chosen, on: menu !== 'on' })) !== undefined) toast(say(menu === 'on' ? 'old_menu_is_off' : 'old_menu_is_on'));
    await refreshMods();
  }, '', { disabled: gameBusy(), 'data-focus': 'old-menu', 'aria-label': `${say(menu === 'on' ? 'old_menu_off' : 'old_menu_on')}: ${say('old_menu')}` }));
}

/** The first names of a list, and how many more there are. */
const firsts = (list) => [...list.slice(0, 6), ...(list.length > 6 ? [`+${num(list.length - 6)}`] : [])].join(', ');
const gameCode = () => (S.boot.running || S.engine.state === 'running' ? 'running' : 'busy');

/** The keyboard goes on from this control, in sight. */
function modsFocus(name) {
  const el = document.querySelector(`[data-focus="${CSS.escape(name)}"]`);
  el?.focus({ preventScroll: true });
  el?.scrollIntoView?.({ block: 'nearest' });
}

/** Everything that was dropped or picked. Each ZIP, 7z or rar is a mod of its own, and what else comes with them is one
 * more: they go one after another, each as if it came alone, and what became of them is said at the end (`said`).
 * `batch`: those that wait (`left`) and what became of the others (`said`). */
async function modsGive(paths) {
  const packed = paths.filter((p) => /\.(zip|7z|rar)$/i.test(p)), rest = paths.filter((p) => !packed.includes(p));
  const [first, ...left] = [...packed.map((p) => [p]), ...(rest.length ? [rest] : [])];
  await modsGiven(first, '', false, left.length ? { left, said: [] } : null);
}
/** One of several is over: `one` has what was `done`, its `error`, or neither when the player left it out. */
async function modsNext(batch, one) {
  batch.said.push(one);
  S.given = null;
  const next = batch.left.shift();
  if (next) return modsGiven(next, '', false, batch);
  S.given = { said: batch.said };
  await draw(false);
  $('mods-given')?.focus({ preventScroll: true });
  $('mods-given')?.scrollIntoView?.({ block: 'nearest' });
}
const givenName = (paths) => firsts(paths.map((p) => p.split(/[\\/]/).pop()));
/** The page is left with some of several still to go: they are not added, and that is said. (One that is being added says so itself.) */
function modsLeft() {
  const g = S.given;
  if (!g?.batch) return;
  const { said, left } = g.batch, names = (list) => list.map((o) => givenName(o.paths)).join(', ');
  const added = said.filter((o) => o.done), out = [...said.filter((o) => !o.done), ...(g.adding ? [] : [g]), ...left.map((paths) => ({ paths }))];
  toast([added.length > 0 && say('mo_in', names(added)), out.length > 0 && say('mo_out', names(out))].filter(Boolean).join(' '), out.length > 0);
}

/** What was dropped or picked: looked at first, and added at once when it neither replaces nor leaves out anything.
 * Otherwise `S.given` is what the page shows instead of the place to drop: `wait`, `error`, `bases` to choose from, or
 * the `look` to say yes to. `card`: it is shown whatever it says. `batch`: it is one of several ([`modsGive`]). */
async function modsGiven(paths, base = '', card = false, batch = null) {
  if (S.given?.adding) return;
  if (S.page !== 'mods') await go('mods');
  if (S.page !== 'mods') return;
  const mine = S.given = { wait: true, paths, batch };
  const show = async (given) => {
    if (S.given !== mine) return;
    if (batch && given.error !== undefined) return modsNext(batch, { paths, error: given.error });
    S.given = { ...given, batch };
    await draw(false);
    $('mods-given')?.focus({ preventScroll: true });
    $('mods-given')?.scrollIntoView?.({ block: 'nearest' });
  };
  if (gameBusy()) return show({ error: gameCode() });
  await draw(false);
  try {
    const look = await call('mods_look', { paths, base });
    if (S.given !== mine) return;
    if (look.bases.length) await show({ paths, name: look.name, bases: look.bases });
    else if (card || look.replaces.length || look.kept.length || look.skipped.length || look.outside || look.loader) await show({ paths, base, look });
    else await modsAdd({ paths, base, look, batch }, false);
  } catch (e) {
    await show({ error: e });
  }
}
async function modsAdd(given, replace) {
  const mine = S.given = { ...given, adding: true };
  await draw(false);
  let done, error;
  try {
    done = await call('mods_add', { paths: given.paths, base: given.base, replace });
  } catch (e) {
    error = e;
  }
  let here = S.given === mine;
  if (here && !given.batch) S.given = null;
  // The folder changed between the look and this: it is looked at again, and the player decides.
  if (here && !replace && ['mods_replace', 'mods_choose'].includes(String(error?.message ?? error).split(':')[0])) {
    S.given = null;
    return modsGiven(given.paths, given.base, true, given.batch);
  }
  if (here && given.batch) {
    await reload();
    if (S.given === mine) return modsNext(given.batch, { paths: given.paths, done, error });
    // The page was left meanwhile, which said all of it but this one.
    here = false;
  }
  if (error !== undefined && !here) toast(errorText(error), true);
  if (done) toast([say('mo_added'), done.replaces.length > 0 && say('mo_replaced', firsts(done.replaces.map((r) => r.file)))].filter(Boolean).join(' '), false, done.replaces.length ? 9000 : 5000);
  await reload();
  if (here && error !== undefined) S.given = { error };
  if (S.page !== 'mods') return;
  await draw(false);
  const next = error !== undefined ? $('mods-given') : document.querySelector(`[data-focus="${CSS.escape(`mod-${done.id}`)}"]`);
  next?.focus({ preventScroll: true });
  next?.scrollIntoView?.({ block: 'nearest' });
}
/** The first time in the folder of downloads; after that Windows opens it where the last one was taken from. */
async function modsPick(options) {
  let known = false;
  try { known = !!localStorage.getItem('vs.mods.picked'); } catch {}
  const defaultPath = known ? undefined : await T.path.downloadDir().catch(() => undefined);
  const picked = await T.dialog.open({ ...options, defaultPath });
  if (!picked?.length) return;
  try { localStorage.setItem('vs.mods.picked', '1'); } catch {}
  await modsGive([picked].flat());
}

/** "Mod 2 of 5", of several given at once. */
const nthMod = ({ batch }) => batch && say('mo_nth', num(batch.said.length + 1), num(batch.said.length + 1 + batch.left.length));
/** The place to drop a mod, and the two ways to it without dropping. */
function modsZone() {
  // (An error is said over it, and it stays as it is.)
  const wait = !!(S.given?.wait || S.given?.adding), off = wait || gameBusy(), none = !S.boot.mods.mods.length;
  const words = (key) => h('p', { class: 'note' }, say(key));
  return h('section', { class: `panel state is-empty mo-zone${none ? '' : ' is-low'}`, 'aria-busy': wait ? 'true' : null }, icon('mods'), h('b', { role: wait ? 'status' : null }, wait ? [nthMod(S.given), say('mo_wait')].filter(Boolean).join(' · ') : say('mo_drop')),
    gameBusy() ? !S.given?.error && h('p', { class: 'note' }, errorText(gameCode())) : words('mo_drop_t'), none && words('mo_empty'),
    h('div', { class: 'row-flex' }, btn(say('mo_add'), () => modsPick({ multiple: true, filters: [{ name: 'ZIP, 7Z, RAR, ASI, DLL', extensions: ['zip', '7z', 'rar', 'asi', 'dll', 'ini', 'json', 'toml', 'cfg'] }] }), 'primary', { disabled: off, 'data-focus': 'mo-add' }),
      btn(say('mo_folder'), () => modsPick({ directory: true }), 'quiet', { disabled: off, 'data-focus': 'mo-folder' }), btn(say('mo_open'), () => attempt('open_folder', { which: 'mods' }), 'quiet', { 'data-focus': 'mo-open' })));
}
const closeGiven = async () => {
  if (S.given?.batch) return modsNext(S.given.batch, { paths: S.given.paths });
  S.given = null;
  await draw(false);
  document.querySelector('[data-focus="mo-add"]')?.focus({ preventScroll: true });
};
/** Why what was given is not a mod to add, over the place to drop another. */
function modsError(e) {
  const page = pageThere('nvidia') && !nativeOn() ? 'nvidia' : 'graphics';
  return h('div', { class: 'callout bad', role: 'alert', id: 'mods-given', tabindex: -1 }, h('span', { dir: 'auto' }, errorText(e)),
    h('div', { class: 'row-flex' }, String(e?.message ?? e) === 'mods_nvidia' && btn(say(`nav_${page}`), () => go(page)), btn(say('close'), closeGiven, 'quiet')));
}
/** What became of several given at once. */
function modsSaid(said) {
  const added = said.filter((o) => o.done).length;
  const line = ({ paths, done, error }) => {
    const level = done ? 'ok' : error === undefined ? 'info' : 'block';
    const why = done ? done.replaces.length > 0 && say('mo_replaced', firsts(done.replaces.map((r) => r.file))) : error === undefined ? say('mo_skip') : errorText(error);
    return h('li', { class: `${level}-c` }, icon(level), h('span', { dir: 'auto' }, h('bdi', null, givenName(paths)), why && `: ${why}`));
  };
  return h('section', { class: 'panel mo-card', id: 'mods-given', tabindex: -1, role: 'status' }, h('h2', null, [added > 0 && say('mo_in', num(added)), added < said.length && say('mo_out', num(said.length - added))].filter(Boolean).join(' ')),
    h('ul', { class: 'checks' }, said.map(line)), h('div', { class: 'row-flex' }, btn(say('close'), closeGiven, 'quiet')));
}
/** Which folder of it, or what it does and leaves out: nothing is copied until the player says so. */
function modsCard(g) {
  const { look } = g, busy = g.adding || gameBusy();
  const card = (...parts) => h('section', { class: 'panel mo-card', id: 'mods-given', tabindex: -1, role: 'group', 'aria-label': look?.name || g.name, 'aria-describedby': 'mods-says', onkeydown: (e) => { if (e.key === 'Escape' && !g.adding) closeGiven(); } }, h('h2', null, h('bdi', null, look?.name || g.name)), g.batch && h('p', { class: 'note' }, nthMod(g)), parts);
  // The folders above, when they are the same for all, are not said on each one.
  let up = 0;
  if (g.bases) for (let at; (at = g.bases[0].indexOf('/', up) + 1) && g.bases.every((b) => b.startsWith(g.bases[0].slice(0, at)));) up = at;
  if (g.bases) return card(h('p', { class: 'sub', id: 'mods-says' }, say('mo_which')),
    h('div', { class: 'row-flex mo-bases' }, g.bases.map((b) => btn(h('bdi', null, b.slice(up)), () => modsGiven(g.paths, b, false, g.batch), '', { disabled: busy }))), h('div', { class: 'row-flex' }, btn(say('cancel'), closeGiven, 'quiet')));
  const line = (level, text, ...more) => h('li', { class: `${level}-c` }, icon(level), h('span', { dir: 'auto' }, text, more));
  const left = (why, key) => { const files = look.skipped.filter((s) => s.why === why).map((s) => s.file); return files.length > 0 && line('info', say(key, firsts(files))); };
  const stuck = look.loader && S.boot.mods.menu === 'on', scripts = look.files.filter((f) => /\.(js|py)$/i.test(f));
  return card(h('p', { class: 'sub' }, say('mo_files', num(look.files.length))), h('ul', { class: 'checks', id: 'mods-says' },
    look.replaces.length > 0 && line('warn', say('mo_replaces', firsts(look.replaces.map((r) => (r.of && r.of !== r.file ? `${r.file} (${r.of})` : r.file))))),
    look.kept.length > 0 && line('info', say('mo_kept', firsts(look.kept))),
    scripts.length > 0 && line('info', say('mo_scripts', firsts(scripts))),
    left('program', 'mo_programs'), left('nvidia', 'mo_nvidia'), left('off', 'mo_asleep'), look.outside > 0 && line('info', say('mo_outside', num(look.outside))),
    look.loader && line('warn', say('mo_loader')), stuck && line('block', errorText('mods_old_menu'))),
    h('div', { class: 'row-flex' }, btn(say('mo_put'), () => modsAdd(g, true), `primary${g.adding ? ' is-loading' : ''}`, { disabled: busy || stuck }),
      stuck && btn(say('old_menu_off'), async () => { await attempt('old_menu', { tag: S.boot.chosen, on: false }); await refreshMods(); $('mods-given')?.focus({ preventScroll: true }); }, '', { disabled: busy }),
      btn(say('cancel'), closeGiven, 'quiet', { disabled: !!g.adding })));
}

/** How a library fared the last time the game ran, as its records say; "" is that they say nothing of it. */
function lastText(last, name) {
  if (last.state === 'loaded') return stateText('ok', say('mo_loaded'));
  if (last.state === 'left') return stateText('', say('mo_handed', last.file));
  if (last.state !== 'failed') return stateText('', say('mo_nodata'));
  const why = last.needs ? say('mo_needs', last.needs) : has(`mo_why_${last.error}`) ? say(`mo_why_${last.error}`) : say('mo_why', last.error);
  return stateText('bad', say('mo_failed', [nameOf(last.file) !== name && nameOf(last.file), why].filter(Boolean).join(': ')));
}
function modRow(m) {
  const off = gameBusy();
  const remove = async () => {
    if (!(await ask(say('mo_q_remove', m.name), { yes: say('mo_remove'), danger: true }))) return;
    const at = S.boot.mods.mods.findIndex((o) => o.id === m.id);
    const kept = await attempt('mods_remove', { id: m.id });
    if (kept !== undefined) toast(kept ? say('mo_removed') : say('done'));
    await refreshMods();
    // To the one that took its place, or the last.
    const left = S.boot.mods.mods, next = left[Math.min(at, left.length - 1)];
    modsFocus(next ? `mod-${next.id}` : 'mo-add');
  };
  const turn = async (e) => {
    const still = await attempt('mods_set', { id: m.id, on: e.target.checked });
    if (still?.length) toast(say('mo_shared', firsts(still)), false, 7000);
    await refreshMods();
  };
  return h('div', { class: 'opt' }, h('div', null, h('div', { class: 'name' }, h('bdi', null, m.name)), h('div', { class: 'hint' }, m.on ? lastText(m.last, m.name) : stateText('', say('mo_off')),
    m.missing.length > 0 && h('span', { class: 'lib-line' }, stateText('warn', say('mo_missing', firsts(m.missing)))))),
    h('div', { class: 'row-flex' }, btn(say('mo_remove'), remove, 'quiet danger', { disabled: off, 'aria-label': say('mo_remove_it', m.name) }),
      h('input', { type: 'checkbox', class: 'switch', checked: m.on, disabled: off, onchange: turn, 'aria-label': say('mo_load', m.name), 'data-focus': `mod-${m.id}` })));
}
/** What is in one version's own folder, which goes with it when it is updated. */
const elsewherePanel = (e) => rowPanel(say('mo_there', e.tag), say('mo_there_t', firsts(e.mods)), btn(say('mo_bring'), async () => {
  const r = await attempt('mods_bring', { tag: e.tag });
  if (r) toast([r.moved.length > 0 && say('mo_brought', firsts(r.moved)), r.left.length > 0 && say('mo_stayed', firsts(r.left))].filter(Boolean).join(' ') || say('done'), false, r.left.length ? 9000 : 5000);
  await refreshMods();
  modsFocus(r?.moved.length ? 'mo-refresh' : `bring-${e.tag}`);
}, '', { disabled: gameBusy(), 'data-focus': `bring-${e.tag}`, 'aria-label': `${say('mo_bring')}: ${say('mo_there', e.tag)}` }));
function unlockerPanel() {
  const { unlocker } = S.boot.mods;
  if (nativeOn() || !(unlocker || S.boot.mfg_unlocker?.there)) return null;
  return rowPanel(say('o_mfg_unlocker'), lastText(unlocker?.last || {}, unlocker?.file), btn(say('nav_nvidia'), () => go('nvidia')));
}

/** The keys that SUSPECT NATIVE leaves to mods, and whose controls the keyboard and the mouse have: lines of its own menu's file,
 * which it reads since 3.2.0. */
async function nativeKeysPanel() {
  if (!nativeSince('3.2.0')) return null;
  const view = await call('native_options').catch(() => null);
  const row = (id, control) => {
    const { value, choices } = view.rows.find((r) => r.id === id), [name, about] = nativeOption(id);
    const set = (to) => nativeDo('native_options_change', { changes: [{ key: id, value: to }] });
    const el = control(value, set, choices);
    el.dataset.focus = `keys-${id}`;
    return optionRow(name, about, el, !!value);
  };
  const leave = (value, set) => h('input', { type: 'checkbox', class: 'switch', checked: value === '0', onchange: (e) => set(e.target.checked ? '0' : '') });
  const whose = { truekeys: 'TrueKeys', suspect: 'Suspect', external: say('mo_keys_other') };
  return view && panel(say('mo_keys', ENGINES.native), say('mo_keys_sub'), h('fieldset', { class: 'o-rows', disabled: gameBusy() || view.running }, row('mod_keys', leave), row('f10_key', leave),
    row('pc_controls', (value, set, choices) => choice(value || 'truekeys', choices, (w) => whose[w] || w, set, null))));
}

/** The player's own mods, in one folder that both engines read and no update touches. Suspect brings none. */
PAGES.mods = async () => {
  const { mods, elsewhere, also, beside } = S.boot.mods, g = S.given;
  // Open and first for who has none; at the foot for who has.
  const guide = h('details', { class: 'lib-more', open: S.guide ?? !mods.length }, h('summary', { onclick: () => { S.guide = !guide.open; } }, say('mo_guide')), h('ol', { class: 'mo-guide' }, ['mo_guide_1', 'mo_guide_2', 'mo_guide_3', 'mo_guide_4'].map((k) => h('li', null, say(k)))));
  return [head('mods'), h('div', { class: 'stack lib' },
    g?.error !== undefined && modsError(g.error),
    g?.said && modsSaid(g.said),
    g?.look || g?.bases ? modsCard(g) : modsZone(),
    !mods.length && guide,
    mods.length > 0 && panel(null, null, partHead(say('mo_title'), btn(say('refresh'), refreshMods, 'quiet', { 'data-focus': 'mo-refresh' })), mods.map(modRow)),
    elsewhere.map(elsewherePanel),
    also.map((a) => rowPanel(say('mo_also', ENGINES[a.engine]), say('mo_also_t', firsts(a.mods)), h('bdi', { class: 'path', dir: 'ltr' }, a.dir))),
    unlockerPanel(),
    oldMenuPanel(),
    await nativeKeysPanel(),
    cleanPanel(),
    // (Under the start without mods, which it is about.)
    nativeOn() && beside.length > 0 && rowPanel(say('mo_winmm', ENGINES.native, [...new Set(beside.map((file) => file.split('\\').pop()))].join(', ')), say('mo_winmm_t', say('clean_do')), beside.map((file) => h('bdi', { class: 'path', dir: 'ltr' }, file))),
    mods.length > 0 && guide)];
};

// ---- news, settings, community ----

PAGES.news = async () => {
  const m = S.update?.manifest;
  const news = m?.news || [];
  if (news[0] && cfg().news_seen !== news[0].id) { await save((c) => { c.news_seen = news[0].id; }); nav(); }
  return [head('news'), h('div', { class: 'stack prefs' }, news.map((n) => panel(words(n.title), n.date, h('p', { style: 'white-space:pre-line;max-width:72ch' }, words(n.body)))),
    panel(say('news_now'), null, h('ul', { class: 'checks' }, ['news_n1', 'news_n2', 'news_n3'].map((k) => h('li', { class: 'ok-c' }, icon('ok'), h('span', null, say(k)))))),
    panel(say('news_local'), null, h('ul', { class: 'checks' }, ['news_l7', 'news_l1', 'news_l2', 'news_l3', 'news_l4', 'news_l5', 'news_l6'].map((k) => h('li', { class: k === 'news_l6' ? 'info-c' : 'ok-c' }, icon(k === 'news_l6' ? 'info' : 'ok'), h('span', null, say(k)))))))];
};

/** What Discord shows of SUSPECT NATIVE, which this launcher tells it. Classic has its own option, and does it itself. */
const discordRow = () => optionRow(say('o_discord_presence'), say('s_discord_sub'), h('input', { type: 'checkbox', class: 'switch', checked: S.boot.native_discord, 'data-focus': 'native-discord', onchange: (e) => {
  const now = e.target.checked;
  return saveAndReload((c) => { c.native_discord = now; });
} }));

/** The add-ons as the player's own game files show them; nothing here checks a licence. */
function addonsPanel() {
  const b = S.boot;
  const why = (a) => (a.state === 'installed' ? say('dlc_found_in', a.folder) : !b.game_ok && a.state === 'not_found' ? say('dlc_why_no_game') : say(`dlc_why_${a.state}`));
  const tag = (a) => h('span', { class: `tag ${a.state === 'installed' ? 'on' : ''}`, style: 'justify-self:end' }, say(a.state === 'installed' ? 'dlc_installed' : 'dlc_not_detected'));
  // SUSPECT NATIVE's have a switch here, kept apart from Classic's file: that engine may not be on this PC.
  const native = nativeOn();
  const on = (a) => b.native_addons.includes(a.key);
  const owned = OPTION_TEXT['addons.ultimate_edition'][spanish() ? 2 : 1];
  const note = (a) => (!native ? why(a) : a.state !== 'installed' ? `${why(a)} ${owned}` : on(a) ? why(a) : owned);
  const pick = (a) => h('input', { type: 'checkbox', class: 'switch', checked: on(a), disabled: gameBusy(), 'data-focus': `dlc-${a.key}`, onchange: (e) => {
    const now = e.target.checked;
    return saveAndReload((c) => { c.native_addons = { ...c.native_addons, [a.key]: now }; });
  } });
  return panel(say('dlc_title'), say('dlc_sub'), b.addons.map((a) => optionRow(say(`dlc_${a.key}`), note(a), native ? pick(a) : tag(a))),
    h('p', { class: 'note', style: 'margin-top:12px' }, say('dlc_licence')));
}

/** Start without the launcher: a desktop shortcut with `--play` (as VODKA's launcher makes) and the same `--play` for Steam. */
async function quickPanel() {
  const there = await attempt('shortcut_look');
  const change = async (name) => {
    const done = await attempt(name);
    if (done) toast(say(`sc_${done.state}`, done.name));
    draw();
  };
  return panel(say('sc_title'), say('sc_sub'),
    optionRow(say('sc_desktop'), there ? say('sc_on_desktop', there) : say('sc_desktop_sub'), there ? btn(say('sc_remove'), () => change('shortcut_remove')) : btn(say('sc_make'), () => change('shortcut_make'))),
    optionRow(say('sc_steam'), say('sc_steam_sub'), btn(say('copy'), async () => {
      await navigator.clipboard.writeText('--play');
      toast(say('copied'));
    })),
    // A later engine prepares its shaders behind its own loading screen.
    !toml() && !nativeOn() && h('p', { class: 'note', style: 'margin-top:12px' }, say('sc_prepare_note')));
}

/** The launcher's language: in Settings and, always in sight, in the side menu under Settings. */
const languageSelect = (attrs) => h('select', { ...attrs, onchange: async (event) => {
  const code = event.target.value;
  await saveAndReload((c) => { c.lang = code; });
  titleBar();
} }, [['', say('s_lang_auto')], ...Object.entries(languageNames)].map(([code, name]) =>
  h('option', { value: code, selected: code === (cfg().lang || ''), dir: 'auto', lang: code || lang }, name)));

const launcherPanel = () => panel(say('s_launcher'), null, optionRow(say('s_language'), null, languageSelect({ id: 'launcher-language' })),
  optionRow(say('s_game'), cfg().game_dir || say('s_game_none'), btn(say('choose'), chooseGame)), !toml() && !nativeOn() && toggle('skip_intro', 's_skip'), toggle('close_to_game', 's_min'), nativeOn() && discordRow(), S.boot.updates_configured && toggle('check_updates', 's_updates'),
  // How the window itself looks and moves: the launcher's own, kept with its settings.
  toggle('intro', 's_intro', 's_intro_t'), toggle('reduced_motion', 's_motion', 's_motion_t'),
  optionRow(say('s_quality'), say('s_quality_t'), choice(cfg().ui_quality || 'auto', ['auto', 'full', 'light'], (v) => say(`uiq_${v}`), (v) => saveAndReload((c) => { c.ui_quality = v; }), null)));

/** Why the data folder in use is not the one of 3.0.0, by the program's word (`home_why`); '' when it is. */
function homeWhy() {
  const b = S.boot, [why, n] = String(b.home_why || '').split(':');
  if (!why) return '';
  // (A word that has no text here says nothing: it is never shown as it is.)
  return why === 'both_exist' ? say('home_both_exist') : why === 'both_data' ? say('home_both_data', b.home, b.home_other) : why === 'launcher_inside' ? say('home_launcher_inside', b.home) : has(`home_why_${why}`) ? say(`home_why_${why}`, n || '') : '';
}
/** The launcher's own file takes its name of 3.0.0, when the program says it can: asked for here alone, and told first
 * what the player has to make again. The program opens the new name and closes this window. */
async function renameLauncher(e) {
  const key = e.currentTarget, name = 'Suspect-Launcher.exe';
  // (The name in one piece: word joiners round its hyphen.)
  const whole = name.replace('-', '\u2060-\u2060');
  if (!(await ask(say('rename_q', whole), { yes: say('rename_do', whole) }))) return;
  key.disabled = true;
  key.classList.add('is-loading');
  toast(say('rename_wait'), false, 32000);
  const wait = $('toasts').lastElementChild;
  if ((await attempt('launcher_rename')) !== undefined) return;
  wait?.remove();
  key.disabled = false;
  key.classList.remove('is-loading');
}
const foldersPanel = () => panel(say('s_folders'), null,
  ['home', 'logs', 'reports', 'screenshots'].map((w) => optionRow(say(`f_${w}`), w === 'home' && [S.boot.home, homeWhy() && h('p', { class: 'note' }, homeWhy())], btn(say('open_folder'), () => attempt('open_folder', { which: w })))),
  // Those of the engine in use.
  ['saves', 'settings'].map((w) => optionRow(S.engines ? `${say(`st_${w}`)} \u00b7 ${ENGINES[S.engines.active]}` : say(`st_${w}`), null, btn(say('open_folder'), () => attempt('open_folder', { which: w, native: nativeOn() }), '', { 'data-focus': `folder-${w}` }))),
  S.boot.launcher_rename && optionRow(S.boot.launcher_file || '', null, btn(say('rename_do', 'Suspect-Launcher.exe'), renameLauncher, '', { disabled: gameBusy(), 'data-focus': 'launcher-rename' })));

function aboutPanel() {
  const b = S.boot;
  return panel(say('s_about'), null, ['about_1', 'about_2', 'about_3'].map((k) => h('p', { class: 'sub', style: 'margin-top:8px' }, say(k))), h('p', { class: 'note num', style: 'margin-top:10px' }, [`${say('v_launcher')} ${b.label || b.version}`, S.engines?.native.installed && `${ENGINES.native} ${S.engines.native.version}`, b.chosen && `${S.engines ? ENGINES.classic : say('engine')} ${b.chosen}`].filter(Boolean).join(' · ')));
}

PAGES.settings = async () => [head('settings'), h('div', { class: 'stack prefs' }, launcherPanel(), importNotHere(), await quickPanel(), addonsPanel(), S.boot.chosen && optionPanels('settings'), foldersPanel(), aboutPanel())];

/** A button to one of our communities, with the mark that it has at the top of the window. */
const community = (which, name) => btn([$(`btn-${which}`)?.querySelector('svg')?.cloneNode(true), name], () => attempt('open_link', { which }), 'marked');

PAGES.community = async () => {
  const text = (await attempt('report_text', { id: null })) || '';
  return [head('community'), h('div', { class: 'stack prefs' }, panel(null, null, optionRow(say('dc_join'), say('community_sub'), h('div', { class: 'row-flex' }, community('fluxer', 'Fluxer'))),
    optionRow(say('d_share'), say('d_share_sub'), h('div', { class: 'row-flex' }, copyButton(text))), h('p', { class: 'note' }, say('dc_preview')), h('pre', { class: 'report' }, text)))];
};

// ---- frame ----

const ORDER = ['play', 'graphics', 'display', 'nvidia', 'performance', 'boost', 'mods', 'bench', 'pc', 'saves', 'achievements', 'storage', 'versions', 'diag', 'news', 'settings', 'controls', 'overlay', 'options', 'presets', 'community'];
/** Pages of what only the engines with suspect.toml have. */
const TOML_ONLY = ['display', 'achievements', 'controls', 'overlay', 'options', 'presets'];
/** Pages that are the options of an engine: without one there is nothing to choose. */
const NEEDS_ENGINE = ['graphics', 'nvidia', 'performance'];
/** Pages of SUSPECT CLASSIC alone: its options and its tests. With SUSPECT NATIVE the two in the bar say so and the
 * others are away, but for its own keys (keys.js). */
const CLASSIC_ONLY = ['graphics', 'display', 'nvidia', 'performance', 'achievements', 'controls', 'overlay', 'options', 'presets'];
const classicOnly = (page) => nativeOn() && CLASSIC_ONLY.includes(page);
const pageThere = (page) => (nativeOn() ? !CLASSIC_ONLY.includes(page) || page in NATIVE_PAGES || page === 'controls' : !TOML_ONLY.includes(page) || toml());
/** In the place of what is Classic's, with SUSPECT NATIVE in use. A page that has nothing else says it as the window says
 * what is empty; one with parts of its own, in a row like the others. */
const classicNote = () => h('section', { class: 'panel state is-empty' }, icon('cube'), h('span', { class: 'eyebrow' }, ENGINES.native), h('b', null, say('eng_classic_only_t')), h('p', { class: 'note' }, say('eng_classic_only')),
  !engineBar('classic') && btn(say('eng_to_classic'), () => pickEngine('classic'), 'quiet', { 'data-focus': 'engine-classic' }));
const classicRow = () => panel(null, null, optionRow(ENGINES.classic, say('eng_classic_only'), h('div', { class: 'row-flex' }, !engineBar('classic') && btn(say('eng_to_classic'), () => pickEngine('classic'), '', { 'data-focus': 'engine-classic' }))));
/** The settings with SUSPECT NATIVE: the launcher's own. How the game starts and its options are Classic's. */
const nativeSettings = async () => [head('settings'), h('div', { class: 'stack prefs' }, launcherPanel(), await quickPanel(), addonsPanel(),
  classicRow(), foldersPanel(), aboutPanel())];
const nvidiaCard = () => `${engineCard()?.maker || engineCard()?.name}`.toLowerCase().includes('nvidia');
/** The button that has SUSPECT NATIVE fetch one maker's files, and what it says while it does. */
function nativeGet(what, cls = '') {
  if (S.fetching === what) return h('div', { class: 'row-flex' }, h('span', { class: 'note' }, say('v_getting')), btn(say('cancel'), () => attempt('cancel_prepare'), 'quiet'));
  return btn(say('nf_get'), async () => {
    S.fetching = what;
    draw();
    const got = await attempt('native_fetch', { what });
    S.fetching = null;
    if (got) toast(say('done'));
    draw();
  }, cls, { disabled: !!S.fetching || gameBusy(), 'data-focus': `native-${what}` });
}
/** NVIDIA's, AMD's and Intel's own files, which are no part of SUSPECT NATIVE: it fetches and checks them itself when the
 * player asks. DLSS is offered on NVIDIA's cards alone, and XeSS since 3.2.0. Null from a program that does not say. */
async function nativeFilesPanel() {
  const files = await call('native_files').catch(() => null);
  if (!files) return null;
  const row = (what, name, note) => optionRow(name, note, files[what] ? h('span', { class: 'tag on', style: 'justify-self:end' }, say('dlc_installed')) : nativeGet(what));
  return panel(say('nf_title'), say('nf_sub'), nvidiaCard() && row('dlss', say('v_dlss'), files.model ? null : say('nf_dlss5')), row('fsr', 'AMD FSR'), nativeSince('3.2.0') && row('xess', 'Intel XeSS', nativeWords().text.xess));
}
/** The page as the engine chosen has it. */
function pageOf(page) {
  // Native's options have pages of their own (native-settings.js).
  if (nativeOn() && page in NATIVE_PAGES) return nativePage(page);
  if (nativeOn() && page === 'controls') return nativeKeys;
  if (classicOnly(page)) return () => [head(page), h('div', { class: 'stack' }, classicNote())];
  if (nativeOn() && page === 'settings') return nativeSettings;
  if (NEEDS_ENGINE.includes(page) && !S.boot.chosen) return () => [head(page), h('div', { class: 'stack' }, panel(null, null, h('p', { class: 'note', style: 'margin-bottom:12px' }, say('opt_no_engine')), btn(say('go_versions'), () => go('versions'), 'primary')))];
  return PAGES_TOOLS[page] || (toml() && PAGES_TOML[page]) || PAGES[page];
}

// Main destinations stay in the header. Each secondary destination keeps its
// original click action, translated label and update marker.
function vsCloseMenus(except=null) {
  for(const a of document.querySelectorAll('.vs-menu[aria-expanded=true]')) {
    if(a===except) continue;
    a.setAttribute('aria-expanded','false');
    const pop=$(a.getAttribute('aria-controls'));
    if(pop.contains(document.activeElement)) a.focus({preventScroll:true});
    pop.hidden=true;
  }
}
function vsToggleInfo(open){
  const box=$('vs-info');
  if(!box) return;
  box.hidden=!open;
  $('vs-status').setAttribute('aria-expanded',String(open));
  if(open) { vsCloseMenus(); box.querySelector('.vs-back').focus({preventScroll:true}); }
  else $('vs-status').focus({preventScroll:true});
}
document.addEventListener('pointerdown',e=>{
  if(!e.target.closest('.vs-flyout')) vsCloseMenus();
  if(e.target.id==='vs-info') vsToggleInfo(false);
});
document.addEventListener('focusin',e=>{if(!e.target.closest('.vs-flyout'))vsCloseMenus()});
window.addEventListener('blur',()=>vsCloseMenus());
document.addEventListener('keydown',e=>{
  if(e.key==='Escape'){
    const a=document.querySelector('.vs-menu[aria-expanded=true]');
    if(a) { vsCloseMenus();a.focus();return; }
    if($('modal').hidden&&$('vs-info')&&!$('vs-info').hidden) vsToggleInfo(false);
    return;
  }
  const drop=e.target.closest?.('.vs-flyout');
  if(!drop||!['ArrowDown','ArrowUp','Home','End'].includes(e.key))return;
  e.preventDefault();
  const a=drop.querySelector('.vs-menu');
  if(a.getAttribute('aria-expanded')!=='true') a.click();
  const list=[...drop.querySelectorAll('[data-view]')], n=list.indexOf(e.target);
  const index=e.key==='Home'?0:e.key==='End'?list.length-1:e.key==='ArrowDown'?(n+1)%list.length:n<=0?list.length-1:n-1;
  list[index].focus();
});
function vsIcon(path,cls){
 const svg=icon('play');svg.setAttribute('class',cls);svg.querySelector('path').setAttribute('d',path);return svg;
}
const chev=()=>{const svg=icon('next');svg.setAttribute('class','chev');return svg};
/** The card's drawing, as wide as its place (55 by 36): the square of the other drawings would leave it small. */
const gpuIcon=()=>{const svg=icon('gpu');svg.setAttribute('viewBox','0 5.6 22.6 14.8');return svg};
/** The first page: what the reference shows, with what the program really says in each place. */
function vsHome(b,session,controls,warnings,place){
 const native=nativeOn();
 const card=engineCard();
 const gpuName=card?.name?.replace(/^NVIDIA\s+(?=GeForce)/i,'')||say(native?'your_pc':'no_card');
 const fps=session?.stats?.avg_fps??session?.summary?.real_fps;
 const hasFPS=Number.isFinite(fps)&&fps>0;
 const ready=native?b.game_ok&&!S.engines.native.old&&!engineBar('native')&&!working():b.game_ok&&b.chosen&&b.prepared&&!working()&&!S.checks.some(c=>c.level==='block');
 const busy=working()||!!S.down;
 // A start that failed: the light and the words say so, and the button offers it again.
 const failed=startFailed();
 return h('section',{class:'vs-home'},
   h('button',{type:'button',id:'vs-status','aria-expanded':'false','aria-controls':'vs-info',title:playText(),onclick:()=>vsToggleInfo(true)},
     h('i',{class:'vs-led'+(failed?' bad':ready?' live':busy?' busy':'')}),h('span',{id:'play-text'},playText().split(/(?<=\.)\s|(?<=。)/)[0].replace(/[.。]$/,''))),
   h('h1',{class:'vs-title'},'Suspect'),
   h('div',{class:'vs-rule'}),
   h('span',{class:'eyebrow'},say('engine')),
   S.engines?engineSwitch():h('div',{class:'vs-edition'},b.chosen?String(b.chosen):say('v_not_installed')),
   h('div',{class:'vs-flow'},
     h('button',{type:'button',class:'vs-device',title:gpuName,onclick:()=>vsToggleInfo(true)},gpuIcon(),h('span',null,gpuName),chev()),
     controls,
     warnings),
   place,
   h('div',{class:'vs-actions'},
     h('div',{id:'play-slot'},playButton()),
     h('div',{class:'vs-foot'},
       // How the game starts is Classic's to say.
       b.chosen&&!native&&h('button',{type:'button',class:'vs-options',onclick:async()=>{await go('settings');$('o-start')?.scrollIntoView({block:'start'})}},
         vsIcon('M2 5h10m4 0h6M2 12h3m4 0h13M2 19h12m4 0h4M16 5a2 2 0 1 1-4 0 2 2 0 0 1 4 0M9 12a2 2 0 1 1-4 0 2 2 0 0 1 4 0M18 19a2 2 0 1 1-4 0 2 2 0 0 1 4 0','vs-sliders'),
         h('span',null,say('launch_options'))),
       session&&h('button',{type:'button',class:'vs-history',title:say('m_real_fps'),onclick:()=>{S.open=session.id;go('diag')}},
         h('span',null,say('last_session')),hasFPS&&h('b',null,num(fps,1)+' FPS'),icon('ne')))));
}

// The five places of the bar, each with its drawing; the others are two presses away, under "more".
const RAIL={play:'home',graphics:'monitor',performance:'gauge',mods:'cube',settings:'gear'};
const MORE={more_library:['saves','achievements','storage','versions'],more_tools:['diag','pc','news','community']};
function nav() {
  const news = S.update?.manifest.news?.[0];
  // Away from the first page, its entry in the bar says that the engine is at work, the game open or a download going.
  const live = S.page !== 'play' && (working() || !!S.down);
  const dots = { versions: Object.values(newer()).some(Boolean), news: news && cfg().news_seen !== news.id, play: live };
  const root = $('nav');
  const group = S.page === 'play' ? 'play' : Object.keys(garageGroups).find((k) => garageGroups[k].includes(S.page));
  const name = (p) => (p === 'play' && live ? `${say('nav_play')}: ${playText().split(/(?<=\.)\s|(?<=。)/)[0]}` : say(`nav_${p}`));
  const entry = (p, drawing = p) => h('button', { type: 'button', 'data-view': p, 'aria-label': name(p), title: name(p), 'aria-current': p === S.page || (RAIL[p] && p === group) ? 'page' : null,
    // (Under "more" each entry is its own page; the bar's are a group's, and go back to where the group was.)
    onclick: () => go(!RAIL[p] ? p : garageGroups[p]?.includes(S.page) ? S.page : garageGroups[p]?.find(pageThere) || p) }, icon(drawing), h('span', null, say(`nav_${p}`)), dots[p] && h('i', { class: `dot${p === 'play' && S.engine.state === 'preparing' ? ' busy' : ''}` }));
  // The bar itself stays, drawn again in the background: its indicator slides from where it was, and an open list stays open.
  if (!root.querySelector('.rail')) {
    const pop = h('div', { class: 'vs-pop glass is-over', id: 'vs-more', hidden: true });
    const key = h('button', { class: 'vs-menu glass', type: 'button', 'aria-controls': 'vs-more', 'aria-expanded': 'false', onclick: () => {
      const show = pop.hidden;
      pop.hidden = !show;
      key.setAttribute('aria-expanded', String(show));
      if (show) pop.querySelector('[aria-current=page]')?.focus({ preventScroll: true });
    } });
    root.replaceChildren(h('div', { class: 'rail glass is-rail', role: 'navigation' }, h('i', { class: 'tile', 'aria-hidden': 'true' })), h('div', { class: 'vs-flyout' }, key, pop));
  }
  const rail = root.querySelector('.rail'), key = root.querySelector('.vs-menu'), pop = root.querySelector('.vs-pop');
  pop.setAttribute('aria-label', say('more_sections'));
  const held = rail.contains(document.activeElement) && document.activeElement.dataset.view;
  for (const old of rail.querySelectorAll('button, .rail-rule')) old.remove();
  rail.append(...Object.keys(RAIL).map((p) => entry(p, RAIL[p])), h('i', { class: 'rail-rule', 'aria-hidden': 'true' }));
  // The keyboard stays on the entry it was on.
  if (held) rail.querySelector(`[data-view="${held}"]`)?.focus({ preventScroll: true });
  rail.setAttribute('data-at', RAIL[group] ? group : '');
  const foot = $('more-foot');
  if (foot) foot.hidden = false;
  pop.replaceChildren(...[...Object.entries(MORE).map(([label, pages]) => h('div', { class: 'pop-col' }, h('h2', null, say(label)), pages.filter(pageThere).map((p) => entry(p)))), foot].filter(Boolean));
  key.replaceChildren(...[icon('more'), (dots.versions || dots.news) && h('i', { class: 'dot' })].filter(Boolean));
  key.setAttribute('aria-label', say('more_sections'));
  key.setAttribute('title', say('more_sections'));
  key.setAttribute('data-active', String(!RAIL[group]));
  if ($('music-key')) { $('music-key').title = say('pro_music'); $('music-key').setAttribute('aria-label', say('pro_music')); }
  document.documentElement.dataset.vsPage = S.page;
  window.SuspectStage?.page(S.page, group, nativeOn() ? 'native' : 'classic', gameOpen(), S.engine.state === 'preparing' && !prep.after);
}

/** The window's own buttons and the program's version, in the language chosen. */
function titleBar() {
  for (const [id, key] of [['btn-min', 'minimise'], ['btn-max', 'maximise'], ['btn-close', 'close'], ['btn-coffee', 'coffee_title']]) {
    $(id).title = say(key);
    $(id).setAttribute('aria-label', say(key));
  }
  $('btn-coffee').lastElementChild.textContent = say('coffee');
  const version = String(S.boot?.version || '').replace(/^v/i, '').replace('-beta', ' Beta');
  $('tb-version').textContent = version;
  $('tb-version').title = `${say('v_launcher')} ${version}`;
  $('tb-version').onclick = () => go('versions');
  if ($('intro-skip')) $('intro-skip').textContent = say('intro_skip');
}


// One panel of glass for every page: its group's title, the group's pages as tabs, and the page's own parts below.
const garageGroups = {
 graphics: ['display','graphics','nvidia'], performance: ['performance','boost','bench'], mods:['mods'],
 saves:['saves','achievements','storage','versions'], diag:['diag','pc','news','community'], settings:['settings','controls','overlay','options','presets']
};
function supportsPro(){
 const v=String(chosenVersion()||S.boot.chosen||'').replace(/^v/,'');
 return v==='2.0.0-beta' || versionAtLeast(v,'2.0.0');
}
function canPro(){return supportsPro() && S.boot.pc.features.ray_tracing}
function setPicture(c,v){
 c.picture=v;
 if(v==='ps5-pro'){
  c.options.ray_tracing='full';
  c.options.rt_directional_shadows='high';
  c.options.rt_local_shadows='high';
 }
}
function garageEditor(page){
 const b=S.boot, staged=S.draft||{}, opts=cfg().options;
 const pick=(k,def)=>Object.hasOwn(staged,k)?staged[k]:def;
 const change=(k,v)=>{(S.draft??={})[k]=v;};
 const rows=[];
 const select=(key,label,cur,values,name,action)=> {
   const node=h('select',{'aria-label':label,id:'quick-'+key,onchange:e=>{change(key,e.target.value);action?.(e.target.value)}},
      [...new Set(values)].map(v=>h('option',{value:v,selected:v===(cur||'')},name(v))));
   rows.push(h('label',{class:'g-row'},h('span',null,label),node));
 };
 const note=h('div',{class:'g-notes','aria-live':'polite'});
 function showNotes(){
   const pro=(pick('picture',cfg().picture)||b.in_game.values.picture_mode)==='ps5-pro';
   const [w,hgt]=String(pick('resolution',opts.resolution)||'').split('x').map(Number);
   note.textContent=[page==='graphics' && pro && say('pro_help'),
     page==='graphics' && b.screen.width && (w>b.screen.width||hgt>b.screen.height) && say('pro_driver')].filter(Boolean).join(' ');
 }
 if(page==='graphics'){
   select('picture',say('pro_mode'),pick('picture',cfg().picture),['',...b.pictures.filter(p=>p!=='ps5-pro'||canPro())],
    v=>v?say('p_'+v):b.in_game.values.picture_mode==='ps5-pro'?say('as_game')+' (PS5 Pro)':say('as_game'),v=>{
      if(v==='ps5-pro'){change('ray_tracing','full');const rt=$('quick-ray_tracing');if(rt)rt.value='full'}
      else if(S.draft?.ray_tracing==='full'){delete S.draft.ray_tracing;const rt=$('quick-ray_tracing');if(rt)rt.value=opts.ray_tracing||''}
      showNotes()
    });
 }
 if(page==='performance'){
   select('profile',say('pf'),pick('profile',profileNow()),['',...b.profiles.map(p=>p.key)],k=>k==='current'?say('v_default'):k?say('pf_'+k):say('pf_custom'));
   select('vram',say('vram'),pick('vram',cfg().vram.profile),['auto','engine','custom'],k=>say('vram_'+k));
 }
 const keys=({graphics:['resolution','display_mode','hdr','texture_detail','ray_tracing','motion_blur'],
   nvidia:['upscaler','upscaler_mode','dlss_preset','upscaler_sharpening','ray_reconstruction','reflex','frame_generation'],
   performance:['frame_rate','vsync','draw_scale','crowd_density','traffic_density']})[page];
 for(const k of keys){
   const o=b.options.find(o=>o.key===k);
   if(!o)continue;
   const values=betaValues(k,o.values,b);
   const name=optionValue(k), label=say('o_'+k);
   const actual=b.in_game.values[k];
   const cur=pick(k,opts[k]);
   if(['motion_blur','vsync','ray_reconstruction'].includes(k)&&values.includes('on')&&values.includes('off')&&['off','on'].includes(cur||actual)){
     const sw=h('input',{type:'checkbox',class:'switch',id:'quick-'+k,'aria-label':label,checked:(cur||actual)==='on',onchange:e=>change(k,e.target.checked?'on':'off')});
     rows.push(h('label',{class:'g-row'},h('span',null,label),sw));
   }else if(['upscaler_sharpening','draw_scale','crowd_density','traffic_density'].includes(k)&&values.includes(cur||actual)){
     const ix=values.indexOf(cur||actual);
     const format=v=>k==='upscaler_sharpening'?(v==='off'?value(v):Math.round(Number(v)*100)+'%'):name(v);
     const out=h('output',null,format(values[ix]));
     const slider=h('input',{type:'range','aria-label':label,id:'quick-'+k,min:0,max:values.length-1,step:1,value:ix,
       oninput:e=>{const v=values[Number(e.target.value)];change(k,v);out.textContent=format(v);e.target.setAttribute('aria-valuetext',format(v))}});
     slider.setAttribute('aria-valuetext',out.textContent);
     rows.push(h('label',{class:'g-row'},h('span',null,label),h('span',{class:'g-range'},slider,out)));
   }else{
     select(k,label,cur,['',...values],v=>v?name(v):actual&&values.includes(actual)?(k==='resolution'?actual.replace('x',' \u00d7 '):name(actual))+' \u00b7 '+say('as_game'):say('as_game'),showNotes);
   }
 }
 showNotes();
 async function apply(){
   const next=structuredClone(cfg());
   const updates=S.draft||{};
   if(Object.hasOwn(updates,'picture')) setPicture(next,updates.picture);
   if(updates.profile){
     for(const k of profileKeys())delete next.experiments[k];
     Object.assign(next.experiments,b.profiles.find(p=>p.key===updates.profile).set);
   }
   if(updates.vram)next.vram.profile=updates.vram;
   for(const k of keys)if(Object.hasOwn(updates,k)){
     if(updates[k])next.options[k]=updates[k];else delete next.options[k]
   }
   const kept=await attempt('save_config',{config:next});
   if(kept===undefined)return;
   S.draft=null;
   await reload();await draw();toast(say('done'));
 }
 const reset=btn(say('pro_reset'),async()=>{
   S.draft=null;
   await saveAndReload(c=>{
     for(const o of b.options.filter(x=>x.page===page))delete c.options[o.key];
     if(page==='graphics'){c.picture='';if(b.fsr4xyz_available)c.fsr4xyz_enabled=false}
     if(page==='performance'){c.vram.profile='auto';for(const k of profileKeys())delete c.experiments[k]}
   });
 },'quiet');
 return h('div',{class:'quick-rows'},rows,note,h('div',{class:'g-actions'},btn(say('pro_apply'),apply,'primary'),reset));
}
function garage(page,parts){
 const group=Object.keys(garageGroups).find(k=>garageGroups[k].includes(page));
 const pages=garageGroups[group].filter(pageThere);
 const title=group==='saves'?say('more_library'):group==='diag'?say('more_tools'):say('nav_'+group);
 const label=k=>({display:'tab_display',graphics:'tab_quality',nvidia:'tab_advanced',performance:'pro_tuning',settings:'tab_settings'})[k];
 const tabs=pages.length>1?h('nav',{class:'g-tabs','data-group':group,'aria-label':title},pages.map(k=>h('button',{type:'button','data-tab':k,'data-focus':`tab-${k}`,'aria-current':page===k?'page':null,onclick:()=>go(k)},say(label(k)||'nav_'+k)))):null;
 // The card the page is about, and the way to all that is known of it.
 const card=['graphics','performance'].includes(group)&&engineCard();
 const heading=h('header',{class:'g-head'},h('h1',{class:'g-title'+(title.length>13?' long':'')},title),
   card&&h('button',{type:'button',class:'g-context',title:say('nav_pc'),onclick:()=>go('pc')},gpuIcon(),h('span',null,card.name.replace(/^NVIDIA\s+(?=GeForce)/i,'')),chev()));
 const actions=parts[0]?.querySelector(':scope > .row-flex');
 const rest=parts.slice(1);
 const form=!classicOnly(page)&&(toml()?QUICK_OPTIONS[page]&&S.view:NEEDS_ENGINE.includes(page)&&S.boot.chosen);
 const more=form?h('details',{class:'g-more',open:S.advanced,ontoggle:e=>{if(S.page===page)S.advanced=e.target.open}},
   h('summary',null,say('pro_more')),h('p',{class:'note'},say('pro_autoSave')),rest):null;
 if(more)more.querySelector('summary').addEventListener('click',async e=>{
   if(!S.draft||more.open)return;
   e.preventDefault();
   if(await ask(say('pro_change'),{yes:say('pro_discard')})){S.draft=null;S.advanced=true;await draw();document.querySelector('.g-more')?.scrollIntoView({block:'start'})}
 });
 const content=h('div',{class:'g-scroll'},form?[toml()&&S.view.running&&runningNote(),toml()?optionEditor(page):garageEditor(page),page==='nvidia'&&dlss5Panel(),more]:[actions,page==='nvidia'&&!nativeOn()&&dlss5Panel(),rest]);
 if(page==='news'){
   // What is Classic's is not news of SUSPECT NATIVE.
   const fresh=(toml()?[['options',say('nav_options'),say('news_options')],['achievements',say('nav_achievements'),say('news_achievements')],['pc',say('nav_pc'),say('news_pc')]]
     :[['graphics','PS5 Pro',say('pd_ps5-pro')],['nvidia','70%',say('v_70%')]]).filter(([p])=>!classicOnly(p));
   if(fresh.length)content.prepend(h('div',{class:'g-news'},h('h2',null,'Suspect '+String(S.boot.version).replace('-beta',' Beta')),
     ...fresh.map(([p,k,d])=>h('button',{type:'button',onclick:()=>go(p)},icon(p),h('span',null,h('strong',null,k),h('small',null,d)),h('i',{class:'vs-chevron'})))));
 }
 // "Reset" and "Apply" stay in sight at the foot of the panel, whatever the list is scrolled to.
 const keys=content.querySelector('.g-actions');
 if(keys?.closest('fieldset')?.disabled)for(const b of keys.querySelectorAll('button'))b.disabled=true;
 // "Advanced settings" is asked for at the foot too, so that the page's own rows fit without sliding; they open under them.
 if(more&&keys){
   const key=h('button',{type:'button',class:'btn quiet g-more-key','aria-expanded':String(!!more.open),onclick:async()=>{
     if(S.draft&&!more.open){
       if(await ask(say('pro_change'),{yes:say('pro_discard')})){S.draft=null;S.advanced=true;await draw();document.querySelector('.g-more')?.scrollIntoView({block:'start'})}
       return;
     }
     more.open=!more.open;
     if(more.open)more.scrollIntoView({block:'start'});
   }},say('pro_more'),h('i',{class:'vs-chevron'}));
   more.className='g-more is-footed';
   more.addEventListener('toggle',()=>key.setAttribute('aria-expanded',String(more.open)));
   keys.append(key);
 }
 return [h('section',{class:'g-inner'},heading,tabs,h('div',{class:'g-rule'}),content,keys&&h('footer',{class:'g-foot'},keys))];
}

// ---- the launcher's music: a song of the player's own, from this PC. The launcher brings none. ----

const SONGS=['mp3','m4a','ogg','opus','flac','wav'];
/** The game opens: the song fades out, and stays where it was for whoever plays it again. */
function hushMusic(){
 $('music-box').hidden=true;
 $('music-key').setAttribute('aria-expanded','false');
 const audio=S.music;
 if(!audio||audio.paused||S.hush)return;
 const since=performance.now();
 S.hush=setInterval(()=>{
  const left=1-(performance.now()-since)/1500;
  if(left>0&&!audio.paused){audio.volume=S.loud*left;return}
  clearInterval(S.hush);S.hush=0;
  audio.pause();audio.volume=S.loud;
 },50);
}
async function initMusic(){
 S.musicInit=true;
 const key=$('music-key'), box=$('music-box'), audio=S.music=new Audio();
 const kept=(name,otherwise)=>{try{return localStorage.getItem('vs.music.'+name)??otherwise}catch{return otherwise}};
 const keep=(name,v)=>{try{localStorage.setItem('vs.music.'+name,v)}catch{}};
 const clock=s=>`${Math.floor(s/60)}:${String(s%60).padStart(2,'0')}`;
 // `2:50`, or seconds alone.
 const seconds=t=>{const m=/^\s*(?:(\d{1,3})\s*[:.,]\s*)?(\d{1,4})\s*$/.exec(t);return m?(Number(m[1])||0)*60+Number(m[2]):null};
 let song=null, url='', toggle=null;
 S.loud=audio.volume=Math.min(1,Math.max(0,Number(kept('volume','0.12'))||0));
 key.title=say('pro_music');key.setAttribute('aria-label',key.title);
 const play=async()=>{
  const now=song;
  if(!now||gameOpen())return;
  if(!url){
   const file=await attempt('music_bytes');
   // Changed, removed or loaded by another click meanwhile.
   if(!file||url||song!==now)return;
   url=URL.createObjectURL(new Blob([new Uint8Array(file)],{type:now.kind}));
   audio.src=url;
   audio.currentTime=now.from;
  }
  if(!gameOpen())await audio.play().catch(()=>{});
 };
 /** Back to the second it starts at; a shorter song starts at its start. */
 const begin=()=>{audio.currentTime=song&&song.from<audio.duration-1?song.from:0};
 const unload=()=>{
  audio.pause();audio.removeAttribute('src');audio.load();
  if(url)URL.revokeObjectURL(url);
  url='';
 };
 const choose=async()=>{
  const path=await T.dialog.open({filters:[{name:SONGS.join(', '),extensions:SONGS}]});
  const next=path&&await attempt('music_choose',{path});
  if(!next)return;
  unload();song=next;render();await play();
 };
 const remove=async()=>{
  if(await attempt('music_remove')===undefined)return;
  unload();song=null;render();
 };
 const from=async e=>{
  const now=song, second=seconds(e.target.value);
  if(second===null||second>=(audio.duration||Infinity)-1||await attempt('music_from',{second})===undefined){e.target.value=clock(now.from);return}
  now.from=second;e.target.value=clock(second);
  // Heard at once.
  if(url&&song===now)begin();
 };
 const lit=()=>{
  key.classList.toggle('listening',!audio.paused);
  if(toggle){toggle.textContent=say(audio.paused?'song_play':'song_pause');toggle.disabled=gameOpen()}
 };
 // The page is drawn again as the game opens and as it closes.
 S.musicLit=lit;
 const render=()=>{
  toggle=song&&btn('',async()=>{
   if(!audio.paused){audio.pause();return}
   if(S.engine.state!=='idle'||!await call('game_on').catch(()=>false))await play();
  },'quiet');
  const range=h('input',{type:'range',min:0,max:100,step:1,'aria-label':say('song_volume'),oninput:e=>loud(Number(e.target.value))}), shown=h('output');
  const loud=n=>{S.loud=audio.volume=Math.min(100,Math.max(0,n))/100;keep('volume',String(S.loud));told()};
  const told=()=>{range.value=Math.round(S.loud*100);shown.textContent=percent(Number(range.value))};
  const step=(sign,by)=>h('button',{type:'button',class:'step','aria-label':say('song_volume')+' '+sign,onclick:()=>loud(Math.round(S.loud*100)+by)},sign);
  told();
  box.replaceChildren(...[h('div',{class:'track-head'},h('b',{title:song?.name},song?song.name:say('pro_music')),toggle),
   song?h('div',{class:'track-head loud'},h('span',null,say('song_volume')),step('−',-5),range,step('+',5),shown)
    :h('p',{class:'note'},say('song_none')),
   song&&!song.fixed&&h('label',{class:'track-head'},say('song_from'),h('input',{type:'text',maxlength:7,value:clock(song.from),onchange:from})),
   song&&h('label',{class:'track-head'},say('pro_auto'),h('input',{type:'checkbox',class:'switch',checked:kept('start','on')!=='off',
     onchange:e=>keep('start',e.target.checked?'on':'off')})),
   !song?.fixed&&h('div',{class:'row-flex'},btn(say(song?'song_change':'song_choose'),choose,'quiet'),song&&btn(say('song_remove'),remove,'quiet'))].filter(Boolean));
  lit();
 };
 // The keyboard's media keys start it too: not over the game.
 audio.addEventListener('play',()=>{if(gameOpen())audio.pause();lit()});
 audio.addEventListener('pause',()=>{if(!audio.ended)lit()});
 audio.addEventListener('loadedmetadata',()=>{if(song&&song.from>=audio.duration-1)begin()});
 // Over and over, from the second the player chose.
 audio.addEventListener('ended',()=>{begin();play()});
 // A game that a shortcut or Steam started is not told to this window.
 // Seen twice in a row: the engine's program also runs for a moment by itself, as for the driver's profile.
 let seen=false;
 setInterval(async()=>{
  const on=!audio.paused&&S.engine.state==='idle'&&await call('game_on').catch(()=>false);
  if(on&&seen&&S.engine.state==='idle')hushMusic();
  seen=on;
 },3000);
 audio.addEventListener('error',()=>{if(!url)return;audio.pause();render();toast(say('e_song_kind'),true)});
 // Drawn again as it opens: the language may be another by now.
 const show=open=>{if(open){key.title=say('pro_music');key.setAttribute('aria-label',key.title);render()}box.hidden=!open;key.setAttribute('aria-expanded',String(open))};
 // Opened, it takes the keyboard, and the list it was called from closes behind it.
 key.addEventListener('click',()=>{show(box.hidden);if(!box.hidden)box.querySelector('button:not(:disabled),input')?.focus({preventScroll:true})});
 document.addEventListener('pointerdown',e=>{if(!key.contains(e.target)&&!box.contains(e.target))show(false)});
 document.addEventListener('keydown',e=>{if(e.key!=='Escape'||box.hidden)return;const back=box.contains(document.activeElement);show(false);if(back)document.querySelector('.vs-menu')?.focus({preventScroll:true})});
 render();
 song=await attempt('music_song');
 render();
 if(kept('start','on')!=='off')await play();
}
let drawing = 0;
/** Draws the page; a later call wins over one still reading its data. */
async function draw(top) {
  const mine = ++drawing;
  const page = S.page;
  const parts = await pageOf(page)();
  if (mine !== drawing) return;
  const main = $('main');
  // What was being used keeps the focus in the page drawn again.
  const used = main.contains(document.activeElement) && document.activeElement.closest('[data-focus]')?.dataset.focus;
  const at = top ? 0 : main.scrollTop;
  const innerAt=top?0:main.querySelector('.g-scroll')?.scrollTop||0;
  const el = h('div', { class: 'page' }, page==='play' ? parts : garage(page,parts));
  if(gameOpen()) hushMusic();
  S.musicLit?.();
  if(page==='play' && !S.musicInit) initMusic();
  if (!top) el.style.animation = 'none';
  const previous = !top && window.SuspectMotion.capture();
  main.replaceChildren(el);
  foldNotices();
  window.SuspectMotion.mount(main, previous);
  main.scrollTop = at;
  if(innerAt&&main.querySelector('.g-scroll'))main.querySelector('.g-scroll').scrollTop=innerAt;
  const back = used && main.querySelector(`[data-focus="${CSS.escape(used)}"]`);
  if (back) (back.matches('.seg') ? back.querySelector('[aria-pressed=true]') : back)?.focus({ preventScroll: true });
  nav();
}

async function go(page) {
  vsCloseMenus();
  if (S.draft && S.page !== page && !(await ask(say('pro_change'), { yes: say('pro_discard') }))) return;
  if (S.page !== page) { modsLeft(); S.draft=null; S.advanced=false; S.nrFound=null; S.given=null; }
  // The same of the mods that no longer come, when it was in sight and not folded under another notice.
  if (S.page === 'play' && page !== 'play' && document.querySelector('[data-home=mods]:not(.is-rest), .vs-warnings.is-open [data-home=mods]')) await modsTold();
  // That the data folder took its new name is said once, on the first page: leaving it is having read it.
  if (S.page === 'play' && page !== 'play' && S.boot.home_notice === 'moved') S.movedSaid = true;
  if (!pageThere(page)) page = 'settings';
  S.page = page;
  // The game's menu may have written the file since.
  S.view = S.importAsked = null;
  nav();
  if (['play', 'nvidia', 'pc'].includes(page)) await refreshChecks();
  if (page === 'mods') await reload();
  await draw(true);
}

/** Opened by a start from a desktop shortcut or Steam: why. One that goes on says how far it is by itself; else the preparation it needs is started here, as it was asked. */
async function openedQuick() {
  const quick = await attempt('quick_reason');
  S.quick = quick?.why;
  if (S.quick === 'prepare_first' && !quick.going) doPlay(quick.safe, true, quick.clean);
  else if (S.quick) draw();
}

async function start() {
  document.querySelector('.vs-mark').addEventListener('click',()=>go('play'));
  $('splash-text').textContent = say('loading');
  $('btn-min').addEventListener('click', () => win.minimize());
  $('btn-max').addEventListener('click', () => win.toggleMaximize());
  $('btn-close').addEventListener('click', () => win.close());
  for (const which of ['x', 'tiktok', 'coffee', 'fluxer']) $(`btn-${which}`).addEventListener('click', () => attempt('open_link', { which }));
  // The window in sight, with the keyboard, or neither: the scene behind the glass goes by it.
  T.event.listen('window', ({ payload }) => window.SuspectStage?.windowState(payload));
  T.event.listen('engine', async ({ payload: p }) => {
    const old = S.engine;
    // The way into the game is drawn with what the engine says, as it says it.
    window.SuspectStage?.engine(p, S.page, !prep.after);
    // After the game is closed SUSPECT NATIVE goes on making pipelines ('compiling', then 'compiled'): a line says so
    // and nothing else changes. A new start stops that work by itself.
    if (p.state === 'compiling' || p.state === 'compiled') {
      S.compiling = p.state === 'compiling' ? p : null;
      $('vs-compiling')?.replaceChildren(...[compilingNotice()].filter(Boolean));
      foldNotices();
      return;
    }
    S.compiling = null;
    if (p.state === 'preparing' || p.state === 'running') {
      if (p.state === 'running') hushMusic();
      S.engine = p;
      // No room on the disk to make them before the game: said until a start has it, for nobody looks here while they play.
      S.noRoom = p.short === 'native_room';
      // Often: only the button's part is drawn again.
      if (S.page === 'play' && old.state === p.state && $('play-slot')) tellPrep();
      else if (S.page === 'play') draw();
      else {
        // VIrage's run is followed on its own page.
        if (S.page === 'bench') virageTell();
        // Elsewhere the bar says it, on the first page's entry.
        if (old.state !== p.state) nav();
      }
      return;
    }
    const virage = !!S.vgRun;
    S.vgRun = S.vgLive = null;
    S.engine = { state: 'idle' };
    prep.after = '';
    S.quick = null;
    S.cache = null;
    // A start of SUSPECT NATIVE that failed stays on the first page, with the way to Classic. (VIrage's is said on its page, and a preparation's by `prepareNotice`.)
    const failed = p.state === 'failed' ? nativeFailure(p.message) : null;
    S.nativeFail = virage || prep.ended ? null : failed;
    if (p.state === 'failed' && !(S.nativeFail && S.page === 'play')) toast(prep.ended && failed ? failed.text : errorText(p.message), true);
    await reload(true);
    await refreshChecks();
    draw();
  });
  boostListen(T.event.listen);
  T.event.listen('prepared', prepareEnded);
  T.event.listen('poweroff', countTo);
  T.event.listen('tauri://drag-drop', ({ payload }) => dropped(payload?.paths));
  T.event.listen('tauri://drag-enter', () => $('main').classList.add('is-drop'));
  T.event.listen('tauri://drag-leave', () => $('main').classList.remove('is-drop'));
  T.event.listen('tauri://focus', () => {
    dlss5ByItself(true);
    // A mod may have been put in the folder, or taken from it, meanwhile.
    if (S.page === 'mods' && !S.given && $('modal').hidden) refreshMods();
  });
  T.event.listen('session', ({ payload }) => { S.open = payload.id; });
  T.event.listen('download', ({ payload }) => {
    const was = !!S.down;
    S.down = payload?.what === 'native' ? { ...payload, what: ENGINES.native, native: true } : payload;
    if (S.down) S.down.at = Date.now();
    if (was !== !!S.down && S.page === 'play') draw();
    else if (was !== !!S.down && $('nav').querySelector('.rail')) nav();
    tellDown();
    // A download that stands still sends nothing: its pace and its time left are taken away, not kept as they were.
    clearTimeout(S.downStale);
    S.downStale = setTimeout(tellDown, 2100);
  });
  try {
    S.boot = await call('boot', { again: false });
    S.engines = await readEngines();
  } catch (e) {
    $('splash').classList.add('failed');
    await attempt('ready',{failed:true});
    // (A data folder that is not there, or a note that names none, is said in words; anything else as the program says it.)
    $('splash-text').textContent = /^home_(unreachable|note_)/.test(String(e)) ? errorText(e) : `${say('loading_failed')}: ${e}`;
    return;
  }
  applyLanguage(cfg().lang || S.boot.windows_lang);
  titleBar();
  window.SuspectStage?.apply(S.boot);
  await go('play');
  $('splash').classList.add('gone');
  // The first page is drawn: only then is this version said to work (the program keeps it by this word) and the window
  // shown, with the opening in it.
  await attempt('ready');
  window.SuspectStage?.intro(cfg().intro !== false && !gameOpen());
  await openedQuick();
  if (cfg().check_updates || cfg().native_next) checkUpdates(true).then(nativeNext);
  dlss5ByItself(false);
  // A game that this window did not start (a shortcut, Steam) sends it nothing when it closes: it is asked while it is open.
  if (typeof setInterval === 'function') setInterval(async () => {
    if (S.boot.running !== 'suspect' || S.engine.state !== 'idle' || await call('game_on').catch(() => true)) return;
    await reload(true);
    await refreshChecks();
    draw();
  }, 3000);
}
start().catch(async e=>{
  $('splash').classList.remove('gone');
  $('splash').classList.add('failed');
  $('splash-text').textContent=`${say('loading_failed')}: ${e}`;
  await attempt('ready',{failed:true});
});
