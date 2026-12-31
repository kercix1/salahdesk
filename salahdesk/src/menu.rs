use windows::core::{w, Result};
use windows::Win32::Foundation::{BOOL, HMODULE, HWND, LPARAM, LRESULT, POINT, RECT, WPARAM};
use windows::Win32::Graphics::Direct2D::Common::{
    D2D1_COLOR_F, D2D_POINT_2F, D2D_RECT_F, D2D_SIZE_U,
};
use windows::Win32::Graphics::Direct2D::{
    D2D1CreateFactory, ID2D1HwndRenderTarget, ID2D1SolidColorBrush,
    D2D1_ANTIALIAS_MODE_PER_PRIMITIVE, D2D1_DRAW_TEXT_OPTIONS_CLIP,
    D2D1_FACTORY_TYPE_SINGLE_THREADED, D2D1_HWND_RENDER_TARGET_PROPERTIES,
    D2D1_PRESENT_OPTIONS_NONE, D2D1_RENDER_TARGET_PROPERTIES, D2D1_ROUNDED_RECT,
};
use windows::Win32::Graphics::DirectWrite::{
    DWriteCreateFactory, IDWriteFactory, IDWriteTextFormat, DWRITE_FACTORY_TYPE_SHARED,
    DWRITE_FONT_STRETCH_NORMAL, DWRITE_FONT_STYLE_NORMAL, DWRITE_FONT_WEIGHT_MEDIUM,
    DWRITE_MEASURING_MODE_NATURAL, DWRITE_PARAGRAPH_ALIGNMENT_CENTER,
    DWRITE_TEXT_ALIGNMENT_LEADING, DWRITE_WORD_WRAPPING_NO_WRAP,
};
use windows::Win32::Graphics::Dwm::{
    DwmSetWindowAttribute, DWMSBT_NONE, DWMWA_BORDER_COLOR, DWMWA_SYSTEMBACKDROP_TYPE,
    DWMWA_USE_IMMERSIVE_DARK_MODE, DWMWA_WINDOW_CORNER_PREFERENCE, DWMWCP_ROUND,
    DWM_SYSTEMBACKDROP_TYPE, DWM_WINDOW_CORNER_PREFERENCE,
};
use windows::Win32::Graphics::Gdi::{
    BeginPaint, EndPaint, GetMonitorInfoW, InvalidateRect, MonitorFromPoint, MONITORINFO,
    MONITOR_DEFAULTTONEAREST, PAINTSTRUCT,
};
use windows::Win32::UI::HiDpi::GetDpiForWindow;
use windows::Win32::UI::Input::KeyboardAndMouse::{VK_DOWN, VK_ESCAPE, VK_RETURN, VK_UP};
use windows::Win32::UI::WindowsAndMessaging::{
    CreateWindowExW, DefWindowProcW, DestroyWindow, DispatchMessageW, GetClientRect, LoadCursorW,
    PeekMessageW, RegisterClassW, SetForegroundWindow, SetWindowLongPtrW, GetWindowLongPtrW,
    ShowWindow, TranslateMessage, WaitMessage, GWLP_USERDATA, HWND_TOP, IDC_ARROW, MSG, PM_REMOVE,
    SW_SHOW, WA_INACTIVE, WM_ACTIVATE, WM_CLOSE, WM_KEYDOWN, WM_KILLFOCUS, WM_LBUTTONUP, WM_MOUSEMOVE,
    WM_PAINT, WM_RBUTTONUP, WNDCLASSW, WS_EX_TOOLWINDOW, WS_POPUP, CS_HREDRAW, CS_VREDRAW,
    SetWindowPos, SWP_SHOWWINDOW,
};

#[derive(Clone, Copy)]
pub struct MenuItem<'a> {
    pub id: usize,
    pub label: &'a str,
    pub checked: bool,
    pub separator: bool,
    pub danger: bool,
}

impl<'a> MenuItem<'a> {
    pub fn item(id: usize, label: &'a str, checked: bool) -> Self {
        Self {
            id,
            label,
            checked,
            separator: false,
            danger: false,
        }
    }

    pub fn danger(id: usize, label: &'a str) -> Self {
        Self {
            id,
            label,
            checked: false,
            separator: false,
            danger: true,
        }
    }

    pub fn sep() -> Self {
        Self {
            id: 0,
            label: "",
            checked: false,
            separator: true,
            danger: false,
        }
    }
}

struct MenuState {
    items: Vec<(usize, String, bool, bool, bool, f32, f32)>, // (id, label, checked, sep, danger, y, h)
    selected_idx: Option<usize>,
    done: bool,
    result_id: Option<usize>,
    width_l: f32,
    height_l: f32,
    accent_rgb: [u8; 3],
    bg_rgb: [u8; 3],
    corner_radius: f32,
    rt: ID2D1HwndRenderTarget,
    brush: ID2D1SolidColorBrush,
    fmt: IDWriteTextFormat,
}

#[inline]
fn rgba(r: u8, g: u8, b: u8, a: f32) -> D2D1_COLOR_F {
    D2D1_COLOR_F {
        r: r as f32 / 255.0,
        g: g as f32 / 255.0,
        b: b as f32 / 255.0,
        a,
    }
}

#[inline]
fn hiword(val: isize) -> i16 {
    ((val >> 16) & 0xFFFF) as i16
}

pub unsafe fn register_menu_class(instance: HMODULE) {
    let arrow = LoadCursorW(None, IDC_ARROW).unwrap_or_default();
    let wc = WNDCLASSW {
        style: CS_HREDRAW | CS_VREDRAW,
        lpfnWndProc: Some(menu_wnd_proc),
        hInstance: instance.into(),
        hCursor: arrow,
        lpszClassName: w!("salahdesk_menu_class"),
        ..Default::default()
    };
    RegisterClassW(&wc);
}

unsafe fn draw_menu(st: &MenuState) {
    let w = st.width_l;
    let h = st.height_l;
    let rad = st.corner_radius;
    let [ar, ag, ab] = st.accent_rgb;
    let [br, bg, bb] = st.bg_rgb;

    st.rt.BeginDraw();
    // Fill edge-to-edge so native Windows 11 DWMWCP_ROUND clips corners cleanly with zero double border.
    st.rt.Clear(Some(&rgba(br, bg, bb, 1.0)));

    for (idx, (_, label, checked, sep, danger, y, ih)) in st.items.iter().enumerate() {
        if *sep {
            let sy = *y + *ih * 0.5;
            st.brush.SetColor(&rgba(255, 255, 255, 0.08));
            st.rt.DrawLine(
                D2D_POINT_2F { x: 10.0, y: sy },
                D2D_POINT_2F { x: w - 10.0, y: sy },
                &st.brush,
                1.0,
                None,
            );
            continue;
        }

        let is_sel = st.selected_idx == Some(idx);
        if is_sel {
            let pill = D2D1_ROUNDED_RECT {
                rect: D2D_RECT_F {
                    left: 5.0,
                    top: *y + 1.0,
                    right: w - 5.0,
                    bottom: *y + *ih - 1.0,
                },
                radiusX: (rad - 3.0).clamp(4.0, 7.0),
                radiusY: (rad - 3.0).clamp(4.0, 7.0),
            };
            if *danger {
                st.brush.SetColor(&rgba(220, 62, 62, 0.24));
                st.rt.FillRoundedRectangle(&pill, &st.brush);
                st.brush.SetColor(&rgba(248, 113, 113, 0.40));
                st.rt.DrawRoundedRectangle(&pill, &st.brush, 0.8, None);
            } else {
                st.brush.SetColor(&rgba(ar, ag, ab, 0.26));
                st.rt.FillRoundedRectangle(&pill, &st.brush);
                st.brush.SetColor(&rgba(ar, ag, ab, 0.52));
                st.rt.DrawRoundedRectangle(&pill, &st.brush, 0.8, None);
            }
        }

        if *checked {
            let cx = 17.0;
            let cy = *y + *ih * 0.5;
            st.brush.SetColor(&if is_sel {
                rgba(255, 255, 255, 1.0)
            } else {
                rgba(ar, ag, ab, 1.0)
            });
            st.rt.DrawLine(
                D2D_POINT_2F { x: cx - 4.0, y: cy + 0.5 },
                D2D_POINT_2F { x: cx - 1.0, y: cy + 3.5 },
                &st.brush,
                1.6,
                None,
            );
            st.rt.DrawLine(
                D2D_POINT_2F { x: cx - 1.0, y: cy + 3.5 },
                D2D_POINT_2F { x: cx + 4.8, y: cy - 3.2 },
                &st.brush,
                1.6,
                None,
            );
        }

        let wide: Vec<u16> = label.encode_utf16().collect();
        let text_color = if *danger {
            if is_sel {
                rgba(255, 200, 200, 1.0)
            } else {
                rgba(240, 148, 148, 1.0)
            }
        } else if is_sel {
            rgba(255, 255, 255, 1.0)
        } else {
            rgba(236, 236, 240, 1.0)
        };
        st.brush.SetColor(&text_color);
        st.rt.DrawText(
            &wide,
            &st.fmt,
            &D2D_RECT_F {
                left: 30.0,
                top: *y,
                right: w - 12.0,
                bottom: *y + *ih,
            },
            &st.brush,
            D2D1_DRAW_TEXT_OPTIONS_CLIP,
            DWRITE_MEASURING_MODE_NATURAL,
        );
    }

    let _ = st.rt.EndDraw(None, None);
}

fn hit_item(st: &MenuState, ly: f32) -> Option<usize> {
    for (i, (_, _, _, sep, _, y, ih)) in st.items.iter().enumerate() {
        if !sep && ly >= *y && ly <= *y + *ih {
            return Some(i);
        }
    }
    None
}

fn step_selection(st: &MenuState, dir: i32) -> Option<usize> {
    let valid: Vec<usize> = st
        .items
        .iter()
        .enumerate()
        .filter_map(|(i, it)| if !it.3 { Some(i) } else { None })
        .collect();
    if valid.is_empty() {
        return None;
    }
    let pos = st
        .selected_idx
        .and_then(|cur| valid.iter().position(|&v| v == cur));
    let next_pos = match pos {
        Some(p) => {
            if dir >= 0 {
                (p + 1) % valid.len()
            } else {
                (p + valid.len() - 1) % valid.len()
            }
        }
        None => {
            if dir >= 0 {
                0
            } else {
                valid.len() - 1
            }
        }
    };
    Some(valid[next_pos])
}

unsafe extern "system" fn menu_wnd_proc(
    hwnd: HWND,
    msg: u32,
    wparam: WPARAM,
    lparam: LPARAM,
) -> LRESULT {
    let ptr = GetWindowLongPtrW(hwnd, GWLP_USERDATA) as *mut MenuState;
    if ptr.is_null() {
        return DefWindowProcW(hwnd, msg, wparam, lparam);
    }
    let st = &mut *ptr;

    match msg {
        WM_PAINT => {
            let mut ps = PAINTSTRUCT::default();
            let _ = BeginPaint(hwnd, &mut ps);
            draw_menu(st);
            let _ = EndPaint(hwnd, &ps);
            LRESULT(0)
        }
        WM_MOUSEMOVE => {
            let dpi = GetDpiForWindow(hwnd).max(96) as f32;
            let ly = hiword(lparam.0) as f32 / (dpi / 96.0);
            let next = hit_item(st, ly);
            if next != st.selected_idx {
                st.selected_idx = next;
                let _ = InvalidateRect(hwnd, None, false);
            }
            LRESULT(0)
        }
        WM_LBUTTONUP | WM_RBUTTONUP => {
            let dpi = GetDpiForWindow(hwnd).max(96) as f32;
            let ly = hiword(lparam.0) as f32 / (dpi / 96.0);
            if let Some(idx) = hit_item(st, ly) {
                st.result_id = Some(st.items[idx].0);
            }
            st.done = true;
            LRESULT(0)
        }
        WM_KEYDOWN => {
            let vk = wparam.0 as u16;
            if vk == VK_ESCAPE.0 {
                st.done = true;
            } else if vk == VK_DOWN.0 {
                st.selected_idx = step_selection(st, 1);
                let _ = InvalidateRect(hwnd, None, false);
            } else if vk == VK_UP.0 {
                st.selected_idx = step_selection(st, -1);
                let _ = InvalidateRect(hwnd, None, false);
            } else if vk == VK_RETURN.0 {
                if let Some(idx) = st.selected_idx {
                    st.result_id = Some(st.items[idx].0);
                }
                st.done = true;
            }
            LRESULT(0)
        }
        WM_ACTIVATE => {
            if (wparam.0 & 0xFFFF) as u32 == WA_INACTIVE {
                st.done = true;
            }
            LRESULT(0)
        }
        WM_KILLFOCUS | WM_CLOSE => {
            st.done = true;
            LRESULT(0)
        }
        _ => DefWindowProcW(hwnd, msg, wparam, lparam),
    }
}

/// Shows a themed, rounded Direct2D context menu anchored near `cursor`, clamped to the monitor work area.
/// Immediately destroys the popup window and frees Direct2D resources on close.
pub unsafe fn show_themed_menu(
    instance: HMODULE,
    cursor: POINT,
    items: &[MenuItem<'_>],
    accent_rgb: [u8; 3],
    bg_rgb: [u8; 3],
    corner_radius: i32,
    from_tray: bool,
) -> Option<usize> {
    let pad_y = 6.0f32;
    let item_h = 32.0f32;
    let sep_h = 9.0f32;
    let width_l = 216.0f32;

    let mut y = pad_y;
    let mut layout_items = Vec::with_capacity(items.len());
    for it in items {
        let h = if it.separator { sep_h } else { item_h };
        layout_items.push((it.id, it.label.to_string(), it.checked, it.separator, it.danger, y, h));
        y += h;
    }
    let height_l = y + pad_y;

    // Match Searchify matte dark grey surface subtly derived from active widget surface
    let menu_bg = [
        bg_rgb[0].clamp(28, 42),
        bg_rgb[1].clamp(28, 42),
        bg_rgb[2].clamp(30, 44),
    ];

    // Create off-screen first so we can query exact monitor DPI before placing
    let Ok(hwnd) = CreateWindowExW(
        WS_EX_TOOLWINDOW,
        w!("salahdesk_menu_class"),
        w!("salahdesk"),
        WS_POPUP,
        cursor.x,
        cursor.y,
        width_l.round() as i32,
        height_l.round() as i32,
        None,
        None,
        instance,
        None,
    ) else {
        return None;
    };

    let dpi = GetDpiForWindow(hwnd).max(96) as f32;
    let scale = dpi / 96.0;
    let w_px = (width_l * scale).round() as i32;
    let h_px = (height_l * scale).round() as i32;

    let hmon = MonitorFromPoint(cursor, MONITOR_DEFAULTTONEAREST);
    let mut mi = MONITORINFO {
        cbSize: std::mem::size_of::<MONITORINFO>() as u32,
        ..Default::default()
    };
    let cursor_gap = (12.0 * scale).round() as i32;
    let (mut px, mut py) = (cursor.x + cursor_gap, cursor.y + cursor_gap);
    if GetMonitorInfoW(hmon, &mut mi).as_bool() {
        let work = mi.rcWork;
        let pad = (8.0 * scale).round() as i32;
        if from_tray {
            // Keep completely clear of both the taskbar and Windows 11 tray overflow flyout.
            px = cursor.x + cursor_gap;
            if px + w_px > work.right - pad {
                px = cursor.x - w_px - cursor_gap;
            }
            let tray_clear = (54.0 * scale).round() as i32;
            py = if cursor.y >= work.bottom - (80.0 * scale).round() as i32 {
                (cursor.y - h_px - tray_clear).max(work.top + pad)
            } else {
                cursor.y - h_px - cursor_gap
            };
        } else {
            // Offset diagonally from cursor tip so the arrow never covers a menu row.
            if px + w_px > work.right - pad {
                px = cursor.x - w_px - cursor_gap;
            }
            if py + h_px > work.bottom - pad {
                py = cursor.y - h_px - cursor_gap;
            }
        }
        px = px.clamp(work.left + pad, (work.right - w_px - pad).max(work.left + pad));
        py = py.clamp(work.top + pad, (work.bottom - h_px - pad).max(work.top + pad));
    }

    let dark = BOOL(1);
    let _ = DwmSetWindowAttribute(
        hwnd,
        DWMWA_USE_IMMERSIVE_DARK_MODE,
        &dark as *const _ as *const _,
        std::mem::size_of::<BOOL>() as u32,
    );
    let corners: DWM_WINDOW_CORNER_PREFERENCE = DWMWCP_ROUND;
    let _ = DwmSetWindowAttribute(
        hwnd,
        DWMWA_WINDOW_CORNER_PREFERENCE,
        &corners as *const _ as *const _,
        std::mem::size_of::<DWM_WINDOW_CORNER_PREFERENCE>() as u32,
    );
    let backdrop: DWM_SYSTEMBACKDROP_TYPE = DWMSBT_NONE;
    let _ = DwmSetWindowAttribute(
        hwnd,
        DWMWA_SYSTEMBACKDROP_TYPE,
        &backdrop as *const _ as *const _,
        std::mem::size_of::<DWM_SYSTEMBACKDROP_TYPE>() as u32,
    );
    // Single crisp subtle dark hairline border (COLORREF = 0x00BBGGRR) matching Searchify
    let border_col: u32 = 0x0040_3D3D;
    let _ = DwmSetWindowAttribute(
        hwnd,
        DWMWA_BORDER_COLOR,
        &border_col as *const u32 as *const _,
        std::mem::size_of::<u32>() as u32,
    );

    let init_res: Result<MenuState> = (|| {
        let d2d_factory: windows::Win32::Graphics::Direct2D::ID2D1Factory =
            D2D1CreateFactory(D2D1_FACTORY_TYPE_SINGLE_THREADED, None)?;
        let dwrite_factory: IDWriteFactory = DWriteCreateFactory(DWRITE_FACTORY_TYPE_SHARED)?;

        let rt_props = D2D1_RENDER_TARGET_PROPERTIES::default();
        let hwnd_props = D2D1_HWND_RENDER_TARGET_PROPERTIES {
            hwnd,
            pixelSize: D2D_SIZE_U {
                width: w_px.max(1) as u32,
                height: h_px.max(1) as u32,
            },
            presentOptions: D2D1_PRESENT_OPTIONS_NONE,
        };
        let rt = d2d_factory.CreateHwndRenderTarget(&rt_props, &hwnd_props)?;
        rt.SetDpi(dpi, dpi);
        rt.SetAntialiasMode(D2D1_ANTIALIAS_MODE_PER_PRIMITIVE);
        let brush = rt.CreateSolidColorBrush(&rgba(255, 255, 255, 1.0), None)?;
        let fmt = dwrite_factory.CreateTextFormat(
            w!("Segoe UI Variable Text"),
            None,
            DWRITE_FONT_WEIGHT_MEDIUM,
            DWRITE_FONT_STYLE_NORMAL,
            DWRITE_FONT_STRETCH_NORMAL,
            12.5,
            w!("en-US"),
        )?;
        fmt.SetTextAlignment(DWRITE_TEXT_ALIGNMENT_LEADING)?;
        fmt.SetParagraphAlignment(DWRITE_PARAGRAPH_ALIGNMENT_CENTER)?;
        fmt.SetWordWrapping(DWRITE_WORD_WRAPPING_NO_WRAP)?;

        Ok(MenuState {
            items: layout_items,
            selected_idx: None,
            done: false,
            result_id: None,
            width_l,
            height_l,
            accent_rgb,
            bg_rgb: menu_bg,
            corner_radius: corner_radius.clamp(6, 12) as f32,
            rt,
            brush,
            fmt,
        })
    })();

    let Ok(state) = init_res else {
        let _ = DestroyWindow(hwnd);
        return None;
    };

    let state_ptr = Box::into_raw(Box::new(state));
    SetWindowLongPtrW(hwnd, GWLP_USERDATA, state_ptr as isize);

    let _ = SetWindowPos(hwnd, HWND_TOP, px, py, w_px, h_px, SWP_SHOWWINDOW);
    let _ = ShowWindow(hwnd, SW_SHOW);
    let _ = SetForegroundWindow(hwnd);
    let mut rc = RECT::default();
    let _ = GetClientRect(hwnd, &mut rc);
    let _ = InvalidateRect(hwnd, None, false);

    let mut msg = MSG::default();
    while !(*state_ptr).done {
        while PeekMessageW(&mut msg, None, 0, 0, PM_REMOVE).as_bool() {
            if msg.message == windows::Win32::UI::WindowsAndMessaging::WM_QUIT {
                (*state_ptr).done = true;
                windows::Win32::UI::WindowsAndMessaging::PostQuitMessage(msg.wParam.0 as i32);
                break;
            }
            let _ = TranslateMessage(&msg);
            DispatchMessageW(&msg);
        }
        if !(*state_ptr).done {
            let _ = WaitMessage();
        }
    }

    let chosen = (*state_ptr).result_id;
    SetWindowLongPtrW(hwnd, GWLP_USERDATA, 0);
    drop(Box::from_raw(state_ptr));
    let _ = DestroyWindow(hwnd);
    chosen
}
