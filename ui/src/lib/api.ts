// Bridge to the Rust backend.
import { invoke } from "@tauri-apps/api/core";
import { listen, type UnlistenFn } from "@tauri-apps/api/event";
import { i18n } from "./i18n/index.svelte";

export const isTauri = typeof window !== "undefined" && "__TAURI_INTERNALS__" in window;

export function call<T = void>(cmd: string, args: Record<string, unknown> = {}): Promise<T> {
  if (!isTauri) return Promise.reject(new Error(i18n.t.app.noBackend));
  return invoke<T>(cmd, args);
}

export function on<T>(event: string, handler: (payload: T) => void): Promise<UnlistenFn> {
  if (!isTauri) return Promise.resolve(() => {});
  return listen<T>(event, (e) => handler(e.payload));
}

/** Error from a command as readable text. */
export function message(e: unknown): string {
  return e instanceof Error ? e.message : String(e);
}
