# salahdesk — Native Windows Desktop Prayer Widget

`salahdesk` is a native, lightweight Windows binary built with Rust, raw Win32 APIs, Direct2D, DirectWrite, and DWM (no Electron, WebView2, Tauri, or WPF).

## Build & Run on Windows

Requirements:
- Rust (MSVC toolchain: `rustup default stable-x86_64-pc-windows-msvc`)
- Visual Studio Build Tools (C++ workload / Windows 10/11 SDK)

```powershell
cd salahdesk
cargo build --release
.\target\release\salahdesk.exe
```

Pass `--settings` to open the Settings window immediately on launch. Otherwise, only the desktop widget and system tray icon start; right-click either one and choose **Settings...** to open customization.

## Key Behavior

- **Strict `salahdesk` branding & custom icon**: Embedded crescent-and-arch icon (`assets/salahdesk.ico`) compiled into `salahdesk.exe` via `build.rs` and used for the executable, system tray, taskbar, and windows.
- **Win+D persistence (never Always-on-Top)**: Owned by the Windows desktop layer (`Progman` via `GWLP_HWNDPARENT`) and pushed to `HWND_BOTTOM` so normal windows cover it cleanly while `Win+D` keeps it visible.
- **Zero-overhead Settings teardown**: Settings is created lazily only when opened. Closing it (`X`, `WM_CLOSE`, or `Escape`) destroys the window and drops its Direct2D/DirectWrite resources immediately, then trims the process working set (`K32EmptyWorkingSet` + `SetProcessWorkingSetSize`).
- **Extensive customization**: Full custom accent color picker (presets, visual hue spectrum bar, live HEX input), background and border colors with HEX inputs, opacity (`20%–100%`), border thickness, optional blur/acrylic backdrop, font family/size/weight/letter-spacing, `Vertical`/`Horizontal`/`Compact` layouts, padding, corner radius, item spacing, content toggles, geometric prayer icons, free dragging with optional snap-to-grid/edges, and lock position.
- **Persistence**: Settings are saved to `%APPDATA%\salahdesk\settings.json` (or `salahdesk.json` next to `salahdesk.exe` when portable mode is enabled).

## Project Structure

- `Cargo.toml` — Native Win32/Direct2D crate manifest (`windows = "0.58.0"`, `serde`, `serde_json`, `winresource`)
- `build.rs` — Embeds `assets/salahdesk.ico` and Windows version metadata (`salahdesk`)
- `assets/salahdesk.ico` — Multi-resolution crescent moon & prayer arch icon (16–256px)
- `src/main.rs` — Win32 host, tray menu, Win+D desktop layer ownership, lazy Settings lifecycle, working set trimming, and live input handling
- `src/renderer.rs` — Direct2D & DirectWrite renderer for both the customizable widget (`Vertical`, `Horizontal`, `Compact`) and single-titlebar Settings window
- `src/settings.rs` — Settings schema, color conversion helpers (HEX/HSV), presets, and JSON persistence
- `src/prayer.rs` — Astronomical prayer time calculation and Qibla bearing math
- `src/ui.rs` — UI hit-testing regions, text field IDs, actions, and search index
