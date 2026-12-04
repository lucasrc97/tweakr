// Phase 2: after a restart. Everything from phase 1 must be persisted,
// global hotkeys must work system-wide, then the test data is removed.

steps.push({
  name: "restart-persisted",
  async run() {
    await until(() => $("h1")?.textContent.match(/Good/), "home after restart");
    const c = await cfg();
    assert(c.settings.theme === "dark", "theme persisted");
    assert(document.documentElement.dataset.theme === "dark", "dark theme applied at startup");
    const m = c.macros.find((x) => x.name === "E2E typing");
    assert(m && m.steps.length === 3 && m.hotkey === "F9" && m.repeat === 2, "macro persisted");
    assert(c.macros.length === 2, `expected 2 macros, got ${c.macros.length}`);
  },
});

let micBefore = null;

steps.push({
  name: "global-hotkey-mic-press",
  async run() {
    const snap = await invoke("audio_snapshot");
    if (!snap.mics.length) return { log: "no microphone: skipped" };
    micBefore = snap.mics.every((m) => m.muted);
    return { ps: "keys:^%h", log: `mic ${micBefore ? "muted" : "live"} before` };
  },
});

steps.push({
  name: "global-hotkey-mic-flipped",
  async run() {
    if (micBefore === null) return { log: "skipped" };
    await until(async () => (await invoke("audio_snapshot")).mics.every((m) => m.muted) === !micBefore, "Ctrl+Alt+H toggled the mic");
    return { ps: "keys:^%h" };
  },
});

steps.push({
  name: "global-hotkey-mic-restored",
  async run() {
    if (micBefore === null) return { log: "skipped" };
    await until(async () => (await invoke("audio_snapshot")).mics.every((m) => m.muted) === micBefore, "second press restored the mic");
  },
});

steps.push({
  name: "paused-while-recording-hotkey",
  async run() {
    // while a hotkey field records, global hotkeys are paused
    const snap = await invoke("audio_snapshot");
    if (!snap.mics.length) return { log: "skipped" };
    micBefore = snap.mics.every((m) => m.muted);
    const field = hotkeyRow("Mute microphone");
    field.focus();
    click(field, "hotkey field");
    await sleep(300);
    return { ps: "keys:^%h" };
  },
});

steps.push({
  name: "paused-check",
  async run() {
    if (micBefore === null) return { log: "skipped" };
    await sleep(500);
    const now = (await invoke("audio_snapshot")).mics.every((m) => m.muted);
    const field = hotkeyRow("Mute microphone");
    field.blur();
    await sleep(200);
    if (now !== micBefore) {
      await invoke("toggle_mics"); // put it back before failing
      throw new Error("hotkey fired while a hotkey field was recording");
    }
    assert((await cfg()).hotkeys["audio.micMute"] === "Ctrl+Alt+H", "hotkey unchanged");
  },
});

steps.push({
  name: "cleanup-delete-macros",
  async run() {
    await nav("Macros");
    for (let i = 0; i < 2; i++) {
      const del = $('.ed-head button[aria-label="Delete macro"]');
      click(del, "delete");
      await until(() => byText(".ed-head button", "Delete?"), "confirm state");
      click(byText(".ed-head button", "Delete?"), "confirm delete");
      await sleep(300);
    }
    await until(() => byText("h3", "No macros yet"), "empty again");
    assert((await cfg()).macros.length === 0, "macros deleted from config");
  },
});

steps.push({
  name: "cleanup-theme",
  async run() {
    await nav("Settings");
    click(byText(".seg button", "System"), "System");
    await until(async () => (await cfg()).settings.theme === "system", "theme back to system");
    await nav("Home");
  },
});
