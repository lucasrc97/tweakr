<script lang="ts">
  let {
    items,
    value = $bindable(),
  }: { items: { id: string; label: string; count?: number }[]; value: string } = $props();
</script>

<div class="tabs" role="tablist">
  {#each items as t (t.id)}
    <button role="tab" aria-selected={value === t.id} class:active={value === t.id} onclick={() => (value = t.id)}>
      {t.label}
      {#if t.count !== undefined}<span class="count">{t.count}</span>{/if}
    </button>
  {/each}
</div>

<style>
  .tabs {
    display: flex;
    gap: var(--space-1);
    border-bottom: 1px solid var(--border);
  }
  button {
    position: relative;
    display: flex;
    align-items: center;
    gap: 6px;
    padding: var(--space-2) var(--space-3) 10px;
    border: 0;
    background: none;
    color: var(--text-2);
    font-weight: 500;
    border-radius: var(--radius-sm) var(--radius-sm) 0 0;
    transition: color var(--dur) var(--ease);
  }
  button:hover {
    color: var(--text);
  }
  button::after {
    content: "";
    position: absolute;
    left: 50%;
    right: 50%;
    bottom: -1px;
    height: 3px;
    border-radius: 3px;
    background: var(--accent);
    transition: left var(--dur) var(--ease), right var(--dur) var(--ease);
  }
  .active {
    color: var(--text);
  }
  .active::after {
    left: var(--space-3);
    right: var(--space-3);
  }
  .count {
    min-width: 18px;
    padding: 0 5px;
    border-radius: 9px;
    background: var(--surface-active);
    font-size: 11px;
    line-height: 18px;
    text-align: center;
  }
</style>
