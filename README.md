# FurryAutoClicker

Open-source autoclicker for Windows with a cat. A real desktop app —
Tauri 2 (Rust) + system WebView2. No browser, no internet, no admin rights.

![FurryAutoClicker](docs/preview.png)

*English below · Русская версия: [README.ru.md](README.ru.md)*

## Features

- **Speed** — N clicks per **second / minute / hour**, or choose any custom
  period in seconds, or type the interval in milliseconds directly.
- **Click type** — left / middle / right mouse button or any keyboard key,
  optional double click.
- **Hold** — click or hold, with the hold time set as a percentage of the interval.
- **Hotkey** — global (works while the window is minimized), modes *Toggle* and
  *Hold*, any key you want.
- **Limits** — stop after N clicks or after N seconds.
- **Speed spread** — В±N% random jitter on every interval.
- **Corner stop** — pauses when the cursor approaches a screen corner.
- **Custom zones** — mark a rectangle on screen; the clicker stops, pauses or
  starts when the cursor enters it.
- **Click points** — a list of screen points the clicker visits in order.
- **Profiles** — named sets of settings, stored on disk.
- **Two themes** — dark (black/grey) and light (white/pink).
- **The cat** — gets bored when idle, shows *"Кликаю!"* while clicking,
  and winks (and shrinks slightly) when you click on it for 2.5 s.
- **Self-guard** — never clicks inside its own window.
- **Click test** — the target button in the title bar waits 5 seconds, then
  clicks 3 times at the cursor position so you can verify Win32 clicks reach
  the target window.

## Download

The project does not host prebuilt binaries. The repository: https://github.com/MaksimFurryBoy/FurryAutoClicker Build it yourself in a minute —
the app is tiny and has no external runtime dependencies besides WebView2.

```bash
git clone https://github.com/MaksimFurryBoy/FurryAutoClicker.git
cd FurryAutoClicker
npm install        # installs @tauri-apps/cli
npm run build      # builds FurryAutoClicker.exe + NSIS installer
```

After the build, the portable app is `src-tauri/target/release/furryautoclicker.exe`
and the installer is in `src-tauri/target/release/bundle/nsis/`.

### Requirements

- Windows 10/11 (64-bit)
- Node.js 18+
- Rust stable with the MSVC toolchain (https://rustup.rs)
- WebView2 runtime (already present on Windows 10/11)

`npm run dev` starts the app with hot reload while you work on the UI.

## Project layout

```
src/                  UI (plain HTML/CSS/JS, no bundler)
  index.html          main window
  overlay.html        small picker window for zones and click points
  app.js              all UI logic
  styles.css          themes and components
  img/cat-*.png       three cat states (transparent background)
src-tauri/            Rust backend
  src/engine.rs       click loop and global hotkeys
  src/win32.rs        Win32 calls: clicks, keys, cursor, screen
  src/commands.rs     commands exposed to the UI
  src/config.rs       settings model and defaults
  src/state.rs        shared state and JSON persistence
tools/                scripts that prepare the cat sprites and icons
  source/             original artwork
  make_cats.py        cuts the cat out and builds transparent sprites
```

## Data and privacy

All settings live locally in `%APPDATA%\com.furryautoclicker.app\settings.json`.
The app has no networking code, no telemetry, no accounts and no API keys.

## Artwork

The cat drawings and the app icon are original artwork created for this project.

## License

MIT — see [LICENSE](LICENSE).

## Changelog

### 1.0.1
- Fixed: the global hotkey (F4) now reliably toggles the clicker when the
  window is minimized or hidden behind other apps.
- The clicker sends no clicks while the cursor is over its own window,
  but a minimized or hidden window no longer blocks clicking in other programs.