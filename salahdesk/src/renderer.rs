use crate::glass::{build_liquid_glass_bitmap, build_scene_key, GlassSceneKey};
use crate::prayer::{
    calculate_schedule, format_countdown, format_minutes, Schedule, PRAYER_ARABIC, PRAYER_NAMES,
};
use crate::settings::{
    hsv_to_rgb, parse_hex_rgb, rgb_to_hex, rgb_to_hsv, AsrMethod, BackdropMaterial, ClockFormat,
    DensityMode, FontWeightOpt, GlassBlurPreset, PageId, Settings, SoundPreset, SurfaceStyle,
    WidgetLayout, ACCENT_SWATCHES, BG_SWATCHES, BORDER_SWATCHES, CITY_PRESETS, FONT_FAMILIES,
    LANGUAGES,
};
use crate::ui::{ControlAction, HitRegion, RectF, TextFieldId, SEARCH_INDEX};
use windows::core::{w, Interface, Result, PCWSTR};
use windows::Win32::Foundation::HWND;
use windows::Win32::Graphics::Direct2D::Common::{
    D2D1_ALPHA_MODE_PREMULTIPLIED, D2D1_COLOR_F, D2D1_FIGURE_BEGIN_FILLED,
    D2D1_FIGURE_BEGIN_HOLLOW, D2D1_FIGURE_END_CLOSED, D2D1_FIGURE_END_OPEN, D2D1_GRADIENT_STOP,
    D2D1_PIXEL_FORMAT, D2D_POINT_2F, D2D_RECT_F, D2D_SIZE_F, D2D_SIZE_U,
};
use windows::Win32::Graphics::Direct2D::{
    D2D1CreateFactory, ID2D1Bitmap, ID2D1Brush, ID2D1Factory, ID2D1HwndRenderTarget,
    ID2D1SolidColorBrush, D2D1_ANTIALIAS_MODE_PER_PRIMITIVE, D2D1_ARC_SEGMENT,
    D2D1_ARC_SIZE_LARGE, D2D1_ARC_SIZE_SMALL, D2D1_BITMAP_INTERPOLATION_MODE_LINEAR,
    D2D1_BITMAP_PROPERTIES, D2D1_DRAW_TEXT_OPTIONS_CLIP, D2D1_ELLIPSE, D2D1_EXTEND_MODE_CLAMP,
    D2D1_FACTORY_TYPE_SINGLE_THREADED, D2D1_GAMMA_2_2, D2D1_HWND_RENDER_TARGET_PROPERTIES,
    D2D1_LINEAR_GRADIENT_BRUSH_PROPERTIES, D2D1_PRESENT_OPTIONS_NONE,
    D2D1_RENDER_TARGET_PROPERTIES, D2D1_ROUNDED_RECT, D2D1_SWEEP_DIRECTION_CLOCKWISE,
    D2D1_SWEEP_DIRECTION_COUNTER_CLOCKWISE,
};
use windows::Win32::Graphics::Dxgi::Common::DXGI_FORMAT_B8G8R8A8_UNORM;
use windows::Win32::Graphics::DirectWrite::{
    DWriteCreateFactory, IDWriteFactory, IDWriteTextFormat, IDWriteTextLayout1,
    DWRITE_FACTORY_TYPE_SHARED, DWRITE_FONT_STRETCH_NORMAL, DWRITE_FONT_STYLE_NORMAL,
    DWRITE_FONT_WEIGHT, DWRITE_FONT_WEIGHT_BOLD, DWRITE_FONT_WEIGHT_LIGHT,
    DWRITE_FONT_WEIGHT_MEDIUM, DWRITE_FONT_WEIGHT_NORMAL, DWRITE_FONT_WEIGHT_SEMI_BOLD,
    DWRITE_MEASURING_MODE_NATURAL, DWRITE_PARAGRAPH_ALIGNMENT_CENTER,
    DWRITE_PARAGRAPH_ALIGNMENT_NEAR, DWRITE_TEXT_ALIGNMENT, DWRITE_TEXT_ALIGNMENT_CENTER,
    DWRITE_TEXT_ALIGNMENT_LEADING, DWRITE_TEXT_ALIGNMENT_TRAILING, DWRITE_TEXT_RANGE,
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

#[inline]
fn to_wide_null(s: &str) -> Vec<u16> {
    s.encode_utf16().chain(std::iter::once(0)).collect()
}

#[inline]
fn font_weight_dw(w: FontWeightOpt) -> DWRITE_FONT_WEIGHT {
    match w {
        FontWeightOpt::Light => DWRITE_FONT_WEIGHT_LIGHT,
        FontWeightOpt::Normal => DWRITE_FONT_WEIGHT_NORMAL,
        FontWeightOpt::Medium => DWRITE_FONT_WEIGHT_MEDIUM,
        FontWeightOpt::SemiBold => DWRITE_FONT_WEIGHT_SEMI_BOLD,
        FontWeightOpt::Bold => DWRITE_FONT_WEIGHT_BOLD,
    }
}

#[inline]
fn font_weight_key(w: FontWeightOpt) -> u8 {
    match w {
        FontWeightOpt::Light => 0,
        FontWeightOpt::Normal => 1,
        FontWeightOpt::Medium => 2,
        FontWeightOpt::SemiBold => 3,
        FontWeightOpt::Bold => 4,
    }
}

pub struct AppState {
    pub settings: Settings,
    pub history: Vec<PageId>,
    pub history_index: usize,
    pub sidebar_open: bool,
    pub search_query: String,
    pub accent_hex: String,
    pub bg_hex: String,
    pub border_hex: String,
    pub focused_field: Option<TextFieldId>,
    pub highlight_id: Option<&'static str>,
    pub scroll_y: f32,
    pub max_scroll_y: f32,
    pub hover_pos: (f32, f32),
    pub dragging_slider: Option<(ControlAction, RectF)>,
    pub toast: Option<(String, u32)>,
    pub hits: Vec<HitRegion>,
    pub maximized: bool,
    pub tz_is_dst: bool,
    pub last_adhan_key: Option<(u16, u16, u16, usize)>,
    pub sound_url: String,
    pub url_downloading: bool,
    pub onboarding_open: bool,
    pub onboarding_step: usize,
}

impl AppState {
    pub fn new(settings: Settings) -> Self {
        let accent_hex = rgb_to_hex(settings.accent_rgb);
        let bg_hex = rgb_to_hex(settings.widget_bg_rgb);
        let border_hex = rgb_to_hex(settings.widget_border_rgb);
        let onboarding_open = !settings.onboarding_completed;
        Self {
            settings,
            history: vec![PageId::General],
            history_index: 0,
            sidebar_open: true,
            search_query: String::new(),
            accent_hex,
            bg_hex,
            border_hex,
            focused_field: None,
            highlight_id: None,
            scroll_y: 0.0,
            max_scroll_y: 0.0,
            hover_pos: (-100.0, -100.0),
            dragging_slider: None,
            toast: None,
            hits: Vec::with_capacity(128),
            maximized: false,
            tz_is_dst: false,
            last_adhan_key: None,
            sound_url: String::new(),
            url_downloading: false,
            onboarding_open,
            onboarding_step: 0,
        }
    }

    pub fn sync_hex_fields(&mut self) {
        self.accent_hex = rgb_to_hex(self.settings.accent_rgb);
        self.bg_hex = rgb_to_hex(self.settings.widget_bg_rgb);
        self.border_hex = rgb_to_hex(self.settings.widget_border_rgb);
    }

    pub fn active_field_mut(&mut self) -> Option<&mut String> {
        match self.focused_field.as_ref()? {
            TextFieldId::Search => Some(&mut self.search_query),
            TextFieldId::AccentHex => Some(&mut self.accent_hex),
            TextFieldId::BgHex => Some(&mut self.bg_hex),
            TextFieldId::BorderHex => Some(&mut self.border_hex),
            TextFieldId::SoundUrl => Some(&mut self.sound_url),
        }
    }

    pub fn try_apply_hex_field(&mut self, field: &TextFieldId) -> bool {
        let raw = match field {
            TextFieldId::AccentHex => self.accent_hex.as_str(),
            TextFieldId::BgHex => self.bg_hex.as_str(),
            TextFieldId::BorderHex => self.border_hex.as_str(),
            TextFieldId::Search | TextFieldId::SoundUrl => return false,
        };
        if let Some(rgb) = parse_hex_rgb(raw) {
            match field {
                TextFieldId::AccentHex => self.settings.accent_rgb = rgb,
                TextFieldId::BgHex => self.settings.widget_bg_rgb = rgb,
                TextFieldId::BorderHex => self.settings.widget_border_rgb = rgb,
                TextFieldId::Search | TextFieldId::SoundUrl => {}
            }
            self.settings.save();
            return true;
        }
        false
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
            ControlAction::DragHueSpectrum => {
                let (_, s, v) = rgb_to_hsv(self.settings.accent_rgb);
                let sat = if s < 0.08 { 0.85 } else { s };
                let val = if v < 0.15 { 0.92 } else { v };
                let rgb = hsv_to_rgb(t * 360.0, sat, val);
                self.settings.accent_rgb = rgb;
                self.accent_hex = rgb_to_hex(rgb);
            }
            ControlAction::DragAccentSat => {
                let (h, _, v) = rgb_to_hsv(self.settings.accent_rgb);
                let val = if v < 0.12 { 0.92 } else { v };
                let rgb = hsv_to_rgb(h, t, val);
                self.settings.accent_rgb = rgb;
                self.accent_hex = rgb_to_hex(rgb);
            }
            ControlAction::DragAccentVal => {
                let (h, s, _) = rgb_to_hsv(self.settings.accent_rgb);
                let rgb = hsv_to_rgb(h, s, (0.15 + t * 0.85).clamp(0.15, 1.0));
                self.settings.accent_rgb = rgb;
                self.accent_hex = rgb_to_hex(rgb);
            }
            ControlAction::DragUiScale => {
                self.settings.ui_scale = (90.0 + t * 30.0).round() as i32;
            }
            ControlAction::DragWidgetOpacity => {
                self.settings.widget_opacity = (20.0 + t * 80.0).round() as i32;
            }
            ControlAction::DragGlassTint => {
                self.settings.glass_tint_opacity = (5.0 + t * 85.0).round() as i32;
            }
            ControlAction::DragGlassRim => {
                self.settings.glass_rim_intensity = (t * 100.0).round() as i32;
            }
            ControlAction::DragBorderThickness => {
                self.settings.widget_border_thickness = (t * 4.0).round() as i32;
            }
            ControlAction::DragWidgetTextScale => {
                self.settings.widget_text_scale = (75.0 + t * 65.0).round() as i32;
            }
            ControlAction::DragLetterSpacing => {
                self.settings.widget_letter_spacing = (-5.0 + t * 35.0).round() as i32;
            }
            ControlAction::DragWidgetPadding => {
                self.settings.widget_padding = (6.0 + t * 22.0).round() as i32;
            }
            ControlAction::DragCornerRadius => {
                self.settings.widget_corner_radius = (t * 24.0).round() as i32;
            }
            ControlAction::DragItemSpacing => {
                self.settings.widget_item_spacing = (t * 14.0).round() as i32;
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
            _ => {}
        }
        self.settings.save();
    }
}

#[derive(PartialEq, Eq, Clone, Copy)]
struct GlassCacheKey {
    w_px: i32,
    h_px: i32,
    rim_pct: i32,
    blur_preset: u8,
    tint_rgb: [u8; 3],
    border_rgb: [u8; 3],
}

struct GlassBrushCache {
    key: GlassCacheKey,
    sheen_brush: ID2D1Brush,
    rim_brush: ID2D1Brush,
}

struct ScheduleCacheKey {
    year: u16,
    month: u16,
    day: u16,
    hour: u16,
    minute: u16,
    sec: u16,
    tz_min: i32,
    method: u8,
    asr: u8,
    high_lat: u8,
    lat_i: i64,
    lon_i: i64,
    elev: i32,
    offsets: [i32; 6],
}

pub struct Renderer {
    d2d_factory: ID2D1Factory,
    dwrite_factory: IDWriteFactory,
    pub rt: ID2D1HwndRenderTarget,
    brush: ID2D1SolidColorBrush,
    glass_cache: Option<GlassBrushCache>,
    glass_bitmap: Option<(GlassSceneKey, ID2D1Bitmap)>,
    glass_dirty: bool,
    cached_schedule: Option<(ScheduleCacheKey, Schedule)>,
    last_widget_sig: Option<u64>,
    text_scratch: std::cell::RefCell<Vec<u16>>,

    // Settings UI formats (fixed clean Segoe UI)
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
    fmt_nav_icon_glyph: IDWriteTextFormat,

    // Dynamic widget formats (rebuilt when font family / weight / scale change)
    widget_fmt_key: (usize, u8, i32),
    fmt_w_city: IDWriteTextFormat,
    fmt_w_hero: IDWriteTextFormat,
    fmt_w_body: IDWriteTextFormat,
    fmt_w_body_right: IDWriteTextFormat,
    fmt_w_body_center: IDWriteTextFormat,
    fmt_w_small: IDWriteTextFormat,
    fmt_w_small_right: IDWriteTextFormat,
    fmt_w_small_center: IDWriteTextFormat,
}

unsafe fn make_text_fmt(
    factory: &IDWriteFactory,
    family: &str,
    size: f32,
    weight: DWRITE_FONT_WEIGHT,
    align: DWRITE_TEXT_ALIGNMENT,
    wrap: bool,
) -> Result<IDWriteTextFormat> {
    let fam_w = to_wide_null(family);
    let fmt = factory.CreateTextFormat(
        PCWSTR(fam_w.as_ptr()),
        None,
        weight,
        DWRITE_FONT_STYLE_NORMAL,
        DWRITE_FONT_STRETCH_NORMAL,
        size.max(6.0),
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
}

impl Renderer {
    pub unsafe fn new(
        hwnd: HWND,
        width_px: u32,
        height_px: u32,
        dpi: f32,
        settings: &Settings,
        transparent_bg: bool,
    ) -> Result<Self> {
        let d2d_factory: ID2D1Factory =
            D2D1CreateFactory(D2D1_FACTORY_TYPE_SINGLE_THREADED, None)?;
        let dwrite_factory: IDWriteFactory = DWriteCreateFactory(DWRITE_FACTORY_TYPE_SHARED)?;

        let mut rt_props = D2D1_RENDER_TARGET_PROPERTIES::default();
        if transparent_bg {
            // Premultiplied BGRA allows DWM backdrop blur behind translucent surfaces
            // while keeping text and icons at crisp 100% alpha.
            rt_props.pixelFormat = D2D1_PIXEL_FORMAT {
                format: DXGI_FORMAT_B8G8R8A8_UNORM,
                alphaMode: D2D1_ALPHA_MODE_PREMULTIPLIED,
            };
        }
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

        let ui_fam = "Segoe UI Variable Text";
        let fmt_desc = make_text_fmt(
            &dwrite_factory,
            ui_fam,
            11.5,
            DWRITE_FONT_WEIGHT_NORMAL,
            DWRITE_TEXT_ALIGNMENT_LEADING,
            true,
        )?;
        fmt_desc.SetParagraphAlignment(DWRITE_PARAGRAPH_ALIGNMENT_NEAR)?;

        let fmt_title = make_text_fmt(&dwrite_factory, ui_fam, 13.0, DWRITE_FONT_WEIGHT_SEMI_BOLD, DWRITE_TEXT_ALIGNMENT_LEADING, false)?;
        let fmt_page_heading = make_text_fmt(&dwrite_factory, ui_fam, 20.0, DWRITE_FONT_WEIGHT_SEMI_BOLD, DWRITE_TEXT_ALIGNMENT_LEADING, false)?;
        let fmt_section = make_text_fmt(&dwrite_factory, ui_fam, 12.5, DWRITE_FONT_WEIGHT_SEMI_BOLD, DWRITE_TEXT_ALIGNMENT_LEADING, false)?;
        let fmt_body = make_text_fmt(&dwrite_factory, ui_fam, 13.0, DWRITE_FONT_WEIGHT_MEDIUM, DWRITE_TEXT_ALIGNMENT_LEADING, false)?;
        let fmt_body_right = make_text_fmt(&dwrite_factory, ui_fam, 12.5, DWRITE_FONT_WEIGHT_NORMAL, DWRITE_TEXT_ALIGNMENT_TRAILING, false)?;
        let fmt_body_center = make_text_fmt(&dwrite_factory, ui_fam, 12.0, DWRITE_FONT_WEIGHT_MEDIUM, DWRITE_TEXT_ALIGNMENT_CENTER, false)?;
        let fmt_small = make_text_fmt(&dwrite_factory, ui_fam, 11.5, DWRITE_FONT_WEIGHT_NORMAL, DWRITE_TEXT_ALIGNMENT_LEADING, false)?;
        let fmt_small_center = make_text_fmt(&dwrite_factory, ui_fam, 11.5, DWRITE_FONT_WEIGHT_MEDIUM, DWRITE_TEXT_ALIGNMENT_CENTER, false)?;
        let fmt_small_right = make_text_fmt(&dwrite_factory, ui_fam, 11.5, DWRITE_FONT_WEIGHT_NORMAL, DWRITE_TEXT_ALIGNMENT_TRAILING, false)?;
        let fmt_widget_hero = make_text_fmt(&dwrite_factory, ui_fam, 18.0, DWRITE_FONT_WEIGHT_SEMI_BOLD, DWRITE_TEXT_ALIGNMENT_LEADING, false)?;
        let fmt_nav_icon_glyph = make_text_fmt(&dwrite_factory, ui_fam, 11.0, DWRITE_FONT_WEIGHT_SEMI_BOLD, DWRITE_TEXT_ALIGNMENT_CENTER, false)?;

        let w_fam = FONT_FAMILIES[settings.font_family_index % FONT_FAMILIES.len()];
        let w_weight = font_weight_dw(settings.widget_font_weight);
        let w_scale = (settings.widget_text_scale as f32 / 100.0).clamp(0.75, 1.40);
        let widget_fmt_key = (
            settings.font_family_index % FONT_FAMILIES.len(),
            font_weight_key(settings.widget_font_weight),
            settings.widget_text_scale,
        );

        let fmt_w_city = make_text_fmt(&dwrite_factory, w_fam, 11.5 * w_scale, w_weight, DWRITE_TEXT_ALIGNMENT_LEADING, false)?;
        let fmt_w_hero = make_text_fmt(&dwrite_factory, w_fam, 18.0 * w_scale, DWRITE_FONT_WEIGHT_SEMI_BOLD, DWRITE_TEXT_ALIGNMENT_LEADING, false)?;
        let fmt_w_body = make_text_fmt(&dwrite_factory, w_fam, 12.5 * w_scale, w_weight, DWRITE_TEXT_ALIGNMENT_LEADING, false)?;
        let fmt_w_body_right = make_text_fmt(&dwrite_factory, w_fam, 12.0 * w_scale, w_weight, DWRITE_TEXT_ALIGNMENT_TRAILING, false)?;
        let fmt_w_body_center = make_text_fmt(&dwrite_factory, w_fam, 11.5 * w_scale, w_weight, DWRITE_TEXT_ALIGNMENT_CENTER, false)?;
        let fmt_w_small = make_text_fmt(&dwrite_factory, w_fam, 11.0 * w_scale, w_weight, DWRITE_TEXT_ALIGNMENT_LEADING, false)?;
        let fmt_w_small_right = make_text_fmt(&dwrite_factory, w_fam, 11.0 * w_scale, w_weight, DWRITE_TEXT_ALIGNMENT_TRAILING, false)?;
        let fmt_w_small_center = make_text_fmt(&dwrite_factory, w_fam, 10.5 * w_scale, w_weight, DWRITE_TEXT_ALIGNMENT_CENTER, false)?;

        Ok(Self {
            d2d_factory,
            dwrite_factory,
            rt,
            brush,
            glass_cache: None,
            glass_bitmap: None,
            glass_dirty: true,
            cached_schedule: None,
            last_widget_sig: None,
            text_scratch: std::cell::RefCell::new(Vec::with_capacity(64)),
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
            fmt_nav_icon_glyph,
            widget_fmt_key,
            fmt_w_city,
            fmt_w_hero,
            fmt_w_body,
            fmt_w_body_right,
            fmt_w_body_center,
            fmt_w_small,
            fmt_w_small_right,
            fmt_w_small_center,
        })
    }

    pub unsafe fn sync_widget_formats(&mut self, settings: &Settings) {
        let key = (
            settings.font_family_index % FONT_FAMILIES.len(),
            font_weight_key(settings.widget_font_weight),
            settings.widget_text_scale,
        );
        if self.widget_fmt_key == key {
            return;
        }
        let w_fam = FONT_FAMILIES[key.0];
        let w_weight = font_weight_dw(settings.widget_font_weight);
        let w_scale = (settings.widget_text_scale as f32 / 100.0).clamp(0.75, 1.40);

        if let (Ok(city), Ok(hero), Ok(body), Ok(body_r), Ok(body_c), Ok(sm), Ok(sm_r), Ok(sm_c)) = (
            make_text_fmt(&self.dwrite_factory, w_fam, 11.5 * w_scale, w_weight, DWRITE_TEXT_ALIGNMENT_LEADING, false),
            make_text_fmt(&self.dwrite_factory, w_fam, 18.0 * w_scale, DWRITE_FONT_WEIGHT_SEMI_BOLD, DWRITE_TEXT_ALIGNMENT_LEADING, false),
            make_text_fmt(&self.dwrite_factory, w_fam, 12.5 * w_scale, w_weight, DWRITE_TEXT_ALIGNMENT_LEADING, false),
            make_text_fmt(&self.dwrite_factory, w_fam, 12.0 * w_scale, w_weight, DWRITE_TEXT_ALIGNMENT_TRAILING, false),
            make_text_fmt(&self.dwrite_factory, w_fam, 11.5 * w_scale, w_weight, DWRITE_TEXT_ALIGNMENT_CENTER, false),
            make_text_fmt(&self.dwrite_factory, w_fam, 11.0 * w_scale, w_weight, DWRITE_TEXT_ALIGNMENT_LEADING, false),
            make_text_fmt(&self.dwrite_factory, w_fam, 11.0 * w_scale, w_weight, DWRITE_TEXT_ALIGNMENT_TRAILING, false),
            make_text_fmt(&self.dwrite_factory, w_fam, 10.5 * w_scale, w_weight, DWRITE_TEXT_ALIGNMENT_CENTER, false),
        ) {
            self.fmt_w_city = city;
            self.fmt_w_hero = hero;
            self.fmt_w_body = body;
            self.fmt_w_body_right = body_r;
            self.fmt_w_body_center = body_c;
            self.fmt_w_small = sm;
            self.fmt_w_small_right = sm_r;
            self.fmt_w_small_center = sm_c;
            self.widget_fmt_key = key;
        }
    }

    pub unsafe fn resize(&mut self, width_px: u32, height_px: u32, dpi: f32) {
        self.rt.SetDpi(dpi, dpi);
        let _ = self.rt.Resize(&D2D_SIZE_U {
            width: width_px.max(1),
            height: height_px.max(1),
        });
        self.glass_dirty = true;
    }

    pub fn invalidate_glass(&mut self) {
        self.glass_dirty = true;
    }

    pub fn release_glass_cache(&mut self) {
        self.glass_bitmap = None;
        self.glass_cache = None;
        self.glass_dirty = true;
    }

    pub unsafe fn ensure_glass_bitmap(
        &mut self,
        hwnd: HWND,
        w_px: u32,
        h_px: u32,
        dpi: f32,
        settings: &Settings,
    ) {
        if settings.surface_style != SurfaceStyle::LiquidGlass {
            self.release_glass_cache();
            return;
        }
        let Some(key) = build_scene_key(hwnd, w_px, h_px, dpi, settings) else {
            return;
        };
        if !self.glass_dirty {
            if let Some((cached_key, _)) = &self.glass_bitmap {
                if cached_key == &key {
                    return;
                }
            }
        }
        self.glass_dirty = false;
        self.glass_bitmap = None;

        if let Some(buf) = build_liquid_glass_bitmap(hwnd, &key) {
            let props = D2D1_BITMAP_PROPERTIES {
                pixelFormat: D2D1_PIXEL_FORMAT {
                    format: DXGI_FORMAT_B8G8R8A8_UNORM,
                    alphaMode: D2D1_ALPHA_MODE_PREMULTIPLIED,
                },
                dpiX: dpi,
                dpiY: dpi,
            };
            let pitch = buf.width * 4;
            if let Ok(bmp) = self.rt.CreateBitmap(
                D2D_SIZE_U {
                    width: buf.width,
                    height: buf.height,
                },
                Some(buf.pixels.as_ptr() as *const std::ffi::c_void),
                pitch,
                &props,
            ) {
                self.glass_bitmap = Some((key, bmp));
            }
        }
    }

    fn get_cached_schedule(&mut self, settings: &Settings, st: &windows::Win32::Foundation::SYSTEMTIME) -> Schedule {
        let key = ScheduleCacheKey {
            year: st.wYear,
            month: st.wMonth,
            day: st.wDay,
            hour: st.wHour,
            minute: st.wMinute,
            sec: if settings.show_seconds { st.wSecond } else { 0 },
            tz_min: settings.timezone_offset_minutes,
            method: settings.calculation_method as u8,
            asr: settings.asr_method as u8,
            high_lat: settings.high_latitude_rule as u8,
            lat_i: (settings.latitude * 10_000.0).round() as i64,
            lon_i: (settings.longitude * 10_000.0).round() as i64,
            elev: settings.elevation_meters,
            offsets: [
                settings.offsets.fajr,
                settings.offsets.sunrise,
                settings.offsets.dhuhr,
                settings.offsets.asr,
                settings.offsets.maghrib,
                settings.offsets.isha,
            ],
        };
        if let Some((ck, sched)) = &self.cached_schedule {
            if ck.year == key.year
                && ck.month == key.month
                && ck.day == key.day
                && ck.hour == key.hour
                && ck.minute == key.minute
                && ck.sec == key.sec
                && ck.tz_min == key.tz_min
                && ck.method == key.method
                && ck.asr == key.asr
                && ck.high_lat == key.high_lat
                && ck.lat_i == key.lat_i
                && ck.lon_i == key.lon_i
                && ck.elev == key.elev
                && ck.offsets == key.offsets
            {
                return sched.clone();
            }
        }
        let sched = calculate_schedule(
            settings,
            st.wYear as i32,
            st.wMonth as i32,
            st.wDay as i32,
            st.wHour as i32,
            st.wMinute as i32,
            if settings.show_seconds { st.wSecond as i32 } else { 0 },
        );
        self.cached_schedule = Some((key, sched.clone()));
        sched
    }

    pub unsafe fn widget_needs_repaint(&self, settings: &Settings) -> bool {
        let st = GetLocalTime();
        let sig = self.compute_sig(settings, &st);
        self.last_widget_sig != Some(sig)
    }

    fn compute_sig(&self, settings: &Settings, st: &windows::Win32::Foundation::SYSTEMTIME) -> u64 {
        use std::hash::{Hash, Hasher};
        let mut h = std::collections::hash_map::DefaultHasher::new();
        st.wYear.hash(&mut h);
        st.wMonth.hash(&mut h);
        st.wDay.hash(&mut h);
        st.wHour.hash(&mut h);
        st.wMinute.hash(&mut h);
        if settings.show_seconds {
            st.wSecond.hash(&mut h);
        }
        settings.timezone_offset_minutes.hash(&mut h);
        settings.accent_rgb.hash(&mut h);
        settings.widget_bg_rgb.hash(&mut h);
        settings.widget_border_rgb.hash(&mut h);
        settings.widget_opacity.hash(&mut h);
        (settings.surface_style as u8).hash(&mut h);
        settings.glass_tint_opacity.hash(&mut h);
        settings.glass_rim_intensity.hash(&mut h);
        (settings.glass_blur_preset as u8).hash(&mut h);
        (settings.widget_layout as u8).hash(&mut h);
        settings.show_countdown.hash(&mut h);
        settings.show_prayer_names.hash(&mut h);
        settings.show_arabic_names.hash(&mut h);
        settings.show_prayer_icons.hash(&mut h);
        settings.show_sunrise_on_widget.hash(&mut h);
        settings.show_city_header.hash(&mut h);
        settings.city_name.hash(&mut h);
        (settings.clock_format as u8).hash(&mut h);
        (settings.calculation_method as u8).hash(&mut h);
        (settings.asr_method as u8).hash(&mut h);
        settings.widget_text_scale.hash(&mut h);
        settings.widget_padding.hash(&mut h);
        settings.widget_corner_radius.hash(&mut h);
        settings.widget_item_spacing.hash(&mut h);
        settings.widget_border_enabled.hash(&mut h);
        settings.widget_border_thickness.hash(&mut h);
        settings.font_family_index.hash(&mut h);
        (settings.widget_font_weight as u8).hash(&mut h);
        settings.widget_letter_spacing.hash(&mut h);
        self.glass_dirty.hash(&mut h);
        h.finish()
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
        if width <= 0.0 {
            return;
        }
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
        let mut wide = self.text_scratch.borrow_mut();
        wide.clear();
        wide.extend(text.encode_utf16());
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

    unsafe fn draw_text_tracked(
        &self,
        text: &str,
        r: RectF,
        fmt: &IDWriteTextFormat,
        color: D2D1_COLOR_F,
        letter_spacing_px: f32,
    ) {
        if letter_spacing_px.abs() < 0.05 || text.is_empty() {
            self.draw_text(text, r, fmt, color);
            return;
        }
        let wide = to_wide(text);
        self.brush.SetColor(&color);
        if let Ok(layout) = self
            .dwrite_factory
            .CreateTextLayout(&wide, fmt, r.w.max(1.0), r.h.max(1.0))
        {
            if let Ok(l1) = layout.cast::<IDWriteTextLayout1>() {
                let _ = l1.SetCharacterSpacing(
                    0.0,
                    letter_spacing_px,
                    0.0,
                    DWRITE_TEXT_RANGE {
                        startPosition: 0,
                        length: wide.len() as u32,
                    },
                );
            }
            self.rt.DrawTextLayout(
                D2D_POINT_2F { x: r.x, y: r.y },
                &layout,
                &self.brush,
                D2D1_DRAW_TEXT_OPTIONS_CLIP,
            );
        } else {
            self.rt.DrawText(
                &wide,
                fmt,
                &to_d2d_rect(r),
                &self.brush,
                D2D1_DRAW_TEXT_OPTIONS_CLIP,
                DWRITE_MEASURING_MODE_NATURAL,
            );
        }
    }

    unsafe fn draw_w_text(
        &self,
        text: &str,
        r: RectF,
        fmt: &IDWriteTextFormat,
        color: D2D1_COLOR_F,
        letter_spacing_px: f32,
        glass_halo: bool,
    ) {
        if glass_halo {
            let hr = RectF::new(r.x, r.y + 1.0, r.w, r.h);
            self.draw_text_tracked(text, hr, fmt, rgba(0, 0, 0, 0.36), letter_spacing_px);
        }
        self.draw_text_tracked(text, r, fmt, color, letter_spacing_px);
    }

    unsafe fn ensure_glass_cache(&mut self, width: f32, height: f32, settings: &Settings) {
        let preset_code = match settings.glass_blur_preset {
            GlassBlurPreset::Subtle => 0u8,
            GlassBlurPreset::Clear => 1u8,
            GlassBlurPreset::Frosted => 2u8,
        };
        let key = GlassCacheKey {
            w_px: width.round() as i32,
            h_px: height.round() as i32,
            rim_pct: settings.glass_rim_intensity.clamp(0, 100),
            blur_preset: preset_code,
            tint_rgb: settings.widget_bg_rgb,
            border_rgb: settings.widget_border_rgb,
        };
        if self.glass_cache.as_ref().map(|c| c.key) == Some(key) {
            return;
        }

        let rim_f = key.rim_pct as f32 / 100.0;
        let frost_boost = match settings.glass_blur_preset {
            GlassBlurPreset::Subtle => -0.02,
            GlassBlurPreset::Clear => 0.0,
            GlassBlurPreset::Frosted => 0.06,
        };
        let sheen_peak = (0.08 + rim_f * 0.22 + frost_boost).clamp(0.04, 0.38);
        let [sr, sg, sb] = key.border_rgb;

        let sheen_stops = [
            D2D1_GRADIENT_STOP {
                position: 0.0,
                color: rgba(255, 255, 255, sheen_peak),
            },
            D2D1_GRADIENT_STOP {
                position: 0.38,
                color: rgba(255, 255, 255, sheen_peak * 0.26),
            },
            D2D1_GRADIENT_STOP {
                position: 0.70,
                color: rgba(255, 255, 255, 0.0),
            },
            D2D1_GRADIENT_STOP {
                position: 1.0,
                color: rgba(255, 255, 255, sheen_peak * 0.16),
            },
        ];
        let rim_stops = [
            D2D1_GRADIENT_STOP {
                position: 0.0,
                color: rgba(255, 255, 255, (0.18 + rim_f * 0.56).clamp(0.0, 0.80)),
            },
            D2D1_GRADIENT_STOP {
                position: 0.44,
                color: rgba(255, 255, 255, (0.04 + rim_f * 0.10).clamp(0.0, 0.18)),
            },
            D2D1_GRADIENT_STOP {
                position: 0.72,
                color: rgba(255, 255, 255, (0.02 + rim_f * 0.07).clamp(0.0, 0.14)),
            },
            D2D1_GRADIENT_STOP {
                position: 1.0,
                color: rgba(sr, sg, sb, (0.12 + rim_f * 0.38).clamp(0.0, 0.58)),
            },
        ];
        let props = D2D1_LINEAR_GRADIENT_BRUSH_PROPERTIES {
            startPoint: D2D_POINT_2F { x: 0.0, y: 0.0 },
            endPoint: D2D_POINT_2F { x: width.max(1.0), y: height.max(1.0) },
        };

        if let (Ok(sc), Ok(rc)) = (
            self.rt.CreateGradientStopCollection(&sheen_stops, D2D1_GAMMA_2_2, D2D1_EXTEND_MODE_CLAMP),
            self.rt.CreateGradientStopCollection(&rim_stops, D2D1_GAMMA_2_2, D2D1_EXTEND_MODE_CLAMP),
        ) {
            if let (Ok(sb_lg), Ok(rb_lg)) = (
                self.rt.CreateLinearGradientBrush(&props, None, &sc),
                self.rt.CreateLinearGradientBrush(&props, None, &rc),
            ) {
                if let (Ok(sheen_brush), Ok(rim_brush)) =
                    (sb_lg.cast::<ID2D1Brush>(), rb_lg.cast::<ID2D1Brush>())
                {
                    self.glass_cache = Some(GlassBrushCache {
                        key,
                        sheen_brush,
                        rim_brush,
                    });
                }
            }
        }
    }

    unsafe fn draw_crescent(&self, cx: f32, cy: f32, rad: f32, color: D2D1_COLOR_F) {
        if let Ok(geo) = self.d2d_factory.CreatePathGeometry() {
            if let Ok(sink) = geo.Open() {
                let start = D2D_POINT_2F { x: cx + rad * 0.32, y: cy - rad * 0.95 };
                let end = D2D_POINT_2F { x: cx + rad * 0.95, y: cy + rad * 0.32 };
                sink.BeginFigure(start, D2D1_FIGURE_BEGIN_FILLED);
                sink.AddArc(&D2D1_ARC_SEGMENT {
                    point: end,
                    size: D2D_SIZE_F { width: rad, height: rad },
                    rotationAngle: 0.0,
                    sweepDirection: D2D1_SWEEP_DIRECTION_COUNTER_CLOCKWISE,
                    arcSize: D2D1_ARC_SIZE_LARGE,
                });
                sink.AddArc(&D2D1_ARC_SEGMENT {
                    point: start,
                    size: D2D_SIZE_F { width: rad * 0.78, height: rad * 0.78 },
                    rotationAngle: 0.0,
                    sweepDirection: D2D1_SWEEP_DIRECTION_CLOCKWISE,
                    arcSize: D2D1_ARC_SIZE_SMALL,
                });
                sink.EndFigure(D2D1_FIGURE_END_CLOSED);
                if sink.Close().is_ok() {
                    self.brush.SetColor(&color);
                    self.rt.FillGeometry(&geo, &self.brush, None);
                }
            }
        }
    }

    unsafe fn draw_upper_semicircle(
        &self,
        cx: f32,
        cy: f32,
        rad: f32,
        filled: bool,
        stroke_w: f32,
        color: D2D1_COLOR_F,
    ) {
        if let Ok(geo) = self.d2d_factory.CreatePathGeometry() {
            if let Ok(sink) = geo.Open() {
                let left = D2D_POINT_2F { x: cx - rad, y: cy };
                let right = D2D_POINT_2F { x: cx + rad, y: cy };
                sink.BeginFigure(
                    left,
                    if filled { D2D1_FIGURE_BEGIN_FILLED } else { D2D1_FIGURE_BEGIN_HOLLOW },
                );
                sink.AddArc(&D2D1_ARC_SEGMENT {
                    point: right,
                    size: D2D_SIZE_F { width: rad, height: rad },
                    rotationAngle: 0.0,
                    sweepDirection: D2D1_SWEEP_DIRECTION_CLOCKWISE,
                    arcSize: D2D1_ARC_SIZE_SMALL,
                });
                sink.EndFigure(if filled { D2D1_FIGURE_END_CLOSED } else { D2D1_FIGURE_END_OPEN });
                if sink.Close().is_ok() {
                    self.brush.SetColor(&color);
                    if filled {
                        self.rt.FillGeometry(&geo, &self.brush, None);
                    } else {
                        self.rt.DrawGeometry(&geo, &self.brush, stroke_w, None);
                    }
                }
            }
        }
    }

    unsafe fn draw_prayer_icon(
        &self,
        prayer_idx: usize,
        cx: f32,
        cy: f32,
        size: f32,
        color: D2D1_COLOR_F,
    ) {
        // Pure vector geometry avoids opaque cutout patches over Blur and Liquid Glass.
        let r = size * 0.34;
        self.brush.SetColor(&color);
        match prayer_idx {
            // Fajr: dawn crescent + horizon line
            0 => {
                self.draw_line(cx - r * 1.4, cy + r * 0.8, cx + r * 1.4, cy + r * 0.8, 1.1, color);
                self.draw_crescent(cx, cy - r * 0.15, r * 0.85, color);
            }
            // Sunrise: filled half-sun rising above horizon
            1 => {
                self.draw_upper_semicircle(cx, cy + r * 0.25, r * 0.82, true, 1.2, color);
                self.draw_line(cx - r * 1.4, cy + r * 0.25, cx + r * 1.4, cy + r * 0.25, 1.2, color);
                self.draw_line(cx, cy - r * 1.25, cx, cy - r * 0.85, 1.1, color);
            }
            // Dhuhr: full radiant sun
            2 => {
                self.rt.DrawEllipse(&D2D1_ELLIPSE { point: D2D_POINT_2F { x: cx, y: cy }, radiusX: r * 0.62, radiusY: r * 0.62 }, &self.brush, 1.25, None);
                for k in 0..8 {
                    let ang = (k as f32) * std::f32::consts::FRAC_PI_4;
                    self.draw_line(
                        cx + ang.cos() * r * 0.98,
                        cy + ang.sin() * r * 0.98,
                        cx + ang.cos() * r * 1.38,
                        cy + ang.sin() * r * 1.38,
                        1.1,
                        color,
                    );
                }
            }
            // Asr: afternoon sun slightly low
            3 => {
                self.rt.FillEllipse(&D2D1_ELLIPSE { point: D2D_POINT_2F { x: cx, y: cy - r * 0.1 }, radiusX: r * 0.72, radiusY: r * 0.72 }, &self.brush);
                self.draw_line(cx - r * 1.35, cy + r * 0.95, cx + r * 1.35, cy + r * 0.95, 1.1, color);
            }
            // Maghrib: sunset half-ring on horizon
            4 => {
                self.draw_upper_semicircle(cx, cy + r * 0.35, r * 0.82, false, 1.2, color);
                self.draw_line(cx - r * 1.4, cy + r * 0.35, cx + r * 1.4, cy + r * 0.35, 1.2, color);
            }
            // Isha: crescent moon
            _ => {
                self.draw_crescent(cx, cy, r * 0.92, color);
            }
        }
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
        val_label: &str,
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

        self.draw_text(
            val_label,
            RectF::new(x + w + 8.0, cy - 10.0, 48.0, 20.0),
            &self.fmt_small_right,
            rgba(238, 238, 242, 1.0),
        );

        state.hits.push(HitRegion {
            rect: hit_rect,
            action,
            cursor_ibeam: false,
        });
    }

    unsafe fn draw_hue_spectrum(&self, state: &mut AppState, rect: RectF) {
        let (_, cur_s, cur_v) = rgb_to_hsv(state.settings.accent_rgb);
        let segs = 36;
        let seg_w = rect.w / segs as f32;
        for i in 0..segs {
            let hue = (i as f32 + 0.5) / segs as f32 * 360.0;
            let [r, g, b] = hsv_to_rgb(hue, cur_s.max(0.70), cur_v.max(0.85));
            self.fill_rect(
                RectF::new(rect.x + i as f32 * seg_w, rect.y, seg_w + 0.6, rect.h),
                rgba(r, g, b, 1.0),
            );
        }
        self.stroke_round(rect, 3.0, 1.0, rgba(255, 255, 255, 0.18));

        let (hue, _, _) = rgb_to_hsv(state.settings.accent_rgb);
        let marker_x = rect.x + (hue / 360.0).clamp(0.0, 1.0) * rect.w;
        let [ar, ag, ab] = state.settings.accent_rgb;
        let cy = rect.y + rect.h * 0.5;
        self.brush.SetColor(&rgba(ar, ag, ab, 1.0));
        self.rt.FillEllipse(
            &D2D1_ELLIPSE {
                point: D2D_POINT_2F { x: marker_x, y: cy },
                radiusX: 7.0,
                radiusY: 7.0,
            },
            &self.brush,
        );
        self.brush.SetColor(&rgba(255, 255, 255, 1.0));
        self.rt.DrawEllipse(
            &D2D1_ELLIPSE {
                point: D2D_POINT_2F { x: marker_x, y: cy },
                radiusX: 7.0,
                radiusY: 7.0,
            },
            &self.brush,
            1.6,
            None,
        );

        state.hits.push(HitRegion {
            rect: RectF::new(rect.x - 6.0, rect.y - 6.0, rect.w + 12.0, rect.h + 12.0),
            action: ControlAction::DragHueSpectrum,
            cursor_ibeam: false,
        });
    }

    unsafe fn draw_gradient_bar(
        &self,
        state: &mut AppState,
        rect: RectF,
        t_val: f32,
        left_rgb: [u8; 3],
        right_rgb: [u8; 3],
        label: &str,
        action: ControlAction,
    ) {
        let stops = [
            D2D1_GRADIENT_STOP {
                position: 0.0,
                color: rgba(left_rgb[0], left_rgb[1], left_rgb[2], 1.0),
            },
            D2D1_GRADIENT_STOP {
                position: 1.0,
                color: rgba(right_rgb[0], right_rgb[1], right_rgb[2], 1.0),
            },
        ];
        let props = D2D1_LINEAR_GRADIENT_BRUSH_PROPERTIES {
            startPoint: D2D_POINT_2F { x: rect.x, y: rect.y },
            endPoint: D2D_POINT_2F { x: rect.right(), y: rect.y },
        };
        if let Ok(sc) = self.rt.CreateGradientStopCollection(&stops, D2D1_GAMMA_2_2, D2D1_EXTEND_MODE_CLAMP) {
            if let Ok(lg) = self.rt.CreateLinearGradientBrush(&props, None, &sc) {
                if let Ok(lg_brush) = lg.cast::<ID2D1Brush>() {
                    self.rt.FillRoundedRectangle(
                        &D2D1_ROUNDED_RECT {
                            rect: to_d2d_rect(rect),
                            radiusX: 4.0,
                            radiusY: 4.0,
                        },
                        &lg_brush,
                    );
                }
            }
        }
        self.stroke_round(rect, 4.0, 1.0, rgba(255, 255, 255, 0.16));
        let mx = rect.x + t_val.clamp(0.0, 1.0) * rect.w;
        let cy = rect.y + rect.h * 0.5;
        let [ar, ag, ab] = state.settings.accent_rgb;
        self.brush.SetColor(&rgba(ar, ag, ab, 1.0));
        self.rt.FillEllipse(&D2D1_ELLIPSE { point: D2D_POINT_2F { x: mx, y: cy }, radiusX: 6.0, radiusY: 6.0 }, &self.brush);
        self.brush.SetColor(&rgba(255, 255, 255, 1.0));
        self.rt.DrawEllipse(&D2D1_ELLIPSE { point: D2D_POINT_2F { x: mx, y: cy }, radiusX: 6.0, radiusY: 6.0 }, &self.brush, 1.4, None);
        self.draw_text(label, RectF::new(rect.x, rect.y - 16.0, 120.0, 14.0), &self.fmt_small, rgba(160, 160, 168, 1.0));
        state.hits.push(HitRegion {
            rect: RectF::new(rect.x - 6.0, rect.y - 6.0, rect.w + 12.0, rect.h + 12.0),
            action,
            cursor_ibeam: false,
        });
    }

    unsafe fn draw_hex_box(
        &self,
        state: &mut AppState,
        rect: RectF,
        field: TextFieldId,
        text: &str,
        preview_rgb: [u8; 3],
    ) {
        let [ar, ag, ab] = state.settings.accent_rgb;
        let ctrl_r = state.settings.control_radius();
        let focused = state.focused_field.as_ref() == Some(&field);
        self.fill_round(rect, ctrl_r, rgba(24, 24, 26, 1.0));
        self.stroke_round(
            rect,
            ctrl_r,
            1.0,
            if focused {
                rgba(ar, ag, ab, 1.0)
            } else {
                rgba(255, 255, 255, 0.14)
            },
        );
        let swatch = RectF::new(rect.x + 6.0, rect.y + 6.0, rect.h - 12.0, rect.h - 12.0);
        self.fill_round(swatch, 3.0, rgba(preview_rgb[0], preview_rgb[1], preview_rgb[2], 1.0));
        self.stroke_round(swatch, 3.0, 1.0, rgba(255, 255, 255, 0.2));

        let shown = if focused {
            format!("{}|", text)
        } else {
            text.to_string()
        };
        self.draw_text(
            &shown,
            RectF::new(swatch.right() + 7.0, rect.y, rect.w - swatch.w - 16.0, rect.h),
            &self.fmt_small,
            rgba(242, 242, 244, 1.0),
        );

        state.hits.push(HitRegion {
            rect,
            action: ControlAction::FocusField(field),
            cursor_ibeam: true,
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

    unsafe fn draw_swatches<F>(
        &self,
        state: &mut AppState,
        right_edge: f32,
        cy: f32,
        swatches: &[[u8; 3]],
        current: [u8; 3],
        make_action: F,
    ) where
        F: Fn(usize) -> ControlAction,
    {
        for (i, sw) in swatches.iter().enumerate() {
            let sx = right_edge - (swatches.len() - i) as f32 * 24.0 + 4.0;
            let active = current == *sw;
            self.brush.SetColor(&rgba(sw[0], sw[1], sw[2], 1.0));
            self.rt.FillEllipse(
                &D2D1_ELLIPSE {
                    point: D2D_POINT_2F { x: sx + 8.0, y: cy },
                    radiusX: 8.0,
                    radiusY: 8.0,
                },
                &self.brush,
            );
            if active {
                self.brush.SetColor(&rgba(255, 255, 255, 1.0));
                self.rt.DrawEllipse(
                    &D2D1_ELLIPSE {
                        point: D2D_POINT_2F { x: sx + 8.0, y: cy },
                        radiusX: 10.5,
                        radiusY: 10.5,
                    },
                    &self.brush,
                    1.5,
                    None,
                );
            } else {
                self.brush.SetColor(&rgba(255, 255, 255, 0.16));
                self.rt.DrawEllipse(
                    &D2D1_ELLIPSE {
                        point: D2D_POINT_2F { x: sx + 8.0, y: cy },
                        radiusX: 8.2,
                        radiusY: 8.2,
                    },
                    &self.brush,
                    0.8,
                    None,
                );
            }
            state.hits.push(HitRegion {
                rect: RectF::new(sx - 2.0, cy - 10.0, 20.0, 20.0),
                action: make_action(i),
                cursor_ibeam: false,
            });
        }
    }

    unsafe fn draw_card_frame(&self, state: &AppState, rect: RectF, row_heights: &[f32]) {
        let r = state.settings.card_radius();
        let card_bg = match state.settings.backdrop_material {
            BackdropMaterial::Acrylic => rgba(41, 41, 43, 0.94),
            BackdropMaterial::Solid => rgba(41, 41, 43, 1.0),
            BackdropMaterial::Mica => rgba(41, 41, 43, 1.0),
        };
        self.fill_round(rect, r, card_bg);
        self.stroke_round(rect, r, 1.0, rgba(255, 255, 255, 0.065));
        let mut y = rect.y;
        for (i, h) in row_heights.iter().enumerate() {
            y += *h;
            if i + 1 < row_heights.len() {
                self.draw_line(
                    rect.x + 1.0,
                    y,
                    rect.right() - 1.0,
                    y,
                    1.0,
                    rgba(255, 255, 255, 0.065),
                );
            }
        }
    }

    unsafe fn draw_card_uniform(&self, state: &AppState, rect: RectF, row_count: usize, row_h: f32) {
        let heights = vec![row_h; row_count];
        self.draw_card_frame(state, rect, &heights);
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
            BackdropMaterial::Acrylic => rgba(30, 30, 32, 1.0),
            BackdropMaterial::Solid => rgba(31, 31, 33, 1.0),
            BackdropMaterial::Mica => rgba(31, 31, 33, 1.0),
        };
        let chrome_bg = match state.settings.backdrop_material {
            BackdropMaterial::Acrylic => rgba(22, 22, 24, 1.0),
            BackdropMaterial::Solid => rgba(22, 22, 23, 1.0),
            BackdropMaterial::Mica => rgba(22, 22, 23, 1.0),
        };

        self.rt.BeginDraw();
        self.rt.Clear(Some(&bg));

        // 1. Custom single title bar (no native duplicate caption bar)
        let tb = RectF::new(0.0, 0.0, width, TITLEBAR_H);
        self.fill_rect(tb, chrome_bg);
        self.draw_line(0.0, TITLEBAR_H, width, TITLEBAR_H, 1.0, rgba(255, 255, 255, 0.06));

        let toggle_r = RectF::new(8.0, 7.0, 32.0, 28.0);
        if toggle_r.contains(state.hover_pos.0, state.hover_pos.1) {
            self.fill_round(toggle_r, 5.0, rgba(255, 255, 255, 0.08));
        }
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
            &format!("salahdesk  \u{00B7}  {}", state.active_page().title()),
            RectF::new(112.0, 0.0, 360.0, TITLEBAR_H),
            &self.fmt_title,
            rgba(242, 242, 244, 1.0),
        );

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
        // Crisp pixel-snapped vector window caption buttons (matching Windows 11 / Searchify v1.3)
        let cy = TITLEBAR_H * 0.5;
        let min_cx = min_r.x + min_r.w * 0.5;
        self.draw_line(
            (min_cx - 5.0).round(),
            cy.round() + 0.5,
            (min_cx + 5.0).round(),
            cy.round() + 0.5,
            1.0,
            rgba(222, 222, 226, 1.0),
        );

        let max_cx = max_r.x + max_r.w * 0.5;
        if state.maximized {
            // Restore icon: back square offset up-right, front square solid-backed
            let bx = (max_cx - 3.0).round() + 0.5;
            let by = (cy - 5.5).round() + 0.5;
            self.stroke_round(RectF::new(bx, by, 8.0, 8.0), 0.5, 1.0, rgba(222, 222, 226, 1.0));
            let fx = (max_cx - 5.0).round() + 0.5;
            let fy = (cy - 3.5).round() + 0.5;
            self.fill_rect(RectF::new(fx, fy, 8.0, 8.0), chrome_bg);
            self.stroke_round(RectF::new(fx, fy, 8.0, 8.0), 0.5, 1.0, rgba(222, 222, 226, 1.0));
        } else {
            let rx = (max_cx - 5.0).round() + 0.5;
            let ry = (cy - 5.0).round() + 0.5;
            self.stroke_round(RectF::new(rx, ry, 10.0, 10.0), 0.5, 1.0, rgba(222, 222, 226, 1.0));
        }

        let cls_cx = cls_r.x + cls_r.w * 0.5;
        let cls_col = rgba(236, 236, 240, 1.0);
        self.draw_line(cls_cx - 4.8, cy - 4.8, cls_cx + 4.8, cy + 4.8, 1.15, cls_col);
        self.draw_line(cls_cx + 4.8, cy - 4.8, cls_cx - 4.8, cy + 4.8, 1.15, cls_col);

        state.hits.push(HitRegion { rect: min_r, action: ControlAction::MinimizeWindow, cursor_ibeam: false });
        state.hits.push(HitRegion { rect: max_r, action: ControlAction::MaximizeWindow, cursor_ibeam: false });
        state.hits.push(HitRegion { rect: cls_r, action: ControlAction::CloseWindow, cursor_ibeam: false });

        // 2. Left Sidebar
        let sidebar_w = if state.sidebar_open { SIDEBAR_W } else { 0.0 };
        if state.sidebar_open {
            let sb = RectF::new(0.0, TITLEBAR_H, SIDEBAR_W, height - TITLEBAR_H);
            self.fill_rect(sb, chrome_bg);
            self.draw_line(SIDEBAR_W, TITLEBAR_H, SIDEBAR_W, height, 1.0, rgba(255, 255, 255, 0.06));

            // App brand mark (strictly salahdesk)
            let mark = RectF::new(14.0, TITLEBAR_H + 14.0, 22.0, 22.0);
            self.fill_round(mark, 6.0, rgba(ar, ag, ab, 1.0));
            self.brush.SetColor(&rgba(255, 255, 255, 0.96));
            self.rt.FillEllipse(
                &D2D1_ELLIPSE {
                    point: D2D_POINT_2F { x: mark.x + 11.0, y: mark.y + 11.5 },
                    radiusX: 5.4,
                    radiusY: 5.4,
                },
                &self.brush,
            );
            self.brush.SetColor(&rgba(ar, ag, ab, 1.0));
            self.rt.FillEllipse(
                &D2D1_ELLIPSE {
                    point: D2D_POINT_2F { x: mark.x + 13.4, y: mark.y + 9.4 },
                    radiusX: 4.4,
                    radiusY: 4.4,
                },
                &self.brush,
            );
            self.draw_text(
                "salahdesk",
                RectF::new(44.0, TITLEBAR_H + 13.0, 150.0, 24.0),
                &self.fmt_title,
                rgba(242, 242, 244, 1.0),
            );

            // Search box
            let ctrl_r = state.settings.control_radius();
            let search_r = RectF::new(12.0, TITLEBAR_H + 46.0, SIDEBAR_W - 24.0, 30.0);
            let search_focused = state.focused_field.as_ref() == Some(&TextFieldId::Search);
            self.fill_round(search_r, ctrl_r, rgba(24, 24, 26, 1.0));
            self.stroke_round(
                search_r,
                ctrl_r,
                1.0,
                if search_focused {
                    rgba(ar, ag, ab, 1.0)
                } else {
                    rgba(255, 255, 255, 0.10)
                },
            );
            let search_icon_col = rgba(138, 138, 146, 1.0);
            self.brush.SetColor(&search_icon_col);
            self.rt.DrawEllipse(
                &D2D1_ELLIPSE {
                    point: D2D_POINT_2F { x: search_r.x + 14.5, y: search_r.y + 14.0 },
                    radiusX: 4.3,
                    radiusY: 4.3,
                },
                &self.brush,
                1.2,
                None,
            );
            self.draw_line(
                search_r.x + 17.8,
                search_r.y + 17.3,
                search_r.x + 21.0,
                search_r.y + 20.5,
                1.2,
                search_icon_col,
            );
            let display_query = if state.search_query.is_empty() && !search_focused {
                "Search settings".to_string()
            } else if search_focused {
                format!("{}|", state.search_query)
            } else {
                state.search_query.clone()
            };
            self.draw_text(
                &display_query,
                RectF::new(search_r.x + 28.0, search_r.y, search_r.w - 52.0, search_r.h),
                &self.fmt_small,
                if state.search_query.is_empty() && !search_focused {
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
                action: ControlAction::FocusField(TextFieldId::Search),
                cursor_ibeam: true,
            });

            // Navigation or search results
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
            self.draw_text("salahdesk", RectF::new(16.0, height - 34.0, 120.0, 34.0), &self.fmt_small, rgba(120, 120, 128, 1.0));
            self.draw_text("v1.1.0", RectF::new(SIDEBAR_W - 76.0, height - 34.0, 60.0, 34.0), &self.fmt_small_right, rgba(120, 120, 128, 1.0));
        }

        // 3. Content area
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
                let c1 = RectF::new(col_x, y, col_w, row_h);
                self.draw_card_uniform(state, c1, 1, row_h);
                self.draw_toggle_row(
                    state,
                    c1.x,
                    y,
                    col_w,
                    row_h,
                    "gen-startup",
                    "Launch at Windows startup",
                    "Automatically start salahdesk in the background when you sign in.",
                    state.settings.launch_at_startup,
                    ControlAction::ToggleStartup,
                );
                y += c1.h + 22.0;

                self.draw_section_heading(col_x, y, col_w, "Regional & Time");
                y += 26.0;
                let c2 = RectF::new(col_x, y, col_w, row_h * 4.0);
                self.draw_card_uniform(state, c2, 4, row_h);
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
                let c3 = RectF::new(col_x, y, col_w, row_h * 2.0);
                self.draw_card_uniform(state, c3, 2, row_h);
                let u0 = RectF::new(c3.x, y, col_w, row_h);
                self.draw_row_labels(state, u0, "gen-ver", "salahdesk version 1.1.0", "Settings are saved locally in AppData\\salahdesk\\settings.json. Closing this window releases all UI memory.", 16.0);
                let u1 = RectF::new(c3.x, y + row_h, col_w, row_h);
                self.draw_row_labels(state, u1, "gen-reset", "Reset preferences", "Restore all settings to their factory defaults.", 140.0);
                self.draw_button(state, RectF::new(u1.right() - 128.0, u1.y + row_h * 0.5 - 14.0, 112.0, 28.0), "Reset defaults", true, ControlAction::ResetDefaults);
                y += c3.h + 36.0;
            }
            PageId::PrayerTimes => {
                self.draw_section_heading(col_x, y, col_w, "Schedule Engine");
                y += 26.0;
                let c1 = RectF::new(col_x, y, col_w, row_h * 4.0);
                self.draw_card_uniform(state, c1, 4, row_h);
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
                self.draw_card_uniform(state, c2, 6, off_rh);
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
                // Section 1: Accent & Theme (12 swatches + hue spectrum + saturation/brightness + HEX box)
                self.draw_section_heading(col_x, y, col_w, "Accent & Theme");
                y += 26.0;
                let accent_picker_h = 154.0;
                let c1_heights = [accent_picker_h, row_h, row_h, row_h];
                let c1_total: f32 = c1_heights.iter().sum();
                let c1 = RectF::new(col_x, y, col_w, c1_total);
                self.draw_card_frame(state, c1, &c1_heights);

                let a0 = RectF::new(c1.x, y, col_w, accent_picker_h);
                self.draw_row_labels(state, RectF::new(a0.x, a0.y, col_w, 54.0), "app-accent", "Custom accent color", "Pick from 12 curated swatches, adjust hue/sat/brightness, or type HEX.", 130.0);
                let accent_hex = state.accent_hex.clone();
                let accent_rgb = state.settings.accent_rgb;
                self.draw_hex_box(state, RectF::new(a0.right() - 116.0, a0.y + 15.0, 100.0, 28.0), TextFieldId::AccentHex, &accent_hex, accent_rgb);
                // 12 swatches laid out left-to-right neatly above spectrum bar
                let sw_left = a0.x + 16.0;
                let sw_gap = ((col_w - 32.0 - 20.0) / 11.0).clamp(22.0, 34.0);
                for (i, sw) in ACCENT_SWATCHES.iter().enumerate() {
                    let sx = sw_left + i as f32 * sw_gap + 10.0;
                    let sy = a0.y + 62.0;
                    let active = accent_rgb == *sw;
                    self.brush.SetColor(&rgba(sw[0], sw[1], sw[2], 1.0));
                    self.rt.FillEllipse(&D2D1_ELLIPSE { point: D2D_POINT_2F { x: sx, y: sy }, radiusX: 8.5, radiusY: 8.5 }, &self.brush);
                    if active {
                        self.brush.SetColor(&rgba(255, 255, 255, 1.0));
                        self.rt.DrawEllipse(&D2D1_ELLIPSE { point: D2D_POINT_2F { x: sx, y: sy }, radiusX: 11.0, radiusY: 11.0 }, &self.brush, 1.6, None);
                    } else {
                        self.brush.SetColor(&rgba(255, 255, 255, 0.16));
                        self.rt.DrawEllipse(&D2D1_ELLIPSE { point: D2D_POINT_2F { x: sx, y: sy }, radiusX: 8.7, radiusY: 8.7 }, &self.brush, 0.8, None);
                    }
                    state.hits.push(HitRegion {
                        rect: RectF::new(sx - 10.0, sy - 10.0, 20.0, 20.0),
                        action: ControlAction::SetAccentSwatch(i),
                        cursor_ibeam: false,
                    });
                }
                self.draw_hue_spectrum(state, RectF::new(a0.x + 16.0, a0.y + 84.0, col_w - 32.0, 14.0));
                let (cur_h, cur_s, cur_v) = rgb_to_hsv(accent_rgb);
                let half_w = (col_w - 48.0) * 0.5;
                self.draw_gradient_bar(
                    state,
                    RectF::new(a0.x + 16.0, a0.y + 124.0, half_w, 12.0),
                    cur_s,
                    hsv_to_rgb(cur_h, 0.0, cur_v.max(0.25)),
                    hsv_to_rgb(cur_h, 1.0, cur_v.max(0.25)),
                    &format!("Saturation  {}%", (cur_s * 100.0).round() as i32),
                    ControlAction::DragAccentSat,
                );
                self.draw_gradient_bar(
                    state,
                    RectF::new(a0.x + 32.0 + half_w, a0.y + 124.0, half_w, 12.0),
                    ((cur_v - 0.15) / 0.85).clamp(0.0, 1.0),
                    hsv_to_rgb(cur_h, cur_s, 0.15),
                    hsv_to_rgb(cur_h, cur_s, 1.0),
                    &format!("Brightness  {}%", (cur_v * 100.0).round() as i32),
                    ControlAction::DragAccentVal,
                );

                let mut cy = y + accent_picker_h;
                let m0 = RectF::new(c1.x, cy, col_w, row_h);
                self.draw_row_labels(state, m0, "app-mat", "Settings window material", "DWM backdrop treatment for this settings window.", 220.0);
                self.draw_segmented(state, m0.right() - 16.0, m0.y + row_h * 0.5, &[
                    ("Mica", state.settings.backdrop_material == BackdropMaterial::Mica, ControlAction::SetBackdrop(0)),
                    ("Acrylic", state.settings.backdrop_material == BackdropMaterial::Acrylic, ControlAction::SetBackdrop(1)),
                    ("Solid", state.settings.backdrop_material == BackdropMaterial::Solid, ControlAction::SetBackdrop(2)),
                ]);
                cy += row_h;

                let d0 = RectF::new(c1.x, cy, col_w, row_h);
                self.draw_row_labels(state, d0, "app-density", "Settings density", "Adjust vertical row padding across settings cards.", 200.0);
                self.draw_segmented(state, d0.right() - 16.0, d0.y + row_h * 0.5, &[
                    ("Comfortable", state.settings.density == DensityMode::Comfortable, ControlAction::SetDensity(false)),
                    ("Compact", state.settings.density == DensityMode::Compact, ControlAction::SetDensity(true)),
                ]);
                cy += row_h;

                let s0 = RectF::new(c1.x, cy, col_w, row_h);
                self.draw_row_labels(state, s0, "app-uiscale", "Settings text scale", "Scale settings pane layout preferences for high-DPI monitors.", 220.0);
                let ui_scale_lbl = format!("{}%", state.settings.ui_scale);
                self.draw_slider(state, s0.right() - 210.0, s0.y + row_h * 0.5, 140.0, state.settings.ui_scale, 90, 120, &ui_scale_lbl, ControlAction::DragUiScale);
                y += c1.h + 22.0;

                // Section 2: Widget Typography
                self.draw_section_heading(col_x, y, col_w, "Widget Typography");
                y += 26.0;
                let c2 = RectF::new(col_x, y, col_w, row_h * 4.0);
                self.draw_card_uniform(state, c2, 4, row_h);

                let t0 = RectF::new(c2.x, y, col_w, row_h);
                self.draw_row_labels(state, t0, "app-font", "Font family", "Click to cycle installed Windows system typefaces.", 210.0);
                self.draw_button(state, RectF::new(t0.right() - 196.0, t0.y + row_h * 0.5 - 14.0, 180.0, 28.0), FONT_FAMILIES[state.settings.font_family_index % FONT_FAMILIES.len()], false, ControlAction::CycleFontFamily);

                let t1 = RectF::new(c2.x, y + row_h, col_w, row_h);
                self.draw_row_labels(state, t1, "app-wscale", "Font size scale", "Resize prayer widget typography independently (75%–140%).", 220.0);
                let ws_lbl = format!("{}%", state.settings.widget_text_scale);
                self.draw_slider(state, t1.right() - 210.0, t1.y + row_h * 0.5, 140.0, state.settings.widget_text_scale, 75, 140, &ws_lbl, ControlAction::DragWidgetTextScale);

                let t2 = RectF::new(c2.x, y + row_h * 2.0, col_w, row_h);
                self.draw_row_labels(state, t2, "app-weight", "Font weight", "Click to cycle typography weight on the prayer widget.", 160.0);
                self.draw_button(state, RectF::new(t2.right() - 136.0, t2.y + row_h * 0.5 - 14.0, 120.0, 28.0), state.settings.widget_font_weight.label(), false, ControlAction::CycleFontWeight);

                let t3 = RectF::new(c2.x, y + row_h * 3.0, col_w, row_h);
                self.draw_row_labels(state, t3, "app-spacing", "Letter spacing", "Adjust character tracking on widget text (-0.5 to +3.0 px).", 220.0);
                let ls_lbl = format!("{:+.1}px", state.settings.widget_letter_spacing as f32 / 10.0);
                self.draw_slider(state, t3.right() - 210.0, t3.y + row_h * 0.5, 140.0, state.settings.widget_letter_spacing, -5, 30, &ls_lbl, ControlAction::DragLetterSpacing);
                y += c2.h + 22.0;

                // Section 3: Background & Border
                self.draw_section_heading(col_x, y, col_w, "Widget Background & Border");
                y += 26.0;
                let is_glass = state.settings.surface_style == SurfaceStyle::LiquidGlass;
                let card_rows = if is_glass { 8 } else { 6 };
                let c3 = RectF::new(col_x, y, col_w, row_h * card_rows as f32);
                self.draw_card_uniform(state, c3, card_rows, row_h);

                let mut cy = y;
                let b0 = RectF::new(c3.x, cy, col_w, row_h);
                self.draw_row_labels(state, b0, "app-bg", "Background color", "Customize surface fill/tint with a preset or HEX code.", 280.0);
                let bg_hex = state.bg_hex.clone();
                let bg_rgb = state.settings.widget_bg_rgb;
                self.draw_swatches(state, b0.right() - 128.0, b0.y + row_h * 0.5, &BG_SWATCHES, bg_rgb, ControlAction::SetBgSwatch);
                self.draw_hex_box(state, RectF::new(b0.right() - 116.0, b0.y + row_h * 0.5 - 14.0, 100.0, 28.0), TextFieldId::BgHex, &bg_hex, bg_rgb);
                cy += row_h;

                let bs = RectF::new(c3.x, cy, col_w, row_h);
                self.draw_row_labels(state, bs, "app-blur", "Surface style", "Solid flat dark grey, DWM acrylic blur, or wallpaper-refracted Liquid Glass.", 295.0);
                self.draw_segmented(state, bs.right() - 16.0, bs.y + row_h * 0.5, &[
                    ("Solid", state.settings.surface_style == SurfaceStyle::Solid, ControlAction::SetSurfaceStyle(0)),
                    ("Blur", state.settings.surface_style == SurfaceStyle::Blur, ControlAction::SetSurfaceStyle(1)),
                    ("Liquid Glass", state.settings.surface_style == SurfaceStyle::LiquidGlass, ControlAction::SetSurfaceStyle(2)),
                ]);
                cy += row_h;

                if is_glass {
                    let g0 = RectF::new(c3.x, cy, col_w, row_h);
                    self.draw_row_labels(state, g0, "app-glass-tint", "Glass tint opacity", "Backdrop tint translucency; text and icons stay 100% opaque.", 220.0);
                    let gt_lbl = format!("{}%", state.settings.glass_tint_opacity);
                    self.draw_slider(state, g0.right() - 210.0, g0.y + row_h * 0.5, 140.0, state.settings.glass_tint_opacity, 5, 90, &gt_lbl, ControlAction::DragGlassTint);
                    cy += row_h;

                    let g1 = RectF::new(c3.x, cy, col_w, row_h);
                    self.draw_row_labels(state, g1, "app-glass-rim", "Refraction & rim intensity", "Controls optical bevel bending, dispersion, and specular Fresnel edge.", 220.0);
                    let gr_lbl = format!("{}%", state.settings.glass_rim_intensity);
                    self.draw_slider(state, g1.right() - 210.0, g1.y + row_h * 0.5, 140.0, state.settings.glass_rim_intensity, 0, 100, &gr_lbl, ControlAction::DragGlassRim);
                    cy += row_h;

                    let g2 = RectF::new(c3.x, cy, col_w, row_h);
                    self.draw_row_labels(state, g2, "app-glass-blur", "Glass blur preset", "Optical blur strength (cached once for near-0% idle GPU & RAM).", 260.0);
                    self.draw_segmented(state, g2.right() - 16.0, g2.y + row_h * 0.5, &[
                        ("Subtle", state.settings.glass_blur_preset == GlassBlurPreset::Subtle, ControlAction::SetGlassBlurPreset(0)),
                        ("Clear", state.settings.glass_blur_preset == GlassBlurPreset::Clear, ControlAction::SetGlassBlurPreset(1)),
                        ("Frosted", state.settings.glass_blur_preset == GlassBlurPreset::Frosted, ControlAction::SetGlassBlurPreset(2)),
                    ]);
                    cy += row_h;
                } else {
                    let b1 = RectF::new(c3.x, cy, col_w, row_h);
                    self.draw_row_labels(state, b1, "app-opacity", "Opacity / transparency", "Fade background surface only while keeping text and icons crisp.", 220.0);
                    let op_lbl = format!("{}%", state.settings.widget_opacity);
                    self.draw_slider(state, b1.right() - 210.0, b1.y + row_h * 0.5, 140.0, state.settings.widget_opacity, 20, 100, &op_lbl, ControlAction::DragWidgetOpacity);
                    cy += row_h;
                }

                self.draw_toggle_row(state, c3.x, cy, col_w, row_h, "app-border", "Show border / stroke", "Draw a crisp rounded outline around the widget frame.", state.settings.widget_border_enabled, ControlAction::ToggleWidgetBorder);
                cy += row_h;

                let b4 = RectF::new(c3.x, cy, col_w, row_h);
                self.draw_row_labels(state, b4, "app-bthick", "Border thickness", "Outline stroke width in pixels (0–4 px).", 220.0);
                let bt_lbl = format!("{}px", state.settings.widget_border_thickness);
                self.draw_slider(state, b4.right() - 210.0, b4.y + row_h * 0.5, 140.0, state.settings.widget_border_thickness, 0, 4, &bt_lbl, ControlAction::DragBorderThickness);
                cy += row_h;

                let b5 = RectF::new(c3.x, cy, col_w, row_h);
                self.draw_row_labels(state, b5, "app-bcolor", "Border color", "Customize stroke color with a preset or HEX code.", 280.0);
                let border_hex = state.border_hex.clone();
                let border_rgb = state.settings.widget_border_rgb;
                self.draw_swatches(state, b5.right() - 128.0, b5.y + row_h * 0.5, &BORDER_SWATCHES, border_rgb, ControlAction::SetBorderSwatch);
                self.draw_hex_box(state, RectF::new(b5.right() - 116.0, b5.y + row_h * 0.5 - 14.0, 100.0, 28.0), TextFieldId::BorderHex, &border_hex, border_rgb);
                y += c3.h + 22.0;

                // Section 4: Content Toggles
                self.draw_section_heading(col_x, y, col_w, "Content Toggles");
                y += 26.0;
                let c4 = RectF::new(col_x, y, col_w, row_h * 6.0);
                self.draw_card_uniform(state, c4, 6, row_h);
                self.draw_toggle_row(state, c4.x, y, col_w, row_h, "app-header", "Show city header", "Display active city name at the top of the widget.", state.settings.show_city_header, ControlAction::ToggleCityHeader);
                self.draw_toggle_row(state, c4.x, y + row_h, col_w, row_h, "app-cd", "Show countdown to next prayer", "Display next prayer hero label, timer, and progress bar.", state.settings.show_countdown, ControlAction::ToggleShowCountdown);
                self.draw_toggle_row(state, c4.x, y + row_h * 2.0, col_w, row_h, "app-names", "Show prayer name labels", "Show English prayer names beside each time.", state.settings.show_prayer_names, ControlAction::ToggleShowPrayerNames);
                self.draw_toggle_row(state, c4.x, y + row_h * 3.0, col_w, row_h, "app-arabic", "Show Arabic / English dual labels", "Display Arabic script beside English prayer names.", state.settings.show_arabic_names, ControlAction::ToggleArabicNames);
                self.draw_toggle_row(state, c4.x, y + row_h * 4.0, col_w, row_h, "app-icons", "Show icons per prayer", "Display clean geometric sun, horizon, and moon glyphs.", state.settings.show_prayer_icons, ControlAction::TogglePrayerIcons);
                self.draw_toggle_row(state, c4.x, y + row_h * 5.0, col_w, row_h, "app-sunrise", "Show Sunrise row", "Include Sunrise / Shuruq between Fajr and Dhuhr.", state.settings.show_sunrise_on_widget, ControlAction::ToggleShowSunrise);
                y += c4.h + 36.0;
            }
            PageId::Location => {
                self.draw_section_heading(col_x, y, col_w, "Active Location");
                y += 26.0;
                let c1 = RectF::new(col_x, y, col_w, row_h * 2.0);
                self.draw_card_uniform(state, c1, 2, row_h);
                let r0 = RectF::new(c1.x, y, col_w, row_h);
                self.draw_row_labels(state, r0, "loc-city", "City preset", &format!("{}, {} — sets coordinates and regional calculation preset.", state.settings.city_name, state.settings.country_name), 180.0);
                self.draw_button(state, RectF::new(r0.right() - 166.0, r0.y + row_h * 0.5 - 14.0, 150.0, 28.0), CITY_PRESETS[state.settings.city_index % CITY_PRESETS.len()].city, false, ControlAction::CycleCity);
                let dst_lbl = if state.tz_is_dst { "DST active" } else { "Standard time" };
                let tz_desc = format!("Detected: {} ({}). Updates automatically when Windows clock changes.", state.settings.format_tz_label(), dst_lbl);
                self.draw_toggle_row(state, c1.x, y + row_h, col_w, row_h, "loc-autotz", "Auto-sync Windows timezone & DST", &tz_desc, state.settings.auto_timezone, ControlAction::ToggleAutoTimezone);
                y += c1.h + 22.0;

                self.draw_section_heading(col_x, y, col_w, "Coordinates");
                y += 26.0;
                let c2 = RectF::new(col_x, y, col_w, row_h * 4.0);
                self.draw_card_uniform(state, c2, 4, row_h);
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
                let tz_sub = if state.settings.auto_timezone {
                    "Synced with Windows. Click Sync or disable Auto-sync to override."
                } else {
                    "Manual UTC offset (steps in 30-minute increments)."
                };
                self.draw_row_labels(state, l3, "loc-tz", "UTC timezone offset", tz_sub, 180.0);
                let tz_lbl = state.settings.format_tz_label();
                if state.settings.auto_timezone {
                    self.draw_button(state, RectF::new(l3.right() - 160.0, l3.y + row_h * 0.5 - 14.0, 144.0, 28.0), &format!("Sync ({})", tz_lbl), false, ControlAction::SyncTimezoneNow);
                } else {
                    self.draw_stepper(state, l3.right() - 16.0, l3.y + row_h * 0.5, &tz_lbl, ControlAction::StepTimezone(-1), ControlAction::StepTimezone(1));
                }
                y += c2.h + 36.0;
            }
            PageId::DesktopMode => {
                self.draw_section_heading(col_x, y, col_w, "Layout & Spacing");
                y += 26.0;
                let c1 = RectF::new(col_x, y, col_w, row_h * 5.0);
                self.draw_card_uniform(state, c1, 5, row_h);
                self.draw_toggle_row(state, c1.x, y, col_w, row_h, "dm-vis", "Show desktop widget", "Pinned to the desktop layer so Win+D keeps it visible while normal windows cover it.", state.settings.show_widget, ControlAction::ToggleWidgetVisible);
                let r1 = RectF::new(c1.x, y + row_h, col_w, row_h);
                self.draw_row_labels(state, r1, "dm-layout", "Widget layout", "Switch between vertical card, horizontal bar, and compact strip.", 270.0);
                self.draw_segmented(state, r1.right() - 16.0, r1.y + row_h * 0.5, &[
                    ("Vertical", state.settings.widget_layout == WidgetLayout::Vertical, ControlAction::SetWidgetLayout(0)),
                    ("Horizontal", state.settings.widget_layout == WidgetLayout::Horizontal, ControlAction::SetWidgetLayout(1)),
                    ("Compact", state.settings.widget_layout == WidgetLayout::Compact, ControlAction::SetWidgetLayout(2)),
                ]);
                let r2 = RectF::new(c1.x, y + row_h * 2.0, col_w, row_h);
                self.draw_row_labels(state, r2, "dm-pad", "Widget padding", "Inner spacing around widget contents (6–28 px).", 220.0);
                let pad_lbl = format!("{}px", state.settings.widget_padding);
                self.draw_slider(state, r2.right() - 210.0, r2.y + row_h * 0.5, 140.0, state.settings.widget_padding, 6, 28, &pad_lbl, ControlAction::DragWidgetPadding);
                let r3 = RectF::new(c1.x, y + row_h * 3.0, col_w, row_h);
                self.draw_row_labels(state, r3, "dm-rad", "Corner radius", "Roundness of widget frame and cards (0–24 px).", 220.0);
                let rad_lbl = format!("{}px", state.settings.widget_corner_radius);
                self.draw_slider(state, r3.right() - 210.0, r3.y + row_h * 0.5, 140.0, state.settings.widget_corner_radius, 0, 24, &rad_lbl, ControlAction::DragCornerRadius);
                let r4 = RectF::new(c1.x, y + row_h * 4.0, col_w, row_h);
                self.draw_row_labels(state, r4, "dm-gap", "Item spacing", "Gap between prayer rows or horizontal cells (0–14 px).", 220.0);
                let gap_lbl = format!("{}px", state.settings.widget_item_spacing);
                self.draw_slider(state, r4.right() - 210.0, r4.y + row_h * 0.5, 140.0, state.settings.widget_item_spacing, 0, 14, &gap_lbl, ControlAction::DragItemSpacing);
                y += c1.h + 22.0;

                self.draw_section_heading(col_x, y, col_w, "Positioning");
                y += 26.0;
                let c2 = RectF::new(col_x, y, col_w, row_h * 5.0);
                self.draw_card_uniform(state, c2, 5, row_h);
                let p0 = RectF::new(c2.x, y, col_w, row_h);
                self.draw_row_labels(state, p0, "dm-corner", "Default anchor corner", "Starting corner when position is reset.", 160.0);
                self.draw_button(state, RectF::new(p0.right() - 144.0, p0.y + row_h * 0.5 - 14.0, 128.0, 28.0), state.settings.screen_corner.label(), false, ControlAction::CycleScreenCorner);
                let p1 = RectF::new(c2.x, y + row_h, col_w, row_h);
                self.draw_row_labels(state, p1, "dm-margin", "Edge margin offset", "Distance between widget frame and screen edge.", 220.0);
                let m_lbl = format!("{}px", state.settings.edge_margin_px);
                self.draw_slider(state, p1.right() - 210.0, p1.y + row_h * 0.5, 140.0, state.settings.edge_margin_px, 8, 64, &m_lbl, ControlAction::DragEdgeMargin);
                self.draw_toggle_row(state, c2.x, y + row_h * 2.0, col_w, row_h, "dm-snap", "Snap to grid and edges", "Magnetically align to screen edges or a 16px grid while dragging.", state.settings.snap_to_edges, ControlAction::ToggleSnapToEdges);
                self.draw_toggle_row(state, c2.x, y + row_h * 3.0, col_w, row_h, "dm-lock", "Lock widget position", "Prevent accidental dragging on the desktop.", state.settings.lock_position, ControlAction::ToggleLockPosition);
                let p4 = RectF::new(c2.x, y + row_h * 4.0, col_w, row_h);
                self.draw_row_labels(state, p4, "dm-resetpos", "Reset widget position", "Return the widget to its default anchor corner.", 150.0);
                self.draw_button(state, RectF::new(p4.right() - 140.0, p4.y + row_h * 0.5 - 14.0, 124.0, 28.0), "Reset position", false, ControlAction::ResetWidgetPosition);
                y += c2.h + 36.0;
            }
            PageId::Notifications => {
                self.draw_section_heading(col_x, y, col_w, "Alerts & Sound");
                y += 26.0;
                let preset_h = 74.0;
                let heights = [row_h, row_h, row_h, row_h, preset_h, row_h, row_h, row_h, row_h];
                let total_h: f32 = heights.iter().sum();
                let c1 = RectF::new(col_x, y, col_w, total_h);
                self.draw_card_frame(state, c1, &heights);

                let mut cy = y;
                self.draw_toggle_row(state, c1.x, cy, col_w, row_h, "not-enabled", "Enable prayer reminders", "Show alerts and trigger audio when scheduled prayer times arrive.", state.settings.notifications_enabled, ControlAction::ToggleNotifications);
                cy += row_h;

                let r1 = RectF::new(c1.x, cy, col_w, row_h);
                self.draw_row_labels(state, r1, "not-lead", "Reminder lead time", "Advance notice sent before the scheduled prayer time.", 280.0);
                self.draw_segmented(state, r1.right() - 16.0, r1.y + row_h * 0.5, &[
                    ("0m", state.settings.lead_time_minutes == 0, ControlAction::SetLeadTime(0)),
                    ("5m", state.settings.lead_time_minutes == 5, ControlAction::SetLeadTime(5)),
                    ("10m", state.settings.lead_time_minutes == 10, ControlAction::SetLeadTime(10)),
                    ("15m", state.settings.lead_time_minutes == 15, ControlAction::SetLeadTime(15)),
                    ("30m", state.settings.lead_time_minutes == 30, ControlAction::SetLeadTime(30)),
                ]);
                cy += row_h;

                let r2 = RectF::new(c1.x, cy, col_w, row_h);
                self.draw_row_labels(state, r2, "not-dur", "Banner duration", "Seconds before the notification banner auto-dismisses.", 220.0);
                let d_lbl = format!("{}s", state.settings.toast_duration_seconds);
                self.draw_slider(state, r2.right() - 210.0, r2.y + row_h * 0.5, 140.0, state.settings.toast_duration_seconds, 3, 20, &d_lbl, ControlAction::DragToastDuration);
                cy += row_h;

                self.draw_toggle_row(state, c1.x, cy, col_w, row_h, "not-adhan", "Play prayer sound", "Embedded Adhan MP3 is ready by default, plus built-in chimes.", state.settings.play_adhan_audio, ControlAction::TogglePlayAdhan);
                cy += row_h;

                // Built-in sound library selector + preview row
                let rp = RectF::new(c1.x, cy, col_w, preset_h);
                if state.highlight_id == Some("not-adhan-file") {
                    self.fill_rect(rp, rgba(ar, ag, ab, 0.18));
                }
                let sound_sub = match state.settings.selected_sound {
                    SoundPreset::DefaultAdhan => "Embedded Adhan MP3 (Allahu Akbar) — works offline".to_string(),
                    SoundPreset::Custom => state
                        .settings
                        .adhan_audio_path
                        .as_deref()
                        .and_then(|p| std::path::Path::new(p).file_name().and_then(|n| n.to_str()))
                        .map(|n| format!("Custom file: {}", n))
                        .unwrap_or_else(|| "Pick a local file or paste a web URL below".to_string()),
                    other => format!("Built-in synthesized chime: {}", other.label()),
                };
                self.draw_text("Sound preset", RectF::new(rp.x + 16.0, rp.y + 8.0, 260.0, 18.0), &self.fmt_body, rgba(242, 242, 244, 1.0));
                self.draw_text(&sound_sub, RectF::new(rp.x + 16.0, rp.y + 24.0, col_w - 170.0, 16.0), &self.fmt_small, rgba(154, 154, 162, 1.0));
                self.draw_button(state, RectF::new(rp.right() - 144.0, rp.y + 10.0, 68.0, 26.0), "Preview", false, ControlAction::TestAdhanAudio);
                self.draw_button(state, RectF::new(rp.right() - 68.0, rp.y + 10.0, 52.0, 26.0), "Stop", false, ControlAction::StopAudioPreview);

                let btn_y = rp.y + 42.0;
                let mut bx = rp.x + 16.0;
                let labels = [
                    ("Adhan", 0u8, 60.0),
                    ("Soft Bell", 1u8, 72.0),
                    ("Warm Gong", 2u8, 84.0),
                    ("Twin Chime", 3u8, 84.0),
                    ("Ping", 4u8, 52.0),
                    ("Custom", 5u8, 64.0),
                ];
                let ctrl_r = state.settings.control_radius();
                for (lbl, code, bw) in labels {
                    let br_r = RectF::new(bx, btn_y, bw, 24.0);
                    let active = state.settings.selected_sound.to_code() == code;
                    let hov = br_r.contains(state.hover_pos.0, state.hover_pos.1);
                    if active {
                        self.fill_round(br_r, ctrl_r, rgba(ar, ag, ab, 1.0));
                    } else {
                        self.fill_round(br_r, ctrl_r, rgba(255, 255, 255, if hov { 0.11 } else { 0.06 }));
                        self.stroke_round(br_r, ctrl_r, 1.0, rgba(255, 255, 255, 0.10));
                    }
                    self.draw_text(lbl, br_r, &self.fmt_small_center, if active { rgba(255, 255, 255, 1.0) } else { rgba(218, 218, 224, 1.0) });
                    state.hits.push(HitRegion {
                        rect: br_r,
                        action: ControlAction::SelectSoundPreset(code),
                        cursor_ibeam: false,
                    });
                    bx += bw + 6.0;
                }
                cy += preset_h;

                // Browse local audio file row
                let rf = RectF::new(c1.x, cy, col_w, row_h);
                self.draw_row_labels(state, rf, "not-adhan-local", "Custom local audio", "Choose any .mp3, .wav, or .m4a file from your computer.", 180.0);
                self.draw_button(state, RectF::new(rf.right() - 154.0, rf.y + row_h * 0.5 - 14.0, 82.0, 28.0), "Browse\u{2026}", false, ControlAction::BrowseAdhanAudio);
                self.draw_button(state, RectF::new(rf.right() - 66.0, rf.y + row_h * 0.5 - 14.0, 50.0, 28.0), "Clear", false, ControlAction::ClearAdhanAudio);
                cy += row_h;

                // Add sound from Web URL row
                let ru = RectF::new(c1.x, cy, col_w, row_h);
                if state.highlight_id == Some("not-adhan-url") {
                    self.fill_rect(ru, rgba(ar, ag, ab, 0.18));
                }
                self.draw_text("Web audio URL", RectF::new(ru.x + 16.0, ru.y + 11.0, 140.0, 18.0), &self.fmt_body, rgba(242, 242, 244, 1.0));
                self.draw_text("Direct https:// link to .mp3 or .wav", RectF::new(ru.x + 16.0, ru.y + 30.0, 210.0, 16.0), &self.fmt_small, rgba(154, 154, 162, 1.0));

                let url_focused = state.focused_field.as_ref() == Some(&TextFieldId::SoundUrl);
                let url_box = RectF::new(ru.right() - 360.0, ru.y + row_h * 0.5 - 14.0, 248.0, 28.0);
                self.fill_round(url_box, ctrl_r, rgba(20, 20, 22, 1.0));
                self.stroke_round(url_box, ctrl_r, 1.0, if url_focused { rgba(ar, ag, ab, 1.0) } else { rgba(255, 255, 255, 0.12) });
                let url_disp = if state.sound_url.is_empty() && !url_focused {
                    "https://example.com/adhan.mp3".to_string()
                } else if url_focused {
                    format!("{}|", state.sound_url)
                } else {
                    state.sound_url.clone()
                };
                self.draw_text(
                    &url_disp,
                    RectF::new(url_box.x + 8.0, url_box.y, url_box.w - 16.0, url_box.h),
                    &self.fmt_small,
                    if state.sound_url.is_empty() && !url_focused { rgba(120, 120, 128, 1.0) } else { rgba(242, 242, 244, 1.0) },
                );
                state.hits.push(HitRegion {
                    rect: url_box,
                    action: ControlAction::FocusField(TextFieldId::SoundUrl),
                    cursor_ibeam: true,
                });
                let dl_lbl = if state.url_downloading { "Saving\u{2026}" } else { "Download" };
                self.draw_button(state, RectF::new(ru.right() - 104.0, ru.y + row_h * 0.5 - 14.0, 88.0, 28.0), dl_lbl, false, ControlAction::DownloadSoundUrl);
                cy += row_h;

                let r4 = RectF::new(c1.x, cy, col_w, row_h);
                self.draw_row_labels(state, r4, "not-vol", "Audio volume", "Independent volume for salahdesk reminder audio.", 220.0);
                let v_lbl = format!("{}%", state.settings.adhan_volume);
                self.draw_slider(state, r4.right() - 210.0, r4.y + row_h * 0.5, 140.0, state.settings.adhan_volume, 10, 100, &v_lbl, ControlAction::DragAdhanVolume);
                cy += row_h;

                self.draw_toggle_row(state, c1.x, cy, col_w, row_h, "not-quiet", "Quiet hours", "Silence audio alerts during overnight Do Not Disturb hours.", state.settings.quiet_hours_enabled, ControlAction::ToggleQuietHours);
                y += c1.h + 22.0;

                self.draw_section_heading(col_x, y, col_w, "Prayer Alerts");
                y += 26.0;
                let alert_rh = 44.0;
                let c2 = RectF::new(col_x, y, col_w, alert_rh * 6.0);
                self.draw_card_uniform(state, c2, 6, alert_rh);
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
                self.draw_section_heading(col_x, y, col_w, "Performance & Memory");
                y += 26.0;
                let c1 = RectF::new(col_x, y, col_w, row_h * 5.0);
                self.draw_card_uniform(state, c1, 5, row_h);
                self.draw_toggle_row(state, c1.x, y, col_w, row_h, "adv-hw", "Hardware acceleration", "Prefer GPU-accelerated Direct2D rendering and crisp DirectWrite text.", state.settings.hardware_acceleration, ControlAction::ToggleHwAccel);
                self.draw_toggle_row(state, c1.x, y + row_h, col_w, row_h, "adv-dwm", "DWM rounded window frame", "Use native Windows 11 rounded corners via DwmSetWindowAttribute.", state.settings.dwm_rounded_corners, ControlAction::ToggleDwmCorners);
                self.draw_toggle_row(state, c1.x, y + row_h * 2.0, col_w, row_h, "adv-trim", "Auto-trim idle working set", "Trim working set after paints and idle ticks for minimal RAM usage.", state.settings.trim_memory_idle, ControlAction::ToggleTrimMemory);
                let r3 = RectF::new(c1.x, y + row_h * 3.0, col_w, row_h);
                self.draw_row_labels(state, r3, "adv-trimnow", "Trim memory now", "Release unused working set pages immediately.", 150.0);
                self.draw_button(state, RectF::new(r3.right() - 140.0, r3.y + row_h * 0.5 - 14.0, 124.0, 28.0), "Trim RAM now", false, ControlAction::TrimMemoryNow);
                let r4 = RectF::new(c1.x, y + row_h * 4.0, col_w, row_h);
                self.draw_row_labels(state, r4, "adv-tour", "Welcome tutorial", "Replay the 4-step getting-started overview anytime.", 150.0);
                self.draw_button(state, RectF::new(r4.right() - 140.0, r4.y + row_h * 0.5 - 14.0, 124.0, 28.0), "Show tutorial", false, ControlAction::OpenTutorial);
                y += c1.h + 22.0;

                self.draw_section_heading(col_x, y, col_w, "Storage & Data");
                y += 26.0;
                let c2 = RectF::new(col_x, y, col_w, row_h * 3.0);
                self.draw_card_uniform(state, c2, 3, row_h);
                self.draw_toggle_row(state, c2.x, y, col_w, row_h, "adv-port", "Portable configuration mode", "Save salahdesk.json beside salahdesk.exe instead of AppData.", state.settings.portable_config_mode, ControlAction::TogglePortableConfig);
                self.draw_toggle_row(state, c2.x, y + row_h, col_w, row_h, "adv-log", "Write diagnostic logs", "Log schedule recalculations locally for troubleshooting.", state.settings.diagnostic_logging, ControlAction::ToggleLogging);
                let s2 = RectF::new(c2.x, y + row_h * 2.0, col_w, row_h);
                self.draw_row_labels(state, s2, "adv-reset", "Restore factory defaults", "Reset all saved settings back to initial defaults.", 150.0);
                self.draw_button(state, RectF::new(s2.right() - 140.0, s2.y + row_h * 0.5 - 14.0, 124.0, 28.0), "Restore defaults", true, ControlAction::ResetDefaults);
                y += c2.h + 36.0;
            }
        }

        let content_total_h = y + state.scroll_y - TITLEBAR_H;
        state.max_scroll_y = (content_total_h - content_area.h).max(0.0);
        if state.scroll_y > state.max_scroll_y {
            state.scroll_y = state.max_scroll_y;
        }

        self.rt.PopAxisAlignedClip();

        // 4. First-run compact 4-step onboarding modal overlay
        if state.onboarding_open {
            // Clear underlying hits so clicks never leak through the modal scrim.
            state.hits.clear();
            state.hits.push(HitRegion { rect: min_r, action: ControlAction::MinimizeWindow, cursor_ibeam: false });
            state.hits.push(HitRegion { rect: max_r, action: ControlAction::MaximizeWindow, cursor_ibeam: false });
            state.hits.push(HitRegion { rect: cls_r, action: ControlAction::CloseWindow, cursor_ibeam: false });

            self.fill_rect(RectF::new(0.0, TITLEBAR_H, width, height - TITLEBAR_H), rgba(0, 0, 0, 0.62));
            let mw = 480.0f32.min(width - 48.0);
            let mh = 310.0f32.min(height - TITLEBAR_H - 40.0);
            let mx = (width - mw) * 0.5;
            let my = TITLEBAR_H + ((height - TITLEBAR_H) - mh) * 0.5;
            let modal = RectF::new(mx, my, mw, mh);

            self.fill_round(modal, 12.0, rgba(34, 34, 37, 1.0));
            self.stroke_round(modal, 12.0, 1.0, rgba(255, 255, 255, 0.12));

            let step = state.onboarding_step.min(3);
            let (badge_rgb, heading, body, tip) = match step {
                0 => (
                    (ar, ag, ab),
                    "Welcome to salahdesk",
                    "A lightweight, native Windows prayer timer pinned to your desktop layer so pressing Win+D keeps your schedule visible without staying on top of apps.",
                    "Tip: Drag the widget anywhere, right-click for quick actions, or double-click to open Settings.",
                ),
                1 => (
                    (14, 165, 233),
                    "Location & Automatic Time",
                    "Choose from 14 city presets and 12 calculation methods (MWL, ISNA, Makkah, Egypt, Diyanet, and more). Windows timezone and DST stay synced automatically.",
                    "Tip: Fine-tune individual prayer offsets or switch to manual UTC offsets inside Location.",
                ),
                2 => (
                    (139, 92, 246),
                    "Theme & Liquid Glass",
                    "Personalize your widget with Searchify-inspired dark surfaces, 12 accent colors, vertical/horizontal/compact layouts, and optional wallpaper-refracted Liquid Glass.",
                    "Tip: Liquid Glass caches one optical bitmap for near-zero idle GPU and minimal RAM usage.",
                ),
                _ => (
                    (16, 185, 129),
                    "Adhan Audio Ready Out of the Box",
                    "Your classic default Adhan MP3 is embedded right inside salahdesk—plus 4 built-in chimes, local .mp3/.wav browsing, and direct web URL downloads.",
                    "Tip: Head to Notifications anytime to preview sounds, adjust volume, or set quiet hours.",
                ),
            };

            let badge = RectF::new(mx + 26.0, my + 24.0, 36.0, 36.0);
            self.fill_round(badge, 9.0, rgba(badge_rgb.0, badge_rgb.1, badge_rgb.2, 0.20));
            self.stroke_round(badge, 9.0, 1.0, rgba(badge_rgb.0, badge_rgb.1, badge_rgb.2, 0.50));
            self.draw_text(
                &format!("{}", step + 1),
                badge,
                &self.fmt_body_center,
                rgba(255, 255, 255, 1.0),
            );
            self.draw_text(
                &format!("Step {} of 4", step + 1),
                RectF::new(mx + 74.0, my + 24.0, mw - 100.0, 16.0),
                &self.fmt_small,
                rgba(156, 156, 166, 1.0),
            );
            self.draw_text(
                heading,
                RectF::new(mx + 74.0, my + 39.0, mw - 100.0, 26.0),
                &self.fmt_page_heading,
                rgba(246, 246, 248, 1.0),
            );

            self.draw_line(mx + 26.0, my + 78.0, modal.right() - 26.0, my + 78.0, 1.0, rgba(255, 255, 255, 0.06));
            self.draw_text(
                body,
                RectF::new(mx + 26.0, my + 96.0, mw - 52.0, 82.0),
                &self.fmt_desc,
                rgba(222, 222, 228, 1.0),
            );
            let tip_box = RectF::new(mx + 26.0, my + 184.0, mw - 52.0, 44.0);
            self.fill_round(tip_box, 7.0, rgba(255, 255, 255, 0.04));
            self.stroke_round(tip_box, 7.0, 1.0, rgba(255, 255, 255, 0.06));
            self.draw_text(
                tip,
                RectF::new(tip_box.x + 12.0, tip_box.y + 8.0, tip_box.w - 24.0, tip_box.h - 14.0),
                &self.fmt_desc,
                rgba(164, 164, 174, 1.0),
            );

            // Step indicator dots
            for i in 0..4 {
                let dx = modal.x + mw * 0.5 - 24.0 + i as f32 * 16.0;
                let dy = modal.bottom() - 62.0;
                let dot_col = if i == step { rgba(ar, ag, ab, 1.0) } else { rgba(255, 255, 255, 0.18) };
                self.fill_round(RectF::new(dx, dy, if i == step { 14.0 } else { 6.0 }, 6.0), 3.0, dot_col);
            }

            self.draw_line(mx + 1.0, modal.bottom() - 50.0, modal.right() - 1.0, modal.bottom() - 50.0, 1.0, rgba(255, 255, 255, 0.06));
            self.draw_button(state, RectF::new(mx + 20.0, modal.bottom() - 39.0, 68.0, 28.0), "Skip", false, ControlAction::OnboardingDismiss);
            if step > 0 {
                self.draw_button(state, RectF::new(modal.right() - 196.0, modal.bottom() - 39.0, 74.0, 28.0), "Back", false, ControlAction::OnboardingBack);
            }
            let next_btn = RectF::new(modal.right() - 114.0, modal.bottom() - 39.0, 94.0, 28.0);
            let next_hov = next_btn.contains(state.hover_pos.0, state.hover_pos.1);
            self.fill_round(next_btn, state.settings.control_radius(), rgba(ar, ag, ab, if next_hov { 0.90 } else { 1.0 }));
            self.draw_text(
                if step == 3 { "Get Started" } else { "Next" },
                next_btn,
                &self.fmt_body_center,
                rgba(255, 255, 255, 1.0),
            );
            state.hits.push(HitRegion {
                rect: next_btn,
                action: if step == 3 { ControlAction::OnboardingDismiss } else { ControlAction::OnboardingNext },
                cursor_ibeam: false,
            });
        }

        if let Some((msg, _)) = &state.toast {
            let tw = (msg.len() as f32 * 6.8 + 36.0).clamp(180.0, 440.0);
            let tr = RectF::new((width - tw) * 0.5, height - 52.0, tw, 32.0);
            self.fill_round(tr, state.settings.control_radius(), rgba(44, 44, 50, 0.96));
            self.stroke_round(tr, state.settings.control_radius(), 1.0, rgba(255, 255, 255, 0.14));
            self.draw_text(msg, tr, &self.fmt_small_center, rgba(246, 246, 248, 1.0));
        }

        self.rt.EndDraw(None, None)
    }

    pub unsafe fn render_widget_window(
        &mut self,
        hwnd: HWND,
        w_px: u32,
        h_px: u32,
        dpi: f32,
        settings: &Settings,
        width: f32,
        height: f32,
    ) -> Result<()> {
        self.sync_widget_formats(settings);

        let st = GetLocalTime();
        let schedule = self.get_cached_schedule(settings, &st);
        self.last_widget_sig = Some(self.compute_sig(settings, &st));

        let [ar, ag, ab] = settings.accent_rgb;
        let [br, bg_g, bb] = settings.widget_bg_rgb;
        let [sr, sg, sb] = settings.widget_border_rgb;
        let pad = settings.widget_padding.clamp(6, 28) as f32;
        let gap = settings.widget_item_spacing.clamp(0, 14) as f32;
        let radius = settings.widget_corner_radius.clamp(0, 24) as f32;
        let scale = (settings.widget_text_scale as f32 / 100.0).clamp(0.75, 1.40);
        let tracking = settings.widget_letter_spacing as f32 / 10.0;
        let is_glass = settings.surface_style == SurfaceStyle::LiquidGlass;
        let outer_rect = RectF::new(0.0, 0.0, width.max(1.0), height.max(1.0));

        if is_glass {
            self.ensure_glass_bitmap(hwnd, w_px, h_px, dpi, settings);
            if self.glass_bitmap.is_none() {
                self.ensure_glass_cache(width, height, settings);
            } else {
                self.glass_cache = None;
            }
        } else {
            self.release_glass_cache();
        }

        self.rt.BeginDraw();
        // Clear to fully transparent so DWM backdrop / optical glass mask stays crisp.
        self.rt.Clear(Some(&rgba(0, 0, 0, 0.0)));

        match settings.surface_style {
            SurfaceStyle::LiquidGlass => {
                let rim_f = settings.glass_rim_intensity.clamp(0, 100) as f32 / 100.0;

                if let Some((_, ref bmp)) = self.glass_bitmap {
                    // Single cached blit: genuine refracted + blurred wallpaper bitmap (0% idle shader cost)
                    self.rt.DrawBitmap(
                        bmp,
                        Some(&to_d2d_rect(outer_rect)),
                        1.0,
                        D2D1_BITMAP_INTERPOLATION_MODE_LINEAR,
                        None,
                    );
                } else {
                    // Fallback when no wallpaper file is active (e.g. solid desktop color)
                    let frost_tint = match settings.glass_blur_preset {
                        GlassBlurPreset::Subtle => -0.08,
                        GlassBlurPreset::Clear => 0.0,
                        GlassBlurPreset::Frosted => 0.14,
                    };
                    let tint_alpha = (settings.glass_tint_opacity.clamp(5, 90) as f32 / 100.0
                        + frost_tint)
                        .clamp(0.05, 0.92);
                    self.fill_round(outer_rect, radius, rgba(br, bg_g, bb, tint_alpha));
                    if let Some(cache) = &self.glass_cache {
                        let outer_rr = D2D1_ROUNDED_RECT {
                            rect: to_d2d_rect(outer_rect),
                            radiusX: radius,
                            radiusY: radius,
                        };
                        self.rt.FillRoundedRectangle(&outer_rr, &cache.sheen_brush);
                        let inner_rect = RectF::new(1.5, 1.5, (width - 3.0).max(1.0), (height - 3.0).max(1.0));
                        let inner_rr = D2D1_ROUNDED_RECT {
                            rect: to_d2d_rect(inner_rect),
                            radiusX: (radius - 1.5).max(0.0),
                            radiusY: (radius - 1.5).max(0.0),
                        };
                        self.rt.DrawRoundedRectangle(&inner_rr, &cache.rim_brush, 1.0, None);
                    }
                }

                // Crisp outer hairline or user-configured border
                if settings.widget_border_enabled && settings.widget_border_thickness > 0 {
                    let bw = settings.widget_border_thickness.clamp(0, 4) as f32;
                    let inset = bw * 0.5;
                    self.stroke_round(
                        RectF::new(inset, inset, (width - bw).max(1.0), (height - bw).max(1.0)),
                        (radius - inset).max(0.0),
                        bw,
                        rgba(sr, sg, sb, 0.28 + rim_f * 0.14),
                    );
                } else {
                    self.stroke_round(
                        RectF::new(0.5, 0.5, (width - 1.0).max(1.0), (height - 1.0).max(1.0)),
                        (radius - 0.5).max(0.0),
                        0.85,
                        rgba(255, 255, 255, 0.12 + rim_f * 0.18),
                    );
                }
            }
            SurfaceStyle::Blur | SurfaceStyle::Solid => {
                let surface_alpha = settings.widget_opacity.clamp(20, 100) as f32 / 100.0;
                self.fill_round(outer_rect, radius, rgba(br, bg_g, bb, surface_alpha));
                if settings.widget_border_enabled && settings.widget_border_thickness > 0 {
                    let bw = settings.widget_border_thickness.clamp(0, 4) as f32;
                    let inset = bw * 0.5;
                    self.stroke_round(
                        RectF::new(inset, inset, (width - bw).max(1.0), (height - bw).max(1.0)),
                        (radius - inset).max(0.0),
                        bw,
                        rgba(sr, sg, sb, 0.24),
                    );
                }
            }
        }

        let next_idx = schedule.next_index;
        let next_name = PRAYER_NAMES[next_idx];
        let next_time = format_minutes(schedule.minutes[next_idx], settings.clock_format);
        let cd = format_countdown(schedule.countdown_seconds, settings.show_seconds);

        match settings.widget_layout {
            WidgetLayout::Compact => {
                let cy = height * 0.5;
                let mut x = pad;
                if settings.show_prayer_icons {
                    self.draw_prayer_icon(
                        next_idx,
                        x + 8.0 * scale,
                        cy,
                        15.0 * scale,
                        rgba(ar, ag, ab, 1.0),
                    );
                    x += 22.0 * scale;
                } else {
                    self.brush.SetColor(&rgba(ar, ag, ab, 1.0));
                    self.rt.FillEllipse(
                        &D2D1_ELLIPSE {
                            point: D2D_POINT_2F { x: x + 4.0, y: cy },
                            radiusX: 4.0,
                            radiusY: 4.0,
                        },
                        &self.brush,
                    );
                    x += 14.0;
                }
                if settings.show_prayer_names {
                    let name_w = if settings.show_arabic_names {
                        126.0 * scale
                    } else {
                        74.0 * scale
                    };
                    let lbl = if settings.show_arabic_names {
                        format!("{} {}", next_name, PRAYER_ARABIC[next_idx])
                    } else {
                        next_name.to_string()
                    };
                    self.draw_w_text(
                        &lbl,
                        RectF::new(x, 0.0, (name_w - 4.0).max(36.0), height),
                        &self.fmt_w_body,
                        rgba(255, 255, 255, 1.0),
                        tracking,
                        is_glass,
                    );
                    x += name_w;
                }
                self.draw_w_text(
                    &next_time,
                    RectF::new(x, 0.0, 78.0 * scale, height),
                    &self.fmt_w_body,
                    rgba(ar, ag, ab, 1.0),
                    tracking,
                    is_glass,
                );
                if settings.show_countdown {
                    self.draw_w_text(
                        &format!("in {}", cd),
                        RectF::new(width - pad - 108.0 * scale, 0.0, 108.0 * scale, height),
                        &self.fmt_w_small_right,
                        rgba(206, 212, 224, 1.0),
                        tracking,
                        is_glass,
                    );
                }
                return self.rt.EndDraw(None, None);
            }
            WidgetLayout::Horizontal => {
                let mut cur_x = pad;
                if settings.show_city_header || settings.show_countdown {
                    let block_w = 116.0 * scale;
                    if settings.show_city_header {
                        self.draw_w_text(
                            &settings.city_name,
                            RectF::new(cur_x, pad, block_w, 18.0 * scale),
                            &self.fmt_w_city,
                            rgba(200, 206, 218, 1.0),
                            tracking,
                            is_glass,
                        );
                    }
                    if settings.show_countdown {
                        let cd_y = if settings.show_city_header {
                            pad + 20.0 * scale
                        } else {
                            pad + 4.0 * scale
                        };
                        self.draw_w_text(
                            &format!("Next: {}", cd),
                            RectF::new(cur_x, cd_y, block_w, 20.0 * scale),
                            &self.fmt_w_body,
                            rgba(ar, ag, ab, 1.0),
                            tracking,
                            is_glass,
                        );
                        let bar = RectF::new(cur_x, height - pad - 3.0, block_w, 3.0);
                        self.fill_round(bar, 1.5, rgba(255, 255, 255, 0.14));
                        self.fill_round(
                            RectF::new(bar.x, bar.y, bar.w * schedule.progress, 3.0),
                            1.5,
                            rgba(ar, ag, ab, 1.0),
                        );
                    }
                    cur_x += block_w + 12.0;
                    self.draw_line(
                        cur_x - 6.0,
                        pad,
                        cur_x - 6.0,
                        height - pad,
                        1.0,
                        rgba(255, 255, 255, if is_glass { 0.14 } else { 0.08 }),
                    );
                }

                let rows_count = if settings.show_sunrise_on_widget { 6 } else { 5 };
                let avail_w = (width - cur_x - pad - gap * (rows_count as f32 - 1.0)).max(120.0);
                let cell_w = avail_w / rows_count as f32;
                let cell_h = (height - pad * 2.0).max(32.0);
                for i in 0..6 {
                    if i == 1 && !settings.show_sunrise_on_widget {
                        continue;
                    }
                    let is_next = i == next_idx;
                    let cell_r = RectF::new(cur_x, pad, cell_w, cell_h);
                    if is_next {
                        self.fill_round(cell_r, (radius * 0.55).clamp(4.0, 10.0), rgba(ar, ag, ab, 0.24));
                    }
                    if settings.show_prayer_icons {
                        self.draw_prayer_icon(
                            i,
                            cell_r.x + cell_r.w * 0.5,
                            cell_r.y + 11.0 * scale,
                            13.5 * scale,
                            if is_next {
                                rgba(ar, ag, ab, 1.0)
                            } else {
                                rgba(196, 202, 214, 1.0)
                            },
                        );
                    }
                    if settings.show_prayer_names {
                        let lbl = if settings.show_arabic_names {
                            format!("{} {}", PRAYER_NAMES[i], PRAYER_ARABIC[i])
                        } else {
                            PRAYER_NAMES[i].to_string()
                        };
                        let name_y = if settings.show_prayer_icons {
                            cell_r.y + 22.0 * scale
                        } else {
                            cell_r.y + 5.0 * scale
                        };
                        self.draw_w_text(
                            &lbl,
                            RectF::new(cell_r.x + 3.0, name_y, (cell_w - 6.0).max(20.0), 19.0 * scale),
                            &self.fmt_w_small_center,
                            if is_next {
                                rgba(255, 255, 255, 1.0)
                            } else {
                                rgba(212, 218, 228, 1.0)
                            },
                            tracking,
                            is_glass,
                        );
                    }
                    let tstr = format_minutes(schedule.minutes[i], settings.clock_format);
                    self.draw_w_text(
                        &tstr,
                        RectF::new(cell_r.x + 2.0, cell_r.bottom() - 20.0 * scale, (cell_w - 4.0).max(20.0), 18.0 * scale),
                        &self.fmt_w_small_center,
                        if is_next {
                            rgba(ar, ag, ab, 1.0)
                        } else {
                            rgba(186, 192, 204, 1.0)
                        },
                        tracking,
                        is_glass,
                    );
                    cur_x += cell_w + gap;
                }
                return self.rt.EndDraw(None, None);
            }
            WidgetLayout::Vertical => {
                let mut cur_y = pad;
                let inner_w = (width - pad * 2.0).max(80.0);

                if settings.show_city_header {
                    self.draw_w_text(
                        &settings.city_name,
                        RectF::new(pad, cur_y, inner_w - 22.0, 18.0 * scale),
                        &self.fmt_w_city,
                        rgba(200, 206, 218, 1.0),
                        tracking,
                        is_glass,
                    );
                    self.draw_w_text(
                        "\u{22EE}",
                        RectF::new(width - pad - 18.0, cur_y - 2.0, 18.0, 20.0 * scale),
                        &self.fmt_w_body_center,
                        rgba(168, 174, 188, 0.95),
                        0.0,
                        is_glass,
                    );
                    cur_y += 22.0 * scale;
                    self.draw_line(
                        pad,
                        cur_y,
                        width - pad,
                        cur_y,
                        1.0,
                        rgba(255, 255, 255, if is_glass { 0.14 } else { 0.08 }),
                    );
                    cur_y += 6.0 * scale;
                }

                if settings.show_countdown {
                    self.draw_w_text(
                        "Next prayer",
                        RectF::new(pad, cur_y, inner_w * 0.6, 14.0 * scale),
                        &self.fmt_w_small,
                        rgba(182, 188, 202, 1.0),
                        tracking,
                        is_glass,
                    );
                    cur_y += 14.0 * scale;
                    self.draw_w_text(
                        next_name,
                        RectF::new(pad, cur_y, inner_w * 0.6, 26.0 * scale),
                        &self.fmt_w_hero,
                        rgba(255, 255, 255, 1.0),
                        tracking,
                        is_glass,
                    );
                    self.draw_w_text(
                        &cd,
                        RectF::new(width - pad - 102.0 * scale, cur_y + 4.0 * scale, 102.0 * scale, 20.0 * scale),
                        &self.fmt_w_body_right,
                        rgba(ar, ag, ab, 1.0),
                        tracking,
                        is_glass,
                    );
                    cur_y += 30.0 * scale;
                    let bar = RectF::new(pad, cur_y, inner_w, 3.0);
                    self.fill_round(bar, 1.5, rgba(255, 255, 255, 0.14));
                    self.fill_round(
                        RectF::new(bar.x, bar.y, bar.w * schedule.progress, 3.0),
                        1.5,
                        rgba(ar, ag, ab, 1.0),
                    );
                    cur_y += 10.0 * scale;
                }

                let rows_count = if settings.show_sunrise_on_widget { 6.0 } else { 5.0 };
                let avail_h = (height - cur_y - pad - gap * (rows_count - 1.0)).max(rows_count * 18.0);
                let row_h = (avail_h / rows_count).clamp(18.0, 34.0 * scale);
                let highlight_r = (radius * 0.55).clamp(3.0, 8.0);

                for i in 0..6 {
                    if i == 1 && !settings.show_sunrise_on_widget {
                        continue;
                    }
                    let is_next = i == next_idx;
                    let rr = RectF::new(pad - 4.0, cur_y, inner_w + 8.0, row_h);
                    if is_next {
                        self.fill_round(rr, highlight_r, rgba(ar, ag, ab, 0.24));
                    }

                    let mut tx = pad + 4.0;
                    if settings.show_prayer_icons {
                        self.draw_prayer_icon(
                            i,
                            tx + 6.0 * scale,
                            cur_y + row_h * 0.5,
                            13.0 * scale,
                            if is_next {
                                rgba(ar, ag, ab, 1.0)
                            } else {
                                rgba(196, 202, 214, 1.0)
                            },
                        );
                        tx += 20.0 * scale;
                    }

                    if settings.show_prayer_names {
                        let label = if settings.show_arabic_names {
                            format!("{}  {}", PRAYER_NAMES[i], PRAYER_ARABIC[i])
                        } else {
                            PRAYER_NAMES[i].to_string()
                        };
                        self.draw_w_text(
                            &label,
                            RectF::new(tx, cur_y, (width - pad - tx - 72.0 * scale).max(40.0), row_h),
                            &self.fmt_w_small,
                            if is_next {
                                rgba(255, 255, 255, 1.0)
                            } else {
                                rgba(224, 228, 236, 1.0)
                            },
                            tracking,
                            is_glass,
                        );
                    }

                    let tstr = format_minutes(schedule.minutes[i], settings.clock_format);
                    self.draw_w_text(
                        &tstr,
                        RectF::new(width - pad - 82.0 * scale, cur_y, 78.0 * scale, row_h),
                        &self.fmt_w_small_right,
                        if is_next {
                            rgba(255, 255, 255, 1.0)
                        } else {
                            rgba(186, 192, 204, 1.0)
                        },
                        tracking,
                        is_glass,
                    );
                    cur_y += row_h + gap;
                }

                self.rt.EndDraw(None, None)
            }
        }
    }
}
