<script lang="ts">
  import { onMount } from "svelte";
  import {
    Plus, Circle, Square, Play, Trash2, Keyboard, MousePointerClick, Timer, Type, X, Search, Clapperboard,
    ChevronUp, ChevronDown, Info,
  } from "@lucide/svelte";
  import PageHeader from "../../components/PageHeader.svelte";
  import Button from "../../components/Button.svelte";
  import Toggle from "../../components/Toggle.svelte";
  import Keycaps from "../../components/Keycaps.svelte";
  import HotkeyInput from "../../components/HotkeyInput.svelte";
  import Segmented from "../../components/Segmented.svelte";
  import TextField from "../../components/TextField.svelte";
  import EmptyState from "../../components/EmptyState.svelte";
  import { call, message, on } from "../../api";
  import { config, player, saveMacro, deleteMacro, toast } from "../../state.svelte";
  import type { Macro, MacroStep, MouseButton, StepKind } from "../../types";
  import { i18n, formatNumber } from "../../i18n/index.svelte";
  import { describe, hasPosition, newId } from "./describe";

  let selectedId = $state(config.macros[0]?.id ?? "");
  let query = $state("");
  let focusName = $state(false);
  let confirmDelete = $state(false);

  const filtered = $derived(config.macros.filter((m) => m.name.toLowerCase().includes(query.trim().toLowerCase())));
  const current = $derived(config.macros.find((m) => m.id === selectedId));

  const kindIcon: Record<StepKind, any> = { key: Keyboard, mouse: MousePointerClick, wait: Timer, text: Type };
  const t = $derived(i18n.t.macro);
  const c = $derived(i18n.t.common);

  // ---------- saving ----------
  // The effect below saves any edit of the selected macro after a short pause.
  // Hotkey and on/off changes are saved at once (they can be refused).
  const savedJson = new Map(config.macros.map((m) => [m.id, JSON.stringify(m)]));
  const timers = new Map<string, ReturnType<typeof setTimeout>>();

  const int = (v: unknown, min: number, max: number, fallback: number) => {
    const n = Math.floor(Number(v));
    return v === null || v === "" || !Number.isFinite(n) ? fallback : Math.min(max, Math.max(min, n));
  };

  function sanitize(m: Macro) {
    m.repeat = int(m.repeat, 0, 9999, 1);
    for (const s of m.steps) s.delayMs = int(s.delayMs, 0, 600000, 0);
  }

  async function saveNow(m: Macro) {
    clearTimeout(timers.get(m.id));
    timers.delete(m.id);
    sanitize(m);
    const ok = await saveMacro(m);
    if (ok) savedJson.set(m.id, JSON.stringify(m));
    return ok;
  }

  $effect(() => {
    const m = current;
    if (!m || rec) return;
    const json = JSON.stringify(m);
    if (savedJson.get(m.id) === json) return;
    clearTimeout(timers.get(m.id));
    timers.set(m.id, setTimeout(() => saveNow(m), 450));
  });

  async function setHotkey(m: Macro, keys: string) {
    const old = m.hotkey;
    m.hotkey = keys;
    if (await saveNow(m)) toast(keys ? c.hotkeySet(keys) : c.hotkeyRemoved, "success");
    else {
      m.hotkey = old;
      savedJson.set(m.id, JSON.stringify(m));
    }
  }

  async function setEnabled(m: Macro, on: boolean) {
    m.enabled = on;
    if (!(await saveNow(m))) {
      m.enabled = !on;
      savedJson.set(m.id, JSON.stringify(m));
    }
  }

  async function newMacro() {
    const m: Macro = { id: newId("m"), name: t.newMacro, hotkey: "", repeat: 1, speed: 1, enabled: true, steps: [] };
    config.macros.unshift(m);
    selectedId = m.id;
    query = "";
    focusName = true;
    if (!(await saveNow(m))) {
      config.macros.splice(config.macros.indexOf(m), 1);
      selectedId = config.macros[0]?.id ?? "";
    }
  }

  async function remove() {
    if (!current) return;
    if (!confirmDelete) {
      confirmDelete = true;
      setTimeout(() => (confirmDelete = false), 3000);
      return;
    }
    confirmDelete = false;
    const i = config.macros.indexOf(current);
    const name = current.name;
    clearTimeout(timers.get(current.id));
    await deleteMacro(current.id);
    selectedId = config.macros[Math.min(i, config.macros.length - 1)]?.id ?? "";
    toast(t.deleted(name), "info");
  }

  function select(id: string) {
    selectedId = id;
    confirmDelete = false;
  }

  function selectName(node: HTMLInputElement) {
    if (focusName) {
      node.focus();
      node.select();
      focusName = false;
    }
  }

  // ---------- steps ----------
  let focusStep = $state("");

  function autofocus(node: HTMLElement, id: string) {
    if (id === focusStep) {
      node.focus();
      focusStep = "";
    }
  }

  function addStep(kind: StepKind) {
    if (!current) return;
    const s: MacroStep = { id: newId("s"), kind, delayMs: kind === "wait" ? 500 : 50 };
    if (kind === "text") s.text = "";
    if (kind === "key") s.keys = [];
    if (kind === "mouse") {
      s.button = "left";
      s.atCursor = true; // a click added by hand has no recorded position
    }
    current.steps.push(s);
    focusStep = s.id;
  }

  function move(i: number, d: -1 | 1) {
    const s = current?.steps;
    if (!s || i + d < 0 || i + d >= s.length) return;
    [s[i], s[i + d]] = [s[i + d], s[i]];
  }

  function delStep(i: number) {
    current?.steps.splice(i, 1);
  }

  // ---------- click target ----------
  const isClick = (s: MacroStep) => s.kind === "mouse" && !s.scroll;
  const buttons: MouseButton[] = ["left", "right", "middle", "back", "forward"];

  /** "recorded" or "cursor" when every recorded click agrees, "" when mixed. Clicks added by hand don't count. */
  const clickTarget = $derived.by(() => {
    const clicks = (current?.steps ?? []).filter((s) => isClick(s) && hasPosition(s));
    if (!clicks.length) return "";
    const cursor = clicks.filter((s) => s.atCursor).length;
    return cursor === clicks.length ? "cursor" : cursor === 0 ? "recorded" : "";
  });
  const hasRecordedClicks = $derived((current?.steps ?? []).some((s) => isClick(s) && hasPosition(s)));

  function setClickTarget(t: string) {
    // Clicks added by hand have no position, so they always click where the mouse is.
    for (const s of current?.steps ?? []) if (isClick(s) && hasPosition(s)) s.atCursor = t === "cursor";
  }

  // ---------- recording ----------
  let rec = $state<{ id: string; base: MacroStep[]; steps: MacroStep[]; started: number } | null>(null);
  let now = $state(Date.now());

  const shown = $derived(rec && current && rec.id === current.id ? [...rec.base, ...rec.steps] : (current?.steps ?? []));
  const elapsed = $derived(rec ? Math.max(0, Math.floor((now - rec.started) / 1000)) : 0);
  const fmt = (s: number) => `${String(Math.floor(s / 60)).padStart(2, "0")}:${String(s % 60).padStart(2, "0")}`;

  async function startRec() {
    if (!current) return;
    await saveNow(current);
    rec = { id: current.id, base: [...current.steps], steps: [], started: Date.now() };
    try {
      await call("start_recording", { macroId: current.id });
    } catch (e) {
      rec = null;
      toast(message(e), "danger");
    }
  }

  async function stopRec() {
    if (!rec) return;
    const r = rec;
    let steps = r.steps;
    try {
      steps = await call<MacroStep[]>("stop_recording");
    } catch {
      // keep the steps already received
    }
    rec = null;
    const m = config.macros.find((x) => x.id === r.id);
    if (!m) return;
    m.steps = [...r.base, ...steps];
    await saveNow(m);
    toast(steps.length ? t.recorded(steps.length) : t.nothingRecorded, steps.length ? "success" : "info");
  }

  onMount(() => {
    const offs = [
      on<{ macroId: string; steps: MacroStep[] }>("macro-recording", (p) => {
        if (rec && p.macroId === rec.id) rec.steps = p.steps;
      }),
      on<{ macroId: string }>("macro-recording-stopped", (p) => {
        if (rec && p.macroId === rec.id) stopRec();
      }),
    ];
    const tick = setInterval(() => (now = Date.now()), 500);
    return () => {
      clearInterval(tick);
      offs.forEach((p) => p.then((off) => off()));
      if (rec) stopRec();
      for (const m of config.macros) if (timers.has(m.id)) saveNow(m);
    };
  });

  // ---------- playback ----------
  let countdown = $state(0);
  let countdownTimer: ReturnType<typeof setInterval> | undefined;
  const isPlaying = $derived(!!current && player.playing === current.id);

  async function test() {
    if (!current) return;
    if (!(await saveNow(current))) return;
    try {
      await call("play_macro", { id: current.id, delayMs: 3000 });
    } catch (e) {
      toast(message(e), "danger");
      return;
    }
    countdown = 3;
    clearInterval(countdownTimer);
    countdownTimer = setInterval(() => {
      countdown = Math.max(0, countdown - 1);
      if (countdown === 0) clearInterval(countdownTimer);
    }, 1000);
  }

  function stopPlay() {
    countdown = 0;
    clearInterval(countdownTimer);
    call("stop_macro").catch(() => {});
  }

  const totalMs = $derived(shown.reduce((s, st) => s + (Number(st.delayMs) || 0), 0));
</script>

<PageHeader title={t.name} description={t.description}>
  {#snippet actions()}
    <Button variant="primary" icon={Plus} onclick={newMacro} disabled={!!rec}>{t.newMacro}</Button>
  {/snippet}
</PageHeader>

{#if config.macros.length === 0}
  <div class="panel">
    <EmptyState icon={Clapperboard} title={t.noMacros} text={t.noMacrosHelp}>
      <Button variant="primary" icon={Plus} onclick={newMacro}>{t.newMacro}</Button>
    </EmptyState>
  </div>
{:else}
  <div class="layout">
    <aside class="panel list">
      <div class="search">
        <Search size={16} strokeWidth={1.75} />
        <input placeholder={t.search} bind:value={query} aria-label={t.search} />
      </div>
      <ul>
        {#each filtered as m (m.id)}
          <li>
            <button class="mi" class:active={m.id === selectedId} onclick={() => select(m.id)} disabled={!!rec}>
              <span class="grow">
                <span class="mname" class:off={!m.enabled}>{m.name || c.untitled}</span>
                <span class="subtle">
                  {#if player.playing === m.id}<span class="live">{c.playing}</span> ·{/if}
                  {c.steps(m.steps.length)}{m.enabled ? "" : ` · ${c.off}`}
                </span>
              </span>
              {#if m.hotkey}<Keycaps keys={m.hotkey} small />{/if}
            </button>
          </li>
        {:else}
          <li class="subtle pad">{t.noMatch(query)}</li>
        {/each}
      </ul>
    </aside>

    <section class="panel editor">
      {#if !current}
        <EmptyState icon={Clapperboard} title={t.select} text={t.selectHelp} />
      {:else}
        <div class="ed-head">
          <input class="title" bind:value={current.name} aria-label={t.macroName} placeholder={c.untitled} use:selectName disabled={!!rec} />
          <Toggle label={current.enabled ? t.macroOn : t.macroOff} checked={current.enabled} onchange={(v) => current && setEnabled(current, v)} disabled={!!rec} />
          <Button variant={confirmDelete ? "danger" : "subtle"} icon={Trash2} title={confirmDelete ? t.clickAgainToDelete : t.deleteMacro} onclick={remove} disabled={!!rec}>
            {#if confirmDelete}{t.deleteConfirm}{/if}
          </Button>
        </div>

        {#if rec}
          <div class="bar recbar">
            <span class="pulse"></span>
            <strong>{t.recording}</strong>
            <span class="mono">{fmt(elapsed)}</span>
            <span class="grow subtle">{t.recordingHelp} <Keycaps keys="Esc" small /> {t.stops}</span>
            <Button variant="danger" icon={Square} onclick={stopRec}>{t.stop}</Button>
          </div>
        {:else if isPlaying}
          <div class="bar playbar">
            <Play size={16} strokeWidth={2} />
            <strong>{countdown > 0 ? t.startingIn(countdown) : t.playingEllipsis}</strong>
            <span class="grow subtle">{countdown > 0 ? t.switchWindow : current.hotkey ? t.pressHotkeyOrStop(current.hotkey) : t.pressStop}</span>
            <Button variant="danger" icon={Square} onclick={stopPlay}>{t.stop}</Button>
          </div>
        {:else}
          <div class="bar toolbar">
            <Button icon={Circle} onclick={startRec} disabled={!!player.playing}>{t.record}</Button>
            <Button icon={Play} disabled={current.steps.length === 0 || !!player.playing} onclick={test} title={t.testHelp}>{t.test}</Button>
            <span class="grow"></span>
            <span class="subtle">{c.steps(shown.length)} · {t.seconds(formatNumber(totalMs / 1000, 1))}</span>
          </div>
        {/if}

        <div class="opts">
          <div>
            <span class="olabel">{t.hotkey}</span>
            <HotkeyInput label={t.macroHotkey} ownerId={current.id} value={current.hotkey} onchange={(v) => current && setHotkey(current, v)} />
          </div>
          <div>
            <span class="olabel">{t.repeat}</span>
            <span class="row">
              <TextField label={t.timesToRun} type="number" min={0} max={9999} bind:value={current.repeat} width="88px" suffix="×" disabled={!!rec} />
              <span class="subtle">{t.untilStopped}</span>
            </span>
          </div>
          <div>
            <span class="olabel">{t.speed}</span>
            <Segmented
              label={t.playbackSpeed}
              value={String(current.speed)}
              onchange={(v) => current && (current.speed = Number(v))}
              items={[
                ...["0.5", "1", "2", "4"].map((id) => ({ id, label: `${formatNumber(Number(id), id === "0.5" ? 1 : 0)}×` })),
              ]}
            />
          </div>
          {#if hasRecordedClicks}
            <div>
              <span class="olabel">{t.clicks}</span>
              <span class="row">
                <Segmented
                  label={t.whereEveryClick}
                  value={clickTarget}
                  onchange={setClickTarget}
                  items={[
                    { id: "recorded", label: t.recordedPosition },
                    { id: "cursor", label: t.whereMouseIs },
                  ]}
                />
                {#if !clickTarget}<span class="subtle">{t.mixed}</span>{/if}
              </span>
            </div>
          {/if}
        </div>

        {#if shown.length === 0}
          <EmptyState icon={Circle} title={rec ? t.waitingInput : t.noSteps} text={rec ? t.waitingInputHelp : t.noStepsHelp} />
        {:else}
          <ol class="steps">
            {#each shown as st, i (st.id)}
              {@const Icon = kindIcon[st.kind]}
              <li class="step">
                <span class="idx">{i + 1}</span>
                <span class="kind k-{st.kind}" title={t.kinds[st.kind]}><Icon size={16} strokeWidth={1.75} /></span>
                {#if rec}
                  <span class="grow desc">{describe(st)}</span>
                  <span class="subtle mono">{st.delayMs} ms</span>
                {:else}
                  {#if st.kind === "text"}
                    <input
                      class="grow txt"
                      class:empty={!st.text}
                      bind:value={st.text}
                      placeholder={t.textPlaceholder}
                      aria-label={t.textFor(i + 1)}
                      use:autofocus={st.id}
                    />
                  {:else if st.kind === "key"}
                    <span class="grow">
                      <HotkeyInput
                        label={t.keyFor(i + 1)}
                        allowPlain
                        placeholder={t.pressAKey}
                        value={st.keys?.join("+") ?? ""}
                        onchange={(v) => (st.keys = v ? v.split("+") : [])}
                      />
                    </span>
                  {:else if isClick(st)}
                    <span class="grow row click">
                      <select
                        class="btn-select"
                        aria-label={t.buttonFor(i + 1)}
                        value={st.button ?? "left"}
                        onchange={(e) => (st.button = e.currentTarget.value as MouseButton)}
                      >
                        {#each buttons as b (b)}<option value={b}>{t.buttons[b]}</option>{/each}
                      </select>
                      {#if hasPosition(st)}
                        <Segmented
                          label={t.whereStepClicks(i + 1)}
                          value={st.atCursor ? "cursor" : "recorded"}
                          onchange={(v) => (st.atCursor = v === "cursor")}
                          items={[
                            { id: "recorded", label: t.atPosition(st.x ?? 0, st.y ?? 0) },
                            { id: "cursor", label: t.whereMouseIs },
                          ]}
                        />
                      {:else}
                        <span class="subtle">{t.whereMouseIsLower}</span>
                      {/if}
                    </span>
                  {:else}
                    <span class="grow desc">{describe(st)}</span>
                  {/if}
                  <span title={st.kind === "wait" ? t.howLongToWait : t.waitBefore}>
                    <TextField label={t.delayBefore(i + 1)} type="number" min={0} bind:value={st.delayMs} width="104px" suffix="ms" />
                  </span>
                  <span class="tools">
                    <button class="ib" title={t.moveUp} aria-label={t.moveUp} onclick={() => move(i, -1)} disabled={i === 0}><ChevronUp size={16} /></button>
                    <button class="ib" title={t.moveDown} aria-label={t.moveDown} onclick={() => move(i, 1)} disabled={i === shown.length - 1}><ChevronDown size={16} /></button>
                    <button class="ib" title={t.removeStep} aria-label={t.removeStep} onclick={() => delStep(i)}><X size={16} /></button>
                  </span>
                {/if}
              </li>
            {/each}
          </ol>
        {/if}

        {#if !rec}
          <div class="add">
            <span class="subtle">{t.add}</span>
            <Button variant="subtle" icon={Type} onclick={() => addStep("text")}>{t.addKinds.text}</Button>
            <Button variant="subtle" icon={Keyboard} onclick={() => addStep("key")}>{t.addKinds.key}</Button>
            <Button variant="subtle" icon={MousePointerClick} onclick={() => addStep("mouse")}>{t.addKinds.mouse}</Button>
            <Button variant="subtle" icon={Timer} onclick={() => addStep("wait")}>{t.addKinds.wait}</Button>
          </div>
          <p class="note subtle">
            <Info size={14} strokeWidth={1.75} />
            {t.adminNote}
          </p>
        {/if}
      {/if}
    </section>
  </div>
{/if}

<style>
  .layout {
    display: grid;
    grid-template-columns: 280px 1fr;
    gap: var(--space-4);
    align-items: start;
  }
  .panel {
    background: var(--surface);
    border: 1px solid var(--border);
    border-radius: var(--radius-lg);
    box-shadow: var(--shadow);
  }
  .list {
    padding: var(--space-2);
  }
  .search {
    display: flex;
    align-items: center;
    gap: var(--space-2);
    height: 34px;
    padding: 0 var(--space-3);
    margin-bottom: var(--space-2);
    border-radius: var(--radius-sm);
    background: var(--surface-2);
    border: 1px solid var(--border);
    color: var(--text-3);
  }
  .search input {
    flex: 1;
    min-width: 0;
    border: 0;
    outline: 0;
    background: transparent;
    user-select: text;
  }
  ul {
    list-style: none;
    margin: 0;
    padding: 0;
  }
  .pad {
    padding: var(--space-3);
  }
  .mi {
    display: flex;
    align-items: center;
    gap: var(--space-2);
    width: 100%;
    padding: var(--space-2) var(--space-3);
    border: 0;
    border-radius: var(--radius-sm);
    background: transparent;
    text-align: left;
  }
  .mi:hover:not(:disabled) {
    background: var(--surface-hover);
  }
  .mi.active {
    background: var(--accent-soft);
  }
  .mi:disabled:not(.active) {
    opacity: 0.5;
    cursor: default;
  }
  .mname {
    display: block;
    font-weight: 500;
    overflow: hidden;
    white-space: nowrap;
    text-overflow: ellipsis;
  }
  .mname.off {
    color: var(--text-3);
  }
  .live {
    color: var(--success);
    font-weight: 600;
  }
  .editor {
    min-height: 420px;
    padding: var(--space-4) var(--space-5) var(--space-5);
  }
  .ed-head {
    display: flex;
    align-items: center;
    gap: var(--space-3);
    margin-bottom: var(--space-3);
  }
  .title {
    flex: 1;
    min-width: 0;
    padding: 4px 6px;
    margin-left: -6px;
    border: 1px solid transparent;
    border-radius: var(--radius-sm);
    background: transparent;
    font-family: var(--font-display);
    font-size: 20px;
    font-weight: 600;
    user-select: text;
  }
  .title:hover:not(:disabled) {
    border-color: var(--border);
  }
  .title:focus {
    outline: 0;
    border-color: var(--accent);
    background: var(--surface-2);
  }
  .title::placeholder {
    color: var(--text-3);
  }
  .bar {
    display: flex;
    align-items: center;
    gap: var(--space-2);
    min-height: 50px;
    padding: var(--space-2);
    border-radius: var(--radius);
    background: var(--surface-2);
    border: 1px solid var(--border);
  }
  .toolbar :global(.btn:first-child svg) {
    color: var(--danger);
    fill: var(--danger);
  }
  .recbar,
  .playbar {
    gap: var(--space-3);
    padding-left: var(--space-4);
    border-color: transparent;
    animation: drop 200ms var(--ease);
  }
  .recbar {
    background: var(--danger-soft);
  }
  .recbar strong {
    color: var(--danger);
  }
  .playbar {
    background: var(--success-soft);
    color: var(--success);
  }
  .playbar .subtle {
    color: var(--text-2);
  }
  .pulse {
    width: 10px;
    height: 10px;
    border-radius: 50%;
    background: var(--danger);
    animation: pulse 1.2s infinite;
  }
  @keyframes pulse {
    0% {
      box-shadow: 0 0 0 0 color-mix(in srgb, var(--danger) 60%, transparent);
    }
    100% {
      box-shadow: 0 0 0 10px transparent;
    }
  }
  @keyframes drop {
    from {
      opacity: 0;
      transform: translateY(-4px);
    }
  }
  .opts {
    display: flex;
    flex-wrap: wrap;
    gap: var(--space-5);
    margin: var(--space-4) 0;
  }
  .olabel {
    display: block;
    margin-bottom: 6px;
    color: var(--text-2);
    font-size: 12px;
    font-weight: 600;
  }
  .steps {
    list-style: none;
    margin: 0;
    padding: 0;
    border: 1px solid var(--border);
    border-radius: var(--radius);
  }
  .step {
    display: flex;
    align-items: center;
    gap: var(--space-3);
    min-height: 48px;
    padding: var(--space-2) var(--space-3);
    animation: drop 200ms var(--ease);
  }
  .step + .step {
    border-top: 1px solid var(--border);
  }
  .step:hover {
    background: var(--surface-2);
  }
  .idx {
    width: 22px;
    color: var(--text-3);
    font-size: 12px;
    font-variant-numeric: tabular-nums;
    text-align: right;
  }
  .kind {
    display: grid;
    place-items: center;
    flex: none;
    width: 28px;
    height: 28px;
    border-radius: var(--radius-sm);
  }
  .k-key {
    background: var(--accent-soft);
    color: var(--accent);
  }
  .k-mouse {
    background: var(--success-soft);
    color: var(--success);
  }
  .k-wait {
    background: var(--warning-soft);
    color: var(--warning);
  }
  .k-text {
    background: var(--surface-active);
    color: var(--text-2);
  }
  .click {
    flex-wrap: wrap;
    gap: var(--space-2);
  }
  .btn-select {
    height: 32px;
    padding: 0 var(--space-2);
    border: 1px solid var(--border-strong);
    border-radius: var(--radius-sm);
    background: var(--surface);
    color: var(--text);
    font: inherit;
  }
  .desc {
    overflow: hidden;
    white-space: nowrap;
    text-overflow: ellipsis;
  }
  .txt {
    min-width: 0;
    height: 32px;
    padding: 0 var(--space-2);
    border-radius: var(--radius-sm);
    border: 1px solid var(--border);
    border-bottom-color: var(--border-strong);
    background: var(--surface-2);
    outline: 0;
    user-select: text;
  }
  .txt:focus {
    background: var(--surface);
    border-bottom-color: var(--accent);
    box-shadow: inset 0 -1px 0 var(--accent);
  }
  .txt.empty:not(:focus) {
    border-color: var(--warning);
  }
  .txt::placeholder {
    color: var(--text-3);
  }
  .tools {
    display: flex;
    opacity: 0;
    transition: opacity var(--dur) var(--ease);
  }
  .step:hover .tools,
  .step:focus-within .tools {
    opacity: 1;
  }
  .ib {
    display: grid;
    place-items: center;
    width: 28px;
    height: 28px;
    border: 0;
    border-radius: var(--radius-sm);
    background: transparent;
    color: var(--text-2);
  }
  .ib:hover:not(:disabled) {
    background: var(--surface-active);
    color: var(--text);
  }
  .ib:disabled {
    opacity: 0.3;
    cursor: default;
  }
  .add {
    display: flex;
    align-items: center;
    gap: var(--space-1);
    margin-top: var(--space-3);
  }
  .note {
    display: flex;
    align-items: center;
    gap: 6px;
    margin: var(--space-3) 0 0;
  }
  @media (max-width: 860px) {
    .layout {
      grid-template-columns: 1fr;
    }
  }
</style>
