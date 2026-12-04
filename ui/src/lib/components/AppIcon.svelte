<script lang="ts">
  // App badge: first letter on a color derived from the name.
  // (Real .exe icons are planned.)
  let { name, size = 32 }: { name: string; size?: number } = $props();

  const hue = $derived([...name].reduce((h, c) => (h * 31 + c.charCodeAt(0)) % 360, 7));
</script>

<span class="ai" style="--h: {hue}; width: {size}px; height: {size}px; font-size: {size * 0.45}px" aria-hidden="true">
  {name.charAt(0).toUpperCase()}
</span>

<style>
  .ai {
    display: grid;
    place-items: center;
    flex: none;
    border-radius: 25%;
    background: hsl(var(--h) 55% 50%);
    color: #fff;
    font-weight: 700;
  }
</style>
