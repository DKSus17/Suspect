// SPDX-License-Identifier: GPL-3.0-or-later
// `node ui-preview/serve.mjs`: the window's files on http://localhost:4173, with mock.js standing in
// for the backend. Query: ?lang=en, ?new (nothing set up), ?bad (last session crashed), ?files (?somefiles: three missing), ?updates,
// ?card=20|30|40|50 (or ?rtx50), ?nr (the DLSS 5 model there), ?uw (a 21:9 screen), ?dlc (an add-on package found),
// ?mfg / ?mfggone (an MFG Unlocker chosen / moved away), ?nohags, ?nofsr, ?linux (?steam_there: Add to Steam updates).
import { createServer } from 'node:http';
import { readFile } from 'node:fs/promises';
import { fileURLToPath } from 'node:url';

const here = new URL('.', import.meta.url);
const FILES = { '/coast.png': ['../ui/coast.png', 'image/png'], '/': ['../ui/index.html', 'text/html'], '/styles.css': ['../ui/styles.css', 'text/css'], '/app.js': ['../ui/app.js', 'text/javascript'], '/locales.js': ['../ui/locales.js', 'text/javascript'], '/i18n.js': ['../ui/i18n.js', 'text/javascript'], '/mock.js': ['mock.js', 'text/javascript'], '/logo.png': ['../ui/logo.png', 'image/png'], '/logo-mark.png': ['../ui/logo-mark.png', 'image/png'] };

createServer(async (req, res) => {
  const found = FILES[new URL(req.url, 'http://localhost').pathname];
  if (!found) return res.writeHead(404).end();
  let body = await readFile(fileURLToPath(new URL(found[0], here)));
  if (found[1] === 'text/html') body = body.toString().replace('<script src="i18n.js">', '<script src="mock.js"></script>\n  <script src="i18n.js">');
  res.writeHead(200, { 'content-type': `${found[1]}; charset=utf-8`, 'cache-control': 'no-store' }).end(body);
}).listen(4173, '127.0.0.1');
