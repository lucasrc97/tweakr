<script lang="ts">
  let { keys, small = false }: { keys: string | string[]; small?: boolean } = $props();

  const pretty: Record<string, string> = {
    Up: "↑", Down: "↓", Left: "←", Right: "→", Semicolon: ";", Equal: "=", Comma: ",", Minus: "-", Period: ".",
    Slash: "/", Backquote: "`", BracketLeft: "[", BracketRight: "]", Backslash: "\\", Quote: "'", Escape: "Esc",
    Delete: "Del", Insert: "Ins", PageUp: "PgUp", PageDown: "PgDn", Backspace: "⌫", Mouse4: "Mouse 4", Mouse5: "Mouse 5",
  };
  const parts = $derived((Array.isArray(keys) ? keys : keys ? keys.split("+") : []).map((k) => pretty[k] ?? k));
</script>

<span class="caps" class:small>
  {#each parts as k, i (i)}<kbd>{k}</kbd>{/each}
</span>

<style>
  .caps {
    display: inline-flex;
    gap: 3px;
  }
  kbd {
    min-width: 24px;
    padding: 2px 7px;
    border-radius: var(--radius-sm);
    border: 1px solid var(--border-strong);
    border-bottom-width: 2px;
    background: var(--surface-2);
    font-family: var(--font);
    font-size: 12px;
    font-weight: 600;
    text-align: center;
  }
  .small kbd {
    min-width: 20px;
    padding: 0 5px;
    font-size: 11px;
  }
</style>
