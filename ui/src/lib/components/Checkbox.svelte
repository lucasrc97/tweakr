<script lang="ts">
  import { Check } from "@lucide/svelte";

  let {
    checked = $bindable(false),
    label,
    disabled = false,
    onchange,
  }: { checked?: boolean; label: string; disabled?: boolean; onchange?: (v: boolean) => void } = $props();
</script>

<button
  role="checkbox"
  aria-checked={checked}
  aria-label={label}
  title={label}
  class="cb"
  class:on={checked}
  {disabled}
  onclick={() => {
    checked = !checked;
    onchange?.(checked);
  }}
>
  {#if checked}<Check size={14} strokeWidth={3} />{/if}
</button>

<style>
  .cb {
    display: grid;
    place-items: center;
    flex: none;
    width: 20px;
    height: 20px;
    padding: 0;
    border-radius: var(--radius-sm);
    border: 1px solid var(--text-3);
    background: var(--surface-2);
    color: var(--accent-text);
    transition: background var(--dur) var(--ease);
  }
  .cb:hover:not(:disabled) {
    background: var(--surface-active);
  }
  .on,
  .on:hover:not(:disabled) {
    background: var(--accent);
    border-color: var(--accent);
  }
  .cb:disabled {
    opacity: 0.4;
    cursor: default;
  }
</style>
