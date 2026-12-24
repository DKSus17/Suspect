// SPDX-License-Identifier: GPL-3.0-or-later
// "Prepare now" of the later engines, and what follows it: nothing, a notice, or the PC turned off. It is asked each
// time and kept nowhere. The program counts the 60 seconds and decides (`poweroff.rs`); this window shows them with a
// large Cancel, and asks for them only once they are on the screen.
'use strict';

/** What the preparation going on is followed by, '' without one; and how the last one ended. */
const prep = { after: '', ended: null };

/** What follows is chosen by the button that starts it: none of them is chosen beforehand. */
function askPrepare() {
  return new Promise((resolve) => {
    const before = document.activeElement;
    const end = (after) => {
      $('modal').hidden = true;
      $('modal').replaceChildren();
      document.removeEventListener('keydown', keys);
      before?.focus?.();
      resolve(after);
    };
    const keys = (e) => { if (e.key === 'Escape') end(''); };
    const cancel = btn(say('cancel'), () => end(''), 'quiet');
    // An engine that does not say at the end whether everything was saved would leave the PC on (`poweroff.rs`).
    const old = !S.boot.says_whole;
    const pick = (after, key, about, disabled) => h('button', { type: 'button', class: 'btn prep-pick', 'data-after': after, disabled, onclick: () => disabled || end(after) }, h('b', null, say(key)), about && h('span', null, say(about)));
    $('modal').replaceChildren(h('div', { class: 'dialog prep', role: 'dialog', 'aria-modal': 'true', 'aria-label': say('prepare_now') },
      h('h2', null, say('prepare_now')), h('p', null, say('prepare_about')), S.boot.shaders === 'none' && h('p', { class: 'note' }, say('prepare_first')),
      h('div', { class: 'prep-picks' }, pick('tell', 'prepare_tell'), pick('off', 'prepare_off', old ? 'prepare_off_old' : 'prepare_off_about', old), pick('nothing', 'prepare_only')),
      h('div', { class: 'row-flex' }, cancel)));
    $('modal').hidden = false;
    document.addEventListener('keydown', keys);
    cancel.focus();
  });
}

async function prepareNow() {
  const after = toml() ? await askPrepare() : 'nothing';
  if (!after) return;
  prep.ended = null;
  prep.after = after;
  S.engine = { state: 'preparing', stage: '' };
  draw();
  if ((await attempt('prepare', { after })) === undefined) {
    prep.after = '';
    S.engine = { state: 'idle' };
    draw();
  }
}

/** Under the progress: what comes at the end, and the way out of it. */
function prepareLine() {
  if (prep.after !== 'off') return null;
  return h('div', { class: 'spread note prep-then' }, h('span', null, say('prepare_then_off')), btn(say('prepare_keep_on'), async () => {
    if ((await attempt('poweroff_cancel')) !== undefined) leftOn();
  }, 'quiet'));
}

/** The PC is not turned off after this preparation: the window says when it ends instead. */
function leftOn() {
  if (prep.after === 'off') prep.after = 'tell';
  if (S.engine.state === 'preparing' && $('play-slot')) $('play-slot').replaceChildren(...playButton());
}

/** Beside the checks before playing: there for the later engines at any time, after a driver update for one. */
function prepareBlock() {
  const b = S.boot;
  if (!b.chosen || !b.game_ok || working() || (b.prepared && !toml())) return null;
  return h('div', { style: 'margin-top:16px' }, b.shaders === 'partly' && h('p', { class: 'note', style: 'margin-bottom:10px' }, say('shaders_partly')), btn(say('prepare_now'), prepareNow));
}

/** On the first page: that nothing is prepared yet, or not everything, or how the last preparation ended. */
function prepareNotice() {
  const b = S.boot;
  const e = prep.ended;
  if (e && !working()) {
    const bad = Boolean(e.error || e.missing || e.held);
    const close = btn(say('close'), () => { prep.ended = null; draw(); }, 'quiet');
    return h('div', { class: `callout ${bad ? 'bad' : ''}`, style: 'margin-top:16px', role: 'status' }, h('span', null, preparedText(e)), close);
  }
  if (!b.shaders || !b.chosen || !b.game_ok || working()) return null;
  return h('div', { class: 'callout', style: 'margin-top:16px' }, h('span', null, say(`shaders_${b.shaders}`)), btn(say('prepare_now'), prepareNow));
}

function preparedText(e) {
  const parts = [];
  if (e.error) parts.push(say('prepared_failed', errorText(e.error)));
  else if (e.missing) parts.push(say('prepared_missing', num(e.made), num(e.missing)));
  else if (e.missing == null) parts.push(say('prepared_unknown'));
  else parts.push(say('prepared_done', num(e.made)));
  if (e.held) parts.push(say(e.held));
  return parts.join(' ');
}

/** The program says how a preparation ended. */
async function prepareEnded({ payload: p }) {
  prep.after = '';
  // The player stopped it: there is nothing to tell them.
  if (p.error === 'cancelled') return;
  prep.ended = { ...p, held: p.after === 'off' && !p.off ? 'poweroff_stays' : '' };
  // A failure is said by the program's own word on it.
  if (p.after === 'tell' && !p.error) toast(preparedText(prep.ended), Boolean(p.missing));
  if (p.off) await countDown();
}

const HELD = { cancelled: 'poweroff_stays', refused: 'poweroff_refused', launcher: 'poweroff_launcher' };

/** The countdown, over whatever else is on the screen. */
async function countDown() {
  const left = h('b', { class: 'prep-left num', id: 'poweroff-left', 'aria-live': 'off' }, '60');
  const stop = async () => {
    cancel.disabled = true;
    await attempt('poweroff_cancel');
  };
  const cancel = h('button', { type: 'button', class: 'btn primary prep-stop', id: 'poweroff-stop', onclick: stop }, say('poweroff_stop'));
  const keys = (e) => { if (e.key === 'Escape') stop(); };
  const box = h('div', { class: 'prep-off', id: 'poweroff', role: 'alertdialog', 'aria-modal': 'true', 'aria-label': say('poweroff_in') },
    h('div', { class: 'dialog' }, h('p', null, say('poweroff_in')), left, h('p', { class: 'note' }, say('poweroff_unsaved')), cancel));
  document.body.append(box);
  document.addEventListener('keydown', keys);
  cancel.focus();
  let end;
  try {
    end = await call('poweroff_count');
  } catch (e) {
    end = 'refused';
  }
  document.removeEventListener('keydown', keys);
  if (end === 'off') {
    // Windows is closing everything. A program with something unsaved can hold it, so the way back to the window stays.
    left.textContent = '';
    box.querySelector('p').textContent = say('poweroff_going');
    cancel.replaceWith(btn(say('close'), () => box.remove(), 'quiet'));
    return;
  }
  box.remove();
  if (prep.ended) prep.ended.held = HELD[end] || 'poweroff_busy';
  if (S.page === 'play') draw();
}

/** The seconds left; none of them: the PC slept while the shaders were being made, and it is left on. */
function countTo({ payload }) {
  if (payload == null) return leftOn();
  const el = $('poweroff-left');
  if (el) el.textContent = num(payload);
}
