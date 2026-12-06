<script lang="ts">
  import { Plus } from "@lucide/svelte";
  import Keycaps from "../../components/Keycaps.svelte";
  import { config, go, player } from "../../state.svelte";
  import { i18n } from "../../i18n/index.svelte";

  const top = $derived(config.macros.filter((m) => m.enabled).slice(0, 3));
</script>

{#if top.length}
  <ul>
    {#each top as m (m.id)}
      <li>
        <span class="grow name">{m.name}</span>
        {#if player.playing === m.id}<span class="playing">{i18n.t.common.playing}</span>{/if}
        {#if m.hotkey}<Keycaps keys={m.hotkey} small />{/if}
      </li>
    {/each}
  </ul>
{:else}
  <p class="subtle">{config.macros.length ? i18n.t.macro.noEnabledMacros : i18n.t.macro.noMacrosShort}</p>
{/if}
<button class="link" onclick={() => go("macro")}><Plus size={14} strokeWidth={2.25} /> {top.length ? i18n.t.macro.manage : i18n.t.macro.create}</button>

<style>
  ul {
    list-style: none;
    margin: 0 0 var(--space-3);
    padding: 0;
  }
  li {
    display: flex;
    align-items: center;
    gap: var(--space-2);
    padding: 6px 0;
    border-bottom: 1px solid var(--border);
  }
  .name {
    overflow: hidden;
    white-space: nowrap;
    text-overflow: ellipsis;
  }
  .playing {
    color: var(--success);
    font-size: 12px;
    font-weight: 600;
  }
  p {
    margin: 0 0 var(--space-3);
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
