<script lang="ts">
  import type { Snippet } from "svelte";

  let {
    tone = "neutral",
    dot = false,
    children,
  }: { tone?: "neutral" | "success" | "danger" | "warning" | "accent"; dot?: boolean; children: Snippet } = $props();
</script>

<span class="badge {tone}">
  {#if dot}<span class="dot"></span>{/if}
  {@render children()}
</span>

<style>
  .badge {
    display: inline-flex;
    align-items: center;
    gap: 6px;
    height: 22px;
    padding: 0 8px;
    border-radius: 11px;
    font-size: 12px;
    font-weight: 600;
    white-space: nowrap;
  }
  .dot {
    width: 6px;
    height: 6px;
    border-radius: 50%;
    background: currentColor;
  }
  .neutral {
    background: var(--surface-active);
    color: var(--text-2);
  }
  .success {
    background: var(--success-soft);
    color: var(--success);
  }
  .danger {
    background: var(--danger-soft);
    color: var(--danger);
  }
  .warning {
    background: var(--warning-soft);
    color: var(--warning);
  }
  .accent {
    background: var(--accent-soft);
    color: var(--accent);
  }
</style>
