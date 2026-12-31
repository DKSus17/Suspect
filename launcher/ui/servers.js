// SPDX-License-Identifier: GPL-3.0-or-later
// The public servers of AmericasM, a multiplayer program apart from this one. The list is asked for while its page is in
// sight and not otherwise; "Join" opens the AmericasM already installed. What a server says of itself is written by
// whoever runs it: it is shown as text and nothing else.
const SERVERS = { list: null, error: '', installed: true, at: -Infinity, busy: false, find: '' };
/** A list younger than this is shown as it is when the page opens again, in ms. */
const SERVERS_KEEP = 60000;

const serverFull = (s) => s.places > 0 && s.players >= s.places;
/** Upper and lower case and accents are the same for who searches. */
const serverWords = (text) => text.normalize('NFD').replace(/\p{M}/gu, '').toLowerCase();
function serversFound() {
  const wanted = serverWords(SERVERS.find).split(/\s+/).filter(Boolean);
  return (SERVERS.list || []).filter((s) => { const all = serverWords([s.name, s.about, ...s.tags].join(' ')); return wanted.every((w) => all.includes(w)); });
}

async function serversRead() {
  if (SERVERS.busy) return;
  SERVERS.busy = true;
  serversDraw();
  const got = await attempt('servers_list');
  SERVERS.busy = false;
  if (got) {
    // What could not be read again stays as it was, and it is said.
    if (got.servers) Object.assign(SERVERS, { list: got.servers, at: Date.now() });
    Object.assign(SERVERS, { error: got.error, installed: got.installed });
  }
  serversDraw();
}

async function serverJoin(s) {
  if (await attempt('server_join', { id: s.id }) !== undefined) toast(say('sv_opening', s.name), false, 6000);
}

function serverRow(s) {
  const full = serverFull(s);
  const more = [s.tags.join(' \u00b7 '), s.about].filter(Boolean);
  return h('div', { class: 'opt sv-row' }, h('div', null, h('div', { class: 'name' }, h('bdi', null, s.name), s.whitelist && h('span', { class: 'tag' }, say('sv_whitelist')), full && h('span', { class: 'tag warn' }, say('sv_full'))),
    more.length > 0 && h('div', { class: 'hint' }, more.map((text) => h('span', { class: 'lib-line' }, h('bdi', null, text))))),
    h('div', { class: 'row-flex' }, h('span', { class: `lib-size num${s.players ? '' : ' sv-empty'}`, dir: 'ltr', title: say('sv_players', num(s.players), num(s.places)) }, `${num(s.players)} / ${num(s.places)}`),
      btn(say('sv_join'), () => serverJoin(s), 'primary', { disabled: !SERVERS.installed || full || gameBusy(), 'aria-label': say('sv_join_it', s.name), 'data-focus': `server-${s.id}` })));
}

/** What changes while the page is in sight: the search keeps its place and its cursor. */
function serversParts() {
  const { list, error, busy, installed } = SERVERS, found = serversFound();
  const state = (text) => h('section', { class: 'panel state is-empty' }, icon('servers'), h('b', { role: 'status' }, text));
  return [
    !installed && rowPanel(say('sv_missing'), say('sv_missing_d'), btn(say('sv_get'), () => attempt('open_link', { which: 'americasm' }), 'primary', { 'data-focus': 'servers-get' })),
    error && h('ul', { class: 'checks', role: 'status' }, h('li', { class: 'warn-c' }, icon('warn'), h('span', null, [say(`sv_${error}`), list && say('sv_kept')].filter(Boolean).join(' ')))),
    list && gameBusy() && h('p', { class: 'note' }, say('e_server_game_open')),
    !list ? busy && state(say('sv_reading')) : !found.length ? state(say(list.length ? 'sv_no_match' : 'sv_none')) : panel(null, null, partHead('AmericasM', h('span', { class: 'note' }, say('sv_count', num(list.length), num(list.reduce((n, s) => n + s.players, 0))))), found.map(serverRow)),
    found.length > 0 && h('p', { class: 'note' }, say('sv_note')),
  ].filter(Boolean);
}
function serversDraw() {
  const box = S.page === 'servers' && $('main').querySelector('.sv-parts');
  if (!box) return;
  const used = box.contains(document.activeElement) && document.activeElement.dataset.focus;
  box.replaceChildren(...serversParts());
  if (used) box.querySelector(`[data-focus="${CSS.escape(used)}"]`)?.focus({ preventScroll: true });
  const again = $('main').querySelector('.sv-again');
  again.disabled = SERVERS.busy;
  again.textContent = say(SERVERS.busy ? 'sv_reading' : 'refresh');
}

PAGES_TOOLS.servers = () => {
  // (Asked for after the page is drawn: it does not wait for the answer.)
  if (Date.now() - SERVERS.at > SERVERS_KEEP) Promise.resolve().then(serversRead);
  return [head('servers'), h('div', { class: 'stack lib' },
    h('div', { class: 'o-find' }, h('input', { type: 'text', value: SERVERS.find, placeholder: say('sv_find'), 'aria-label': say('sv_find'), 'data-focus': 'servers-find', oninput: (e) => { SERVERS.find = e.target.value; serversDraw(); } }),
      btn(say(SERVERS.busy ? 'sv_reading' : 'refresh'), serversRead, 'sv-again', { disabled: SERVERS.busy, 'data-focus': 'servers-again' })),
    h('div', { class: 'stack sv-parts' }, serversParts()))];
};
