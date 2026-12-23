// SPDX-License-Identifier: GPL-3.0-or-later
// The graphics options as one short code, for another player or for the menu in the game (F10): to copy the one of
// here, and to look at what another one changes before it is used.
'use strict';

const LONGEST_SHARE = 4096;

/** The panel of "Presets & copies". `S.share` holds the code made here or the one looked at, while the options are those
 * it was made from: after any change it says nothing true any more. */
function sharePanel() {
  const v = S.view;
  const { made, look, text } = S.share?.of === v ? S.share : {};
  const list = (key, ids) => ids.length > 0 && h('p', { class: 'note' }, say(key, ids.map(nameOf).join(', ')));
  const copy = async () => {
    const made = await attempt('share_make');
    if (!made) return;
    // It is on the panel too, for when the clipboard does not take it.
    S.share = { of: v, made };
    const taken = await navigator.clipboard.writeText(made.code).then(() => true, () => false);
    await draw();
    if (taken) toast(say('share_copied', made.code));
  };
  const paste = async () => {
    const text = await dialog(say('share_paste'), { input: '', max: LONGEST_SHARE, yes: say('share_see') });
    const look = text && (await attempt('share_look', { text }));
    if (!look) return;
    S.share = { of: v, look, text };
    await draw();
  };
  const use = async () => {
    if (await settingsDo('share_use', { text })) toast(say('done'));
  };
  const close = () => {
    S.share = null;
    return draw();
  };
  const changes = look?.changes ?? [];
  // What this card or this version cannot take is not what the player already has.
  const same = look?.kept.length || look?.unknown ? 'share_no_change' : 'share_same';
  return panel(say('share_title'), say('share_sub'), h('p', { class: 'note' }, say('share_not')),
    h('div', { class: 'row-flex', style: 'margin-top:14px' }, btn(say('share_copy'), copy, 'primary', { 'data-focus': 'share-copy' }), btn(say('share_paste'), paste, '', { 'data-focus': 'share-paste' }), v.undo?.[0] === 'share' && undoButton()),
    made && [h('pre', { class: 'share-code' }, made.code), list('share_left', made.left), list('share_fixed', made.fixed)],
    look && h('div', { class: 'share-look', role: 'status' }, changes.length ? [h('h3', { class: 'o-h3' }, say('share_changes', changes.length)), differences(changes)] : h('p', { class: 'note' }, say(same)),
      list('share_kept', look.kept), look.unknown > 0 && h('p', { class: 'note' }, say('share_unknown', look.unknown)),
      h('div', { class: 'row-flex', style: 'margin-top:12px' }, changes.length > 0 && btn(say('apply'), use, 'primary', { disabled: v.running }), btn(say(changes.length ? 'cancel' : 'ok'), close))));
}
