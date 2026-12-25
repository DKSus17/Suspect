// SPDX-License-Identifier: GPL-3.0-or-later
// The settings of another launcher: those found on this PC or a folder or file chosen by hand, what they would change
// here, and what of it to bring. Nothing changes before the player says so (src-tauri/src/elsewhere.rs).
'use strict';

const IMPORT_FROM = { tequila: 'Tequila', vodka: 'VODKA', lmb: 'larp-more-better', bogdy: 'VIctory Bogdy', coroq: 'Coroq', kelvaroq: 'Kelvaroq' };
const importName = (o) => [IMPORT_FROM[o.source] || say('import_src_file'), o.version].filter(Boolean).join(' ');
/** `wanted`: the look that is being made, {path, ask}, which is what the switches say meanwhile. `using`: an import is
 * under way. */
const IMPORTING = { turn: 0, wanted: null, using: false };

/** Until the page is drawn again: its button to apply is of a look that no longer counts, or everything in it. */
function importHold(all) {
  for (const el of $('o-import')?.querySelectorAll('button, input') || []) if (all || el.dataset.focus === 'import-apply') el.disabled = true;
}

/** Gives the focus to the first of these that is there and can be used. */
function importFocus(...keys) {
  const all = [...($('o-import')?.querySelectorAll('button') || [])];
  keys.map((key) => all.find((el) => el.dataset.focus === key && !el.disabled)).find(Boolean)?.focus({ preventScroll: true });
}

/** Looks at what `path` has, with the groups of `ask`; what was there stays when it cannot be read. A later look wins
 * over one that is still being made. */
async function importLook(path, ask) {
  const turn = ++IMPORTING.turn;
  const of = S.view;
  IMPORTING.wanted = { path, ask };
  importHold();
  const look = await attempt('import_look', { path, ask });
  if (turn !== IMPORTING.turn) return;
  IMPORTING.wanted = null;
  if (look) S.import = { of, path, ask, look };
  await draw();
}

/** Brings what is on screen, once: a second press, or one while a group is being changed, does nothing. */
async function importUse(state) {
  if (IMPORTING.using || IMPORTING.wanted || S.import !== state) return;
  const { path, ask, look } = state;
  const before = cfg().game_dir;
  IMPORTING.using = true;
  importHold(true);
  try {
    const view = await attempt('import_use', { path, ask, stamp: look.stamp });
    if (!view) {
      // Something moved since it was looked at: what is shown is not what would be done.
      await importLook(path, ask);
      return importFocus('import-apply', 'import-close');
    }
    // The launcher's own file has changed too: the game's folder, and that this was offered.
    await reload();
    if (ask.game && look.game.there) await refreshChecks();
    S.view = view;
    S.import = { of: view, done: look, folder: ask.game && look.game.there, before };
    await draw();
    importFocus('undo', `import-${path}`, 'import-folder');
    toast(say('import_done', importName(look)));
  } finally {
    IMPORTING.using = false;
  }
}

/** What has no place here, by the name the other launcher gives it. */
const importLeft = (left) => left.length > 0 && h('details', null, h('summary', null, `${say('brought_left')}: ${left.length}`),
  h('ul', { class: 'o-diff' }, left.map((l) => h('li', null, `${l.old}${l.value ? `: ${l.value}` : ''} · ${say(`left_${l.why}`)}`))));

/** The keys that change, each action by its name. */
function importKeys(keys) {
  const word = (w) => (w === '' ? say('v_default') : w.toLowerCase() === 'none' ? say('opt_no_key') : w);
  const name = (d) => { const action = d.key.split('.').pop(); return KEY_TEXT[action.toLowerCase()]?.[spanish() ? 1 : 0] || action; };
  return h('details', null, h('summary', null, say('import_keys', keys.length)), h('ul', { class: 'o-diff' }, keys.map((d) => h('li', null, `${name(d)}: ${word(d.now)} → ${word(d.then)}`))));
}

const importChanged = (look) => look.changes.length > 0 || look.keys.changes.length > 0;

/** The changes of a look, before they are done or after. */
function importChanges(look, folder) {
  const keys = look.keys.changes;
  return [look.changes.length > 0 && [h('h3', { class: 'o-h3' }, say('share_changes', look.changes.length)), differences(look.changes, true)],
    keys.length > 0 && [importKeys(keys), !look.keys.whole && h('p', { class: 'note' }, say('keys_old_part'))],
    folder && h('p', { class: 'note' }, `${say('import_game')}: ${look.game.path}`),
    look.kept.length > 0 && h('p', { class: 'note' }, say('share_kept', look.kept.map(nameOf).join(', '))), importLeft(look.left)];
}

function importPreview(state) {
  const { path, look } = state;
  const { running } = S.view;
  const now = () => (IMPORTING.wanted?.path === path ? IMPORTING.wanted.ask : state.ask);
  const ask = now();
  // From what the switches say now, which may be ahead of the look on screen.
  const again = (change) => importLook(path, { ...now(), ...change });
  const group = (key, name, sub) => optionRow(say(name), sub, h('input', { type: 'checkbox', class: 'switch', checked: ask[key], 'data-focus': `import-${key}`, onchange: (e) => again({ [key]: e.target.checked }) }));
  const folder = look.game.there && ask.game;
  const unsaid = ask.controls && look.keys.asks && !ask.pad;
  const changed = importChanged(look);
  const any = changed || folder;
  const cancel = async () => {
    IMPORTING.turn++;
    IMPORTING.wanted = S.import = null;
    await draw();
    importFocus(`import-${path}`, 'import-folder');
  };
  return h('div', { class: 'share-look', role: 'status' }, h('h3', { class: 'o-h3' }, `${say('import_saved', importName(look))}${look.at ? ` · ${when(look.at)}` : ''}`),
    look.notes.map((n) => h('p', { class: 'note warn-t' }, say(`import_n_${n}`))),
    group('picture', 'import_picture', say('import_picture_sub')), group('controls', 'import_controls'),
    ask.controls && look.keys.asks && optionRow(say('import_pad'), say('import_pad_sub'), choice(ask.pad, ['default', 'classic'], (pad) => say(`keys_old_${pad}`), (pad) => again({ pad }), null)),
    look.game.there && group('game', 'import_game', say(look.game.ours ? 'import_game_ours' : 'import_game_sub', look.game.path)),
    importChanges(look, folder), !any && !unsaid && h('p', { class: 'note' }, say('import_same')),
    changed && h('p', { class: 'note' }, say('import_copy')), folder && h('p', { class: 'note' }, say('import_game_undo')), running && runningNote(),
    h('div', { class: 'row-flex', style: 'margin-top:12px' }, (any || unsaid) && btn(say('apply'), () => importUse(state), 'primary', { disabled: running || unsaid || !!IMPORTING.wanted, 'data-focus': 'import-apply' }),
      btn(say(any || unsaid ? 'cancel' : 'ok'), cancel, '', { 'data-focus': 'import-close' })));
}

/** What was done. An undo takes the options and keys back, and not the folder of the game. */
const importResult = ({ done, folder, before }) => h('div', { class: 'share-look', role: 'status' }, h('h3', { class: 'o-h3' }, say('import_done', importName(done))), importChanges(done, folder),
  folder && h('p', { class: 'note' }, say('import_game_undo'), before && ` ${say('import_game_was', before)}`));

/** On the settings page. `S.import` is of the options as they were when it was looked at: after any change of them it
 * says nothing true any more. */
async function importPanel() {
  const v = S.view;
  const { found = [] } = (await attempt('import_find', { asked: true })) || {};
  const state = S.import?.of === v ? S.import : null;
  // The folder of the game only comes by itself where there is none.
  const first = (path) => path && importLook(path, { picture: true, controls: true, game: !S.boot.game_ok, pad: null });
  const pick = async (what) => first(await T.dialog.open(what));
  // After one that only changed the folder, the last change is another import.
  const undo = v.undo?.[0] === 'import' && !(state?.done && !importChanged(state.done));
  const box = panel(say('import_title'), say('import_sub'),
    found.map((f) => optionRow(importName(f), f.problem ? errorText(f.problem) : when(f.at), btn(say('share_see'), () => first(f.path), '', { disabled: !!f.problem, 'data-focus': `import-${f.path}` }))),
    !found.length && h('p', { class: 'note' }, say('import_none')),
    h('div', { class: 'row-flex', style: 'margin-top:14px' }, btn(say('import_folder'), () => pick({ directory: true }), '', { 'data-focus': 'import-folder' }),
      btn(say('import_file'), () => pick({ filters: [{ name: say('import_files'), extensions: ['toml', 'json', 'ini', 'txt'] }] }), '', { 'data-focus': 'import-file' }), undo && undoButton()),
    state?.look && importPreview(state), state?.done && importResult(state));
  box.id = 'o-import';
  return box;
}

/** The same place with an engine whose settings are another file: why it is not there. */
const importNotHere = () => panel(say('import_title'), say('import_engine'), btn(say('go_versions'), () => go('versions'), '', { 'data-focus': 'import-versions' }));

/** On the first page, once: that there is another launcher here, to who has chosen nothing in this one yet. The page
 * does not wait for it: other programs' files are read, and they may be many. */
function importOffer() {
  if (!toml() || cfg().import_seen) return null;
  // Asked once each time the player comes to the page (`go`), and not at each redraw of it.
  const fresh = !S.importAsked;
  if (!fresh && S.importOffered === false) return null;
  const place = h('div', { id: 'vs-import' });
  const later = async () => {
    await save((c) => { c.import_seen = true; });
    await draw();
  };
  const see = async () => {
    await go('settings');
    $('o-import')?.scrollIntoView({ block: 'start' });
  };
  const show = (names) => place.dataset.names !== names && Object.assign(place.dataset, { names }) && place.replaceChildren(h('div', { class: 'callout', style: 'margin-top:16px' }, h('span', null, say('import_offer', names)),
    h('div', { class: 'row-flex', style: 'flex-shrink:0' }, btn(say('import_later'), later, 'quiet', { 'data-focus': 'import-later' }), btn(say('share_see'), see, '', { 'data-focus': 'import-see' }))));
  if (S.importOffered) show(S.importOffered);
  if (fresh) {
    // Only an offer: what goes wrong is said where the player asks for it.
    S.importAsked = call('import_find', { asked: false }).catch(() => null).then((answer) => {
      const { offer, found = [] } = answer || {};
      S.importOffered = !!offer && [...new Set(found.filter((f) => f.brings).map((f) => importName({ source: f.source })))].join(', ');
    });
  }
  if (fresh || !S.importOffered) S.importAsked.then(() => (S.importOffered && !cfg().import_seen ? show(S.importOffered) : place.replaceChildren()));
  return place;
}
