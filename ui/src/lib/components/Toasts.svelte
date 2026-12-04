<script lang="ts">
  import { CircleCheck, CircleAlert, Info } from "@lucide/svelte";
  import { toasts } from "../state.svelte";

  const icons = { success: CircleCheck, danger: CircleAlert, info: Info };
</script>

<div class="toasts" aria-live="polite">
  {#each toasts as t (t.id)}
    {@const Icon = icons[t.tone]}
    <div class="toast {t.tone}">
      <Icon size={18} strokeWidth={1.75} />
      <span>{t.text}</span>
    </div>
  {/each}
</div>

<style>
  .toasts {
    position: fixed;
    right: var(--space-5);
    bottom: var(--space-5);
    display: flex;
    flex-direction: column;
    gap: var(--space-2);
    z-index: 100;
    pointer-events: none;
  }
  .toast {
    display: flex;
    align-items: center;
    gap: var(--space-3);
    min-width: 240px;
    padding: var(--space-3) var(--space-4);
    border-radius: var(--radius);
    border: 1px solid var(--border);
    background: var(--surface);
    box-shadow: var(--shadow-pop);
    animation: in 220ms var(--ease);
  }
  .success :global(svg) {
    color: var(--success);
  }
  .danger :global(svg) {
    color: var(--danger);
  }
  .info :global(svg) {
    color: var(--accent);
  }
  @keyframes in {
    from {
      opacity: 0;
      transform: translateY(8px);
    }
  }
</style>
