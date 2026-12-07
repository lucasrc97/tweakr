// Tweakr's feature registry.
// To add a feature: create `features/<id>/` with its page and add an
// entry here. The sidebar, the home screen and navigation pick it up.
import type { Component } from "svelte";
import { AudioLines, Keyboard, TextCursorInput } from "@lucide/svelte";
import { i18n } from "../i18n/index.svelte";
import AudioPage from "./audio/AudioPage.svelte";
import AudioSummary from "./audio/AudioSummary.svelte";
import MacroPage from "./macro/MacroPage.svelte";
import MacroSummary from "./macro/MacroSummary.svelte";
import SnippetsPage from "./snippets/SnippetsPage.svelte";
import SnippetsSummary from "./snippets/SnippetsSummary.svelte";

export interface FeatureDef {
  id: string;
  /** Read from `i18n.t`, so it follows the language setting. */
  readonly name: string;
  readonly description: string;
  icon: Component<any>;
  page: Component;
  /** Optional summary card shown on the home screen. */
  summary?: Component;
}

export const features: FeatureDef[] = [
  {
    id: "audio",
    get name() {
      return i18n.t.audio.name;
    },
    get description() {
      return i18n.t.audio.description;
    },
    icon: AudioLines,
    page: AudioPage,
    summary: AudioSummary,
  },
  {
    id: "macro",
    get name() {
      return i18n.t.macro.name;
    },
    get description() {
      return i18n.t.macro.description;
    },
    icon: Keyboard,
    page: MacroPage,
    summary: MacroSummary,
  },
  {
    id: "snippets",
    get name() {
      return i18n.t.snippets.name;
    },
    get description() {
      return i18n.t.snippets.description;
    },
    icon: TextCursorInput,
    page: SnippetsPage,
    summary: SnippetsSummary,
  },
];

export const featureById = (id: string) => features.find((f) => f.id === id);
