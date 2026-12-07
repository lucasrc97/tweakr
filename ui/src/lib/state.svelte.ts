// Global UI state (Svelte 5 runes). The backend owns the data: every
// change goes through a command and is saved there.
import { call, message, on } from "./api";
import { i18n, setLanguage } from "./i18n/index.svelte";
import type { AudioSnapshot, Config, HotkeyTarget, Macro, Settings, Snippet } from "./types";

/** Built-in hotkeys. Labels and descriptions are in `i18n.t.hotkeys[id]`. */
export const HOTKEYS = [
  { id: "general.open", group: "general" },
  { id: "audio.micMute", group: "audio" },
  { id: "audio.appMute", group: "audio" },
] as const;

const emptyConfig = (): Config => ({
  settings: { theme: "system", language: "en", startWithWindows: false, closeToTray: true, beep: true, osd: true },
  hotkeys: {},
  audio: { checkedApps: [], hotkeyTarget: "checked" },
  macros: [],
  snippets: { enabled: true, excludedApps: [], snippets: [] },
});

export const app = $state({ ready: false, error: "" });
export const config = $state<Config>(emptyConfig());
export const audio = $state<{ snap: AudioSnapshot | null; error: string }>({ snap: null, error: "" });
export const player = $state<{ playing: string | null }>({ playing: null });
/** False when Windows refused the keyboard hook, so snippets can't expand. */
export const snippetsHook = $state({ ok: true });

// ---------- navigation ----------
export const nav = $state({ route: "home", collapsed: false });

export function go(route: string) {
  nav.route = route;
}

// ---------- toasts ----------
export interface Toast {
  id: number;
  text: string;
  tone: "info" | "success" | "danger";
}

export const toasts = $state<Toast[]>([]);
let toastSeq = 0;

export function toast(text: string, tone: Toast["tone"] = "info") {
  const id = ++toastSeq;
  toasts.push({ id, text, tone });
  setTimeout(() => {
    const i = toasts.findIndex((t) => t.id === id);
    if (i >= 0) toasts.splice(i, 1);
  }, 3000);
}

/** Runs a command; shows its error as a toast and returns undefined on failure. */
export async function run<T>(cmd: string, args: Record<string, unknown> = {}): Promise<T | undefined> {
  try {
    return await call<T>(cmd, args);
  } catch (e) {
    toast(message(e), "danger");
    return undefined;
  }
}

// ---------- startup ----------
export async function init() {
  try {
    Object.assign(config, await call<Config>("get_config"));
    setLanguage(config.settings.language);
    app.ready = true;
  } catch (e) {
    app.error = message(e);
  }
  applyTheme();
  on("audio-changed", () => refreshAudio());
  on<{ macroId: string | null }>("macro-playing", (p) => (player.playing = p.macroId));
  on<boolean>("snippets-hook", (ok) => (snippetsHook.ok = ok));
  call<boolean>("snippets_hook_ok").then((ok) => (snippetsHook.ok = ok), () => {});
}

// ---------- theme ----------
const media = window.matchMedia("(prefers-color-scheme: dark)");

export function applyTheme() {
  const t = config.settings.theme;
  document.documentElement.dataset.theme = t === "system" ? (media.matches ? "dark" : "light") : t;
}

media.addEventListener("change", () => config.settings.theme === "system" && applyTheme());

export async function saveSettings(patch: Partial<Settings>) {
  const before = { ...config.settings };
  Object.assign(config.settings, patch);
  applyTheme();
  setLanguage(config.settings.language);
  if ((await run("save_settings", { settings: { ...config.settings } })) === undefined) {
    Object.assign(config.settings, before);
    applyTheme();
    setLanguage(config.settings.language);
  }
}

// ---------- hotkeys ----------
/** Label of whoever already uses `keys` (other than `ownerId`), or undefined. */
export function hotkeyConflict(keys: string, ownerId: string): string | undefined {
  if (!keys) return;
  const norm = (k: string) => k.toLowerCase().split("+").sort().join("+");
  const n = norm(keys);
  for (const h of HOTKEYS) if (h.id !== ownerId && config.hotkeys[h.id] && norm(config.hotkeys[h.id]) === n) return i18n.t.common.hotkeyLabel(i18n.t.hotkeys[h.id].label);
  const m = config.macros.find((m) => m.id !== ownerId && m.hotkey && norm(m.hotkey) === n);
  if (m) return i18n.t.common.macroLabel(m.name);
}

export async function setHotkey(id: string, keys: string): Promise<boolean> {
  const old = config.hotkeys[id] ?? "";
  config.hotkeys[id] = keys;
  try {
    await call("set_hotkey", { id, keys });
    return true;
  } catch (e) {
    config.hotkeys[id] = old;
    toast(message(e), "danger");
    return false;
  }
}

export function pauseHotkeys(paused: boolean) {
  call("pause_hotkeys", { paused }).catch(() => {});
}

// ---------- audio ----------
let audioHold = () => false;
/** Lets the audio controls pause refreshes while a slider is dragged. */
export function setAudioHold(f: () => boolean) {
  audioHold = f;
}

export async function refreshAudio() {
  try {
    const snap = await call<AudioSnapshot>("audio_snapshot");
    if (audioHold()) return;
    audio.snap = snap;
    audio.error = "";
  } catch (e) {
    audio.error = message(e);
  }
}

export function micsMuted(): boolean | null {
  const mics = audio.snap?.mics ?? [];
  return mics.length ? mics.every((m) => m.muted) : null;
}

export async function toggleMics() {
  const r = await run<boolean | null>("toggle_mics");
  const t = i18n.t.audio;
  if (r === null) toast(t.noMic, "info");
  else if (r !== undefined) toast(r ? t.micMuted : t.micLive, r ? "danger" : "success");
  await refreshAudio();
}

export async function setChecked(id: string, checked: boolean) {
  const list = config.audio.checkedApps;
  const had = list.includes(id);
  if (checked && !had) list.push(id);
  if (!checked && had) list.splice(list.indexOf(id), 1);
  if ((await run("set_checked_app", { id, checked })) === undefined) {
    if (checked) list.splice(list.indexOf(id), 1);
    else list.push(id);
  }
}

export async function setHotkeyTarget(target: HotkeyTarget) {
  const old = config.audio.hotkeyTarget;
  config.audio.hotkeyTarget = target;
  if ((await run("set_hotkey_target", { target })) === undefined) config.audio.hotkeyTarget = old;
}

// ---------- macros ----------
const plain = (m: Macro): Macro => JSON.parse(JSON.stringify(m));

export async function saveMacro(m: Macro): Promise<boolean> {
  try {
    await call("save_macro", { mac: plain(m) });
    return true;
  } catch (e) {
    toast(message(e), "danger");
    return false;
  }
}

export async function deleteMacro(id: string) {
  const i = config.macros.findIndex((m) => m.id === id);
  if (i < 0) return;
  const [removed] = config.macros.splice(i, 1);
  if ((await run("delete_macro", { id })) === undefined) config.macros.splice(i, 0, removed);
}

// ---------- snippets ----------
/** Saves a snippet; false (with a toast) when the backend refused it. */
export async function saveSnippet(s: Snippet): Promise<boolean> {
  try {
    await call("save_snippet", { snippet: { ...s } });
    return true;
  } catch (e) {
    toast(message(e), "danger");
    return false;
  }
}

/** Deletes a snippet; false (with a toast) when it couldn't be deleted. */
export async function deleteSnippet(id: string): Promise<boolean> {
  const list = config.snippets.snippets;
  const i = list.findIndex((s) => s.id === id);
  if (i < 0) return true;
  const [removed] = list.splice(i, 1);
  if ((await run("delete_snippet", { id })) === undefined) {
    list.splice(i, 0, removed);
    return false;
  }
  return true;
}

export async function setSnippetsEnabled(enabled: boolean) {
  const old = config.snippets.enabled;
  config.snippets.enabled = enabled;
  if ((await run("set_snippets_enabled", { enabled })) === undefined) config.snippets.enabled = old;
}

/** Saves the excluded apps; the backend returns them normalized. */
export async function setExcludedApps(apps: string[]): Promise<boolean> {
  const saved = await run<string[]>("set_excluded_apps", { apps });
  if (saved === undefined) return false;
  config.snippets.excludedApps = saved;
  return true;
}
