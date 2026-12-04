<script lang="ts">
  import type { Component, Snippet } from "svelte";

  let {
    icon,
    title,
    text,
    children,
  }: { icon: Component<any>; title: string; text?: string; children?: Snippet } = $props();
  const Icon = $derived(icon);
</script>

<div class="empty">
  <span class="ico"><Icon size={28} strokeWidth={1.5} /></span>
  <h3>{title}</h3>
  {#if text}<p class="muted">{text}</p>{/if}
  {#if children}<div class="row">{@render children()}</div>{/if}
</div>

<style>
  .empty {
    display: flex;
    flex-direction: column;
    align-items: center;
    justify-content: center;
    gap: var(--space-2);
    padding: var(--space-6) var(--space-4);
    text-align: center;
  }
  .ico {
    display: grid;
    place-items: center;
    width: 56px;
    height: 56px;
    margin-bottom: var(--space-2);
    border-radius: 50%;
    background: var(--accent-soft);
    color: var(--accent);
  }
  h3 {
    font-size: 16px;
  }
  p {
    max-width: 340px;
    margin: 0 0 var(--space-2);
  }
</style>
