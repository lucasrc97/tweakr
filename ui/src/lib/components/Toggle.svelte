<script lang="ts">
  let {
    checked = $bindable(false),
    label,
    disabled = false,
    onchange,
  }: { checked?: boolean; label: string; disabled?: boolean; onchange?: (v: boolean) => void } = $props();

  function flip() {
    checked = !checked;
    onchange?.(checked);
  }
</script>

<button role="switch" aria-checked={checked} aria-label={label} title={label} class="toggle" class:on={checked} {disabled} onclick={flip}>
  <span class="knob"></span>
</button>

<style>
  .toggle {
    position: relative;
    flex: none;
    width: 40px;
    height: 20px;
    padding: 0;
    border-radius: 10px;
    border: 1px solid var(--text-2);
    background: transparent;
    transition: background var(--dur) var(--ease), border-color var(--dur) var(--ease);
  }
  .knob {
    position: absolute;
    top: 3px;
    left: 3px;
    width: 12px;
    height: 12px;
    border-radius: 50%;
    background: var(--text-2);
    transition: transform var(--dur) var(--ease), background var(--dur) var(--ease);
  }
  .toggle:hover .knob {
    transform: scale(1.15);
  }
  .on {
    background: var(--accent);
    border-color: var(--accent);
  }
  .on .knob {
    background: var(--accent-text);
    transform: translateX(20px);
  }
  .on:hover .knob {
    transform: translateX(20px) scale(1.15);
  }
  .toggle:disabled {
    opacity: 0.4;
    cursor: default;
  }
</style>
