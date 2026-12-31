const { test, expect } = require("@playwright/test");
const { AxeBuilder } = require("@axe-core/playwright");
const repo = "https://github.com/DKSus17/Suspect";
// The name up to 2.4.0. From 3.0.0 on a release has the launcher under both, the same file: the launchers 1.x
// and 2.x still ask for this one, and the home page's link for the new one.
const launcher = "VIctory-Suspect-Launcher.exe";
const launcherNow = "Suspect-Launcher.exe";
const errors = new WeakMap();

test.beforeEach(async ({page}) => {
  const failed = [];
  errors.set(page, failed);
  page.on("pageerror", e => failed.push(e.message));
  // Keep the computer clipboard untouched, even during the production smoke test.
  await page.addInitScript(() => Object.defineProperty(navigator, "clipboard", {
    value: {writeText: async text => {window.copied = text;}}
  }));
});
test.afterEach(async ({page}) => expect(errors.get(page)).toEqual([]));

async function open(page) {
  expect((await page.goto("./")).status()).toBe(200);
  await expect(page.locator("#catalog .bundle").first()).toBeVisible();
  await page.evaluate(() => document.fonts.ready);
}
async function audit(page) {
  const result = await new AxeBuilder({page}).withTags(["wcag2a","wcag2aa","wcag21a","wcag21aa"]).analyze();
  const issues = result.violations.map(v => [v.id, v.nodes.slice(0,6).map(n => [n.target, n.failureSummary])]);
  expect(issues).toEqual([]);
}
async function fits(page) {
  expect(await page.evaluate(() => document.documentElement.scrollWidth - innerWidth)).toBeLessThanOrEqual(1);
}
async function capture(page, name) {
  const bytes = await page.screenshot({path:"artifacts/" + name + ".png", animations:"disabled"});
  expect(bytes.readUInt32BE(16)).toBe(page.viewportSize().width);
  expect(bytes.readUInt32BE(20)).toBe(page.viewportSize().height);
}

for (const [name,width,height] of [["desktop",1440,900], ["mobile",390,844]]) {
  test(name + " layout, navigation and accessibility",async ({page})=>{
    await page.setViewportSize({width,height});
    await open(page);
    await expect(page.locator("html")).toHaveAttribute("lang","en");
    expect(await page.locator(".coast").evaluate(i=>i.complete && i.naturalWidth>0)).toBeTruthy();
    await fits(page);
    await capture(page,name);
    if(width<1000) await page.click("#menu");
    await page.click('#primary [href="#downloads"]');
    await expect(page.locator("#downloads h2")).toBeInViewport();
    await capture(page,name+"-downloads");
    await page.mouse.move(0,0);
    await page.evaluate(()=>location.hash="#compatibility");
    await expect(page.locator("#plan-heading")).toBeInViewport();
    await capture(page,name+"-settings");
    await page.evaluate(()=>location.hash="#benchmarks");
    await expect(page.locator("#benchmarks #vs-title")).toBeInViewport();
    await capture(page,name+"-benchmarks");
    await audit(page);
  });
}
test("narrow phones, tablets and laptops fit their viewports", async ({page}) => {
  await open(page);
  for(const width of [320,360,375,430,640,681,761,768,820,960,1001,1024,1161,1280,1920]){
    await page.setViewportSize({width,height:820});
    await fits(page);
    await expect(page.locator(".nav-actions").getByRole("link",{name:/Buy Me a Coffee/})).toBeVisible();
    const collisions = await page.evaluate(()=> {
      const blocks = [...document.querySelectorAll(".bar > *, .hero .buttons a, .settings-grid > *, .file-row:first-of-type > *, .stats div")];
      return blocks.filter(a=>blocks.some(b=>{
        if(a===b||a.parentElement!==b.parentElement||a.classList.contains("size")||b.classList.contains("size"))return false;
        const x=a.getBoundingClientRect(), y=b.getBoundingClientRect();
        return Math.min(x.bottom,y.bottom)>Math.max(x.top,y.top)+1 && Math.min(x.right,y.right)>Math.max(x.left,y.left)+1;
      })).map(el=>el.className || el.tagName);
    });
    expect(collisions,"width "+width).toEqual([]);
    if(width>680){
      const rows=await page.locator(".community .btn").evaluateAll(links=>new Set(links.map(a=>a.offsetTop)).size);
      expect(rows,"community links at "+width).toBe(1);
    }
  }
});
test("setup guides, keyboard gallery and walkthrough", async ({page})=>{
  await open(page);
  await page.click('.hero [data-setup="linux"]');
  await expect(page.locator("#linux")).toBeVisible();
  for(const tab of ["upgrade","windows"]) {
    await page.click("[data-platform="+tab+"]");
    await expect(page.locator("#"+tab)).toBeVisible();
  }
  await audit(page);
  await page.keyboard.press("Escape");
  await page.click("#expand");
  await page.keyboard.press("ArrowRight");
  await expect(page.locator("#viewer-title")).toContainText("Graphics");
  await page.keyboard.press("Escape");
  await page.click("#start-demo");
  await expect(page.locator("#viewer-title")).toContainText("Play");
  await expect(page.locator(".demo-nav button")).toHaveCount(7);
  for(let i=0;i<7;i++){
    await page.locator(".demo-nav button").nth(i).click();
    await page.locator("#large").evaluate(img=>img.decode());
    await expect(page.locator("#viewer-title")).toContainText((i+1)+" / 7");
    for(const point of await page.locator(".hot").all()){
      await point.click();
      await expect(page.locator(".demo-note strong")).toHaveCount(1);
    }
    if (!i) await capture(page,"walkthrough");
  }
  await audit(page);
  await page.setViewportSize({width:360,height:720});
  await page.locator(".demo-nav button").nth(5).click();
  await page.locator(".hot").first().click();
  await expect(page.locator(".demo-note")).toContainText("ZIP");
  await capture(page,"mobile-walkthrough");
  await page.click("#viewer [data-close]");
  await expect(page.locator("#viewer")).not.toBeVisible();
});
test("graphics recommendations, preferences and reset", async ({page})=>{
  await open(page);
  const output=page.locator("#results");
  await expect(output).toContainText("DLSS · Balanced");
  await expect(output).toContainText("MVFG 2× to 6× available");
  for(const gpu of await page.locator("#model option").allTextContents()) {
    await page.selectOption("#model",gpu);
    await expect(page.locator("#plan-heading")).toContainText(gpu);
    await expect(output).not.toContainText(/NaN|undefined/);
  }
  await page.selectOption("#model","GTX 1660");
  await expect(output).toContainText("No documented mode");
  await page.selectOption("#model","RTX 4090");
  await page.selectOption("#resolution","3840×2160");
  await page.selectOption("#vram","24");
  await page.selectOption("#priority","Ultra");
  await expect(output).toContainText("DLSS · Native");
  await expect(output).toContainText("Ray tracingFull");
  await page.selectOption("#device","battery");
  await page.selectOption("#priority","Competitive");
  await page.click("#copy-plan");
  expect(await page.evaluate(()=>window.copied)).toContain("Frame generation — Off");
  await page.click("#config [type=reset]");
  await expect(page.locator("#plan-heading")).toContainText("RTX 3070 · Balanced");
});
test("session filters, stutter chart, frame illustration, roadmap and FAQ",async({page})=>{
  await open(page);
  await page.selectOption("#bench-res","4K");
  await expect(page.locator(".runs article:visible")).toHaveCount(1);
  await expect(page.locator(".runs article:visible")).toContainText("RTX 5080");
  await expect(page.locator("#stutter")).toBeHidden();
  await page.selectOption("#bench-gpu","RTX 3070");
  await expect(page.locator("#matches")).toContainText("No session");
  await page.click("#clear-filters");
  await expect(page.locator(".runs article:visible")).toHaveCount(2);
  await page.click("[data-build=beta]");
  await expect(page.locator("#build-note")).toContainText("47");
  await page.click("[data-build=stable]");
  await expect(page.locator("#build-note")).toContainText("20");
  await page.click('[data-fg="1"]');
  await expect(page.locator(".frame-lane i:visible")).toHaveCount(4);
  await page.click('[data-fg="2"]');
  await expect(page.locator(".frame-lane i:visible")).toHaveCount(8);
  for (const topic of await page.locator("#road-picks button").all()) {
    await topic.click();
    await expect(page.locator("#road-name")).toHaveText(await topic.locator(".topic").innerText());
  }
  await page.evaluate(()=>location.hash="#roadmap");
  await capture(page,"roadmap");
  for(const faq of await page.locator("#support details").all()){
    await faq.locator("summary").click();
    await expect(faq.locator("p")).toBeVisible();
  }
  await page.click(".issues summary");
  await expect(page.locator(".issues .release-body")).toBeVisible();
});
test("all releases, file targets and checksums match the published catalog",async({page})=>{
  const data = page.waitForResponse(resp=>resp.url().endsWith("/catalog.json"));
  await open(page);
  const catalog=await (await data).json();
  await expect(page.locator(".hero .main")).toHaveAttribute("href",repo+"/releases/latest/download/"+launcherNow);
  await expect(page.locator("#stable")).toHaveText(catalog.releases[0].tag);
  await page.route("https://api.github.com/repos/DKSus17/Suspect**",route=>{
    const releases=catalog.releases.map(r=>({tag_name:r.tag,assets:r.files.map(()=>({state:"uploaded",download_count:1}))}));
    return route.fulfill({json:route.request().url().includes("/releases?") ? releases : {stargazers_count:123}});
  });
  await page.click("#refresh");
  await expect(page.locator("#count-status")).toContainText("Counters updated");
  await expect(page.locator("#stars")).toHaveText("123");
  await expect(page.locator("#downloads-count")).toHaveText(String(catalog.releases.flatMap(r=>r.files).length));
  await page.route("https://api.github.com/repos/DKSus17/Suspect**",route=>route.abort());
  await page.click("#refresh");
  await expect(page.locator("#count-status")).toContainText("unavailable");
  await expect(page.locator("#stars")).toHaveText("123");
  expect(catalog.releases.map(r=>r.tag)).toEqual(expect.arrayContaining(["v1.0.0","v1.0.1","v1.1.0"]));
  for (const [i,r] of catalog.releases.entries()){
    const panel=page.locator(".bundle").nth(i);
    if(i) await panel.locator("summary").click();
    await expect(panel.locator(".file-row")).toHaveCount(r.files.length);
    for(const f of r.files){
      const row=panel.getByRole("link",{name:"Download "+f.name,exact:true}).locator("..");
      await expect(row.locator(".get")).toHaveAttribute("href",repo+"/releases/download/"+r.tag+"/"+encodeURIComponent(f.name));
      await row.locator(".hash").click();
      expect(await page.evaluate(()=>window.copied)).toBe(f.sha);
      expect(f.sha).toMatch(/^[a-f0-9]{64}$/);
    }
  }
});
for (const released of [false,true]) test("release transition with v1.2.0 "+(released?"published":"pending"),async({page})=>{
  const tag=released?"v1.2.0":"v1.1.0";
  const makeRelease=(tag,names)=>({
    tag,published:"2026-12-20T00:00:00Z",
    files:names.map(name=>({name,size:1048576,sha:"a".repeat(64),url:repo+"/releases/download/"+tag+"/"+name}))
  });
  const stable=makeRelease("v1.1.0",[launcher,"VIctory-Suspect-v1.1.0.zip","SHA256SUMS.txt"]);
  const next=makeRelease("v1.2.0",[launcher,"VIctory-Suspect-v1.2.0.zip","SHA256SUMS.txt","stable.json","stable.json.sig",
    "VIctory-Suspect-Engine-1.2.0.zip","VIctory-Suspect-Runtime-1.2.0.zip","BogdyMenu-1.0.0-suspect-source.zip",
    "VIctory-Suspect-1.2.0-NVIDIA-fuentes.zip","VIctory-Suspect-Launcher-1.2.0-source.zip",
    "VIctory-Suspect-v1.2.0-source.zip","VIctory-Suspect-v1.2.0-licenses.zip","README.txt","LEEME.txt"]);
  await page.route("**/catalog.json",route=>route.fulfill({json:{
    updated:stable.published,downloads:1,stars:1,reports:[],releases:released?[next,stable]:[stable]
  }}));
  await open(page);
  await expect(page.locator(".hero .version")).toHaveText(tag);
  await expect(page.locator("#stable")).toHaveText(tag);
  await expect(page.locator("[data-latest-engine]").first()).toHaveAttribute("href",repo+"/releases/download/"+tag+"/VIctory-Suspect-"+tag+".zip");
  if(released){
    await expect(page.locator("#release-120-status")).toContainText("2026");
    await expect(page.locator("#release-120-links a")).toHaveCount(4);
    await expect(page.locator("#catalog")).toContainText("Shared runtime");
    await expect(page.locator("#catalog")).toContainText("Launcher source");
    await expect(page.locator("#catalog")).toContainText("Update signature");
    await expect(page.locator("#catalog")).toContainText("Menu source");
    await expect(page.locator("#catalog")).toContainText("Engine source");
    const newest=page.locator("#catalog .bundle").first();
    await expect(newest.locator(".file-row")).toHaveCount(14);
    await expect(newest).toContainText("Project source");
    for (const file of next.files) {
      await expect(newest.getByRole("link",{name:"Download "+file.name,exact:true})).toHaveAttribute("href",file.url);
    }
  } else {
    await expect(page.locator("#release-120-status")).toHaveText("Preview");
    await expect(page.locator('a[href*="/releases/download/v1.2.0/"], a[href$="/releases/tag/v1.2.0"]')).toHaveCount(0);
  }
  await fits(page);
});
test("download fallback and nested 404 routes",async({page})=>{
  await page.route("**/catalog.json",route=>route.abort());
  await page.goto("./");
  await expect(page.locator("#synced")).toContainText("unavailable");
  await expect(page.locator("#catalog a")).toHaveAttribute("href",repo+"/releases/latest");
  await expect(page.locator(".hero .main")).toHaveAttribute("href",repo+"/releases/latest/download/"+launcherNow);
  const response=await page.goto("./unknown/path/");
  expect(response.status()).toBe(404);
  await expect(page.locator("h1")).toHaveText("404");
  await expect(page.locator(".coast")).toHaveJSProperty("complete",true);
  await page.click(".main");
  await expect(page.locator("#product")).toBeVisible();
});

test("motion preferences, parallax and mobile menu keyboard controls",async({page})=>{
  await page.emulateMedia({reducedMotion:"no-preference"});
  await open(page);
  await page.evaluate(()=>scrollTo({top:240,behavior:"instant"}));
  await expect(page.locator("header")).toHaveClass(/scrolled/);
  const drift=()=>page.locator(".coast").evaluate(el=>parseFloat(el.style.getPropertyValue("--drift")));
  await expect.poll(drift).toBeGreaterThan(0);
  await page.emulateMedia({reducedMotion:"reduce"});
  await expect.poll(drift).toBe(0);
  await page.setViewportSize({width:390,height:844});
  await page.locator("#menu").focus();
  await page.keyboard.press("Enter");
  await expect(page.locator("#primary a").first()).toBeFocused();
  await page.keyboard.press("Escape");
  await expect(page.locator("#menu")).toBeFocused();
  await expect(page.locator("#primary")).toBeHidden();
});

test("engine comparison keeps real FPS, frame times and missing data distinct in EN and ES", async ({page})=>{
  await open(page);
  await page.evaluate(()=>location.hash="#benchmarks");
  const block=page.locator("#vs-comparison");
  await expect(block).toBeVisible();
  await expect(block.locator("tbody tr")).toHaveCount(3);
  await expect(block.locator(".vs-fps b")).toHaveText(["25.98","25.36","22.49"]);
  await expect(block.locator("tbody tr").last().locator("td").last()).toHaveText("No data");
  await expect(block.locator(".vs-more a")).toHaveAttribute("href",repo+"/blob/main/TEST_RESULTS.md");
  await expect(block.locator(".vs-gains b")).toHaveText(["+2.43%","+15.49%","−66.7%"]);
  await expect(block.locator(".vs-best")).toContainText("8.30");
  await block.screenshot({path:"artifacts/comparison-en.png",animations:"disabled"});
  await block.getByRole("button",{name:"Español"}).click();
  await expect(block).toHaveAttribute("lang","es");
  await expect(block.locator(".vs-fps b")).toHaveText(["25,98","25,36","22,49"]);
  await expect(block.locator(".vs-gains b")).toHaveText(["+2,43 %","+15,49 %","−66,7 %"]);
  await expect(block.locator("#vs-note")).toContainText("16 GB DDR4-3200 (2 × 8 GB)");
  await expect(block.locator("tbody tr").last().locator("td").last()).toHaveText("Sin datos");
  await block.screenshot({path:"artifacts/comparison-es.png",animations:"disabled"});
  for(const width of [320,360,390,540,640,760,1024]){
    await page.setViewportSize({width,height:950});
    await fits(page);
    const overflow=await block.locator("th,td,.vs-gains div").evaluateAll(nodes=>nodes.filter(n=>n.scrollWidth>n.clientWidth+1).map(n=>n.textContent));
    expect(overflow,"comparison at "+width).toEqual([]);
    if(width===390) await block.screenshot({path:"artifacts/comparison-es-mobile.png",animations:"disabled"});
  }
  await block.locator("summary").click();
  await expect(block.locator("details p").nth(1)).toContainText("percentil 95");
  await block.getByRole("button",{name:"English"}).click();
  await expect(block.locator("details p").nth(1)).toContainText("95th percentile");
  await expect(block.locator(".vs-fps b")).toHaveText(["25.98","25.36","22.49"]);
});

test("v1.2.0 upgrade distinguishes the signed install, manual ZIP and existing features",async({page})=>{
  await open(page);
  const upgrade=page.locator("#whats-new");
  await page.evaluate(()=>location.hash="#whats-new");
  await expect(upgrade.locator("h2")).toBeInViewport();
  await expect(upgrade).toContainText("Upgrading from v1.1.0");
  for(const detail of ["GPU resource views","CPU threads","cached graphics pipelines","VRAM budget reported by Windows","HDR","Real FPS","signed update list","square shadows","trails in reflections","Discord Rich Presence","All changes since v1.1.0"]) {
    await expect(upgrade).toContainText(detail);
  }
  const sizes=[81750427,23643364+26363506,23643364,101395471];
  await expect(upgrade.locator("li strong")).toHaveText(sizes.map(n=>(n/1e6).toFixed(2)+" MB"));
  const decrease=((1-sizes[1]/sizes[0])*100).toFixed(1);
  await expect(upgrade.locator(".upgrade-downloads h3")).toContainText("−"+decrease+"%");
  await expect(upgrade.locator(".upgrade-downloads")).toContainText("NVIDIA DLLs");
  for (const label of ["v1.1.0","F2","F9","F10","DLSS","HDR","Rain fix"]) {
    await expect(upgrade.locator(".upgrade-kept")).toContainText(label);
  }
  await upgrade.screenshot({path:"artifacts/upgrade.png",animations:"disabled"});
  for(const width of [320,390,540,768,981,1280]){
    await page.setViewportSize({width,height:900});
    await fits(page);
    const overflow=await upgrade.locator("h2,h3,li,span").evaluateAll(nodes=>nodes.filter(n=>n.scrollWidth>n.clientWidth+1).map(n=>n.textContent));
    expect(overflow,"upgrade layout at "+width).toEqual([]);
    if(width===390) await upgrade.screenshot({path:"artifacts/upgrade-mobile.png",animations:"disabled"});
  }
  await upgrade.getByRole("link",{name:"Full release notes"}).click();
  await expect(page.locator("#release-120 summary")).toBeInViewport();
  await expect(page.locator("#release-120")).toContainText("FSR provider");
  await expect(page.locator("#release-120")).toContainText("restart the game");
  await expect(page.locator("#release-120")).toContainText("F10 → Picture → Rain Fix");
  await expect(page.locator("#release-120")).toContainText("Discord desktop and PowerShell 7");
  for(const detail of ["Windows reports a video memory budget","gradually raises","NIS sharpening runs after DLSS or FSR","DLSS uses RCAS by default","F10 → Picture → DLSS sharpener","Upscaler sharpening above zero"]) {
    await expect(page.locator("#release-120")).toContainText(detail);
  }
  await page.locator("#release-120 .upgrade-back").click();
  await expect(upgrade.locator("h2")).toBeInViewport();
});

test("community and optional Buy Me a Coffee support links go to Suspect",async({page})=>{
  await open(page);
  await expect(page.locator('meta[name="referrer"]')).toHaveAttribute("content","no-referrer");
  await expect(page.locator('a[href^="https://"]:not([rel~="noreferrer"])')).toHaveCount(0);
  for(const area of [".nav-actions",".community"]){
    const links=page.locator(area);
    await expect(links.getByRole("link",{name:"Join Fluxer"})).toHaveAttribute("href","https://fluxer.gg/yH120KAu");
    const support=links.getByRole("link",{name:/Support .*Buy Me a Coffee/});
    await expect(support).toBeVisible();
    await expect(support).toHaveAttribute("href","https://buymeacoffee.com/dksuspect");
  }
  for(const other of ["discord.gg","patreon"]) expect(await page.content()).not.toContain(other);
});

test("2.0.0 standalone engine ZIP and release links",async({page})=>{
  const tag="v2.0.0";
  const engine="VIctory-Suspect-Engine-2.0.0.zip";
  const release={tag,published:"2026-12-22T22:00:00Z",files:[launcher,engine,"SHA256SUMS.txt","stable.json","stable.json.sig","LEEME.txt","README.txt","VIctory-Suspect-v2.0.0-source.zip","VIctory-Suspect-v2.0.0-licenses.zip"].map(name=>({
    name,size:1024,sha:"a".repeat(64),url:repo+"/releases/download/"+tag+"/"+name
  }))};
  await page.route("**/catalog.json",route=>route.fulfill({json:{
    releases:[release],updated:release.published,downloads:1,stars:1,reports:[]
  }}));
  await open(page);
  await expect(page.locator("#release-200-links a")).toHaveCount(4);
  await expect(page.locator(".bundle .file-row")).toHaveCount(9);
  await expect(page.locator("#stable")).toHaveText("v2.0.0");
  await expect(page.locator("#caption")).toContainText("v3.0.0");
  await expect(page.locator("#launcher .choice[data-image^='assets/v3/']")).toHaveCount(7);
  await expect(page.locator("#windows")).toContainText("30 minutes");
  await expect(page.locator("#windows")).toContainText("Advanced settings");
  await expect(page.locator("a[href='https://fluxer.gg/yH120KAu']").first()).toHaveAttribute("href","https://fluxer.gg/yH120KAu");
  await expect(page.locator("[data-latest-engine]").first()).toHaveAttribute("href",release.files[1].url);
  await expect(page.locator("#engine-200")).toContainText("Two engines in one launcher");
  await expect(page.locator("#engine-200")).toContainText("no longer comes with mods");
});

test("2.0.1 standalone engine ZIP and release links",async({page})=>{
  const tag="v2.0.1";
  const engine="VIctory-Suspect-Engine-2.0.1.zip";
  const release={tag,published:"2026-12-23T00:00:00Z",files:[launcher,engine,"SHA256SUMS.txt","stable.json","stable.json.sig","LEEME.txt","README.txt","VIctory-Suspect-v2.0.1-source.zip","VIctory-Suspect-v2.0.1-licenses.zip"].map(name=>({
    name,size:1024,sha:"a".repeat(64),url:repo+"/releases/download/"+tag+"/"+name
  }))};
  await page.route("**/catalog.json",route=>route.fulfill({json:{
    releases:[release],updated:release.published,downloads:1,stars:1,reports:[]
  }}));
  await open(page);
  await expect(page.locator("#release-201-links a")).toHaveCount(4);
  await expect(page.locator(".bundle .file-row")).toHaveCount(9);
  await expect(page.locator("#stable")).toHaveText("v2.0.1");
  await expect(page.locator("#caption")).toContainText("v3.0.0");
  await expect(page.locator("#launcher .choice[data-image^='assets/v3/']")).toHaveCount(7);
  await expect(page.locator("#windows")).toContainText("30 minutes");
  await expect(page.locator("#windows")).toContainText("Advanced settings");
  await expect(page.locator("a[href='https://fluxer.gg/yH120KAu']").first()).toHaveAttribute("href","https://fluxer.gg/yH120KAu");
  await expect(page.locator("[data-latest-engine]").first()).toHaveAttribute("href",release.files[1].url);
  await expect(page.locator("#engine-200")).toContainText("Two engines in one launcher");
  await expect(page.locator("#engine-200")).toContainText("no longer comes with mods");
});

test("2.1.0 standalone engine ZIP and release links",async({page})=>{
  const tag="v2.1.0";
  const engine="VIctory-Suspect-Engine-2.1.0.zip";
  const release={tag,published:"2026-12-24T00:00:00Z",files:[launcher,engine,"SHA256SUMS.txt","stable.json","stable.json.sig","LEEME.txt","README.txt","VIctory-Suspect-v2.1.0-source.zip","VIctory-Suspect-v2.1.0-licenses.zip"].map(name=>({
    name,size:1024,sha:"a".repeat(64),url:repo+"/releases/download/"+tag+"/"+name
  }))};
  await page.route("**/catalog.json",route=>route.fulfill({json:{
    releases:[release],updated:release.published,downloads:1,stars:1,reports:[]
  }}));
  await open(page);
  await expect(page.locator("#release-210-links a")).toHaveCount(4);
  await expect(page.locator(".bundle .file-row")).toHaveCount(9);
  await expect(page.locator("#stable")).toHaveText("v2.1.0");
  await expect(page.locator("#caption")).toContainText("v3.0.0");
  await expect(page.locator("#launcher .choice[data-image^='assets/v3/']")).toHaveCount(7);
  await expect(page.locator("#windows")).toContainText("30 minutes");
  await expect(page.locator("#windows")).toContainText("Advanced settings");
  await expect(page.locator("a[href='https://fluxer.gg/yH120KAu']").first()).toHaveAttribute("href","https://fluxer.gg/yH120KAu");
  await expect(page.locator("[data-latest-engine]").first()).toHaveAttribute("href",release.files[1].url);
  await expect(page.locator("#release-210")).toContainText("may still be there");
  await expect(page.locator("#engine-200")).toContainText("Two engines in one launcher");
  await expect(page.locator("#engine-200")).toContainText("no longer comes with mods");
});

test("2.4.0 standalone engine ZIP and release links",async({page})=>{
  const tag="v2.4.0";
  const engine="VIctory-Suspect-Engine-2.4.0.zip";
  const release={tag,published:"2026-12-24T00:00:00Z",files:[launcher,engine,"SHA256SUMS.txt","stable.json","stable.json.sig","LEEME.txt","README.txt","VIctory-Suspect-v2.4.0-source.zip","VIctory-Suspect-v2.4.0-licenses.zip"].map(name=>({
    name,size:1024,sha:"a".repeat(64),url:repo+"/releases/download/"+tag+"/"+name
  }))};
  await page.route("**/catalog.json",route=>route.fulfill({json:{
    releases:[release],updated:release.published,downloads:1,stars:1,reports:[]
  }}));
  await open(page);
  await expect(page.locator("#release-240-links a")).toHaveCount(4);
  await expect(page.locator(".bundle .file-row")).toHaveCount(9);
  await expect(page.locator("#stable")).toHaveText("v2.4.0");
  await expect(page.locator("#caption")).toContainText("v3.0.0");
  await expect(page.locator("#launcher .choice[data-image^='assets/v3/']")).toHaveCount(7);
  await expect(page.locator("#windows")).toContainText("30 minutes");
  await expect(page.locator("#windows")).toContainText("Advanced settings");
  await expect(page.locator("a[href='https://fluxer.gg/yH120KAu']").first()).toHaveAttribute("href","https://fluxer.gg/yH120KAu");
  await expect(page.locator("[data-latest-engine]").first()).toHaveAttribute("href",release.files[1].url);
  await expect(page.locator("#engine-200 h2")).toContainText("3.0.0");
  await expect(page.locator("#release-240")).toContainText("may still be there");
  await expect(page.locator("#release-230")).toContainText("may still be there");
  await expect(page.locator("#release-221")).toContainText("on an RTX 3070 with 8 GB");
  // 2.2.0 was not published on GitHub: a link to it would lead nowhere.
  expect(await page.content()).not.toContain("/v2.2.0");
  await expect(page.locator("#engine-200")).toContainText("Two engines in one launcher");
  await expect(page.locator("#engine-200")).toContainText("no longer comes with mods");
});

test("3.0.0 release with two engines, both launcher names and Suspect's file names",async({page})=>{
  const tag="v3.0.0";
  const names=[launcherNow,launcher,"Suspect-Classic-3.0.0.zip","Suspect-Native-3.0.0.exe","Suspect-Native-3.0.0-source.zip","SHA256SUMS.txt","stable.json","stable.json.sig","LEEME.txt","README.txt","Suspect-v3.0.0-source.zip","Suspect-v3.0.0-licenses.zip"];
  const make=(tag,names)=>({tag,published:"2026-12-27T00:00:00Z",files:names.map(name=>({
    name,size:name===launcherNow?2097152:1024,sha:(name.endsWith("Launcher.exe")?"b":"a").repeat(64),url:repo+"/releases/download/"+tag+"/"+name
  }))});
  const release=make(tag,names);
  const before=make("v2.4.0",[launcher,"VIctory-Suspect-Engine-2.4.0.zip","SHA256SUMS.txt"]);
  await page.route("**/catalog.json",route=>route.fulfill({json:{
    releases:[release,before],updated:release.published,downloads:1,stars:1,reports:[]
  }}));
  await open(page);
  await expect(page.locator("#stable")).toHaveText("v3.0.0");
  await expect(page.locator(".hero .version")).toHaveText("v3.0.0");
  await expect(page.locator("#install-size")).toHaveText("2.0 MiB");
  await expect(page.locator(".hero .main")).toHaveAttribute("href",repo+"/releases/latest/download/"+launcherNow);
  await expect(page.locator("[data-latest-engine]").first()).toHaveAttribute("href",release.files[2].url);
  const newest=page.locator(".bundle").first();
  await expect(newest.locator(".file-row")).toHaveCount(names.length);
  for (const [name,label] of [[launcherNow,"Windows launcher"],[launcher,"Same launcher, to update 1.x and 2.x"],["Suspect-Classic-3.0.0.zip","Suspect Classic engine ZIP"],["Suspect-Native-3.0.0.exe","Suspect Native engine"],["Suspect-Native-3.0.0-source.zip","Suspect Native source"],["Suspect-v3.0.0-source.zip","Project source"],["Suspect-v3.0.0-licenses.zip","Licenses"]]) {
    const button=newest.getByRole("link",{name:"Download "+name,exact:true});
    await expect(button).toHaveAttribute("href",repo+"/releases/download/"+tag+"/"+name);
    await expect(button.locator("..").locator("strong")).toHaveText(label);
  }
  await expect(newest.locator(".file-row strong").first()).toHaveText("Windows launcher");
  await expect(page.locator(".bundle").nth(1).locator(".file-row strong").first()).toHaveText("Windows launcher");
  await expect(page.locator("#release-300-status")).toContainText("2026");
  await expect(page.locator("#release-300-links a")).toHaveText(["Release notes","Launcher EXE","Classic ZIP","Native EXE","SHA-256"]);
  await expect(page.locator("#release-300-links a").nth(1)).toHaveAttribute("href",release.files[0].url);
  await expect(page.locator("#release-240-links a")).toHaveText(["Release notes","Launcher EXE","Engine ZIP","SHA-256"]);
  await expect(page.locator("#release-300")).toContainText("Nobody has tried 3.0.0 on Linux yet");
  await expect(page.locator("#engine-200 h2")).toContainText("3.0.0");
  await expect(page.locator("#engine-200")).toContainText("Nobody has tried it on AMD or Intel cards yet");
  // No frame rate was measured for this version.
  await expect(page.locator("#engine-200")).not.toContainText(/\d\s*FPS/);
  await expect(page.locator("#engine-200 .upgrade-downloads p a")).toHaveAttribute("href",repo+"#license-and-notices");
  await fits(page);
});
