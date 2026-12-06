import { i18n } from "../../i18n/index.svelte";
import type { MacroStep } from "../../types";

/** Short human description of a step (used where the step isn't editable inline). */
export function describe(s: MacroStep): string {
  const t = i18n.t.macro.describe;
  switch (s.kind) {
    case "key":
      return s.keys?.length ? s.keys.join(" + ") : t.keyNotSet;
    case "text":
      return s.text ? t.type(s.text) : t.typeText;
    case "wait":
      return t.wait;
    case "mouse":
      if (s.scroll) return t.scroll(s.scroll > 0, Math.abs(s.scroll));
      return t.click(s.button ?? "left", clickWhere(s));
  }
}

/** True when the step has a recorded position it can return to. */
export const hasPosition = (s: MacroStep) => s.x != null && s.y != null;

/** Where a click step clicks. */
export function clickWhere(s: MacroStep): string {
  return s.atCursor || !hasPosition(s)
    ? i18n.t.macro.whereMouseIsLower
    : i18n.t.macro.describe.at(s.x as number, s.y as number);
}

export const newId = (p: string) => p + Date.now().toString(36) + Math.random().toString(36).slice(2, 6);
