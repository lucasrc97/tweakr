<script lang="ts">
  import type { Component, Snippet } from "svelte";

  let {
    icon,
    title,
    description,
    children,
  }: { icon?: Component<any>; title: string; description?: string; children?: Snippet } = $props();
</script>

<div class="setting">
  {#if icon}{@const Icon = icon}<span class="ico"><Icon size={20} strokeWidth={1.5} /></span>{/if}
  <div class="grow">
    <div class="title">{title}</div>
    {#if description}<div class="subtle">{description}</div>{/if}
  </div>
  {#if children}<div class="control">{@render children()}</div>{/if}
</div>

<style>
  .setting {
    display: flex;
    align-items: center;
    gap: var(--space-4);
    min-height: 64px;
    padding: var(--space-3) var(--space-4);
    background: var(--surface);
    border: 1px solid var(--border);
    border-radius: var(--radius);
  }
  .setting + :global(.setting) {
    margin-top: 2px;
  }
  .ico {
    display: grid;
    color: var(--text-2);
  }
  .title {
    font-weight: 500;
  }
  .control {
    display: flex;
    align-items: center;
    gap: var(--space-3);
  }
</style>
