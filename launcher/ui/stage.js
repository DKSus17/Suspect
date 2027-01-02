// SPDX-License-Identifier: GPL-3.0-or-later
// The stage of the window: its scale, the scene of the S behind the glass, the light that follows the pointer, the
// glass lists that stand for <select>, the tips, the opening, the way into the game and the ways of resting.
// Presentation only: nothing here asks the program for anything, and nothing shown here is made up; what moves with
// the engine moves by the engine's own messages, which app.js hands over (SuspectStage.engine).
(() => {
  'use strict';
  const root = document.documentElement, ui = document.getElementById('ui'), host = document.getElementById('scene'), stage = document.getElementById('stage');
  if (!ui || !host) return;
  const REF_W = 1585, REF_H = 992;
  const has = (c) => root.classList.contains(c);

  // ── scale: the design's pixels, as many as fit up to LARGEST. The rest of a larger window goes to the panel (`--f`,
  //    shell.css), which shows more, not the same enlarged; past the design's own size half as much again of both ──
  const LARGEST = .7;
  let s = 1, k = 1;
  function fit() {
    const whole = Math.min(innerWidth / REF_W, innerHeight / REF_H) || 1;
    s = Math.min(whole, LARGEST * Math.sqrt(Math.max(1, whole)));
    root.style.setProperty('--s', s.toFixed(5));
    root.style.setProperty('--f', (whole / s).toFixed(5));
    ui.style.width = `${innerWidth / s}px`;
    ui.style.height = `${innerHeight / s}px`;
    // Rectangles are the screen's and lengths inside the interface are the design's: `k` goes from one to the other.
    k = ui.getBoundingClientRect().width / (ui.offsetWidth || 1) || 1;
  }
  addEventListener('resize', fit);
  fit();

  // ── the ways of resting ──
  const quiet = matchMedia('(prefers-reduced-motion: reduce)'), sharp = matchMedia('(prefers-contrast: more), (forced-colors: active)');
  let scene = null, asked = 'auto', calm = false, hint = false, slow = false, holding = true;
  let visible = document.visibilityState === 'visible', game = false, settle = 0, boosted = false;
  const still = () => calm || quiet.matches;
  const light = () => asked === 'light' || (asked === 'auto' && (hint || slow || (scene && !scene.info().webgl)));
  function update() {
    root.classList.toggle('is-still', still());
    root.classList.toggle('is-opaque', light());
    root.classList.toggle('is-contrast', sharp.matches);
    scene?.setReducedMotion(still());
    // A game that Suspect Boost made room for gets the canvas too: behind the glass stays the plain night.
    scene?.setQuality(boosted && game ? 'off' : light() ? 'light' : 'full');
  }
  function rest() {
    const off = !visible || game;
    root.classList.toggle('is-suspended', off);
    if (!scene) return;
    if (boosted) update();
    if (off || holding) scene.pause(); else scene.resume();
  }
  quiet.addEventListener('change', update);
  sharp.addEventListener('change', update);
  document.addEventListener('visibilitychange', () => { visible = document.visibilityState === 'visible'; rest(); });

  // ── the scene: one canvas behind everything, a pose for each place ──
  const POSES = {
    play: () => 'home', graphics: () => 'panel',
    performance: (p) => ({ ...p, x: p.x - 18, y: p.y + 14, scale: p.scale * 1.04, yaw: p.yaw + .12 }),
    mods: (p) => ({ ...p, x: p.x + 17, y: p.y - 14, scale: p.scale * .97, yaw: p.yaw - .1 }),
    settings: (p) => ({ ...p, x: p.x - 43, y: p.y + 4, scale: p.scale * 1.07, yaw: p.yaw + .24 }),
    saves: (p) => ({ ...p, x: p.x + 6, y: p.y + 18, scale: p.scale * 1.02, yaw: p.yaw + .05 }),
    diag: (p) => ({ ...p, x: p.x - 9, y: p.y - 16, scale: p.scale * .99, yaw: p.yaw - .16 }),
  };
  let place = 'play', pageNow = '', engineNow = 'native';
  const poseOf = (key) => (POSES[key] || POSES.graphics)(window.SuspectCrystal.poses.panel);
  if (window.SuspectCrystal) {
    try {
      // The beam at rest is the design's (0.60 on the first page, 0.45 behind a panel); whole in the opening and on the way in.
      scene = window.SuspectCrystal.mount(host, { pose: 'home', reducedMotion: still(), beam: .64 });
      scene.pause();
    } catch { scene = null; }
  }
  update();

  // ── the way into the game ──
  let way = null, launching = false, passing = false;
  function launch(on) {
    if (on === launching) return;
    launching = on;
    root.classList.toggle('is-launch', on);
    if (on) way = scene?.play() || null;
    else { way?.fail(); way = null; }
  }

  // ── what is under a dialog, or waiting for the opening to end, does not take the keyboard ──
  const brand = ui.querySelector('.brand');
  let opening = false;
  function under() {
    const on = opening || !!ui.querySelector('#poweroff') || document.getElementById('modal')?.hidden === false;
    if (stage) stage.inert = on;
    if (brand) brand.inert = on;
  }

  // ── the opening ──
  function intro(on) {
    holding = false;
    rest();
    const end = () => {
      opening = false;
      root.classList.remove('is-intro', 'is-intro-on');
      under();
      removeEventListener('pointerdown', skip, true);
      removeEventListener('keydown', skip, true);
      removeEventListener('wheel', skip, true);
      setTimeout(() => root.classList.remove('is-intro-out'), 700);
      setTimeout(probe, 900);
    };
    const skip = () => scene?.skip();
    // No sequence: the glass comes in all the same, in its 280 ms (at once with reduced motion).
    if (!on || !scene || still() || light() || has('is-suspended')) { root.classList.add('is-intro-out'); end(); return; }
    // `is-intro-on`: the sequence itself plays (without it the window only waits, and says nothing about skipping).
    root.classList.add('is-intro', 'is-intro-on');
    opening = true;
    under();
    addEventListener('pointerdown', skip, true);
    addEventListener('keydown', skip, true);
    addEventListener('wheel', skip, { capture: true, passive: true });
    // The glass comes in, piece by piece, as the S reaches its place (the design's step 8, at 1500 ms); all of it
    // answers when the sequence is over, or skipped.
    const glass = setTimeout(() => root.classList.add('is-intro-out'), 1500);
    scene.intro().then(() => { clearTimeout(glass); root.classList.add('is-intro-out'); end(); });
  }

  /** Once, with the automatic quality: frames that take too long, and the window goes to its light form by itself. */
  let probed = false;
  function probe() {
    if (probed || asked !== 'auto' || !scene || light() || has('is-suspended') || !document.hasFocus()) return;
    probed = true;
    let n = 0, t0 = 0;
    const tick = (t) => {
      if (!n) t0 = t;
      if (++n < 46) requestAnimationFrame(tick);
      else if ((t - t0) / 45 > 40 && !has('is-suspended')) { slow = true; update(); }
    };
    requestAnimationFrame(tick);
  }

  // ── light on the glass: one listener for the window, and sixty writes a second at most, whatever the screen's rate.
  // --gx/--gy are the lit element's own (shell.css: they are not inherited), so nothing else is worked out again. ──
  let px = 0, py = 0, over = null, lit = null, waiting = false, shone = 0;
  function dark() {
    if (!lit) return;
    // Back to where the light rests, in a quarter of a second (`is-unlit`, shell.css).
    const el = lit;
    lit = null;
    el.classList.add('is-unlit');
    el.style.removeProperty('--gx');
    el.style.removeProperty('--gy');
    setTimeout(() => { if (el !== lit) el.classList.remove('is-unlit'); }, 300);
  }
  function shine(now) {
    if (now - shone < 15) { requestAnimationFrame(shine); return; }
    waiting = false;
    shone = now;
    const el = has('is-suspended') || has('is-contrast') || has('is-opaque') || has('is-still') ? null : over?.closest?.('.glass,.play') || null;
    if (lit !== el) dark();
    if (!el) return;
    lit = el;
    el.classList.remove('is-unlit');
    const r = el.getBoundingClientRect();
    el.style.setProperty('--gx', `${Math.round((px - r.left) / k)}px`);
    el.style.setProperty('--gy', `${Math.round((py - r.top) / k)}px`);
  }
  addEventListener('pointermove', (e) => {
    px = e.clientX; py = e.clientY; over = e.target;
    if (!waiting) { waiting = true; requestAnimationFrame(shine); }
  }, { passive: true });
  document.documentElement.addEventListener('pointerleave', () => { over = null; if (!waiting) { waiting = true; requestAnimationFrame(shine); } });

  // ── tips: the element's own `title`, on glass ──
  let tip = null, tipOf = null, tipWait = 0;
  function tipHide() {
    clearTimeout(tipWait);
    if (tipOf?.getAttribute('aria-describedby') === 'ui-tip') tipOf.removeAttribute('aria-describedby');
    tipOf = null;
    tip?.classList.remove('on');
  }
  function tipShow(el) {
    const text = el.dataset.tip;
    if (!text || !el.isConnected) return;
    if (!tip) { tip = document.createElement('div'); tip.className = 'ui-tip glass is-over is-small'; tip.id = 'ui-tip'; tip.setAttribute('role', 'tooltip'); ui.append(tip); }
    tip.textContent = text;
    const r = el.getBoundingClientRect(), w = tip.offsetWidth, h = tip.offsetHeight, room = ui.offsetWidth;
    let x = Math.max(12, Math.min(room - w - 12, (r.left + r.width / 2) / k - w / 2)), y = r.top / k - h - 10;
    // (Under the two engines: over them it would hide what they are.)
    if (y <= 8 || el.closest('.vs-engines')) y = r.bottom / k + 10;
    // The bar's own go beside it, not over the entry next to theirs.
    const bar = el.closest('.rail,.vs-menu')?.getBoundingClientRect();
    if (bar) {
      x = bar.right / k + 10;
      if (x + w > room - 12) x = bar.left / k - w - 10;
      y = (r.top + r.height / 2) / k - h / 2;
    }
    tip.style.left = `${x}px`;
    tip.style.top = `${y}px`;
    // The system's own tip was said to who cannot see it: this one is too, unless the element's name says the same.
    if (!el.hasAttribute('aria-describedby') && el.getAttribute('aria-label') !== text) el.setAttribute('aria-describedby', 'ui-tip');
    tip.classList.add('on');
  }
  /** The help of a row when its second line is where it was cut (pages.css): its tip is the whole of it. */
  const helpCut = (el) => (el && el.scrollHeight > el.clientHeight + 2 && getComputedStyle(el).webkitLineClamp !== 'none' ? el : null);
  function tipAsk(el, wait, whole) {
    if (whole) el.dataset.tip = el.textContent;
    else if (el.hasAttribute('title')) {
      // The window's own tip takes the place of the system's; the name stays for who cannot see it.
      if (!el.hasAttribute('aria-label') && !el.textContent.trim()) el.setAttribute('aria-label', el.title);
      el.dataset.tip = el.title;
      el.removeAttribute('title');
    }
    if (el === tipOf) return;
    tipHide();
    tipOf = el;
    // Not what the element already says in sight (a name kept for who cannot see it, hidden by the styles, is not in sight).
    if (el.dataset.tip && (whole || el.dataset.tip !== el.innerText.trim())) tipWait = setTimeout(() => tipShow(el), wait);
  }
  document.addEventListener('pointerover', (e) => {
    const help = helpCut(e.target.closest?.('.prefs .hint')), el = help || e.target.closest?.('[title],[data-tip]');
    if (el) tipAsk(el, 500, !!help); else tipHide();
  });
  document.addEventListener('focusin', (e) => {
    let el = e.target.closest?.('[title],[data-tip]'), help = null;
    // With the keyboard, a row's control says the help that is cut.
    if (!el) el = help = [...(e.target.closest?.('.prefs .opt')?.querySelectorAll('.hint') || [])].find(helpCut);
    if (el && e.target.matches(':focus-visible')) tipAsk(el, 0, !!help); else tipHide();
  });
  for (const name of ['pointerdown', 'keydown', 'wheel']) document.addEventListener(name, tipHide, { capture: true, passive: true });
  addEventListener('blur', tipHide);

  // ── glass lists: the <select> stays where it is and keeps its value and its events; this is what is seen ──
  const SVG = 'http://www.w3.org/2000/svg';
  function chevron() {
    const svg = document.createElementNS(SVG, 'svg'), path = document.createElementNS(SVG, 'path');
    svg.setAttribute('viewBox', '0 0 24 24');
    svg.setAttribute('aria-hidden', 'true');
    path.setAttribute('d', 'M8 4 16 12 8 20');
    svg.append(path);
    return svg;
  }
  const kept = new WeakMap();
  let list = null;
  function listClose(back) {
    if (!list) return;
    const { veil, pop, key } = list;
    list = null;
    veil.remove();
    pop.remove();
    key.setAttribute('aria-expanded', 'false');
    key.removeAttribute('aria-controls');
    if (back) key.focus({ preventScroll: true });
  }
  function listOpen(sel, key) {
    listClose(false);
    tipHide();
    const veil = document.createElement('div'), pop = document.createElement('div'), box = document.createElement('div');
    veil.className = 'sel-veil';
    pop.className = 'sel-pop glass is-over';
    box.className = 'sel-list';
    box.id = 'sel-list';
    box.tabIndex = -1;
    box.setAttribute('role', 'listbox');
    box.setAttribute('aria-label', sel.getAttribute('aria-label') || sel.title || '');
    const rows = [...sel.options].map((o, i) => {
      const row = document.createElement('div'), text = document.createElement('span');
      row.className = 'sel-opt';
      row.id = `sel-opt-${i}`;
      row.setAttribute('role', 'option');
      row.setAttribute('aria-selected', String(i === sel.selectedIndex));
      if (o.disabled) row.setAttribute('aria-disabled', 'true');
      if (o.lang) row.lang = o.lang;
      text.dir = 'auto';
      text.textContent = o.textContent;
      row.append(text);
      row.addEventListener('click', () => choose(i));
      row.addEventListener('pointermove', () => mark(i, false));
      return row;
    });
    let at = Math.max(0, sel.selectedIndex), typed = '', typedAt = 0;
    const mark = (i, scroll = true) => {
      if (rows[i]?.hasAttribute('aria-disabled')) return;
      rows[at]?.removeAttribute('data-active');
      at = i;
      rows[at].setAttribute('data-active', '');
      box.setAttribute('aria-activedescendant', rows[at].id);
      if (scroll) rows[at].scrollIntoView({ block: 'nearest' });
    };
    const step = (from, by) => {
      for (let i = from + by; i >= 0 && i < rows.length; i += by) if (!rows[i].hasAttribute('aria-disabled')) return i;
      return at;
    };
    function choose(i) {
      if (rows[i].hasAttribute('aria-disabled')) return;
      const changed = sel.selectedIndex !== i;
      sel.selectedIndex = i;
      listClose(true);
      if (changed) sel.dispatchEvent(new Event('change', { bubbles: true }));
    }
    box.append(...rows);
    pop.append(box);
    box.addEventListener('keydown', (e) => {
      if (e.key === 'Tab') { listClose(true); return; }
      e.stopPropagation();
      if (e.key === 'Escape') { e.preventDefault(); listClose(true); return; }
      if (e.key === 'Enter' || e.key === ' ') { e.preventDefault(); choose(at); return; }
      const to = { ArrowDown: () => step(at, 1), ArrowUp: () => step(at, -1), Home: () => step(-1, 1), End: () => step(rows.length, -1), PageDown: () => step(Math.min(rows.length - 1, at + 7) - 1, 1), PageUp: () => step(Math.max(0, at - 7) + 1, -1) }[e.key];
      if (to) { e.preventDefault(); mark(to()); return; }
      if (e.key.length !== 1 || e.ctrlKey || e.altKey || e.metaKey) return;
      // Letters go to the next choice that starts with them, as in the system's own lists.
      typed = e.timeStamp - typedAt > 700 ? e.key : typed + e.key;
      typedAt = e.timeStamp;
      const want = typed.toLocaleLowerCase(), from = typed.length > 1 ? at : at + 1;
      for (let n = 0; n < rows.length; n++) {
        const i = (from + n) % rows.length;
        if (!rows[i].hasAttribute('aria-disabled') && rows[i].textContent.trim().toLocaleLowerCase().startsWith(want)) { mark(i); break; }
      }
    });
    veil.addEventListener('pointerdown', (e) => { e.preventDefault(); listClose(true); });
    ui.append(veil, pop);
    // Under the value it belongs to, its right edges together; above it when the window ends first.
    const r = key.getBoundingClientRect(), W = ui.offsetWidth, H = ui.offsetHeight;
    const width = Math.min(720, Math.max(300, pop.offsetWidth + 16, r.width / k + 28));
    pop.style.width = `${width}px`;
    pop.style.left = `${Math.max(16, Math.min(W - width - 16, r.right / k - width + 14))}px`;
    const above = r.top / k - 24, tall = pop.offsetHeight, page = key.closest('.g-inner'), foot = page?.querySelector('.g-foot');
    let below = H - r.bottom / k - 24;
    // It stops over the page's foot, so that its key stays in sight, or at its glass, while there is room for a few choices.
    const clear = page ? (foot ? foot.getBoundingClientRect().top : page.getBoundingClientRect().bottom) / k - r.bottom / k - 16 : below;
    if (clear >= 260 || above >= 260) below = Math.min(below, clear);
    // A list that does not fit shows whole choices (60 each with its gap, 24 of its edges).
    const whole = (room) => Math.floor((Math.max(160, Math.min(560, room)) - 24) / 60) * 60 + 24;
    if (tall <= below || below >= above) { pop.style.top = `${r.bottom / k + 8}px`; pop.style.maxHeight = `${tall <= Math.min(560, below) ? tall : whole(below)}px`; }
    else { const high = tall <= Math.min(560, above) ? tall : whole(above); pop.style.maxHeight = `${high}px`; pop.style.top = `${Math.max(16, r.top / k - 8 - high)}px`; pop.style.transformOrigin = '100% 100%'; }
    list = { veil, pop, key };
    key.setAttribute('aria-expanded', 'true');
    key.setAttribute('aria-controls', 'sel-list');
    mark(at);
    box.focus({ preventScroll: true });
  }
  function listFor(sel) {
    if (kept.has(sel) || sel.multiple || sel.size > 1) return;
    const key = document.createElement('button'), text = document.createElement('span');
    key.type = 'button';
    key.className = 'sel';
    key.setAttribute('role', 'combobox');
    key.setAttribute('aria-haspopup', 'listbox');
    key.setAttribute('aria-expanded', 'false');
    text.dir = 'auto';
    key.append(text, chevron());
    const sync = () => {
      const now = sel.selectedOptions[0]?.textContent || '';
      if (text.textContent !== now) text.textContent = now;
      key.disabled = sel.disabled || !!sel.closest('fieldset:disabled');
      const name = sel.getAttribute('aria-label') || sel.title || '';
      key.setAttribute('aria-label', name ? `${name}: ${now}` : now);
      if (sel.dataset.focus) key.dataset.focus = sel.dataset.focus;
    };
    kept.set(sel, sync);
    sel.classList.add('is-kit');
    sel.tabIndex = -1;
    sel.setAttribute('aria-hidden', 'true');
    sel.addEventListener('focus', () => key.focus({ preventScroll: true }));
    key.addEventListener('click', () => listOpen(sel, key));
    key.addEventListener('keydown', (e) => {
      if (['ArrowDown', 'ArrowUp'].includes(e.key)) { e.preventDefault(); listOpen(sel, key); }
    });
    sel.after(key);
    sync();
    // The page gave the list the keyboard before it was dressed: it goes to what is seen.
    if (document.activeElement === sel) key.focus({ preventScroll: true });
  }
  // A value set by the page itself fires no event of its own: every value is read again after any change.
  const resync = () => { for (const sel of ui.querySelectorAll('select.is-kit')) kept.get(sel)?.(); };
  document.addEventListener('change', () => requestAnimationFrame(resync), true);
  document.addEventListener('click', () => requestAnimationFrame(resync), true);

  // ── sliders: the lit part of the track ──
  const filled = (el) => {
    const min = Number(el.min) || 0, max = el.max === '' ? 100 : Number(el.max);
    el.style.setProperty('--p', String(max > min ? Math.round(1000 * (Number(el.value) - min) / (max - min)) / 10 : 0));
  };
  document.addEventListener('input', (e) => { if (e.target.type === 'range') filled(e.target); }, true);

  // ── tabs: the pill slides from the tab it was on ──
  let tabWas = null;
  function tabs(el) {
    const now = el.querySelector('[aria-current=page]');
    if (!now) return;
    const set = (left, width) => { el.style.setProperty('--tab-left', `${left}px`); el.style.setProperty('--tab-width', `${width}px`); };
    // Too many words for the row: closer together first, and sliding if that is not enough.
    el.classList.remove('is-wide', 'is-wider', 'is-sliding');
    if (el.scrollWidth > el.clientWidth + 1) el.classList.add('is-wide');
    if (el.scrollWidth > el.clientWidth + 1) el.classList.add('is-wider');
    if (el.scrollWidth > el.clientWidth + 1) el.classList.add('is-sliding');
    el.setAttribute('data-motion', '');
    el.setAttribute('data-initial', '');
    if (tabWas && tabWas.group === el.dataset.group && !still()) { set(tabWas.left, tabWas.width); void el.offsetWidth; el.removeAttribute('data-initial'); }
    set(now.offsetLeft, now.offsetWidth);
    void el.offsetWidth;
    el.removeAttribute('data-initial');
    tabWas = { group: el.dataset.group, left: now.offsetLeft, width: now.offsetWidth };
    now.scrollIntoView({ block: 'nearest', inline: 'nearest' });
  }
  // ── the foot of the first page and of a panel: long words go closer together before they take two lines ──
  function foot(el) {
    el.classList.remove('is-tight', 'is-parted');
    const small = [...el.querySelectorAll('.vs-options,.vs-history,.btn.quiet')];
    const parted = () => el.scrollWidth > el.clientWidth + 1 || small.some((b) => b.offsetHeight > 52);
    if (parted()) el.classList.add('is-tight');
    if (parted()) el.classList.add('is-parted');
  }
  const feet = () => { for (const el of ui.querySelectorAll('.vs-foot,.g-foot')) foot(el); };
  addEventListener('resize', feet);
  document.fonts.ready.then(() => { tabWas = null; for (const el of ui.querySelectorAll('.g-tabs')) tabs(el); feet(); });

  // ── whatever is drawn, by any page: its lists, sliders and tabs take the window's own form ──
  function dress(node) {
    if (node.nodeType !== 1) return;
    if (node.matches('select')) listFor(node); else for (const sel of node.querySelectorAll('select')) listFor(sel);
    if (node.matches('input[type=range]')) filled(node); else for (const el of node.querySelectorAll('input[type=range]')) filled(el);
    for (const el of node.matches('.g-tabs') ? [node] : node.querySelectorAll('.g-tabs')) tabs(el);
    for (const el of node.querySelectorAll('.vs-foot,.g-foot')) foot(el);
  }
  new MutationObserver((all) => {
    if (list && !list.key.isConnected) listClose(false);
    for (const m of all) for (const node of m.addedNodes) dress(node);
    under();
  }).observe(ui, { childList: true, subtree: true, attributes: true, attributeFilter: ['hidden'] });
  dress(ui);

  // ── the keyboard in the bar and in a panel's tabs: the arrows go from one to the next; Enter opens it ──
  document.addEventListener('keydown', (e) => {
    if (e.ctrlKey || e.altKey || e.metaKey) return;
    // (The list under "more" has its own arrows, in app.js.)
    const tab = e.target.closest?.('.g-tabs button'), place = !tab && e.target.closest?.('.rail button');
    if (!tab && !place) return;
    const all = [...(tab || place).parentNode.querySelectorAll('button')];
    const back = tab && getComputedStyle(tab.parentNode).direction === 'rtl';
    const by = { [tab ? (back ? 'ArrowLeft' : 'ArrowRight') : 'ArrowDown']: 1, [tab ? (back ? 'ArrowRight' : 'ArrowLeft') : 'ArrowUp']: -1 }[e.key];
    const to = by ? all[(all.indexOf(tab || place) + by + all.length) % all.length] : e.key === 'Home' ? all[0] : e.key === 'End' ? all[all.length - 1] : null;
    if (!to) return;
    e.preventDefault();
    e.stopPropagation();
    to.focus();
  }, true);

  window.SuspectStage = Object.freeze({
    /** The page in sight: `place` is the bar's entry it belongs to. `open`: the game itself is running. `starting`: a start of the game is preparing. */
    page(page, group, engine, open, starting) {
      const key = page === 'play' ? 'play' : group || 'graphics';
      if (engine !== engineNow) { engineNow = engine; scene?.setEngine(engine); }
      root.dataset.engine = engine;
      if (page !== pageNow) { root.classList.toggle('is-same-group', key === place && page !== 'play'); pageNow = page; listClose(false); tipHide(); }
      if (!passing) { game = !!open; rest(); }
      const on = !!starting && page === 'play';
      if (!on && !passing) launch(false);
      if (key !== place) { place = key; scene?.setPose(poseOf(key), { duration: 420 }); }
      if (on) launch(true);
    },
    /** A message of the engine, as it came. `start`: it is a start of the game, not a preparation alone. */
    engine(p, page, start) {
      if (p.state === 'compiling' || p.state === 'compiled') return;
      if (p.state === 'preparing') {
        if (start && page === 'play') launch(true);
        // The S opens as far as the engine has measured, and no further.
        if (way && p.percent != null) way.setProgress(p.parts > 0 ? (Math.max(1, p.part) - 1 + p.percent / 100) / p.parts : p.percent / 100);
        return;
      }
      if (p.state === 'running') {
        const through = way;
        way = null;
        const frozen = () => {
          passing = launching = false;
          root.classList.remove('is-launch', 'is-gone');
          // The S is back in its place, in one still frame, before everything stops.
          if (scene) { scene.setPose(poseOf(place), { duration: 0 }); scene.pause(); scene.resume(); scene.render(); }
          game = true;
          rest();
        };
        // (An end that comes before the way in is over takes `passing` back: nothing is frozen for a game that is not there.)
        if (through && launching) { passing = true; root.classList.add('is-gone'); through.complete(); through.done.then(() => { if (passing) frozen(); }); } else frozen();
        return;
      }
      // Closed, failed or cancelled: the window is itself again, and says what happened where it always does.
      const cut = passing;
      game = passing = false;
      root.classList.remove('is-gone');
      launch(false);
      // The way in was cut short in the dark: the S comes back to its place.
      if (cut) scene?.setPose(poseOf(place), { duration: 420 });
      rest();
    },
    /** The launcher's settings and the program's hint of the PC, when they are read or change. */
    apply(boot) {
      asked = boot?.config?.ui_quality || 'auto';
      calm = !!boot?.config?.reduced_motion;
      hint = !!boot?.ui_light;
      update();
    },
    intro,
    /** A game started with Suspect Boost is open, or over. */
    boosted(on) { boosted = on; update(); },
    /** The program's word on the window: in sight or minimized, and with the keyboard or without (the scene goes slower then). */
    windowState(w) {
      clearTimeout(settle);
      // Restored, the state bounces for an instant: the last word is the good one.
      settle = setTimeout(() => {
        visible = w?.visible !== false && document.visibilityState === 'visible';
        if (typeof w?.focused === 'boolean') scene?.setFocused?.(w.focused);
        rest();
      }, w?.visible === false ? 0 : 200);
    },
    /** For tests and measures. */
    info: () => ({ scale: s, place, launching, game, visible, light: light(), still: still(), scene: scene?.info() || null }),
  });
})();
