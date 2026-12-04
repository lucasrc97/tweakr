<script lang="ts">
  import { Volume2, VolumeX, Mic, MicOff, Speaker, Info, Keyboard, RefreshCw, AudioLines } from "@lucide/svelte";
  import PageHeader from "../../components/PageHeader.svelte";
  import Tabs from "../../components/Tabs.svelte";
  import Card from "../../components/Card.svelte";
  import Slider from "../../components/Slider.svelte";
  import Checkbox from "../../components/Checkbox.svelte";
  import Badge from "../../components/Badge.svelte";
  import AppIcon from "../../components/AppIcon.svelte";
  import Segmented from "../../components/Segmented.svelte";
  import SettingRow from "../../components/SettingRow.svelte";
  import HotkeyInput from "../../components/HotkeyInput.svelte";
  import Button from "../../components/Button.svelte";
  import EmptyState from "../../components/EmptyState.svelte";
  import {
    HOTKEYS, audio, config, micsMuted, toggleMics, setChecked, setHotkeyTarget, setHotkey, setAudioHold, toast,
  } from "../../state.svelte";
  import type { HotkeyTarget } from "../../types";
  import { isHeld, setMute, setVolume } from "./control";

  setAudioHold(isHeld);

  let tab = $state("sound");

  const snap = $derived(audio.snap);
  const apps = $derived(snap?.apps ?? []);
  const mics = $derived(snap?.mics ?? []);
  const allMuted = $derived(micsMuted());
  const audioHotkeys = HOTKEYS.filter((h) => h.group === "Audio");
</script>

{#snippet muteBtn(muted: boolean, label: string, onclick: () => void, mic = false)}
  <button class="mute" class:on={muted} {onclick} aria-pressed={muted} aria-label={label} title={label}>
    {#if mic}
      {#if muted}<MicOff size={18} strokeWidth={1.75} />{:else}<Mic size={18} strokeWidth={1.75} />{/if}
    {:else if muted}<VolumeX size={18} strokeWidth={1.75} />{:else}<Volume2 size={18} strokeWidth={1.75} />{/if}
  </button>
{/snippet}

<PageHeader title="Audio" description="Volume and mute for each app and your microphones, without opening the Windows sound settings.">
  {#snippet actions()}
    <Button variant={allMuted ? "danger" : "secondary"} icon={allMuted ? MicOff : Mic} onclick={toggleMics} disabled={allMuted === null}>
      {allMuted ? "Unmute microphone" : "Mute microphone"}
    </Button>
  {/snippet}
</PageHeader>

<Tabs
  bind:value={tab}
  items={[
    { id: "sound", label: "Sound", count: apps.length },
    { id: "mic", label: "Microphone", count: mics.length },
    { id: "hotkeys", label: "Hotkeys" },
  ]}
/>

<div class="content">
  {#if audio.error && !snap}
    <Card><p class="err">Couldn't read the audio devices: {audio.error}</p></Card>
  {:else if tab === "sound"}
    <Card padded={false}>
      {#if snap?.output}
        {@const out = snap.output}
        <div class="line device">
          <span class="dev-ico"><Speaker size={20} strokeWidth={1.5} /></span>
          <div class="grow">
            <div class="name">Output</div>
            <div class="subtle">{out.name}</div>
          </div>
          {@render muteBtn(out.muted, out.muted ? "Unmute output" : "Mute output", () => {
            out.muted = !out.muted;
            setMute("output", "", out.muted);
          })}
          <div class="slider"><Slider label="Output volume" bind:value={out.volume} oninput={(v) => setVolume("output", "", v)} /></div>
          <span class="pct">{out.volume}</span>
        </div>
      {:else}
        <div class="line device subtle">No output device found.</div>
      {/if}
    </Card>

    <div class="spacer"></div>

    <Card title="Apps playing sound" description="Check the apps the sound hotkey should mute.">
      {#snippet actions()}
        <span class="subtle">Hotkey mutes</span>
        <Segmented
          label="Apps muted by the hotkey"
          value={config.audio.hotkeyTarget}
          onchange={(v) => setHotkeyTarget(v as HotkeyTarget)}
          items={[{ id: "checked", label: "Checked" }, { id: "all", label: "All" }]}
        />
      {/snippet}
      {#if apps.length === 0}
        <EmptyState icon={AudioLines} title="No app is playing sound" text="Apps show up here while they play audio." />
      {:else}
        <ul class="apps">
          {#each apps as a (a.id)}
            <li class="line" class:dim={a.muted}>
              <Checkbox
                label="Mute {a.name} with the hotkey"
                checked={config.audio.hotkeyTarget === "all" || config.audio.checkedApps.includes(a.id)}
                disabled={config.audio.hotkeyTarget === "all"}
                onchange={(v) => setChecked(a.id, v)}
              />
              <AppIcon name={a.name} />
              <div class="grow">
                <div class="name">{a.name}</div>
                <div class="subtle mono">{a.id}</div>
              </div>
              {@render muteBtn(a.muted, a.muted ? `Unmute ${a.name}` : `Mute ${a.name}`, () => {
                a.muted = !a.muted;
                setMute("app", a.id, a.muted);
              })}
              <div class="slider"><Slider label="Volume of {a.name}" bind:value={a.volume} oninput={(v) => setVolume("app", a.id, v)} /></div>
              <span class="pct">{a.volume}</span>
            </li>
          {/each}
        </ul>
        <p class="hint subtle"><RefreshCw size={12} /> Your checks are saved, so an app comes back checked the next time it plays sound.</p>
      {/if}
    </Card>
  {:else if tab === "mic"}
    {#if mics.length === 0}
      <Card><EmptyState icon={MicOff} title="No microphone found" text="Connect a microphone and it shows up here." /></Card>
    {:else}
      <Card padded={false}>
        {#each mics as m (m.id)}
          <div class="line device">
            <span class="dev-ico" class:off={m.muted}>
              {#if m.muted}<MicOff size={20} strokeWidth={1.5} />{:else}<Mic size={20} strokeWidth={1.5} />{/if}
            </span>
            <div class="grow">
              <div class="name">{m.name}</div>
              <Badge tone={m.muted ? "danger" : "success"} dot>{m.muted ? "Muted" : "Live"}</Badge>
            </div>
            {@render muteBtn(m.muted, m.muted ? `Unmute ${m.name}` : `Mute ${m.name}`, () => {
              m.muted = !m.muted;
              setMute("mic", m.id, m.muted);
            }, true)}
            <div class="slider"><Slider label="Level of {m.name}" bind:value={m.volume} oninput={(v) => setVolume("mic", m.id, v)} /></div>
            <span class="pct">{m.volume}</span>
          </div>
        {/each}
      </Card>
    {/if}

    <div class="spacer"></div>

    <Card title="Using the microphone now">
      <div class="chips">
        {#each snap?.micApps ?? [] as name (name)}
          <span class="chip"><AppIcon {name} size={20} />{name}</span>
        {:else}
          <span class="subtle">No app is using the microphone.</span>
        {/each}
      </div>
    </Card>

    <div class="note">
      <Info size={16} strokeWidth={1.75} />
      <p>
        Mute is applied to the device itself, like the Windows Mute button, so apps like Discord keep the microphone after you unmute.
        There is no per-app microphone mute: Windows ties it to the device.
      </p>
    </div>
  {:else}
    {#each audioHotkeys as h (h.id)}
      <SettingRow icon={Keyboard} title={h.label} description={h.description}>
        <HotkeyInput
          label={h.label}
          ownerId={h.id}
          value={config.hotkeys[h.id] ?? ""}
          onchange={async (v) => (await setHotkey(h.id, v)) && toast(v ? `Hotkey set to ${v}` : "Hotkey removed", "success")}
        />
      </SettingRow>
    {/each}
    <div class="note">
      <Info size={16} strokeWidth={1.75} />
      <p>
        Mute works as a group: if any item is live, all of them are muted; if all are muted, all are unmuted.
        Hotkeys are paused while you record a new one.
      </p>
    </div>
  {/if}
</div>

<style>
  .content {
    padding-top: var(--space-4);
  }
  .spacer {
    height: var(--space-4);
  }
  .err {
    margin: 0;
    color: var(--danger);
  }
  .apps {
    list-style: none;
    margin: 0 calc(var(--space-4) * -1);
    padding: 0;
  }
  .line {
    display: flex;
    align-items: center;
    gap: var(--space-3);
    padding: var(--space-3) var(--space-4);
    transition: opacity var(--dur) var(--ease);
  }
  .apps .line + .line,
  .device + .device {
    border-top: 1px solid var(--border);
  }
  .device {
    padding: var(--space-4);
  }
  .dim .name,
  .dim :global(.ai) {
    opacity: 0.55;
  }
  .dev-ico {
    display: grid;
    place-items: center;
    flex: none;
    width: 40px;
    height: 40px;
    border-radius: var(--radius);
    background: var(--accent-soft);
    color: var(--accent);
  }
  .dev-ico.off {
    background: var(--danger-soft);
    color: var(--danger);
  }
  .name {
    font-weight: 500;
    white-space: nowrap;
    overflow: hidden;
    text-overflow: ellipsis;
  }
  .grow .subtle {
    white-space: nowrap;
    overflow: hidden;
    text-overflow: ellipsis;
  }
  .slider {
    width: min(240px, 28vw);
  }
  .pct {
    width: 30px;
    text-align: right;
    font-variant-numeric: tabular-nums;
    color: var(--text-2);
  }
  .mute {
    display: grid;
    place-items: center;
    flex: none;
    width: 34px;
    height: 34px;
    border-radius: var(--radius-sm);
    border: 1px solid transparent;
    background: transparent;
    color: var(--text-2);
    transition: background var(--dur) var(--ease), color var(--dur) var(--ease);
  }
  .mute:hover {
    background: var(--surface-hover);
    color: var(--text);
  }
  .mute.on {
    background: var(--danger-soft);
    color: var(--danger);
  }
  .hint {
    display: flex;
    align-items: center;
    gap: 6px;
    margin: var(--space-3) 0 0;
  }
  .chips {
    display: flex;
    flex-wrap: wrap;
    gap: var(--space-2);
  }
  .chip {
    display: inline-flex;
    align-items: center;
    gap: var(--space-2);
    padding: 4px 12px 4px 4px;
    border-radius: 16px;
    background: var(--surface-active);
    font-weight: 500;
  }
  .note {
    display: flex;
    gap: var(--space-3);
    margin-top: var(--space-4);
    padding: var(--space-3) var(--space-4);
    border-radius: var(--radius);
    background: var(--accent-soft);
    color: var(--text);
  }
  .note :global(svg) {
    flex: none;
    margin-top: 2px;
    color: var(--accent);
  }
  .note p {
    margin: 0;
    font-size: 13px;
  }
</style>
