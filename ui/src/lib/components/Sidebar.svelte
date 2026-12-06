<script lang="ts">
  import { House, Settings, PanelLeftClose, PanelLeftOpen } from "@lucide/svelte";
  import { features } from "../features/registry";
  import { nav, go } from "../state.svelte";
  import { i18n } from "../i18n/index.svelte";

  const t = $derived(i18n.t.app);
</script>

{#snippet item(id: string, label: string, Icon: any)}
  <button class="item" class:active={nav.route === id} aria-current={nav.route === id ? "page" : undefined} title={nav.collapsed ? label : undefined} onclick={() => go(id)}>
    <Icon size={18} strokeWidth={1.75} />
    <span class="label">{label}</span>
  </button>
{/snippet}

<nav class="sidebar" class:collapsed={nav.collapsed} aria-label={t.mainNav}>
  <div class="brand">
    <span class="logo" aria-hidden="true">T</span>
    <span class="label name">Tweakr</span>
    <button class="collapse" title={nav.collapsed ? t.expandMenu : t.collapseMenu} aria-label={nav.collapsed ? t.expandMenu : t.collapseMenu} onclick={() => (nav.collapsed = !nav.collapsed)}>
      {#if nav.collapsed}<PanelLeftOpen size={18} strokeWidth={1.75} />{:else}<PanelLeftClose size={18} strokeWidth={1.75} />{/if}
    </button>
  </div>

  <div class="list">
    {@render item("home", t.home, House)}
    <div class="section label">{t.features}</div>
    {#each features as f (f.id)}
      {@render item(f.id, f.name, f.icon)}
    {/each}
  </div>

  <div class="footer">
    {@render item("settings", t.settings, Settings)}
  </div>
</nav>

<style>
  .sidebar {
    display: flex;
    flex-direction: column;
    width: var(--sidebar-w);
    flex: none;
    padding: var(--space-3) var(--space-2);
    background: var(--bg-sidebar);
    border-right: 1px solid var(--border);
    transition: width 200ms var(--ease);
    overflow: hidden;
  }
  .collapsed {
    width: var(--sidebar-w-collapsed);
  }
  .brand {
    display: flex;
    align-items: center;
    gap: var(--space-3);
    height: 40px;
    padding: 0 var(--space-2);
    margin-bottom: var(--space-3);
  }
  .logo {
    display: grid;
    place-items: center;
    flex: none;
    width: 28px;
    height: 28px;
    border-radius: var(--radius);
    background: linear-gradient(135deg, var(--accent), color-mix(in srgb, var(--accent) 55%, #8b5cf6));
    color: var(--accent-text);
    font-family: var(--font-display);
    font-weight: 800;
  }
  .name {
    flex: 1;
    font-family: var(--font-display);
    font-size: 16px;
    font-weight: 600;
  }
  .collapse {
    display: grid;
    place-items: center;
    width: 32px;
    height: 32px;
    border: 0;
    border-radius: var(--radius-sm);
    background: transparent;
    color: var(--text-2);
  }
  .collapse:hover {
    background: var(--surface-hover);
  }
  .collapsed .brand {
    flex-direction: column;
    height: auto;
    gap: var(--space-2);
  }
  .list {
    flex: 1;
    display: flex;
    flex-direction: column;
    gap: 2px;
  }
  .section {
    padding: var(--space-4) var(--space-3) var(--space-1);
    color: var(--text-3);
    font-size: 12px;
    font-weight: 600;
  }
  .item {
    position: relative;
    display: flex;
    align-items: center;
    gap: var(--space-3);
    height: 38px;
    padding: 0 14px;
    border: 0;
    border-radius: var(--radius-sm);
    background: transparent;
    color: var(--text);
    text-align: left;
    white-space: nowrap;
    transition: background var(--dur) var(--ease);
  }
  .item:hover {
    background: var(--surface-hover);
  }
  .item.active {
    background: var(--surface-active);
  }
  .item.active::before {
    content: "";
    position: absolute;
    left: 0;
    top: 10px;
    bottom: 10px;
    width: 3px;
    border-radius: 3px;
    background: var(--accent);
    animation: grow 200ms var(--ease);
  }
  @keyframes grow {
    from {
      transform: scaleY(0);
    }
  }
  .footer {
    display: flex;
    flex-direction: column;
    gap: 2px;
    padding-top: var(--space-2);
    border-top: 1px solid var(--border);
  }
  .label {
    transition: opacity var(--dur) var(--ease);
  }
  .collapsed .label {
    opacity: 0;
    pointer-events: none;
  }
  .collapsed .section {
    height: 0;
    padding: var(--space-2) 0;
  }
</style>
