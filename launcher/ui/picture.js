// SPDX-License-Identifier: GPL-3.0-or-later
// What a picture mode does with the player's resolution, said where the mode is chosen and before it is applied: the
// launcher (settings/picture.rs) says which size there is and which one there will be.
'use strict';

const PICTURE_MODE = 'suspect.picture_mode';

/** The sizes the game has of its own, all 16:9. */
const GAME_SIZES = [[3840, 2160], [2560, 1440], [1920, 1080], [1664, 936], [1280, 720]];

/**
 * What a start draws on this monitor with "Same as the monitor": the engine's `clamp_match_monitor` (monitor.rs of
 * suspect-gpu). A screen wider than 16:9 and the two 16:10 ones keep their size; any other has the largest size of the
 * game's that fits. Series S's own limit is not counted.
 */
function matchedSize({ width, height }) {
  const wide = width * 900 > height * 1616 && width >= 1280 && height >= 720;
  if (wide || ['2560x1600', '1920x1200'].includes(`${width}x${height}`)) return [width, height];
  return GAME_SIZES.find(([w, h]) => w <= width && h <= height) ?? [1280, 720];
}

/** A size of the output in pixels, "1920 × 1080": of the monitor the game opens on for the word that asks for it. */
function outputSize(word) {
  const { monitors } = S.view;
  const chosen = optionById('display.monitor')?.value;
  const monitor = word === 'match_monitor' && [monitors.find((m) => m.device === chosen), monitors.find((m) => m.primary), S.boot.screen].find((m) => m?.width);
  return monitor ? matchedSize(monitor).join(' × ') : wordOf(optionById('display.resolution') || { id: 'display.resolution' }, word);
}

/** [text, whether the size changes] of a mode; nothing for one that leaves it as it is and the player chose none. */
function modeSize(mode) {
  const size = S.view.picture_sizes?.find((s) => s.mode === mode);
  if (!size) return null;
  const [now, then] = [size.now, size.then].map(outputSize);
  if (now !== then) return [say('p_size', now, then), true];
  return size.kept ? [say('p_size_own', then), false] : null;
}

/** The same for every mode, those that say the same together: beside the list of all the options. */
function modeSizes() {
  const said = new Map();
  for (const { mode } of S.view.picture_sizes ?? []) {
    const [text, changes] = modeSize(mode) ?? [];
    if (text) said.set(text, [[...(said.get(text)?.[0] ?? []), say(`p_${mode}`)], changes]);
  }
  return [...said].map(([text, [modes, changes]]) => [`${modes.join(' · ')}. ${text}`, changes]);
}