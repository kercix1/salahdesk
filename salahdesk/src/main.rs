#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

mod prayer;
mod renderer;
mod settings;
mod ui;

use crate::renderer::{AppState, Renderer, CAPTION_BTN_W, TITLEBAR_H};
use crate::settings::{
    AsrMethod, BackdropMaterial, ClockFormat, CornerStyle, DensityMode, DisplayMode, PageId,
    Settings, ACCENT_SWATCHES, CITY_PRESETS, LANGUAGES,
};
use crate::ui::ControlAction;
use windows::core::{w, Result};
use windows::Win32::Foundation::{BOOL, HWND, LPARAM, LRESULT, POINT, RECT, WPARAM};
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
use windows::Win32::UI::WindowsAndMessaging::{
    CreateWindowExW, DefWindowProcW, DispatchMessageW, GetClientRect, GetMessageW,
    GetWindowLongPtrW, GetWindowRect, IsZoomed, KillTimer, LoadCursorW, PostQuitMessage,
    RegisterClassW, SendMessageW, SetTimer, SetWindowLongPtrW, ShowWindow, TranslateMessage,
    CREATESTRUCTW, CS_DBLCLKS, CS_HREDRAW, CS_VREDRAW, CW_USEDEFAULT, GWLP_USERDATA, HTBOTTOM,
    HTBOTTOMLEFT, HTBOTTOMRIGHT, HTCAPTION, HTCLIENT, HTLEFT, HTRIGHT, HTTOP, HTTOPLEFT,
    HTTOPRIGHT, IDC_ARROW, MSG, NCCALCSIZE_PARAMS, SC_MAXIMIZE, SC_MINIMIZE, SC_RESTORE, SW_SHOW,
    WINDOW_EX_STYLE, WM_CHAR, WM_CLOSE, WM_CREATE, WM_DESTROY, WM_KEYDOWN, WM_LBUTTONDOWN,
    WM_LBUTTONUP, WM_MOUSEMOVE, WM_MOUSEWHEEL, WM_NCCALCSIZE, WM_NCHITTEST, WM_PAINT, WM_SIZE,
    WM_SYSCOMMAND, WM_TIMER, WNDCLASSW, WS_OVERLAPPEDWINDOW, WS_VISIBLE,
};

const TIMER_TICK_ID: usize = 1;

struct WindowData {
    state: AppState,
    renderer: Renderer,
    dpi: f32,
}

unsafe fn apply_dwm(hwnd: HWND, settings: &Settings) {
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

    let margins = MARGINS {
        cxLeftWidth: 1,
        cxRightWidth: 1,
        cyTopHeight: 1,
        cyBottomHeight: 1,
    };
    let _ = DwmExtendFrameIntoClientArea(hwnd, &margins);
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

unsafe fn handle_action(hwnd: HWND, data: &mut WindowData, action: ControlAction) {
    let s = &mut data.state.settings;
    match action {
        ControlAction::ToggleSidebar => data.state.sidebar_open = !data.state.sidebar_open,
        ControlAction::NavBack => data.state.go_back(),
        ControlAction::NavForward => data.state.go_forward(),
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
            let _ = SendMessageW(hwnd, WM_CLOSE, WPARAM(0), LPARAM(0));
        }
        ControlAction::FocusSearch => data.state.search_focused = true,
        ControlAction::ClearSearch => {
            data.state.search_query.clear();
            data.state.search_focused = true;
        }
        ControlAction::SelectPage(p) => {
            data.state.search_focused = false;
            data.state.navigate(p);
        }
        ControlAction::SelectSearchResult(p, id) => {
            data.state.search_query.clear();
            data.state.search_focused = false;
            data.state.navigate(p);
            data.state.highlight_id = Some(id);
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
            data.state.show_toast(format!("Language: {}", lang));
        }
        ControlAction::ToggleAutoUpdates => s.auto_check_updates = !s.auto_check_updates,
        ControlAction::CheckUpdates => {
            data.state.show_toast("SalahDesk is up to date (v1.0.0)");
        }
        ControlAction::ResetDefaults => {
            data.state.settings = Settings::default();
            apply_dwm(hwnd, &data.state.settings);
            data.state.show_toast("All settings restored to defaults");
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
            data.state.show_toast("Prayer offsets cleared");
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
            apply_dwm(hwnd, s);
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
            data.state.show_toast(format!("Location set to {}", city));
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
        }
        ControlAction::CycleScreenCorner => s.screen_corner = s.screen_corner.cycle_next(),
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
            apply_dwm(hwnd, s);
        }
        ControlAction::TogglePortableConfig => {
            s.portable_config_mode = !s.portable_config_mode;
            let portable = s.portable_config_mode;
            data.state.show_toast(if portable {
                "Portable config mode enabled"
            } else {
                "Using AppData configuration"
            });
        }
        ControlAction::ToggleKeepAwake => s.keep_awake_for_adhan = !s.keep_awake_for_adhan,
        ControlAction::ToggleLogging => s.diagnostic_logging = !s.diagnostic_logging,

        // Sliders handled by drag
        _ => {}
    }
    data.state.settings.save();
}

unsafe extern "system" fn wnd_proc(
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

    let ptr = GetWindowLongPtrW(hwnd, GWLP_USERDATA) as *mut WindowData;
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
            let scale = data.dpi / 96.0;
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

            // Title bar drag region (leaving nav buttons and caption buttons interactive)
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
            data.dpi = dpi;
            data.state.maximized = IsZoomed(hwnd).as_bool();
            data.renderer.resize(w_px, h_px, dpi);
            let _ = InvalidateRect(hwnd, None, false);
            LRESULT(0)
        }
        WM_MOUSEMOVE => {
            let scale = data.dpi / 96.0;
            let lx = loword(lparam.0) as f32 / scale;
            let ly = hiword(lparam.0) as f32 / scale;
            data.state.hover_pos = (lx, ly);

            if let Some((act, rect)) = data.state.dragging_slider.clone() {
                data.state.apply_slider(&act, rect, lx);
            }
            let _ = InvalidateRect(hwnd, None, false);
            LRESULT(0)
        }
        WM_LBUTTONDOWN => {
            let scale = data.dpi / 96.0;
            let lx = loword(lparam.0) as f32 / scale;
            let ly = hiword(lparam.0) as f32 / scale;

            let hit = data.state.hit_test(lx, ly).cloned();
            if let Some(h) = hit {
                match h.action {
                    ControlAction::DragUiScale
                    | ControlAction::DragWidgetOpacity
                    | ControlAction::DragWidgetTextScale
                    | ControlAction::DragEdgeMargin
                    | ControlAction::DragToastDuration
                    | ControlAction::DragAdhanVolume
                    | ControlAction::DragRefreshInterval => {
                        let track = ui::RectF::new(h.rect.x + 6.0, h.rect.y, (h.rect.w - 12.0).max(1.0), h.rect.h);
                        data.state.apply_slider(&h.action, track, lx);
                        data.state.dragging_slider = Some((h.action, track));
                        SetCapture(hwnd);
                    }
                    other => {
                        if !matches!(other, ControlAction::FocusSearch | ControlAction::ClearSearch) {
                            data.state.search_focused = false;
                        }
                        handle_action(hwnd, data, other);
                    }
                }
            } else {
                data.state.search_focused = false;
            }
            let _ = InvalidateRect(hwnd, None, false);
            LRESULT(0)
        }
        WM_LBUTTONUP => {
            if data.state.dragging_slider.take().is_some() {
                let _ = ReleaseCapture();
            }
            LRESULT(0)
        }
        WM_MOUSEWHEEL => {
            let delta = hiword(wparam.0 as isize) as f32;
            data.state.scroll_y = (data.state.scroll_y - delta * 0.45)
                .clamp(0.0, data.state.max_scroll_y);
            let _ = InvalidateRect(hwnd, None, false);
            LRESULT(0)
        }
        WM_KEYDOWN => {
            let vk = wparam.0 as u16;
            let ctrl = key_down(VK_CONTROL.0);
            let alt = key_down(VK_MENU.0);

            if ctrl && vk == b'K' as u16 {
                data.state.sidebar_open = true;
                data.state.search_focused = true;
                let _ = InvalidateRect(hwnd, None, false);
                return LRESULT(0);
            }
            if alt && vk == VK_LEFT.0 {
                data.state.go_back();
                let _ = InvalidateRect(hwnd, None, false);
                return LRESULT(0);
            }
            if alt && vk == VK_RIGHT.0 {
                data.state.go_forward();
                let _ = InvalidateRect(hwnd, None, false);
                return LRESULT(0);
            }
            if vk == VK_ESCAPE.0 {
                data.state.search_query.clear();
                data.state.search_focused = false;
                let _ = InvalidateRect(hwnd, None, false);
                return LRESULT(0);
            }
            if vk == VK_BACK.0 && data.state.search_focused {
                data.state.search_query.pop();
                let _ = InvalidateRect(hwnd, None, false);
                return LRESULT(0);
            }
            if !data.state.search_focused && (vk == VK_DOWN.0 || vk == VK_UP.0) {
                let idx = PageId::ALL
                    .iter()
                    .position(|&p| p == data.state.active_page())
                    .unwrap_or(0);
                let next = if vk == VK_DOWN.0 {
                    (idx + 1) % PageId::ALL.len()
                } else {
                    (idx + PageId::ALL.len() - 1) % PageId::ALL.len()
                };
                data.state.navigate(PageId::ALL[next]);
                let _ = InvalidateRect(hwnd, None, false);
                return LRESULT(0);
            }
            LRESULT(0)
        }
        WM_CHAR => {
            if data.state.search_focused {
                if let Some(ch) = char::from_u32(wparam.0 as u32) {
                    if !ch.is_control() && data.state.search_query.len() < 48 {
                        data.state.search_query.push(ch);
                        let _ = InvalidateRect(hwnd, None, false);
                    }
                }
            }
            LRESULT(0)
        }
        WM_TIMER => {
            if let Some((msg, ttl)) = data.state.toast.take() {
                if ttl > 1 {
                    data.state.toast = Some((msg, ttl - 1));
                }
            }
            let _ = InvalidateRect(hwnd, None, false);
            LRESULT(0)
        }
        WM_PAINT => {
            let mut ps = PAINTSTRUCT::default();
            let _hdc = BeginPaint(hwnd, &mut ps);
            let mut rc = RECT::default();
            let _ = GetClientRect(hwnd, &mut rc);
            let scale = data.dpi / 96.0;
            let lw = (rc.right - rc.left) as f32 / scale;
            let lh = (rc.bottom - rc.top) as f32 / scale;
            let _ = data.renderer.render(&mut data.state, lw, lh);
            let _ = EndPaint(hwnd, &ps);
            LRESULT(0)
        }
        WM_DESTROY => {
            let _ = KillTimer(hwnd, TIMER_TICK_ID);
            data.state.settings.save();
            drop(Box::from_raw(ptr));
            SetWindowLongPtrW(hwnd, GWLP_USERDATA, 0);
            PostQuitMessage(0);
            LRESULT(0)
        }
        _ => DefWindowProcW(hwnd, msg, wparam, lparam),
    }
}

fn main() -> Result<()> {
    unsafe {
        let _ = SetProcessDpiAwarenessContext(DPI_AWARENESS_CONTEXT_PER_MONITOR_AWARE_V2);

        let instance = GetModuleHandleW(None)?;
        let class_name = w!("SalahDeskSettingsWindow");

        let wc = WNDCLASSW {
            style: CS_HREDRAW | CS_VREDRAW | CS_DBLCLKS,
            lpfnWndProc: Some(wnd_proc),
            hInstance: instance.into(),
            hCursor: LoadCursorW(None, IDC_ARROW)?,
            lpszClassName: class_name,
            ..Default::default()
        };
        RegisterClassW(&wc);

        let init_w = 1645;
        let init_h = 940;

        let hwnd = CreateWindowExW(
            WINDOW_EX_STYLE::default(),
            class_name,
            w!("SalahDesk Settings"),
            WS_OVERLAPPEDWINDOW | WS_VISIBLE,
            CW_USEDEFAULT,
            CW_USEDEFAULT,
            init_w,
            init_h,
            None,
            None,
            instance,
            None,
        )?;

        let settings = Settings::load();
        apply_dwm(hwnd, &settings);

        let dpi = GetDpiForWindow(hwnd).max(96) as f32;
        let mut rc = RECT::default();
        let _ = GetClientRect(hwnd, &mut rc);
        let cw = (rc.right - rc.left).max(1) as u32;
        let ch = (rc.bottom - rc.top).max(1) as u32;

        let renderer = Renderer::new(hwnd, cw, ch, dpi)?;
        let state = AppState::new(settings);
        let data = Box::new(WindowData {
            state,
            renderer,
            dpi,
        });

        SetWindowLongPtrW(hwnd, GWLP_USERDATA, Box::into_raw(data) as isize);
        let _ = ShowWindow(hwnd, SW_SHOW);
        let _ = InvalidateRect(hwnd, None, false);

        let mut msg = MSG::default();
        while GetMessageW(&mut msg, None, 0, 0).into() {
            let _ = TranslateMessage(&msg);
            DispatchMessageW(&msg);
        }
    }
    Ok(())
}
