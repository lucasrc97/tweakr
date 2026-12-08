# STACK.md

## Project

Tweakr: a small Windows tray app that brings everyday tweaks together (per-app audio,
microphone mute, global hotkeys, keyboard and mouse macros), built to grow one feature
at a time.

## Kickoff Decisions

- Preset: desktop app (Tauri 2), Windows 10 (1809+) and 11 only. Project size: small (`docs/STACK.md` and `docs/DESIGN.md`). Code, comments, docs: English.
- UI languages: English (default, also on first run) and Brazilian Portuguese (added in 0.2.0), chosen in a select in Settings; no "System" option. The change applies at once, without a restart.
- UI: light + dark following Windows, manual override in Settings; WCAG 2.2 AA; design system in `docs/DESIGN.md` (Fluent / Windows 11 look).
- Data: one JSON config in `%APPDATA%\dev.tweakr.desktop`; no server, no telemetry.
- Tests: critical parts (config, hotkeys, key table, dead keys, recording rules, playback plan, language and backend texts) plus Windows probes and an end-to-end script; `cargo fmt`, `cargo clippy -D warnings` and `svelte-check`.
- CI: GitHub Actions on Windows (tests, lint, NSIS installer as an artifact).
- Build: NSIS per-user installer built by CI; from WSL/Linux, cross-compile the .exe with `cargo-xwin` (`--no-bundle`). Not code-signed.
- README: English, sections as they are.
- Commits: allowed on a feature branch, several by topic, Conventional Commits in English, real dates. No push, PR, tag or release unless asked.
- Text snippets (0.3.0): Espanso-style expander. A snippet expands as soon as its full trigger is typed (triggers are meant to start with a symbol such as `:`). Insertion is automatic: short single-line text is typed (SendInput Unicode), multi-line or long text is pasted through the clipboard, which is restored afterwards. Extras: `{date}`, `{time}`, `{datetime}` in the Windows regional format, `{clipboard}`, `{cursor}`; Backspace right after an expansion restores the trigger; excluded apps (by executable). Branch `feat/text-snippets`, version 0.3.0, no push/tag/release.

## Stack

- Rust workspace: `app` (Tauri 2), `crates/tweakr-core`, `crates/tweakr-audio`, `crates/tweakr-macro` (keyboard and mouse input: macro recording and playback, mouse hotkeys, the snippet expander). Windows APIs called directly through the `windows` crate (Core Audio, low-level hooks, SendInput), with no extra runtime.
- UI: Svelte (runes) + TypeScript, Vite, `@lucide/svelte` icons: a small WebView bundle. Plain CSS with custom properties (`ui/src/app.css`) that implement `docs/DESIGN.md`.

## Sources

- Rust versions and dependencies: `Cargo.toml` and each crate's `Cargo.toml`. UI: `ui/package.json`. Tauri: `app/tauri.conf.json`. CI: `.github/workflows/ci.yml`.

## Commands

| Task | Command |
| --- | --- |
| Dev (Windows) | `cd app && cargo tauri dev` |
| Unit tests | `cargo test --workspace --exclude tweakr` |
| Lint | `cargo clippy --workspace --all-targets -- -D warnings` (from Linux: `cargo xwin clippy -p tweakr --target x86_64-pc-windows-msvc --all-targets -- -D warnings`) |
| UI type check | `cd ui && npm run check` |
| Build (Windows) | `cd app && cargo tauri build` |
| Build (WSL/Linux) | `cd app && cargo tauri build --runner cargo-xwin --target x86_64-pc-windows-msvc --no-bundle` |

## Conventions

- `tweakr-core` is platform independent and holds everything unit-testable: config, macro model, hotkey parsing, the language setting and backend texts.
- Adding a feature: crate for the Windows logic, commands in `app/src/commands.rs`, a folder in `ui/src/lib/features/`, one entry in `features/registry.ts`.
- Config changes always go through a backend command, which saves the file (atomic write). A config that fails to parse falls back to defaults, so new settings must default sensibly and must never fail on unknown values (see `Language`'s lenient deserializer).
- UI text lives in `ui/src/lib/i18n` (`en.ts` defines the keys and the `Messages` type; every language implements it). Components read it through `i18n.t` (reactive); never hardcode user-facing text. Numbers use `formatNumber` (`en` = en-US, `pt-BR` = pt-BR).
- Backend text (tray menu and tooltip, on-screen notice, command errors) lives in `crates/tweakr-core/src/messages.rs`; read it with `AppState::text()`, never while holding the config lock. Windows' own error text is passed through as Windows gives it.
- Key names (Ctrl, Alt, F8, Mouse4) are identifiers shared with the backend and are not translated.

## Do Not Use

- AutoHotkey or other runtimes: call the Windows APIs directly.
- Raw colors, radii or spacing in components: use the custom properties from `app.css`.
- Blocking work (audio, input) on the Tauri event loop: spawn a thread.

## References

Design system: `docs/DESIGN.md`. User docs: `README.md`. End-to-end tests: `tests/e2e/`.
