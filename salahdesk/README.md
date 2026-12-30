# SalahDesk Settings — Native Windows Build (Rust + Win32 + Direct2D + DirectWrite + DWM)

This folder (`salahdesk/`) is a self-contained native Windows Rust crate.

## Build & Run on Windows

Requirements:
- Rust (MSVC toolchain: `rustup default stable-x86_64-pc-windows-msvc`)
- Visual Studio Build Tools (C++ workload / Windows 10/11 SDK)

```powershell
cd salahdesk
cargo build --release
.\target\release\salahdesk-settings.exe
```

## Layout & Files

- `Cargo.toml` — Crate manifest using `windows = "0.58.0"` (Direct2D, DirectWrite, DWM, Win32, HiDPI) and `serde` / `serde_json`
- `src/main.rs` — Win32 window host, DWM dark mode / rounded corners / Mica & Acrylic backdrop, borderless custom caption bar, DPI scaling, mouse/wheel/keyboard input
- `src/renderer.rs` — Direct2D & DirectWrite custom renderer for sidebar, search, colorful square nav icons, active blue row, 665px left-aligned settings cards, custom controls, Qibla compass, and floating prayer widget preview
- `src/settings.rs` — Persistent JSON configuration saved to `%APPDATA%\SalahDesk\settings.json` (or beside the `.exe` in portable mode)
- `src/prayer.rs` — Pure Rust astronomical prayer time calculator and Qibla bearing math
- `src/ui.rs` — Hit-testing actions, geometry helpers, and live settings search index

## Keyboard Shortcuts

- `Ctrl+K` — Focus settings search
- `Alt+Left` / `Alt+Right` — Back / forward page history
- `Arrow Up` / `Arrow Down` — Navigate sidebar pages
- `Escape` — Clear search
