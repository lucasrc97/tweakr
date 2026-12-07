// Types shared with the Rust backend (serde camelCase).

export type Theme = "system" | "light" | "dark";
export type Language = "en" | "pt-BR";
export type HotkeyTarget = "checked" | "all";

export interface Settings {
  theme: Theme;
  language: Language;
  startWithWindows: boolean;
  closeToTray: boolean;
  beep: boolean;
  osd: boolean;
}

export type StepKind = "key" | "mouse" | "wait" | "text";
export type MouseButton = "left" | "right" | "middle" | "back" | "forward";

export interface MacroStep {
  id: string;
  kind: StepKind;
  delayMs: number; // wait before this step
  text?: string; // text steps
  keys?: string[]; // key steps, e.g. ["Ctrl", "C"]
  button?: MouseButton; // click steps
  x?: number;
  y?: number;
  scroll?: number; // wheel notches (+ up, - down)
  atCursor?: boolean; // click wherever the mouse is, not at x/y
}

export interface Macro {
  id: string;
  name: string;
  hotkey: string;
  repeat: number; // 0 = until stopped
  speed: number; // 0.25–4
  enabled: boolean;
  steps: MacroStep[];
}

export interface Snippet {
  id: string;
  trigger: string; // e.g. ":email"
  text: string; // may use {date}, {time}, {datetime}, {clipboard}, {cursor}
  enabled: boolean;
}

export interface SnippetsConfig {
  enabled: boolean; // every snippet on or off at once
  excludedApps: string[]; // lowercase executables, e.g. "keepass.exe"
  snippets: Snippet[];
}

export interface Config {
  settings: Settings;
  hotkeys: Record<string, string>;
  audio: { checkedApps: string[]; hotkeyTarget: HotkeyTarget };
  macros: Macro[];
  snippets: SnippetsConfig;
}

export interface AudioDevice {
  id: string;
  name: string;
  volume: number;
  muted: boolean;
}

export interface AudioApp {
  id: string; // lowercase exe, e.g. "spotify.exe"
  name: string;
  volume: number;
  muted: boolean;
}

export interface AudioSnapshot {
  output: AudioDevice | null;
  apps: AudioApp[];
  mics: AudioDevice[];
  micApps: string[];
}
