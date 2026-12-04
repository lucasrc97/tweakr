// Helpers for the e2e phases. run.ps1 evaluates this file, then a phase
// file, inside Tweakr's main window. Each phase registers its steps with
// `steps.push({ name, run })`; a step may return { log, ps } where
// ps = "keys:<SendKeys string>" asks the harness to press keys system-wide.
var steps = [];
window.__e2e = {
  steps,
  async run(i) {
    const s = steps[i];
    try {
      const r = (await s.run()) || {};
      return { name: s.name, ok: true, log: r.log || "", ps: r.ps || "" };
    } catch (e) {
      return { name: s.name, ok: false, error: String(e && e.message ? e.message : e) };
    }
  },
};

var $ = (sel, root = document) => root.querySelector(sel);
var $$ = (sel, root = document) => [...root.querySelectorAll(sel)];
var sleep = (ms) => new Promise((r) => setTimeout(r, ms));
var invoke = (cmd, args = {}) => window.__TAURI_INTERNALS__.invoke(cmd, args);
var cfg = () => invoke("get_config");

function assert(cond, msg) {
  if (!cond) throw new Error(msg);
}

async function until(fn, msg, ms = 5000) {
  const end = Date.now() + ms;
  let last;
  while (Date.now() < end) {
    try {
      last = await fn();
      if (last) return last;
    } catch (e) {
      last = e;
    }
    await sleep(60);
  }
  throw new Error(`timeout: ${msg}${last instanceof Error ? ` (${last.message})` : ""}`);
}

/** First element matching `sel` whose text contains `text`. */
function byText(sel, text) {
  return $$(sel).find((e) => e.textContent.replace(/\s+/g, " ").includes(text));
}

function click(el, what = "element") {
  assert(el, `${what} not found`);
  assert(!el.disabled, `${what} is disabled`);
  el.click();
}

function typeInto(input, value) {
  assert(input, "input not found");
  input.focus();
  const proto = input instanceof HTMLTextAreaElement ? HTMLTextAreaElement.prototype : HTMLInputElement.prototype;
  Object.getOwnPropertyDescriptor(proto, "value").set.call(input, value);
  input.dispatchEvent(new Event("input", { bubbles: true }));
}

function press(el, code, key, mods = {}) {
  el.dispatchEvent(new KeyboardEvent("keydown", { code, key, bubbles: true, cancelable: true, ...mods }));
}

/** Records a combination in a HotkeyInput button. */
async function recordHotkey(btn, code, key, mods) {
  btn.focus();
  click(btn, "hotkey field");
  await sleep(50);
  press(btn, code, key, mods);
  await sleep(80);
}

async function nav(label) {
  click(byText("nav button", label), `nav ${label}`);
  await sleep(350);
}

function hotkeyRow(label) {
  const li = $$("li").find((l) => l.querySelector("button.hk") && l.querySelector(".grow")?.textContent.trim() === label);
  assert(li, `hotkey row ${label} not found`);
  return li.querySelector("button.hk");
}

function toastText() {
  return $$(".toast").map((t) => t.textContent.trim()).join(" | ");
}

/** Visible text must be English: fails on common Portuguese words/accents. */
function assertEnglish() {
  const t = document.querySelector("main").innerText;
  const bad = t.match(/\b(Nenhum|Clique|Microfone|Atalho|Configura\w*|Início|Funções|Áudio|Gravar|Passos?|Você|Não)\b/);
  assert(!bad, `Portuguese text on screen: "${bad && bad[0]}"`);
}
