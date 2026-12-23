// SPDX-License-Identifier: GPL-3.0-or-later
// What a picture mode does with the player's resolution, said where the mode is chosen and before it is applied: the
// launcher (settings/picture.rs) says which size there is and which one there will be.
'use strict';

const PICTURE_MODE = 'suspect.picture_mode';

/** A size of the output in pixels, "1920 × 1080": of the monitor the game opens on for the word that asks for it. */
function outputSize(word) {
  const { monitors } = S.view;
  const chosen = optionById('display.monitor')?.value;
  const monitor = word === 'match_monitor' && [monitors.find((m) => m.device === chosen), monitors.find((m) => m.primary), S.boot.screen].find((m) => m?.width);
  return monitor ? `${monitor.width} × ${monitor.height}` : wordOf(optionById('display.resolution') || { id: 'display.resolution' }, word);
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