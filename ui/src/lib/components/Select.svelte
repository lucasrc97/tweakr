<script lang="ts">
  // Native select with the app's look; the label is announced, not shown.
  let {
    value,
    label,
    items,
    onchange,
  }: {
    value: string;
    label: string;
    items: { id: string; label: string; lang?: string }[];
    onchange: (v: string) => void;
  } = $props();
</script>

<select class="select" aria-label={label} lang={items.find((i) => i.id === value)?.lang} {value} onchange={(e) => onchange(e.currentTarget.value)}>
  {#each items as it (it.id)}<option value={it.id} lang={it.lang}>{it.label}</option>{/each}
</select>

<style>
  .select {
    height: 32px;
    min-width: 168px;
    padding: 0 var(--space-2);
    border: 1px solid var(--border-strong);
    border-radius: var(--radius-sm);
    background: var(--surface);
    color: var(--text);
    font: inherit;
  }
  .select:hover {
    background: var(--surface-hover);
  }
</style>
