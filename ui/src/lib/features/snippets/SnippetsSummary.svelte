<script lang="ts">
  import { CircleAlert, Plus } from "@lucide/svelte";
  import { config, go, snippetsHook } from "../../state.svelte";
  import { i18n } from "../../i18n/index.svelte";
  import { preview, triggerProblem } from "./rules";

  const t = $derived(i18n.t.snippets);
  // only snippets that are saved and working
  const on = $derived(config.snippets.snippets.filter((s) => s.enabled && !triggerProblem(s, config.snippets.snippets)));
  const top = $derived(on.slice(0, 3));
</script>

{#if !snippetsHook.ok}
  <p class="err"><CircleAlert size={14} strokeWidth={2} /> {t.hookRefusedShort}</p>
{:else if !config.snippets.enabled && config.snippets.snippets.length}
  <p class="subtle">{t.expansionOff}</p>
{:else if top.length}
  <ul>
    {#each top as s (s.id)}
      <li>
        <span class="mono trig">{s.trigger}</span>
        <span class="grow subtle prev">{preview(s.text)}</span>
      </li>
    {/each}
  </ul>
  {#if on.length > top.length}<p class="subtle">{t.count(on.length)}</p>{/if}
{:else}
  <p class="subtle">{config.snippets.snippets.length ? t.noEnabledSnippets : t.noSnippetsShort}</p>
{/if}
<button class="link" onclick={() => go("snippets")}><Plus size={14} strokeWidth={2.25} /> {config.snippets.snippets.length ? t.manage : t.create}</button>

<style>
  ul {
    list-style: none;
    margin: 0 0 var(--space-3);
    padding: 0;
  }
  li {
    display: flex;
    align-items: center;
    gap: var(--space-3);
    padding: 6px 0;
    border-bottom: 1px solid var(--border);
  }
  .trig {
    flex: none;
    max-width: 45%;
    font-weight: 600;
  }
  .trig,
  .prev {
    overflow: hidden;
    white-space: nowrap;
    text-overflow: ellipsis;
  }
  p {
    margin: 0 0 var(--space-3);
  }
  .err {
    display: flex;
    align-items: center;
    gap: 6px;
    color: var(--danger);
  }
  .link {
    display: inline-flex;
    align-items: center;
    gap: 6px;
    padding: 0;
    border: 0;
    background: none;
    color: var(--accent);
    font-weight: 600;
  }
  .link:hover {
    text-decoration: underline;
  }
</style>
