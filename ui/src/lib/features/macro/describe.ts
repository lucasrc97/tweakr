import type { MacroStep, MouseButton } from "../../types";

/** Short human description of a step (used where the step isn't editable inline). */
export function describe(s: MacroStep): string {
  switch (s.kind) {
    case "key":
      return s.keys?.length ? s.keys.join(" + ") : "Key (not set)";
    case "text":
      return s.text ? `Type "${s.text}"` : "Type text";
    case "wait":
      return "Wait";
    case "mouse":
      if (s.scroll) return `Scroll ${s.scroll > 0 ? "up" : "down"} ×${Math.abs(s.scroll)}`;
      return `${buttonName[s.button ?? "left"]} click ${clickWhere(s)}`;
  }
}

export const buttonName: Record<MouseButton, string> = {
  left: "Left",
  right: "Right",
  middle: "Middle",
  back: "Back (Mouse 4)",
  forward: "Forward (Mouse 5)",
};

/** True when the step has a recorded position it can return to. */
export const hasPosition = (s: MacroStep) => s.x != null && s.y != null;

/** Where a click step clicks. */
export function clickWhere(s: MacroStep): string {
  return s.atCursor || !hasPosition(s) ? "where the mouse is" : `at (${s.x}, ${s.y})`;
}

export const newId = (p: string) => p + Date.now().toString(36) + Math.random().toString(36).slice(2, 6);
