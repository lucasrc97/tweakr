<script lang="ts">
  import type { Component, Snippet } from "svelte";

  let {
    variant = "secondary",
    icon,
    disabled = false,
    title,
    onclick,
    children,
  }: {
    variant?: "primary" | "secondary" | "subtle" | "danger";
    icon?: Component<any>;
    disabled?: boolean;
    title?: string;
    onclick?: (e: MouseEvent) => void;
    children?: Snippet;
  } = $props();
</script>

<button class="btn {variant}" class:icon-only={!children} {disabled} {title} aria-label={children ? undefined : title} {onclick}>
  {#if icon}{@const Icon = icon}<Icon size={16} strokeWidth={1.75} />{/if}
  {#if children}<span>{@render children()}</span>{/if}
</button>

<style>
  .btn {
    display: inline-flex;
    align-items: center;
    justify-content: center;
    gap: var(--space-2);
    height: 32px;
    padding: 0 var(--space-3);
    border-radius: var(--radius-sm);
    border: 1px solid var(--border);
    background: var(--surface);
    font-weight: 500;
    white-space: nowrap;
    transition: background var(--dur) var(--ease), border-color var(--dur) var(--ease), transform 80ms;
  }
  .btn:hover:not(:disabled) {
    background: var(--surface-hover);
  }
  .btn:active:not(:disabled) {
    background: var(--surface-active);
    transform: scale(0.98);
  }
  .btn:disabled {
    opacity: 0.45;
    cursor: default;
  }
  .icon-only {
    width: 32px;
    padding: 0;
  }
  .primary {
    background: var(--accent);
    border-color: transparent;
    color: var(--accent-text);
  }
  .primary:hover:not(:disabled) {
    background: var(--accent-hover);
  }
  .primary:active:not(:disabled) {
    background: var(--accent);
  }
  .subtle {
    background: transparent;
    border-color: transparent;
  }
  .danger {
    background: var(--danger);
    border-color: transparent;
    color: var(--surface);
  }
  .danger:hover:not(:disabled) {
    background: var(--danger);
    filter: brightness(1.1);
  }
</style>
