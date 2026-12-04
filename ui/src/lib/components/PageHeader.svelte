<script lang="ts">
  import type { Snippet } from "svelte";

  let { title, description, actions }: { title: string; description?: string; actions?: Snippet } = $props();
</script>

<header class="ph">
  <div class="grow">
    <h1>{title}</h1>
    {#if description}<p class="muted">{description}</p>{/if}
  </div>
  {#if actions}<div class="row">{@render actions()}</div>{/if}
</header>

<style>
  .ph {
    display: flex;
    align-items: flex-end;
    gap: var(--space-4);
    margin-bottom: var(--space-5);
  }
  h1 {
    font-size: 28px;
    line-height: 1.2;
  }
  p {
    margin: var(--space-1) 0 0;
  }
</style>
