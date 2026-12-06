<script lang="ts">
  // Records a key combination. Click to record · Esc cancels · Backspace clears.
  // Global hotkeys are paused while recording, so the current one doesn't fire.
  // Rejects combinations already used by another hotkey or macro.
  // Global hotkeys also accept the mouse side buttons (Mouse4, Mouse5), alone or with modifiers.
  import Keycaps from "./Keycaps.svelte";
  import { hotkeyConflict, pauseHotkeys } from "../state.svelte";
  import { i18n } from "../i18n/index.svelte";

  let {
    value = $bindable(""),
    label,
    ownerId = "",
    allowPlain = false,
    allowMouse = !allowPlain,
    placeholder,
    onchange,
  }: {
    value?: string;
    label: string;
    /** Owner checked for conflicts; empty = no conflict check (macro key steps). */
    ownerId?: string;
    /** Accept keys without a modifier (for macro key steps). */
    allowPlain?: boolean;
    /** Accept the mouse side buttons (global hotkeys only; macro key steps can't press them). */
    allowMouse?: boolean;
    placeholder?: string;
    onchange?: (v: string) => void;
  } = $props();

  const t = $derived(i18n.t.hotkeyInput);
  let recording = $state(false);
  let preview = $state("");
  let conflict = $state(false);

  const MODS = ["Control", "Alt", "Shift", "Meta", "AltGraph"];

  // Same names the backend understands (see tweakr-core/hotkey.rs).
  function keyName(e: KeyboardEvent): string | null {
    const c = e.code;
    // Letters follow the active layout (AZERTY, QWERTZ, Dvorak…), as Windows
    // virtual keys do. Non-Latin layouts fall back to the physical key.
    if (c.startsWith("Key")) return /^[a-z]$/i.test(e.key) ? e.key.toUpperCase() : c.slice(3);
    if (c.startsWith("Digit")) return c.slice(5);
    if (c.startsWith("Numpad")) return "Num" + c.slice(6);
    if (c.startsWith("Arrow")) return c.slice(5);
    if (/^F\d{1,2}$/.test(c)) return c;
    const ok = [
      "Enter", "Tab", "Space", "Backspace", "Delete", "Insert", "Home", "End", "PageUp", "PageDown", "Escape",
      "Semicolon", "Equal", "Comma", "Minus", "Period", "Slash", "Backquote", "BracketLeft", "BracketRight",
      "Backslash", "Quote", "CapsLock", "PrintScreen", "ScrollLock", "Pause", "NumLock",
    ];
    return ok.includes(c) ? c : null;
  }

  function mods(e: KeyboardEvent | MouseEvent) {
    const m: string[] = [];
    if (e.ctrlKey) m.push("Ctrl");
    if (e.altKey) m.push("Alt");
    if (e.shiftKey) m.push("Shift");
    if (e.metaKey) m.push("Win");
    return m;
  }

  function start() {
    if (recording) return;
    recording = true;
    pauseHotkeys(true);
  }

  function onkeydown(e: KeyboardEvent) {
    if (!recording) {
      if (e.key === "Enter" || e.key === " ") {
        e.preventDefault();
        start();
      }
      return;
    }
    e.preventDefault();
    e.stopPropagation();
    const m = mods(e);
    if (e.key === "Escape" && m.length === 0) return stop();
    if ((e.key === "Backspace" || e.key === "Delete") && m.length === 0 && !allowPlain) return commit("");
    if (MODS.includes(e.key)) {
      preview = m.join("+");
      conflict = false;
      return;
    }
    const k = keyName(e);
    if (!k) {
      preview = t.keyNotUsable;
      conflict = true;
      return;
    }
    if (m.length === 0 && !allowPlain && !/^F\d+$/.test(k)) {
      preview = t.addModifier;
      conflict = false;
      return;
    }
    tryCommit([...m, k].join("+"));
  }

  function tryCommit(combo: string) {
    const owner = ownerId ? hotkeyConflict(combo, ownerId) : undefined;
    if (owner) {
      preview = t.usedBy(owner);
      conflict = true;
      return;
    }
    commit(combo);
  }

  // Mouse side buttons: 3 = back (Mouse4), 4 = forward (Mouse5).
  const sideButton = (e: MouseEvent) => (e.button === 3 ? "Mouse4" : e.button === 4 ? "Mouse5" : null);

  // Side buttons never navigate back/forward from this field.
  function swallowSide(e: MouseEvent) {
    if (sideButton(e)) e.preventDefault();
  }

  // While recording, catch a side button anywhere in the window, not only over the field.
  $effect(() => {
    if (!recording) return;
    const down = (e: MouseEvent) => {
      const b = sideButton(e);
      if (!b) return;
      e.preventDefault();
      e.stopPropagation();
      if (allowMouse) tryCommit([...mods(e), b].join("+"));
    };
    const swallow = (e: MouseEvent) => {
      if (!sideButton(e)) return;
      e.preventDefault();
      e.stopPropagation();
    };
    window.addEventListener("mousedown", down, true);
    window.addEventListener("mouseup", swallow, true);
    window.addEventListener("auxclick", swallow, true);
    return () => {
      window.removeEventListener("mousedown", down, true);
      window.removeEventListener("mouseup", swallow, true);
      window.removeEventListener("auxclick", swallow, true);
    };
  });

  function commit(v: string) {
    stop();
    if (v === value) return;
    value = v;
    onchange?.(v);
  }

  function stop() {
    if (recording) pauseHotkeys(false);
    recording = false;
    preview = "";
    conflict = false;
  }
</script>

<button
  class="hk"
  class:recording
  aria-label={t.ariaLabel(label, value || t.noneLower)}
  title={recording ? t.escToCancel + (allowPlain ? "" : t.backspaceToClear) : t.clickToChange}
  onclick={start}
  {onkeydown}
  onmousedown={swallowSide}
  onmouseup={swallowSide}
  onauxclick={swallowSide}
  onblur={stop}
>
  {#if recording}
    <span class="hint" class:conflict aria-live="polite">{preview || (allowMouse ? t.pressKeysOrMouse : t.pressKeys)}</span>
  {:else if value}
    <Keycaps keys={value} />
  {:else}
    <span class="hint">{placeholder ?? t.none}</span>
  {/if}
</button>

<style>
  .hk {
    display: inline-flex;
    align-items: center;
    min-width: 168px;
    height: 32px;
    padding: 0 var(--space-2);
    border-radius: var(--radius-sm);
    border: 1px solid var(--border);
    border-bottom-color: var(--border-strong);
    background: var(--surface-2);
    transition: border-color var(--dur) var(--ease);
  }
  .hk:hover {
    background: var(--surface-hover);
  }
  .recording {
    border-color: var(--accent);
    box-shadow: inset 0 -2px 0 var(--accent);
    background: var(--surface);
  }
  .hint {
    color: var(--text-3);
    font-size: 13px;
    white-space: nowrap;
  }
  .recording .hint {
    color: var(--accent);
  }
  .recording .hint.conflict {
    color: var(--danger);
  }
</style>
