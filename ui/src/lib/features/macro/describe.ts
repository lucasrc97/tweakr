import type { MacroStep } from "../../types";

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
      return `${cap(s.button ?? "left")} click at (${s.x ?? "?"}, ${s.y ?? "?"})`;
  }
}

const cap = (t: string) => t.charAt(0).toUpperCase() + t.slice(1);

export const newId = (p: string) => p + Date.now().toString(36) + Math.random().toString(36).slice(2, 6);
