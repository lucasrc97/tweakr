// Volume/mute calls with throttling for sliders, and a short hold so the
// periodic refresh doesn't make a slider jump while it is being dragged.
import { call, message } from "../../api";
import { toast } from "../../state.svelte";

export let holdUntil = 0;
const timers = new Map<string, ReturnType<typeof setTimeout>>();
const pending = new Map<string, () => Promise<unknown>>();

function send(key: string, fn: () => Promise<unknown>) {
  holdUntil = Date.now() + 900;
  pending.set(key, fn);
  if (timers.has(key)) return;
  timers.set(
    key,
    setTimeout(async () => {
      timers.delete(key);
      const f = pending.get(key);
      pending.delete(key);
      try {
        await f?.();
      } catch (e) {
        toast(message(e), "danger");
      }
    }, 60),
  );
}

export const isHeld = () => Date.now() < holdUntil;

export function setVolume(kind: "output" | "app" | "mic", id: string, volume: number) {
  const cmd = kind === "output" ? "set_output" : kind === "app" ? "set_app" : "set_mic";
  send(`${kind}:${id}:v`, () => call(cmd, { id, volume, mute: null }));
}

export async function setMute(kind: "output" | "app" | "mic", id: string, mute: boolean) {
  holdUntil = Date.now() + 600;
  const cmd = kind === "output" ? "set_output" : kind === "app" ? "set_app" : "set_mic";
  try {
    await call(cmd, { id, volume: null, mute });
  } catch (e) {
    toast(message(e), "danger");
  }
}

