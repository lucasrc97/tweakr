// Phase 1: a fresh install. Every feature on its own, then together.

steps.push({
  name: "home-fresh",
  async run() {
    await until(() => $("h1")?.textContent.match(/Good (morning|afternoon|evening)/), "home title");
    assertEnglish();
    assert($$(".feature").length === 2, `expected 2 feature cards, got ${$$(".feature").length}`);
    assert(!document.body.innerText.match(/coming soon|em breve/i), "a 'coming soon' notice is on screen");
    assert(byText(".feature", "No macros yet"), "macro card should say there are no macros");
    const c = await cfg();
    assert(c.macros.length === 0, "fresh config must have no macros");
    assert(c.hotkeys["audio.micMute"] === "Ctrl+Alt+H", "default mic hotkey");
    assert(hotkeyRow("Open Tweakr") && hotkeyRow("Mute microphone") && hotkeyRow("Mute app sound"), "built-in hotkey rows");
  },
});

steps.push({
  name: "settings-light",
  async run() {
    await nav("Settings");
    assertEnglish();
    click(byText(".seg button", "Light"), "Light");
    await until(() => document.documentElement.dataset.theme === "light", "light theme applied");
    await until(async () => (await cfg()).settings.theme === "light", "light theme saved");
  },
});

steps.push({
  name: "settings-toggles",
  async run() {
    const beep = $('button[role="switch"][aria-label="Beep"]');
    const was = beep.getAttribute("aria-checked") === "true";
    click(beep, "Beep switch");
    await until(async () => (await cfg()).settings.beep === !was, "beep saved");
    click(beep, "Beep switch");
    await until(async () => (await cfg()).settings.beep === was, "beep restored");
    const osd = $('button[role="switch"][aria-label="On-screen notice"]');
    assert(osd.getAttribute("aria-checked") === "true", "notice on by default");
  },
});

steps.push({
  name: "settings-language",
  async run() {
    const pick = (sel, value) => {
      sel.value = value;
      sel.dispatchEvent(new Event("change", { bubbles: true }));
    };
    const en = $('select[aria-label="Language"]');
    assert(en, "language select");
    assert(en.value === "en" && (await cfg()).settings.language === "en", "English by default");
    assert(byText("option", "Português (Brasil)"), "Portuguese named in Portuguese");
    pick(en, "pt-BR");
    await until(async () => (await cfg()).settings.language === "pt-BR", "Portuguese saved");
    await until(() => $("h1")?.textContent === "Configurações", "Portuguese settings title");
    assert(document.documentElement.lang === "pt-BR", "html lang is pt-BR");
    assert(byText("nav button", "Início"), "sidebar in Portuguese");
    assert($('button[role="switch"][aria-label="Bipe"]'), "toggle labels in Portuguese");
    pick($('select[aria-label="Idioma"]'), "en");
    await until(async () => (await cfg()).settings.language === "en", "English saved again");
    await until(() => $("h1")?.textContent === "Settings", "English settings title");
    assert(document.documentElement.lang === "en", "html lang is en");
    assertEnglish();
  },
});

steps.push({
  name: "hotkey-change-and-conflict",
  async run() {
    await nav("Home");
    await recordHotkey(hotkeyRow("Open Tweakr"), "KeyJ", "j", { ctrlKey: true, altKey: true });
    await until(async () => (await cfg()).hotkeys["general.open"] === "Ctrl+Alt+J", "new hotkey saved");
    // same combination on another hotkey must be refused
    const mic = hotkeyRow("Mute microphone");
    await recordHotkey(mic, "KeyJ", "j", { ctrlKey: true, altKey: true });
    assert(mic.textContent.includes("Used by"), `conflict not shown: "${mic.textContent.trim()}"`);
    press(mic, "Escape", "Escape");
    await sleep(100);
    assert((await cfg()).hotkeys["audio.micMute"] === "Ctrl+Alt+H", "conflicting hotkey must not be saved");
    // no modifier is refused too
    await recordHotkey(mic, "KeyK", "k", {});
    assert(mic.textContent.includes("Add Ctrl"), "plain key should ask for a modifier");
    press(mic, "Escape", "Escape");
    await recordHotkey(hotkeyRow("Open Tweakr"), "KeyG", "g", { ctrlKey: true, altKey: true });
    await until(async () => (await cfg()).hotkeys["general.open"] === "Ctrl+Alt+G", "hotkey restored");
  },
});

steps.push({
  name: "hotkey-clear-and-restore",
  async run() {
    const b = hotkeyRow("Mute app sound");
    await recordHotkey(b, "Backspace", "Backspace", {});
    await until(async () => (await cfg()).hotkeys["audio.appMute"] === "", "hotkey cleared");
    assert(b.textContent.includes("None"), "cleared field shows None");
    await recordHotkey(b, "KeyN", "n", { ctrlKey: true, altKey: true });
    await until(async () => (await cfg()).hotkeys["audio.appMute"] === "Ctrl+Alt+N", "hotkey restored");
  },
});

steps.push({
  name: "audio-sound-tab",
  async run() {
    await nav("Audio");
    assertEnglish();
    const snap = await invoke("audio_snapshot");
    if (snap.output) await until(() => byText(".device", snap.output.name), "output device shown");
    await until(() => $$(".apps .line").length === snap.apps.length || (snap.apps.length === 0 && byText("h3", "No app is playing sound")), "app rows match the system");
    return { log: `output: ${snap.output?.name ?? "none"}; apps: ${snap.apps.map((a) => a.name).join(", ") || "none"}` };
  },
});

steps.push({
  name: "audio-checked-app-and-target",
  async run() {
    const snap = await invoke("audio_snapshot");
    if (snap.apps.length) {
      const id = snap.apps[0].id;
      const box = $(".apps .line button[role=checkbox]");
      click(box, "app checkbox");
      await until(async () => (await cfg()).audio.checkedApps.includes(id), "check saved");
      click(box, "app checkbox");
      await until(async () => !(await cfg()).audio.checkedApps.includes(id), "uncheck saved");
    }
    click(byText(".seg button", "All"), "All");
    await until(async () => (await cfg()).audio.hotkeyTarget === "all", "target all saved");
    assert($$(".apps button[role=checkbox]").every((b) => b.disabled), "checkboxes disabled for All");
    click(byText(".seg button", "Checked"), "Checked");
    await until(async () => (await cfg()).audio.hotkeyTarget === "checked", "target restored");
    return { log: snap.apps.length ? "" : "no app playing sound: checkbox part skipped" };
  },
});

steps.push({
  name: "audio-mic-tab-and-mute-roundtrip",
  async run() {
    click(byText('[role=tab]', "Microphone"), "Microphone tab");
    await sleep(200);
    const snap = await invoke("audio_snapshot");
    if (!snap.mics.length) {
      assert(byText("h3", "No microphone found"), "empty state for no microphone");
      return { log: "no microphone: skipped" };
    }
    const before = snap.mics.every((m) => m.muted);
    const btn = byText(".ph button", "microphone");
    click(btn, "header mic button");
    await until(async () => (await invoke("audio_snapshot")).mics.every((m) => m.muted) === !before, "mics toggled");
    await until(() => byText(".badge", before ? "Live" : "Muted"), "badge updated");
    click(byText(".ph button", "microphone"), "header mic button");
    await until(async () => (await invoke("audio_snapshot")).mics.every((m) => m.muted) === before, "mics restored");
    return { log: `${snap.mics.length} microphone(s), restored to ${before ? "muted" : "live"}` };
  },
});

steps.push({
  name: "audio-hotkeys-tab",
  async run() {
    click(byText('[role=tab]', "Hotkeys"), "Hotkeys tab");
    await sleep(150);
    assert($$(".setting button.hk").length === 2, "two audio hotkeys");
    assertEnglish();
  },
});

steps.push({
  name: "macros-empty",
  async run() {
    await nav("Macros");
    assertEnglish();
    assert(byText("h3", "No macros yet"), "empty state");
  },
});

steps.push({
  name: "macro-create-and-edit",
  async run() {
    click(byText(".ph button", "New macro"), "New macro");
    await until(() => $("input.title"), "editor open");
    typeInto($("input.title"), "E2E typing");
    click(byText(".add button", "Text"), "add text");
    await sleep(100);
    typeInto($("input.txt"), "olá mundo");
    click(byText(".add button", "Key"), "add key");
    await sleep(100);
    const keyBtn = $$(".step button.hk").at(-1);
    await recordHotkey(keyBtn, "Enter", "Enter", {});
    click(byText(".add button", "Wait"), "add wait");
    await sleep(100);
    // move the wait step to the top
    const waitRow = $$(".step").at(-1);
    click($('button[aria-label="Move up"]', waitRow), "move up");
    await sleep(50);
    click($('button[aria-label="Move up"]', $$(".step").at(-2)), "move up");
    typeInto($('input[aria-label="Times to run"]'), "2");
    click(byText(".seg button", "2×"), "speed 2x");
    const m = await until(async () => {
      const c = await cfg();
      const x = c.macros.find((x) => x.name === "E2E typing");
      return x && x.steps.length === 3 && x.repeat === 2 && x.speed === 2 && x.steps[2].keys?.[0] === "Enter" ? x : null;
    }, "macro saved with 3 steps", 6000);
    assert(m.steps.map((s) => s.kind).join(",") === "wait,text,key", `step order ${m.steps.map((s) => s.kind)}`);
    assert(m.steps[1].text === "olá mundo", "text saved with accents");
  },
});

steps.push({
  name: "macro-hotkey-and-conflict",
  async run() {
    const field = $('.opts button.hk');
    await recordHotkey(field, "KeyH", "h", { ctrlKey: true, altKey: true });
    assert(field.textContent.includes("Used by"), "conflict with the mic hotkey must show");
    press(field, "Escape", "Escape");
    await recordHotkey(field, "F9", "F9", {});
    await until(async () => (await cfg()).macros[0].hotkey === "F9", "macro hotkey saved");
    // the backend must refuse the same hotkey on another owner
    let refused = false;
    try {
      await invoke("set_hotkey", { id: "general.open", keys: "F9" });
    } catch {
      refused = true;
    }
    assert(refused, "backend accepted a duplicate hotkey");
  },
});

steps.push({
  name: "macro-record-start-stop",
  async run() {
    click(byText(".toolbar button", "Record"), "Record");
    await until(() => $(".recbar"), "recording bar");
    assert($(".mi.active") && $$(".mi").every((b) => b.disabled || b.classList.contains("active")), "list locked while recording");
    await sleep(400);
    click(byText(".recbar button", "Stop"), "Stop");
    await until(() => !$(".recbar"), "recording ended");
    await until(() => toastText().includes("Nothing was recorded"), "nothing-recorded toast");
    assert((await cfg()).macros[0].steps.length === 3, "existing steps kept");
  },
});

steps.push({
  name: "macro-test-playback",
  async run() {
    // a macro that only waits, so nothing is typed anywhere
    click(byText(".ph button", "New macro"), "New macro");
    await until(() => $("input.title")?.value === "New macro", "second macro");
    typeInto($("input.title"), "E2E wait");
    click(byText(".add button", "Wait"), "add wait");
    await sleep(600);
    click(byText(".toolbar button", "Test"), "Test");
    await until(() => byText(".playbar", "Starting in"), "countdown shown");
    await until(() => !$(".playbar"), "playback finished", 8000);
    assert(!byText(".mi", "Playing"), "list no longer shows Playing");
  },
});

steps.push({
  name: "macro-stop-playback",
  async run() {
    const c = await cfg();
    const m = c.macros.find((x) => x.name === "E2E wait");
    m.repeat = 0; // endless
    await invoke("save_macro", { mac: m });
    await invoke("play_macro", { id: m.id, delayMs: 0 });
    await until(() => $(".playbar"), "playing bar");
    let refused = false;
    try {
      await invoke("play_macro", { id: m.id, delayMs: 0 });
    } catch {
      refused = true;
    }
    assert(refused, "a second play must be refused");
    click(byText(".playbar button", "Stop"), "Stop");
    await until(() => !$(".playbar"), "stopped");
    m.repeat = 1;
    await invoke("save_macro", { mac: m });
  },
});

steps.push({
  name: "macro-search",
  async run() {
    typeInto($('input[aria-label="Search macros"]'), "typing");
    await sleep(100);
    assert($$(".mi").length === 1, "search filters the list");
    typeInto($('input[aria-label="Search macros"]'), "zzz");
    await sleep(100);
    assert(byText("li", 'No macro matches "zzz"'), "no-match message");
    typeInto($('input[aria-label="Search macros"]'), "");
  },
});

steps.push({
  name: "home-with-macros-dark",
  async run() {
    await nav("Settings");
    click(byText(".seg button", "Dark"), "Dark");
    await until(() => document.documentElement.dataset.theme === "dark", "dark applied");
    await nav("Home");
    assertEnglish();
    assert(hotkeyRow("E2E typing").textContent.includes("F9"), "macro hotkey listed on home");
    assert(byText(".feature", "E2E typing"), "macro in the summary card");
  },
});

steps.push({ name: "audio-dark", async run() { await nav("Audio"); await sleep(300); } });
steps.push({
  name: "macros-dark",
  async run() {
    await nav("Macros");
    click(byText(".mi", "E2E typing"), "select macro");
    await sleep(300);
  },
});
steps.push({ name: "settings-dark", async run() { await nav("Settings"); await sleep(200); } });
steps.push({
  name: "sidebar-collapsed",
  async run() {
    click($('button[aria-label="Collapse menu"]'), "collapse");
    await sleep(300);
    assert($(".sidebar.collapsed"), "sidebar collapsed");
    click($('button[aria-label="Expand menu"]'), "expand");
    await sleep(250);
  },
});
