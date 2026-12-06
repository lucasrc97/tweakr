<script lang="ts">
  import { ArrowRight, Command } from "@lucide/svelte";
  import PageHeader from "../components/PageHeader.svelte";
  import Card from "../components/Card.svelte";
  import HotkeyInput from "../components/HotkeyInput.svelte";
  import { features } from "../features/registry";
  import { HOTKEYS, config, go, setHotkey, saveMacro, toast } from "../state.svelte";
  import { i18n } from "../i18n/index.svelte";
  import type { Macro } from "../types";

  const t = $derived(i18n.t.home);
  const hour = new Date().getHours();
  const greeting = $derived(hour < 12 ? t.morning : hour < 18 ? t.afternoon : t.evening);

  const saved = (v: string) => toast(v ? i18n.t.common.hotkeySet(v) : i18n.t.common.hotkeyRemoved, "success");
  const enabledMacros = $derived(config.macros.filter((m) => m.enabled));

  async function setMacroKey(m: Macro, keys: string) {
    const old = m.hotkey;
    m.hotkey = keys;
    if (await saveMacro(m)) saved(keys);
    else m.hotkey = old;
  }
</script>

<PageHeader title={greeting} description={t.description} />

<div class="grid">
  {#each features as f (f.id)}
    {@const Icon = f.icon}
    <section class="feature">
      <header>
        <span class="ico"><Icon size={20} strokeWidth={1.75} /></span>
        <div class="grow">
          <h3>{f.name}</h3>
          <p class="subtle">{f.description}</p>
        </div>
        <button class="open" onclick={() => go(f.id)} aria-label={t.open(f.name)} title={t.open(f.name)}>
          <ArrowRight size={18} strokeWidth={1.75} />
        </button>
      </header>
      {#if f.summary}
        {@const Summary = f.summary}
        <div class="summary"><Summary /></div>
      {/if}
    </section>
  {/each}
</div>

<div class="spacer"></div>

<Card title={i18n.t.common.hotkeys} description={t.hotkeysHelp}>
  {#snippet actions()}<Command size={18} strokeWidth={1.5} class="muted" />{/snippet}
  <ul class="hk">
    {#each HOTKEYS as h (h.id)}
      {@const label = i18n.t.hotkeys[h.id].label}
      <li>
        <span class="grow">{label}</span>
        <span class="subtle from">{i18n.t.hotkeyGroups[h.group]}</span>
        <HotkeyInput {label} ownerId={h.id} value={config.hotkeys[h.id] ?? ""} onchange={async (v) => (await setHotkey(h.id, v)) && saved(v)} />
      </li>
    {/each}
    {#each enabledMacros as m (m.id)}
      <li>
        <span class="grow name">{m.name}</span>
        <span class="subtle from">{i18n.t.common.macro}</span>
        <HotkeyInput label={t.hotkeyFor(m.name)} ownerId={m.id} value={m.hotkey} onchange={(v) => setMacroKey(m, v)} />
      </li>
    {/each}
  </ul>
</Card>

<style>
  .grid {
    display: grid;
    grid-template-columns: repeat(auto-fill, minmax(300px, 1fr));
    gap: var(--space-4);
  }
  .feature {
    display: flex;
    flex-direction: column;
    background: var(--surface);
    border: 1px solid var(--border);
    border-radius: var(--radius-lg);
    box-shadow: var(--shadow);
    overflow: hidden;
  }
  header {
    display: flex;
    align-items: flex-start;
    gap: var(--space-3);
    padding: var(--space-4);
  }
  .ico {
    display: grid;
    place-items: center;
    flex: none;
    width: 40px;
    height: 40px;
    border-radius: var(--radius);
    background: var(--accent-soft);
    color: var(--accent);
  }
  h3 {
    font-size: 16px;
  }
  .subtle {
    margin: 2px 0 0;
  }
  .open {
    display: grid;
    place-items: center;
    width: 32px;
    height: 32px;
    border: 0;
    border-radius: 50%;
    background: transparent;
    color: var(--text-2);
    transition: background var(--dur) var(--ease), transform var(--dur) var(--ease);
  }
  .open:hover {
    background: var(--surface-hover);
    color: var(--accent);
    transform: translateX(2px);
  }
  .summary {
    flex: 1;
    padding: 0 var(--space-4) var(--space-4);
  }
  .spacer {
    height: var(--space-5);
  }
  .hk {
    list-style: none;
    margin: 0;
    padding: 0;
  }
  .hk li {
    display: flex;
    align-items: center;
    gap: var(--space-3);
    padding: var(--space-2) 0;
    border-bottom: 1px solid var(--border);
  }
  .hk li:last-child {
    border-bottom: 0;
  }
  .name {
    overflow: hidden;
    white-space: nowrap;
    text-overflow: ellipsis;
  }
  .from {
    flex: none;
    width: 56px;
    margin: 0;
  }
</style>
