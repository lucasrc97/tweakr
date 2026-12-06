<script lang="ts">
  let {
    items,
    value = $bindable(),
    label,
    onchange,
  }: {
    items: { id: string; label: string }[];
    value: string;
    label: string;
    onchange?: (v: string) => void;
  } = $props();
</script>

<div class="seg" role="radiogroup" aria-label={label}>
  {#each items as it (it.id)}
    <button
      role="radio"
      aria-checked={value === it.id}
      class:active={value === it.id}
      onclick={() => {
        value = it.id;
        onchange?.(it.id);
      }}>{it.label}</button
    >
  {/each}
</div>

<style>
  .seg {
    display: inline-flex;
    padding: 2px;
    gap: 2px;
    border-radius: var(--radius-sm);
    background: var(--surface-active);
  }
  button {
    height: 28px;
    padding: 0 var(--space-3);
    border: 0;
    border-radius: 3px;
    background: transparent;
    color: var(--text-2);
    font-weight: 500;
    white-space: nowrap;
    transition: background var(--dur) var(--ease), color var(--dur) var(--ease);
  }
  button:hover {
    color: var(--text);
  }
  .active {
    background: var(--surface);
    color: var(--text);
    box-shadow: var(--shadow);
  }
</style>
