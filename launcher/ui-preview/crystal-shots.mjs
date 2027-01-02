// SPDX-License-Identifier: GPL-3.0-or-later
// The crystal S (ui/crystal.js) seen through crystal-test.html in Edge, on the real graphics card (Node 22 or later;
// nothing to install). One or more of:
//   --serve [port]       only serve the test page, on http://127.0.0.1:4174/crystal-test.html, until Ctrl+C
//   --out <folder>       a picture of every state: poses, intro, the way into the game, engines, qualities, sizes
//   --renders <folder>   the still pictures for the rest of the product (the S alone, the plates, the S from the front)
//   --bench              milliseconds for a frame at 1585x992, 2560x1440 and 3840x2160, with and without the dust
//   --idle               frames drawn and use of the graphics card while swaying, behind a window, moving, paused,
//                        minimized... It needs a real window: add --headed
//   --canvas "<js>" --save <file.png>   any other picture: the expression (or @file with it) gives a canvas, as
//                        SuspectCrystal.still({ ... })
//   --headed             a window on the screen instead of a headless Edge
// Edge is looked for in its usual folders; EDGE says another one. A software renderer stops everything: the numbers
// and the pictures would not be the launcher's.
import { spawn, execFile } from 'node:child_process';
import { createServer } from 'node:http';
import { mkdir, mkdtemp, readFile, rm, writeFile, access } from 'node:fs/promises';
import { tmpdir } from 'node:os';
import { join } from 'node:path';
import { fileURLToPath } from 'node:url';

const args = process.argv.slice(2);
const has = (name) => args.includes(`--${name}`);
const said = (name, otherwise) => { const i = args.indexOf(`--${name}`); return i < 0 || !args[i + 1] || args[i + 1].startsWith('--') ? otherwise : args[i + 1]; };
const sleep = (ms) => new Promise((r) => setTimeout(r, ms));
const here = new URL('.', import.meta.url);
const TYPES = { html: 'text/html', js: 'text/javascript', webp: 'image/webp', png: 'image/png' };

/** crystal-test.html from this folder, crystal.js and crystal/ from the window's own. */
function serve(port) {
  return new Promise((resolve) => {
    const server = createServer(async (req, res) => {
      const path = new URL(req.url, 'http://localhost').pathname;
      const name = path === '/' ? 'crystal-test.html' : /^\/(crystal-test\.html|crystal\.js|crystal\/[\w-]+\.(?:webp|png))$/.exec(path)?.[1];
      try {
        const body = await readFile(fileURLToPath(new URL(name === 'crystal-test.html' ? name : `../ui/${name}`, here)));
        res.writeHead(200, { 'content-type': `${TYPES[name.split('.').pop()]}; charset=utf-8`, 'cache-control': 'no-store' }).end(body);
      } catch {
        res.writeHead(404).end();
      }
    }).listen(port, '127.0.0.1', () => resolve(server));
  });
}

if (has('serve')) {
  const port = Number(said('serve', '4174'));
  await serve(port);
  console.log(`http://127.0.0.1:${port}/crystal-test.html   (?manual, ?bare, ?quality=light, ?particles=0, ?reduced=1, ?glass=home|panel)`);
  await new Promise(() => {});
}

const out = said('out'), renders = said('renders');
if (!out && !renders && !has('bench') && !has('idle') && !has('canvas')) { console.error('crystal-shots.mjs: --serve, --out <folder>, --renders <folder>, --bench, --idle or --canvas <js> --save <file>'); process.exit(2); }
const edge = await (async () => {
  for (const path of [process.env.EDGE, 'C:\\Program Files (x86)\\Microsoft\\Edge\\Application\\msedge.exe', 'C:\\Program Files\\Microsoft\\Edge\\Application\\msedge.exe'].filter(Boolean)) {
    if (await access(path).then(() => true, () => false)) return path;
  }
  console.error('crystal-shots.mjs: Edge was not found; EDGE=<path to msedge.exe> says where it is'); process.exit(2);
})();
const port = 4800 + Math.floor(Math.random() * 400), debug = port + 1000;
const server = await serve(port);
const profile = await mkdtemp(join(tmpdir(), 'suspect-crystal-'));
const browser = spawn(edge, [...(has('headed') ? ['--window-size=1601,1080', '--window-position=40,40'] : ['--headless=new']), `--remote-debugging-port=${debug}`, `--user-data-dir=${profile}`,
  '--no-first-run', '--no-default-browser-check', '--hide-scrollbars', '--force-color-profile=srgb', '--disable-features=Translate', '--use-angle=d3d11', '--enable-gpu', 'about:blank'], { stdio: 'ignore' });
const end = async (code) => {
  browser.kill(); server.close();
  await sleep(400);
  await rm(profile, { recursive: true, force: true }).catch(() => {});
  process.exit(code);
};

try {
  let version;
  for (let i = 0; i < 100 && !version; i++) version = await fetch(`http://127.0.0.1:${debug}/json/version`).then((r) => r.json(), () => sleep(100));
  if (!version) throw new Error('Edge did not open its debugging port');
  const ws = new WebSocket(version.webSocketDebuggerUrl);
  await new Promise((resolve, reject) => { ws.onopen = resolve; ws.onerror = () => reject(new Error('no connection to Edge')); });
  let next = 0, sessionId;
  const waiting = new Map();
  ws.onmessage = ({ data }) => {
    const m = JSON.parse(data), w = waiting.get(m.id);
    if (!w) return;
    waiting.delete(m.id);
    if (m.error) w.reject(new Error(`${w.method}: ${m.error.message}`)); else w.resolve(m.result);
  };
  // Edge gone (its window closed by hand, say): what was waiting for it fails instead of waiting for ever.
  ws.onclose = () => { for (const w of waiting.values()) w.reject(new Error(`Edge closed during ${w.method}`)); waiting.clear(); };
  const send = (method, params = {}, top = false) => new Promise((resolve, reject) => {
    const id = ++next;
    waiting.set(id, { resolve, reject, method });
    ws.send(JSON.stringify({ id, method, params, ...(sessionId && !top ? { sessionId } : {}) }));
  });
  const { targetId } = await send('Target.createTarget', { url: 'about:blank' }, true);
  ({ sessionId } = await send('Target.attachToTarget', { targetId, flatten: true }, true));
  /** The value of an expression in the page; a promise is waited for. */
  const page = async (expression) => {
    const r = await send('Runtime.evaluate', { expression, awaitPromise: true, returnByValue: true });
    if (r.exceptionDetails) throw new Error(`${expression.slice(0, 90)}: ${r.exceptionDetails.exception?.description || r.exceptionDetails.text}`);
    return r.result.value;
  };
  /** The test page in a window of `width` by `height` CSS pixels at Windows' `scale`, with the picture inside the glass loaded. */
  const open = async (query, width = 1585, height = 992, scale = 1) => {
    await send('Emulation.setDeviceMetricsOverride', { width, height, deviceScaleFactor: scale, mobile: false });
    await send('Page.navigate', { url: `http://127.0.0.1:${port}/crystal-test.html?${query}` });
    for (let i = 0; i < 100 && !(await page('document.readyState === "complete" && !!window.test').catch(() => false)); i++) await sleep(50);
    await page('test.ready()');
  };
  const shot = async (name) => {
    await page('test.shown()');
    const problems = await page('test.problems');
    if (problems.length) throw new Error(`before ${name}: ${problems.join('; ')}`);
    const { data } = await send('Page.captureScreenshot', { format: 'png' });
    await writeFile(join(out, `${name}.png`), Buffer.from(data, 'base64'));
    console.log(name);
  };
  /** A canvas of the page as a PNG file: its data comes in pieces, a 4096 pixel picture is large. */
  const save = async (expression, file) => {
    const length = await page(`(async () => { window.__png = (await (${expression})).toDataURL('image/png').split(',')[1]; return __png.length; })()`);
    const parts = [];
    for (let at = 0; at < length; at += 6e6) parts.push(await page(`__png.slice(${at}, ${at + 6e6})`));
    await page('window.__png = null');
    await writeFile(file, Buffer.from(parts.join(''), 'base64'));
    console.log(file);
  };

  await open('manual&bare');
  const card = await page('test.card()');
  console.log(`WebGL: ${card}`);
  if (/swiftshader|llvmpipe|software|basic render|no webgl/i.test(card)) throw new Error('this is not the graphics card: nothing here would be true of the launcher');

  if (has('canvas')) await save(said('canvas').startsWith('@') ? await readFile(said('canvas').slice(1), 'utf8') : said('canvas'), said('save', 'canvas.png'));

  if (out) {
    await mkdir(out, { recursive: true });
    const step = (seconds) => page(`test.step(${seconds})`);
    const glass = (to) => page(`document.body.dataset.glass = '${to}'`);
    // The website's cover, in its own frame: to be put beside a frame of its video.
    await open('manual&bare&pose=cover', 1344, 840);
    await step(2.5); await shot('cover-1344x840');
    // The two layouts, alone and under the glass.
    await open('manual&bare');
    await step(2.2); await shot('home');
    await glass('home'); await sleep(450); await shot('home-glass');
    await page(`crystal.setPose('panel', { duration: 0 })`); await glass('none'); await sleep(250); await step(0); await shot('panel');
    await glass('panel'); await sleep(450); await shot('panel-glass');
    await glass('none'); await sleep(250);
    await page(`crystal.setPose('home', { duration: 0 }); crystal.setPose('panel', { duration: 700 })`);
    await step(.25); await shot('home-to-panel-250ms');
    await page(`crystal.setPose('home', { duration: 700 })`);
    await step(.1); await shot('panel-to-home-turned-back-100ms');
    await step(2); await page(`crystal.setEngine('classic')`); await step(2); await shot('home-classic');
    await page(`crystal.setEngine('native')`); await step(.5); await shot('classic-to-native-500ms');
    // The intro, by its clock.
    await open('manual&bare');
    await page('void crystal.intro()');
    let at = 0;
    for (const t of [.05, .2, .45, .62, .7, .8, .95, 1.1, 1.3, 1.6, 1.85, 2.6]) { await step(t - at); at = t; await shot(`intro-${String(Math.round(t * 1000)).padStart(4, '0')}ms`); }
    await page('void crystal.intro()'); await step(.4); await page('crystal.skip()'); await step(.1); await shot('intro-skipped-at-400ms-plus-100ms');
    await step(.3); await shot('intro-skipped-at-400ms-plus-400ms');
    // The way into the game, with the progress said from here.
    await page('window.start = crystal.play(); void 0'); await step(.25); await shot('play-0250ms');
    await step(1); await shot('play-progress-0');
    await page('start.setProgress(.5)'); await step(1.2); await shot('play-progress-50');
    await page('start.setProgress(1)'); await step(1.2); await shot('play-progress-100');
    await page('start.complete()');
    at = 0;
    for (const ms of [80, 200, 350, 500, 700, 1000]) { await step((ms - at) / 1000); at = ms; await shot(`play-complete-${String(ms).padStart(4, '0')}ms`); }
    console.log('play:', await page('start.done'));
    await page(`crystal.setPose('home')`); await step(.35); await shot('back-home-350ms');
    await step(2.5); await shot('back-home');
    await page('window.start = crystal.play(); start.setProgress(.8); void 0'); await step(1.6); await page('start.fail()'); await step(.3); await shot('play-failed-300ms');
    await step(2); await shot('play-failed-settled');
    console.log('play:', await page('start.done'));
    // Qualities, by the page's own loop.
    await open('bare&quality=light'); await sleep(300); await shot('light');
    console.log('light, frames in 2 s:', await page('test.count(2000)'));
    await page(`crystal.setPose('panel')`); await sleep(200); await shot('light-panel');
    await page(`crystal.setQuality('off')`); await sleep(200); await shot('off');
    await page(`crystal.setQuality('full'); crystal.setPose('home', { duration: 0 })`); await sleep(400);
    await page(`crystal.setReducedMotion(true)`); await sleep(200); await shot('reduced-motion');
    console.log('reduced motion, frames in 2 s:', await page('test.count(2000)'));
    // A lost context shows the plate; a restored one draws again.
    await open('bare&reduced=1');
    await page(`test.lose().loseContext()`); await sleep(500); await shot('context-lost');
    console.log('lost:', await page('crystal.info().lost'));
    await page(`test.lose().restoreContext()`); await sleep(700); await shot('context-restored');
    console.log('lost:', await page('crystal.info().lost'));
    // Windows' scale and other windows.
    for (const [w, h, s] of [[1320, 800, 1], [1320, 800, 1.5], [980, 620, 1], [1920, 1080, 1], [2560, 1080, 1], [1280, 1024, 1], [1707, 960, 2.25]]) {
      await open('manual&bare&glass=home', w, h, s);
      await step(2.2); await sleep(350); await shot(`home-${w}x${h}@${s}`);
      console.log('  canvas', await page('crystal.info().width + "x" + crystal.info().height'));
    }
  }

  if (renders) {
    await mkdir(renders, { recursive: true });
    await open('manual&bare&quality=off');
    // The S alone on nothing, its box centred and 92 % of the square high, turned as the website's cover shows it at
    // rest (yaw .017, pitch -.027) under the light of second 2.2.
    const alone = (size, samples, extra = '') => `SuspectCrystal.still({ width: ${size}, height: ${size}, samples: ${samples}, stage: [${size}, ${size}], pose: { x: ${size / 2}, y: ${size / 2}, scale: .92 }, transparent: true, time: 2.2${extra || ', yaw: .017, pitch: -.027'} })`;
    for (const [size, samples] of [[4096, 1], [2048, 2], [1024, 4], [512, 4]]) await save(alone(size, samples), join(renders, `s-${size}.png`));
    // From the front, without perspective: for icons.
    for (const [size, samples] of [[2048, 2], [1024, 4], [512, 4], [256, 4]]) await save(alone(size, samples, ', yaw: 0, pitch: 0, flat: true'), join(renders, `s-front-${size}.png`));
    // The plates: the whole scene on #020307 with the S at home, as the 'light' quality draws it (second 2.2, where
    // the home pose is at yaw -.041, pitch -.031).
    await save(`SuspectCrystal.still({ width: 3170, height: 1984, pose: 'home', time: 2.2 })`, join(renders, 'plate-3170x1984.png'));
    await save(`SuspectCrystal.still({ width: 1585, height: 992, samples: 2, pose: 'home', time: 2.2 })`, join(renders, 'plate-1585x992.png'));
  }

  if (has('bench')) {
    const rows = [];
    for (const [w, h] of [[1585, 992], [2560, 1440], [3840, 2160]]) {
      for (const particles of [1, 0]) {
        await open(`manual&bare&maxdpr=1&maxpx=1e9&particles=${particles}`, w, h);
        await page('test.step(2.2)');
        const size = await page('crystal.info().width + "x" + crystal.info().height');
        const each = await page('test.bench(300, true)'), all = await page('test.bench(300, false)'), clock = await page('test.timed(120)');
        rows.push({ canvas: size, particles: !!particles, 'ms/frame, each waited for': +each.toFixed(3), 'ms/frame, 300 in a row': +all.toFixed(3), 'ms/frame, GPU clock': clock == null ? 'n/a' : +clock.toFixed(3) });
      }
    }
    // What a frame is made of, at the launcher's own size.
    await open('manual&bare&maxdpr=1&maxpx=1e9&pose=cover', 1585, 992);
    await page('test.step(2.2)');
    rows.push({ canvas: '1585x992 (cover pose: a smaller S)', particles: true, 'ms/frame, each waited for': +(await page('test.bench(300, true)')).toFixed(3), 'ms/frame, 300 in a row': +(await page('test.bench(300, false)')).toFixed(3), 'ms/frame, GPU clock': 'n/a' });
    console.table(rows);
  }

  if (has('idle')) {
    const processes = (await send('SystemInfo.getProcessInfo', {}, true)).processInfo;
    const gpu = processes.find((p) => p.type === 'GPU')?.id;
    /** Use of the graphics card by Edge's GPU process over `seconds`: the mean and the highest of its 3D engines, in percent. */
    const use = (seconds) => new Promise((resolve) => {
      const script = `$s=@(); 1..${seconds} | % { $s += [double](((Get-CimInstance Win32_PerfFormattedData_GPUPerformanceCounters_GPUEngine -Filter "Name like 'pid_${gpu}_%engtype_3D'") | Measure-Object UtilizationPercentage -Sum).Sum); Start-Sleep -Milliseconds 700 }; ($s | Measure-Object -Average -Maximum | % { '{0:N1} {1:N1}' -f $_.Average, $_.Maximum })`;
      execFile('powershell', ['-NoProfile', '-Command', script], (error, stdout) => resolve(error ? 'n/a' : stdout.trim()));
    });
    const rows = [];
    const measure = async (state, seconds = 6) => {
      const [frames, card] = await Promise.all([page(`test.count(${seconds * 1000})`), use(seconds)]);
      rows.push({ state, 'frames/s': +(frames / seconds).toFixed(1), 'GPU % of Edge (mean max)': card });
      console.log(' ', state);
    };
    console.log(`Edge's GPU process: ${gpu}`);
    await open('bare'); await send('Emulation.setFocusEmulationEnabled', { enabled: true });
    await page(`dispatchEvent(new Event('focus'))`); await sleep(2500);
    console.log('the screen asks for', await page('test.screen()'), 'frames a second');
    await sleep(2500);
    await measure('full, swaying, window in front');
    await page(`document.body.dataset.glass = 'home'`); await sleep(600);
    await measure('the same under the glass (backdrop-filter)');
    await page(`window.swing = setInterval(() => crystal.setPose((window.flip = !window.flip) ? 'panel' : 'home', { duration: 900 }), 450)`); await sleep(500);
    console.log('while it travels the screen asks for', await page('test.screen()'), 'frames a second');
    await measure('travelling without rest, under the glass');
    await page(`document.body.dataset.glass = 'none'`); await sleep(300);
    await measure('travelling without rest, no glass');
    await page(`clearInterval(swing); crystal.setPose('home'); document.body.dataset.glass = 'none'`); await sleep(1500);
    await page(`dispatchEvent(new Event('blur'))`); await sleep(500);
    await measure('full, swaying, behind another window');
    await page(`dispatchEvent(new Event('focus')); crystal.pause()`); await sleep(500);
    await measure('pause()');
    await page(`crystal.resume(); crystal.setQuality('light')`); await sleep(500);
    await measure('light');
    await page(`crystal.setQuality('off')`); await sleep(500);
    await measure('off');
    await page(`crystal.setQuality('full'); crystal.setReducedMotion(true)`); await sleep(500);
    await measure('full, reduced motion');
    await page(`crystal.setReducedMotion(false)`); await sleep(500);
    {
      await send('Emulation.setFocusEmulationEnabled', { enabled: false });
      const { windowId } = await send('Browser.getWindowForTarget', { targetId }, true);
      await send('Browser.setWindowBounds', { windowId, bounds: { windowState: 'minimized' } }, true); await sleep(1500);
      console.log('minimized, document.hidden:', await page('document.hidden'));
      await measure('full, window minimized');
      await send('Browser.setWindowBounds', { windowId, bounds: { windowState: 'normal' } }, true); await sleep(1000);
      await measure('full, swaying, restored');
    }
    console.table(rows);
  }
  await end(0);
} catch (e) {
  console.error(`crystal-shots.mjs: ${e.message}`);
  await end(1);
}
