<script lang="ts">
  import { Palette, Power, PanelBottomClose, Volume2, MonitorDot, Keyboard, Info, Languages } from "@lucide/svelte";
  import PageHeader from "../components/PageHeader.svelte";
  import SettingRow from "../components/SettingRow.svelte";
  import Toggle from "../components/Toggle.svelte";
  import Segmented from "../components/Segmented.svelte";
  import Select from "../components/Select.svelte";
  import HotkeyInput from "../components/HotkeyInput.svelte";
  import { config, saveSettings, setHotkey, toast } from "../state.svelte";
  import { i18n, LANGUAGES, LANGUAGE_NAMES } from "../i18n/index.svelte";
  import type { Language, Theme } from "../types";

  const s = $derived(config.settings);
  const t = $derived(i18n.t.settings);
  const openLabel = $derived(i18n.t.hotkeys["general.open"].label);
</script>

<PageHeader title={t.title} description={t.description} />

<h2 class="group">{t.appearance}</h2>
<SettingRow icon={Palette} title={t.theme} description={t.themeHelp}>
  <Segmented
    label={t.theme}
    value={s.theme}
    onchange={(v) => saveSettings({ theme: v as Theme })}
    items={[
      { id: "system", label: t.themeSystem },
      { id: "light", label: t.themeLight },
      { id: "dark", label: t.themeDark },
    ]}
  />
</SettingRow>
<SettingRow icon={Languages} title={t.language} description={t.languageHelp}>
  <Select
    label={t.language}
    value={s.language}
    onchange={(v) => saveSettings({ language: v as Language })}
    items={LANGUAGES.map((l) => ({ id: l, label: LANGUAGE_NAMES[l], lang: l }))}
  />
</SettingRow>

<h2 class="group">{t.system}</h2>
<SettingRow icon={Power} title={t.startWithWindows} description={t.startWithWindowsHelp}>
  <Toggle label={t.startWithWindows} checked={s.startWithWindows} onchange={(v) => saveSettings({ startWithWindows: v })} />
</SettingRow>
<SettingRow icon={PanelBottomClose} title={t.closeToTray} description={t.closeToTrayHelp}>
  <Toggle label={t.closeToTray} checked={s.closeToTray} onchange={(v) => saveSettings({ closeToTray: v })} />
</SettingRow>
<SettingRow icon={Keyboard} title={openLabel} description={t.openTweakrHelp}>
  <HotkeyInput
    label={openLabel}
    ownerId="general.open"
    value={config.hotkeys["general.open"] ?? ""}
    onchange={async (v) =>
      (await setHotkey("general.open", v)) && toast(v ? i18n.t.common.hotkeySet(v) : i18n.t.common.hotkeyRemoved, "success")}
  />
</SettingRow>

<h2 class="group">{t.feedback}</h2>
<SettingRow icon={Volume2} title={t.beep} description={t.beepHelp}>
  <Toggle label={t.beep} checked={s.beep} onchange={(v) => saveSettings({ beep: v })} />
</SettingRow>
<SettingRow icon={MonitorDot} title={t.osd} description={t.osdHelp}>
  <Toggle label={t.osd} checked={s.osd} onchange={(v) => saveSettings({ osd: v })} />
</SettingRow>

<h2 class="group">{t.about}</h2>
<SettingRow icon={Info} title="Tweakr" description={t.version(__APP_VERSION__)}>
  <span class="subtle">{t.requirements}</span>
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
