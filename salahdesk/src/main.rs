#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

mod prayer;
mod renderer;
mod settings;
mod ui;

use crate::renderer::{AppState, Renderer, CAPTION_BTN_W, TITLEBAR_H};
use crate::settings::{
    AsrMethod, BackdropMaterial, ClockFormat, CornerStyle, DensityMode, DisplayMode, PageId,
    ScreenCorner, Settings, ACCENT_SWATCHES, CITY_PRESETS, LANGUAGES,
};
use crate::ui::ControlAction;
use std::cell::{Cell, RefCell};
use std::rc::Rc;
use windows::core::{w, Result, PCWSTR};
use windows::Win32::Foundation::{BOOL, COLORREF, HWND, LPARAM, LRESULT, POINT, RECT, WPARAM};
use windows::Win32::Graphics::Dwm::{
    DwmExtendFrameIntoClientArea, DwmSetWindowAttribute, DWMSBT_MAINWINDOW, DWMSBT_NONE,
    DWMSBT_TRANSIENTWINDOW, DWMWA_SYSTEMBACKDROP_TYPE, DWMWA_USE_IMMERSIVE_DARK_MODE,
    DWMWA_WINDOW_CORNER_PREFERENCE, DWMWCP_DONOTROUND, DWMWCP_ROUND, DWM_SYSTEMBACKDROP_TYPE,
    DWM_WINDOW_CORNER_PREFERENCE,
};
use windows::Win32::Graphics::Gdi::{BeginPaint, EndPaint, InvalidateRect, PAINTSTRUCT};
use windows::Win32::System::LibraryLoader::GetModuleHandleW;
use windows::Win32::UI::Controls::MARGINS;
use windows::Win32::UI::HiDpi::{
    GetDpiForWindow, SetProcessDpiAwarenessContext, DPI_AWARENESS_CONTEXT_PER_MONITOR_AWARE_V2,
};
use windows::Win32::UI::Input::KeyboardAndMouse::{
    GetKeyState, ReleaseCapture, SetCapture, VK_BACK, VK_CONTROL, VK_DOWN, VK_ESCAPE, VK_LEFT,
    VK_MENU, VK_RIGHT, VK_UP,
};
use windows::Win32::UI::Shell::{
    Shell_NotifyIconW, NIF_ICON, NIF_MESSAGE, NIF_TIP, NIM_ADD, NIM_DELETE, NOTIFYICONDATAW,
};
use windows::Win32::UI::WindowsAndMessaging::{
    AppendMenuW, CreatePopupMenu, CreateWindowExW, DefWindowProcW, DestroyMenu, DispatchMessageW,
    GetClientRect, GetCursorPos, GetMessageW, GetSystemMetrics, GetWindowLongPtrW, GetWindowRect,
    IsZoomed, KillTimer, LoadCursorW, LoadIconW, PostQuitMessage, RegisterClassW, SendMessageW,
    SetForegroundWindow, SetLayeredWindowAttributes, SetTimer, SetWindowLongPtrW, SetWindowPos,
    ShowWindow, TrackPopupMenu, TranslateMessage, CREATESTRUCTW, CS_DBLCLKS, CS_HREDRAW,
    CS_VREDRAW, CW_USEDEFAULT, GWL_EXSTYLE, GWLP_USERDATA, HTBOTTOM, HTBOTTOMLEFT, HTBOTTOMRIGHT,
    HTCAPTION, HTCLIENT, HTLEFT, HTRIGHT, HTTOP, HTTOPLEFT, HTTOPRIGHT, HWND_NOTOPMOST,
    HWND_TOPMOST, IDC_ARROW, IDI_APPLICATION, LWA_ALPHA, MF_CHECKED, MF_SEPARATOR, MF_STRING,
    MF_UNCHECKED, MSG, NCCALCSIZE_PARAMS, SC_MAXIMIZE, SC_MINIMIZE, SC_RESTORE, SM_CXSCREEN,
    SM_CYSCREEN, SWP_NOACTIVATE, SWP_NOMOVE, SW_HIDE, SW_RESTORE, SW_SHOW,
    TPM_BOTTOMALIGN, TPM_LEFTALIGN, TPM_RETURNCMD, WINDOW_EX_STYLE, WM_APP, WM_CHAR, WM_CLOSE,
    WM_CREATE, WM_DESTROY, WM_EXITSIZEMOVE, WM_KEYDOWN, WM_LBUTTONDBLCLK, WM_LBUTTONDOWN,
    WM_LBUTTONUP, WM_MOUSEMOVE, WM_MOUSEWHEEL, WM_NCCALCSIZE, WM_NCHITTEST, WM_NCLBUTTONDOWN,
    WM_PAINT, WM_RBUTTONUP, WM_SIZE, WM_SYSCOMMAND, WM_TIMER, WNDCLASSW, WS_EX_LAYERED,
    WS_EX_TOOLWINDOW, WS_EX_TOPMOST, WS_EX_TRANSPARENT, WS_OVERLAPPEDWINDOW, WS_POPUP,
    WS_VISIBLE,
};

const TIMER_TICK_ID: usize = 1;
const WM_TRAYICON: u32 = WM_APP + 1;
const ID_TRAY_ICON: u32 = 1;

const IDM_OPEN_SETTINGS: usize = 1001;
const IDM_TOGGLE_WIDGET: usize = 1002;
const IDM_ALWAYS_ON_TOP: usize = 1003;
const IDM_LOCK_POSITION: usize = 1004;
const IDM_RESET_POS: usize = 1005;
const IDM_EXIT: usize = 1006;

struct SharedCtx {
    state: RefCell<AppState>,
    widget_hwnd: Cell<HWND>,
    settings_hwnd: Cell<HWND>,
    widget_dpi: Cell<f32>,
    settings_dpi: Cell<f32>,
}

struct WidgetWinData {
    ctx: Rc<SharedCtx>,
    renderer: Renderer,
}

struct SettingsWinData {
    ctx: Rc<SharedCtx>,
    renderer: Renderer,
}

fn wide_null(s: &str) -> Vec<u16> {
    s.encode_utf16().chain(std::iter::once(0)).collect()
}

unsafe fn apply_dwm(hwnd: HWND, settings: &Settings, use_backdrop: bool) {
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

    if use_backdrop {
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
    }

    let margins = MARGINS {
        cxLeftWidth: 1,
        cxRightWidth: 1,
        cyTopHeight: 1,
        cyBottomHeight: 1,
    };
    let _ = DwmExtendFrameIntoClientArea(hwnd, &margins);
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

unsafe fn sync_widget_window(ctx: &SharedCtx, reposition: bool) {
    let wh = ctx.widget_hwnd.get();
    if wh.0.is_null() {
        return;
    }
    let settings = ctx.state.borrow().settings.clone();
    let dpi = GetDpiForWindow(wh).max(96) as f32;
    ctx.widget_dpi.set(dpi);

    let (x, y, pw, ph) = compute_widget_rect(&settings, dpi);

    // Update extended styles (always layered, optional click-through)
    let mut ex = GetWindowLongPtrW(wh, GWL_EXSTYLE) as u32;
    ex |= WS_EX_LAYERED.0 | WS_EX_TOOLWINDOW.0;
    if settings.click_through {
        ex |= WS_EX_TRANSPARENT.0;
    } else {
        ex &= !WS_EX_TRANSPARENT.0;
    }
    SetWindowLongPtrW(wh, GWL_EXSTYLE, ex as isize);

    let alpha = ((settings.widget_opacity.clamp(45, 100) as f32 / 100.0) * 255.0).round() as u8;
    let _ = SetLayeredWindowAttributes(wh, COLORREF(0), alpha, LWA_ALPHA);

    let z_order = if settings.always_on_top {
        HWND_TOPMOST
    } else {
        HWND_NOTOPMOST
    };

    if reposition {
        let _ = SetWindowPos(wh, z_order, x, y, pw, ph, SWP_NOACTIVATE);
    } else {
        let _ = SetWindowPos(wh, z_order, 0, 0, pw, ph, SWP_NOMOVE | SWP_NOACTIVATE);
    }

    apply_dwm(wh, &settings, false);

    let visible = settings.show_widget_preview && settings.display_mode != DisplayMode::TrayOnly;
    let _ = ShowWindow(wh, if visible { SW_SHOW } else { SW_HIDE });
    let _ = InvalidateRect(wh, None, false);
}

unsafe fn open_settings_window(ctx: &SharedCtx) {
    let sh = ctx.settings_hwnd.get();
    if sh.0.is_null() {
        return;
    }
    let _ = ShowWindow(sh, SW_RESTORE);
    let _ = SetForegroundWindow(sh);
    let _ = InvalidateRect(sh, None, false);
}

unsafe fn show_context_menu(anchor_hwnd: HWND, ctx: &SharedCtx) {
    let Ok(hmenu) = CreatePopupMenu() else {
        return;
    };

    let (widget_visible, always_top, locked) = {
        let st = ctx.state.borrow();
        (
            st.settings.show_widget_preview && st.settings.display_mode != DisplayMode::TrayOnly,
            st.settings.always_on_top,
            st.settings.lock_position,
        )
    };

    let lbl_settings = wide_null("Settings...");
    let lbl_toggle = wide_null(if widget_visible { "Hide Widget" } else { "Show Widget" });
    let lbl_top = wide_null("Always on Top");
    let lbl_lock = wide_null("Lock Position");
    let lbl_reset = wide_null("Reset Widget Position");
    let lbl_exit = wide_null("Exit SalahDesk");

    let _ = AppendMenuW(hmenu, MF_STRING, IDM_OPEN_SETTINGS, PCWSTR(lbl_settings.as_ptr()));
    let _ = AppendMenuW(hmenu, MF_SEPARATOR, 0, PCWSTR::null());
    let _ = AppendMenuW(hmenu, MF_STRING, IDM_TOGGLE_WIDGET, PCWSTR(lbl_toggle.as_ptr()));
    let _ = AppendMenuW(
        hmenu,
        MF_STRING | if always_top { MF_CHECKED } else { MF_UNCHECKED },
        IDM_ALWAYS_ON_TOP,
        PCWSTR(lbl_top.as_ptr()),
    );
    let _ = AppendMenuW(
        hmenu,
        MF_STRING | if locked { MF_CHECKED } else { MF_UNCHECKED },
        IDM_LOCK_POSITION,
        PCWSTR(lbl_lock.as_ptr()),
    );
    let _ = AppendMenuW(hmenu, MF_STRING, IDM_RESET_POS, PCWSTR(lbl_reset.as_ptr()));
    let _ = AppendMenuW(hmenu, MF_SEPARATOR, 0, PCWSTR::null());
    let _ = AppendMenuW(hmenu, MF_STRING, IDM_EXIT, PCWSTR(lbl_exit.as_ptr()));

    let _ = SetForegroundWindow(anchor_hwnd);
    let mut pt = POINT::default();
    let _ = GetCursorPos(&mut pt);

    let cmd = TrackPopupMenu(
        hmenu,
        TPM_LEFTALIGN | TPM_BOTTOMALIGN | TPM_RETURNCMD,
        pt.x,
        pt.y,
        0,
        anchor_hwnd,
        None,
    );
    let _ = DestroyMenu(hmenu);

    match cmd.0 as usize {
        IDM_OPEN_SETTINGS => open_settings_window(ctx),
        IDM_TOGGLE_WIDGET => {
            {
                let mut st = ctx.state.borrow_mut();
                let next_vis = !(st.settings.show_widget_preview && st.settings.display_mode != DisplayMode::TrayOnly);
                st.settings.show_widget_preview = next_vis;
                if next_vis && st.settings.display_mode == DisplayMode::TrayOnly {
                    st.settings.display_mode = DisplayMode::Floating;
                }
                st.settings.save();
            }
            sync_widget_window(ctx, false);
            let _ = InvalidateRect(ctx.settings_hwnd.get(), None, false);
        }
        IDM_ALWAYS_ON_TOP => {
            {
                let mut st = ctx.state.borrow_mut();
                st.settings.always_on_top = !st.settings.always_on_top;
                st.settings.save();
            }
            sync_widget_window(ctx, false);
            let _ = InvalidateRect(ctx.settings_hwnd.get(), None, false);
        }
        IDM_LOCK_POSITION => {
            {
                let mut st = ctx.state.borrow_mut();
                st.settings.lock_position = !st.settings.lock_position;
                st.settings.save();
            }
            let _ = InvalidateRect(ctx.settings_hwnd.get(), None, false);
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

unsafe fn handle_settings_action(hwnd: HWND, ctx: &SharedCtx, action: ControlAction) {
    let mut reposition_widget = false;
    {
        let mut state = ctx.state.borrow_mut();
        let s = &mut state.settings;
        match action {
            ControlAction::ToggleSidebar => state.sidebar_open = !state.sidebar_open,
            ControlAction::NavBack => state.go_back(),
            ControlAction::NavForward => state.go_forward(),
            ControlAction::MinimizeWindow => {
                let _ = SendMessageW(hwnd, WM_SYSCOMMAND, WPARAM(SC_MINIMIZE as usize), LPARAM(0));
            }
            ControlAction::MaximizeWindow => {
                let cmd = if IsZoomed(hwnd).as_bool() {
                    SC_RESTORE
                } else {
                    SC_MAXIMIZE
                };
                let _ = SendMessageW(hwnd, WM_SYSCOMMAND, WPARAM(cmd as usize), LPARAM(0));
            }
            ControlAction::CloseWindow => {
                let _ = ShowWindow(hwnd, SW_HIDE);
            }
            ControlAction::FocusSearch => state.search_focused = true,
            ControlAction::ClearSearch => {
                state.search_query.clear();
                state.search_focused = true;
            }
            ControlAction::SelectPage(p) => {
                state.search_focused = false;
                state.navigate(p);
            }
            ControlAction::SelectSearchResult(p, id) => {
                state.search_query.clear();
                state.search_focused = false;
                state.navigate(p);
                state.highlight_id = Some(id);
            }

            // General
            ControlAction::ToggleStartup => s.launch_at_startup = !s.launch_at_startup,
            ControlAction::ToggleStartMinimized => s.start_minimized = !s.start_minimized,
            ControlAction::ToggleCloseToTray => s.close_to_tray = !s.close_to_tray,
            ControlAction::SetClockFormat(is_24) => {
                s.clock_format = if is_24 {
                    ClockFormat::Hour24
                } else {
                    ClockFormat::Hour12
                };
            }
            ControlAction::ToggleShowSeconds => s.show_seconds = !s.show_seconds,
            ControlAction::ToggleShowHijri => s.show_hijri_date = !s.show_hijri_date,
            ControlAction::CycleLanguage => {
                s.language_index = (s.language_index + 1) % LANGUAGES.len();
                let lang = LANGUAGES[s.language_index];
                state.show_toast(format!("Language: {}", lang));
            }
            ControlAction::ToggleAutoUpdates => s.auto_check_updates = !s.auto_check_updates,
            ControlAction::CheckUpdates => {
                state.show_toast("SalahDesk is up to date (v1.0.0)");
            }
            ControlAction::ResetDefaults => {
                state.settings = Settings::default();
                apply_dwm(hwnd, &state.settings, true);
                state.show_toast("All settings restored to defaults");
                reposition_widget = true;
            }

            // Prayer Times
            ControlAction::CycleMethod => s.calculation_method = s.calculation_method.cycle_next(),
            ControlAction::SetAsrHanafi(hanafi) => {
                s.asr_method = if hanafi {
                    AsrMethod::Hanafi
                } else {
                    AsrMethod::Shafi
                };
            }
            ControlAction::CycleHighLat => s.high_latitude_rule = s.high_latitude_rule.cycle_next(),
            ControlAction::StepHijriOffset(d) => {
                s.hijri_offset_days = (s.hijri_offset_days + d).clamp(-3, 3);
            }
            ControlAction::StepPrayerOffset(idx, d) => match idx {
                0 => s.offsets.fajr = (s.offsets.fajr + d).clamp(-60, 60),
                1 => s.offsets.sunrise = (s.offsets.sunrise + d).clamp(-60, 60),
                2 => s.offsets.dhuhr = (s.offsets.dhuhr + d).clamp(-60, 60),
                3 => s.offsets.asr = (s.offsets.asr + d).clamp(-60, 60),
                4 => s.offsets.maghrib = (s.offsets.maghrib + d).clamp(-60, 60),
                5 => s.offsets.isha = (s.offsets.isha + d).clamp(-60, 60),
                _ => {}
            },
            ControlAction::ClearOffsets => {
                s.offsets = Default::default();
                state.show_toast("Prayer offsets cleared");
            }

            // Appearance
            ControlAction::SetAccent(i) => {
                s.accent_rgb = ACCENT_SWATCHES[i % ACCENT_SWATCHES.len()];
            }
            ControlAction::SetBackdrop(m) => {
                s.backdrop_material = match m {
                    1 => BackdropMaterial::Acrylic,
                    2 => BackdropMaterial::Solid,
                    _ => BackdropMaterial::Mica,
                };
                apply_dwm(hwnd, s, true);
            }
            ControlAction::SetCorners(c) => {
                s.corner_style = match c {
                    1 => CornerStyle::Compact,
                    2 => CornerStyle::Sharp,
                    _ => CornerStyle::Rounded,
                };
            }
            ControlAction::SetDensity(compact) => {
                s.density = if compact {
                    DensityMode::Compact
                } else {
                    DensityMode::Comfortable
                };
            }
            ControlAction::ToggleArabicNames => s.show_arabic_names = !s.show_arabic_names,
            ControlAction::ToggleShowSunrise => s.show_sunrise_on_widget = !s.show_sunrise_on_widget,

            // Location
            ControlAction::CycleCity => {
                let next = (s.city_index + 1) % CITY_PRESETS.len();
                s.apply_city_preset(next);
                let city = s.city_name.clone();
                state.show_toast(format!("Location set to {}", city));
            }
            ControlAction::ToggleAutoDetect => s.auto_detect_location = !s.auto_detect_location,
            ControlAction::StepLatitude(d) => s.latitude = (s.latitude + d as f64 * 0.5).clamp(-90.0, 90.0),
            ControlAction::StepLongitude(d) => s.longitude = (s.longitude + d as f64 * 0.5).clamp(-180.0, 180.0),
            ControlAction::StepElevation(d) => s.elevation_meters = (s.elevation_meters + d * 50).clamp(0, 6000),
            ControlAction::StepTimezone(d) => s.timezone_offset_hours = (s.timezone_offset_hours + d).clamp(-12, 14),

            // Desktop Mode
            ControlAction::ToggleWidgetPreview => s.show_widget_preview = !s.show_widget_preview,
            ControlAction::SetDisplayMode(m) => {
                s.display_mode = match m {
                    1 => DisplayMode::Pinned,
                    2 => DisplayMode::Ticker,
                    3 => DisplayMode::TrayOnly,
                    _ => DisplayMode::Floating,
                };
                reposition_widget = true;
            }
            ControlAction::CycleScreenCorner => {
                s.screen_corner = s.screen_corner.cycle_next();
                s.widget_pos = None;
                reposition_widget = true;
            }
            ControlAction::CycleTargetMonitor => s.target_monitor = s.target_monitor.cycle_next(),
            ControlAction::ToggleAlwaysOnTop => s.always_on_top = !s.always_on_top,
            ControlAction::ToggleClickThrough => s.click_through = !s.click_through,
            ControlAction::ToggleSnapToEdges => s.snap_to_edges = !s.snap_to_edges,
            ControlAction::ToggleLockPosition => s.lock_position = !s.lock_position,

            // Notifications
            ControlAction::ToggleNotifications => s.notifications_enabled = !s.notifications_enabled,
            ControlAction::SetLeadTime(m) => s.lead_time_minutes = m,
            ControlAction::TogglePlayAdhan => s.play_adhan_audio = !s.play_adhan_audio,
            ControlAction::ToggleQuietHours => s.quiet_hours_enabled = !s.quiet_hours_enabled,
            ControlAction::TogglePrayerAlert(i) => match i {
                0 => s.alerts.fajr = !s.alerts.fajr,
                1 => s.alerts.sunrise = !s.alerts.sunrise,
                2 => s.alerts.dhuhr = !s.alerts.dhuhr,
                3 => s.alerts.asr = !s.alerts.asr,
                4 => s.alerts.maghrib = !s.alerts.maghrib,
                5 => s.alerts.isha = !s.alerts.isha,
                _ => {}
            },

            // Advanced
            ControlAction::ToggleHwAccel => s.hardware_acceleration = !s.hardware_acceleration,
            ControlAction::ToggleDwmCorners => {
                s.dwm_rounded_corners = !s.dwm_rounded_corners;
                apply_dwm(hwnd, s, true);
            }
            ControlAction::TogglePortableConfig => {
                s.portable_config_mode = !s.portable_config_mode;
                let portable = s.portable_config_mode;
                state.show_toast(if portable {
                    "Portable config mode enabled"
                } else {
                    "Using AppData configuration"
                });
            }
            ControlAction::ToggleKeepAwake => s.keep_awake_for_adhan = !s.keep_awake_for_adhan,
            ControlAction::ToggleLogging => s.diagnostic_logging = !s.diagnostic_logging,
            _ => {}
        }
        state.settings.save();
    }

    sync_widget_window(ctx, reposition_widget);
}

// ============================================================
// Widget Window Procedure (Primary Desktop Prayer Widget + Tray)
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
        SetTimer(hwnd, TIMER_TICK_ID, 1000, None);
        return LRESULT(0);
    }

    let ptr = GetWindowLongPtrW(hwnd, GWLP_USERDATA) as *mut WidgetWinData;
    if ptr.is_null() {
        return DefWindowProcW(hwnd, msg, wparam, lparam);
    }
    let data = &mut *ptr;

    match msg {
        WM_TRAYICON => {
            let ev = (lparam.0 & 0xFFFF) as u32;
            if ev == WM_RBUTTONUP {
                show_context_menu(hwnd, &data.ctx);
            } else if ev == WM_LBUTTONDBLCLK || ev == WM_LBUTTONUP {
                let visible = {
                    let st = data.ctx.state.borrow();
                    st.settings.show_widget_preview && st.settings.display_mode != DisplayMode::TrayOnly
                };
                if !visible {
                    {
                        let mut st = data.ctx.state.borrow_mut();
                        st.settings.show_widget_preview = true;
                        if st.settings.display_mode == DisplayMode::TrayOnly {
                            st.settings.display_mode = DisplayMode::Floating;
                        }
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
            show_context_menu(hwnd, &data.ctx);
            LRESULT(0)
        }
        WM_LBUTTONDBLCLK => {
            open_settings_window(&data.ctx);
            LRESULT(0)
        }
        WM_LBUTTONDOWN => {
            let locked = data.ctx.state.borrow().settings.lock_position;
            if !locked {
                let _ = ReleaseCapture();
                let _ = SendMessageW(hwnd, WM_NCLBUTTONDOWN, WPARAM(HTCAPTION as usize), LPARAM(0));
            }
            LRESULT(0)
        }
        WM_EXITSIZEMOVE => {
            let mut wr = RECT::default();
            if GetWindowRect(hwnd, &mut wr).is_ok() {
                let mut st = data.ctx.state.borrow_mut();
                st.settings.widget_pos = Some([wr.left, wr.top]);
                st.settings.save();
            }
            LRESULT(0)
        }
        WM_SIZE => {
            let w_px = (lparam.0 & 0xFFFF) as u32;
            let h_px = ((lparam.0 >> 16) & 0xFFFF) as u32;
            let dpi = GetDpiForWindow(hwnd).max(96) as f32;
            data.ctx.widget_dpi.set(dpi);
            data.renderer.resize(w_px, h_px, dpi);
            let _ = InvalidateRect(hwnd, None, false);
            LRESULT(0)
        }
        WM_TIMER => {
            {
                let mut st = data.ctx.state.borrow_mut();
                if let Some((msg, ttl)) = st.toast.take() {
                    if ttl > 1 {
                        st.toast = Some((msg, ttl - 1));
                    }
                }
            }
            let _ = InvalidateRect(hwnd, None, false);
            let sh = data.ctx.settings_hwnd.get();
            if !sh.0.is_null() {
                let _ = InvalidateRect(sh, None, false);
            }
            LRESULT(0)
        }
        WM_PAINT => {
            let mut ps = PAINTSTRUCT::default();
            let _hdc = BeginPaint(hwnd, &mut ps);
            let mut rc = RECT::default();
            let _ = GetClientRect(hwnd, &mut rc);
            let dpi = data.ctx.widget_dpi.get().max(96.0);
            let scale = dpi / 96.0;
            let lw = (rc.right - rc.left) as f32 / scale;
            let lh = (rc.bottom - rc.top) as f32 / scale;
            let settings = data.ctx.state.borrow().settings.clone();
            let _ = data.renderer.render_widget_window(&settings, lw, lh);
            let _ = EndPaint(hwnd, &ps);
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
        _ => DefWindowProcW(hwnd, msg, wparam, lparam),
    }
}

// ============================================================
// Settings Window Procedure (Opened via Right-Click -> Settings...)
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
                    params.rgrc[0].top += 8;
                    params.rgrc[0].left += 8;
                    params.rgrc[0].right -= 8;
                    params.rgrc[0].bottom -= 8;
                }
                return LRESULT(0);
            }
            DefWindowProcW(hwnd, msg, wparam, lparam)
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
            let dpi = GetDpiForWindow(hwnd).max(96) as f32;
            data.ctx.settings_dpi.set(dpi);
            data.ctx.state.borrow_mut().maximized = IsZoomed(hwnd).as_bool();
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
                    ControlAction::DragUiScale
                    | ControlAction::DragWidgetOpacity
                    | ControlAction::DragWidgetTextScale
                    | ControlAction::DragEdgeMargin
                    | ControlAction::DragToastDuration
                    | ControlAction::DragAdhanVolume
                    | ControlAction::DragRefreshInterval => {
                        let track = ui::RectF::new(
                            h.rect.x + 6.0,
                            h.rect.y,
                            (h.rect.w - 12.0).max(1.0),
                            h.rect.h,
                        );
                        let is_margin = matches!(h.action, ControlAction::DragEdgeMargin);
                        {
                            let mut st = data.ctx.state.borrow_mut();
                            st.apply_slider(&h.action, track, lx);
                            st.dragging_slider = Some((h.action, track));
                        }
                        SetCapture(hwnd);
                        sync_widget_window(&data.ctx, is_margin);
                    }
                    other => {
                        if !matches!(other, ControlAction::FocusSearch | ControlAction::ClearSearch) {
                            data.ctx.state.borrow_mut().search_focused = false;
                        }
                        handle_settings_action(hwnd, &data.ctx, other);
                    }
                }
            } else {
                data.ctx.state.borrow_mut().search_focused = false;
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
        WM_KEYDOWN => {
            let vk = wparam.0 as u16;
            let ctrl = key_down(VK_CONTROL.0);
            let alt = key_down(VK_MENU.0);

            let mut handled = true;
            {
                let mut st = data.ctx.state.borrow_mut();
                if ctrl && vk == b'K' as u16 {
                    st.sidebar_open = true;
                    st.search_focused = true;
                } else if alt && vk == VK_LEFT.0 {
                    st.go_back();
                } else if alt && vk == VK_RIGHT.0 {
                    st.go_forward();
                } else if vk == VK_ESCAPE.0 {
                    st.search_query.clear();
                    st.search_focused = false;
                } else if vk == VK_BACK.0 && st.search_focused {
                    st.search_query.pop();
                } else if !st.search_focused && (vk == VK_DOWN.0 || vk == VK_UP.0) {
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
            if handled {
                let _ = InvalidateRect(hwnd, None, false);
            }
            LRESULT(0)
        }
        WM_CHAR => {
            let mut redraw = false;
            {
                let mut st = data.ctx.state.borrow_mut();
                if st.search_focused {
                    if let Some(ch) = char::from_u32(wparam.0 as u32) {
                        if !ch.is_control() && st.search_query.len() < 48 {
                            st.search_query.push(ch);
                            redraw = true;
                        }
                    }
                }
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
            // Closing Settings hides it instead of quitting the prayer widget!
            data.ctx.state.borrow().settings.save();
            let _ = ShowWindow(hwnd, SW_HIDE);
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

        let open_settings_arg = std::env::args().any(|a| a == "--settings");
        let settings = Settings::load();
        let ctx = Rc::new(SharedCtx {
            state: RefCell::new(AppState::new(settings.clone())),
            widget_hwnd: Cell::new(HWND::default()),
            settings_hwnd: Cell::new(HWND::default()),
            widget_dpi: Cell::new(96.0),
            settings_dpi: Cell::new(96.0),
        });

        let instance = GetModuleHandleW(None)?;
        let arrow = LoadCursorW(None, IDC_ARROW)?;

        // Register Widget class
        let widget_class = w!("SalahDeskWidgetWindow");
        let wc_widget = WNDCLASSW {
            style: CS_HREDRAW | CS_VREDRAW | CS_DBLCLKS,
            lpfnWndProc: Some(widget_wnd_proc),
            hInstance: instance.into(),
            hCursor: arrow,
            lpszClassName: widget_class,
            ..Default::default()
        };
        RegisterClassW(&wc_widget);

        // Register Settings class
        let settings_class = w!("SalahDeskSettingsWindow");
        let wc_settings = WNDCLASSW {
            style: CS_HREDRAW | CS_VREDRAW | CS_DBLCLKS,
            lpfnWndProc: Some(settings_wnd_proc),
            hInstance: instance.into(),
            hCursor: arrow,
            lpszClassName: settings_class,
            ..Default::default()
        };
        RegisterClassW(&wc_settings);

        // 1. Create standalone floating Prayer Widget (visible on launch!)
        let (wx, wy, ww, wh) = compute_widget_rect(&settings, 96.0);
        let mut ex_style = WS_EX_LAYERED | WS_EX_TOOLWINDOW;
        if settings.always_on_top {
            ex_style |= WS_EX_TOPMOST;
        }
        if settings.click_through {
            ex_style |= WS_EX_TRANSPARENT;
        }
        let widget_hwnd = CreateWindowExW(
            ex_style,
            widget_class,
            w!("SalahDesk"),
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

        let w_dpi = GetDpiForWindow(widget_hwnd).max(96) as f32;
        ctx.widget_dpi.set(w_dpi);
        let (rx, ry, rw, rh) = compute_widget_rect(&settings, w_dpi);
        let _ = SetWindowPos(
            widget_hwnd,
            if settings.always_on_top { HWND_TOPMOST } else { HWND_NOTOPMOST },
            rx,
            ry,
            rw,
            rh,
            SWP_NOACTIVATE,
        );
        let alpha = ((settings.widget_opacity.clamp(45, 100) as f32 / 100.0) * 255.0).round() as u8;
        let _ = SetLayeredWindowAttributes(widget_hwnd, COLORREF(0), alpha, LWA_ALPHA);
        apply_dwm(widget_hwnd, &settings, false);

        let mut wrc = RECT::default();
        let _ = GetClientRect(widget_hwnd, &mut wrc);
        let widget_renderer = Renderer::new(
            widget_hwnd,
            (wrc.right - wrc.left).max(1) as u32,
            (wrc.bottom - wrc.top).max(1) as u32,
            w_dpi,
        )?;
        let widget_data = Box::new(WidgetWinData {
            ctx: Rc::clone(&ctx),
            renderer: widget_renderer,
        });
        SetWindowLongPtrW(widget_hwnd, GWLP_USERDATA, Box::into_raw(widget_data) as isize);

        // 2. Create Settings window (starts HIDDEN unless --settings passed!)
        let settings_hwnd = CreateWindowExW(
            WINDOW_EX_STYLE::default(),
            settings_class,
            w!("SalahDesk Settings"),
            WS_OVERLAPPEDWINDOW,
            CW_USEDEFAULT,
            CW_USEDEFAULT,
            1645,
            940,
            None,
            None,
            instance,
            None,
        )?;
        ctx.settings_hwnd.set(settings_hwnd);
        apply_dwm(settings_hwnd, &settings, true);

        let s_dpi = GetDpiForWindow(settings_hwnd).max(96) as f32;
        ctx.settings_dpi.set(s_dpi);
        let mut src = RECT::default();
        let _ = GetClientRect(settings_hwnd, &mut src);
        let settings_renderer = Renderer::new(
            settings_hwnd,
            (src.right - src.left).max(1) as u32,
            (src.bottom - src.top).max(1) as u32,
            s_dpi,
        )?;
        let settings_data = Box::new(SettingsWinData {
            ctx: Rc::clone(&ctx),
            renderer: settings_renderer,
        });
        SetWindowLongPtrW(settings_hwnd, GWLP_USERDATA, Box::into_raw(settings_data) as isize);

        if open_settings_arg {
            let _ = ShowWindow(settings_hwnd, SW_SHOW);
        }

        // Respect saved visibility (show widget by default unless TrayOnly)
        let show_widget = settings.show_widget_preview && settings.display_mode != DisplayMode::TrayOnly;
        let _ = ShowWindow(widget_hwnd, if show_widget { SW_SHOW } else { SW_HIDE });
        let _ = InvalidateRect(widget_hwnd, None, false);

        // 3. Add System Tray icon so right-clicking it always opens Settings / controls
        let mut nid: NOTIFYICONDATAW = std::mem::zeroed();
        nid.cbSize = std::mem::size_of::<NOTIFYICONDATAW>() as u32;
        nid.hWnd = widget_hwnd;
        nid.uID = ID_TRAY_ICON;
        nid.uFlags = NIF_MESSAGE | NIF_ICON | NIF_TIP;
        nid.uCallbackMessage = WM_TRAYICON;
        nid.hIcon = LoadIconW(None, IDI_APPLICATION).unwrap_or_default();
        let tip = wide_null("SalahDesk — Right-click for Settings");
        let len = tip.len().min(nid.szTip.len());
        nid.szTip[..len].copy_from_slice(&tip[..len]);
        let _ = Shell_NotifyIconW(NIM_ADD, &nid);

        // 4. Message loop
        let mut msg = MSG::default();
        while GetMessageW(&mut msg, None, 0, 0).into() {
            let _ = TranslateMessage(&msg);
            DispatchMessageW(&msg);
        }

        // Clean up tray icon on exit
        let _ = Shell_NotifyIconW(NIM_DELETE, &nid);
    }
    Ok(())
}
