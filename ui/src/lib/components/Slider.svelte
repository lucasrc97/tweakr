<script lang="ts">
  let {
    value = $bindable(0),
    min = 0,
    max = 100,
    step = 1,
    label,
    disabled = false,
    oninput,
  }: {
    value?: number;
    min?: number;
    max?: number;
    step?: number;
    label: string;
    disabled?: boolean;
    oninput?: (v: number) => void;
  } = $props();

  const fill = $derived(((value - min) / (max - min)) * 100);
</script>

<input
  type="range"
  class="slider"
  aria-label={label}
  {min}
  {max}
  {step}
  {disabled}
  bind:value
  oninput={() => oninput?.(value)}
  style="--fill: {fill}%"
/>

<style>
  .slider {
    -webkit-appearance: none;
    appearance: none;
    width: 100%;
    height: 20px;
    background: transparent;
    cursor: pointer;
  }
  .slider::-webkit-slider-runnable-track {
    height: 4px;
    border-radius: 2px;
    background: linear-gradient(to right, var(--accent) var(--fill), var(--border-strong) var(--fill));
  }
  .slider::-webkit-slider-thumb {
    -webkit-appearance: none;
    width: 20px;
    height: 20px;
    margin-top: -8px;
    border-radius: 50%;
    background: var(--surface);
    border: 1px solid var(--border-strong);
    box-shadow: inset 0 0 0 4px var(--surface), inset 0 0 0 10px var(--accent);
    transition: box-shadow var(--dur) var(--ease);
  }
  .slider:hover::-webkit-slider-thumb {
    box-shadow: inset 0 0 0 3px var(--surface), inset 0 0 0 10px var(--accent);
  }
  .slider:active::-webkit-slider-thumb {
    box-shadow: inset 0 0 0 5px var(--surface), inset 0 0 0 10px var(--accent);
  }
  .slider:disabled {
    opacity: 0.4;
    cursor: default;
  }
  /* Firefox (browser preview only) */
  .slider::-moz-range-track {
    height: 4px;
    border-radius: 2px;
    background: var(--border-strong);
  }
  .slider::-moz-range-progress {
    height: 4px;
    border-radius: 2px;
    background: var(--accent);
  }
  .slider::-moz-range-thumb {
    width: 18px;
    height: 18px;
    border-radius: 50%;
    background: var(--accent);
    border: 4px solid var(--surface);
    box-shadow: 0 0 0 1px var(--border-strong);
  }
</style>
