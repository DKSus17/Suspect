// SPDX-License-Identifier: GPL-3.0-or-later
// The launcher's tools: what Windows has set, large pages and the page file, the achievements, the cache by
// parts, the MFG Unlocker's file and a start without mods. Each change is a press of the player's, and what
// needs administrator rights says so before Windows asks.
'use strict';

const PAGES_TOOLS = {};

/** Runs a tool's command and draws the page again; its answer, or undefined when it failed. */
async function tool(command, args, done) {
  const got = await attempt(command, args);
  if (got !== undefined && done) toast(typeof done === 'function' ? done(got) : done);
  await draw();
  return got;
}

// ---- this PC ----

function noticesPanel(notices) {
  return panel(say('pc_notices'), notices.length ? say('pc_notices_sub') : null,
    notices.length ? notices.map((n) => {
      const row = optionRow(say(`notice_${n.code}`), say(`notice_${n.code}_t`, n.value), n.open ? btn(say('open_windows'), () => attempt('open_windows_page', { which: n.open }), 'quiet') : h('span'));
      if (n.level === 'warn') row.querySelector('.name').prepend(h('i', { class: 'dot is-warn' }));
      return row;
    }) : pcState('ok', say('pc_notices_none')));
}
/** How a part of this PC is, after its icon: 'ok', 'warn' or 'info'. */
const pcState = (level, text) => h('ul', { class: 'checks', role: 'status' }, h('li', { class: `${level}-c` }, icon(level), h('span', null, text)));

function largePagesPanel(s) {
  if (!s) return null;
  const offer = s.status !== 'ready' && !s.granted;
  return panel(say('lp_title'), say('lp_sub'), pcState(s.status === 'ready' ? 'ok' : 'info', say(`lp_${s.status === 'missing' && s.granted ? 'granted' : s.status}`)),
    s.status === 'admin_start' && s.granted && h('p', { class: 'note' }, say('lp_granted')),
    offer && h('div', null, btn(say('lp_do'), async () => {
      if (await ask(say('lp_q', s.right), { yes: say('lp_do') })) await tool('large_pages_allow', undefined, say('lp_done'));
    })));
}

function pageFilePanel(s) {
  if (!s) return null;
  const c = s.change;
  return panel(say('pf_title'), say('pf_file_sub', gb(s.wanted_mb)), pcState({ ok: 'ok', low: 'warn' }[s.status] || 'info', say(`pf_is_${s.status}`, gb(s.commit_mb), gb(s.wanted_mb))),
    s.full && pcState('warn', say('pf_full', s.full.drive, gb(s.full.free_mb), gb(s.full.needed_mb))),
    s.status === 'low' && c && h('p', { class: 'note' }, say('pf_change', c.drive, gb(c.initial_mb), gb(c.max_mb))),
    s.status === 'low' && h('div', { class: 'row-flex' }, c && btn(say('pf_do'), async () => {
      if (await ask(say('pf_q', c.drive, gb(c.initial_mb), gb(c.max_mb)), { yes: say('pf_do') })) await tool('pagefile_fix', { shown: c }, say('pf_done'));
    }, 'primary'), btn(say('open_windows'), () => attempt('open_windows_page', { which: 'page_file' }), 'quiet')));
}

/** The shader heap of NVIDIA's driver, for the engine's program alone. */
function driverPanel() {
  const profile = S.checks.find((c) => c.code === 'driver_profile')?.level;
  return panel(say('driver_profile'), say(toml() ? 'driver_heap_sub' : 'driver_profile_sub'),
    profile && pcState(profile === 'ok' ? 'ok' : 'warn', say(profile === 'ok' ? 'driver_profile_is' : 'driver_profile_not')),
    profile !== 'ok' && btn(say('driver_profile_do'), async () => {
      if ((await attempt('driver_profile')) !== undefined) toast(say('driver_profile_done'));
      await refreshChecks();
      draw();
    }, profile ? 'primary' : '', { disabled: !S.boot.chosen }));
}

PAGES_TOOLS.pc = async () => {
  const [notices, large, file] = await Promise.all(['pc_notices', 'large_pages_state', 'pagefile_state'].map((c) => attempt(c)));
  // The PC itself goes first, unless there is something of it to look at.
  const said = noticesPanel(notices || []);
  return [head('pc'), h('div', { class: 'stack m-list' }, notices?.length ? [said, pcPanel()] : [pcPanel(), said], pageFilePanel(file), !nativeOn() && driverPanel(), largePagesPanel(large))];
};

// ---- achievements ----

PAGES_TOOLS.achievements = async () => {
  const a = await attempt('achievements_list');
  if (!a) return [head('achievements')];
  await loadView();
  const only = S.trophies || '';
  const secret = (i) => i.hidden && a.hide_secrets && !i.unlocked;
  const items = a.items.filter((i) => only === '' || (only === 'done') === i.unlocked);
  const row = (i) => h('div', { class: `opt trophy ${i.unlocked ? 'done' : ''}` }, h('div', null, h('div', { class: 'name' }, secret(i) ? say('ach_secret') : i.title, ' ', h('span', { class: `tag tier-${i.tier}` }, say(`ach_${i.tier}`)), i.imported && [' ', h('span', { class: 'tag' }, say('ach_imported'))]),
    h('div', { class: 'hint' }, secret(i) ? say('ach_secret_t') : i.description)),
    h('div', { class: 'num note trophy-side' }, h('b', null, `${i.gamerscore} G`), h('span', null,
      !i.unlocked && i.percent > 0 && h('div', { class: 'meter', role: 'progressbar', 'aria-valuemin': '0', 'aria-valuemax': '100', 'aria-valuenow': i.percent, 'aria-label': secret(i) ? say('ach_secret') : i.title }, h('i', { style: `width:${i.percent}%` })),
      i.unlocked ? (i.unlocked_at ? when(i.unlocked_at) : say('ach_done')) : i.max > 1 ? `${num(i.count)} / ${num(i.max)}` : i.percent ? percent(i.percent) : '')));
  const bring = (path) => tool('achievements_import', { path }, (r) => (r.added || r.raised ? say('ach_brought', r.added, r.raised) : say('ach_brought_none')));
  const seg = h('div', { class: 'seg', role: 'group' }, [['', 'ach_all'], ['done', 'ach_unlocked'], ['left', 'ach_left']].map(([k, text]) => h('button', { type: 'button', 'aria-pressed': String(only === k), onclick: () => { S.trophies = k; draw(); } }, say(text))));
  const options = S.view ? optionPanelsOf('achievements') : null;
  return [head('achievements'), h('div', { class: 'stack lib' },
    a.broken && h('div', { class: 'callout bad' }, say('e_achievements_broken')),
    h('section', { class: 'panel' }, h('div', { class: 'spread lib-sum' }, h('div', { class: 'stats' }, stat(say('ach_unlocked'), `${a.unlocked} / ${a.total}`), stat(say('ach_points'), `${num(a.gamerscore)} / ${num(a.max_gamerscore)} G`)), seg),
      h('div', { class: 'meter' }, h('i', { style: `width:${a.total ? (100 * a.unlocked) / a.total : 0}%` })),
      a.notifier && h('p', { class: 'note' }, say('ach_notifier', a.notifier)), a.own_catalog && h('p', { class: 'note' }, say('ach_own')),
      items.length ? h('div', { class: 'lib-rows' }, items.map(row)) : h('div', { class: 'state is-empty lib-none' }, icon('achievements'), h('p', { class: 'note' }, say('ach_none')))),
    options,
    panel(say('ach_import'), say('ach_import_sub'), h('div', { class: 'row-flex' }, btn(say('ach_find'), () => bring(''), 'primary'),
      btn(say('ach_file'), async () => { const path = await T.dialog.open({}); if (path) await bring(path); }), btn(say('choose_folder'), async () => { const path = await T.dialog.open({ directory: true }); if (path) await bring(path); }),
      btn(say('ach_reset'), async () => { if (await ask(say('ach_reset_q'), { yes: say('ach_reset'), danger: true })) await tool('achievements_reset', undefined, say('done')); }, 'quiet danger'))))];
};

// ---- the cache ----

/** The cache by what is in it. Measuring many files takes a while: the page is drawn first and filled in after.
 * `measure`: the page's button that measures again. */
function cachePanel(measure) {
  const title = partHead(say('st_cache'), measure);
  const sub = h('p', { class: 'sub' }, say('st_cache_sub'));
  const c = S.cache;
  if (!c && !S.measuring) {
    // An answer for the engine that was in use before (pickEngine lets go of it) is dropped.
    const mine = S.measuring = {};
    const done = (state) => {
      if (S.measuring !== mine) return;
      S.cache = state;
      S.measuring = null;
      if (S.page === 'storage') draw();
    };
    call('shader_cache_state').then(done, (e) => done({ error: e }));
  }
  if (!c || c.error) return panel(null, null, title, sub,
    optionRow(say('st_folder'), h('bdi', { class: 'path' }, S.boot.cache), h('span', { class: `lib-size${c ? '' : ' is-wait'}`, role: 'status' }, c ? '' : say('st_measuring'))),
    c && h('ul', { class: 'checks' }, h('li', { class: 'block-c', role: 'alert' }, icon('warn'), h('span', null, errorText(c.error)))));
  const busy = working();
  const act = async (command, args, question) => {
    if (question && !(await ask(question, { yes: say('yes_delete'), danger: true }))) return;
    const freed = await attempt(command, args);
    if (freed !== undefined) toast(freed ? say(command === 'shader_cache_move' ? 'st_moved' : 'st_freed', bytes(freed)) : say('done'));
    S.cache = null;
    await reload();
    await draw();
  };
  const clear = (what, question) => btn(say('st_delete'), () => act('shader_cache_clear', { what }, question), 'quiet danger', { disabled: busy });
  const move = (folder) => act('shader_cache_move', { folder });
  const part = (name, size) => optionRow(say(`st_${name}`), say(`st_${name}_t`), h('div', { class: 'row-flex' }, h('span', { class: 'lib-size num' }, bytes(size)), clear(name, say(`st_q_${name}`))));
  return panel(null, null, title, sub,
    c.parts.map((p) => part(p.name, p.bytes)),
    c.left != null && part('left', c.left),
    h('div', { class: 'spread' }, h('p', { class: 'note num' }, [say('st_total', bytes(c.bytes + (c.left || 0))), c.free_gb != null && say('st_free', num(c.free_gb))].filter(Boolean).join(' · ')),
      btn(say('st_delete_all'), () => act('shader_cache_clear', { what: 'all' }, say('st_q_cache')), 'quiet danger', { disabled: busy })),
    folderRow(c.path, say('st_move_sub'),
      [btn(say('open_folder'), () => attempt('open_folder', { which: 'cache' }), 'quiet'),
        c.beside && btn(say('st_beside'), () => move(c.beside), 'quiet', { disabled: busy, title: c.beside }), c.chosen && btn(say('st_default'), () => move(''), 'quiet', { disabled: busy })],
      btn(say('st_move'), async () => { const p = await T.dialog.open({ directory: true }); if (p) await move(p); }, '', { disabled: busy })));
}

// ---- the MFG Unlocker ----

/** The player's own MFG Unlocker: a file they downloaded; the launcher neither has it nor downloads it. `native`: SUSPECT NATIVE's
 * view, on its page. The file is one for both engines, and Classic's options change with it there too. */
function unlockerRow(state, native) {
  if (!state) return null;
  const u = state.installed;
  const later = toml();
  // The words of a later engine where it differs: RTX 40 passes 2x without the file, and MVFG is what generates without it.
  const here = `mfg_here_${state.use_here}${!native && ((state.use_here === 'extra' && later) || (state.use_here === 'needed' && S.boot.own_generator)) ? '_later' : ''}`;
  const { text, words } = nativeWords();
  const both = native && S.engines.classic.installed ? text.mfgboth : '';
  const question = !native ? later && say('mfg_q') : [text.mfgdlss, both, later ? `${ENGINES.classic}: ${say('mfg_q')}` : text.mfgq].filter(Boolean).join(' ');
  const install = async (path) => {
    if (question && !(await ask(question, { yes: say('mfg_use') }))) return;
    const done = await attempt('mfg_install', { path });
    if (!done) return;
    toast(done.settings_failed ? say('mfg_settings_failed', errorText(done.settings_failed)) : say('mfg_done', done.file), !!done.settings_failed);
    await reload();
    await draw();
  };
  const remove = async () => {
    const done = await attempt('mfg_remove');
    if (!done) return;
    toast(done.settings.length ? say('mfg_removed_auto') : say('done'));
    await reload();
    await draw();
  };
  const choose = async () => {
    const path = await T.dialog.open({ filters: [{ name: 'DLL, ZIP', extensions: ['dll', 'zip'] }] });
    if (path) await install(path);
  };
  const off = working();
  const control = h('div', { class: 'row-flex' }, state.other && btn(say('mfg_take'), () => install(state.other), 'primary', { disabled: off, title: state.other }), btn(say(u ? 'mfg_change' : 'mfg_choose'), choose, '', { disabled: off }), u && btn(say('mfg_remove'), remove, 'quiet', { disabled: off }));
  const row = optionRow(say('o_mfg_unlocker'), native ? [`${say('h_mfg_file')} ${say(here)}`, h('p', { class: 'note' }, `${text.mfgdlss} ${both}`)] : `${say(later ? 'h_mfg_file' : 'h_mfg_unlocker')} ${say(here)}`, control, !!u && !u.why);
  row.classList.add('o-file');
  if (u) {
    const muted = !u.why && native?.unlocker_off;
    row.querySelector('.name').append(' ', h('span', { class: `tag ${u.why || muted ? 'warn' : 'on'}` }, muted ? words.off : say(u.why ? 'mfg_gone' : 'mfg_on')));
    row.firstChild.append(...[h('p', { class: 'path', style: 'margin-top:6px' }, [u.name, u.release && `MFG Unlocker ${u.release}`].filter(Boolean).join(' · ')), !u.why && h('p', { class: 'path' }, `SHA-256 ${u.sha256}`),
      muted && h('div', { class: 'hint warn-t' }, text.mfgoff), h('div', { class: 'hint' }, u.why ? errorText(u.why) : u.signed ? say('mfg_signed', u.signer || '-') : say('mfg_unsigned'))].filter(Boolean));
  }
  return row;
}

// ---- a start without mods ----

const cleanStart = () => btn(say('clean_do'), async () => { await go('play'); await doPlay(false, false, true); }, '', { disabled: working() || !S.boot.game_ok || (nativeOn() ? S.engines.native.old || !!engineBar('native') : !S.boot.chosen) });
const cleanPanel = () => rowPanel(say('clean_title'), say('clean_sub'), cleanStart());
