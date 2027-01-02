"use strict";

const $ = selector => document.querySelector(selector);
const all = selector => [...document.querySelectorAll(selector)];
const nav = $("#primary");
const menu = $("#menu");
const links = all("#primary a");
const sections = links.map(link => $(link.hash));

function setNav(open) {
  nav.classList.toggle("open", open);
  menu.setAttribute("aria-expanded", String(open));
  menu.setAttribute("aria-label", open ? "Close navigation" : "Open navigation");
}

menu.addEventListener("click", event => {
  const opening = !nav.classList.contains("open");
  setNav(opening);
  if (opening && event.detail === 0) links[0].focus();
});
document.addEventListener("click", event => {
  if (nav.classList.contains("open") && !menu.contains(event.target)) setNav(false);
});
document.addEventListener("keydown", event => {
  if (event.key === "Escape" && nav.classList.contains("open")) {
    setNav(false);
    menu.focus();
  }
});
$("header").addEventListener("focusout", event => {
  if (!$("header").contains(event.relatedTarget)) setNav(false);
});

let current = -1;
function markSection() {
  const edge = $("header").offsetHeight + Math.min(innerHeight * 0.21, 165);
  const index = Math.max(0, sections.findLastIndex(section => section.getBoundingClientRect().top <= edge));
  if (index === current) return;
  current = index;
  links.forEach((link, i) => {
    if (i === index) link.setAttribute("aria-current", "location");
    else link.removeAttribute("aria-current");
  });
}
addEventListener("scroll", markSection, {passive: true});
addEventListener("resize", markSection);
markSection();

const select = (items, selected) => items.forEach((item, i) =>
  item.setAttribute("aria-pressed", String(i === selected))
);
const choices = all(".choice");
const viewer = $("#viewer");
const shot = $("#shot");
const large = $("#large");
let slide = 0;

function showSlide(index) {
  slide = (index + choices.length) % choices.length;
  const choice = choices[slide];
  const title = choice.querySelector("strong").textContent;
  select(choices, slide);
  shot.src = choice.dataset.image;
  shot.alt = title + " screen in the Suspect launcher";
  $("#caption").textContent = title + " · v3.0.0 launcher · Sample data";
  $("#slide-num").textContent = String(slide + 1).padStart(2, "0");
  if (viewer.open) {
    large.src = choice.dataset.image;
    large.alt = shot.alt;
    if (viewer.classList.contains("demo")) syncDemo();
    $("#viewer-title").textContent = title + " · " + (slide + 1) + " / " + choices.length;
  }
}
choices.forEach((choice, i) => choice.addEventListener("click", () => showSlide(i)));
all("[data-show]").forEach(link => link.addEventListener("click", () => showSlide(+link.dataset.show)));
all(".prev").forEach(button => button.addEventListener("click", () => showSlide(slide - 1)));
all(".next").forEach(button => button.addEventListener("click", () => showSlide(slide + 1)));
$("#expand").addEventListener("click", () => {
  viewer.showModal();
  showSlide(slide);
});
for (const el of [viewer, $("#launcher")]) {
  el.addEventListener("keydown", event => {
    if (!["ArrowLeft", "ArrowRight"].includes(event.key)) return;
    event.preventDefault();
    showSlide(slide + (event.key === "ArrowRight" ? 1 : -1));
    if (event.target.closest(".choices")) choices[slide].focus();
  });
}

let origin;
large.addEventListener("touchstart", event => {
  origin = event.touches.length === 1 ? event.touches[0] : null;
}, {passive: true});
large.addEventListener("touchend", event => {
  if (!origin) return;
  const dx = event.changedTouches[0].clientX - origin.clientX;
  const dy = event.changedTouches[0].clientY - origin.clientY;
  if (Math.abs(dx) > 50 && Math.abs(dx) > Math.abs(dy) * 1.5) showSlide(slide + (dx > 0 ? -1 : 1));
  origin = null;
});

const families = all("[data-gpu]");
const tips = [
  "GTX 16 supports FSR upscaling. This release has no documented frame generation mode for this series.",
  "RTX 20 uses DLSS for upscaling and MVFG, which is built into the engine, for frame generation. DLSS 5 needs the openNR build, which the launcher prepares.",
  "RTX 30 uses DLSS for upscaling and MVFG, which is built into the engine, for frame generation. DLSS 5 needs the openNR build, which the launcher prepares.",
  "RTX 40 supports DLSS upscaling and DLSS 2× frame generation. DLSS 5 needs the openNR build, which the launcher prepares.",
  "RTX 50 supports DLSS upscaling and frame generation up to 6×. NVIDIA’s DLSS 5 model comes with the engine. We have not seen it run on this series."
];
families.forEach((button, index) => button.addEventListener("click", () => {
  select(families, index);
  all("#compatibility tbody tr").forEach((row, i) => row.classList.toggle("selected", index === i));
  $("#gpu-tip").textContent = tips[index];
}));

// A link to one version opens its notes.
all('a[href^="#release-"]').forEach(link => link.addEventListener("click", () => {
  $(link.hash).open = true;
}));

const guide = $("#guide");
const platforms = all("[data-platform]");
function switchPlatform(id) {
  select(platforms, platforms.findIndex(item => item.dataset.platform === id));
  platforms.forEach(item => {
    const name = item.dataset.platform;
    $("#" + name).hidden = name !== id;
  });
  guide.scrollTop = 0;
}
platforms.forEach(button => button.addEventListener("click", () => switchPlatform(button.dataset.platform)));
all("[data-setup]").forEach(link => link.addEventListener("click", event => {
  if (event.ctrlKey || event.metaKey || event.shiftKey || event.altKey || !guide.showModal) return;
  event.preventDefault();
  switchPlatform(link.dataset.setup);
  guide.showModal();
}));
all("[data-close]").forEach(button => button.addEventListener("click", () => button.closest("dialog").close()));
all("dialog").forEach(dialog => dialog.addEventListener("click", event => {
  if (event.target === dialog) dialog.close();
}));

// Language applies only to the engine comparison. Keep the rest of the site in English.
const comparison = $("#vs-comparison");
const comparisonLanguages = all(".vs-lang button");
const measurements = [...comparison.querySelectorAll("[data-es]")].map(node => [node, node.textContent]);
function setComparisonLanguage(language) {
  const spanish = language === "es";
  comparison.lang = spanish ? "es" : "en";
  for (const [node, english] of measurements) {
    node.textContent = spanish ? node.dataset.es : english;
  }
  select(comparisonLanguages, spanish ? 1 : 0);
}
comparisonLanguages.forEach(button => button.addEventListener("click", () => setComparisonLanguage(button.lang)));
if (navigator.language.split("-")[0] === "es") setComparisonLanguage("es");
