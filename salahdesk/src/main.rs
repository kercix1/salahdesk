#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

mod audio;
mod glass;
mod menu;
mod prayer;
mod renderer;
mod settings;
mod ui;

use crate::menu::MenuItem;
use crate::prayer::calculate_schedule;
use crate::renderer::{AppState, Renderer, CAPTION_BTN_W, TITLEBAR_H};
use crate::settings::{
    parse_hex_rgb, rgb_to_hex, AsrMethod, BackdropMaterial, ClockFormat, DensityMode,
    GlassBlurPreset, PageId, ScreenCorner, Settings, SoundPreset, SurfaceStyle, WidgetLayout,
    ACCENT_SWATCHES, BG_SWATCHES, BORDER_SWATCHES, CITY_PRESETS, FONT_FAMILIES, LANGUAGES,
};
use crate::ui::{ControlAction, RectF, TextFieldId};
use std::cell::{Cell, RefCell};
use std::path::Path;
use std::rc::Rc;
use windows::core::{w, Result, PCWSTR, PWSTR};
use windows::Win32::Foundation::{
    CloseHandle, GetLastError, BOOL, ERROR_ALREADY_EXISTS, ERROR_FILE_NOT_FOUND, HGLOBAL,
    HINSTANCE, HMODULE, HWND, LPARAM, LRESULT, POINT, RECT, WPARAM,
};
use windows::Win32::Graphics::Dwm::{
    DwmExtendFrameIntoClientArea, DwmSetWindowAttribute, DWMSBT_MAINWINDOW, DWMSBT_NONE,
    DWMSBT_TRANSIENTWINDOW, DWMWA_BORDER_COLOR, DWMWA_SYSTEMBACKDROP_TYPE,
    DWMWA_USE_IMMERSIVE_DARK_MODE, DWMWA_WINDOW_CORNER_PREFERENCE, DWMWCP_DONOTROUND,
    DWMWCP_ROUND, DWM_SYSTEMBACKDROP_TYPE, DWM_WINDOW_CORNER_PREFERENCE,
};
use windows::Win32::Graphics::Gdi::{
    BeginPaint, EndPaint, GetMonitorInfoW, InvalidateRect, MonitorFromWindow, MONITORINFO,
    MONITOR_DEFAULTTONEAREST, PAINTSTRUCT,
};
use windows::Win32::System::DataExchange::{CloseClipboard, GetClipboardData, OpenClipboard};
use windows::Win32::System::Diagnostics::Debug::MessageBeep;
use windows::Win32::System::LibraryLoader::{GetModuleFileNameW, GetModuleHandleW};
use windows::Win32::System::Memory::{GlobalLock, GlobalUnlock};
use windows::Win32::System::ProcessStatus::K32EmptyWorkingSet;
use windows::Win32::System::Registry::{
    RegCloseKey, RegDeleteValueW, RegOpenKeyExW, RegSetValueExW, HKEY, HKEY_CURRENT_USER,
    KEY_SET_VALUE, REG_SZ,
};
use windows::Win32::System::SystemInformation::GetLocalTime;
use windows::Win32::System::Threading::{
    CreateMutexW, GetCurrentProcess, SetProcessWorkingSetSize,
};
use windows::Win32::System::Time::{GetTimeZoneInformation, TIME_ZONE_INFORMATION};
use windows::Win32::UI::Controls::Dialogs::{
    GetOpenFileNameW, OFN_FILEMUSTEXIST, OFN_NOCHANGEDIR, OFN_PATHMUSTEXIST, OPENFILENAMEW,
};
use windows::Win32::UI::Controls::MARGINS;
use windows::Win32::UI::HiDpi::{
    GetDpiForWindow, GetSystemMetricsForDpi, SetProcessDpiAwarenessContext,
    DPI_AWARENESS_CONTEXT_PER_MONITOR_AWARE_V2,
};
use windows::Win32::UI::Input::KeyboardAndMouse::{
    GetKeyState, ReleaseCapture, SetCapture, VK_BACK, VK_CONTROL, VK_DOWN, VK_ESCAPE, VK_LEFT,
    VK_MENU, VK_RETURN, VK_RIGHT, VK_UP,
};
use windows::Win32::UI::Shell::{
    Shell_NotifyIconW, NIF_ICON, NIF_MESSAGE, NIF_TIP, NIM_ADD, NIM_DELETE, NOTIFYICONDATAW,
};
use windows::Win32::UI::WindowsAndMessaging::{
    CreateIconFromResourceEx, CreateWindowExW, DefWindowProcW, DestroyWindow, DispatchMessageW,
    EnumWindows, FindWindowExW, FindWindowW, GetClientRect, GetCursorPos, GetMessageW,
    GetSystemMetrics, GetWindowLongPtrW, GetWindowRect, IsZoomed, KillTimer, LoadCursorW,
    LoadIconW, PostMessageW, PostQuitMessage, RegisterClassW, RegisterWindowMessageW, SendMessageW,
    SetForegroundWindow, SetTimer, SetWindowLongPtrW, SetWindowPos, ShowWindow, TranslateMessage,
    CREATESTRUCTW, CS_DBLCLKS, CS_HREDRAW, CS_VREDRAW, CW_USEDEFAULT, GWLP_HWNDPARENT,
    GWLP_USERDATA, GWL_EXSTYLE, HICON, HTBOTTOM, HTBOTTOMLEFT, HTBOTTOMRIGHT, HTCAPTION, HTCLIENT,
    HTLEFT, HTRIGHT, HTTOP, HTTOPLEFT, HTTOPRIGHT, HWND_BOTTOM, ICON_BIG, ICON_SMALL, IDC_ARROW,
    IDI_APPLICATION, LR_DEFAULTCOLOR, MESSAGEBOX_STYLE, MSG, NCCALCSIZE_PARAMS, SC_MAXIMIZE,
    SC_MINIMIZE, SC_RESTORE, SET_WINDOW_POS_FLAGS, SIZE_MINIMIZED, SM_CXDRAG, SM_CXFRAME,
    SM_CXPADDEDBORDER, SM_CXSCREEN, SM_CYDRAG, SM_CYFRAME, SM_CYSCREEN, SPI_SETDESKWALLPAPER,
    SWP_NOACTIVATE, SWP_NOMOVE, SWP_NOSIZE, SWP_NOZORDER, SW_HIDE, SW_RESTORE, SW_SHOW,
    WA_INACTIVE, WINDOWPOS, WINDOW_EX_STYLE, WM_ACTIVATE, WM_APP, WM_CHAR, WM_CLOSE, WM_CREATE,
    WM_DESTROY, WM_DISPLAYCHANGE, WM_ENTERSIZEMOVE, WM_EXITSIZEMOVE, WM_KEYDOWN, WM_LBUTTONDBLCLK,
    WM_LBUTTONDOWN, WM_LBUTTONUP, WM_MOUSEMOVE, WM_MOUSEWHEEL, WM_NCCALCSIZE, WM_NCHITTEST,
    WM_NCLBUTTONDOWN, WM_PAINT, WM_RBUTTONUP, WM_SETICON, WM_SETTINGCHANGE, WM_SIZE, WM_SYSCOMMAND,
    WM_TIMECHANGE, WM_TIMER, WM_WINDOWPOSCHANGING, WNDCLASSW, WS_EX_TOOLWINDOW, WS_MAXIMIZEBOX,
    WS_MINIMIZEBOX, WS_POPUP, WS_SYSMENU, WS_THICKFRAME, WS_VISIBLE,
};

const TIMER_TICK_ID: usize = 1;
const WM_TRAYICON: u32 = WM_APP + 1;
const WM_USER_INVALIDATE_GLASS: u32 = WM_APP + 2;
const WM_USER_URL_DOWNLOAD_DONE: u32 = WM_APP + 3;
const ID_TRAY_ICON: u32 = 1;

const IDM_OPEN_SETTINGS: usize = 1001;
const IDM_TOGGLE_WIDGET: usize = 1002;
const IDM_LOCK_POSITION: usize = 1003;
const IDM_RESET_POS: usize = 1004;
const IDM_EXIT: usize = 1005;

const EMBEDDED_ICO: &[u8] = include_bytes!("../assets/salahdesk.ico");

struct SharedCtx {
    state: RefCell<AppState>,
    instance: HMODULE,
    icon_big: HICON,
    icon_small: HICON,
    msg_taskbar_created: u32,
    widget_hwnd: Cell<HWND>,
    settings_hwnd: Cell<HWND>,
    widget_dpi: Cell<f32>,
    settings_dpi: Cell<f32>,
    timer_interval_ms: Cell<u32>,
}

struct WidgetWinData {
    ctx: Rc<SharedCtx>,
    renderer: Renderer,
    dragging: bool,
    drag_pending: Option<POINT>,
}

struct SettingsWinData {
    ctx: Rc<SharedCtx>,
    renderer: Renderer,
}

fn wide_null(s: &str) -> Vec<u16> {
    s.encode_utf16().chain(std::iter::once(0)).collect()
}

unsafe fn trim_working_set() {
    let proc = GetCurrentProcess();
    let _ = K32EmptyWorkingSet(proc);
    let _ = SetProcessWorkingSetSize(proc, usize::MAX, usize::MAX);
}

unsafe fn read_windows_tz() -> (i32, bool) {
    const TIME_ZONE_ID_DAYLIGHT: u32 = 2; // Win32 timezoneapi.h
    let mut tzi = TIME_ZONE_INFORMATION::default();
    let res = GetTimeZoneInformation(&mut tzi);
    let is_dst = res == TIME_ZONE_ID_DAYLIGHT;
    let bias_min = tzi.Bias + if is_dst { tzi.DaylightBias } else { tzi.StandardBias };
    // Windows Bias satisfies UTC = local + Bias, so UTC offset = -Bias.
    let utc_offset_min = (-bias_min).clamp(-720, 840);
    (utc_offset_min, is_dst)
}

unsafe fn sync_windows_timezone(ctx: &SharedCtx, show_feedback: bool) -> bool {
    let (offset_min, is_dst) = read_windows_tz();
    let mut changed = false;
    {
        let mut st = ctx.state.borrow_mut();
        st.tz_is_dst = is_dst;
        if st.settings.auto_timezone {
            if st.settings.timezone_offset_minutes != offset_min {
                st.settings.timezone_offset_minutes = offset_min;
                st.settings.timezone_offset_hours = offset_min / 60;
                st.settings.save();
                changed = true;
            }
            if show_feedback {
                let lbl = st.settings.format_tz_label();
                let dst = if is_dst { "DST active" } else { "Standard time" };
                st.show_toast(format!("Synced: {} ({})", lbl, dst));
            }
        }
    }
    changed
}

unsafe fn play_selected_sound(settings: &Settings) -> Option<String> {
    if let Some((path, label)) = audio::resolve_sound_path(settings) {
        if audio::play_sound_path(&path, settings.adhan_volume) {
            return Some(label);
        }
    }
    let _ = MessageBeep(MESSAGEBOX_STYLE(0x40));
    None
}

unsafe fn read_clipboard_text() -> Option<String> {
    const CF_UNICODETEXT: u32 = 13;
    struct ClipboardGuard;
    impl Drop for ClipboardGuard {
        fn drop(&mut self) {
            unsafe {
                let _ = CloseClipboard();
            }
        }
    }
    struct GlobalLockGuard(HGLOBAL);
    impl Drop for GlobalLockGuard {
        fn drop(&mut self) {
            unsafe {
                let _ = GlobalUnlock(self.0);
            }
        }
    }

    if OpenClipboard(None).is_err() {
        return None;
    }
    let _cb = ClipboardGuard;
    let handle = GetClipboardData(CF_UNICODETEXT).ok()?;
    let hglobal = HGLOBAL(handle.0);
    let ptr = GlobalLock(hglobal) as *const u16;
    if ptr.is_null() {
        return None;
    }
    let _lock = GlobalLockGuard(hglobal);
    let mut len = 0usize;
    while len < 4096 && *ptr.add(len) != 0 {
        len += 1;
    }
    let slice = std::slice::from_raw_parts(ptr, len);
    Some(String::from_utf16_lossy(slice))
}

unsafe fn browse_adhan_file(owner: HWND) -> Option<String> {
    let mut file_buf = [0u16; 1024];
    let filter: Vec<u16> = "Audio Files (*.mp3;*.wav;*.m4a)\0*.mp3;*.wav;*.m4a\0All Files (*.*)\0*.*\0\0"
        .encode_utf16()
        .collect();
    let title = wide_null("Select Adhan audio file");

    let mut ofn: OPENFILENAMEW = std::mem::zeroed();
    ofn.lStructSize = std::mem::size_of::<OPENFILENAMEW>() as u32;
    ofn.hwndOwner = owner;
    ofn.lpstrFilter = PCWSTR(filter.as_ptr());
    ofn.nFilterIndex = 1;
    ofn.lpstrFile = PWSTR(file_buf.as_mut_ptr());
    ofn.nMaxFile = file_buf.len() as u32;
    ofn.lpstrTitle = PCWSTR(title.as_ptr());
    ofn.Flags = OFN_PATHMUSTEXIST | OFN_FILEMUSTEXIST | OFN_NOCHANGEDIR;

    if GetOpenFileNameW(&mut ofn).as_bool() {
        let nul = file_buf.iter().position(|&c| c == 0).unwrap_or(file_buf.len());
        if nul > 0 {
            return Some(String::from_utf16_lossy(&file_buf[..nul]));
        }
    }
    None
}

unsafe fn sync_startup_registry(enabled: bool) -> std::result::Result<(), String> {
    let mut hkey = HKEY::default();
    let open_res = RegOpenKeyExW(
        HKEY_CURRENT_USER,
        w!("Software\\Microsoft\\Windows\\CurrentVersion\\Run"),
        0,
        KEY_SET_VALUE,
        &mut hkey,
    );
    if open_res.is_err() {
        return Err(format!("Registry open failed (code {})", open_res.0));
    }

    let result = if enabled {
        let mut buf = [0u16; 1024];
        let len = GetModuleFileNameW(None, &mut buf);
        if len == 0 || len as usize >= buf.len() {
            Err("Could not resolve executable path".to_string())
        } else {
            let exe_path = String::from_utf16_lossy(&buf[..len as usize]);
            let val_wide = wide_null(&format!("\"{}\"", exe_path));
            let bytes = std::slice::from_raw_parts(
                val_wide.as_ptr() as *const u8,
                val_wide.len() * std::mem::size_of::<u16>(),
            );
            let set_res = RegSetValueExW(hkey, w!("salahdesk"), 0, REG_SZ, Some(bytes));
            if set_res.is_err() {
                Err(format!("Registry write failed (code {})", set_res.0))
            } else {
                Ok(())
            }
        }
    } else {
        let del_res = RegDeleteValueW(hkey, w!("salahdesk"));
        if del_res.is_err() && del_res != ERROR_FILE_NOT_FOUND {
            Err(format!("Registry delete failed (code {})", del_res.0))
        } else {
            Ok(())
        }
    };

    let _ = RegCloseKey(hkey);
    result
}

unsafe fn build_tray_nid(hwnd: HWND, icon_small: HICON) -> NOTIFYICONDATAW {
    let mut nid: NOTIFYICONDATAW = std::mem::zeroed();
    nid.cbSize = std::mem::size_of::<NOTIFYICONDATAW>() as u32;
    nid.hWnd = hwnd;
    nid.uID = ID_TRAY_ICON;
    nid.uFlags = NIF_MESSAGE | NIF_ICON | NIF_TIP;
    nid.uCallbackMessage = WM_TRAYICON;
    nid.hIcon = icon_small;
    let tip = wide_null("salahdesk");
    let len = tip.len().min(nid.szTip.len());
    nid.szTip[..len].copy_from_slice(&tip[..len]);
    nid
}

unsafe fn add_tray_icon(hwnd: HWND, icon_small: HICON) {
    let nid = build_tray_nid(hwnd, icon_small);
    let _ = Shell_NotifyIconW(NIM_ADD, &nid);
}

unsafe fn load_ico_from_bytes(target_px: i32) -> Option<HICON> {
    if EMBEDDED_ICO.len() < 6 {
        return None;
    }
    let count = u16::from_le_bytes([EMBEDDED_ICO[4], EMBEDDED_ICO[5]]) as usize;
    if count == 0 || EMBEDDED_ICO.len() < 6 + count * 16 {
        return None;
    }
    let mut best: Option<(i32, usize, usize)> = None;
    for i in 0..count {
        let base = 6 + i * 16;
        let w = if EMBEDDED_ICO[base] == 0 {
            256
        } else {
            EMBEDDED_ICO[base] as i32
        };
        let len = u32::from_le_bytes([
            EMBEDDED_ICO[base + 8],
            EMBEDDED_ICO[base + 9],
            EMBEDDED_ICO[base + 10],
            EMBEDDED_ICO[base + 11],
        ]) as usize;
        let off = u32::from_le_bytes([
            EMBEDDED_ICO[base + 12],
            EMBEDDED_ICO[base + 13],
            EMBEDDED_ICO[base + 14],
            EMBEDDED_ICO[base + 15],
        ]) as usize;
        if off + len > EMBEDDED_ICO.len() {
            continue;
        }
        let diff = (w - target_px).abs();
        if best.map(|(bd, _, _)| diff < bd).unwrap_or(true) {
            best = Some((diff, off, len));
        }
    }
    let (_, off, len) = best?;
    CreateIconFromResourceEx(
        &EMBEDDED_ICO[off..off + len],
        true,
        0x0003_0000,
        target_px,
        target_px,
        LR_DEFAULTCOLOR,
    )
    .ok()
}

unsafe fn load_app_icon(instance: HMODULE, target_px: i32) -> HICON {
    if let Ok(h) = LoadIconW(HINSTANCE(instance.0), PCWSTR(1 as *const u16)) {
        if !h.0.is_null() {
            return h;
        }
    }
    if let Some(h) = load_ico_from_bytes(target_px) {
        return h;
    }
    LoadIconW(None, IDI_APPLICATION).unwrap_or_default()
}

unsafe fn apply_dwm_settings(hwnd: HWND, settings: &Settings) {
    let dark = BOOL(1);
    let _ = DwmSetWindowAttribute(
        hwnd,
        DWMWA_USE_IMMERSIVE_DARK_MODE,
        &dark as *const _ as *const _,
        std::mem::size_of::<BOOL>() as u32,
    );

    let corners: DWM_WINDOW_CORNER_PREFERENCE = if settings.dwm_rounded_corners {
        DWMWCP_ROUND
    } else {
        DWMWCP_DONOTROUND
    };
    let _ = DwmSetWindowAttribute(
        hwnd,
        DWMWA_WINDOW_CORNER_PREFERENCE,
        &corners as *const _ as *const _,
        std::mem::size_of::<DWM_WINDOW_CORNER_PREFERENCE>() as u32,
    );

    let backdrop: DWM_SYSTEMBACKDROP_TYPE = match settings.backdrop_material {
        BackdropMaterial::Mica => DWMSBT_MAINWINDOW,
        BackdropMaterial::Acrylic => DWMSBT_TRANSIENTWINDOW,
        BackdropMaterial::Solid => DWMSBT_NONE,
    };
    let _ = DwmSetWindowAttribute(
        hwnd,
        DWMWA_SYSTEMBACKDROP_TYPE,
        &backdrop as *const _ as *const _,
        std::mem::size_of::<DWM_SYSTEMBACKDROP_TYPE>() as u32,
    );

    // Suppress Windows 11's bright white WS_THICKFRAME border on dark theme.
    const DWM_COLOR_NONE: u32 = 0xFFFF_FFFE; // dwmapi.h DWMWA_COLOR_NONE
    let border_color: u32 = if settings.dwm_rounded_corners {
        0x0040_3D3D // subtle dark grey (#3D3D40 in 0x00BBGGRR)
    } else {
        DWM_COLOR_NONE
    };
    let _ = DwmSetWindowAttribute(
        hwnd,
        DWMWA_BORDER_COLOR,
        &border_color as *const _ as *const _,
        std::mem::size_of::<u32>() as u32,
    );

    let m = if settings.dwm_rounded_corners && settings.backdrop_material != BackdropMaterial::Solid {
        1
    } else {
        0
    };
    let margins = MARGINS {
        cxLeftWidth: m,
        cxRightWidth: m,
        cyTopHeight: m,
        cyBottomHeight: m,
    };
    let _ = DwmExtendFrameIntoClientArea(hwnd, &margins);
}

unsafe fn apply_dwm_widget(hwnd: HWND, settings: &Settings) {
    let dark = BOOL(1);
    let _ = DwmSetWindowAttribute(
        hwnd,
        DWMWA_USE_IMMERSIVE_DARK_MODE,
        &dark as *const _ as *const _,
        std::mem::size_of::<BOOL>() as u32,
    );

    let corners: DWM_WINDOW_CORNER_PREFERENCE = if settings.widget_corner_radius >= 6 && settings.dwm_rounded_corners {
        DWMWCP_ROUND
    } else {
        DWMWCP_DONOTROUND
    };
    let _ = DwmSetWindowAttribute(
        hwnd,
        DWMWA_WINDOW_CORNER_PREFERENCE,
        &corners as *const _ as *const _,
        std::mem::size_of::<DWM_WINDOW_CORNER_PREFERENCE>() as u32,
    );

    const DWM_COLOR_NONE: u32 = 0xFFFF_FFFE; // dwmapi.h DWMWA_COLOR_NONE
    let no_border: u32 = DWM_COLOR_NONE;
    let _ = DwmSetWindowAttribute(
        hwnd,
        DWMWA_BORDER_COLOR,
        &no_border as *const _ as *const _,
        std::mem::size_of::<u32>() as u32,
    );

    let backdrop: DWM_SYSTEMBACKDROP_TYPE = match settings.surface_style {
        SurfaceStyle::Solid => DWMSBT_NONE,
        SurfaceStyle::Blur => DWMSBT_TRANSIENTWINDOW,
        SurfaceStyle::LiquidGlass => match settings.glass_blur_preset {
            GlassBlurPreset::Subtle => DWMSBT_MAINWINDOW,
            GlassBlurPreset::Clear | GlassBlurPreset::Frosted => DWMSBT_TRANSIENTWINDOW,
        },
    };
    let _ = DwmSetWindowAttribute(
        hwnd,
        DWMWA_SYSTEMBACKDROP_TYPE,
        &backdrop as *const _ as *const _,
        std::mem::size_of::<DWM_SYSTEMBACKDROP_TYPE>() as u32,
    );

    // Extend DWM glass frame across the entire client area so premultiplied alpha
    // exposes real backdrop blur without WS_EX_LAYERED/LWA_ALPHA fading text.
    let margins = MARGINS {
        cxLeftWidth: -1,
        cxRightWidth: -1,
        cyTopHeight: -1,
        cyBottomHeight: -1,
    };
    let _ = DwmExtendFrameIntoClientArea(hwnd, &margins);
}

unsafe fn update_widget_timer(ctx: &SharedCtx) {
    let wh = ctx.widget_hwnd.get();
    if wh.0.is_null() {
        return;
    }
    let show_sec = ctx.state.borrow().settings.show_seconds;
    let settings_open = !ctx.settings_hwnd.get().0.is_null();
    let desired = if show_sec || settings_open {
        1000u32
    } else {
        // Align idle wakeups strictly to the top of the next minute (~1 wakeup/min).
        let now = GetLocalTime();
        let secs_left = (60u32.saturating_sub(now.wSecond as u32)).max(1);
        secs_left * 1000 + 120
    };
    if ctx.timer_interval_ms.get() != desired || (!show_sec && !settings_open) {
        SetTimer(wh, TIMER_TICK_ID, desired, None);
        ctx.timer_interval_ms.set(desired);
    }
}

unsafe fn compute_widget_rect(settings: &Settings, dpi: f32) -> (i32, i32, i32, i32) {
    let scale = dpi / 96.0;
    let (lw, lh) = settings.widget_logical_size();
    let pw = (lw * scale).round() as i32;
    let ph = (lh * scale).round() as i32;

    if let Some([x, y]) = settings.widget_pos {
        return (x, y, pw, ph);
    }

    let sw = GetSystemMetrics(SM_CXSCREEN).max(pw + 32);
    let sh = GetSystemMetrics(SM_CYSCREEN).max(ph + 80);
    let margin = (settings.edge_margin_px as f32 * scale).round() as i32;
    let taskbar_pad = (48.0 * scale).round() as i32;

    let x = match settings.screen_corner {
        ScreenCorner::TopLeft | ScreenCorner::BottomLeft => margin,
        ScreenCorner::TopRight | ScreenCorner::BottomRight => (sw - pw - margin).max(0),
    };
    let y = match settings.screen_corner {
        ScreenCorner::TopLeft | ScreenCorner::TopRight => margin,
        ScreenCorner::BottomLeft | ScreenCorner::BottomRight => (sh - ph - margin - taskbar_pad).max(0),
    };
    (x, y, pw, ph)
}

unsafe extern "system" fn find_defview_host_cb(hwnd: HWND, lparam: LPARAM) -> BOOL {
    if let Ok(def) = FindWindowExW(hwnd, HWND::default(), w!("SHELLDLL_DefView"), PCWSTR::null()) {
        if !def.0.is_null() {
            let out = lparam.0 as *mut HWND;
            *out = hwnd;
            return BOOL(0);
        }
    }
    BOOL(1)
}

unsafe fn attach_to_desktop_layer(widget_hwnd: HWND) {
    // Prefer the window hosting SHELLDLL_DefView (Progman or WorkerW) so Win+D
    // keeps the widget visible on Windows 10/11; fall back to Progman.
    let progman = FindWindowW(w!("Progman"), None).unwrap_or_default();
    let mut host = HWND::default();

    if !progman.0.is_null() {
        if let Ok(def) = FindWindowExW(progman, HWND::default(), w!("SHELLDLL_DefView"), PCWSTR::null()) {
            if !def.0.is_null() {
                host = progman;
            }
        }
    }
    if host.0.is_null() {
        let _ = EnumWindows(Some(find_defview_host_cb), LPARAM(&mut host as *mut HWND as isize));
    }
    if host.0.is_null() {
        host = progman;
    }
    if !host.0.is_null() {
        SetWindowLongPtrW(widget_hwnd, GWLP_HWNDPARENT, host.0 as isize);
    }
}

unsafe fn sync_widget_window(ctx: &SharedCtx, reposition: bool) {
    let wh = ctx.widget_hwnd.get();
    if wh.0.is_null() {
        return;
    }
    let settings = ctx.state.borrow().settings.clone();
    let dpi = GetDpiForWindow(wh).max(96) as f32;
    ctx.widget_dpi.set(dpi);

    let (x, y, pw, ph) = compute_widget_rect(&settings, dpi);

    // Keep WS_EX_TOOLWINDOW only; never WS_EX_TOPMOST and no WS_EX_LAYERED/LWA_ALPHA
    // (which conflicts with DWM system backdrops and fades text/icons).
    let mut ex = GetWindowLongPtrW(wh, GWL_EXSTYLE) as u32;
    ex |= WS_EX_TOOLWINDOW.0;
    ex &= !windows::Win32::UI::WindowsAndMessaging::WS_EX_TOPMOST.0;
    ex &= !windows::Win32::UI::WindowsAndMessaging::WS_EX_LAYERED.0;
    SetWindowLongPtrW(wh, GWL_EXSTYLE, ex as isize);

    if reposition {
        let _ = SetWindowPos(wh, HWND_BOTTOM, x, y, pw, ph, SWP_NOACTIVATE);
    } else {
        let _ = SetWindowPos(wh, HWND_BOTTOM, 0, 0, pw, ph, SWP_NOMOVE | SWP_NOACTIVATE);
    }

    apply_dwm_widget(wh, &settings);

    let _ = ShowWindow(wh, if settings.show_widget { SW_SHOW } else { SW_HIDE });
    if settings.show_widget {
        let _ = PostMessageW(wh, WM_USER_INVALIDATE_GLASS, WPARAM(1), LPARAM(0));
        let _ = InvalidateRect(wh, None, false);
    } else {
        // Release optical glass bitmap immediately while widget is hidden.
        let _ = PostMessageW(wh, WM_USER_INVALIDATE_GLASS, WPARAM(0), LPARAM(0));
    }
    update_widget_timer(ctx);
}

unsafe fn open_settings_window(ctx: &Rc<SharedCtx>) {
    let existing = ctx.settings_hwnd.get();
    if !existing.0.is_null() {
        let _ = ShowWindow(existing, SW_RESTORE);
        let _ = SetForegroundWindow(existing);
        let _ = InvalidateRect(existing, None, false);
        return;
    }

    let settings = ctx.state.borrow().settings.clone();
    // WS_POPUP | WS_THICKFRAME | WS_SYSMENU | WS_MINIMIZEBOX | WS_MAXIMIZEBOX
    // intentionally omits WS_CAPTION so Windows never renders a duplicate title bar.
    let Ok(hwnd) = CreateWindowExW(
        WINDOW_EX_STYLE::default(),
        w!("salahdesk_settings_class"),
        w!("salahdesk"),
        WS_POPUP | WS_THICKFRAME | WS_SYSMENU | WS_MINIMIZEBOX | WS_MAXIMIZEBOX,
        CW_USEDEFAULT,
        CW_USEDEFAULT,
        1220,
        780,
        None,
        None,
        ctx.instance,
        None,
    ) else {
        return;
    };

    let _ = SendMessageW(hwnd, WM_SETICON, WPARAM(ICON_BIG as usize), LPARAM(ctx.icon_big.0 as isize));
    let _ = SendMessageW(hwnd, WM_SETICON, WPARAM(ICON_SMALL as usize), LPARAM(ctx.icon_small.0 as isize));

    let sw = GetSystemMetrics(SM_CXSCREEN);
    let sh = GetSystemMetrics(SM_CYSCREEN);
    let s_dpi = GetDpiForWindow(hwnd).max(96) as f32;
    ctx.settings_dpi.set(s_dpi);
    let scale = s_dpi / 96.0;
    let w_px = (1180.0 * scale).round() as i32;
    let h_px = (760.0 * scale).round() as i32;
    let cx = ((sw - w_px) / 2).max(20);
    let cy = ((sh - h_px) / 2).max(20);
    let _ = SetWindowPos(hwnd, HWND::default(), cx, cy, w_px, h_px, SET_WINDOW_POS_FLAGS(SWP_NOZORDER.0));

    apply_dwm_settings(hwnd, &settings);

    let mut src = RECT::default();
    let _ = GetClientRect(hwnd, &mut src);
    let Ok(renderer) = Renderer::new(
        hwnd,
        (src.right - src.left).max(1) as u32,
        (src.bottom - src.top).max(1) as u32,
        s_dpi,
        &settings,
        false,
    ) else {
        let _ = DestroyWindow(hwnd);
        return;
    };

    let data = Box::new(SettingsWinData {
        ctx: Rc::clone(ctx),
        renderer,
    });
    SetWindowLongPtrW(hwnd, GWLP_USERDATA, Box::into_raw(data) as isize);
    ctx.settings_hwnd.set(hwnd);
    ctx.state.borrow_mut().sync_hex_fields();

    let _ = ShowWindow(hwnd, SW_SHOW);
    let _ = SetForegroundWindow(hwnd);
    let _ = InvalidateRect(hwnd, None, false);
    update_widget_timer(ctx);
}

unsafe fn destroy_settings_window(ctx: &Rc<SharedCtx>) {
    let sh = ctx.settings_hwnd.get();
    if sh.0.is_null() {
        return;
    }
    {
        let mut st = ctx.state.borrow_mut();
        st.focused_field = None;
        st.dragging_slider = None;
        st.settings.save();
    }
    ctx.settings_hwnd.set(HWND::default());
    let _ = DestroyWindow(sh);
    update_widget_timer(ctx);
    trim_working_set();
}

unsafe fn show_context_menu(_anchor_hwnd: HWND, ctx: &Rc<SharedCtx>, from_tray: bool) {
    let (widget_visible, locked, accent_rgb, bg_rgb, corner_radius) = {
        let st = ctx.state.borrow();
        (
            st.settings.show_widget,
            st.settings.lock_position,
            st.settings.accent_rgb,
            st.settings.widget_bg_rgb,
            st.settings.widget_corner_radius,
        )
    };

    let items = [
        MenuItem::item(IDM_OPEN_SETTINGS, "Settings\u{2026}", false),
        MenuItem::sep(),
        MenuItem::item(
            IDM_TOGGLE_WIDGET,
            if widget_visible { "Hide Widget" } else { "Show Widget" },
            false,
        ),
        MenuItem::item(IDM_LOCK_POSITION, "Lock Position", locked),
        MenuItem::item(IDM_RESET_POS, "Reset Widget Position", false),
        MenuItem::sep(),
        MenuItem::danger(IDM_EXIT, "Exit salahdesk"),
    ];

    let mut pt = POINT::default();
    let _ = GetCursorPos(&mut pt);
    let chosen = menu::show_themed_menu(
        ctx.instance,
        pt,
        &items,
        accent_rgb,
        bg_rgb,
        corner_radius,
        from_tray,
    );

    if let Some(cmd) = chosen {
        match cmd {
            IDM_OPEN_SETTINGS => open_settings_window(ctx),
            IDM_TOGGLE_WIDGET => {
                {
                    let mut st = ctx.state.borrow_mut();
                    st.settings.show_widget = !st.settings.show_widget;
                    st.settings.save();
                }
                sync_widget_window(ctx, false);
                let sh = ctx.settings_hwnd.get();
                if !sh.0.is_null() {
                    let _ = InvalidateRect(sh, None, false);
                }
            }
            IDM_LOCK_POSITION => {
                {
                    let mut st = ctx.state.borrow_mut();
                    st.settings.lock_position = !st.settings.lock_position;
                    st.settings.save();
                }
                let sh = ctx.settings_hwnd.get();
                if !sh.0.is_null() {
                    let _ = InvalidateRect(sh, None, false);
                }
            }
            IDM_RESET_POS => {
                {
                    let mut st = ctx.state.borrow_mut();
                    st.settings.widget_pos = None;
                    st.settings.save();
                }
                sync_widget_window(ctx, true);
            }
            IDM_EXIT => {
                ctx.state.borrow().settings.save();
                PostQuitMessage(0);
            }
            _ => {}
        }
    }

    if ctx.settings_hwnd.get().0.is_null() && ctx.state.borrow().settings.trim_memory_idle {
        trim_working_set();
    }
}

#[inline]
fn loword(val: isize) -> i16 {
    (val & 0xFFFF) as i16
}

#[inline]
fn hiword(val: isize) -> i16 {
    ((val >> 16) & 0xFFFF) as i16
}

#[inline]
fn key_down(vk: u16) -> bool {
    unsafe { (GetKeyState(vk as i32) as u16 & 0x8000) != 0 }
}

unsafe fn handle_settings_action(hwnd: HWND, ctx: &Rc<SharedCtx>, action: ControlAction) {
    let mut reposition_widget = false;
    let mut should_close = false;
    let mut should_trim = false;
    let mut sys_cmd: Option<usize> = None;
    let mut want_browse_adhan = false;
    let mut want_test_adhan = false;
    let mut want_stop_audio = false;
    let mut want_download_url: Option<(String, bool)> = None;
    let mut want_sync_tz = false;

    {
        let mut state = ctx.state.borrow_mut();
        match action {
            ControlAction::ToggleSidebar => state.sidebar_open = !state.sidebar_open,
            ControlAction::NavBack => state.go_back(),
            ControlAction::NavForward => state.go_forward(),
            ControlAction::MinimizeWindow => {
                // Defer via PostMessageW after dropping RefCell borrow to prevent re-entrant WM_SIZE panic.
                sys_cmd = Some(SC_MINIMIZE as usize);
            }
            ControlAction::MaximizeWindow => {
                let cmd = if IsZoomed(hwnd).as_bool() {
                    SC_RESTORE
                } else {
                    SC_MAXIMIZE
                };
                sys_cmd = Some(cmd as usize);
            }
            ControlAction::CloseWindow => {
                should_close = true;
            }
            ControlAction::FocusField(field) => {
                state.focused_field = Some(field);
            }
            ControlAction::ClearSearch => {
                state.search_query.clear();
                state.focused_field = Some(TextFieldId::Search);
            }
            ControlAction::SelectPage(p) => {
                state.focused_field = None;
                state.navigate(p);
            }
            ControlAction::SelectSearchResult(p, id) => {
                state.search_query.clear();
                state.focused_field = None;
                state.navigate(p);
                state.highlight_id = Some(id);
            }

            // General
            ControlAction::ToggleStartup => {
                let target = !state.settings.launch_at_startup;
                match sync_startup_registry(target) {
                    Ok(()) => {
                        state.settings.launch_at_startup = target;
                    }
                    Err(err) => {
                        state.show_toast(format!("Startup update failed: {}", err));
                    }
                }
            }
            ControlAction::SetClockFormat(is_24) => {
                state.settings.clock_format = if is_24 {
                    ClockFormat::Hour24
                } else {
                    ClockFormat::Hour12
                };
            }
            ControlAction::ToggleShowSeconds => state.settings.show_seconds = !state.settings.show_seconds,
            ControlAction::ToggleShowHijri => state.settings.show_hijri_date = !state.settings.show_hijri_date,
            ControlAction::CycleLanguage => {
                let next = (state.settings.language_index + 1) % LANGUAGES.len();
                state.settings.language_index = next;
                let lang = LANGUAGES[next];
                state.show_toast(format!("Language: {}", lang));
            }
            ControlAction::ResetDefaults => {
                let completed = state.settings.onboarding_completed;
                state.settings = Settings::default();
                state.settings.onboarding_completed = completed;
                state.sync_hex_fields();
                apply_dwm_settings(hwnd, &state.settings);
                state.show_toast("All settings restored to defaults");
                reposition_widget = true;
            }

            // Prayer Times
            ControlAction::CycleMethod => {
                state.settings.calculation_method = state.settings.calculation_method.cycle_next();
            }
            ControlAction::SetAsrHanafi(hanafi) => {
                state.settings.asr_method = if hanafi {
                    AsrMethod::Hanafi
                } else {
                    AsrMethod::Shafi
                };
            }
            ControlAction::CycleHighLat => {
                state.settings.high_latitude_rule = state.settings.high_latitude_rule.cycle_next();
            }
            ControlAction::StepHijriOffset(d) => {
                state.settings.hijri_offset_days = (state.settings.hijri_offset_days + d).clamp(-3, 3);
            }
            ControlAction::StepPrayerOffset(idx, d) => match idx {
                0 => state.settings.offsets.fajr = (state.settings.offsets.fajr + d).clamp(-60, 60),
                1 => state.settings.offsets.sunrise = (state.settings.offsets.sunrise + d).clamp(-60, 60),
                2 => state.settings.offsets.dhuhr = (state.settings.offsets.dhuhr + d).clamp(-60, 60),
                3 => state.settings.offsets.asr = (state.settings.offsets.asr + d).clamp(-60, 60),
                4 => state.settings.offsets.maghrib = (state.settings.offsets.maghrib + d).clamp(-60, 60),
                5 => state.settings.offsets.isha = (state.settings.offsets.isha + d).clamp(-60, 60),
                _ => {}
            },
            ControlAction::ClearOffsets => {
                state.settings.offsets = Default::default();
                state.show_toast("Prayer offsets cleared");
            }

            // Appearance — Colors, Backdrop & Density
            ControlAction::SetAccentSwatch(i) => {
                let rgb = ACCENT_SWATCHES[i % ACCENT_SWATCHES.len()];
                state.settings.accent_rgb = rgb;
                state.accent_hex = rgb_to_hex(rgb);
            }
            ControlAction::SetBgSwatch(i) => {
                let rgb = BG_SWATCHES[i % BG_SWATCHES.len()];
                state.settings.widget_bg_rgb = rgb;
                state.bg_hex = rgb_to_hex(rgb);
            }
            ControlAction::SetBorderSwatch(i) => {
                let rgb = BORDER_SWATCHES[i % BORDER_SWATCHES.len()];
                state.settings.widget_border_rgb = rgb;
                state.border_hex = rgb_to_hex(rgb);
            }
            ControlAction::SetBackdrop(m) => {
                state.settings.backdrop_material = match m {
                    1 => BackdropMaterial::Acrylic,
                    2 => BackdropMaterial::Solid,
                    _ => BackdropMaterial::Mica,
                };
                apply_dwm_settings(hwnd, &state.settings);
            }
            ControlAction::SetSurfaceStyle(m) => {
                state.settings.surface_style = match m {
                    1 => SurfaceStyle::Blur,
                    2 => SurfaceStyle::LiquidGlass,
                    _ => SurfaceStyle::Solid,
                };
                state.settings.widget_blur_enabled = state.settings.surface_style != SurfaceStyle::Solid;
            }
            ControlAction::SetGlassBlurPreset(p) => {
                state.settings.glass_blur_preset = match p {
                    0 => GlassBlurPreset::Subtle,
                    2 => GlassBlurPreset::Frosted,
                    _ => GlassBlurPreset::Clear,
                };
            }
            ControlAction::ToggleWidgetBlur => {
                let next = !state.settings.widget_blur_enabled;
                state.settings.widget_blur_enabled = next;
                state.settings.surface_style = if next {
                    SurfaceStyle::Blur
                } else {
                    SurfaceStyle::Solid
                };
            }
            ControlAction::SetDensity(compact) => {
                state.settings.density = if compact {
                    DensityMode::Compact
                } else {
                    DensityMode::Comfortable
                };
            }
            ControlAction::ToggleWidgetBorder => {
                state.settings.widget_border_enabled = !state.settings.widget_border_enabled;
            }

            // Appearance — Typography
            ControlAction::CycleFontFamily => {
                let next = (state.settings.font_family_index + 1) % FONT_FAMILIES.len();
                state.settings.font_family_index = next;
                state.show_toast(format!("Font: {}", FONT_FAMILIES[next]));
            }
            ControlAction::CycleFontWeight => {
                state.settings.widget_font_weight = state.settings.widget_font_weight.cycle_next();
            }

            // Appearance — Content toggles
            ControlAction::ToggleCityHeader => state.settings.show_city_header = !state.settings.show_city_header,
            ControlAction::ToggleShowCountdown => state.settings.show_countdown = !state.settings.show_countdown,
            ControlAction::ToggleShowPrayerNames => state.settings.show_prayer_names = !state.settings.show_prayer_names,
            ControlAction::ToggleArabicNames => state.settings.show_arabic_names = !state.settings.show_arabic_names,
            ControlAction::TogglePrayerIcons => state.settings.show_prayer_icons = !state.settings.show_prayer_icons,
            ControlAction::ToggleShowSunrise => state.settings.show_sunrise_on_widget = !state.settings.show_sunrise_on_widget,

            // Location
            ControlAction::CycleCity => {
                let next = (state.settings.city_index + 1) % CITY_PRESETS.len();
                state.settings.apply_city_preset(next);
                let city = state.settings.city_name.clone();
                state.show_toast(format!("Location set to {}", city));
            }
            ControlAction::ToggleAutoTimezone => {
                state.settings.auto_timezone = !state.settings.auto_timezone;
                if state.settings.auto_timezone {
                    want_sync_tz = true;
                }
            }
            ControlAction::SyncTimezoneNow => {
                want_sync_tz = true;
            }
            ControlAction::StepLatitude(d) => state.settings.latitude = (state.settings.latitude + d as f64 * 0.5).clamp(-90.0, 90.0),
            ControlAction::StepLongitude(d) => state.settings.longitude = (state.settings.longitude + d as f64 * 0.5).clamp(-180.0, 180.0),
            ControlAction::StepElevation(d) => state.settings.elevation_meters = (state.settings.elevation_meters + d * 50).clamp(0, 6000),
            ControlAction::StepTimezone(d) => {
                let next_min = (state.settings.timezone_offset_minutes + d * 30).clamp(-720, 840);
                state.settings.timezone_offset_minutes = next_min;
                state.settings.timezone_offset_hours = next_min / 60;
            }

            // Desktop Mode
            ControlAction::ToggleWidgetVisible => state.settings.show_widget = !state.settings.show_widget,
            ControlAction::SetWidgetLayout(m) => {
                state.settings.widget_layout = match m {
                    1 => WidgetLayout::Horizontal,
                    2 => WidgetLayout::Compact,
                    _ => WidgetLayout::Vertical,
                };
                reposition_widget = state.settings.widget_pos.is_none();
            }
            ControlAction::CycleScreenCorner => {
                state.settings.screen_corner = state.settings.screen_corner.cycle_next();
                state.settings.widget_pos = None;
                reposition_widget = true;
            }
            ControlAction::ToggleSnapToEdges => state.settings.snap_to_edges = !state.settings.snap_to_edges,
            ControlAction::ToggleLockPosition => state.settings.lock_position = !state.settings.lock_position,
            ControlAction::ResetWidgetPosition => {
                state.settings.widget_pos = None;
                reposition_widget = true;
                state.show_toast("Widget position reset");
            }

            // Notifications
            ControlAction::ToggleNotifications => state.settings.notifications_enabled = !state.settings.notifications_enabled,
            ControlAction::SetLeadTime(m) => state.settings.lead_time_minutes = m,
            ControlAction::TogglePlayAdhan => state.settings.play_adhan_audio = !state.settings.play_adhan_audio,
            ControlAction::SelectSoundPreset(code) => {
                let preset = SoundPreset::from_code(code);
                state.settings.selected_sound = preset;
                state.settings.play_adhan_audio = true;
                state.show_toast(format!("Sound: {}", preset.label()));
            }
            ControlAction::BrowseAdhanAudio => want_browse_adhan = true,
            ControlAction::DownloadSoundUrl => {
                if !state.url_downloading {
                    let url = state.sound_url.trim().to_string();
                    if url.is_empty() {
                        state.show_toast("Paste a direct audio URL first");
                    } else {
                        state.url_downloading = true;
                        state.show_toast("Downloading sound\u{2026}");
                        want_download_url = Some((url, state.settings.portable_config_mode));
                    }
                }
            }
            ControlAction::TestAdhanAudio => want_test_adhan = true,
            ControlAction::StopAudioPreview => want_stop_audio = true,
            ControlAction::ClearAdhanAudio => {
                state.settings.adhan_audio_path = None;
                state.settings.selected_sound = SoundPreset::DefaultAdhan;
                state.show_toast("Reset to embedded Default Adhan");
            }
            ControlAction::ToggleQuietHours => state.settings.quiet_hours_enabled = !state.settings.quiet_hours_enabled,
            ControlAction::TogglePrayerAlert(i) => match i {
                0 => state.settings.alerts.fajr = !state.settings.alerts.fajr,
                1 => state.settings.alerts.sunrise = !state.settings.alerts.sunrise,
                2 => state.settings.alerts.dhuhr = !state.settings.alerts.dhuhr,
                3 => state.settings.alerts.asr = !state.settings.alerts.asr,
                4 => state.settings.alerts.maghrib = !state.settings.alerts.maghrib,
                5 => state.settings.alerts.isha = !state.settings.alerts.isha,
                _ => {}
            },

            // Advanced
            ControlAction::ToggleHwAccel => state.settings.hardware_acceleration = !state.settings.hardware_acceleration,
            ControlAction::ToggleDwmCorners => {
                state.settings.dwm_rounded_corners = !state.settings.dwm_rounded_corners;
                apply_dwm_settings(hwnd, &state.settings);
            }
            ControlAction::ToggleTrimMemory => state.settings.trim_memory_idle = !state.settings.trim_memory_idle,
            ControlAction::TrimMemoryNow => {
                should_trim = true;
                state.show_toast("Working set trimmed");
            }
            ControlAction::TogglePortableConfig => {
                let portable = !state.settings.portable_config_mode;
                match state.settings.migrate_config(portable) {
                    Ok(()) => state.show_toast(if portable {
                        "Moved config to salahdesk.json"
                    } else {
                        "Moved config to AppData\\salahdesk\\settings.json"
                    }),
                    Err(e) => state.show_toast(format!("Config move failed: {}", e)),
                }
            }
            ControlAction::ToggleLogging => state.settings.diagnostic_logging = !state.settings.diagnostic_logging,
            ControlAction::OpenTutorial => {
                state.onboarding_open = true;
                state.onboarding_step = 0;
            }
            ControlAction::OnboardingNext => {
                state.onboarding_step = (state.onboarding_step + 1).min(3);
            }
            ControlAction::OnboardingBack => {
                state.onboarding_step = state.onboarding_step.saturating_sub(1);
            }
            ControlAction::OnboardingDismiss => {
                state.onboarding_open = false;
                state.settings.onboarding_completed = true;
            }
            _ => {}
        }
        state.settings.save();
    }

    if let Some(cmd) = sys_cmd {
        let _ = PostMessageW(hwnd, WM_SYSCOMMAND, WPARAM(cmd), LPARAM(0));
        return;
    }

    if want_sync_tz {
        sync_windows_timezone(ctx, true);
    }

    if want_stop_audio {
        audio::stop_audio();
        ctx.state.borrow_mut().show_toast("Audio stopped");
    }

    if want_browse_adhan {
        if let Some(picked) = browse_adhan_file(hwnd) {
            let fname = Path::new(&picked)
                .file_name()
                .and_then(|n| n.to_str())
                .unwrap_or("audio")
                .to_string();
            let mut st = ctx.state.borrow_mut();
            st.settings.adhan_audio_path = Some(picked);
            st.settings.selected_sound = SoundPreset::Custom;
            st.settings.play_adhan_audio = true;
            st.settings.save();
            st.show_toast(format!("Custom sound: {}", fname));
        }
    }

    if let Some((url, portable)) = want_download_url {
        let wh_raw = ctx.widget_hwnd.get().0 as usize;
        std::thread::spawn(move || {
            let res = audio::download_sound_url(&url, portable);
            let raw = Box::into_raw(Box::new(res));
            let wh = HWND(wh_raw as *mut _);
            unsafe {
                if PostMessageW(wh, WM_USER_URL_DOWNLOAD_DONE, WPARAM(0), LPARAM(raw as isize))
                    .is_err()
                {
                    drop(Box::from_raw(raw));
                }
            }
        });
    }

    if want_test_adhan {
        let settings_snap = ctx.state.borrow().settings.clone();
        let played = play_selected_sound(&settings_snap);
        let msg = match played {
            Some(label) => format!("Playing: {}", label),
            None => "Playback failed — played system chime".to_string(),
        };
        ctx.state.borrow_mut().show_toast(msg);
    }

    if should_close {
        destroy_settings_window(ctx);
        return;
    }

    sync_widget_window(ctx, reposition_widget);
    if should_trim {
        trim_working_set();
    }
}

// ============================================================
// Widget Window Procedure (Win+D persistent desktop layer + tray)
// ============================================================
unsafe extern "system" fn widget_wnd_proc(
    hwnd: HWND,
    msg: u32,
    wparam: WPARAM,
    lparam: LPARAM,
) -> LRESULT {
    if msg == WM_CREATE {
        let cs = &*(lparam.0 as *const CREATESTRUCTW);
        if !cs.lpCreateParams.is_null() {
            SetWindowLongPtrW(hwnd, GWLP_USERDATA, cs.lpCreateParams as isize);
        }
        return LRESULT(0);
    }

    let ptr = GetWindowLongPtrW(hwnd, GWLP_USERDATA) as *mut WidgetWinData;
    if ptr.is_null() {
        return DefWindowProcW(hwnd, msg, wparam, lparam);
    }
    let data = &mut *ptr;

    match msg {
        WM_WINDOWPOSCHANGING => {
            if !data.dragging {
                let wp = &mut *(lparam.0 as *mut WINDOWPOS);
                wp.hwndInsertAfter = HWND_BOTTOM;
                wp.flags = SET_WINDOW_POS_FLAGS(wp.flags.0 & !SWP_NOZORDER.0);
            }
            LRESULT(0)
        }
        WM_TRAYICON => {
            let ev = (lparam.0 & 0xFFFF) as u32;
            if ev == WM_RBUTTONUP {
                show_context_menu(hwnd, &data.ctx, true);
            } else if ev == WM_LBUTTONDBLCLK || ev == WM_LBUTTONUP {
                let visible = data.ctx.state.borrow().settings.show_widget;
                if !visible {
                    {
                        let mut st = data.ctx.state.borrow_mut();
                        st.settings.show_widget = true;
                        st.settings.save();
                    }
                    sync_widget_window(&data.ctx, false);
                } else {
                    open_settings_window(&data.ctx);
                }
            }
            LRESULT(0)
        }
        WM_RBUTTONUP => {
            show_context_menu(hwnd, &data.ctx, false);
            LRESULT(0)
        }
        WM_LBUTTONDBLCLK => {
            if data.drag_pending.take().is_some() {
                let _ = ReleaseCapture();
            }
            let ctx = Rc::clone(&data.ctx);
            open_settings_window(&ctx);
            LRESULT(0)
        }
        WM_LBUTTONDOWN => {
            let locked = data.ctx.state.borrow().settings.lock_position;
            if !locked {
                let mut pt = POINT::default();
                let _ = GetCursorPos(&mut pt);
                data.drag_pending = Some(pt);
                SetCapture(hwnd);
            }
            LRESULT(0)
        }
        WM_MOUSEMOVE => {
            if let Some(start) = data.drag_pending {
                let mut cur = POINT::default();
                if GetCursorPos(&mut cur).is_ok() {
                    let dx = (cur.x - start.x).abs();
                    let dy = (cur.y - start.y).abs();
                    let tx = GetSystemMetrics(SM_CXDRAG).max(4);
                    let ty = GetSystemMetrics(SM_CYDRAG).max(4);
                    if dx >= tx || dy >= ty {
                        data.drag_pending = None;
                        let _ = ReleaseCapture();
                        let _ = SendMessageW(hwnd, WM_NCLBUTTONDOWN, WPARAM(HTCAPTION as usize), LPARAM(0));
                    }
                }
            }
            LRESULT(0)
        }
        WM_LBUTTONUP => {
            if data.drag_pending.take().is_some() {
                let _ = ReleaseCapture();
            }
            LRESULT(0)
        }
        WM_ENTERSIZEMOVE => {
            data.dragging = true;
            LRESULT(0)
        }
        WM_EXITSIZEMOVE => {
            data.dragging = false;
            let mut wr = RECT::default();
            if GetWindowRect(hwnd, &mut wr).is_ok() {
                let mut nx = wr.left;
                let mut ny = wr.top;
                let ww = wr.right - wr.left;
                let wh = wr.bottom - wr.top;
                let snap = data.ctx.state.borrow().settings.snap_to_edges;
                if snap {
                    let hmon = MonitorFromWindow(hwnd, MONITOR_DEFAULTTONEAREST);
                    let mut mi = MONITORINFO {
                        cbSize: std::mem::size_of::<MONITORINFO>() as u32,
                        ..Default::default()
                    };
                    if GetMonitorInfoW(hmon, &mut mi).as_bool() {
                        let work = mi.rcWork;
                        let thresh = 20;
                        if (nx - work.left).abs() <= thresh {
                            nx = work.left;
                        } else if ((nx + ww) - work.right).abs() <= thresh {
                            nx = work.right - ww;
                        } else {
                            nx = ((nx as f32 / 16.0).round() * 16.0) as i32;
                        }
                        if (ny - work.top).abs() <= thresh {
                            ny = work.top;
                        } else if ((ny + wh) - work.bottom).abs() <= thresh {
                            ny = work.bottom - wh;
                        } else {
                            ny = ((ny as f32 / 16.0).round() * 16.0) as i32;
                        }
                    }
                    let _ = SetWindowPos(hwnd, HWND_BOTTOM, nx, ny, 0, 0, SWP_NOSIZE | SWP_NOACTIVATE);
                }
                let mut st = data.ctx.state.borrow_mut();
                st.settings.widget_pos = Some([nx, ny]);
                st.settings.save();
            }
            data.renderer.invalidate_glass();
            let _ = InvalidateRect(hwnd, None, false);
            LRESULT(0)
        }
        WM_DISPLAYCHANGE => {
            data.renderer.invalidate_glass();
            let _ = InvalidateRect(hwnd, None, false);
            LRESULT(0)
        }
        WM_SETTINGCHANGE => {
            if wparam.0 == SPI_SETDESKWALLPAPER.0 as usize || wparam.0 == 0 {
                data.renderer.invalidate_glass();
                let _ = InvalidateRect(hwnd, None, false);
            }
            LRESULT(0)
        }
        WM_TIMECHANGE => {
            let _ = sync_windows_timezone(&data.ctx, false);
            let _ = InvalidateRect(hwnd, None, false);
            let sh = data.ctx.settings_hwnd.get();
            if !sh.0.is_null() {
                let _ = InvalidateRect(sh, None, false);
            }
            LRESULT(0)
        }
        WM_USER_INVALIDATE_GLASS => {
            if wparam.0 == 0 {
                data.renderer.release_glass_cache();
            } else {
                data.renderer.invalidate_glass();
            }
            LRESULT(0)
        }
        WM_USER_URL_DOWNLOAD_DONE => {
            if lparam.0 != 0 {
                let res = *Box::from_raw(lparam.0 as *mut std::result::Result<String, String>);
                {
                    let mut st = data.ctx.state.borrow_mut();
                    st.url_downloading = false;
                    match res {
                        Ok(path) => {
                            let fname = Path::new(&path)
                                .file_name()
                                .and_then(|n| n.to_str())
                                .unwrap_or("custom audio")
                                .to_string();
                            st.settings.adhan_audio_path = Some(path);
                            st.settings.selected_sound = SoundPreset::Custom;
                            st.settings.play_adhan_audio = true;
                            st.settings.save();
                            st.show_toast(format!("Saved: {}", fname));
                        }
                        Err(err) => {
                            st.show_toast(err);
                        }
                    }
                }
                let sh = data.ctx.settings_hwnd.get();
                if !sh.0.is_null() {
                    let _ = InvalidateRect(sh, None, false);
                }
            }
            LRESULT(0)
        }
        WM_SIZE => {
            let w_px = (lparam.0 & 0xFFFF) as u32;
            let h_px = ((lparam.0 >> 16) & 0xFFFF) as u32;
            if wparam.0 == SIZE_MINIMIZED as usize || w_px == 0 || h_px == 0 {
                return LRESULT(0);
            }
            let dpi = GetDpiForWindow(hwnd).max(96) as f32;
            data.ctx.widget_dpi.set(dpi);
            data.renderer.resize(w_px, h_px, dpi);
            let _ = InvalidateRect(hwnd, None, false);
            LRESULT(0)
        }
        WM_TIMER => {
            let _ = sync_windows_timezone(&data.ctx, false);
            let now = GetLocalTime();
            let (settings, trim_idle, trigger_audio) = {
                let mut st = data.ctx.state.borrow_mut();
                if let Some((msg, ttl)) = st.toast.take() {
                    if ttl > 1 {
                        st.toast = Some((msg, ttl - 1));
                    }
                }
                let mut fire = None;
                if st.settings.notifications_enabled && st.settings.play_adhan_audio {
                    let quiet_now = st.settings.quiet_hours_enabled
                        && (now.wHour >= 22 || now.wHour < 5);
                    if !quiet_now {
                        let sched = calculate_schedule(
                            &st.settings,
                            now.wYear as i32,
                            now.wMonth as i32,
                            now.wDay as i32,
                            now.wHour as i32,
                            now.wMinute as i32,
                            0,
                        );
                        let now_min = now.wHour as i32 * 60 + now.wMinute as i32;
                        let lead = st.settings.lead_time_minutes.clamp(0, 60);
                        let flags = [
                            st.settings.alerts.fajr,
                            st.settings.alerts.sunrise,
                            st.settings.alerts.dhuhr,
                            st.settings.alerts.asr,
                            st.settings.alerts.maghrib,
                            st.settings.alerts.isha,
                        ];
                        for (idx, &pm) in sched.minutes.iter().enumerate() {
                            if flags[idx] && now_min == (pm - lead + 1440) % 1440 {
                                let key = (now.wYear, now.wMonth, now.wDay, idx);
                                if st.last_adhan_key != Some(key) {
                                    st.last_adhan_key = Some(key);
                                    fire = Some(st.settings.clone());
                                }
                                break;
                            }
                        }
                    }
                }
                (st.settings.clone(), st.settings.trim_memory_idle, fire)
            };

            if let Some(ref s) = trigger_audio {
                let _ = play_selected_sound(s);
            }

            // Dirty-bit repainting: skip WM_PAINT completely when visual output is unchanged.
            if settings.show_widget && data.renderer.widget_needs_repaint(&settings) {
                let _ = InvalidateRect(hwnd, None, false);
            }

            let sh = data.ctx.settings_hwnd.get();
            if !sh.0.is_null() {
                let _ = InvalidateRect(sh, None, false);
            } else if trim_idle {
                trim_working_set();
            }
            update_widget_timer(&data.ctx);
            LRESULT(0)
        }
        WM_PAINT => {
            let mut ps = PAINTSTRUCT::default();
            let _hdc = BeginPaint(hwnd, &mut ps);
            let mut rc = RECT::default();
            let _ = GetClientRect(hwnd, &mut rc);
            let w_px = (rc.right - rc.left).max(1) as u32;
            let h_px = (rc.bottom - rc.top).max(1) as u32;
            let dpi = data.ctx.widget_dpi.get().max(96.0);
            let scale = dpi / 96.0;
            let lw = w_px as f32 / scale;
            let lh = h_px as f32 / scale;
            let settings = data.ctx.state.borrow().settings.clone();
            let _ = data
                .renderer
                .render_widget_window(hwnd, w_px, h_px, dpi, &settings, lw, lh);
            let _ = EndPaint(hwnd, &ps);
            if data.ctx.settings_hwnd.get().0.is_null() && settings.trim_memory_idle {
                trim_working_set();
            }
            LRESULT(0)
        }
        WM_CLOSE => {
            data.ctx.state.borrow().settings.save();
            PostQuitMessage(0);
            LRESULT(0)
        }
        WM_DESTROY => {
            let _ = KillTimer(hwnd, TIMER_TICK_ID);
            drop(Box::from_raw(ptr));
            SetWindowLongPtrW(hwnd, GWLP_USERDATA, 0);
            LRESULT(0)
        }
        _ if data.ctx.msg_taskbar_created != 0 && msg == data.ctx.msg_taskbar_created => {
            // Explorer restarted: re-attach to desktop host and restore tray icon.
            attach_to_desktop_layer(hwnd);
            add_tray_icon(hwnd, data.ctx.icon_small);
            let _ = SetWindowPos(hwnd, HWND_BOTTOM, 0, 0, 0, 0, SWP_NOMOVE | SWP_NOSIZE | SWP_NOACTIVATE);
            LRESULT(0)
        }
        _ => DefWindowProcW(hwnd, msg, wparam, lparam),
    }
}

// ============================================================
// Settings Window Procedure (Created lazily, destroyed on close)
// ============================================================
unsafe extern "system" fn settings_wnd_proc(
    hwnd: HWND,
    msg: u32,
    wparam: WPARAM,
    lparam: LPARAM,
) -> LRESULT {
    if msg == WM_CREATE {
        let cs = &*(lparam.0 as *const CREATESTRUCTW);
        if !cs.lpCreateParams.is_null() {
            SetWindowLongPtrW(hwnd, GWLP_USERDATA, cs.lpCreateParams as isize);
        }
        return LRESULT(0);
    }

    let ptr = GetWindowLongPtrW(hwnd, GWLP_USERDATA) as *mut SettingsWinData;
    if ptr.is_null() {
        return DefWindowProcW(hwnd, msg, wparam, lparam);
    }
    let data = &mut *ptr;

    match msg {
        WM_NCCALCSIZE => {
            if wparam.0 != 0 {
                let params = &mut *(lparam.0 as *mut NCCALCSIZE_PARAMS);
                if IsZoomed(hwnd).as_bool() {
                    let dpi = GetDpiForWindow(hwnd).max(96);
                    let fx = GetSystemMetricsForDpi(SM_CXFRAME, dpi)
                        + GetSystemMetricsForDpi(SM_CXPADDEDBORDER, dpi);
                    let fy = GetSystemMetricsForDpi(SM_CYFRAME, dpi)
                        + GetSystemMetricsForDpi(SM_CXPADDEDBORDER, dpi);
                    params.rgrc[0].left += fx;
                    params.rgrc[0].right -= fx;
                    params.rgrc[0].top += fy;
                    params.rgrc[0].bottom -= fy;
                }
                return LRESULT(0);
            }
            LRESULT(0)
        }
        WM_NCHITTEST => {
            let mut pt = POINT {
                x: loword(lparam.0) as i32,
                y: hiword(lparam.0) as i32,
            };
            let mut wr = RECT::default();
            let _ = GetWindowRect(hwnd, &mut wr);
            let dpi = data.ctx.settings_dpi.get().max(96.0);
            let scale = dpi / 96.0;
            let border = (6.0 * scale) as i32;

            if !IsZoomed(hwnd).as_bool() {
                let left = pt.x < wr.left + border;
                let right = pt.x >= wr.right - border;
                let top = pt.y < wr.top + border;
                let bottom = pt.y >= wr.bottom - border;
                if top && left { return LRESULT(HTTOPLEFT as isize); }
                if top && right { return LRESULT(HTTOPRIGHT as isize); }
                if bottom && left { return LRESULT(HTBOTTOMLEFT as isize); }
                if bottom && right { return LRESULT(HTBOTTOMRIGHT as isize); }
                if left { return LRESULT(HTLEFT as isize); }
                if right { return LRESULT(HTRIGHT as isize); }
                if top { return LRESULT(HTTOP as isize); }
                if bottom { return LRESULT(HTBOTTOM as isize); }
            }

            pt.x -= wr.left;
            pt.y -= wr.top;
            let lx = pt.x as f32 / scale;
            let ly = pt.y as f32 / scale;
            let logical_w = (wr.right - wr.left) as f32 / scale;
            if ly >= 0.0 && ly < TITLEBAR_H && lx > 108.0 && lx < logical_w - CAPTION_BTN_W * 3.0 {
                return LRESULT(HTCAPTION as isize);
            }
            LRESULT(HTCLIENT as isize)
        }
        WM_SIZE => {
            let w_px = (lparam.0 & 0xFFFF) as u32;
            let h_px = ((lparam.0 >> 16) & 0xFFFF) as u32;
            if let Ok(mut st) = data.ctx.state.try_borrow_mut() {
                st.maximized = IsZoomed(hwnd).as_bool();
            }
            if wparam.0 == SIZE_MINIMIZED as usize || w_px == 0 || h_px == 0 {
                return LRESULT(0);
            }
            let dpi = GetDpiForWindow(hwnd).max(96) as f32;
            data.ctx.settings_dpi.set(dpi);
            data.renderer.resize(w_px, h_px, dpi);
            let _ = InvalidateRect(hwnd, None, false);
            LRESULT(0)
        }
        WM_MOUSEMOVE => {
            let scale = data.ctx.settings_dpi.get().max(96.0) / 96.0;
            let lx = loword(lparam.0) as f32 / scale;
            let ly = hiword(lparam.0) as f32 / scale;

            let dragged = {
                let mut st = data.ctx.state.borrow_mut();
                st.hover_pos = (lx, ly);
                if let Some((act, rect)) = st.dragging_slider.clone() {
                    st.apply_slider(&act, rect, lx);
                    true
                } else {
                    false
                }
            };
            if dragged {
                sync_widget_window(&data.ctx, false);
            }
            let _ = InvalidateRect(hwnd, None, false);
            LRESULT(0)
        }
        WM_LBUTTONDOWN => {
            let scale = data.ctx.settings_dpi.get().max(96.0) / 96.0;
            let lx = loword(lparam.0) as f32 / scale;
            let ly = hiword(lparam.0) as f32 / scale;

            let hit = data.ctx.state.borrow().hit_test(lx, ly).cloned();
            if let Some(h) = hit {
                match h.action {
                    ControlAction::DragHueSpectrum
                    | ControlAction::DragAccentSat
                    | ControlAction::DragAccentVal
                    | ControlAction::DragUiScale
                    | ControlAction::DragWidgetOpacity
                    | ControlAction::DragGlassTint
                    | ControlAction::DragGlassRim
                    | ControlAction::DragBorderThickness
                    | ControlAction::DragWidgetTextScale
                    | ControlAction::DragLetterSpacing
                    | ControlAction::DragWidgetPadding
                    | ControlAction::DragCornerRadius
                    | ControlAction::DragItemSpacing
                    | ControlAction::DragEdgeMargin
                    | ControlAction::DragToastDuration
                    | ControlAction::DragAdhanVolume => {
                        let track = RectF::new(
                            h.rect.x + 6.0,
                            h.rect.y,
                            (h.rect.w - 12.0).max(1.0),
                            h.rect.h,
                        );
                        {
                            let mut st = data.ctx.state.borrow_mut();
                            st.focused_field = None;
                            st.apply_slider(&h.action, track, lx);
                            st.dragging_slider = Some((h.action, track));
                        }
                        SetCapture(hwnd);
                        // Keep reposition=false on initial press to match WM_MOUSEMOVE.
                        sync_widget_window(&data.ctx, false);
                    }
                    other => {
                        if !matches!(other, ControlAction::FocusField(_) | ControlAction::ClearSearch) {
                            data.ctx.state.borrow_mut().focused_field = None;
                        }
                        let ctx = Rc::clone(&data.ctx);
                        handle_settings_action(hwnd, &ctx, other);
                        if ctx.settings_hwnd.get().0.is_null() {
                            return LRESULT(0);
                        }
                    }
                }
            } else {
                data.ctx.state.borrow_mut().focused_field = None;
            }
            let _ = InvalidateRect(hwnd, None, false);
            LRESULT(0)
        }
        WM_LBUTTONUP => {
            let took = data.ctx.state.borrow_mut().dragging_slider.take().is_some();
            if took {
                let _ = ReleaseCapture();
            }
            LRESULT(0)
        }
        WM_MOUSEWHEEL => {
            let delta = hiword(wparam.0 as isize) as f32;
            {
                let mut st = data.ctx.state.borrow_mut();
                st.scroll_y = (st.scroll_y - delta * 0.45).clamp(0.0, st.max_scroll_y);
            }
            let _ = InvalidateRect(hwnd, None, false);
            LRESULT(0)
        }
        WM_ACTIVATE => {
            let state = (wparam.0 & 0xFFFF) as u32;
            if state == WA_INACTIVE && data.ctx.state.borrow().settings.trim_memory_idle {
                trim_working_set();
            }
            LRESULT(0)
        }
        WM_KEYDOWN => {
            let vk = wparam.0 as u16;
            let ctrl = key_down(VK_CONTROL.0);
            let alt = key_down(VK_MENU.0);

            let clip_paste = if ctrl && vk == b'V' as u16 {
                read_clipboard_text()
            } else {
                None
            };

            let mut should_close = false;
            let mut sync_widget = false;
            let mut trigger_download: Option<(String, bool)> = None;
            let mut handled = true;
            {
                let mut st = data.ctx.state.borrow_mut();
                if st.onboarding_open {
                    if vk == VK_ESCAPE.0 {
                        st.onboarding_open = false;
                        st.settings.onboarding_completed = true;
                        st.settings.save();
                    } else if vk == VK_RIGHT.0 || vk == VK_RETURN.0 {
                        if st.onboarding_step >= 3 {
                            st.onboarding_open = false;
                            st.settings.onboarding_completed = true;
                            st.settings.save();
                        } else {
                            st.onboarding_step += 1;
                        }
                    } else if vk == VK_LEFT.0 {
                        st.onboarding_step = st.onboarding_step.saturating_sub(1);
                    } else {
                        handled = false;
                    }
                } else if ctrl && vk == b'V' as u16 {
                    if let (Some(text), Some(field)) = (clip_paste, st.focused_field.clone()) {
                        match field {
                            TextFieldId::SoundUrl => {
                                let clean: String = text
                                    .chars()
                                    .filter(|c| !c.is_control() && *c != ' ')
                                    .take(512)
                                    .collect();
                                if !clean.is_empty() {
                                    st.sound_url = clean;
                                }
                            }
                            TextFieldId::Search => {
                                let clean: String = text
                                    .chars()
                                    .filter(|c| !c.is_control())
                                    .take(48)
                                    .collect();
                                if !clean.is_empty() {
                                    st.search_query = clean;
                                }
                            }
                            TextFieldId::AccentHex | TextFieldId::BgHex | TextFieldId::BorderHex => {
                                let clean: String = text
                                    .chars()
                                    .filter(|c| c.is_ascii_hexdigit() || *c == '#')
                                    .take(7)
                                    .map(|c| c.to_ascii_uppercase())
                                    .collect();
                                if let Some(buf) = st.active_field_mut() {
                                    *buf = clean;
                                }
                                if st.try_apply_hex_field(&field) {
                                    sync_widget = true;
                                }
                            }
                        }
                    } else {
                        handled = false;
                    }
                } else if ctrl && vk == b'K' as u16 {
                    st.sidebar_open = true;
                    st.focused_field = Some(TextFieldId::Search);
                } else if alt && vk == VK_LEFT.0 {
                    st.go_back();
                } else if alt && vk == VK_RIGHT.0 {
                    st.go_forward();
                } else if vk == VK_ESCAPE.0 {
                    if let Some(f) = st.focused_field.take() {
                        if matches!(f, TextFieldId::Search) {
                            st.search_query.clear();
                        } else if matches!(f, TextFieldId::SoundUrl) {
                            // leave typed URL intact
                        } else {
                            st.sync_hex_fields();
                        }
                    } else {
                        should_close = true;
                    }
                } else if vk == VK_RETURN.0 {
                    if let Some(f) = st.focused_field.clone() {
                        if matches!(f, TextFieldId::SoundUrl) {
                            if !st.url_downloading {
                                let url = st.sound_url.trim().to_string();
                                if url.is_empty() {
                                    st.show_toast("Paste a direct audio URL first");
                                } else {
                                    st.url_downloading = true;
                                    st.show_toast("Downloading sound\u{2026}");
                                    trigger_download = Some((url, st.settings.portable_config_mode));
                                }
                            }
                        } else if !matches!(f, TextFieldId::Search) {
                            if st.try_apply_hex_field(&f) {
                                st.sync_hex_fields();
                                st.focused_field = None;
                                sync_widget = true;
                            } else {
                                st.show_toast("Enter a 6-digit HEX color like #0078D4");
                            }
                        }
                    } else {
                        handled = false;
                    }
                } else if vk == VK_BACK.0 {
                    if let Some(buf) = st.active_field_mut() {
                        buf.pop();
                    } else {
                        handled = false;
                    }
                } else if st.focused_field.is_none() && (vk == VK_DOWN.0 || vk == VK_UP.0) {
                    let idx = PageId::ALL
                        .iter()
                        .position(|&p| p == st.active_page())
                        .unwrap_or(0);
                    let next = if vk == VK_DOWN.0 {
                        (idx + 1) % PageId::ALL.len()
                    } else {
                        (idx + PageId::ALL.len() - 1) % PageId::ALL.len()
                    };
                    st.navigate(PageId::ALL[next]);
                } else {
                    handled = false;
                }
            }
            if let Some((url, portable)) = trigger_download {
                let wh_raw = data.ctx.widget_hwnd.get().0 as usize;
                std::thread::spawn(move || {
                    let res = audio::download_sound_url(&url, portable);
                    let raw = Box::into_raw(Box::new(res));
                    let wh = HWND(wh_raw as *mut _);
                    unsafe {
                        if PostMessageW(
                            wh,
                            WM_USER_URL_DOWNLOAD_DONE,
                            WPARAM(0),
                            LPARAM(raw as isize),
                        )
                        .is_err()
                        {
                            drop(Box::from_raw(raw));
                        }
                    }
                });
            }
            if should_close {
                let ctx = Rc::clone(&data.ctx);
                destroy_settings_window(&ctx);
                return LRESULT(0);
            }
            if sync_widget {
                sync_widget_window(&data.ctx, false);
            }
            if handled {
                let _ = InvalidateRect(hwnd, None, false);
            }
            LRESULT(0)
        }
        WM_CHAR => {
            let mut redraw = false;
            let mut sync_widget = false;
            if let Some(ch) = char::from_u32(wparam.0 as u32) {
                if !ch.is_control() {
                    let mut st = data.ctx.state.borrow_mut();
                    if st.onboarding_open {
                        return LRESULT(0);
                    }
                    if let Some(field) = st.focused_field.clone() {
                        match field {
                            TextFieldId::Search => {
                                if st.search_query.len() < 48 {
                                    st.search_query.push(ch);
                                    redraw = true;
                                }
                            }
                            TextFieldId::SoundUrl => {
                                if ch != ' ' && st.sound_url.len() < 512 {
                                    st.sound_url.push(ch);
                                    redraw = true;
                                }
                            }
                            TextFieldId::AccentHex | TextFieldId::BgHex | TextFieldId::BorderHex => {
                                if ch.is_ascii_hexdigit() || ch == '#' {
                                    if let Some(buf) = st.active_field_mut() {
                                        if buf.len() < 7 {
                                            buf.push(ch.to_ascii_uppercase());
                                            redraw = true;
                                        }
                                    }
                                    let candidate = match field {
                                        TextFieldId::AccentHex => st.accent_hex.as_str(),
                                        TextFieldId::BgHex => st.bg_hex.as_str(),
                                        TextFieldId::BorderHex => st.border_hex.as_str(),
                                        TextFieldId::Search | TextFieldId::SoundUrl => "",
                                    };
                                    if let Some(rgb) = parse_hex_rgb(candidate) {
                                        match field {
                                            TextFieldId::AccentHex => st.settings.accent_rgb = rgb,
                                            TextFieldId::BgHex => st.settings.widget_bg_rgb = rgb,
                                            TextFieldId::BorderHex => st.settings.widget_border_rgb = rgb,
                                            TextFieldId::Search | TextFieldId::SoundUrl => {}
                                        }
                                        st.settings.save();
                                        sync_widget = true;
                                    }
                                }
                            }
                        }
                    }
                }
            }
            if sync_widget {
                sync_widget_window(&data.ctx, false);
            }
            if redraw {
                let _ = InvalidateRect(hwnd, None, false);
            }
            LRESULT(0)
        }
        WM_PAINT => {
            let mut ps = PAINTSTRUCT::default();
            let _hdc = BeginPaint(hwnd, &mut ps);
            let mut rc = RECT::default();
            let _ = GetClientRect(hwnd, &mut rc);
            let scale = data.ctx.settings_dpi.get().max(96.0) / 96.0;
            let lw = (rc.right - rc.left) as f32 / scale;
            let lh = (rc.bottom - rc.top) as f32 / scale;
            let mut st = data.ctx.state.borrow_mut();
            let _ = data.renderer.render(&mut st, lw, lh);
            let _ = EndPaint(hwnd, &ps);
            LRESULT(0)
        }
        WM_CLOSE => {
            // Hardcoded default: closing Settings destroys the window & frees all UI memory.
            let ctx = Rc::clone(&data.ctx);
            destroy_settings_window(&ctx);
            LRESULT(0)
        }
        WM_DESTROY => {
            drop(Box::from_raw(ptr));
            SetWindowLongPtrW(hwnd, GWLP_USERDATA, 0);
            LRESULT(0)
        }
        _ => DefWindowProcW(hwnd, msg, wparam, lparam),
    }
}

fn main() -> Result<()> {
    unsafe {
        let _ = SetProcessDpiAwarenessContext(DPI_AWARENESS_CONTEXT_PER_MONITOR_AWARE_V2);

        // Enforce single running instance; exit silently if another copy is active.
        let single_mutex = CreateMutexW(None, false, w!("Local\\salahdesk_single_instance")).ok();
        if let Some(h) = single_mutex {
            if GetLastError() == ERROR_ALREADY_EXISTS {
                let _ = CloseHandle(h);
                return Ok(());
            }
        }

        let open_settings_arg = std::env::args().any(|a| a == "--settings");
        let settings = Settings::load();
        let _ = sync_startup_registry(settings.launch_at_startup);
        let instance = GetModuleHandleW(None)?;
        let icon_big = load_app_icon(instance, 48);
        let icon_small = load_app_icon(instance, 16);
        let arrow = LoadCursorW(None, IDC_ARROW)?;
        let msg_taskbar_created = RegisterWindowMessageW(w!("TaskbarCreated"));

        let ctx = Rc::new(SharedCtx {
            state: RefCell::new(AppState::new(settings.clone())),
            instance,
            icon_big,
            icon_small,
            msg_taskbar_created,
            widget_hwnd: Cell::new(HWND::default()),
            settings_hwnd: Cell::new(HWND::default()),
            widget_dpi: Cell::new(96.0),
            settings_dpi: Cell::new(96.0),
            timer_interval_ms: Cell::new(0),
        });
        let _ = sync_windows_timezone(&ctx, false);

        // Register themed rounded popup menu class
        menu::register_menu_class(instance);

        // Register Widget class
        let widget_class = w!("salahdesk_widget_class");
        let wc_widget = WNDCLASSW {
            style: CS_HREDRAW | CS_VREDRAW | CS_DBLCLKS,
            lpfnWndProc: Some(widget_wnd_proc),
            hInstance: instance.into(),
            hIcon: icon_big,
            hCursor: arrow,
            lpszClassName: widget_class,
            ..Default::default()
        };
        RegisterClassW(&wc_widget);

        // Register Settings class (created lazily when opened)
        let settings_class = w!("salahdesk_settings_class");
        let wc_settings = WNDCLASSW {
            style: CS_HREDRAW | CS_VREDRAW | CS_DBLCLKS,
            lpfnWndProc: Some(settings_wnd_proc),
            hInstance: instance.into(),
            hIcon: icon_big,
            hCursor: arrow,
            lpszClassName: settings_class,
            ..Default::default()
        };
        RegisterClassW(&wc_settings);

        // 1. Create desktop prayer widget (no WS_EX_TOPMOST, no WS_EX_LAYERED; owned by desktop host)
        let (wx, wy, ww, wh) = compute_widget_rect(&settings, 96.0);
        let widget_hwnd = CreateWindowExW(
            WS_EX_TOOLWINDOW,
            widget_class,
            w!("salahdesk"),
            WS_POPUP | WS_VISIBLE,
            wx,
            wy,
            ww,
            wh,
            None,
            None,
            instance,
            None,
        )?;
        ctx.widget_hwnd.set(widget_hwnd);
        attach_to_desktop_layer(widget_hwnd);

        let _ = SendMessageW(widget_hwnd, WM_SETICON, WPARAM(ICON_BIG as usize), LPARAM(icon_big.0 as isize));
        let _ = SendMessageW(widget_hwnd, WM_SETICON, WPARAM(ICON_SMALL as usize), LPARAM(icon_small.0 as isize));

        let w_dpi = GetDpiForWindow(widget_hwnd).max(96) as f32;
        ctx.widget_dpi.set(w_dpi);
        let (rx, ry, rw, rh) = compute_widget_rect(&settings, w_dpi);
        let _ = SetWindowPos(widget_hwnd, HWND_BOTTOM, rx, ry, rw, rh, SWP_NOACTIVATE);
        apply_dwm_widget(widget_hwnd, &settings);

        let mut wrc = RECT::default();
        let _ = GetClientRect(widget_hwnd, &mut wrc);
        let widget_renderer = Renderer::new(
            widget_hwnd,
            (wrc.right - wrc.left).max(1) as u32,
            (wrc.bottom - wrc.top).max(1) as u32,
            w_dpi,
            &settings,
            true,
        )?;
        let widget_data = Box::new(WidgetWinData {
            ctx: Rc::clone(&ctx),
            renderer: widget_renderer,
            dragging: false,
            drag_pending: None,
        });
        SetWindowLongPtrW(widget_hwnd, GWLP_USERDATA, Box::into_raw(widget_data) as isize);

        // 2. Show widget according to saved visibility
        let _ = ShowWindow(widget_hwnd, if settings.show_widget { SW_SHOW } else { SW_HIDE });
        let _ = InvalidateRect(widget_hwnd, None, false);

        // 3. Create Settings window on --settings or first launch (onboarding tutorial)
        let auto_open_settings = open_settings_arg || !settings.onboarding_completed;
        if auto_open_settings {
            open_settings_window(&ctx);
        }

        // 4. Register system tray icon (strictly "salahdesk")
        add_tray_icon(widget_hwnd, icon_small);

        // 5. Configure idle timer and trim startup working set immediately
        update_widget_timer(&ctx);
        if !auto_open_settings && settings.trim_memory_idle {
            trim_working_set();
        }

        // 6. Message loop
        let mut msg = MSG::default();
        while GetMessageW(&mut msg, None, 0, 0).into() {
            let _ = TranslateMessage(&msg);
            DispatchMessageW(&msg);
        }

        audio::stop_audio();
        let nid = build_tray_nid(widget_hwnd, icon_small);
        let _ = Shell_NotifyIconW(NIM_DELETE, &nid);
        if let Some(h) = single_mutex {
            let _ = CloseHandle(h);
        }
    }
    Ok(())
}
