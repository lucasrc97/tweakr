<script lang="ts">
  import { onMount, tick } from "svelte";
  import { Plus, Trash2, Search, TextCursorInput, Info, X, CircleAlert, Clipboard, Keyboard, Lightbulb } from "@lucide/svelte";
  import PageHeader from "../../components/PageHeader.svelte";
  import Button from "../../components/Button.svelte";
  import Toggle from "../../components/Toggle.svelte";
  import Card from "../../components/Card.svelte";
  import EmptyState from "../../components/EmptyState.svelte";
  import { config, saveSnippet, deleteSnippet, setSnippetsEnabled, setExcludedApps, snippetsHook, toast } from "../../state.svelte";
  import type { Snippet } from "../../types";
  import { i18n } from "../../i18n/index.svelte";
  import { newId } from "../macro/describe";
  import { VARIABLES, type Variable, insertMethod, preview, startsWithWordChar, triggerProblem } from "./rules";

  const t = $derived(i18n.t.snippets);
  const list = $derived(config.snippets.snippets);

  let selectedId = $state(config.snippets.snippets[0]?.id ?? "");
  let query = $state("");
  let confirmDelete = $state(false);
  let confirmTimer: ReturnType<typeof setTimeout> | undefined;
  let textArea = $state<HTMLTextAreaElement>();
  let triggerInput = $state<HTMLInputElement>();
  let appInput = $state<HTMLInputElement>();
  let newButton = $state<HTMLElement>();

  const filtered = $derived.by(() => {
    const q = query.trim().toLowerCase();
    return list.filter((s) => s.trigger.toLowerCase().includes(q) || s.text.toLowerCase().includes(q));
  });
  const current = $derived(list.find((s) => s.id === selectedId));
  const problem = $derived(current ? triggerProblem(current, list) : "");
  /** A new snippet without a trigger yet is not an error, only not saved. */
  const blank = $derived(!!current && current.trigger === "");
  /** The trigger error, announced only after typing pauses. */
  let announced = $state("");
  $effect(() => {
    const p = blank ? "" : problem;
    const timer = setTimeout(() => (announced = p), 450);
    return () => clearTimeout(timer);
  });

  // ---------- saving ----------
  // Edits are saved after a short pause, once the trigger is valid. A snippet
  // whose trigger is not valid yet stays here, marked "Not saved".
  const savedJson = new Map(config.snippets.snippets.map((s) => [s.id, JSON.stringify(s)]));
  const timers = new Map<string, ReturnType<typeof setTimeout>>();

  async function saveNow(s: Snippet) {
    clearTimeout(timers.get(s.id));
    timers.delete(s.id);
    if (triggerProblem(s, list)) return false;
    const json = JSON.stringify(s);
    const ok = await saveSnippet(s);
    if (ok) savedJson.set(s.id, json);
    return ok;
  }

  $effect(() => {
    const s = current;
    if (!s) return;
    const json = JSON.stringify(s);
    if (savedJson.get(s.id) === json || problem) return;
    clearTimeout(timers.get(s.id));
    timers.set(s.id, setTimeout(() => saveNow(s), 450));
  });

  onMount(() => () => {
    for (const s of list) if (timers.has(s.id)) saveNow(s);
    // drafts that never got a valid trigger only live here: drop empty ones, warn about the rest
    const drafts = list.filter((s) => !savedJson.has(s.id));
    for (const s of drafts) if (!s.trigger && !s.text) list.splice(list.indexOf(s), 1);
    const lost = drafts.filter((s) => s.trigger || s.text).length;
    if (lost) toast(t.unsavedLeft(lost), "danger");
  });

  async function setEnabled(s: Snippet, on: boolean) {
    s.enabled = on;
    if (!triggerProblem(s, list) && !(await saveNow(s))) {
      s.enabled = !on;
      savedJson.set(s.id, JSON.stringify(s));
    }
  }

  async function newSnippet() {
    // saved as soon as it gets a valid trigger
    const s: Snippet = { id: newId("n"), trigger: "", text: "", enabled: true };
    config.snippets.snippets.unshift(s);
    selectedId = s.id;
    query = "";
    confirmDelete = false;
    await tick();
    triggerInput?.focus();
  }

  async function remove() {
    if (!current) return;
    clearTimeout(confirmTimer);
    if (!confirmDelete) {
      confirmDelete = true;
      confirmTimer = setTimeout(() => (confirmDelete = false), 3000);
      return;
    }
    confirmDelete = false;
    const i = list.indexOf(current);
    const name = current.trigger || t.noTrigger;
    const id = current.id;
    clearTimeout(timers.get(id));
    timers.delete(id);
    if (!(await deleteSnippet(id))) return;
    savedJson.delete(id);
    selectedId = list[Math.min(i, list.length - 1)]?.id ?? "";
    toast(t.deleted(name), "info");
    await tick();
    (list.length ? triggerInput : newButton)?.focus();
  }

  let editor = $state<HTMLElement>();
  const oneColumn = window.matchMedia("(max-width: 860px)");

  async function select(id: string) {
    selectedId = id;
    clearTimeout(confirmTimer);
    confirmDelete = false;
    if (oneColumn.matches) {
      await tick();
      editor?.scrollIntoView({ block: "start" });
    }
  }

  // ---------- variables ----------
  async function insertVariable(v: Variable) {
    if (!current) return;
    const token = `{${v}}`;
    const el = textArea;
    const start = el?.selectionStart ?? current.text.length;
    const end = el?.selectionEnd ?? start;
    current.text = current.text.slice(0, start) + token + current.text.slice(end);
    await tick();
    el?.focus();
    el?.setSelectionRange(start + token.length, start + token.length);
  }

  // ---------- excluded apps ----------
  let newApp = $state("");

  async function addApp() {
    const name = newApp.trim();
    if (!name) return;
    if (await setExcludedApps([...config.snippets.excludedApps, name])) newApp = "";
  }

  async function removeApp(app: string, i: number) {
    if (!(await setExcludedApps(config.snippets.excludedApps.filter((a) => a !== app)))) return;
    await tick();
    const buttons = document.querySelectorAll<HTMLButtonElement>(".app .ib");
    (buttons[Math.min(i, buttons.length - 1)] ?? appInput)?.focus();
  }
</script>

<PageHeader title={t.name} description={t.description}>
  {#snippet actions()}
    <span class="switch">
      <span aria-hidden="true">{t.expansion}</span>
      <Toggle label={t.expansion} checked={config.snippets.enabled} onchange={(v) => setSnippetsEnabled(v)} />
    </span>
    <Button variant="primary" icon={Plus} onclick={newSnippet}>{t.newSnippet}</Button>
  {/snippet}
</PageHeader>

{#if !snippetsHook.ok}
  <p class="notice danger" role="alert"><CircleAlert size={16} strokeWidth={1.75} /> {t.hookRefused}</p>
{:else if !config.snippets.enabled}
  <p class="notice warn" role="status"><Info size={16} strokeWidth={1.75} /> {t.offNotice}</p>
{/if}

{#if list.length === 0}
  <div class="panel">
    <EmptyState icon={TextCursorInput} title={t.noSnippets} text={t.noSnippetsHelp}>
      <span class="row" bind:this={newButton}><Button icon={Plus} onclick={newSnippet}>{t.newSnippet}</Button></span>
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
        {#each filtered as s (s.id)}
          {@const bad = triggerProblem(s, list)}
          <li>
            <button class="mi" class:active={s.id === selectedId} aria-current={s.id === selectedId} onclick={() => select(s.id)}>
              <span class="grow">
                <span class="trig mono" class:off={!s.enabled || !config.snippets.enabled}>{s.trigger || t.noTrigger}</span>
                <span class="subtle prev">{preview(s.text) || t.emptyText}{s.enabled ? "" : ` · ${i18n.t.common.off}`}</span>
                {#if bad}<span class="bad-word">{t.notSavedShort}</span>{/if}
              </span>
              {#if bad}<span class="bad" title={bad}><CircleAlert size={16} strokeWidth={1.75} /></span>{/if}
            </button>
          </li>
        {:else}
          <li class="subtle pad">{t.noMatch(query)}</li>
        {/each}
      </ul>
    </aside>

    <section class="panel editor" bind:this={editor}>
      {#if !current}
        <EmptyState icon={TextCursorInput} title={t.select} text={t.selectHelp} />
      {:else}
        <div class="ed-head">
          <label class="field grow">
            <span class="olabel">{t.trigger}</span>
            <input
              class="trigger mono"
              class:invalid={!!problem && !blank}
              bind:this={triggerInput}
              bind:value={current.trigger}
              placeholder={t.triggerPlaceholder}
              aria-invalid={!!problem && !blank}
              aria-describedby="trigger-help"
              spellcheck="false"
              autocomplete="off"
            />
          </label>
          <span class="switch">
            <span aria-hidden="true">{t.enabled}</span>
            <Toggle label={t.enabled} checked={current.enabled} onchange={(v) => current && setEnabled(current, v)} />
          </span>
          <Button variant={confirmDelete ? "danger" : "subtle"} icon={Trash2} title={confirmDelete ? t.clickAgainToDelete : t.deleteSnippet} onclick={remove}>
            {#if confirmDelete}{t.deleteConfirm}{/if}
          </Button>
        </div>
        <div class="sr" aria-live="polite">{announced}</div>
        <div id="trigger-help" class="help">
          {#if blank}
            <span class="subtle">{t.typeTrigger}</span>
          {:else if problem}
            <span class="err"><CircleAlert size={14} strokeWidth={2} /> {t.notSaved(problem)}</span>
          {:else}
            <span class="subtle">{t.triggerHelp}</span>
            {#if startsWithWordChar(current.trigger)}<span class="hint"><Lightbulb size={14} strokeWidth={1.75} /> {t.triggerWordHint}</span>{/if}
          {/if}
        </div>

        <label class="field">
          <span class="olabel">{t.text}</span>
          <textarea
            class="text"
            bind:this={textArea}
            bind:value={current.text}
            placeholder={t.textPlaceholder}
            rows="8"
            aria-describedby="vars-help"
          ></textarea>
        </label>
        {#if !current.text && current.trigger}<p class="hint small">{t.emptyTextHelp}</p>{/if}

        <div class="vars" role="group" aria-labelledby="vars-label">
          <span class="subtle" id="vars-label">{t.insert}</span>
          {#each VARIABLES as v (v)}
            <button class="chip" title={t.insertVariable(t.variables[v], `{${v}}`)} onclick={() => insertVariable(v)}>
              {t.variables[v]} <span class="mono tok">{`{${v}}`}</span>
            </button>
          {/each}
        </div>
        <p class="subtle small" id="vars-help">{t.variablesHelp}</p>

        {#if current.text}
          {@const how = insertMethod(current.text)}
          <p class="method subtle">
            {#if how === "paste"}<Clipboard size={14} strokeWidth={1.75} /> {t.pasted}{:else}<Keyboard size={14} strokeWidth={1.75} /> {t.typed}{/if}
          </p>
        {/if}

        <p class="note subtle"><Info size={14} strokeWidth={1.75} /> {t.undoTip} {t.adminNote}</p>
      {/if}
    </section>
  </div>
{/if}

<div class="spacer"></div>

<Card title={t.excluded} description={t.excludedHelp}>
  {#if config.snippets.excludedApps.length}
    <ul class="apps">
      {#each config.snippets.excludedApps as app, i (app)}
        <li class="app">
          <span class="mono">{app}</span>
          <button class="ib" title={t.excludedRemove(app)} aria-label={t.excludedRemove(app)} onclick={() => removeApp(app, i)}><X size={14} /></button>
        </li>
      {/each}
    </ul>
  {:else}
    <p class="subtle small none">{t.excludedNone}</p>
  {/if}
  <form
    class="add-app"
    onsubmit={(e) => {
      e.preventDefault();
      addApp();
    }}
  >
    <label class="field grow">
      <span class="olabel">{t.excludedLabel}</span>
      <input class="app-input mono" bind:this={appInput} bind:value={newApp} placeholder={t.excludedPlaceholder} spellcheck="false" autocomplete="off" />
    </label>
    <button class="btn-add" type="submit" disabled={!newApp.trim()}><Plus size={16} strokeWidth={1.75} /> {t.excludedAdd}</button>
  </form>
</Card>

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
  .notice {
    display: flex;
    align-items: center;
    gap: var(--space-2);
    margin: 0 0 var(--space-4);
    padding: var(--space-3) var(--space-4);
    border-radius: var(--radius);
  }
  .warn {
    background: var(--warning-soft);
    color: var(--text);
  }
  .danger {
    background: var(--danger-soft);
    color: var(--text);
  }
  .danger :global(svg) {
    flex: none;
    color: var(--danger);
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
  .search:focus-within {
    background: var(--surface);
    border-bottom-color: var(--accent);
    box-shadow: inset 0 -1px 0 var(--accent);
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
  .mi:hover {
    background: var(--surface-hover);
  }
  .mi.active {
    background: var(--accent-soft);
  }
  .trig,
  .prev {
    display: block;
    overflow: hidden;
    white-space: nowrap;
    text-overflow: ellipsis;
  }
  .trig {
    font-weight: 600;
  }
  .trig.off {
    color: var(--text-3);
  }
  .bad,
  .err {
    color: var(--danger);
  }
  .bad {
    display: grid;
  }
  .editor {
    min-height: 420px;
    padding: var(--space-4) var(--space-5) var(--space-5);
  }
  .ed-head {
    display: flex;
    align-items: flex-end;
    gap: var(--space-3);
  }
  .field {
    display: block;
  }
  .olabel {
    display: block;
    margin-bottom: 6px;
    color: var(--text-2);
    font-size: 12px;
    font-weight: 600;
  }
  .trigger,
  .text,
  .app-input {
    width: 100%;
    border-radius: var(--radius-sm);
    border: 1px solid var(--border);
    border-bottom-color: var(--border-strong);
    background: var(--surface-2);
    color: var(--text);
    outline: 0;
    user-select: text;
  }
  .trigger {
    height: 36px;
    padding: 0 var(--space-3);
    font-size: 16px;
  }
  .trigger:focus,
  .text:focus,
  .app-input:focus {
    background: var(--surface);
    border-bottom-color: var(--accent);
    box-shadow: inset 0 -1px 0 var(--accent);
  }
  .trigger.invalid {
    border-color: var(--danger);
  }
  .trigger::placeholder,
  .text::placeholder,
  .app-input::placeholder {
    color: var(--text-3);
  }
  .help {
    display: flex;
    flex-direction: column;
    gap: 2px;
    min-height: 20px;
    margin: 6px 0 var(--space-4);
    font-size: 12px;
  }
  .err,
  .hint,
  .method,
  .note {
    display: flex;
    align-items: center;
    gap: 6px;
  }
  .hint {
    color: var(--warning);
  }
  .text {
    display: block;
    min-height: 140px;
    padding: var(--space-2) var(--space-3);
    font: inherit;
    line-height: 1.45;
    resize: vertical;
  }
  .switch {
    display: inline-flex;
    align-items: center;
    gap: var(--space-2);
    color: var(--text-2);
    font-weight: 500;
  }
  .ed-head .switch {
    height: 36px;
  }
  .bad-word {
    display: block;
    color: var(--danger);
    font-size: 12px;
    font-weight: 600;
  }
  .sr {
    position: absolute;
    width: 1px;
    height: 1px;
    overflow: hidden;
    clip: rect(0 0 0 0);
  }
  .hint.small {
    margin: var(--space-1) 0 0;
  }
  .vars {
    display: flex;
    flex-wrap: wrap;
    align-items: center;
    gap: var(--space-1);
    margin-top: var(--space-3);
  }
  .chip {
    display: inline-flex;
    align-items: center;
    gap: 6px;
    height: 28px;
    padding: 0 var(--space-2);
    border: 1px solid var(--border);
    border-radius: var(--radius-sm);
    background: var(--surface);
    color: var(--text);
  }
  .chip:hover {
    background: var(--surface-hover);
  }
  .tok {
    color: var(--text-3);
    font-size: 12px;
  }
  .small {
    font-size: 12px;
  }
  .vars + .small {
    margin: var(--space-2) 0 0;
  }
  .method {
    margin: var(--space-3) 0 0;
  }
  .note {
    margin: var(--space-3) 0 0;
  }
  .spacer {
    height: var(--space-4);
  }
  .apps {
    display: flex;
    flex-wrap: wrap;
    gap: var(--space-2);
    margin-bottom: var(--space-3);
  }
  .app {
    display: inline-flex;
    align-items: center;
    gap: var(--space-1);
    height: 28px;
    padding: 0 var(--space-1) 0 var(--space-3);
    border-radius: var(--radius-sm);
    background: var(--surface-active);
  }
  .none {
    margin: 0 0 var(--space-3);
  }
  .ib {
    display: grid;
    place-items: center;
    width: 24px;
    height: 24px;
    border: 0;
    border-radius: var(--radius-sm);
    background: transparent;
    color: var(--text-2);
  }
  .ib:hover {
    background: var(--surface-hover);
    color: var(--text);
  }
  .add-app {
    display: flex;
    align-items: flex-end;
    gap: var(--space-2);
    max-width: 420px;
  }
  .app-input {
    height: 32px;
    padding: 0 var(--space-2);
  }
  .btn-add {
    display: inline-flex;
    align-items: center;
    gap: var(--space-2);
    flex: none;
    height: 32px;
    padding: 0 var(--space-3);
    border-radius: var(--radius-sm);
    border: 1px solid var(--border);
    background: var(--surface);
    color: var(--text);
    font-weight: 500;
  }
  .btn-add:hover:not(:disabled) {
    background: var(--surface-hover);
  }
  .btn-add:disabled {
    opacity: 0.45;
    cursor: default;
  }
  @media (max-width: 860px) {
    .layout {
      grid-template-columns: 1fr;
    }
    .list ul {
      max-height: 240px;
      overflow-y: auto;
    }
  }
</style>
