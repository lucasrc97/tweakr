<script lang="ts">
  import type { Snippet } from "svelte";

  let {
    title,
    description,
    actions,
    children,
    padded = true,
  }: { title?: string; description?: string; actions?: Snippet; children: Snippet; padded?: boolean } = $props();
</script>

<section class="card">
  {#if title || actions}
    <header>
      <div class="grow">
        {#if title}<h3>{title}</h3>{/if}
        {#if description}<p class="muted">{description}</p>{/if}
      </div>
      {#if actions}<div class="row">{@render actions()}</div>{/if}
    </header>
  {/if}
  <div class:body={padded}>{@render children()}</div>
</section>

<style>
  .card {
    background: var(--surface);
    border: 1px solid var(--border);
    border-radius: var(--radius);
    box-shadow: var(--shadow);
  }
  header {
    display: flex;
    align-items: center;
    gap: var(--space-3);
    padding: var(--space-4) var(--space-4) 0;
  }
  h3 {
    font-size: 15px;
  }
  p {
    margin: 2px 0 0;
    font-size: 13px;
  }
  .body {
    padding: var(--space-4);
  }
</style>
