"use strict";

const repo = "https://github.com/DKSus17/Suspect";
const prefersLess = matchMedia("(prefers-reduced-motion: reduce)");
function updateHeader() {
  $("header").classList.toggle("scrolled", scrollY > 24);
  if (scrollY <= innerHeight + 200) {
    $(".coast").style.setProperty("--drift", prefersLess.matches ? "0px" : Math.min(24, scrollY * 0.065) + "px");
  }
}
addEventListener("scroll", updateHeader, { passive:true });
prefersLess.addEventListener("change", updateHeader);
updateHeader();
if ("IntersectionObserver" in window) {
  const appear = new IntersectionObserver(entries => {
    for (const entry of entries) if (entry.isIntersecting) {
      entry.target.classList.add("arrive");
      appear.unobserve(entry.target);
    }
  }, {rootMargin:"0px 0px -2% 0px"});
  all(".section-top, .runs article, .plan, .backstage, .community .wrap").forEach(el => appear.observe(el));
}

function make(tag, text, cls) {
  const el = document.createElement(tag);
  if (text) el.textContent = text;
  if (cls) el.className = cls;
  return el;
}
function link(text, href, cls) {
  const a = make("a", text, cls);
  a.href = href;
  a.relList.add("noreferrer");
  return a;
}
async function copyText(button, value) {
  const label = button.dataset.original || button.textContent;
  button.dataset.original = label;
  clearTimeout(button.copyTimer);
  try {
    await navigator.clipboard.writeText(value);
    button.textContent = "Copied";
    button.copyTimer = setTimeout(() => {button.textContent = label;}, 1800);
  } catch {
    button.textContent = label;
    window.prompt("Select and copy the text", value);
  }
}

// Suggested settings assume an unknown OS memory budget.
const model = $("#model");
const config = $("#config");
const textOf = id => $(id).value;
function renderPlan() {
  const name = model.value;
  const gtx = name.startsWith("GTX");
  const series = +name[4];
  const variant = +name.slice(6,8);
  const better = /Ti|Super/.test(name) ? 1 : 0;
  const [width,height] = textOf("#resolution").split("×").map(Number);
  const pref = $("#priority").selectedIndex - 2;
  const memory = +textOf("#vram");
  const laptop = textOf("#device") !== "desktop";
  const battery = textOf("#device") === "battery";
  const ranks = {
    2: {60:1,70:1,80:2},
    3: {60:1+better,70:2,80:3,90:4},
    4: {60:2,70:3+better,80:5,90:6},
    5: {60:2+better,70:4,80:5,90:6}
  };
  const base = gtx ? 0 : variant === 50 ? Number(series >= 4) : ranks[series][variant];
  const cost = height<=900 ? -1 : height<=1200 ? 0 : height<=1600 ? 1 : 2;
  const rank = Math.max(0,base-Number(laptop));
  const q = Math.max(0,Math.min(8,rank-cost-Number(width*9>height*20)-Number(battery)+pref));
  const modes = ["Performance","Balanced","Quality","Ultra quality","Native"];
  const wanted = [0,0,1,2,2,3,4,4,4][q];
  const mode = [0.5,0.58,2/3,0.77,1].findIndex((factor,i) => i>=wanted && factor*height>=540);
  const textures = memory<=4 ? "2 levels down" :
    memory>=10 || (memory===8 && pref>0 && height<=1080) ? "Full" : "1 level down";
  const ray = Math.min(memory<=8 ? 0 : memory<=12 ? 1 : 2, q<=3 ? 0 : q<=5 ? 1 : 2);
  const fg = gtx ? "No documented mode" : pref===-2 || memory<=6 ? "Off" :
    series<=3 ? "MVFG 2× to 6× available" : series===4 ? "DLSS 2× available" : "DLSS 2× to 6× available";
  const rows = [
    ["Upscaling",gtx ? "FSR" : "DLSS · "+modes[mode]],
    ["Texture detail",textures],["Ray tracing",["Off","Lite","Full"][ray]],
    ["Draw distance",[40,50,60,80,100,100,100,125,125][q]+"%"],
    ["Lighter world mode",q<=2?"On":"Off"],["Frame generation",fg]
  ];
  const limit = memory<=4 ? 900 : memory<=8 ? 1080 : memory<=16 ? 1440 : 2160;
  const note = [];
  if (height>limit) note.push("This resolution exceeds the starting range for the selected memory tier.");
  if (pref===-2) note.push("Competitive favors lower latency and turns motion blur off.");
  if (fg.includes("6×")) note.push("Our team has not tested 3× or higher.");
  if (!note.length) note.push("Try this profile in F10, then run the same 60-second route twice to compare settings.");
  $("#plan-heading").textContent = name+" · "+textOf("#priority");
  $("#results").replaceChildren(...rows.map(([k,v])=>{
    const row=make("div");
    row.append(make("dt",k),make("dd",v));
    return row;
  }));
  $("#plan-note").textContent=note.join(" ");
  $("#copy-plan").onclick=()=>copyText($("#copy-plan"),[
    "Suspect · "+$("#plan-heading").textContent,
    textOf("#resolution")+" · "+memory+" GB · "+$("#device").selectedOptions[0].textContent,
    ...rows.map(row=>row.join(" — ")),...note
  ].join("\n"));
  families[gtx ? 0 : series-1].click();
}
config.addEventListener("change",renderPlan);
config.addEventListener("reset",()=>setTimeout(renderPlan,0));
config.addEventListener("submit",event=>event.preventDefault());
renderPlan();

// Percentages of the 1320 × 826 launcher previews.
const hotspotData = [
  [[62.5,55.7,"Engine","Choose Native or Classic. The launcher remembers the last one you used."],[62.5,69.9,"Keyboard or controller","Choose Auto, Keyboard and mouse, or Controller."],[70,81,"Play","Start the selected engine. The first start is long: with Classic, shader preparation can take 30 minutes or more."],[75,88.4,"Launch options","Choose how to start this session."]],
  [[60,36.1,"Picture mode","Select a preset such as Series S, Series X or PS5 Pro."],[60,49.8,"Ray tracing preset","Choose Off, Lite or Full."],[80,63.5,"DLSS 5","Experimental, and off until you turn it on. On RTX 20, 30 and 40, the launcher prepares its file."]],
  [[60,36.1,"Upscaler","Select an upscaler supported by your graphics card."],[60,56.4,"Ray Reconstruction","On from the start in new installations with an RTX card. Settings you already had do not change."],[60,70.6,"Latency mode","Choose a Reflex mode on supported NVIDIA cards."]],
  [[60,42.9,"Draw distance scale","Adjust how far into the scene objects are drawn."],[60,63.3,"VRAM cap","Set a limit for graphics memory."]],
  [[51,38.1,"Drop a mod here","Drop a ZIP, a folder, an .asi or a .dll on any page. Both engines read the same folder."],[43,62,"Add mod","Or choose the file yourself. Use only mods you trust, in story mode, and back up your save first."],[55,75.5,"How to install a mod","Read the steps. After you play, this page says whether each mod loaded."]],
  [[96.3,60.5,"Add local ZIP","Select the Suspect Classic ZIP from GitHub without extracting it."],[87.5,41.4,"Engine","Change between Suspect Native and Suspect Classic. Each one has its own updates."],[50,73.7,"Installed engines","Keep several versions of Classic. Press Use to go back to one."]],
  [[60,40.9,"Language","Choose one of 13 launcher languages."],[80,48.5,"Game folder","Select the folder with your own copy of the game."],[86.5,26.9,"Presets & copies","Manage presets and saved copies of your settings."]]
];
const demoButtons = choices.map((choice,i)=>{
  const button = make("button",choice.querySelector("strong").textContent);
  button.onclick = ()=>showSlide(i);
  $(".demo-nav").append(button);
  return button;
});
function syncDemo() {
  if (!viewer.classList.contains("demo")) return;
  select(demoButtons,slide);
  const note=$(".demo-note");
  note.textContent="Select a numbered point to learn what the control does.";
  const spots=$("#spots");
  spots.replaceChildren();
  const hot = hotspotData[slide].map(([x,y,name,description],i)=>{
    const button=make("button",String(i+1),"hot");
    button.style.left=x+"%";
    button.style.top=y+"%";
    button.setAttribute("aria-label",(i+1)+". "+name);
    button.title=name;
    button.setAttribute("aria-pressed","false");
    button.onclick=()=>{
      select(hot,i);
      note.replaceChildren(make("strong",name+" — "),document.createTextNode(description));
    };
    return button;
  });
  spots.append(...hot);
}
$("#start-demo").onclick=()=>{
  viewer.classList.add("demo");
  $(".demo-panel").hidden=false;
  $("#spots").hidden=false;
  viewer.showModal();
  showSlide(0);
};
viewer.addEventListener("close",()=>{
  viewer.classList.remove("demo");
  $(".demo-panel").hidden=true;
  $("#spots").hidden=true;
});

// Keep the two different stutter definitions separate.
const cards=all(".runs article");
function filterSessions() {
  const gpu=textOf("#bench-gpu");
  const res=textOf("#bench-res");
  cards.forEach(card=>{
    card.hidden = !card.querySelector("h3").textContent.includes(gpu) ||
      !card.querySelector(".rig span").textContent.includes(res);
  });
  const count=cards.filter(card=>!card.hidden).length;
  $("#stutter").hidden=cards[0].hidden;
  $("#matches").textContent=count ? count+" of 2 test sessions" :
    "No session matches these filters. Try RTX 3070 at 1080p or RTX 5080 at 4K.";
}
$("#bench-gpu").onchange=$("#bench-res").onchange=filterSessions;
$("#clear-filters").onclick=()=>{
  $("#bench-gpu").value=$("#bench-res").value="";
  filterSessions();
};
filterSessions();
const bars=all("[data-build]");
const notes=["47 stutters per minute in the first v1.0.1 beta. This was not a controlled comparison with the published v1.0.0 build.",$("#build-note").textContent];
bars.forEach((button,index)=>button.onclick=()=>{
  select(bars,index);
  $("#build-note").textContent=notes[index];
});
const toggles=all("[data-fg]");
const frameNotes=["With frame generation off, each frame shown in this example is rendered by the engine. A display cap can still limit visible FPS.",$("#frame-note").textContent];
toggles.forEach((button,index)=>button.onclick=()=>{
  select(toggles,index);
  $("#frames").classList.toggle("off",!index);
  $("#frame-note").textContent=frameNotes[index];
});
const roads=all("#road-picks button");
const questions=[
  ["Single sessions","Repeat the same route at least three times per build. Keep the save, settings and stutter threshold fixed."],
  ["Untested by the team","Record GPU, driver, active multiplier and both rendered and displayed FPS. Note any smearing after a menu or a stall."],
  ["Setup details needed","Include your distribution, driver, compatibility layer, launch settings and the steps that got you into the game."],
  ["More runs needed","Track memory use and session duration. Note controller or audio changes and the exact timing of any stalls."]
];
roads.forEach((button,i)=>button.onclick=()=>{
  select(roads,i);
  $("#road-name").textContent=button.querySelector(".topic").textContent;
  $("#road-status").textContent=questions[i][0];
  $("#road-help").textContent=questions[i][1];
});

// The deployment job obtains a fresh snapshot from GitHub. No browser token is used.
const formatDate=iso=>new Date(iso).toLocaleDateString("en-US",{month:"short",day:"numeric",year:"numeric",timeZone:"UTC"});
const sizeOf=bytes=>bytes>=1048576?(bytes/1048576).toFixed(1)+" MiB":bytes>=1024?(bytes/1024).toFixed(1)+" KiB":bytes+" bytes";
// From 3.0.0 on, a release has the launcher under both names. The earlier one is for updating 1.x and 2.x.
function fileInfo(name,files) {
  if (name==="Suspect-Launcher.exe") return [0,"Windows launcher"];
  if (name==="VIctory-Suspect-Launcher.exe") return files.some(f=>f.name==="Suspect-Launcher.exe") ?
    [2,"Same launcher, to update 1.x and 2.x"] : [0,"Windows launcher"];
  if (/^Suspect-Classic-[\d.]+\.zip$/.test(name)) return [1,"Suspect Classic engine ZIP"];
  if (/^Suspect-Native-[\d.]+\.exe$/.test(name)) return [1,"Suspect Native engine"];
  if (/^Suspect-Native-.+-source\.zip$/.test(name)) return [6,"Suspect Native source"];
  if (/^VIctory-Suspect-v[\d.]+\.zip$/.test(name)) return [1,"Full engine ZIP"];
  if (/^VIctory-Suspect-Engine-2\.\d+\.\d+\.zip$/.test(name)) return [1,"Engine ZIP"];
  if (name==="SHA256SUMS.txt") return [2,"Checksum list"];
  if (name==="README.txt") return [3,"English instructions"];
  if (name==="LEEME.txt") return [4,"Spanish instructions"];
  if (name.endsWith("-licenses.zip")) return [5,"Licenses"];
  if (name.endsWith("-fuentes.zip")) return [6,"Engine source"];
  if (name.startsWith("VIctory-Suspect-Launcher-") && name.endsWith("-source.zip")) return [7,"Launcher source"];
  if (name.endsWith("-source.zip")) return /(^BogdyMenu-|-menu-)/.test(name) ? [8,"Menu source"] : [6,"Project source"];
  if (name.startsWith("VIctory-Suspect-Engine-")) return [9,"Engine component for the launcher"];
  if (name.startsWith("VIctory-Suspect-Runtime-")) return [10,"Shared runtime for the launcher"];
  if (name==="stable.json") return [11,"Signed update list"];
  if (name==="stable.json.sig") return [12,"Update signature"];
  return [13,"Release file"];
}
function fileRow(asset,files) {
  const label=fileInfo(asset.name,files)[1];
  const row=make("div",null,"file-row");
  const about=make("div");
  about.append(make("strong",label),make("small",asset.name));
  const size=make("span",sizeOf(asset.size),"size");
  size.title=asset.size.toLocaleString("en-US")+" bytes";
  const copy=make("button","Copy SHA-256","hash");
  copy.setAttribute("aria-label","Copy SHA-256 for "+asset.name);
  copy.onclick=()=>{
    copyText(copy,asset.sha);
    $("#copy-status").textContent="SHA-256 for "+asset.name+" — "+asset.sha;
  };
  const button=link("Download",asset.url,"get");
  button.setAttribute("aria-label","Download "+asset.name);
  button.append($(".hero .main svg").cloneNode(true));
  row.append(about,size,copy,button);
  return row;
}
// An explicit refresh reads public counters without sending cookies or changing download links.
async function updateCounts(data) {
  const button=$("#refresh");
  const status=$("#count-status");
  button.disabled=true;
  status.textContent="Checking GitHub…";
  const api="https://api.github.com/repos/DKSus17/Suspect";
  async function get(path) {
    const response=await fetch(api+path,{credentials:"omit",referrerPolicy:"no-referrer",cache:"no-cache",signal:AbortSignal.timeout(9000)});
    if (!response.ok) throw new Error("Missing GitHub statistics");
    return response.json();
  }
  try {
    const [project, releases]=await Promise.all([get(""),get("/releases?per_page=100")]);
    const stable=releases.filter(r=>!r.draft && !r.prerelease && /^v\d+\.\d+\.\d+$/.test(r.tag_name));
    const matches=stable.length===data.releases.length && data.releases.every(r=>stable.some(s=>s.tag_name===r.tag));
    if (!matches) {
      status.textContent="The list of releases has changed. See All releases for the latest files.";
      return;
    }
    const files=stable.flatMap(r=>r.assets).filter(a=>a.state==="uploaded");
    const count=files.reduce((total,file)=>total+file.download_count,0);
    if (!Number.isSafeInteger(count) || !Number.isSafeInteger(project.stargazers_count)) throw new Error();
    $("#stars").textContent=project.stargazers_count.toLocaleString("en-US");
    $("#downloads-count").textContent=count.toLocaleString("en-US");
    status.textContent="Counters updated at "+new Date().toISOString().slice(11,16)+" UTC.";
  } catch {
    status.textContent="GitHub is unavailable. Showing the last known counts.";
  } finally {
    button.disabled=false;
  }
}
function showCatalog(data) {
  $("#refresh").hidden=false;
  $("#refresh").onclick=()=>updateCounts(data);
  const latest=data.releases[0];
  const exe=latest.files.find(f=>f.name==="Suspect-Launcher.exe")
    || latest.files.find(f=>f.name==="VIctory-Suspect-Launcher.exe");
  const manual=latest.files.find(f=>/^Suspect-Classic-[\d.]+\.zip$/.test(f.name))
    || latest.files.find(f=>f.name==="VIctory-Suspect-"+latest.tag+".zip")
    || latest.files.find(f=>f.name==="VIctory-Suspect-Engine-"+latest.tag.slice(1)+".zip");
  if (manual) all("[data-latest-engine]").forEach(a=>a.href=manual.url);
  // Release links must come from the public catalog, never from a planned date.
  for (const [tag,id] of [["v3.3.1","331"],["v3.3.0","330"],["v3.2.2","322"],["v3.2.1","321"],["v3.2.0","320"],["v3.1.1","311"],["v3.1.0","310"],["v3.0.1","301"],["v3.0.0","300"],["v2.4.0","240"],["v2.3.0","230"],["v2.2.1","221"],["v2.1.0","210"],["v2.0.1","201"],["v2.0.0","200"]]) {
    const v2=data.releases.find(r=>r.tag===tag);
    if (!v2) continue;
    $("#release-"+id+"-status").textContent=formatDate(v2.published);
    const links=$("#release-"+id+"-links");
    links.replaceChildren(link("Release notes",repo+"/releases/tag/"+tag));
    const version=tag.slice(1);
    for (const [names,label] of [
      [["Suspect-Launcher.exe","VIctory-Suspect-Launcher.exe"],"Launcher EXE"],
      [[/^Suspect-Classic-[\d.]+\.zip$/],"Classic ZIP"],
      [["Suspect-Native-"+version+".exe"],"Native EXE"],
      [["VIctory-Suspect-Engine-"+version+".zip"],"Engine ZIP"],
      [["SHA256SUMS.txt"],"SHA-256"]
    ]) {
      const file=names.map(name=>v2.files.find(f=>name.test ? name.test(f.name) : f.name===name)).find(Boolean);
      if (file) links.append(link(label,file.url));
    }
  }
  const current=data.releases.find(r=>r.tag==="v1.2.0");
  if (current) {
    $("#release-120-status").textContent=formatDate(current.published);
    const links=$("#release-120-links");
    links.replaceChildren(link("Release notes",repo+"/releases/tag/"+current.tag));
    for (const [name,label] of [["VIctory-Suspect-Launcher.exe","Launcher EXE"],["VIctory-Suspect-v1.2.0.zip","Full engine ZIP"],["SHA256SUMS.txt","SHA-256"]]) {
      const file=current.files.find(f=>f.name===name);
      if (file) links.append(link(label,file.url));
    }
  }
  $(".hero .version").textContent=$("#stable").textContent=latest.tag;
  $("#install-size").textContent=sizeOf(exe.size);
  $("#published").textContent=formatDate(latest.published);
  $("#stars").textContent=data.stars.toLocaleString("en-US");
  $("#downloads-count").textContent=data.downloads.toLocaleString("en-US");
  $("#synced").textContent="File list · "+formatDate(data.updated)+" · "+new Date(data.updated).toISOString().slice(11,16)+" UTC. Asset downloads include automated requests.";
  const list=$("#catalog");
  list.replaceChildren();
  data.releases.forEach((release,index)=>{
    const panel=make("details",null,"bundle");
    const header=make("summary");
    header.append(make("strong",release.tag),make("span",index ? "Previous" : "Latest","tag"),make("span",formatDate(release.published),"date"),$(".release summary svg").cloneNode(true));
    panel.open=!index;
    panel.append(header);
    release.files.sort((a,b)=>fileInfo(a.name,release.files)[0]-fileInfo(b.name,release.files)[0]).forEach(file=>panel.append(fileRow(file,release.files)));
    panel.append(link("Read "+release.tag+" release notes ↗",repo+"/releases/tag/"+release.tag,"under"));
    list.append(panel);
  });
  const status=make("p",null,"fine");
  status.id="copy-status";
  status.setAttribute("role","status");
  list.append(status);
  const community=$("#report-list");
  community.replaceChildren();
  if (!data.reports.length) community.append(make("p","No player benchmarks have been submitted yet."));
  for (const item of data.reports.slice(0,8)) {
    const title=["Report #"+item.number,item.gpu,item.resolution,formatDate(item.date)].filter(Boolean).join(" · ");
    community.append(link(title+" ↗",repo+"/issues/"+item.number,"under"));
  }
  if (data.reports.length>8) community.append(link("View all reports ↗",repo+"/issues?q=label%3Abenchmark","under"));
}
fetch("catalog.json",{cache:"no-cache"}).then(response=>{
  if (!response.ok) throw new Error("Missing snapshot");
  return response.json();
}).then(showCatalog).catch(()=>{
  $("#synced").textContent="Release details are temporarily unavailable. Open GitHub for current downloads and checksums.";
});

for (const image of [shot, large]) {
  image.addEventListener("load",()=>{
    if (!prefersLess.matches) image.animate([{opacity:.42,transform:"scale(.99)"},{opacity:1,transform:"scale(1)"}],{duration:240,easing:"ease-out"});
  });
}
