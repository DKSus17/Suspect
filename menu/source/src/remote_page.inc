R"BOGDY(<!doctype html>
<html lang="en"><head><meta charset="utf-8">
<meta name="viewport" content="width=device-width,initial-scale=1,viewport-fit=cover">
<meta name="theme-color" content="#08050a"><title>Bogdy Remote</title>
<style>
:root{--g:#ff2d95;--bg:#08050a;--card:#140a11;--line:#3a1a2c;--t:#f6e9f1;--m:#a98497}
*{box-sizing:border-box;margin:0;padding:0;-webkit-tap-highlight-color:transparent}
body{background:var(--bg);color:var(--t);font:15px/1.4 system-ui,sans-serif;padding:16px 14px 40px;max-width:520px;margin:auto;user-select:none}
header{display:flex;justify-content:space-between;align-items:flex-end;border-bottom:1px solid var(--line);padding-bottom:12px}
h1{font-size:17px;letter-spacing:.24em;color:var(--g);font-weight:600}
#fps{font-size:34px;font-weight:200;line-height:1}#fps small{font-size:11px;color:var(--m);letter-spacing:.15em}
#msg{font-size:12px;color:var(--m);margin-top:8px;min-height:17px}
h2{font-size:11px;letter-spacing:.22em;text-transform:uppercase;color:var(--m);margin:20px 0 8px;font-weight:600}
.g{display:grid;grid-template-columns:1fr 1fr;gap:8px}.g3{grid-template-columns:1fr 1fr 1fr}
button,select{font:inherit;color:var(--t);background:var(--card);border:1px solid var(--line);border-radius:10px;padding:14px 8px;width:100%;min-height:50px}
button:active{border-color:var(--g);background:#1f0f19}
button.on{border-color:var(--g);color:var(--g)}
button:focus-visible,select:focus-visible,input:focus-visible{outline:2px solid var(--g);outline-offset:2px}
input[type=range]{width:100%;accent-color:var(--g);min-height:40px}
.row{display:flex;justify-content:space-between;color:var(--m);font-size:13px}
body.off main{opacity:.35;pointer-events:none}
</style></head><body class="off">
<header><h1>BOGDY</h1><div id="fps">--<small> FPS</small></div></header>
<div id="msg" role="status"></div>
<main>
<h2 data-t="player"></h2>
<div class="g"><button data-c="god" data-t="god" id="god"></button><button data-c="neverwanted" data-t="nw" id="nw"></button>
<button data-c="heal" data-t="heal"></button><button data-c="clearwanted" data-t="cw"></button>
<button data-c="repair" data-t="repair"></button></div>
<h2 data-t="scenes"></h2><div class="g" id="scenes"></div>
<h2 data-t="save"></h2><div class="g g3" id="saves"></div>
<h2 data-t="world"></h2>
<div class="row"><span data-t="hour"></span><span id="hv">12:00</span></div>
<input type="range" id="hour" min="0" max="23" value="12" aria-label="hour">
<div class="g"><select id="weather" aria-label="weather"></select><select id="slow" aria-label="speed"></select></div>
<h2 data-t="cam"></h2>
<div class="g"><button data-c="freecam" data-t="free" id="free"></button><button data-c="camadd" id="add"></button>
<button data-c="camplay" data-t="play" id="play"></button><button data-c="camstop" data-t="stop"></button>
<button data-c="camclear" data-t="clear"></button></div>
</main>
<script>
"use strict";
const T={en:{player:"Player",god:"God Mode",nw:"Never Wanted",heal:"Heal",cw:"Clear Wanted",repair:"Repair Car",scenes:"Scenes",save:"Save current into",world:"Time and weather",hour:"Hour",cam:"Cinema camera",free:"Freecam",add:"Mark point",play:"Play",stop:"Stop",clear:"Clear points",weather:"Weather...",speed:"Game speed...",ok:"Connected",lost:"No answer from the PC",bad:"Scan the QR code again",names:["Sunset Drive","Night Storm","Foggy Morning","Quiet City","My Scene 1","My Scene 2","My Scene 3","My Scene 4"],w:["Sunny","Clear","High pressure","Mixed","Fog","Heavy fog","Heavy rain","Thunderstorm","Lightning","Tropical storm","Hurricane"]},
es:{player:"Jugador",god:"Modo dios",nw:"Sin búsqueda",heal:"Curar",cw:"Quitar estrellas",repair:"Reparar coche",scenes:"Escenas",save:"Guardar la actual en",world:"Hora y clima",hour:"Hora",cam:"Cámara de cine",free:"Cámara libre",add:"Marcar punto",play:"Reproducir",stop:"Parar",clear:"Borrar puntos",weather:"Clima...",speed:"Velocidad...",ok:"Conectado",lost:"El PC no responde",bad:"Vuelve a escanear el QR",names:["Atardecer","Tormenta nocturna","Mañana con niebla","Ciudad tranquila","Mi escena 1","Mi escena 2","Mi escena 3","Mi escena 4"],w:["Soleado","Despejado","Alta presión","Mixto","Niebla","Niebla densa","Lluvia fuerte","Tormenta","Relámpagos","Tormenta tropical","Huracán"]}};
const $=i=>document.getElementById(i);
const key=location.hash.slice(1);
let L=T[(navigator.language||"en").startsWith("es")?"es":"en"],lang="";
function text(){
 for(const e of document.querySelectorAll("[data-t]"))e.textContent=L[e.dataset.t];
 $("scenes").textContent="";$("saves").textContent="";
 L.names.forEach((n,i)=>{const b=document.createElement("button");b.textContent=n;b.dataset.c="scene "+i;$("scenes").append(b);
  if(i>3){const s=document.createElement("button");s.textContent=String(i-3);s.dataset.c="savescene "+i;$("saves").append(s)}});
 for(const [id,head,list] of [["weather",L.weather,L.w],["slow",L.speed,["1.0x","0.5x","0.25x","0.1x"]]]){
  const s=$(id);s.textContent="";s.append(new Option(head,""));list.forEach((n,i)=>s.append(new Option(n,i)))}
}
async function send(c){
 try{const r=await fetch("/cmd",{method:"POST",headers:{"X-Bogdy-Key":key},body:c,signal:AbortSignal.timeout(3000)});
  if(!r.ok)$("msg").textContent=L.bad;else{navigator.vibrate&&navigator.vibrate(12);setTimeout(poll,250,true)}}
 catch(e){$("msg").textContent=L.lost}
}
async function poll(once){
 try{const r=await fetch("/state",{headers:{"X-Bogdy-Key":key},signal:AbortSignal.timeout(3000)});
  if(r.status===403){document.body.className="off";$("msg").textContent=L.bad}
  else{const s=await r.json();
   if(s.lang!==lang){lang=s.lang;L=T[lang]||T.en;document.documentElement.lang=lang;text()}
   document.body.className="";$("msg").textContent=L.ok;
   $("fps").firstChild.textContent=s.fps?Math.round(s.fps):"--";
   $("god").classList.toggle("on",s.god);$("nw").classList.toggle("on",s.neverwanted);
   $("free").classList.toggle("on",s.freecam);$("play").classList.toggle("on",s.playing);
   $("add").textContent=L.add+" ("+s.points+")"}}
 catch(e){document.body.className="off";$("msg").textContent=L.lost}
 if(once!==true)setTimeout(poll,1000);
}
document.addEventListener("click",e=>{const b=e.target.closest("button[data-c]");if(b)send(b.dataset.c)});
$("hour").addEventListener("input",e=>$("hv").textContent=String(e.target.value).padStart(2,"0")+":00");
$("hour").addEventListener("change",e=>send("hour "+e.target.value));
for(const id of ["weather","slow"])$(id).addEventListener("change",e=>{if(e.target.value!=="")send(id+" "+e.target.value);e.target.selectedIndex=0});
text();poll();
</script></body></html>
)BOGDY"
