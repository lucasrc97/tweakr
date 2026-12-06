<script lang="ts">
  import { onMount } from "svelte";
  import { CircleAlert } from "@lucide/svelte";
  import Sidebar from "./lib/components/Sidebar.svelte";
  import Toasts from "./lib/components/Toasts.svelte";
  import Home from "./lib/pages/Home.svelte";
  import Settings from "./lib/pages/Settings.svelte";
  import { featureById } from "./lib/features/registry";
  import { app, nav, init, refreshAudio } from "./lib/state.svelte";
  import { i18n } from "./lib/i18n/index.svelte";

  onMount(() => {
    init().then(refreshAudio);
  });

  // Audio state refreshes by itself while a page that shows it is open.
  $effect(() => {
    if (!app.ready || !["home", "audio"].includes(nav.route)) return;
    const tick = () => document.visibilityState === "visible" && refreshAudio();
    tick();
    const t = setInterval(tick, 1500);
    window.addEventListener("focus", tick);
    return () => {
      clearInterval(t);
      window.removeEventListener("focus", tick);
    };
  });

  const Page = $derived(
    nav.route === "home" ? Home : nav.route === "settings" ? Settings : (featureById(nav.route)?.page ?? Home),
  );
</script>

<div class="shell">
  <Sidebar />
  <main>
    {#if app.error}
      <div class="fatal">
        <CircleAlert size={32} strokeWidth={1.5} />
        <h2>{i18n.t.app.startError}</h2>
        <p class="muted">{app.error}</p>
      </div>
    {:else if app.ready}
      {#key nav.route}
        <div class="page">
          <Page />
        </div>
      {/key}
    {/if}
  </main>
</div>
<Toasts />

<style>
  .shell {
    display: flex;
    height: 100%;
  }
  main {
    flex: 1;
    min-width: 0;
    overflow-y: auto;
  }
  .page {
    max-width: 1040px;
    margin: 0 auto;
    padding: var(--space-6) var(--space-6) 48px;
    animation: enter 240ms var(--ease);
  }
  .fatal {
    display: flex;
    flex-direction: column;
    align-items: center;
    gap: var(--space-2);
    margin-top: 20vh;
    color: var(--danger);
    text-align: center;
  }
  .fatal h2 {
    color: var(--text);
    font-size: 18px;
  }
  @keyframes enter {
    from {
      opacity: 0;
      transform: translateY(6px);
    }
  }
</style>
