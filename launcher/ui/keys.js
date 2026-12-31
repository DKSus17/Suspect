// SPDX-License-Identifier: GPL-3.0-or-later
// SUSPECT NATIVE's keys: a row for what a player calls one key, over the several lines it is in Native's file
// (`native_keys.rs`). The names are in keys-words.js.
'use strict';

/** The parts of the page, in order. */
const KEY_GROUPS = [['foot', 'kb_g_foot'], ['vehicle', 'kb_g_vehicle'], ['camera', 'sec_camera'], ['menu', 'kb_g_menu']];
/** Keys that are the same sign in every language. */
const KEY_SIGNS = { Up: '↑', Down: '↓', Left: '←', Right: '→', CapsLock: 'Caps Lock', PageUp: 'Page Up', PageDown: 'Page Down', NumMul: 'Num *', NumAdd: 'Num +', NumSub: 'Num -', NumDecimal: 'Num .', NumDiv: 'Num /' };
/** The mouse's buttons as the browser numbers them. */
const MOUSE_KEYS = ['Mouse1', 'Mouse3', 'Mouse2', 'Mouse4', 'Mouse5'];

/** A key of the file in the player's words, with the sign it has on this keyboard. */
function keyWord(view, name) {
  if (/^(Space|Mouse[123]|Wheel(Up|Down))$/.test(name)) return say(`kb_${name}`);
  const [, side, key] = /^([LR])(Shift|Ctrl|Alt)$/.exec(name) || [];
  if (side) return say(`kb_${side}`, key);
  if (/^Mouse/.test(name)) return say('kb_Mouse', name.slice(5));
  return KEY_SIGNS[name] || view.keys.find((k) => k.name === name)?.sign || name.replace(/^Num(?=\d)/, 'Num ');
}
const keyName = (row) => (/^weapon_\d$/.test(row.id) ? say('kb_slot', row.id.slice(-1)) : say(`kb_${row.id}`));

/** What else a key does where the row counts: other rows, or something that is on none. Rows that the file comes with on one key are meant to
 * share it (R reloads and punches), wherever they are now, and so is one whose key stands for another row's as it comes (Shift runs and leans a
 * motorbike). */
function keyClash(view, row, key) {
  const there = (uses) => uses.some((at) => row.uses.includes(at));
  const rows = view.rows.filter((r) => r.stock !== row.stock && ((r.key === key && there(r.uses)) || (r.also.includes(key) && key !== row.stock && there(r.at))));
  return { rows, more: !rows.length && key !== row.stock && !row.also.includes(key) && row.uses.some((at) => view.other[at]?.includes(key)) };
}

/** A row is not as the file comes: on another key, or without one that stood for its own. */
const keyMoved = (row) => row.key !== row.stock || row.lost;

/** `drop`: the key stands for the row's own and is not to any more. */
const keysSet = (changes) => nativeDo('native_keys_change', { changes: changes.map(([row, key, drop]) => ({ id: row.id, key, ...(drop && { drop }) })) });

/** A box that waits for the new key. One that is taken asks first; Escape leaves it as it was. */
function keyAsk(view, row) {
  const before = document.activeElement, modal = $('modal'), title = say('kb_new', keyName(row));
  const close = () => {
    for (const type of ['keydown', 'keyup']) document.removeEventListener(type, keys, true);
    modal.hidden = true;
    modal.replaceChildren();
    // What is under the box takes the keyboard again once stage.js has seen it closed.
    Promise.resolve().then(() => before?.focus?.());
  };
  const said = h('p', { class: 'note', role: 'status' }, say(row.wheel ? 'kb_press_wheel' : 'kb_press'));
  const zone = h('div', { class: 'key-zone', tabindex: '0', 'aria-label': title }, said);
  const foot = h('div', { class: 'row-flex' }, btn(say('cancel'), close, 'quiet'));
  let held = null, asking = false;
  const take = (key) => {
    if (!key) {
      said.replaceChildren(own(say('kb_cannot', ENGINES.native)));
      return said.classList.add('warn-t');
    }
    if (key === row.key) return close();
    const set = (...others) => { close(); return keysSet([[row, key], ...others]); };
    const { rows, more } = keyClash(view, row, key);
    if (!rows.length && !more) return set();
    // From here the keyboard is for the buttons.
    asking = true;
    // The others get this row's key, unless it is not for them or they would be in the way of a third there.
    const fits = (r) => r.key === key && (r.stock === row.key || (row.key !== 'Esc' && (r.wheel || !row.key.startsWith('Wheel')))) && keyClash(view, r, row.key).rows.every((x) => x === row || rows.includes(x));
    zone.replaceWith(h('div', { class: 'warn-t', role: 'alert' }, more ? say('kb_more') : say('kb_taken', keyWord(view, key), rows.map(keyName).join(', '))));
    const swap = row.key && rows.length > 0 && rows.every(fits) && btn(say('kb_swap'), () => set(...rows.map((r) => [r, row.key])), 'primary');
    const only = rows.length > 0 && rows.every((r) => r.key !== key) && btn(say('kb_only'), () => set(...rows.map((r) => [r, key, true])), 'primary');
    foot.append(...[btn(say('kb_both'), () => set()), swap, only].filter(Boolean));
    foot.querySelector('button').focus();
  };
  // Left and right, which the file tells apart, have one number in the browser.
  const code = (e) => ({ 16: 0xA0, 17: 0xA2, 18: 0xA4 }[e.keyCode] + (e.location === 2 ? 1 : 0) || e.keyCode);
  // A key counts when it is let go: that of the right Alt, which comes with a left Ctrl on many keyboards, is then the last one pressed. The whole
  // window is listened to: a click outside the box takes the keyboard from it.
  const keys = (e) => {
    if (e.key === 'Escape') { e.stopPropagation(); return e.type === 'keydown' && !e.repeat ? close() : null; }
    if (asking) return null;
    e.preventDefault();
    e.stopPropagation();
    if (e.type === 'keydown') { if (!e.repeat) held = code(e); return null; }
    return held === code(e) ? take(view.keys.find((k) => k.code === held)?.name) : null;
  };
  const box = h('div', { class: 'dialog glass is-over', role: 'dialog', 'aria-modal': 'true', 'aria-label': title }, h('p', null, title), zone, foot);
  zone.addEventListener('mousedown', (e) => { e.preventDefault(); held = MOUSE_KEYS[e.button]; });
  // (The right button's own menu comes after it is let go, and would open over what is under the box.)
  zone.addEventListener('mouseup', (e) => { e.preventDefault(); return held && held === MOUSE_KEYS[e.button] && held !== 'Mouse2' && take(held); });
  zone.addEventListener('contextmenu', (e) => { e.preventDefault(); return held === 'Mouse2' && take(held); });
  zone.addEventListener('wheel', (e) => { if (row.wheel && e.deltaY) { e.preventDefault(); take(e.deltaY < 0 ? 'WheelUp' : 'WheelDown'); } });
  modal.replaceChildren(box);
  modal.hidden = false;
  for (const type of ['keydown', 'keyup']) document.addEventListener(type, keys, true);
  zone.focus();
}

function keyLine(view, row) {
  const name = keyName(row), word = row.key ? keyWord(view, row.key) : say('opt_no_key'), moved = keyMoved(row);
  const { rows, more } = row.key ? keyClash(view, row, row.key) : { rows: [] };
  return h('div', { class: `opt o-line ${moved ? 'set' : ''}`, 'data-key': row.id },
    h('div', null, h('div', { class: 'name' }, name),
      row.also.length > 0 && h('div', { class: 'hint' }, say('kb_also', row.also.map((key) => keyWord(view, key)).join(', '))),
      (rows.length > 0 || more) && h('div', { class: 'hint o-note warn-t' }, more ? say('kb_more') : say('kb_same', rows.map(keyName).join(', ')))),
    h('div', { class: 'o-control' }, btn(word, () => keyAsk(view, row), '', { 'data-focus': `key-${row.id}`, 'aria-label': `${name}: ${word}` }),
      moved && h('button', { type: 'button', class: 'o-back', 'data-focus': `key-${row.id}`, title: say('opt_back'), 'aria-label': `${say('opt_back')}: ${name}`, onclick: () => keysSet([[row, row.stock]]) }, '↺')));
}

async function nativeKeys() {
  const view = await attempt('native_keys');
  const moved = view?.rows.filter(keyMoved) || [];
  const reset = async () => { if (await ask(say('kb_resetq'), { yes: say('keys_default_do'), danger: true })) await keysSet(moved.map((r) => [r, r.stock])); };
  const head = h('div', { class: 'head' }, h('h1', null, say('nav_controls')), view && !view.missing && h('div', { class: 'row-flex' },
    view.undo && btn(say('opt_undo'), () => nativeDo('native_keys_undo'), 'quiet', { 'data-focus': 'keys-undo' }),
    btn(say('keys_default_do'), reset, 'quiet', { disabled: !moved.length, 'data-focus': 'keys-reset' })));
  if (!view) return [head];
  // The controls may be left to Suspect's own keys or to a mod's, on the Mods page.
  const whose = (await call('native_options').catch(() => null))?.rows.find((r) => r.id === 'pc_controls')?.value || 'truekeys';
  return [head, h('div', { class: 'stack prefs' },
    whose !== 'truekeys' && h('div', { class: 'callout', role: 'status' }, h('span', null, say('kb_off', nativeOption('pc_controls')[0])), btn(say('nav_mods'), () => go('mods'), '', { 'data-focus': 'keys-mods' })),
    h('p', { class: 'note' }, view.missing ? say('kb_none', ENGINES.native) : say('kb_sub')),
    !view.missing && KEY_GROUPS.map(([group, title]) => panel(say(title), null, h('div', { class: 'o-rows' }, view.rows.filter((r) => r.group === group).map((r) => keyLine(view, r))))))];
}
