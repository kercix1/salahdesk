use crate::prayer::{
    bearing_to_cardinal, calculate_qibla_bearing, calculate_schedule, format_countdown,
    format_minutes, PRAYER_ARABIC, PRAYER_NAMES,
};
use crate::settings::{
    AsrMethod, BackdropMaterial, ClockFormat, CornerStyle, DensityMode, DisplayMode, PageId,
    Settings, ACCENT_SWATCHES, CITY_PRESETS, LANGUAGES,
};
use crate::ui::{ControlAction, HitRegion, RectF, SEARCH_INDEX};
use windows::core::{w, Result};
use windows::Win32::Foundation::HWND;
use windows::Win32::Graphics::Direct2D::Common::{
    D2D1_COLOR_F, D2D_POINT_2F, D2D_RECT_F, D2D_SIZE_U,
};
use windows::Win32::Graphics::Direct2D::{
    D2D1CreateFactory, ID2D1Factory, ID2D1HwndRenderTarget, ID2D1SolidColorBrush,
    D2D1_ANTIALIAS_MODE_PER_PRIMITIVE, D2D1_DRAW_TEXT_OPTIONS_CLIP, D2D1_ELLIPSE,
    D2D1_FACTORY_TYPE_SINGLE_THREADED, D2D1_HWND_RENDER_TARGET_PROPERTIES,
    D2D1_PRESENT_OPTIONS_NONE, D2D1_RENDER_TARGET_PROPERTIES, D2D1_ROUNDED_RECT,
};
use windows::Win32::Graphics::DirectWrite::{
    DWriteCreateFactory, IDWriteFactory, IDWriteTextFormat, DWRITE_FACTORY_TYPE_SHARED,
    DWRITE_FONT_STRETCH_NORMAL, DWRITE_FONT_STYLE_NORMAL, DWRITE_FONT_WEIGHT_MEDIUM,
    DWRITE_FONT_WEIGHT_NORMAL, DWRITE_FONT_WEIGHT_SEMI_BOLD, DWRITE_MEASURING_MODE_NATURAL,
    DWRITE_PARAGRAPH_ALIGNMENT_CENTER, DWRITE_PARAGRAPH_ALIGNMENT_NEAR,
    DWRITE_TEXT_ALIGNMENT_CENTER, DWRITE_TEXT_ALIGNMENT_LEADING, DWRITE_TEXT_ALIGNMENT_TRAILING,
    DWRITE_WORD_WRAPPING_NO_WRAP, DWRITE_WORD_WRAPPING_WRAP,
};
use windows::Win32::System::SystemInformation::GetLocalTime;

pub const TITLEBAR_H: f32 = 42.0;
pub const SIDEBAR_W: f32 = 252.0;
pub const CONTENT_MAX_W: f32 = 665.0;
pub const CAPTION_BTN_W: f32 = 46.0;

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
fn to_d2d_rect(r: RectF) -> D2D_RECT_F {
    D2D_RECT_F {
        left: r.x,
        top: r.y,
        right: r.right(),
        bottom: r.bottom(),
    }
}

#[inline]
fn to_wide(s: &str) -> Vec<u16> {
    s.encode_utf16().collect()
}

pub struct AppState {
    pub settings: Settings,
    pub history: Vec<PageId>,
    pub history_index: usize,
    pub sidebar_open: bool,
    pub search_query: String,
    pub search_focused: bool,
    pub highlight_id: Option<&'static str>,
    pub scroll_y: f32,
    pub max_scroll_y: f32,
    pub hover_pos: (f32, f32),
    pub dragging_slider: Option<(ControlAction, RectF)>,
    pub toast: Option<(String, u32)>,
    pub hits: Vec<HitRegion>,
    pub maximized: bool,
}

impl AppState {
    pub fn new(settings: Settings) -> Self {
        Self {
            settings,
            history: vec![PageId::General],
            history_index: 0,
            sidebar_open: true,
            search_query: String::new(),
            search_focused: false,
            highlight_id: None,
            scroll_y: 0.0,
            max_scroll_y: 0.0,
            hover_pos: (-100.0, -100.0),
            dragging_slider: None,
            toast: None,
            hits: Vec::with_capacity(96),
            maximized: false,
        }
    }

    pub fn active_page(&self) -> PageId {
        self.history[self.history_index]
    }

    pub fn navigate(&mut self, page: PageId) {
        if self.active_page() == page {
            return;
        }
        self.history.truncate(self.history_index + 1);
        self.history.push(page);
        self.history_index = self.history.len() - 1;
        self.scroll_y = 0.0;
    }

    pub fn go_back(&mut self) {
        if self.history_index > 0 {
            self.history_index -= 1;
            self.scroll_y = 0.0;
        }
    }

    pub fn go_forward(&mut self) {
        if self.history_index + 1 < self.history.len() {
            self.history_index += 1;
            self.scroll_y = 0.0;
        }
    }

    pub fn show_toast(&mut self, msg: impl Into<String>) {
        self.toast = Some((msg.into(), 3));
    }

    pub fn hit_test(&self, x: f32, y: f32) -> Option<&HitRegion> {
        self.hits.iter().rev().find(|h| h.rect.contains(x, y))
    }

    pub fn apply_slider(&mut self, action: &ControlAction, rect: RectF, px: f32) {
        let t = ((px - rect.x) / rect.w.max(1.0)).clamp(0.0, 1.0);
        match action {
            ControlAction::DragUiScale => {
                self.settings.ui_scale = (90.0 + t * 30.0).round() as i32;
            }
            ControlAction::DragWidgetOpacity => {
                self.settings.widget_opacity = (45.0 + t * 55.0).round() as i32;
            }
            ControlAction::DragWidgetTextScale => {
                self.settings.widget_text_scale = (85.0 + t * 35.0).round() as i32;
            }
            ControlAction::DragEdgeMargin => {
                self.settings.edge_margin_px = (8.0 + t * 56.0).round() as i32;
            }
            ControlAction::DragToastDuration => {
                self.settings.toast_duration_seconds = (3.0 + t * 17.0).round() as i32;
            }
            ControlAction::DragAdhanVolume => {
                self.settings.adhan_volume = (10.0 + t * 90.0).round() as i32;
            }
            ControlAction::DragRefreshInterval => {
                let raw = (10.0 + t * 110.0) / 10.0;
                self.settings.refresh_interval_seconds = (raw.round() as i32 * 10).clamp(10, 120);
            }
            _ => {}
        }
        self.settings.save();
    }
}

pub struct Renderer {
    _d2d_factory: ID2D1Factory,
    _dwrite_factory: IDWriteFactory,
    pub rt: ID2D1HwndRenderTarget,
    brush: ID2D1SolidColorBrush,

    fmt_title: IDWriteTextFormat,
    fmt_page_heading: IDWriteTextFormat,
    fmt_section: IDWriteTextFormat,
    fmt_body: IDWriteTextFormat,
    fmt_body_right: IDWriteTextFormat,
    fmt_body_center: IDWriteTextFormat,
    fmt_desc: IDWriteTextFormat,
    fmt_small: IDWriteTextFormat,
    fmt_small_center: IDWriteTextFormat,
    fmt_small_right: IDWriteTextFormat,
    fmt_widget_hero: IDWriteTextFormat,
    fmt_caption_btn: IDWriteTextFormat,
    fmt_nav_icon_glyph: IDWriteTextFormat,
}

impl Renderer {
    pub unsafe fn new(hwnd: HWND, width_px: u32, height_px: u32, dpi: f32) -> Result<Self> {
        let d2d_factory: ID2D1Factory =
            D2D1CreateFactory(D2D1_FACTORY_TYPE_SINGLE_THREADED, None)?;
        let dwrite_factory: IDWriteFactory = DWriteCreateFactory(DWRITE_FACTORY_TYPE_SHARED)?;

        let rt_props = D2D1_RENDER_TARGET_PROPERTIES::default();
        let hwnd_props = D2D1_HWND_RENDER_TARGET_PROPERTIES {
            hwnd,
            pixelSize: D2D_SIZE_U {
                width: width_px.max(1),
                height: height_px.max(1),
            },
            presentOptions: D2D1_PRESENT_OPTIONS_NONE,
        };

        let rt = d2d_factory.CreateHwndRenderTarget(&rt_props, &hwnd_props)?;
        rt.SetDpi(dpi, dpi);
        rt.SetAntialiasMode(D2D1_ANTIALIAS_MODE_PER_PRIMITIVE);

        let brush = rt.CreateSolidColorBrush(&rgba(255, 255, 255, 1.0), None)?;

        let make_fmt = |size: f32,
                        weight: windows::Win32::Graphics::DirectWrite::DWRITE_FONT_WEIGHT,
                        align: windows::Win32::Graphics::DirectWrite::DWRITE_TEXT_ALIGNMENT,
                        wrap: bool|
         -> Result<IDWriteTextFormat> {
            let fmt = dwrite_factory.CreateTextFormat(
                w!("Segoe UI Variable Text"),
                None,
                weight,
                DWRITE_FONT_STYLE_NORMAL,
                DWRITE_FONT_STRETCH_NORMAL,
                size,
                w!("en-US"),
            )?;
            fmt.SetTextAlignment(align)?;
            fmt.SetParagraphAlignment(DWRITE_PARAGRAPH_ALIGNMENT_CENTER)?;
            fmt.SetWordWrapping(if wrap {
                DWRITE_WORD_WRAPPING_WRAP
            } else {
                DWRITE_WORD_WRAPPING_NO_WRAP
            })?;
            Ok(fmt)
        };

        let fmt_desc = make_fmt(11.5, DWRITE_FONT_WEIGHT_NORMAL, DWRITE_TEXT_ALIGNMENT_LEADING, true)?;
        fmt_desc.SetParagraphAlignment(DWRITE_PARAGRAPH_ALIGNMENT_NEAR)?;

        let fmt_title = make_fmt(13.0, DWRITE_FONT_WEIGHT_SEMI_BOLD, DWRITE_TEXT_ALIGNMENT_LEADING, false)?;
        let fmt_page_heading = make_fmt(20.0, DWRITE_FONT_WEIGHT_SEMI_BOLD, DWRITE_TEXT_ALIGNMENT_LEADING, false)?;
        let fmt_section = make_fmt(12.5, DWRITE_FONT_WEIGHT_SEMI_BOLD, DWRITE_TEXT_ALIGNMENT_LEADING, false)?;
        let fmt_body = make_fmt(13.0, DWRITE_FONT_WEIGHT_MEDIUM, DWRITE_TEXT_ALIGNMENT_LEADING, false)?;
        let fmt_body_right = make_fmt(12.5, DWRITE_FONT_WEIGHT_NORMAL, DWRITE_TEXT_ALIGNMENT_TRAILING, false)?;
        let fmt_body_center = make_fmt(12.0, DWRITE_FONT_WEIGHT_MEDIUM, DWRITE_TEXT_ALIGNMENT_CENTER, false)?;
        let fmt_small = make_fmt(11.5, DWRITE_FONT_WEIGHT_NORMAL, DWRITE_TEXT_ALIGNMENT_LEADING, false)?;
        let fmt_small_center = make_fmt(11.5, DWRITE_FONT_WEIGHT_MEDIUM, DWRITE_TEXT_ALIGNMENT_CENTER, false)?;
        let fmt_small_right = make_fmt(11.5, DWRITE_FONT_WEIGHT_NORMAL, DWRITE_TEXT_ALIGNMENT_TRAILING, false)?;
        let fmt_widget_hero = make_fmt(18.0, DWRITE_FONT_WEIGHT_SEMI_BOLD, DWRITE_TEXT_ALIGNMENT_LEADING, false)?;
        let fmt_caption_btn = make_fmt(11.0, DWRITE_FONT_WEIGHT_NORMAL, DWRITE_TEXT_ALIGNMENT_CENTER, false)?;
        let fmt_nav_icon_glyph = make_fmt(11.0, DWRITE_FONT_WEIGHT_SEMI_BOLD, DWRITE_TEXT_ALIGNMENT_CENTER, false)?;

        Ok(Self {
            _d2d_factory: d2d_factory,
            _dwrite_factory: dwrite_factory,
            rt,
            brush,
            fmt_title,
            fmt_page_heading,
            fmt_section,
            fmt_body,
            fmt_body_right,
            fmt_body_center,
            fmt_desc,
            fmt_small,
            fmt_small_center,
            fmt_small_right,
            fmt_widget_hero,
            fmt_caption_btn,
            fmt_nav_icon_glyph,
        })
    }

    pub unsafe fn resize(&self, width_px: u32, height_px: u32, dpi: f32) {
        self.rt.SetDpi(dpi, dpi);
        let _ = self.rt.Resize(&D2D_SIZE_U {
            width: width_px.max(1),
            height: height_px.max(1),
        });
    }

    unsafe fn fill_rect(&self, r: RectF, color: D2D1_COLOR_F) {
        self.brush.SetColor(&color);
        self.rt.FillRectangle(&to_d2d_rect(r), &self.brush);
    }

    unsafe fn fill_round(&self, r: RectF, radius: f32, color: D2D1_COLOR_F) {
        self.brush.SetColor(&color);
        self.rt.FillRoundedRectangle(
            &D2D1_ROUNDED_RECT {
                rect: to_d2d_rect(r),
                radiusX: radius,
                radiusY: radius,
            },
            &self.brush,
        );
    }

    unsafe fn stroke_round(&self, r: RectF, radius: f32, width: f32, color: D2D1_COLOR_F) {
        self.brush.SetColor(&color);
        self.rt.DrawRoundedRectangle(
            &D2D1_ROUNDED_RECT {
                rect: to_d2d_rect(r),
                radiusX: radius,
                radiusY: radius,
            },
            &self.brush,
            width,
            None,
        );
    }

    unsafe fn draw_line(&self, x1: f32, y1: f32, x2: f32, y2: f32, width: f32, color: D2D1_COLOR_F) {
        self.brush.SetColor(&color);
        self.rt.DrawLine(
            D2D_POINT_2F { x: x1, y: y1 },
            D2D_POINT_2F { x: x2, y: y2 },
            &self.brush,
            width,
            None,
        );
    }

    unsafe fn draw_text(&self, text: &str, r: RectF, fmt: &IDWriteTextFormat, color: D2D1_COLOR_F) {
        let wide = to_wide(text);
        self.brush.SetColor(&color);
        self.rt.DrawText(
            &wide,
            fmt,
            &to_d2d_rect(r),
            &self.brush,
            D2D1_DRAW_TEXT_OPTIONS_CLIP,
            DWRITE_MEASURING_MODE_NATURAL,
        );
    }

    unsafe fn draw_toggle(&self, state: &mut AppState, rect: RectF, checked: bool, action: ControlAction) {
        let [ar, ag, ab] = state.settings.accent_rgb;
        let hovered = rect.contains(state.hover_pos.0, state.hover_pos.1);
        let bg = if checked {
            rgba(ar, ag, ab, if hovered { 0.92 } else { 1.0 })
        } else {
            rgba(255, 255, 255, if hovered { 0.12 } else { 0.06 })
        };
        let border = if checked {
            rgba(ar, ag, ab, 0.0)
        } else {
            rgba(255, 255, 255, 0.28)
        };
        self.fill_round(rect, rect.h * 0.5, bg);
        if !checked {
            self.stroke_round(rect, rect.h * 0.5, 1.0, border);
        }
        let thumb_r = 6.0;
        let cx = if checked {
            rect.right() - 9.0
        } else {
            rect.x + 9.0
        };
        self.brush.SetColor(&if checked {
            rgba(255, 255, 255, 1.0)
        } else {
            rgba(204, 204, 210, 1.0)
        });
        self.rt.FillEllipse(
            &D2D1_ELLIPSE {
                point: D2D_POINT_2F {
                    x: cx,
                    y: rect.y + rect.h * 0.5,
                },
                radiusX: thumb_r,
                radiusY: thumb_r,
            },
            &self.brush,
        );
        state.hits.push(HitRegion {
            rect,
            action,
            cursor_ibeam: false,
        });
    }

    unsafe fn draw_slider(
        &self,
        state: &mut AppState,
        x: f32,
        cy: f32,
        w: f32,
        value: i32,
        min: i32,
        max: i32,
        suffix: &str,
        action: ControlAction,
    ) {
        let [ar, ag, ab] = state.settings.accent_rgb;
        let t = ((value - min) as f32 / (max - min).max(1) as f32).clamp(0.0, 1.0);
        let track_rect = RectF::new(x, cy - 2.0, w, 4.0);
        let fill_rect = RectF::new(x, cy - 2.0, w * t, 4.0);
        let hit_rect = RectF::new(x - 6.0, cy - 12.0, w + 12.0, 24.0);

        self.fill_round(track_rect, 2.0, rgba(255, 255, 255, 0.16));
        self.fill_round(fill_rect, 2.0, rgba(ar, ag, ab, 1.0));

        let tx = x + w * t;
        self.brush.SetColor(&rgba(ar, ag, ab, 1.0));
        self.rt.FillEllipse(
            &D2D1_ELLIPSE {
                point: D2D_POINT_2F { x: tx, y: cy },
                radiusX: 7.5,
                radiusY: 7.5,
            },
            &self.brush,
        );
        self.brush.SetColor(&rgba(246, 246, 247, 1.0));
        self.rt.FillEllipse(
            &D2D1_ELLIPSE {
                point: D2D_POINT_2F { x: tx, y: cy },
                radiusX: 5.0,
                radiusY: 5.0,
            },
            &self.brush,
        );

        let val_str = format!("{}{}", value, suffix);
        self.draw_text(
            &val_str,
            RectF::new(x + w + 8.0, cy - 10.0, 44.0, 20.0),
            &self.fmt_small_right,
            rgba(238, 238, 242, 1.0),
        );

        state.hits.push(HitRegion {
            rect: hit_rect,
            action,
            cursor_ibeam: false,
        });
    }

    unsafe fn draw_segmented(
        &self,
        state: &mut AppState,
        right_edge: f32,
        cy: f32,
        items: &[(&str, bool, ControlAction)],
    ) {
        let [ar, ag, ab] = state.settings.accent_rgb;
        let ctrl_r = state.settings.control_radius();
        let widths: Vec<f32> = items
            .iter()
            .map(|(lbl, _, _)| (lbl.len() as f32 * 6.8 + 20.0).max(56.0))
            .collect();
        let total_w: f32 = widths.iter().sum::<f32>() + 6.0;
        let container = RectF::new(right_edge - total_w, cy - 14.0, total_w, 28.0);
        self.fill_round(container, ctrl_r, rgba(28, 28, 30, 1.0));
        self.stroke_round(container, ctrl_r, 1.0, rgba(255, 255, 255, 0.09));

        let mut cur_x = container.x + 3.0;
        for (i, (label, active, action)) in items.iter().enumerate() {
            let w = widths[i];
            let r = RectF::new(cur_x, container.y + 3.0, w, 22.0);
            let hovered = r.contains(state.hover_pos.0, state.hover_pos.1);
            if *active {
                self.fill_round(r, (ctrl_r - 2.0).max(1.0), rgba(ar, ag, ab, 1.0));
            } else if hovered {
                self.fill_round(r, (ctrl_r - 2.0).max(1.0), rgba(255, 255, 255, 0.06));
            }
            self.draw_text(
                label,
                r,
                &self.fmt_small_center,
                if *active {
                    rgba(255, 255, 255, 1.0)
                } else {
                    rgba(166, 166, 174, 1.0)
                },
            );
            state.hits.push(HitRegion {
                rect: r,
                action: action.clone(),
                cursor_ibeam: false,
            });
            cur_x += w;
        }
    }

    unsafe fn draw_button(
        &self,
        state: &mut AppState,
        rect: RectF,
        label: &str,
        danger: bool,
        action: ControlAction,
    ) {
        let ctrl_r = state.settings.control_radius();
        let hovered = rect.contains(state.hover_pos.0, state.hover_pos.1);
        let (bg, border, fg) = if danger {
            (
                rgba(58, 35, 37, if hovered { 1.0 } else { 0.85 }),
                rgba(248, 113, 113, 0.30),
                rgba(252, 165, 165, 1.0),
            )
        } else {
            (
                if hovered {
                    rgba(60, 60, 66, 1.0)
                } else {
                    rgba(50, 50, 55, 1.0)
                },
                rgba(255, 255, 255, 0.10),
                rgba(242, 242, 244, 1.0),
            )
        };
        self.fill_round(rect, ctrl_r, bg);
        self.stroke_round(rect, ctrl_r, 1.0, border);
        self.draw_text(label, rect, &self.fmt_small_center, fg);
        state.hits.push(HitRegion {
            rect,
            action,
            cursor_ibeam: false,
        });
    }

    unsafe fn draw_stepper(
        &self,
        state: &mut AppState,
        right_edge: f32,
        cy: f32,
        value_text: &str,
        dec_action: ControlAction,
        inc_action: ControlAction,
    ) {
        let ctrl_r = state.settings.control_radius();
        let box_r = RectF::new(right_edge - 106.0, cy - 13.0, 106.0, 26.0);
        self.fill_round(box_r, ctrl_r, rgba(28, 28, 30, 1.0));
        self.stroke_round(box_r, ctrl_r, 1.0, rgba(255, 255, 255, 0.09));

        let dec_r = RectF::new(box_r.x + 2.0, box_r.y + 2.0, 24.0, 22.0);
        let inc_r = RectF::new(box_r.right() - 26.0, box_r.y + 2.0, 24.0, 22.0);

        if dec_r.contains(state.hover_pos.0, state.hover_pos.1) {
            self.fill_round(dec_r, (ctrl_r - 2.0).max(1.0), rgba(255, 255, 255, 0.09));
        }
        if inc_r.contains(state.hover_pos.0, state.hover_pos.1) {
            self.fill_round(inc_r, (ctrl_r - 2.0).max(1.0), rgba(255, 255, 255, 0.09));
        }

        self.draw_text("\u{2212}", dec_r, &self.fmt_body_center, rgba(190, 190, 198, 1.0));
        self.draw_text(
            value_text,
            RectF::new(box_r.x + 26.0, box_r.y, 54.0, 26.0),
            &self.fmt_small_center,
            rgba(242, 242, 244, 1.0),
        );
        self.draw_text("+", inc_r, &self.fmt_body_center, rgba(190, 190, 198, 1.0));

        state.hits.push(HitRegion {
            rect: dec_r,
            action: dec_action,
            cursor_ibeam: false,
        });
        state.hits.push(HitRegion {
            rect: inc_r,
            action: inc_action,
            cursor_ibeam: false,
        });
    }

    unsafe fn draw_card_frame(&self, state: &AppState, rect: RectF, row_count: usize, row_h: f32) {
        let r = state.settings.card_radius();
        let card_bg = match state.settings.backdrop_material {
            BackdropMaterial::Acrylic => rgba(42, 44, 50, 0.90),
            BackdropMaterial::Solid => rgba(38, 38, 41, 1.0),
            BackdropMaterial::Mica => rgba(40, 40, 43, 1.0),
        };
        self.fill_round(rect, r, card_bg);
        self.stroke_round(rect, r, 1.0, rgba(255, 255, 255, 0.07));
        for i in 1..row_count {
            let y = rect.y + i as f32 * row_h;
            self.draw_line(rect.x + 1.0, y, rect.right() - 1.0, y, 1.0, rgba(255, 255, 255, 0.065));
        }
    }

    unsafe fn draw_row_labels(
        &self,
        state: &AppState,
        row_rect: RectF,
        id: &'static str,
        title: &str,
        desc: &str,
        right_reserve: f32,
    ) {
        let [ar, ag, ab] = state.settings.accent_rgb;
        if state.highlight_id == Some(id) {
            self.fill_rect(row_rect, rgba(ar, ag, ab, 0.18));
        } else if row_rect.contains(state.hover_pos.0, state.hover_pos.1) {
            self.fill_rect(row_rect, rgba(255, 255, 255, 0.02));
        }
        let max_w = (row_rect.w - right_reserve - 28.0).max(120.0);
        self.draw_text(
            title,
            RectF::new(row_rect.x + 16.0, row_rect.y + 11.0, max_w, 18.0),
            &self.fmt_body,
            rgba(242, 242, 244, 1.0),
        );
        self.draw_text(
            desc,
            RectF::new(row_rect.x + 16.0, row_rect.y + 31.0, max_w, 22.0),
            &self.fmt_desc,
            rgba(156, 156, 164, 1.0),
        );
    }

    unsafe fn draw_section_heading(&self, x: f32, y: f32, w: f32, title: &str) {
        self.draw_text(
            title,
            RectF::new(x + 2.0, y, w, 20.0),
            &self.fmt_section,
            rgba(229, 229, 232, 1.0),
        );
    }

    pub unsafe fn render(&self, state: &mut AppState, width: f32, height: f32) -> Result<()> {
        state.hits.clear();

        let st = GetLocalTime();
        let schedule = calculate_schedule(
            &state.settings,
            st.wYear as i32,
            st.wMonth as i32,
            st.wDay as i32,
            st.wHour as i32,
            st.wMinute as i32,
            st.wSecond as i32,
        );

        let [ar, ag, ab] = state.settings.accent_rgb;
        let bg = match state.settings.backdrop_material {
            BackdropMaterial::Acrylic => rgba(26, 28, 33, 1.0),
            BackdropMaterial::Solid => rgba(28, 28, 30, 1.0),
            BackdropMaterial::Mica => rgba(30, 30, 32, 1.0),
        };
        let chrome_bg = match state.settings.backdrop_material {
            BackdropMaterial::Acrylic => rgba(32, 34, 40, 1.0),
            BackdropMaterial::Solid => rgba(33, 33, 35, 1.0),
            BackdropMaterial::Mica => rgba(35, 35, 38, 1.0),
        };

        self.rt.BeginDraw();
        self.rt.Clear(Some(&bg));

        // 1. Top title bar
        let tb = RectF::new(0.0, 0.0, width, TITLEBAR_H);
        self.fill_rect(tb, chrome_bg);
        self.draw_line(0.0, TITLEBAR_H, width, TITLEBAR_H, 1.0, rgba(255, 255, 255, 0.06));

        let toggle_r = RectF::new(8.0, 7.0, 32.0, 28.0);
        if toggle_r.contains(state.hover_pos.0, state.hover_pos.1) {
            self.fill_round(toggle_r, 5.0, rgba(255, 255, 255, 0.08));
        }
        // Minimal sidebar icon
        self.stroke_round(RectF::new(16.0, 15.0, 16.0, 12.0), 2.0, 1.2, rgba(208, 208, 214, 1.0));
        self.draw_line(21.5, 15.0, 21.5, 27.0, 1.2, rgba(208, 208, 214, 1.0));
        state.hits.push(HitRegion {
            rect: toggle_r,
            action: ControlAction::ToggleSidebar,
            cursor_ibeam: false,
        });

        let back_r = RectF::new(44.0, 7.0, 28.0, 28.0);
        let can_back = state.history_index > 0;
        if can_back && back_r.contains(state.hover_pos.0, state.hover_pos.1) {
            self.fill_round(back_r, 5.0, rgba(255, 255, 255, 0.08));
        }
        self.draw_text(
            "\u{2039}",
            back_r,
            &self.fmt_page_heading,
            if can_back { rgba(215, 215, 222, 1.0) } else { rgba(110, 110, 118, 0.5) },
        );
        if can_back {
            state.hits.push(HitRegion {
                rect: back_r,
                action: ControlAction::NavBack,
                cursor_ibeam: false,
            });
        }

        let fwd_r = RectF::new(74.0, 7.0, 28.0, 28.0);
        let can_fwd = state.history_index + 1 < state.history.len();
        if can_fwd && fwd_r.contains(state.hover_pos.0, state.hover_pos.1) {
            self.fill_round(fwd_r, 5.0, rgba(255, 255, 255, 0.08));
        }
        self.draw_text(
            "\u{203A}",
            fwd_r,
            &self.fmt_page_heading,
            if can_fwd { rgba(215, 215, 222, 1.0) } else { rgba(110, 110, 118, 0.5) },
        );
        if can_fwd {
            state.hits.push(HitRegion {
                rect: fwd_r,
                action: ControlAction::NavForward,
                cursor_ibeam: false,
            });
        }

        self.draw_text(
            state.active_page().title(),
            RectF::new(112.0, 0.0, 320.0, TITLEBAR_H),
            &self.fmt_title,
            rgba(242, 242, 244, 1.0),
        );

        // Native-style Windows caption buttons
        let min_r = RectF::new(width - CAPTION_BTN_W * 3.0, 0.0, CAPTION_BTN_W, TITLEBAR_H);
        let max_r = RectF::new(width - CAPTION_BTN_W * 2.0, 0.0, CAPTION_BTN_W, TITLEBAR_H);
        let cls_r = RectF::new(width - CAPTION_BTN_W, 0.0, CAPTION_BTN_W, TITLEBAR_H);

        if min_r.contains(state.hover_pos.0, state.hover_pos.1) {
            self.fill_rect(min_r, rgba(255, 255, 255, 0.08));
        }
        if max_r.contains(state.hover_pos.0, state.hover_pos.1) {
            self.fill_rect(max_r, rgba(255, 255, 255, 0.08));
        }
        if cls_r.contains(state.hover_pos.0, state.hover_pos.1) {
            self.fill_rect(cls_r, rgba(196, 43, 28, 1.0));
        }
        self.draw_text("\u{2014}", min_r, &self.fmt_caption_btn, rgba(212, 212, 218, 1.0));
        self.draw_text(
            if state.maximized { "\u{29C9}" } else { "\u{25A1}" },
            max_r,
            &self.fmt_caption_btn,
            rgba(212, 212, 218, 1.0),
        );
        self.draw_text("\u{2715}", cls_r, &self.fmt_caption_btn, rgba(232, 232, 236, 1.0));

        state.hits.push(HitRegion { rect: min_r, action: ControlAction::MinimizeWindow, cursor_ibeam: false });
        state.hits.push(HitRegion { rect: max_r, action: ControlAction::MaximizeWindow, cursor_ibeam: false });
        state.hits.push(HitRegion { rect: cls_r, action: ControlAction::CloseWindow, cursor_ibeam: false });

        // 2. Left Sidebar
        let sidebar_w = if state.sidebar_open { SIDEBAR_W } else { 0.0 };
        if state.sidebar_open {
            let sb = RectF::new(0.0, TITLEBAR_H, SIDEBAR_W, height - TITLEBAR_H);
            self.fill_rect(sb, chrome_bg);
            self.draw_line(SIDEBAR_W, TITLEBAR_H, SIDEBAR_W, height, 1.0, rgba(255, 255, 255, 0.06));

            // App brand mark
            let mark = RectF::new(14.0, TITLEBAR_H + 14.0, 22.0, 22.0);
            self.fill_round(mark, 6.0, rgba(ar, ag, ab, 1.0));
            self.brush.SetColor(&rgba(255, 255, 255, 0.95));
            self.rt.FillEllipse(
                &D2D1_ELLIPSE {
                    point: D2D_POINT_2F { x: mark.x + 11.0, y: mark.y + 11.0 },
                    radiusX: 5.5,
                    radiusY: 5.5,
                },
                &self.brush,
            );
            self.brush.SetColor(&rgba(ar, ag, ab, 1.0));
            self.rt.FillEllipse(
                &D2D1_ELLIPSE {
                    point: D2D_POINT_2F { x: mark.x + 13.5, y: mark.y + 9.0 },
                    radiusX: 4.5,
                    radiusY: 4.5,
                },
                &self.brush,
            );
            self.draw_text(
                "SalahDesk",
                RectF::new(44.0, TITLEBAR_H + 13.0, 150.0, 24.0),
                &self.fmt_title,
                rgba(242, 242, 244, 1.0),
            );

            // Search settings box
            let ctrl_r = state.settings.control_radius();
            let search_r = RectF::new(12.0, TITLEBAR_H + 46.0, SIDEBAR_W - 24.0, 30.0);
            self.fill_round(search_r, ctrl_r, rgba(24, 24, 26, 1.0));
            self.stroke_round(
                search_r,
                ctrl_r,
                1.0,
                if state.search_focused {
                    rgba(ar, ag, ab, 1.0)
                } else {
                    rgba(255, 255, 255, 0.10)
                },
            );
            let display_query = if state.search_query.is_empty() {
                "Search settings"
            } else {
                &state.search_query
            };
            self.draw_text(
                display_query,
                RectF::new(search_r.x + 10.0, search_r.y, search_r.w - 38.0, search_r.h),
                &self.fmt_small,
                if state.search_query.is_empty() {
                    rgba(128, 128, 136, 1.0)
                } else {
                    rgba(242, 242, 244, 1.0)
                },
            );
            if !state.search_query.is_empty() {
                let clr_r = RectF::new(search_r.right() - 24.0, search_r.y + 4.0, 20.0, 22.0);
                self.draw_text("\u{2715}", clr_r, &self.fmt_small_center, rgba(160, 160, 168, 1.0));
                state.hits.push(HitRegion {
                    rect: clr_r,
                    action: ControlAction::ClearSearch,
                    cursor_ibeam: false,
                });
            }
            state.hits.push(HitRegion {
                rect: search_r,
                action: ControlAction::FocusSearch,
                cursor_ibeam: true,
            });

            // Navigation list OR live search results
            let query = state.search_query.trim().to_lowercase();
            let mut nav_y = TITLEBAR_H + 88.0;
            if !query.is_empty() {
                let mut count = 0;
                for item in &SEARCH_INDEX {
                    if item.title.to_lowercase().contains(&query)
                        || item.section.to_lowercase().contains(&query)
                        || item.keywords.contains(&query)
                        || item.page.title().to_lowercase().contains(&query)
                    {
                        let row_r = RectF::new(10.0, nav_y, SIDEBAR_W - 20.0, 42.0);
                        if row_r.contains(state.hover_pos.0, state.hover_pos.1) {
                            self.fill_round(row_r, ctrl_r, rgba(255, 255, 255, 0.06));
                        }
                        let (ir, ig, ib) = item.page.icon_rgb();
                        let icon_r = RectF::new(row_r.x + 8.0, row_r.y + 10.0, 22.0, 22.0);
                        self.fill_round(icon_r, 5.0, rgba(ir, ig, ib, 1.0));
                        self.draw_text(
                            &item.page.title()[..1],
                            icon_r,
                            &self.fmt_nav_icon_glyph,
                            rgba(255, 255, 255, 1.0),
                        );
                        self.draw_text(
                            item.title,
                            RectF::new(row_r.x + 38.0, row_r.y + 5.0, row_r.w - 46.0, 17.0),
                            &self.fmt_small,
                            rgba(242, 242, 244, 1.0),
                        );
                        self.draw_text(
                            &format!("{} \u{00B7} {}", item.page.title(), item.section),
                            RectF::new(row_r.x + 38.0, row_r.y + 21.0, row_r.w - 46.0, 16.0),
                            &self.fmt_small,
                            rgba(145, 145, 154, 1.0),
                        );
                        state.hits.push(HitRegion {
                            rect: row_r,
                            action: ControlAction::SelectSearchResult(item.page, item.id),
                            cursor_ibeam: false,
                        });
                        nav_y += 44.0;
                        count += 1;
                        if count >= 9 {
                            break;
                        }
                    }
                }
                if count == 0 {
                    self.draw_text(
                        "No matching settings",
                        RectF::new(18.0, nav_y + 4.0, SIDEBAR_W - 36.0, 24.0),
                        &self.fmt_small,
                        rgba(140, 140, 148, 1.0),
                    );
                }
            } else {
                let glyphs = ["\u{2699}", "\u{25F7}", "\u{25C9}", "\u{2316}", "\u{25A3}", "\u{266A}", "\u{2630}"];
                for (i, page) in PageId::ALL.iter().enumerate() {
                    let row_r = RectF::new(10.0, nav_y, SIDEBAR_W - 20.0, 34.0);
                    let active = *page == state.active_page();
                    let hovered = row_r.contains(state.hover_pos.0, state.hover_pos.1);
                    if active {
                        self.fill_round(row_r, ctrl_r, rgba(ar, ag, ab, 1.0));
                    } else if hovered {
                        self.fill_round(row_r, ctrl_r, rgba(255, 255, 255, 0.06));
                    }
                    let (ir, ig, ib) = page.icon_rgb();
                    let icon_r = RectF::new(row_r.x + 8.0, row_r.y + 6.0, 22.0, 22.0);
                    self.fill_round(
                        icon_r,
                        5.0,
                        if active {
                            rgba(255, 255, 255, 0.20)
                        } else {
                            rgba(ir, ig, ib, 1.0)
                        },
                    );
                    self.draw_text(glyphs[i], icon_r, &self.fmt_nav_icon_glyph, rgba(255, 255, 255, 1.0));
                    self.draw_text(
                        page.title(),
                        RectF::new(row_r.x + 38.0, row_r.y, row_r.w - 46.0, row_r.h),
                        &self.fmt_body,
                        if active || hovered {
                            rgba(255, 255, 255, 1.0)
                        } else {
                            rgba(216, 216, 222, 1.0)
                        },
                    );
                    state.hits.push(HitRegion {
                        rect: row_r,
                        action: ControlAction::SelectPage(*page),
                        cursor_ibeam: false,
                    });
                    nav_y += 37.0;
                }
            }

            self.draw_line(0.0, height - 34.0, SIDEBAR_W, height - 34.0, 1.0, rgba(255, 255, 255, 0.05));
            self.draw_text("Settings", RectF::new(16.0, height - 34.0, 120.0, 34.0), &self.fmt_small, rgba(120, 120, 128, 1.0));
            self.draw_text("v1.0.0", RectF::new(SIDEBAR_W - 76.0, height - 34.0, 60.0, 34.0), &self.fmt_small_right, rgba(120, 120, 128, 1.0));
        }

        // 3. Left-aligned ~665px settings content area (preserving large quiet area on the right!)
        let content_area = RectF::new(sidebar_w, TITLEBAR_H, width - sidebar_w, height - TITLEBAR_H);
        let col_x = sidebar_w + 36.0;
        let col_w = (content_area.w - 72.0).clamp(320.0, CONTENT_MAX_W);
        let row_h = match state.settings.density {
            DensityMode::Comfortable => 60.0,
            DensityMode::Compact => 52.0,
        };

        self.rt.PushAxisAlignedClip(&to_d2d_rect(content_area), D2D1_ANTIALIAS_MODE_PER_PRIMITIVE);

        let mut y = TITLEBAR_H + 24.0 - state.scroll_y;
        self.draw_text(
            state.active_page().title(),
            RectF::new(col_x, y, col_w, 28.0),
            &self.fmt_page_heading,
            rgba(246, 246, 248, 1.0),
        );
        y += 28.0;
        self.draw_text(
            state.active_page().description(),
            RectF::new(col_x, y, col_w, 18.0),
            &self.fmt_small,
            rgba(156, 156, 164, 1.0),
        );
        y += 32.0;

        match state.active_page() {
            PageId::General => {
                self.draw_section_heading(col_x, y, col_w, "Startup");
                y += 26.0;
                let c1 = RectF::new(col_x, y, col_w, row_h * 3.0);
                self.draw_card_frame(state, c1, 3, row_h);
                self.draw_toggle_row(state, c1.x, y, col_w, row_h, "gen-startup", "Launch at Windows startup", "Automatically start SalahDesk in the background when you sign in.", state.settings.launch_at_startup, ControlAction::ToggleStartup);
                self.draw_toggle_row(state, c1.x, y + row_h, col_w, row_h, "gen-min", "Start minimized to system tray", "Keep the settings window hidden on startup while tracking runs.", state.settings.start_minimized, ControlAction::ToggleStartMinimized);
                self.draw_toggle_row(state, c1.x, y + row_h * 2.0, col_w, row_h, "gen-close", "Close button minimizes to tray", "Hide this window to the notification area instead of exiting.", state.settings.close_to_tray, ControlAction::ToggleCloseToTray);
                y += c1.h + 22.0;

                self.draw_section_heading(col_x, y, col_w, "Regional & Time");
                y += 26.0;
                let c2 = RectF::new(col_x, y, col_w, row_h * 4.0);
                self.draw_card_frame(state, c2, 4, row_h);
                let r0 = RectF::new(c2.x, y, col_w, row_h);
                self.draw_row_labels(state, r0, "gen-clock", "Time format", "Applies across prayer schedules, alerts, and the desktop widget.", 160.0);
                self.draw_segmented(state, r0.right() - 16.0, r0.y + row_h * 0.5, &[
                    ("12-hour", state.settings.clock_format == ClockFormat::Hour12, ControlAction::SetClockFormat(false)),
                    ("24-hour", state.settings.clock_format == ClockFormat::Hour24, ControlAction::SetClockFormat(true)),
                ]);
                self.draw_toggle_row(state, c2.x, y + row_h, col_w, row_h, "gen-sec", "Show seconds in countdown", "Display second-by-second time remaining to the next prayer.", state.settings.show_seconds, ControlAction::ToggleShowSeconds);
                self.draw_toggle_row(state, c2.x, y + row_h * 2.0, col_w, row_h, "gen-hijri", "Show Hijri date", "Display the Islamic lunar date alongside the Gregorian schedule.", state.settings.show_hijri_date, ControlAction::ToggleShowHijri);
                let r3 = RectF::new(c2.x, y + row_h * 3.0, col_w, row_h);
                self.draw_row_labels(state, r3, "gen-lang", "Display language", "Preferred locale for labels and prayer formatting.", 170.0);
                self.draw_button(state, RectF::new(r3.right() - 156.0, r3.y + row_h * 0.5 - 14.0, 140.0, 28.0), LANGUAGES[state.settings.language_index % LANGUAGES.len()], false, ControlAction::CycleLanguage);
                y += c2.h + 22.0;

                self.draw_section_heading(col_x, y, col_w, "Application");
                y += 26.0;
                let c3 = RectF::new(col_x, y, col_w, row_h * 3.0);
                self.draw_card_frame(state, c3, 3, row_h);
                self.draw_toggle_row(state, c3.x, y, col_w, row_h, "gen-upd", "Check for updates automatically", "Periodically check for new SalahDesk releases.", state.settings.auto_check_updates, ControlAction::ToggleAutoUpdates);
                let u1 = RectF::new(c3.x, y + row_h, col_w, row_h);
                self.draw_row_labels(state, u1, "gen-ver", "SalahDesk version 1.0.0", "Settings are saved locally in AppData\\SalahDesk\\settings.json.", 160.0);
                self.draw_button(state, RectF::new(u1.right() - 140.0, u1.y + row_h * 0.5 - 14.0, 124.0, 28.0), "Check updates", false, ControlAction::CheckUpdates);
                let u2 = RectF::new(c3.x, y + row_h * 2.0, col_w, row_h);
                self.draw_row_labels(state, u2, "gen-reset", "Reset preferences", "Restore all settings to their factory defaults.", 140.0);
                self.draw_button(state, RectF::new(u2.right() - 128.0, u2.y + row_h * 0.5 - 14.0, 112.0, 28.0), "Reset defaults", true, ControlAction::ResetDefaults);
                y += c3.h + 36.0;
            }
            PageId::PrayerTimes => {
                self.draw_section_heading(col_x, y, col_w, "Schedule Engine");
                y += 26.0;
                let c1 = RectF::new(col_x, y, col_w, row_h * 4.0);
                self.draw_card_frame(state, c1, 4, row_h);
                let r0 = RectF::new(c1.x, y, col_w, row_h);
                self.draw_row_labels(state, r0, "pt-method", "Calculation method", "Click to cycle regional Fajr/Isha astronomical conventions.", 210.0);
                self.draw_button(state, RectF::new(r0.right() - 204.0, r0.y + row_h * 0.5 - 14.0, 188.0, 28.0), state.settings.calculation_method.label(), false, ControlAction::CycleMethod);
                let r1 = RectF::new(c1.x, y + row_h, col_w, row_h);
                self.draw_row_labels(state, r1, "pt-asr", "Asr juristic method", "Shafi uses 1\u{00D7} shadow length; Hanafi uses 2\u{00D7}.", 190.0);
                self.draw_segmented(state, r1.right() - 16.0, r1.y + row_h * 0.5, &[
                    ("Shafi", state.settings.asr_method == AsrMethod::Shafi, ControlAction::SetAsrHanafi(false)),
                    ("Hanafi", state.settings.asr_method == AsrMethod::Hanafi, ControlAction::SetAsrHanafi(true)),
                ]);
                let r2 = RectF::new(c1.x, y + row_h * 2.0, col_w, row_h);
                self.draw_row_labels(state, r2, "pt-highlat", "High latitude rule", "Fallback calculation during summer nights at high latitudes.", 170.0);
                self.draw_button(state, RectF::new(r2.right() - 156.0, r2.y + row_h * 0.5 - 14.0, 140.0, 28.0), state.settings.high_latitude_rule.label(), false, ControlAction::CycleHighLat);
                let r3 = RectF::new(c1.x, y + row_h * 3.0, col_w, row_h);
                self.draw_row_labels(state, r3, "pt-hijri", "Hijri date adjustment", "Offset the lunar date by days for local moon sighting.", 130.0);
                self.draw_stepper(state, r3.right() - 16.0, r3.y + row_h * 0.5, &format!("{:+}d", state.settings.hijri_offset_days), ControlAction::StepHijriOffset(-1), ControlAction::StepHijriOffset(1));
                y += c1.h + 22.0;

                self.draw_section_heading(col_x, y, col_w, "Fine-Tuning Offsets");
                y += 26.0;
                let off_rh = 46.0;
                let c2 = RectF::new(col_x, y, col_w, off_rh * 6.0);
                self.draw_card_frame(state, c2, 6, off_rh);
                let offs = [
                    state.settings.offsets.fajr,
                    state.settings.offsets.sunrise,
                    state.settings.offsets.dhuhr,
                    state.settings.offsets.asr,
                    state.settings.offsets.maghrib,
                    state.settings.offsets.isha,
                ];
                for i in 0..6 {
                    let ry = y + i as f32 * off_rh;
                    self.draw_text(PRAYER_NAMES[i], RectF::new(c2.x + 16.0, ry, 140.0, off_rh), &self.fmt_body, rgba(242, 242, 244, 1.0));
                    let time_str = format_minutes(schedule.minutes[i], state.settings.clock_format);
                    self.draw_text(&time_str, RectF::new(c2.right() - 216.0, ry, 76.0, off_rh), &self.fmt_body_right, rgba(160, 160, 168, 1.0));
                    self.draw_stepper(state, c2.right() - 16.0, ry + off_rh * 0.5, &format!("{:+}m", offs[i]), ControlAction::StepPrayerOffset(i, -1), ControlAction::StepPrayerOffset(i, 1));
                }
                y += c2.h + 14.0;
                self.draw_button(state, RectF::new(col_x, y, 120.0, 28.0), "Clear offsets", false, ControlAction::ClearOffsets);
                y += 50.0;
            }
            PageId::Appearance => {
                self.draw_section_heading(col_x, y, col_w, "Theme & Material");
                y += 26.0;
                let c1 = RectF::new(col_x, y, col_w, row_h * 3.0);
                self.draw_card_frame(state, c1, 3, row_h);
                let r0 = RectF::new(c1.x, y, col_w, row_h);
                self.draw_row_labels(state, r0, "app-accent", "Accent color", "Active sidebar highlight, toggles, sliders, and widget countdown.", 220.0);
                for (i, sw) in ACCENT_SWATCHES.iter().enumerate() {
                    let sx = r0.right() - 16.0 - (ACCENT_SWATCHES.len() - i) as f32 * 26.0 + 4.0;
                    let cy = r0.y + row_h * 0.5;
                    let active = state.settings.accent_rgb == *sw;
                    self.brush.SetColor(&rgba(sw[0], sw[1], sw[2], 1.0));
                    self.rt.FillEllipse(&D2D1_ELLIPSE { point: D2D_POINT_2F { x: sx + 9.0, y: cy }, radiusX: 9.0, radiusY: 9.0 }, &self.brush);
                    if active {
                        self.brush.SetColor(&rgba(255, 255, 255, 1.0));
                        self.rt.DrawEllipse(&D2D1_ELLIPSE { point: D2D_POINT_2F { x: sx + 9.0, y: cy }, radiusX: 11.5, radiusY: 11.5 }, &self.brush, 1.5, None);
                    }
                    state.hits.push(HitRegion { rect: RectF::new(sx - 2.0, cy - 11.0, 22.0, 22.0), action: ControlAction::SetAccent(i), cursor_ibeam: false });
                }
                let r1 = RectF::new(c1.x, y + row_h, col_w, row_h);
                self.draw_row_labels(state, r1, "app-mat", "Window material", "DWM backdrop treatment for the settings window.", 210.0);
                self.draw_segmented(state, r1.right() - 16.0, r1.y + row_h * 0.5, &[
                    ("Mica", state.settings.backdrop_material == BackdropMaterial::Mica, ControlAction::SetBackdrop(0)),
                    ("Acrylic", state.settings.backdrop_material == BackdropMaterial::Acrylic, ControlAction::SetBackdrop(1)),
                    ("Solid", state.settings.backdrop_material == BackdropMaterial::Solid, ControlAction::SetBackdrop(2)),
                ]);
                let r2 = RectF::new(c1.x, y + row_h * 2.0, col_w, row_h);
                self.draw_row_labels(state, r2, "app-corner", "Corner radius", "Adjust roundness on cards, controls, and nav highlights.", 230.0);
                self.draw_segmented(state, r2.right() - 16.0, r2.y + row_h * 0.5, &[
                    ("Rounded", state.settings.corner_style == CornerStyle::Rounded, ControlAction::SetCorners(0)),
                    ("Compact", state.settings.corner_style == CornerStyle::Compact, ControlAction::SetCorners(1)),
                    ("Sharp", state.settings.corner_style == CornerStyle::Sharp, ControlAction::SetCorners(2)),
                ]);
                y += c1.h + 22.0;

                self.draw_section_heading(col_x, y, col_w, "Layout & Typography");
                y += 26.0;
                let c2 = RectF::new(col_x, y, col_w, row_h * 2.0);
                self.draw_card_frame(state, c2, 2, row_h);
                let l0 = RectF::new(c2.x, y, col_w, row_h);
                self.draw_row_labels(state, l0, "app-density", "Interface density", "Adjust vertical row padding across settings cards.", 200.0);
                self.draw_segmented(state, l0.right() - 16.0, l0.y + row_h * 0.5, &[
                    ("Comfortable", state.settings.density == DensityMode::Comfortable, ControlAction::SetDensity(false)),
                    ("Compact", state.settings.density == DensityMode::Compact, ControlAction::SetDensity(true)),
                ]);
                let l1 = RectF::new(c2.x, y + row_h, col_w, row_h);
                self.draw_row_labels(state, l1, "app-scale", "Settings text scale", "Scale settings pane layout preferences for high-DPI monitors.", 220.0);
                self.draw_slider(state, l1.right() - 210.0, l1.y + row_h * 0.5, 140.0, state.settings.ui_scale, 90, 120, "%", ControlAction::DragUiScale);
                y += c2.h + 22.0;

                self.draw_section_heading(col_x, y, col_w, "Prayer Widget");
                y += 26.0;
                let c3 = RectF::new(col_x, y, col_w, row_h * 4.0);
                self.draw_card_frame(state, c3, 4, row_h);
                let w0 = RectF::new(c3.x, y, col_w, row_h);
                self.draw_row_labels(state, w0, "app-opacity", "Widget opacity", "Adjust translucency of the floating desktop prayer widget.", 220.0);
                self.draw_slider(state, w0.right() - 210.0, w0.y + row_h * 0.5, 140.0, state.settings.widget_opacity, 45, 100, "%", ControlAction::DragWidgetOpacity);
                let w1 = RectF::new(c3.x, y + row_h, col_w, row_h);
                self.draw_row_labels(state, w1, "app-wscale", "Widget text scale", "Resize prayer widget typography independently.", 220.0);
                self.draw_slider(state, w1.right() - 210.0, w1.y + row_h * 0.5, 140.0, state.settings.widget_text_scale, 85, 120, "%", ControlAction::DragWidgetTextScale);
                self.draw_toggle_row(state, c3.x, y + row_h * 2.0, col_w, row_h, "app-arabic", "Show Arabic prayer names", "Display Arabic script beside English prayer names on the widget.", state.settings.show_arabic_names, ControlAction::ToggleArabicNames);
                self.draw_toggle_row(state, c3.x, y + row_h * 3.0, col_w, row_h, "app-sunrise", "Show Sunrise row on widget", "Include Sunrise / Shuruq between Fajr and Dhuhr.", state.settings.show_sunrise_on_widget, ControlAction::ToggleShowSunrise);
                y += c3.h + 36.0;
            }
            PageId::Location => {
                self.draw_section_heading(col_x, y, col_w, "Active Location");
                y += 26.0;
                let c1 = RectF::new(col_x, y, col_w, row_h * 2.0);
                self.draw_card_frame(state, c1, 2, row_h);
                let r0 = RectF::new(c1.x, y, col_w, row_h);
                self.draw_row_labels(state, r0, "loc-city", "City preset", &format!("{}, {} — click to cycle preset city.", state.settings.city_name, state.settings.country_name), 180.0);
                self.draw_button(state, RectF::new(r0.right() - 166.0, r0.y + row_h * 0.5 - 14.0, 150.0, 28.0), CITY_PRESETS[state.settings.city_index % CITY_PRESETS.len()].city, false, ControlAction::CycleCity);
                self.draw_toggle_row(state, c1.x, y + row_h, col_w, row_h, "loc-auto", "Automatic location detection", "Update coordinates automatically using Windows Location Services.", state.settings.auto_detect_location, ControlAction::ToggleAutoDetect);
                y += c1.h + 22.0;

                self.draw_section_heading(col_x, y, col_w, "Coordinates");
                y += 26.0;
                let c2 = RectF::new(col_x, y, col_w, row_h * 4.0);
                self.draw_card_frame(state, c2, 4, row_h);
                let l0 = RectF::new(c2.x, y, col_w, row_h);
                self.draw_row_labels(state, l0, "loc-lat", "Latitude", "Decimal degrees from -90 (S) to +90 (N).", 130.0);
                self.draw_stepper(state, l0.right() - 16.0, l0.y + row_h * 0.5, &format!("{:.1}\u{00B0}", state.settings.latitude), ControlAction::StepLatitude(-1), ControlAction::StepLatitude(1));
                let l1 = RectF::new(c2.x, y + row_h, col_w, row_h);
                self.draw_row_labels(state, l1, "loc-lon", "Longitude", "Decimal degrees from -180 (W) to +180 (E).", 130.0);
                self.draw_stepper(state, l1.right() - 16.0, l1.y + row_h * 0.5, &format!("{:.1}\u{00B0}", state.settings.longitude), ControlAction::StepLongitude(-1), ControlAction::StepLongitude(1));
                let l2 = RectF::new(c2.x, y + row_h * 2.0, col_w, row_h);
                self.draw_row_labels(state, l2, "loc-elev", "Elevation", "Meters above sea level for horizon dip adjustment.", 130.0);
                self.draw_stepper(state, l2.right() - 16.0, l2.y + row_h * 0.5, &format!("{}m", state.settings.elevation_meters), ControlAction::StepElevation(-1), ControlAction::StepElevation(1));
                let l3 = RectF::new(c2.x, y + row_h * 3.0, col_w, row_h);
                self.draw_row_labels(state, l3, "loc-tz", "UTC timezone offset", "Fixed hour offset from Coordinated Universal Time.", 130.0);
                self.draw_stepper(state, l3.right() - 16.0, l3.y + row_h * 0.5, &format!("UTC{:+}", state.settings.timezone_offset_hours), ControlAction::StepTimezone(-1), ControlAction::StepTimezone(1));
                y += c2.h + 22.0;

                self.draw_section_heading(col_x, y, col_w, "Qibla Direction");
                y += 26.0;
                let qc = RectF::new(col_x, y, col_w, 92.0);
                self.draw_card_frame(state, qc, 1, 92.0);
                let qibla = calculate_qibla_bearing(state.settings.latitude, state.settings.longitude);
                self.draw_text("Direction to Makkah", RectF::new(qc.x + 16.0, qc.y + 18.0, 260.0, 20.0), &self.fmt_body, rgba(242, 242, 244, 1.0));
                self.draw_text(
                    &format!("{:.1}\u{00B0} {} clockwise from true north", qibla, bearing_to_cardinal(qibla)),
                    RectF::new(qc.x + 16.0, qc.y + 44.0, 320.0, 24.0),
                    &self.fmt_widget_hero,
                    rgba(ar, ag, ab, 1.0),
                );
                let cx = qc.right() - 52.0;
                let cy = qc.y + 46.0;
                self.brush.SetColor(&rgba(28, 28, 30, 1.0));
                self.rt.FillEllipse(&D2D1_ELLIPSE { point: D2D_POINT_2F { x: cx, y: cy }, radiusX: 30.0, radiusY: 30.0 }, &self.brush);
                self.brush.SetColor(&rgba(255, 255, 255, 0.14));
                self.rt.DrawEllipse(&D2D1_ELLIPSE { point: D2D_POINT_2F { x: cx, y: cy }, radiusX: 30.0, radiusY: 30.0 }, &self.brush, 1.0, None);
                let rad = (qibla - 90.0).to_radians() as f32;
                let nx = cx + rad.cos() * 22.0;
                let ny = cy + rad.sin() * 22.0;
                self.draw_line(cx, cy, nx, ny, 2.5, rgba(ar, ag, ab, 1.0));
                self.brush.SetColor(&rgba(244, 244, 246, 1.0));
                self.rt.FillEllipse(&D2D1_ELLIPSE { point: D2D_POINT_2F { x: cx, y: cy }, radiusX: 3.0, radiusY: 3.0 }, &self.brush);
                y += qc.h + 36.0;
            }
            PageId::DesktopMode => {
                self.draw_section_heading(col_x, y, col_w, "Placement");
                y += 26.0;
                let c1 = RectF::new(col_x, y, col_w, row_h * 5.0);
                self.draw_card_frame(state, c1, 5, row_h);
                self.draw_toggle_row(state, c1.x, y, col_w, row_h, "dm-prev", "Show desktop widget", "Display the floating SalahDesk prayer widget on your desktop.", state.settings.show_widget_preview, ControlAction::ToggleWidgetPreview);
                let r1 = RectF::new(c1.x, y + row_h, col_w, row_h);
                self.draw_row_labels(state, r1, "dm-mode", "Display mode", "Choose how the widget integrates with the desktop.", 290.0);
                self.draw_segmented(state, r1.right() - 16.0, r1.y + row_h * 0.5, &[
                    ("Floating", state.settings.display_mode == DisplayMode::Floating, ControlAction::SetDisplayMode(0)),
                    ("Pinned", state.settings.display_mode == DisplayMode::Pinned, ControlAction::SetDisplayMode(1)),
                    ("Ticker", state.settings.display_mode == DisplayMode::Ticker, ControlAction::SetDisplayMode(2)),
                    ("Tray", state.settings.display_mode == DisplayMode::TrayOnly, ControlAction::SetDisplayMode(3)),
                ]);
                let r2 = RectF::new(c1.x, y + row_h * 2.0, col_w, row_h);
                self.draw_row_labels(state, r2, "dm-corner", "Screen anchor corner", "Default corner where the prayer widget rests.", 160.0);
                self.draw_button(state, RectF::new(r2.right() - 144.0, r2.y + row_h * 0.5 - 14.0, 128.0, 28.0), state.settings.screen_corner.label(), false, ControlAction::CycleScreenCorner);
                let r3 = RectF::new(c1.x, y + row_h * 3.0, col_w, row_h);
                self.draw_row_labels(state, r3, "dm-mon", "Target monitor", "Display that hosts the desktop prayer widget.", 180.0);
                self.draw_button(state, RectF::new(r3.right() - 164.0, r3.y + row_h * 0.5 - 14.0, 148.0, 28.0), state.settings.target_monitor.label(), false, ControlAction::CycleTargetMonitor);
                let r4 = RectF::new(c1.x, y + row_h * 4.0, col_w, row_h);
                self.draw_row_labels(state, r4, "dm-margin", "Edge margin offset", "Distance between widget frame and screen edge.", 220.0);
                self.draw_slider(state, r4.right() - 210.0, r4.y + row_h * 0.5, 140.0, state.settings.edge_margin_px, 8, 64, "px", ControlAction::DragEdgeMargin);
                y += c1.h + 22.0;

                self.draw_section_heading(col_x, y, col_w, "Window Behavior");
                y += 26.0;
                let c2 = RectF::new(col_x, y, col_w, row_h * 4.0);
                self.draw_card_frame(state, c2, 4, row_h);
                self.draw_toggle_row(state, c2.x, y, col_w, row_h, "dm-top", "Always on top", "Keep the floating widget above standard application windows.", state.settings.always_on_top, ControlAction::ToggleAlwaysOnTop);
                self.draw_toggle_row(state, c2.x, y + row_h, col_w, row_h, "dm-click", "Click-through mode", "Pass mouse clicks through the widget to windows beneath.", state.settings.click_through, ControlAction::ToggleClickThrough);
                self.draw_toggle_row(state, c2.x, y + row_h * 2.0, col_w, row_h, "dm-snap", "Snap to screen edges", "Magnetically dock the widget near monitor borders.", state.settings.snap_to_edges, ControlAction::ToggleSnapToEdges);
                self.draw_toggle_row(state, c2.x, y + row_h * 3.0, col_w, row_h, "dm-lock", "Lock widget position", "Prevent accidental dragging while working nearby.", state.settings.lock_position, ControlAction::ToggleLockPosition);
                y += c2.h + 36.0;
            }
            PageId::Notifications => {
                self.draw_section_heading(col_x, y, col_w, "Alerts & Sound");
                y += 26.0;
                let c1 = RectF::new(col_x, y, col_w, row_h * 6.0);
                self.draw_card_frame(state, c1, 6, row_h);
                self.draw_toggle_row(state, c1.x, y, col_w, row_h, "not-enabled", "Enable prayer reminders", "Show desktop toast notifications when prayer times arrive.", state.settings.notifications_enabled, ControlAction::ToggleNotifications);
                let r1 = RectF::new(c1.x, y + row_h, col_w, row_h);
                self.draw_row_labels(state, r1, "not-lead", "Reminder lead time", "Advance notice sent before the scheduled prayer time.", 280.0);
                self.draw_segmented(state, r1.right() - 16.0, r1.y + row_h * 0.5, &[
                    ("0m", state.settings.lead_time_minutes == 0, ControlAction::SetLeadTime(0)),
                    ("5m", state.settings.lead_time_minutes == 5, ControlAction::SetLeadTime(5)),
                    ("10m", state.settings.lead_time_minutes == 10, ControlAction::SetLeadTime(10)),
                    ("15m", state.settings.lead_time_minutes == 15, ControlAction::SetLeadTime(15)),
                    ("30m", state.settings.lead_time_minutes == 30, ControlAction::SetLeadTime(30)),
                ]);
                let r2 = RectF::new(c1.x, y + row_h * 2.0, col_w, row_h);
                self.draw_row_labels(state, r2, "not-dur", "Banner duration", "Seconds before the notification banner auto-dismisses.", 220.0);
                self.draw_slider(state, r2.right() - 210.0, r2.y + row_h * 0.5, 140.0, state.settings.toast_duration_seconds, 3, 20, "s", ControlAction::DragToastDuration);
                self.draw_toggle_row(state, c1.x, y + row_h * 3.0, col_w, row_h, "not-adhan", "Play adhan audio chime", "Play gentle audio alert alongside prayer notifications.", state.settings.play_adhan_audio, ControlAction::TogglePlayAdhan);
                let r4 = RectF::new(c1.x, y + row_h * 4.0, col_w, row_h);
                self.draw_row_labels(state, r4, "not-vol", "Audio volume", "Independent volume for SalahDesk reminder audio.", 220.0);
                self.draw_slider(state, r4.right() - 210.0, r4.y + row_h * 0.5, 140.0, state.settings.adhan_volume, 10, 100, "%", ControlAction::DragAdhanVolume);
                self.draw_toggle_row(state, c1.x, y + row_h * 5.0, col_w, row_h, "not-quiet", "Quiet hours", "Silence audio alerts during overnight Do Not Disturb hours.", state.settings.quiet_hours_enabled, ControlAction::ToggleQuietHours);
                y += c1.h + 22.0;

                self.draw_section_heading(col_x, y, col_w, "Prayer Alerts");
                y += 26.0;
                let alert_rh = 44.0;
                let c2 = RectF::new(col_x, y, col_w, alert_rh * 6.0);
                self.draw_card_frame(state, c2, 6, alert_rh);
                let flags = [
                    state.settings.alerts.fajr,
                    state.settings.alerts.sunrise,
                    state.settings.alerts.dhuhr,
                    state.settings.alerts.asr,
                    state.settings.alerts.maghrib,
                    state.settings.alerts.isha,
                ];
                for i in 0..6 {
                    let ry = y + i as f32 * alert_rh;
                    self.draw_text(PRAYER_NAMES[i], RectF::new(c2.x + 16.0, ry, 200.0, alert_rh), &self.fmt_body, rgba(242, 242, 244, 1.0));
                    self.draw_toggle(state, RectF::new(c2.right() - 54.0, ry + alert_rh * 0.5 - 10.0, 38.0, 20.0), flags[i], ControlAction::TogglePrayerAlert(i));
                }
                y += c2.h + 36.0;
            }
            PageId::Advanced => {
                self.draw_section_heading(col_x, y, col_w, "Rendering & Integration");
                y += 26.0;
                let c1 = RectF::new(col_x, y, col_w, row_h * 3.0);
                self.draw_card_frame(state, c1, 3, row_h);
                self.draw_toggle_row(state, c1.x, y, col_w, row_h, "adv-hw", "Hardware acceleration", "Prefer GPU-accelerated Direct2D rendering and crisp DirectWrite text.", state.settings.hardware_acceleration, ControlAction::ToggleHwAccel);
                self.draw_toggle_row(state, c1.x, y + row_h, col_w, row_h, "adv-dwm", "DWM rounded window frame", "Use native Windows 11 rounded corners via DwmSetWindowAttribute.", state.settings.dwm_rounded_corners, ControlAction::ToggleDwmCorners);
                let r2 = RectF::new(c1.x, y + row_h * 2.0, col_w, row_h);
                self.draw_row_labels(state, r2, "adv-ref", "Schedule refresh interval", "Synchronization interval for background prayer countdowns.", 220.0);
                self.draw_slider(state, r2.right() - 210.0, r2.y + row_h * 0.5, 140.0, state.settings.refresh_interval_seconds, 10, 120, "s", ControlAction::DragRefreshInterval);
                y += c1.h + 22.0;

                self.draw_section_heading(col_x, y, col_w, "Storage & Data");
                y += 26.0;
                let c2 = RectF::new(col_x, y, col_w, row_h * 4.0);
                self.draw_card_frame(state, c2, 4, row_h);
                self.draw_toggle_row(state, c2.x, y, col_w, row_h, "adv-port", "Portable configuration mode", "Save salahdesk-settings.json beside the executable.", state.settings.portable_config_mode, ControlAction::TogglePortableConfig);
                self.draw_toggle_row(state, c2.x, y + row_h, col_w, row_h, "adv-wake", "Prevent sleep before adhan", "Briefly keep system awake ahead of an enabled prayer alert.", state.settings.keep_awake_for_adhan, ControlAction::ToggleKeepAwake);
                self.draw_toggle_row(state, c2.x, y + row_h * 2.0, col_w, row_h, "adv-log", "Write diagnostic logs", "Log schedule recalculations locally for troubleshooting.", state.settings.diagnostic_logging, ControlAction::ToggleLogging);
                let r3 = RectF::new(c2.x, y + row_h * 3.0, col_w, row_h);
                self.draw_row_labels(state, r3, "adv-reset", "Restore factory defaults", "Reset all saved settings back to initial defaults.", 150.0);
                self.draw_button(state, RectF::new(r3.right() - 140.0, r3.y + row_h * 0.5 - 14.0, 124.0, 28.0), "Restore defaults", true, ControlAction::ResetDefaults);
                y += c2.h + 36.0;
            }
        }

        let content_total_h = y + state.scroll_y - TITLEBAR_H;
        state.max_scroll_y = (content_total_h - content_area.h).max(0.0);
        if state.scroll_y > state.max_scroll_y {
            state.scroll_y = state.max_scroll_y;
        }

        self.rt.PopAxisAlignedClip();

        // 4. Transient toast notification
        if let Some((msg, _)) = &state.toast {
            let tw = (msg.len() as f32 * 6.8 + 36.0).clamp(180.0, 420.0);
            let tr = RectF::new((width - tw) * 0.5, height - 52.0, tw, 32.0);
            self.fill_round(tr, state.settings.control_radius(), rgba(44, 44, 50, 0.96));
            self.stroke_round(tr, state.settings.control_radius(), 1.0, rgba(255, 255, 255, 0.14));
            self.draw_text(msg, tr, &self.fmt_small_center, rgba(246, 246, 248, 1.0));
        }

        self.rt.EndDraw(None, None)
    }

    pub unsafe fn render_widget_window(&self, settings: &Settings, width: f32, height: f32) -> Result<()> {
        let st = GetLocalTime();
        let schedule = calculate_schedule(
            settings,
            st.wYear as i32,
            st.wMonth as i32,
            st.wDay as i32,
            st.wHour as i32,
            st.wMinute as i32,
            st.wSecond as i32,
        );

        let [ar, ag, ab] = settings.accent_rgb;
        let is_ticker = settings.display_mode == DisplayMode::Ticker;

        self.rt.BeginDraw();
        let bg = if settings.display_mode == DisplayMode::Pinned {
            rgba(22, 24, 28, 1.0)
        } else {
            rgba(24, 28, 35, 1.0)
        };
        self.rt.Clear(Some(&bg));

        let border_r = settings.card_radius();
        let wr = RectF::new(0.5, 0.5, (width - 1.0).max(1.0), (height - 1.0).max(1.0));
        self.stroke_round(wr, border_r, 1.0, rgba(255, 255, 255, 0.10));

        let next_name = PRAYER_NAMES[schedule.next_index];
        let next_time = format_minutes(schedule.minutes[schedule.next_index], settings.clock_format);
        let cd = format_countdown(schedule.countdown_seconds, settings.show_seconds);

        if is_ticker {
            self.brush.SetColor(&rgba(ar, ag, ab, 1.0));
            self.rt.FillEllipse(
                &D2D1_ELLIPSE {
                    point: D2D_POINT_2F { x: 18.0, y: height * 0.5 },
                    radiusX: 4.0,
                    radiusY: 4.0,
                },
                &self.brush,
            );
            self.draw_text(
                next_name,
                RectF::new(30.0, 0.0, 100.0, height),
                &self.fmt_body,
                rgba(255, 255, 255, 1.0),
            );
            self.draw_text(
                &next_time,
                RectF::new(104.0, 0.0, 96.0, height),
                &self.fmt_body,
                rgba(ar, ag, ab, 1.0),
            );
            self.draw_text(
                &format!("in {}", cd),
                RectF::new(width - 108.0, 0.0, 94.0, height),
                &self.fmt_small_right,
                rgba(182, 188, 200, 1.0),
            );
            return self.rt.EndDraw(None, None);
        }

        // Header: city + subtle right-click hint
        self.draw_text(
            &settings.city_name,
            RectF::new(16.0, 10.0, width - 86.0, 20.0),
            &self.fmt_small,
            rgba(176, 182, 194, 1.0),
        );
        self.draw_text(
            "\u{22EE}",
            RectF::new(width - 34.0, 8.0, 22.0, 22.0),
            &self.fmt_body_center,
            rgba(128, 134, 146, 0.9),
        );
        self.draw_line(1.0, 36.0, width - 1.0, 36.0, 1.0, rgba(255, 255, 255, 0.07));

        // Next prayer hero
        self.draw_text(
            "Next prayer",
            RectF::new(16.0, 44.0, 120.0, 16.0),
            &self.fmt_small,
            rgba(148, 155, 168, 1.0),
        );
        self.draw_text(
            next_name,
            RectF::new(16.0, 60.0, 140.0, 26.0),
            &self.fmt_widget_hero,
            rgba(255, 255, 255, 1.0),
        );
        self.draw_text(
            &cd,
            RectF::new(width - 112.0, 64.0, 96.0, 20.0),
            &self.fmt_body_right,
            rgba(ar, ag, ab, 1.0),
        );

        // Progress bar
        let bar = RectF::new(16.0, 95.0, (width - 32.0).max(1.0), 3.0);
        self.fill_round(bar, 1.5, rgba(255, 255, 255, 0.10));
        self.fill_round(
            RectF::new(bar.x, bar.y, bar.w * schedule.progress, 3.0),
            1.5,
            rgba(ar, ag, ab, 1.0),
        );

        // Prayer schedule rows
        let rows_count = if settings.show_sunrise_on_widget { 6.0 } else { 5.0 };
        let avail_h = (height - 116.0).max(rows_count * 24.0);
        let row_h = (avail_h / rows_count).clamp(24.0, 32.0);
        let mut ry = 108.0;
        for i in 0..6 {
            if i == 1 && !settings.show_sunrise_on_widget {
                continue;
            }
            let is_next = i == schedule.next_index;
            if is_next {
                self.fill_round(
                    RectF::new(8.0, ry, width - 16.0, row_h - 2.0),
                    6.0,
                    rgba(ar, ag, ab, 0.22),
                );
            }
            let label = if settings.show_arabic_names {
                format!("{}  {}", PRAYER_NAMES[i], PRAYER_ARABIC[i])
            } else {
                PRAYER_NAMES[i].to_string()
            };
            self.draw_text(
                &label,
                RectF::new(16.0, ry, width - 102.0, row_h - 2.0),
                &self.fmt_small,
                if is_next {
                    rgba(255, 255, 255, 1.0)
                } else {
                    rgba(206, 210, 218, 1.0)
                },
            );
            let tstr = format_minutes(schedule.minutes[i], settings.clock_format);
            self.draw_text(
                &tstr,
                RectF::new(width - 90.0, ry, 74.0, row_h - 2.0),
                &self.fmt_small_right,
                if is_next {
                    rgba(255, 255, 255, 1.0)
                } else {
                    rgba(160, 166, 178, 1.0)
                },
            );
            ry += row_h;
        }

        self.rt.EndDraw(None, None)
    }

    unsafe fn draw_toggle_row(
        &self,
        state: &mut AppState,
        x: f32,
        y: f32,
        w: f32,
        h: f32,
        id: &'static str,
        title: &str,
        desc: &str,
        checked: bool,
        action: ControlAction,
    ) {
        let rr = RectF::new(x, y, w, h);
        self.draw_row_labels(state, rr, id, title, desc, 64.0);
        self.draw_toggle(
            state,
            RectF::new(rr.right() - 54.0, rr.y + h * 0.5 - 10.0, 38.0, 20.0),
            checked,
            action,
        );
    }
}
