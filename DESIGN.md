---
version: alpha
name: Tweakr Design System
description: Compact Windows utility in the Fluent / Windows 11 style; quiet chrome, state shown with color and a word.
colors:
  primary: "#0067C0"
  secondary: "#5C5C5C"
  tertiary: "#1975C5"
  neutral: "#8A8A8A"
  light:
    background: "#F3F3F3"
    sidebar: "#EBEBEB"
    surface: "#FFFFFF"
    surface-2: "#F9F9F9"
    surface-hover: "#F5F5F5"
    surface-active: "#EEEEEE"
    on-surface: "#1A1A1A"
    on-surface-muted: "#5C5C5C"
    on-surface-subtle: "#8A8A8A"
    border: "#E5E5E5"
    border-strong: "#D1D1D1"
    primary: "#0067C0"
    on-primary: "#FFFFFF"
    primary-soft: "#E0EEFA"
    danger-soft: "#FDE7E9"
    success-soft: "#DFF6DD"
    warning-soft: "#FFF4CE"
  dark:
    background: "#202020"
    sidebar: "#1A1A1A"
    surface: "#2B2B2B"
    surface-2: "#272727"
    surface-hover: "#323232"
    surface-active: "#3A3A3A"
    on-surface: "#FFFFFF"
    on-surface-muted: "#C5C5C5"
    on-surface-subtle: "#8F8F8F"
    border: "#383838"
    border-strong: "#4A4A4A"
    primary: "#4CC2FF"
    on-primary: "#000000"
    primary-soft: "#1F3A4D"
    error: "#FF99A4"
    success: "#6CCB5F"
    warning: "#FCE100"
    danger-soft: "#442726"
    success-soft: "#1F3A1D"
    warning-soft: "#433519"
  error: "#C42B1C"
  success: "#0F7B0F"
  warning: "#9D5D00"
typography:
  headline-lg:
    fontFamily: Segoe UI Variable Display
    fontSize: 28px
    fontWeight: 600
    lineHeight: 1.2
  headline-md:
    fontFamily: Segoe UI Variable Display
    fontSize: 16px
    fontWeight: 600
    lineHeight: 1.25
  body-md:
    fontFamily: Segoe UI Variable Text
    fontSize: 14px
    fontWeight: 400
    lineHeight: 1.45
  body-sm:
    fontFamily: Segoe UI Variable Text
    fontSize: 12px
    fontWeight: 400
    lineHeight: 1.45
  label-md:
    fontFamily: Segoe UI Variable Text
    fontSize: 14px
    fontWeight: 500
    lineHeight: 1.2
  mono-sm:
    fontFamily: Cascadia Mono
    fontSize: 12px
    fontWeight: 400
    lineHeight: 1.45
rounded:
  sm: 4px
  md: 8px
  lg: 12px
spacing:
  xs: 4px
  sm: 8px
  md: 12px
  lg: 16px
  xl: 24px
  xxl: 32px
---

## Overview

Tweakr is a Windows tray utility for people who want per-app audio, microphone mute,
hotkeys and macros in one place. The interface follows Windows 11 (Fluent): calm,
compact and familiar, so it feels like part of the system. Controls are dense but each
row explains itself with a title and one line of help.

## Colors

- The CSS custom properties in `ui/src/app.css` implement these tokens (`--accent` =
  primary, `--text`/`--text-2`/`--text-3` = on-surface / muted / subtle, `--danger` =
  error). The theme is set as `data-theme="light|dark"` on `<html>`: it follows Windows
  unless the user picks one in Settings.
- `primary` marks the current item, focus rings and primary buttons. The `*-soft`
  colors are tinted backgrounds for icons, notes and state chips.
- Microphone and mute state use `error` (muted) and `success` (live), always with an
  icon change and a word ("Muted" / "Silenciado"), never color alone.

## Typography

Segoe UI Variable (Display for headings, Text for body), falling back to Segoe UI and
`system-ui`; Cascadia Mono for executable names and timers. Base size 14px; `body-sm`
for help text and counts; numbers use tabular figures.

## Layout

Collapsible sidebar (248px, 64px collapsed) beside the content; content max width
1040px. Minimum window 820 × 560. Feature cards wrap in a grid of 300px minimum columns.

## Elevation & Depth

Cards are `surface` on `background` with a 1px `border` and a very soft shadow. The
on-screen notice and popovers use the stronger pop shadow.

## Shapes

`rounded.sm` for buttons, inputs, selects and hotkey fields; `rounded.md` for icon
tiles and notes; `rounded.lg` for cards and panels.

## Motion & Micro-interaction

Hover and press transitions at 160ms with `cubic-bezier(0.2, 0, 0, 1)`; pages fade in
over 240ms. Everything is disabled under `prefers-reduced-motion`.

## Voice & Content Strategy

English (default) and Brazilian Portuguese, sentence case. All interface text lives in
`ui/src/lib/i18n`; backend texts (tray, on-screen notice, errors) in
`crates/tweakr-core/src/messages.rs`. Terms: **Hotkey** / **Atalho**, **Macro** /
**Macro** (feminine in Portuguese: "a macro"), **Step** / **Passo**, **Record** /
**Gravar**, **Mute** / **Silenciar**, **Unmute** / **Ativar som**, **Live** / **Ativo**,
**Tray** / **Bandeja**, **On-screen notice** / **Aviso na tela**, **Settings** /
**Configurações**, **Snippet** / **Snippet** (masculine: "o snippet"), **Trigger** /
**Gatilho**, **Expansion** / **Expansão**. Buttons start with a verb ("New macro" is the one noun label,
matching Windows). Language names are shown in their own language ("English",
"Português (Brasil)"). Key names (Ctrl, Alt, Esc, Mouse 4) are never translated.

## Components

```yaml
components:
  button-primary:
    backgroundColor: "{colors.primary}"
    textColor: "{colors.light.on-primary}"
    typography: "{typography.label-md}"
    rounded: "{rounded.sm}"
    padding: 0 12px
  button-primary-hover:
    backgroundColor: "{colors.tertiary}"
  button-primary-disabled:
    backgroundColor: "{colors.neutral}"
  button-secondary:
    backgroundColor: "{colors.light.surface}"
    textColor: "{colors.light.on-surface}"
    typography: "{typography.label-md}"
    rounded: "{rounded.sm}"
    padding: 0 12px
  button-danger:
    backgroundColor: "{colors.error}"
    textColor: "{colors.light.surface}"
    rounded: "{rounded.sm}"
  input:
    backgroundColor: "{colors.light.surface}"
    textColor: "{colors.light.on-surface}"
    typography: "{typography.body-md}"
    rounded: "{rounded.sm}"
    padding: 0 8px
  select:
    backgroundColor: "{colors.light.surface}"
    textColor: "{colors.light.on-surface}"
    typography: "{typography.body-md}"
    rounded: "{rounded.sm}"
    padding: 0 8px
  hotkey-input:
    backgroundColor: "{colors.light.surface-2}"
    textColor: "{colors.light.on-surface-subtle}"
    rounded: "{rounded.sm}"
    padding: 0 8px
  hotkey-input-recording:
    backgroundColor: "{colors.light.surface}"
    textColor: "{colors.primary}"
  card:
    backgroundColor: "{colors.light.surface}"
    textColor: "{colors.light.on-surface}"
    rounded: "{rounded.lg}"
    padding: 16px
  card-dark:
    backgroundColor: "{colors.dark.surface}"
    textColor: "{colors.dark.on-surface}"
  setting-row:
    backgroundColor: "{colors.light.surface}"
    rounded: "{rounded.lg}"
    padding: 16px
  badge-success:
    backgroundColor: "{colors.light.success-soft}"
    textColor: "{colors.success}"
  badge-danger:
    backgroundColor: "{colors.light.danger-soft}"
    textColor: "{colors.error}"
  note:
    backgroundColor: "{colors.light.primary-soft}"
    textColor: "{colors.light.on-surface}"
    rounded: "{rounded.md}"
    padding: 12px 16px
  empty-state:
    textColor: "{colors.light.on-surface-muted}"
    padding: 24px
  list-editor:
    # Macros and Snippets: searchable list panel (280px) beside an editor panel
    backgroundColor: "{colors.light.surface}"
    rounded: "{rounded.lg}"
    padding: 8px
  list-editor-item-active:
    backgroundColor: "{colors.light.primary-soft}"
  chip:
    # removable item (excluded app) or insert button (snippet variable)
    backgroundColor: "{colors.light.surface-active}"
    rounded: "{rounded.sm}"
    padding: 0 12px
```

The shared Svelte components are in `ui/src/lib/components` (Button, Select, TextField,
HotkeyInput, Toggle, Checkbox, Segmented, Tabs, Slider, Card, SettingRow, Badge,
EmptyState, Toasts).

## Do's and Don'ts

- Do give every setting a `SettingRow` with a title and one line of help.
- Do keep the on-screen notice short (one line, under ~40 characters in every language).
- Don't steal focus from other apps: the notice window never activates.
- Don't show a state with color alone; pair it with an icon change or a word.
- Don't use more than one primary button per view.
