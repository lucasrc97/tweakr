# Tweakr

A small Windows app that brings everyday tweaks together in one place: per-app audio control, microphone mute, global hotkeys and keyboard/mouse macros. It is built to grow, so each new tool is added as its own feature.

Built with Rust and [Tauri 2](https://tauri.app/), with a Svelte 5 interface. It uses the Windows APIs directly, with no AutoHotkey or other runtime.

## Features

### Audio

This is a port of the `audio` script from my [autohotkey-scripts](https://github.com/lucasrc97/autohotkey-scripts) repository.

- **Per-app volume and mute.** Each app that is playing sound gets one row, even if it has several audio sessions.
- **Output device** volume and mute.
- **Microphone mute on the device itself**, like the Windows Mute button. The device stays active, so apps like Discord keep the microphone after you unmute.
- **Group mute.** If any item is live, the hotkey mutes all of them. If all are muted, it unmutes all.
- **Mute hotkey for selected apps.** It mutes only the apps you check, or every app. Your checks are saved per executable, so an app comes back checked the next time it plays sound.
- **Microphone usage.** Shows which apps are using the microphone right now.

### Macros

- **Record** keyboard and mouse.
  - Typed characters are merged into one editable *Text* step, accents included (dead keys on ABNT2 and US-International).
  - Shortcuts become *Key* steps.
  - Clicks are recorded with their screen position, and wheel scrolls are recorded too.
  - Press <kbd>Esc</kbd> to stop recording.
- **Edit** steps:
  - change the text and the delay before each step;
  - reorder or remove steps;
  - add *Text*, *Key* and *Wait* steps by hand.
- **Replay** with a global hotkey (press it again to stop), or with *Test*, which waits 3 seconds so you can switch windows.
- **Repeat** a set number of times, or until stopped, at 0.5× to 4× speed.

### Hotkeys

- Every hotkey can be changed or removed. That covers the built-in ones (open Tweakr, mute microphone, mute app sound) and the hotkey of each macro.
- If a combination is already used, by Tweakr or by another program, it is refused with a clear message.
- Hotkeys pause while you record a new one, so the current one doesn't fire.

### App

- Tray icon that shows the microphone state, with a quick menu.
- Feedback when a hotkey is used:
  - a short beep (low when muting, high when unmuting);
  - an on-screen notice that never takes focus, so it is safe over games.
- *Close to tray*, *Start with Windows* (starts minimized), and single instance (a second launch opens the running window).
- Light and dark themes, following Windows by default.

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
  tweakr-core/        config (JSON), macro model, hotkey parsing — platform independent
  tweakr-audio/       Core Audio: devices, app sessions, volume and mute
  tweakr-macro/       recorder (low-level hooks) and player (SendInput)
ui/                   Svelte 5 + TypeScript interface
  src/lib/features/   one folder per feature + registry.ts
tests/e2e/            end-to-end tests against the real app
```

### Adding a feature

1. Create `crates/tweakr-<name>/` for the Windows logic and expose its commands in `app/src/commands.rs`.
2. Create `ui/src/lib/features/<name>/` with the page (and an optional home card).
3. Add one entry to `ui/src/lib/features/registry.ts`. The sidebar, home screen and navigation pick it up.

## Tests

| What | Command | Where |
| --- | --- | --- |
| Unit tests: config, hotkeys, key table, dead keys, recording rules, playback plan | `cargo test --workspace --exclude tweakr` | any OS |
| Lint | `cargo clippy --workspace --all-targets` | any OS (or `cargo xwin clippy --target x86_64-pc-windows-msvc`) |
| Type check | `cd ui && npm run check` | any OS |
| Audio on real hardware: reads devices, toggles the microphone twice and checks it is restored | `cargo run -p tweakr-audio --example probe` | Windows |
| Playback on real Windows: types into its own text box (accents, emoji, shortcuts, repeat, stop) | `cargo run -p tweakr-macro --example playback_probe` | Windows |
| End-to-end: every screen, settings, hotkeys and conflicts, audio, macros, restart persistence, global hotkey, close to tray, single instance, screenshots in both themes | `powershell -ExecutionPolicy Bypass -File tests\e2e\run.ps1 -Exe <path to tweakr.exe>` | Windows |

The end-to-end script backs up your config and restores it at the end. It briefly mutes and unmutes your microphone.

## Known limitations

- Macros can't send input to apps running as administrator unless Tweakr also runs as administrator. This is a Windows rule (UIPI).
- Some games and anti-cheat systems block or flag simulated input.
- Mouse movement and drags are not recorded yet. Only clicks (at their position) and the wheel are.
- There is no per-app microphone mute: Windows ties the microphone mute to the device.

## Roadmap

- **Scripts.** A simple text automation language (for example "open Notepad and type…"), with recorded macros convertible into scripts.
- Real app icons in the audio lists.
- Mouse movement and drag recording; macro conditions (wait for a window, pixel color).
- Macro import/export and folders.
- Per-app output device.
- Portuguese (pt-BR) translation.
- Code-signed releases and auto-update.

## License

No license has been chosen yet. All rights reserved.
