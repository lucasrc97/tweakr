<script lang="ts">
  import { Mic, MicOff, Volume2, VolumeX } from "@lucide/svelte";
  import Slider from "../../components/Slider.svelte";
  import { audio, micsMuted, toggleMics, setAudioHold } from "../../state.svelte";
  import { isHeld, setMute, setVolume } from "./control";

  setAudioHold(isHeld);

  const muted = $derived(micsMuted());
  const out = $derived(audio.snap?.output ?? null);
  const apps = $derived(audio.snap?.apps ?? []);
</script>

<div class="wrap">
  <button class="mic" class:muted={muted === true} class:none={muted === null} onclick={toggleMics} disabled={muted === null}>
    {#if muted}<MicOff size={20} strokeWidth={1.75} />{:else}<Mic size={20} strokeWidth={1.75} />{/if}
    <span class="grow">
      <strong>{muted === null ? "No microphone" : muted ? "Microphone muted" : "Microphone live"}</strong>
      {#if muted !== null}<span class="subtle">Click to {muted ? "unmute" : "mute"}</span>{/if}
    </span>
  </button>
  {#if out}
    <div class="row vol">
      <button
        class="ib"
        onclick={() => {
          out.muted = !out.muted;
          setMute("output", "", out.muted);
        }}
        aria-label={out.muted ? "Unmute output" : "Mute output"}
        title={out.muted ? "Unmute output" : "Mute output"}
      >
        {#if out.muted}<VolumeX size={18} strokeWidth={1.75} />{:else}<Volume2 size={18} strokeWidth={1.75} />{/if}
      </button>
      <div class="grow"><Slider label="Output volume" bind:value={out.volume} oninput={(v) => setVolume("output", "", v)} /></div>
      <span class="pct">{out.volume}</span>
    </div>
  {/if}
  <p class="subtle">
    {apps.length === 0 ? "No app is playing sound" : `${apps.length} ${apps.length === 1 ? "app" : "apps"} playing sound`}
  </p>
</div>

<style>
  .wrap {
    display: flex;
    flex-direction: column;
    gap: var(--space-3);
  }
  .mic {
    display: flex;
    align-items: center;
    gap: var(--space-3);
    padding: var(--space-3);
    border-radius: var(--radius);
    border: 1px solid transparent;
    background: var(--success-soft);
    color: var(--success);
    text-align: left;
    transition: background var(--dur) var(--ease), filter var(--dur);
  }
  .mic:hover:not(:disabled) {
    filter: brightness(0.97);
  }
  .mic.muted {
    background: var(--danger-soft);
    color: var(--danger);
  }
  .mic.none {
    background: var(--surface-active);
    color: var(--text-2);
    cursor: default;
  }
  .mic strong {
    display: block;
  }
  .mic .subtle {
    color: inherit;
    opacity: 0.8;
  }
  .ib {
    display: grid;
    place-items: center;
    width: 32px;
    height: 32px;
    border: 0;
    border-radius: var(--radius-sm);
    background: transparent;
    color: var(--text-2);
  }
  .ib:hover {
    background: var(--surface-hover);
  }
  .pct {
    width: 28px;
    text-align: right;
    font-variant-numeric: tabular-nums;
    color: var(--text-2);
  }
  p {
    margin: 0;
  }
</style>
