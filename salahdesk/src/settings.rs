use serde::{Deserialize, Serialize};
use std::fs;
use std::path::PathBuf;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum PageId {
    General,
    PrayerTimes,
    Appearance,
    Location,
    DesktopMode,
    Notifications,
    Advanced,
}

impl PageId {
    pub const ALL: [PageId; 7] = [
        PageId::General,
        PageId::PrayerTimes,
        PageId::Appearance,
        PageId::Location,
        PageId::DesktopMode,
        PageId::Notifications,
        PageId::Advanced,
    ];

    pub fn title(self) -> &'static str {
        match self {
            PageId::General => "General",
            PageId::PrayerTimes => "Prayer Times",
            PageId::Appearance => "Appearance",
            PageId::Location => "Location",
            PageId::DesktopMode => "Desktop Mode",
            PageId::Notifications => "Notifications",
            PageId::Advanced => "Advanced",
        }
    }

    pub fn description(self) -> &'static str {
        match self {
            PageId::General => "Startup, clock format, Hijri date, and language",
            PageId::PrayerTimes => "Calculation method, Asr rule, and minute offsets",
            PageId::Appearance => "Accent color, typography, background, border, and content",
            PageId::Location => "City preset, coordinates, timezone, and Qibla",
            PageId::DesktopMode => "Layout, spacing, desktop placement, snap, and lock",
            PageId::Notifications => "Reminders, audio volume, quiet hours, and alerts",
            PageId::Advanced => "Rendering, memory trimming, persistence, and reset",
        }
    }

    pub fn icon_rgb(self) -> (u8, u8, u8) {
        match self {
            PageId::General => (94, 102, 115),
            PageId::PrayerTimes => (16, 185, 129),
            PageId::Appearance => (139, 92, 246),
            PageId::Location => (14, 165, 233),
            PageId::DesktopMode => (245, 158, 11),
            PageId::Notifications => (239, 68, 68),
            PageId::Advanced => (100, 116, 139),
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum CalculationMethod {
    Mwl,
    Isna,
    Egypt,
    Makkah,
    Karachi,
    Tehran,
    Jafari,
}

impl CalculationMethod {
    pub const ALL: [CalculationMethod; 7] = [
        Self::Mwl,
        Self::Isna,
        Self::Egypt,
        Self::Makkah,
        Self::Karachi,
        Self::Tehran,
        Self::Jafari,
    ];

    pub fn label(self) -> &'static str {
        match self {
            Self::Mwl => "Muslim World League",
            Self::Isna => "ISNA (North America)",
            Self::Egypt => "Egyptian General Auth.",
            Self::Makkah => "Umm al-Qura (Makkah)",
            Self::Karachi => "University of Karachi",
            Self::Tehran => "University of Tehran",
            Self::Jafari => "Shia Ithna-Ashari",
        }
    }

    pub fn cycle_next(self) -> Self {
        let idx = Self::ALL.iter().position(|&m| m == self).unwrap_or(0);
        Self::ALL[(idx + 1) % Self::ALL.len()]
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum AsrMethod {
    Shafi,
    Hanafi,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum HighLatitudeRule {
    AngleBased,
    MiddleOfNight,
    SeventhOfNight,
    None,
}

impl HighLatitudeRule {
    pub const ALL: [HighLatitudeRule; 4] = [
        Self::AngleBased,
        Self::MiddleOfNight,
        Self::SeventhOfNight,
        Self::None,
    ];

    pub fn label(self) -> &'static str {
        match self {
            Self::AngleBased => "Angle-based",
            Self::MiddleOfNight => "Middle of night",
            Self::SeventhOfNight => "One-seventh",
            Self::None => "None",
        }
    }

    pub fn cycle_next(self) -> Self {
        let idx = Self::ALL.iter().position(|&r| r == self).unwrap_or(0);
        Self::ALL[(idx + 1) % Self::ALL.len()]
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum ClockFormat {
    Hour12,
    Hour24,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum BackdropMaterial {
    Mica,
    Acrylic,
    Solid,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum DensityMode {
    Comfortable,
    Compact,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum WidgetLayout {
    Vertical,
    Horizontal,
    Compact,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum FontWeightOpt {
    Light,
    Normal,
    Medium,
    SemiBold,
    Bold,
}

impl FontWeightOpt {
    pub const ALL: [FontWeightOpt; 5] = [
        Self::Light,
        Self::Normal,
        Self::Medium,
        Self::SemiBold,
        Self::Bold,
    ];

    pub fn label(self) -> &'static str {
        match self {
            Self::Light => "Light",
            Self::Normal => "Normal",
            Self::Medium => "Medium",
            Self::SemiBold => "SemiBold",
            Self::Bold => "Bold",
        }
    }

    pub fn cycle_next(self) -> Self {
        let idx = Self::ALL.iter().position(|&w| w == self).unwrap_or(2);
        Self::ALL[(idx + 1) % Self::ALL.len()]
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum ScreenCorner {
    TopLeft,
    TopRight,
    BottomLeft,
    BottomRight,
}

impl ScreenCorner {
    pub const ALL: [ScreenCorner; 4] = [
        Self::TopLeft,
        Self::TopRight,
        Self::BottomLeft,
        Self::BottomRight,
    ];

    pub fn label(self) -> &'static str {
        match self {
            Self::TopLeft => "Top left",
            Self::TopRight => "Top right",
            Self::BottomLeft => "Bottom left",
            Self::BottomRight => "Bottom right",
        }
    }

    pub fn cycle_next(self) -> Self {
        let idx = Self::ALL.iter().position(|&c| c == self).unwrap_or(0);
        Self::ALL[(idx + 1) % Self::ALL.len()]
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub struct PrayerOffsets {
    pub fajr: i32,
    pub sunrise: i32,
    pub dhuhr: i32,
    pub asr: i32,
    pub maghrib: i32,
    pub isha: i32,
}

impl Default for PrayerOffsets {
    fn default() -> Self {
        Self {
            fajr: 0,
            sunrise: 0,
            dhuhr: 0,
            asr: 0,
            maghrib: 0,
            isha: 0,
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub struct PrayerAlerts {
    pub fajr: bool,
    pub sunrise: bool,
    pub dhuhr: bool,
    pub asr: bool,
    pub maghrib: bool,
    pub isha: bool,
}

impl Default for PrayerAlerts {
    fn default() -> Self {
        Self {
            fajr: true,
            sunrise: false,
            dhuhr: true,
            asr: true,
            maghrib: true,
            isha: true,
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(default)]
pub struct Settings {
    // General
    pub launch_at_startup: bool,
    pub clock_format: ClockFormat,
    pub show_seconds: bool,
    pub show_hijri_date: bool,
    pub language_index: usize,

    // Prayer Times
    pub calculation_method: CalculationMethod,
    pub asr_method: AsrMethod,
    pub high_latitude_rule: HighLatitudeRule,
    pub hijri_offset_days: i32,
    pub offsets: PrayerOffsets,

    // Appearance — Global & Accent
    pub accent_rgb: [u8; 3],
    pub backdrop_material: BackdropMaterial,
    pub density: DensityMode,
    pub ui_scale: i32,

    // Appearance — Widget Typography
    pub font_family_index: usize,
    pub widget_text_scale: i32,
    pub widget_font_weight: FontWeightOpt,
    pub widget_letter_spacing: i32, // tenths of px: -5..=30 => -0.5..=3.0

    // Appearance — Widget Surface & Border
    pub widget_bg_rgb: [u8; 3],
    pub widget_opacity: i32,
    pub widget_border_enabled: bool,
    pub widget_border_thickness: i32, // 0..=4 px
    pub widget_border_rgb: [u8; 3],
    pub widget_blur_enabled: bool,

    // Appearance — Widget Content Toggles
    pub show_city_header: bool,
    pub show_countdown: bool,
    pub show_prayer_names: bool,
    pub show_arabic_names: bool,
    pub show_prayer_icons: bool,
    pub show_sunrise_on_widget: bool,

    // Location
    pub city_index: usize,
    pub city_name: String,
    pub country_name: String,
    pub latitude: f64,
    pub longitude: f64,
    pub elevation_meters: i32,
    pub timezone_offset_hours: i32,

    // Desktop Mode — Layout, Spacing & Positioning
    pub show_widget: bool,
    pub widget_layout: WidgetLayout,
    pub widget_padding: i32,       // 6..=28 px
    pub widget_corner_radius: i32, // 0..=24 px
    pub widget_item_spacing: i32,  // 0..=14 px
    pub snap_to_edges: bool,
    pub lock_position: bool,
    pub screen_corner: ScreenCorner,
    pub edge_margin_px: i32,
    pub widget_pos: Option<[i32; 2]>,

    // Notifications
    pub notifications_enabled: bool,
    pub lead_time_minutes: i32,
    pub play_adhan_audio: bool,
    pub adhan_volume: i32,
    pub quiet_hours_enabled: bool,
    pub toast_duration_seconds: i32,
    pub alerts: PrayerAlerts,

    // Advanced
    pub hardware_acceleration: bool,
    pub dwm_rounded_corners: bool,
    pub trim_memory_idle: bool,
    pub portable_config_mode: bool,
    pub diagnostic_logging: bool,
}

impl Default for Settings {
    fn default() -> Self {
        Self {
            launch_at_startup: true,
            clock_format: ClockFormat::Hour12,
            show_seconds: false,
            show_hijri_date: true,
            language_index: 0,

            calculation_method: CalculationMethod::Mwl,
            asr_method: AsrMethod::Shafi,
            high_latitude_rule: HighLatitudeRule::AngleBased,
            hijri_offset_days: 0,
            offsets: PrayerOffsets::default(),

            accent_rgb: [0, 120, 212],
            backdrop_material: BackdropMaterial::Mica,
            density: DensityMode::Comfortable,
            ui_scale: 100,

            font_family_index: 0,
            widget_text_scale: 100,
            widget_font_weight: FontWeightOpt::Medium,
            widget_letter_spacing: 0,

            widget_bg_rgb: [22, 25, 31],
            widget_opacity: 92,
            widget_border_enabled: true,
            widget_border_thickness: 1,
            widget_border_rgb: [255, 255, 255],
            widget_blur_enabled: false,

            show_city_header: true,
            show_countdown: true,
            show_prayer_names: true,
            show_arabic_names: true,
            show_prayer_icons: true,
            show_sunrise_on_widget: true,

            city_index: 0,
            city_name: "London".to_string(),
            country_name: "United Kingdom".to_string(),
            latitude: 51.5072,
            longitude: -0.1276,
            elevation_meters: 11,
            timezone_offset_hours: 0,

            show_widget: true,
            widget_layout: WidgetLayout::Vertical,
            widget_padding: 14,
            widget_corner_radius: 12,
            widget_item_spacing: 4,
            snap_to_edges: true,
            lock_position: false,
            screen_corner: ScreenCorner::BottomRight,
            edge_margin_px: 24,
            widget_pos: None,

            notifications_enabled: true,
            lead_time_minutes: 10,
            play_adhan_audio: true,
            adhan_volume: 65,
            quiet_hours_enabled: false,
            toast_duration_seconds: 8,
            alerts: PrayerAlerts::default(),

            hardware_acceleration: true,
            dwm_rounded_corners: true,
            trim_memory_idle: true,
            portable_config_mode: false,
            diagnostic_logging: false,
        }
    }
}

pub const ACCENT_SWATCHES: [[u8; 3]; 7] = [
    [0, 120, 212],   // Windows Blue
    [10, 132, 255],  // Sky Blue
    [16, 185, 129],  // Emerald
    [20, 184, 166],  // Teal
    [217, 119, 6],   // Amber
    [99, 102, 241],  // Indigo
    [225, 29, 72],   // Rose
];

pub const BG_SWATCHES: [[u8; 3]; 6] = [
    [22, 25, 31],
    [18, 18, 20],
    [12, 16, 24],
    [20, 26, 24],
    [28, 24, 30],
    [32, 32, 36],
];

pub const BORDER_SWATCHES: [[u8; 3]; 6] = [
    [255, 255, 255],
    [0, 120, 212],
    [16, 185, 129],
    [139, 92, 246],
    [245, 158, 11],
    [82, 82, 92],
];

pub const FONT_FAMILIES: [&str; 8] = [
    "Segoe UI Variable Text",
    "Segoe UI",
    "Cascadia Mono",
    "Consolas",
    "Calibri",
    "Arial",
    "Tahoma",
    "Georgia",
];

pub const LANGUAGES: [&str; 6] = [
    "English (US)",
    "Arabic",
    "Turkish",
    "Urdu",
    "Indonesian",
    "French",
];

pub struct CityPreset {
    pub city: &'static str,
    pub country: &'static str,
    pub lat: f64,
    pub lon: f64,
    pub elev: i32,
    pub tz: i32,
    pub method: CalculationMethod,
}

pub const CITY_PRESETS: [CityPreset; 10] = [
    CityPreset { city: "London", country: "United Kingdom", lat: 51.5072, lon: -0.1276, elev: 11, tz: 0, method: CalculationMethod::Mwl },
    CityPreset { city: "Makkah", country: "Saudi Arabia", lat: 21.4225, lon: 39.8262, elev: 277, tz: 3, method: CalculationMethod::Makkah },
    CityPreset { city: "Madinah", country: "Saudi Arabia", lat: 24.4672, lon: 39.6112, elev: 608, tz: 3, method: CalculationMethod::Makkah },
    CityPreset { city: "Istanbul", country: "Turkey", lat: 41.0082, lon: 28.9784, elev: 40, tz: 3, method: CalculationMethod::Mwl },
    CityPreset { city: "Cairo", country: "Egypt", lat: 30.0444, lon: 31.2357, elev: 23, tz: 2, method: CalculationMethod::Egypt },
    CityPreset { city: "Dubai", country: "UAE", lat: 25.2048, lon: 55.2708, elev: 5, tz: 4, method: CalculationMethod::Makkah },
    CityPreset { city: "Karachi", country: "Pakistan", lat: 24.8607, lon: 67.0011, elev: 8, tz: 5, method: CalculationMethod::Karachi },
    CityPreset { city: "Jakarta", country: "Indonesia", lat: -6.2088, lon: 106.8456, elev: 8, tz: 7, method: CalculationMethod::Mwl },
    CityPreset { city: "New York", country: "United States", lat: 40.7128, lon: -74.0060, elev: 10, tz: -5, method: CalculationMethod::Isna },
    CityPreset { city: "Toronto", country: "Canada", lat: 43.6532, lon: -79.3832, elev: 76, tz: -5, method: CalculationMethod::Isna },
];

pub fn rgb_to_hex(rgb: [u8; 3]) -> String {
    format!("#{:02X}{:02X}{:02X}", rgb[0], rgb[1], rgb[2])
}

pub fn parse_hex_rgb(input: &str) -> Option<[u8; 3]> {
    let s = input.trim().trim_start_matches('#');
    if s.len() != 6 {
        return None;
    }
    let r = u8::from_str_radix(&s[0..2], 16).ok()?;
    let g = u8::from_str_radix(&s[2..4], 16).ok()?;
    let b = u8::from_str_radix(&s[4..6], 16).ok()?;
    Some([r, g, b])
}

pub fn hsv_to_rgb(h_deg: f32, s: f32, v: f32) -> [u8; 3] {
    let h = ((h_deg % 360.0) + 360.0) % 360.0;
    let c = v * s;
    let x = c * (1.0 - (((h / 60.0) % 2.0) - 1.0).abs());
    let m = v - c;
    let (rf, gf, bf) = match h as i32 {
        0..=59 => (c, x, 0.0),
        60..=119 => (x, c, 0.0),
        120..=179 => (0.0, c, x),
        180..=239 => (0.0, x, c),
        240..=299 => (x, 0.0, c),
        _ => (c, 0.0, x),
    };
    [
        ((rf + m) * 255.0).round().clamp(0.0, 255.0) as u8,
        ((gf + m) * 255.0).round().clamp(0.0, 255.0) as u8,
        ((bf + m) * 255.0).round().clamp(0.0, 255.0) as u8,
    ]
}

pub fn rgb_to_hsv(rgb: [u8; 3]) -> (f32, f32, f32) {
    let r = rgb[0] as f32 / 255.0;
    let g = rgb[1] as f32 / 255.0;
    let b = rgb[2] as f32 / 255.0;
    let max = r.max(g).max(b);
    let min = r.min(g).min(b);
    let d = max - min;
    let h = if d < 0.0001 {
        0.0
    } else if (max - r).abs() < 0.0001 {
        60.0 * (((g - b) / d).rem_euclid(6.0))
    } else if (max - g).abs() < 0.0001 {
        60.0 * (((b - r) / d) + 2.0)
    } else {
        60.0 * (((r - g) / d) + 4.0)
    };
    let s = if max < 0.0001 { 0.0 } else { d / max };
    (h, s, max)
}

impl Settings {
    pub fn config_path(portable: bool) -> PathBuf {
        if portable {
            if let Ok(exe) = std::env::current_exe() {
                if let Some(dir) = exe.parent() {
                    return dir.join("salahdesk.json");
                }
            }
        }
        if let Ok(appdata) = std::env::var("APPDATA") {
            return PathBuf::from(appdata).join("salahdesk").join("settings.json");
        }
        PathBuf::from("salahdesk.json")
    }

    pub fn load() -> Self {
        let portable_path = Self::config_path(true);
        if portable_path.exists() {
            if let Ok(raw) = fs::read_to_string(&portable_path) {
                if let Ok(s) = serde_json::from_str::<Settings>(&raw) {
                    return s;
                }
            }
        }
        let path = Self::config_path(false);
        if let Ok(raw) = fs::read_to_string(&path) {
            if let Ok(s) = serde_json::from_str::<Settings>(&raw) {
                return s;
            }
        }
        Self::default()
    }

    pub fn save(&self) {
        let path = Self::config_path(self.portable_config_mode);
        if let Some(parent) = path.parent() {
            let _ = fs::create_dir_all(parent);
        }
        if let Ok(json) = serde_json::to_string_pretty(self) {
            let tmp = path.with_extension("json.tmp");
            if fs::write(&tmp, json).is_ok() {
                let _ = fs::rename(&tmp, &path);
            }
        }
    }

    pub fn apply_city_preset(&mut self, index: usize) {
        let idx = index % CITY_PRESETS.len();
        let c = &CITY_PRESETS[idx];
        self.city_index = idx;
        self.city_name = c.city.to_string();
        self.country_name = c.country.to_string();
        self.latitude = c.lat;
        self.longitude = c.lon;
        self.elevation_meters = c.elev;
        self.timezone_offset_hours = c.tz;
        self.calculation_method = c.method;
    }

    pub fn control_radius(&self) -> f32 {
        (self.widget_corner_radius as f32 * 0.5).clamp(2.0, 8.0)
    }

    pub fn card_radius(&self) -> f32 {
        (self.widget_corner_radius as f32 * 0.85).clamp(2.0, 14.0)
    }

    pub fn widget_logical_size(&self) -> (f32, f32) {
        let scale = (self.widget_text_scale as f32 / 100.0).clamp(0.75, 1.40);
        let pad = self.widget_padding.clamp(6, 28) as f32;
        let gap = self.widget_item_spacing.clamp(0, 14) as f32;
        let rows = if self.show_sunrise_on_widget { 6.0 } else { 5.0 };

        match self.widget_layout {
            WidgetLayout::Compact => {
                let h = (pad * 2.0 + 26.0) * scale;
                let w = (if self.show_countdown { 290.0 } else { 200.0 }
                    + if self.show_prayer_icons { 20.0 } else { 0.0 })
                    * scale;
                (w, h)
            }
            WidgetLayout::Horizontal => {
                let item_w = (if self.show_prayer_names { 68.0 } else { 52.0 }
                    + if self.show_arabic_names && self.show_prayer_names { 16.0 } else { 0.0 }
                    + if self.show_prayer_icons { 14.0 } else { 0.0 })
                    * scale;
                let header_w = if self.show_countdown || self.show_city_header {
                    126.0 * scale
                } else {
                    0.0
                };
                let w = pad * 2.0 + header_w + rows * item_w + (rows - 1.0) * gap;
                let h = pad * 2.0 + 50.0 * scale;
                (w.max(320.0), h)
            }
            WidgetLayout::Vertical => {
                let w = (242.0
                    + if self.show_arabic_names && self.show_prayer_names { 36.0 } else { 0.0 }
                    + if self.show_prayer_icons { 22.0 } else { 0.0 })
                    * scale
                    + pad * 2.0;
                let header_h = if self.show_city_header { 26.0 * scale } else { 0.0 };
                let hero_h = if self.show_countdown { 56.0 * scale } else { 0.0 };
                let row_h = 26.0 * scale;
                let list_h = rows * row_h + (rows - 1.0) * gap;
                (w.max(220.0), pad * 2.0 + header_h + hero_h + list_h)
            }
        }
    }
}
