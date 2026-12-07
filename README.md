# Tweakr

A small Windows app that brings everyday tweaks together in one place: per-app audio control, microphone mute, global hotkeys, keyboard/mouse macros and text snippets. It is built to grow, so each new tool is added as its own feature.

Built with Rust and [Tauri 2](https://tauri.app/), with a Svelte 5 interface. It uses the Windows APIs directly, with no AutoHotkey or other runtime.

## Features

### Audio

- Volume and mute for each app playing sound, and for the output device.
- Microphone mute on the device itself, so apps like Discord keep working after you unmute.
- Hotkey to mute only the apps you choose. Your choices are remembered.
- See which apps are using the microphone.

### Macros

- Record keyboard and mouse: typed text (accents included, on any keyboard layout), shortcuts, clicks (side buttons included) and scrolls. Press <kbd>Esc</kbd> to stop.
- Edit, reorder, remove or add steps (*Text*, *Key*, *Click*, *Wait*), and change the delay of each one.
- Clicks happen at the recorded position or wherever the mouse is, per click or for the whole macro.
- Replay with a global hotkey or the *Test* button.
- Repeat a set number of times or until stopped, at 0.5× to 4× speed.

### Snippets

- Type a trigger such as `:email` in any app and it is replaced by the saved text as soon as the trigger is complete.
- Short text is typed; multi-line or long text is pasted, and your clipboard is restored right after (the snippet stays out of the Windows clipboard history).
- Variables: `{date}`, `{time}` and `{datetime}` in your Windows regional format, `{clipboard}` and `{cursor}` (where the caret ends up).
- Press <kbd>Backspace</kbd> right after an expansion to undo it and get the trigger back.
- Turn every snippet off at once, or exclude apps (a password manager, a game) by executable name.
- Works with any keyboard layout, accents and dead keys included.

### Hotkeys

- Change or remove any hotkey, built-in or per macro.
- Mouse side buttons (Mouse 4 and Mouse 5) work as hotkeys, alone or with Ctrl, Alt, Shift or Win. Their normal action (back/forward) is blocked while they are hotkeys.
- Combinations already in use, by Tweakr or another program, are refused.
- Works with any keyboard layout.

### App

- Tray icon showing the microphone state.
- Beep and on-screen notice when a hotkey is used (the notice never steals focus, so it is safe over games).
- Close to tray, start with Windows, single instance.
- Light and dark themes.
- English (default) and Brazilian Portuguese, chosen in Settings; the window, tray menu and on-screen notice switch at once.

## Requirements

- Windows 10 (1809+) or Windows 11
- [WebView2 Runtime](https://developer.microsoft.com/microsoft-edge/webview2/). It is included in Windows 11 and in up-to-date Windows 10.

## Install

Download the installer from the GitHub Actions artifacts or from Releases. The installer is per user, so it doesn't need administrator rights.

Settings are saved in `%APPDATA%\dev.tweakr.desktop\config.json`. Everything stays on your computer: Tweakr doesn't connect to the internet.

## Build from source

You need:

- Rust (stable)
- Node.js 22
- the Tauri CLI (`cargo install tauri-cli --version "^2"`)

### On Windows

```powershell
cd ui; npm ci; cd ..
cd app
cargo tauri build          # installer in target\release\bundle\nsis
cargo tauri dev            # development, with hot reload
```

### From WSL or Linux (cross-compiling)

You also need `cargo-xwin`, `clang`, `lld` and `llvm`, plus the Windows target:

```bash
sudo apt install clang lld llvm
rustup target add x86_64-pc-windows-msvc
cargo install --locked cargo-xwin

cd ui && npm ci && cd ../app
cargo tauri build --runner cargo-xwin --target x86_64-pc-windows-msvc --no-bundle
# -> target/x86_64-pc-windows-msvc/release/tweakr.exe
```

`--no-bundle` is needed because the Tauri CLI looks for a Linux tray library when it bundles on a Linux host. The installer is built by CI on Windows.

## Project structure

```
app/                  Tauri app: window, tray, hotkeys, on-screen notice, commands
crates/
  tweakr-core/        config (JSON), macro model, hotkey parsing, backend texts — platform independent
  tweakr-audio/       Core Audio: devices, app sessions, volume and mute
  tweakr-macro/       recorder (low-level hooks) and player (SendInput)
ui/                   Svelte 5 + TypeScript interface
  src/lib/features/   one folder per feature + registry.ts
  src/lib/i18n/       interface texts: en.ts defines the keys, pt-BR.ts translates them
tests/e2e/            end-to-end tests against the real app
```

### Adding a feature

1. Create `crates/tweakr-<name>/` for the Windows logic and expose its commands in `app/src/commands.rs`.
2. Create `ui/src/lib/features/<name>/` with the page (and an optional home card).
3. Add one entry to `ui/src/lib/features/registry.ts`. The sidebar, home screen and navigation pick it up.

## Tests

| What | Command | Where |
| --- | --- | --- |
| Unit tests: config, hotkeys, key table, dead keys, recording rules, playback plan, language setting and backend texts | `cargo test --workspace --exclude tweakr` | any OS |
| Lint | `cargo clippy --workspace --all-targets` | any OS (or `cargo xwin clippy --target x86_64-pc-windows-msvc`) |
| Type check | `cd ui && npm run check` | any OS |
| Audio on real hardware: reads devices, toggles the microphone twice and checks it is restored | `cargo run -p tweakr-audio --example probe` | Windows |
| Playback on real Windows: types into its own text box (accents, emoji, shortcuts, repeat, stop) | `cargo run -p tweakr-macro --example playback_probe` | Windows |
| End-to-end: every screen, settings, language switch, hotkeys and conflicts, audio, macros, restart persistence, global hotkey, close to tray, single instance, screenshots in both themes | `powershell -ExecutionPolicy Bypass -File tests\e2e\run.ps1 -Exe <path to tweakr.exe>` | Windows |

The end-to-end script backs up your config and restores it at the end. It briefly mutes and unmutes your microphone.

## Known limitations

- Macros can't send input to apps running as administrator unless Tweakr also runs as administrator. This is a Windows rule (UIPI).
- Some games and anti-cheat systems block or flag simulated input.
- Mouse movement and drags are not recorded yet. Only clicks and the wheel are.
- There is no per-app microphone mute: Windows ties the microphone mute to the device.

## Roadmap

- **Scripts.** A simple text automation language (for example "open Notepad and type…"), with recorded macros convertible into scripts.
- Real app icons in the audio lists.
- Mouse movement and drag recording; macro conditions (wait for a window, pixel color).
- Macro import/export and folders.
- Per-app output device.
- Code-signed releases and auto-update.

## License

No license has been chosen yet. All rights reserved.
