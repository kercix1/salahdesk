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
            PageId::Location => "City preset, coordinates, and automatic timezone sync",
            PageId::DesktopMode => "Layout, spacing, desktop placement, snap, and lock",
            PageId::Notifications => "Reminders, custom Adhan audio, volume, and alerts",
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
    Dubai,
    Kuwait,
    Qatar,
    Singapore,
    Turkey,
    Karachi,
    Tehran,
    Jafari,
}

impl CalculationMethod {
    pub const ALL: [CalculationMethod; 12] = [
        Self::Mwl,
        Self::Isna,
        Self::Egypt,
        Self::Makkah,
        Self::Dubai,
        Self::Kuwait,
        Self::Qatar,
        Self::Singapore,
        Self::Turkey,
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
            Self::Dubai => "Dubai / Gulf Region",
            Self::Kuwait => "Kuwait",
            Self::Qatar => "Qatar",
            Self::Singapore => "MUIS (Singapore)",
            Self::Turkey => "Diyanet (Turkey)",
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
pub enum SurfaceStyle {
    Solid,
    Blur,
    LiquidGlass,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum GlassBlurPreset {
    Subtle,
    Clear,
    Frosted,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum SoundPreset {
    DefaultAdhan,
    SoftBell,
    WarmGong,
    TwinChime,
    SubtlePing,
    Custom,
}

impl SoundPreset {
    pub const ALL: [SoundPreset; 6] = [
        Self::DefaultAdhan,
        Self::SoftBell,
        Self::WarmGong,
        Self::TwinChime,
        Self::SubtlePing,
        Self::Custom,
    ];

    pub fn from_code(code: u8) -> Self {
        match code {
            0 => Self::DefaultAdhan,
            1 => Self::SoftBell,
            2 => Self::WarmGong,
            3 => Self::TwinChime,
            4 => Self::SubtlePing,
            _ => Self::Custom,
        }
    }

    pub fn to_code(self) -> u8 {
        match self {
            Self::DefaultAdhan => 0,
            Self::SoftBell => 1,
            Self::WarmGong => 2,
            Self::TwinChime => 3,
            Self::SubtlePing => 4,
            Self::Custom => 5,
        }
    }

    pub fn label(self) -> &'static str {
        match self {
            Self::DefaultAdhan => "Default Adhan",
            Self::SoftBell => "Soft Bell",
            Self::WarmGong => "Warm Gong",
            Self::TwinChime => "Twin Chime",
            Self::SubtlePing => "Subtle Ping",
            Self::Custom => "Custom audio",
        }
    }

    pub fn cycle_next(self) -> Self {
        let idx = Self::ALL.iter().position(|&s| s == self).unwrap_or(0);
        Self::ALL[(idx + 1) % Self::ALL.len()]
    }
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
    pub surface_style: SurfaceStyle,
    pub glass_tint_opacity: i32,  // 5..=90 %
    pub glass_rim_intensity: i32, // 0..=100 %
    pub glass_blur_preset: GlassBlurPreset,
    pub widget_border_enabled: bool,
    pub widget_border_thickness: i32, // 0..=4 px
    pub widget_border_rgb: [u8; 3],
    pub widget_blur_enabled: bool, // legacy field retained for backward compatibility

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
    pub auto_timezone: bool,
    pub timezone_offset_hours: i32,   // legacy whole-hour field retained for old configs
    pub timezone_offset_minutes: i32, // authoritative offset in minutes (supports DST / +5:30)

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
    pub selected_sound: SoundPreset,
    pub adhan_audio_path: Option<String>,
    pub adhan_volume: i32,
    pub quiet_hours_enabled: bool,
    pub toast_duration_seconds: i32,
    pub alerts: PrayerAlerts,

    // Advanced & Onboarding
    pub hardware_acceleration: bool,
    pub dwm_rounded_corners: bool,
    pub trim_memory_idle: bool,
    pub portable_config_mode: bool,
    pub diagnostic_logging: bool,
    pub onboarding_completed: bool,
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

            widget_bg_rgb: [32, 32, 34],
            widget_opacity: 94,
            surface_style: SurfaceStyle::Solid,
            glass_tint_opacity: 28,
            glass_rim_intensity: 75,
            glass_blur_preset: GlassBlurPreset::Clear,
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
            auto_timezone: true,
            timezone_offset_hours: 0,
            timezone_offset_minutes: 0,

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
            selected_sound: SoundPreset::DefaultAdhan,
            adhan_audio_path: None,
            adhan_volume: 70,
            quiet_hours_enabled: false,
            toast_duration_seconds: 8,
            alerts: PrayerAlerts::default(),

            hardware_acceleration: true,
            dwm_rounded_corners: true,
            trim_memory_idle: true,
            portable_config_mode: false,
            diagnostic_logging: false,
            onboarding_completed: false,
        }
    }
}

pub const ACCENT_SWATCHES: [[u8; 3]; 12] = [
    [0, 120, 212],   // Windows Blue
    [10, 132, 255],  // Sky Blue
    [6, 182, 212],   // Cyan
    [20, 184, 166],  // Teal
    [16, 185, 129],  // Emerald
    [132, 204, 22],  // Lime
    [217, 119, 6],   // Amber
    [249, 115, 22],  // Orange
    [225, 29, 72],   // Rose
    [236, 72, 153],  // Pink
    [139, 92, 246],  // Violet
    [148, 163, 184], // Slate Silver
];

pub const BG_SWATCHES: [[u8; 3]; 6] = [
    [36, 36, 39],    // Dark Grey (default)
    [26, 26, 29],    // Charcoal
    [46, 46, 51],    // Soft Graphite
    [22, 24, 29],    // Slate
    [24, 29, 27],    // Deep Pine
    [31, 28, 32],    // Plum Grey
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
    pub tz_min: i32,
    pub method: CalculationMethod,
}

pub const CITY_PRESETS: [CityPreset; 14] = [
    CityPreset { city: "London", country: "United Kingdom", lat: 51.5072, lon: -0.1276, elev: 11, tz_min: 0, method: CalculationMethod::Mwl },
    CityPreset { city: "Makkah", country: "Saudi Arabia", lat: 21.4225, lon: 39.8262, elev: 277, tz_min: 180, method: CalculationMethod::Makkah },
    CityPreset { city: "Madinah", country: "Saudi Arabia", lat: 24.4672, lon: 39.6112, elev: 608, tz_min: 180, method: CalculationMethod::Makkah },
    CityPreset { city: "Istanbul", country: "Turkey", lat: 41.0082, lon: 28.9784, elev: 40, tz_min: 180, method: CalculationMethod::Turkey },
    CityPreset { city: "Cairo", country: "Egypt", lat: 30.0444, lon: 31.2357, elev: 23, tz_min: 120, method: CalculationMethod::Egypt },
    CityPreset { city: "Dubai", country: "UAE", lat: 25.2048, lon: 55.2708, elev: 5, tz_min: 240, method: CalculationMethod::Dubai },
    CityPreset { city: "Kuwait City", country: "Kuwait", lat: 29.3759, lon: 47.9774, elev: 16, tz_min: 180, method: CalculationMethod::Kuwait },
    CityPreset { city: "Doha", country: "Qatar", lat: 25.2854, lon: 51.5310, elev: 10, tz_min: 180, method: CalculationMethod::Qatar },
    CityPreset { city: "Karachi", country: "Pakistan", lat: 24.8607, lon: 67.0011, elev: 8, tz_min: 300, method: CalculationMethod::Karachi },
    CityPreset { city: "New Delhi", country: "India", lat: 28.6139, lon: 77.2090, elev: 216, tz_min: 330, method: CalculationMethod::Karachi },
    CityPreset { city: "Singapore", country: "Singapore", lat: 1.3521, lon: 103.8198, elev: 15, tz_min: 480, method: CalculationMethod::Singapore },
    CityPreset { city: "Jakarta", country: "Indonesia", lat: -6.2088, lon: 106.8456, elev: 8, tz_min: 420, method: CalculationMethod::Mwl },
    CityPreset { city: "New York", country: "United States", lat: 40.7128, lon: -74.0060, elev: 10, tz_min: -300, method: CalculationMethod::Isna },
    CityPreset { city: "Toronto", country: "Canada", lat: 43.6532, lon: -79.3832, elev: 76, tz_min: -300, method: CalculationMethod::Isna },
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

    fn parse_loaded(raw: &str) -> Option<Self> {
        let mut s = serde_json::from_str::<Settings>(raw).ok()?;
        // Preserve legacy widget_blur_enabled toggle when upgrading old configs.
        if !raw.contains("\"surface_style\"") && s.widget_blur_enabled {
            s.surface_style = SurfaceStyle::Blur;
        }
        // Preserve legacy whole-hour timezone when upgrading old configs.
        if !raw.contains("\"timezone_offset_minutes\"") {
            s.timezone_offset_minutes = s.timezone_offset_hours * 60;
        }
        // Preserve previously chosen custom file when upgrading to SoundPreset.
        if !raw.contains("\"selected_sound\"") && s.adhan_audio_path.is_some() {
            s.selected_sound = SoundPreset::Custom;
        }
        Some(s)
    }

    pub fn load() -> Self {
        let portable_path = Self::config_path(true);
        if portable_path.exists() {
            if let Ok(raw) = fs::read_to_string(&portable_path) {
                if let Some(s) = Self::parse_loaded(&raw) {
                    return s;
                }
            }
        }
        let path = Self::config_path(false);
        if let Ok(raw) = fs::read_to_string(&path) {
            if let Some(s) = Self::parse_loaded(&raw) {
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

    pub fn migrate_config(&mut self, to_portable: bool) -> std::io::Result<()> {
        let old_path = Self::config_path(self.portable_config_mode);
        let new_path = Self::config_path(to_portable);
        let prev = self.portable_config_mode;
        self.portable_config_mode = to_portable;

        if let Some(parent) = new_path.parent() {
            if let Err(e) = fs::create_dir_all(parent) {
                self.portable_config_mode = prev;
                return Err(e);
            }
        }

        let json = match serde_json::to_string_pretty(self) {
            Ok(j) => j,
            Err(e) => {
                self.portable_config_mode = prev;
                return Err(std::io::Error::new(std::io::ErrorKind::InvalidData, e));
            }
        };

        let tmp = new_path.with_extension("json.tmp");
        if let Err(e) = fs::write(&tmp, &json) {
            let _ = fs::remove_file(&tmp);
            self.portable_config_mode = prev;
            return Err(e);
        }
        if let Err(e) = fs::rename(&tmp, &new_path) {
            let _ = fs::remove_file(&tmp);
            self.portable_config_mode = prev;
            return Err(e);
        }
        if !new_path.exists() {
            self.portable_config_mode = prev;
            return Err(std::io::Error::new(
                std::io::ErrorKind::NotFound,
                "Destination config missing after write",
            ));
        }
        if old_path != new_path && old_path.exists() {
            fs::remove_file(&old_path)?;
        }
        Ok(())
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
        if !self.auto_timezone {
            self.timezone_offset_minutes = c.tz_min;
            self.timezone_offset_hours = c.tz_min / 60;
        }
        self.calculation_method = c.method;
    }

    pub fn effective_tz_hours(&self) -> f64 {
        self.timezone_offset_minutes.clamp(-720, 840) as f64 / 60.0
    }

    pub fn format_tz_label(&self) -> String {
        let mins = self.timezone_offset_minutes.clamp(-720, 840);
        let sign = if mins < 0 { '-' } else { '+' };
        let abs = mins.abs();
        let h = abs / 60;
        let m = abs % 60;
        if m == 0 {
            format!("UTC{}{}", sign, h)
        } else {
            format!("UTC{}{}:{:02}", sign, h, m)
        }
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
                // Keep outer padding unscaled to match renderer.rs geometry.
                let h = pad * 2.0 + 26.0 * scale;
                let icon_w = if self.show_prayer_icons { 22.0 * scale } else { 14.0 };
                let name_w = if self.show_prayer_names {
                    if self.show_arabic_names { 126.0 * scale } else { 74.0 * scale }
                } else {
                    0.0
                };
                let time_w = 78.0 * scale;
                let cd_w = if self.show_countdown { 116.0 * scale } else { 0.0 };
                let w = pad * 2.0 + icon_w + name_w + time_w + cd_w;
                (w.max(180.0), h)
            }
            WidgetLayout::Horizontal => {
                let min_item_w = if self.show_prayer_names && self.show_arabic_names {
                    108.0
                } else if self.show_prayer_names {
                    78.0
                } else {
                    62.0
                };
                let item_w = (min_item_w + if self.show_prayer_icons { 10.0 } else { 0.0 }) * scale;
                let header_w = if self.show_countdown || self.show_city_header {
                    128.0 * scale
                } else {
                    0.0
                };
                let base_h = match (self.show_prayer_icons, self.show_prayer_names) {
                    (true, true) => 66.0,
                    (true, false) => 52.0,
                    (false, true) => 48.0,
                    (false, false) => 34.0,
                };
                let w = pad * 2.0 + header_w + rows * item_w + (rows - 1.0) * gap;
                let h = pad * 2.0 + base_h * scale;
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
