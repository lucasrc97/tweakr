// Trigger rules and insertion method, the same as the backend's
// (`crates/tweakr-core/src/snippets.rs`), so problems show while typing.
import { i18n } from "../../i18n/index.svelte";
import type { Snippet } from "../../types";

export const MIN_TRIGGER = 2;
export const MAX_TRIGGER = 64;
export const TYPE_LIMIT = 100;

/** Variables a snippet text can use. Their names are identifiers and are not translated. */
export const VARIABLES = ["date", "time", "datetime", "clipboard", "cursor"] as const;
export type Variable = (typeof VARIABLES)[number];

const chars = (s: string) => Array.from(s);

/** True when typing `long` completes `short` before `long` ends. */
function hides(short: string, long: string): boolean {
  return chars(long).slice(0, -1).join("").includes(short);
}

/** Why `s`'s trigger can't be saved, or "" when it can. */
export function triggerProblem(s: Snippet, all: Snippet[]): string {
  const t = i18n.t.snippets.errors;
  const n = chars(s.trigger).length;
  if (/\s/u.test(s.trigger)) return t.whitespace;
  if (n < MIN_TRIGGER) return t.tooShort(MIN_TRIGGER);
  if (n > MAX_TRIGGER) return t.tooLong(MAX_TRIGGER);
  for (const o of all) {
    if (o.id === s.id || !o.trigger) continue;
    if (o.trigger === s.trigger) return t.duplicate(o.trigger);
    if (hides(o.trigger, s.trigger)) return t.hides(o.trigger, s.trigger);
    if (hides(s.trigger, o.trigger)) return t.hides(s.trigger, o.trigger);
  }
  return "";
}

/** A trigger that starts with a letter or digit can fire inside ordinary words. */
export const startsWithWordChar = (trigger: string) => /^[\p{L}\p{N}]/u.test(trigger);

/** How the text gets into the app: multi-line or long text is pasted, the rest is typed. */
export function insertMethod(text: string): "type" | "paste" {
  return text.includes("\n") || chars(text).length > TYPE_LIMIT ? "paste" : "type";
}

/** First line of the text, for lists. */
export function preview(text: string): string {
  return text.split(/\r?\n/)[0] ?? "";
}
