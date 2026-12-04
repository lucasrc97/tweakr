// Tweakr's feature registry.
// To add a feature: create `features/<id>/` with its page and add an
// entry here. The sidebar, the home screen and navigation pick it up.
import type { Component } from "svelte";
import { AudioLines, Keyboard } from "@lucide/svelte";
import AudioPage from "./audio/AudioPage.svelte";
import AudioSummary from "./audio/AudioSummary.svelte";
import MacroPage from "./macro/MacroPage.svelte";
import MacroSummary from "./macro/MacroSummary.svelte";

export interface FeatureDef {
  id: string;
  name: string;
  description: string;
  icon: Component<any>;
  page: Component;
  /** Optional summary card shown on the home screen. */
  summary?: Component;
}

export const features: FeatureDef[] = [
  {
    id: "audio",
    name: "Audio",
    description: "Per-app volume and mute, microphone mute and hotkeys.",
    icon: AudioLines,
    page: AudioPage,
    summary: AudioSummary,
  },
  {
    id: "macro",
    name: "Macros",
    description: "Record keyboard and mouse sequences and replay them with a hotkey.",
    icon: Keyboard,
    page: MacroPage,
    summary: MacroSummary,
  },
];

export const featureById = (id: string) => features.find((f) => f.id === id);
