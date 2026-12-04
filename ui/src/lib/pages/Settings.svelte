<script lang="ts">
  import { Palette, Power, PanelBottomClose, Volume2, MonitorDot, Keyboard, Info } from "@lucide/svelte";
  import PageHeader from "../components/PageHeader.svelte";
  import SettingRow from "../components/SettingRow.svelte";
  import Toggle from "../components/Toggle.svelte";
  import Segmented from "../components/Segmented.svelte";
  import HotkeyInput from "../components/HotkeyInput.svelte";
  import { config, saveSettings, setHotkey, toast } from "../state.svelte";
  import type { Theme } from "../types";

  const s = $derived(config.settings);
</script>

<PageHeader title="Settings" description="General preferences for Tweakr." />

<h2 class="group">Appearance</h2>
<SettingRow icon={Palette} title="Theme" description="System follows the Windows setting and switches with it.">
  <Segmented
    label="Theme"
    value={s.theme}
    onchange={(v) => saveSettings({ theme: v as Theme })}
    items={[
      { id: "system", label: "System" },
      { id: "light", label: "Light" },
      { id: "dark", label: "Dark" },
    ]}
  />
</SettingRow>

<h2 class="group">System</h2>
<SettingRow icon={Power} title="Start with Windows" description="Starts minimized to the tray when you sign in.">
  <Toggle label="Start with Windows" checked={s.startWithWindows} onchange={(v) => saveSettings({ startWithWindows: v })} />
</SettingRow>
<SettingRow icon={PanelBottomClose} title="Close to tray" description="The window's X hides Tweakr; hotkeys keep working. Quit from the tray icon.">
  <Toggle label="Close to tray" checked={s.closeToTray} onchange={(v) => saveSettings({ closeToTray: v })} />
</SettingRow>
<SettingRow icon={Keyboard} title="Open Tweakr" description="Global hotkey that shows this window.">
  <HotkeyInput
    label="Open Tweakr"
    ownerId="general.open"
    value={config.hotkeys["general.open"] ?? ""}
    onchange={async (v) => (await setHotkey("general.open", v)) && toast(v ? `Hotkey set to ${v}` : "Hotkey removed", "success")}
  />
</SettingRow>

<h2 class="group">Feedback</h2>
<SettingRow icon={Volume2} title="Beep" description="Plays a short sound when a hotkey mutes (low) or unmutes (high).">
  <Toggle label="Beep" checked={s.beep} onchange={(v) => saveSettings({ beep: v })} />
</SettingRow>
<SettingRow icon={MonitorDot} title="On-screen notice" description="Shows a small notice at the bottom of the screen when a hotkey is used.">
  <Toggle label="On-screen notice" checked={s.osd} onchange={(v) => saveSettings({ osd: v })} />
</SettingRow>

<h2 class="group">About</h2>
<SettingRow icon={Info} title="Tweakr" description="Version 0.1.0">
  <span class="subtle">Windows 10 (1809+) and 11</span>
</SettingRow>

<style>
  .group {
    margin: var(--space-5) 0 var(--space-2);
    font-size: 14px;
    font-weight: 600;
  }
  .group:first-of-type {
    margin-top: 0;
  }
</style>
