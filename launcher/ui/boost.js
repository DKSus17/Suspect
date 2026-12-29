// SPDX-License-Identifier: GPL-3.0-or-later
// Suspect Boost, a tab of Performance: how full the PC's memory and the card's are, the programs that hold it, and
// which of them may be closed before the game. The page asks while it is in sight and no game is open, and not otherwise.
const BOOST = { view: null, order: [], timer: 0, busy: false, last: null, queue: Promise.resolve() };
/** How often the page asks again, in ms: a reading takes the program some hundredths of a second. */
const BOOST_EVERY = 3000;
/** An amount in GB with one decimal, or in MB under a tenth: a small one is not shown as nothing. */
const boSize = (mb) => (mb == null ? say('bo_nodata') : mb >= 100 ? `${num(mb / 1024, 1)} GB` : `${num(mb)} MB`);
const boGb = (mb) => num(mb / 1024, mb >= 102400 ? 0 : 1);

/** What came of it, in one or two sentences; the figures are the program's own, measured before and after. */
function boostSaid(out) {
  const names = (...why) => out.left.filter((l) => why.includes(l.why)).map((l) => l.name).join(', ');
  const asks = names('asks'), hidden = names('hidden'), open = out.left.filter((l) => !['asks', 'hidden'].includes(l.why)).map((l) => l.name).join(', ');
  // (What closed after the wait was over is not known: nothing is said of it.)
  if (out.what === 'late') return say('bo_late');
  return [
    out.what === 'enough' ? say('bo_enough') : !out.closed.length ? say('bo_nothing') : say(out.vram_mb == null ? 'bo_got_ram' : 'bo_got', boSize(out.ram_mb), boSize(out.vram_mb)),
    asks && say('bo_asks', asks), hidden && say('bo_hidden', hidden), open && say('bo_left', open),
  ].filter(Boolean).join('. ');
}

function boostGauge(kind, name, total, free, marked, ...notes) {
  const known = total > 0 && free != null, used = known ? Math.min(100, (100 * (total - free)) / total) : 0;
  const part = known ? Math.min(used, (100 * marked) / total) : 0;
  return h('section', { class: 'bo-gauge', 'data-gauge': kind },
    h('h2', { class: 'bo-name' }, name),
    h('p', { class: `bo-figure num${known ? '' : ' is-none'}` }, h('b', null, known ? `${boGb(free)} GB` : say('bo_nodata')), known && h('span', null, say('bo_free', boGb(total)))),
    h('div', { class: 'bo-bar', role: 'meter', 'aria-label': name, 'aria-valuemin': '0', 'aria-valuemax': '100', 'aria-valuenow': known ? Math.round(used) : null },
      h('i', { class: 'bo-used', style: `width:${(used - part).toFixed(1)}%` }), h('i', { class: 'bo-marked', style: `width:${part.toFixed(1)}%` })),
    h('p', { class: 'note bo-under' }, known ? marked > 0 ? say('bo_marked', boGb(marked)) : '' : say('bo_nodata_d')),
    notes.filter(Boolean).map((n) => h('p', { class: 'note' }, n)));
}

function boostGauges(v) {
  const on = v.mode !== 'off', marked = v.list.filter((a) => on && a.chosen && !a.shield && !a.cannot);
  const sum = (key) => marked.reduce((n, a) => n + a[key], 0), c = v.card;
  return h('div', { class: 'bo-gauges' },
    boostGauge('ram', say('bo_ram'), v.ram?.total_mb, v.ram?.free_mb, sum('ram_mb')),
    boostGauge('vram', say('bo_vram'), c?.total_mb, c?.used_mb == null ? null : Math.max(0, c.total_mb - c.used_mb), sum('vram_mb'),
      c && say('bo_card', c.name.replace(/^NVIDIA\s+(?=GeForce)/i, '')), c?.integrated && say('bo_integrated'),
      c?.shared_mb != null && say('bo_shared', boGb(c.shared_mb), boGb(c.shared_total_mb))));
}

function boostShort(v) {
  const short = v.short.map((s) => say(`bo_short_${s}`)).join(' \u00b7 ');
  return h('p', { class: `bo-short${short ? ' is-short' : ''}`, role: 'status' }, icon(short ? 'warn' : 'ok'), h('span', null, short ? `${say('bo_short')} ${short}` : say('bo_short_none')));
}

/** "No data" where Windows does not say it by program: that is not a zero. */
const boVram = (v, a) => boSize(v.card?.by_program ? a.vram_mb : null);
function boostApp(v, a, on) {
  const why = a.shield ? say(`bo_s_${a.shield}`) : a.cannot ? say(`bo_c_${a.cannot}`) : a.note ? say(`bo_n_${a.note}`) : '';
  // (What was allowed can be taken back also while it is not open or has no window.)
  const box = on && !a.shield && h('input', { type: 'checkbox', checked: a.chosen, disabled: gameBusy() || BOOST.busy || (a.cannot && a.cannot !== 'asks' && !a.chosen), 'data-focus': `boost-${a.key}`, onchange: (e) => boostSet((set) => {
    if (e.target.checked) set.apps[a.key] = a.name; else delete set.apps[a.key];
  }) });
  return h(box ? 'label' : 'div', { class: `bo-app${a.cannot || a.shield ? ' is-out' : ''}`, 'data-app': a.key },
    box, h('span', { class: 'bo-what' }, h('bdi', null, a.name), why && h('small', null, why)),
    a.cannot !== 'away' && h('span', { class: 'bo-sizes num' }, h('span', { 'data-of': 'ram' }, boSize(a.ram_mb)), h('span', { 'data-of': 'vram' }, boVram(v, a))));
}

/** The programs keep the place they had when the page opened: a row does not move under the pointer. */
function boostList(v) {
  for (const a of v.list) if (!BOOST.order.includes(a.key)) BOOST.order.push(a.key);
  return [...v.list].sort((a, b) => BOOST.order.indexOf(a.key) - BOOST.order.indexOf(b.key));
}
/** All that a new reading may change besides the figures: with the same, the rows stay. */
const boostShape = (v) => JSON.stringify([v.mode, v.engine, v.list.map((a) => [a.key, a.shield, a.cannot, a.chosen]).sort(), v.short, v.card?.name]);

/** One after another, each from what the one before left: what the player takes back is never written again from an older
 *  view, nor covered by a reading that began before. PLAY waits for it (`doPlay`). One that fails stops none after it. */
function boostNext(work) {
  const done = BOOST.queue.then(work);
  BOOST.queue = done.catch(() => {});
  return done;
}
const boostSet = (change) => boostNext(async () => {
  const v = BOOST.view, set = { mode: v.mode, before_play: v.before_play, reopen: v.reopen, apps: { ...v.apps } };
  change(set);
  const got = await attempt('boost_look', { set });
  if (got) BOOST.view = got;
  BOOST.fresh = !!got;
  draw();
});

async function boostFree() {
  BOOST.busy = true;
  draw();
  // (What was ticked last is kept by then.)
  const out = await boostNext(() => attempt('boost_free'));
  BOOST.busy = false;
  if (out) { BOOST.last = out; toast(boostSaid(out), false, 7000); }
  if (S.page === 'boost') draw();
}

/** Asks again and writes the new figures where they are. */
function boostTick() {
  clearTimeout(BOOST.timer);
  BOOST.timer = setTimeout(async () => {
    if (S.page !== 'boost') return;
    if (document.visibilityState === 'hidden' || gameBusy() || BOOST.busy || BOOST.asking) return boostTick();
    BOOST.asking = true;
    let same = false;
    const v = await boostNext(async () => {
      const got = await call('boost_look', { set: null }).catch(() => null);
      same = !!got && !!BOOST.view && boostShape(got) === boostShape(BOOST.view);
      if (got) BOOST.view = got;
      return got;
    });
    BOOST.asking = false;
    if (S.page !== 'boost' || BOOST.busy) return;
    if (v && !same) { BOOST.fresh = true; return draw(); }
    const main = $('main');
    if (v) {
      main.querySelector('.bo-gauges')?.replaceWith(boostGauges(v));
      for (const a of v.list) {
        const row = main.querySelector(`[data-app="${CSS.escape(a.key)}"]`);
        for (const of of ['ram', 'vram']) row?.querySelector(`[data-of=${of}]`)?.replaceChildren(of === 'ram' ? boSize(a.ram_mb) : boVram(v, a));
      }
    }
    boostTick();
  }, BOOST_EVERY);
}

PAGES_TOOLS.boost = async () => {
  if (!BOOST.fresh || !BOOST.view) {
    if (!BOOST.view) BOOST.order = [];
    await boostNext(async () => { BOOST.view = await attempt('boost_look', { set: null }) || BOOST.view; });
  }
  BOOST.fresh = false;
  const v = BOOST.view;
  if (!v) return [head('boost'), h('div', { class: 'stack' }, h('p', { class: 'note' }, say('bo_nodata_d')))];
  boostTick();
  const on = v.mode !== 'off', off = gameBusy() || BOOST.busy, list = boostList(v);
  const open = list.filter((a) => !a.shield), kept = list.filter((a) => a.shield);
  const flip = (key, more = {}) => h('input', { type: 'checkbox', class: 'switch', checked: v[key], disabled: off, 'data-focus': `boost-${key}`, onchange: (e) => boostSet((set) => { set[key] = e.target.checked; }), ...more });
  const mode = choice(v.mode, ['off', 'smart', 'custom'], (m) => say(`bo_${m}`), (m) => boostSet((set) => { set.mode = m; }), null);
  mode.dataset.focus = 'boost-mode';
  if (off) for (const b of [mode, ...mode.querySelectorAll('button')]) b.disabled = true;
  return [head('boost'), h('div', { class: 'stack bo-page' },
    boostGauges(v), boostShort(v),
    panel(null, null, optionRow(say('bo_mode'), say(`bo_${v.mode}_d`), mode),
      on && optionRow(say('bo_before'), say('bo_before_d'), flip('before_play')),
      on && optionRow(say('bo_reopen'), say(v.elevated ? 'bo_reopen_admin' : 'bo_reopen_d'), flip('reopen', v.elevated ? { disabled: true } : {}))),
    BOOST.last && h('p', { class: 'note bo-last' }, boostSaid(BOOST.last)),
    panel(say('bo_apps'), on && say('bo_apps_d'), h('div', { class: 'bo-list' }, open.length ? [
      h('div', { class: 'bo-app bo-heads', 'aria-hidden': 'true' }, h('span', { class: 'bo-what' }), h('span', { class: 'bo-sizes' }, h('span', null, say('bo_ram')), h('span', null, say('bo_vram')))),
      open.map((a) => boostApp(v, a, on))] : h('p', { class: 'note' }, say('bo_none')))),
    kept.length && h('details', { class: 'bo-kept', open: BOOST.kept, ontoggle: (e) => { BOOST.kept = e.target.open; } }, h('summary', null, say('bo_protected', kept.length)),
      h('p', { class: 'note' }, say('bo_protected_d')), kept.map((a) => boostApp(v, a, false))),
    on && h('div', { class: 'g-actions' }, btn(say('bo_go'), boostFree, `primary${BOOST.busy ? ' is-loading' : ''}`, { disabled: off || !open.some((a) => a.chosen && !a.cannot), 'data-focus': 'boost-go' })))];
};

/** The way through PLAY: what it gave back is said once, and the game does not wait for it. */
function boostListen(listen) {
  listen('boost', ({ payload }) => { BOOST.last = payload; toast(boostSaid(payload), false, 6000); });
  // The game is open: the scene lets go of its canvas until it is closed (stage.js).
  listen('boost-rest', ({ payload }) => window.SuspectStage?.boosted(!!payload));
}
