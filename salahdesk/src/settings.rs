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
            PageId::General => "Startup, tray behavior, clock format, and updates",
            PageId::PrayerTimes => "Calculation method, Asr rule, and minute offsets",
            PageId::Appearance => "Accent color, material, corners, and text scale",
            PageId::Location => "City preset, coordinates, timezone, and Qibla",
            PageId::DesktopMode => "Widget placement, layering, snapping, and monitors",
            PageId::Notifications => "Reminders, audio chime, quiet hours, and alerts",
            PageId::Advanced => "Rendering, persistence, portable config, and reset",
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
pub enum CornerStyle {
    Rounded,
    Compact,
    Sharp,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum DensityMode {
    Comfortable,
    Compact,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum DisplayMode {
    Floating,
    Pinned,
    Ticker,
    TrayOnly,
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
pub enum TargetMonitor {
    Primary,
    Secondary,
    Active,
}

impl TargetMonitor {
    pub const ALL: [TargetMonitor; 3] = [Self::Primary, Self::Secondary, Self::Active];

    pub fn label(self) -> &'static str {
        match self {
            Self::Primary => "Primary display",
            Self::Secondary => "Secondary display",
            Self::Active => "Active window",
        }
    }

    pub fn cycle_next(self) -> Self {
        let idx = Self::ALL.iter().position(|&m| m == self).unwrap_or(0);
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
    pub start_minimized: bool,
    pub close_to_tray: bool,
    pub clock_format: ClockFormat,
    pub show_seconds: bool,
    pub show_hijri_date: bool,
    pub auto_check_updates: bool,
    pub language_index: usize,

    // Prayer Times
    pub calculation_method: CalculationMethod,
    pub asr_method: AsrMethod,
    pub high_latitude_rule: HighLatitudeRule,
    pub hijri_offset_days: i32,
    pub offsets: PrayerOffsets,

    // Appearance
    pub accent_rgb: [u8; 3],
    pub backdrop_material: BackdropMaterial,
    pub corner_style: CornerStyle,
    pub density: DensityMode,
    pub ui_scale: i32,
    pub widget_opacity: i32,
    pub widget_text_scale: i32,
    pub show_arabic_names: bool,
    pub show_sunrise_on_widget: bool,

    // Location
    pub city_index: usize,
    pub city_name: String,
    pub country_name: String,
    pub latitude: f64,
    pub longitude: f64,
    pub elevation_meters: i32,
    pub timezone_offset_hours: i32,
    pub auto_detect_location: bool,

    // Desktop Mode
    pub show_widget_preview: bool,
    pub display_mode: DisplayMode,
    pub always_on_top: bool,
    pub click_through: bool,
    pub snap_to_edges: bool,
    pub lock_position: bool,
    pub screen_corner: ScreenCorner,
    pub target_monitor: TargetMonitor,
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
    pub refresh_interval_seconds: i32,
    pub diagnostic_logging: bool,
    pub portable_config_mode: bool,
    pub keep_awake_for_adhan: bool,
}

impl Default for Settings {
    fn default() -> Self {
        Self {
            launch_at_startup: true,
            start_minimized: false,
            close_to_tray: true,
            clock_format: ClockFormat::Hour12,
            show_seconds: false,
            show_hijri_date: true,
            auto_check_updates: true,
            language_index: 0,

            calculation_method: CalculationMethod::Mwl,
            asr_method: AsrMethod::Shafi,
            high_latitude_rule: HighLatitudeRule::AngleBased,
            hijri_offset_days: 0,
            offsets: PrayerOffsets::default(),

            accent_rgb: [0, 120, 212], // Bright Windows Blue (#0078D4)
            backdrop_material: BackdropMaterial::Mica,
            corner_style: CornerStyle::Rounded,
            density: DensityMode::Comfortable,
            ui_scale: 100,
            widget_opacity: 90,
            widget_text_scale: 100,
            show_arabic_names: true,
            show_sunrise_on_widget: true,

            city_index: 0,
            city_name: "London".to_string(),
            country_name: "United Kingdom".to_string(),
            latitude: 51.5072,
            longitude: -0.1276,
            elevation_meters: 11,
            timezone_offset_hours: 0,
            auto_detect_location: false,

            show_widget_preview: true,
            display_mode: DisplayMode::Floating,
            always_on_top: true,
            click_through: false,
            snap_to_edges: true,
            lock_position: false,
            screen_corner: ScreenCorner::BottomRight,
            target_monitor: TargetMonitor::Primary,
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
            refresh_interval_seconds: 30,
            diagnostic_logging: false,
            portable_config_mode: false,
            keep_awake_for_adhan: false,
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

impl Settings {
    pub fn config_path(portable: bool) -> PathBuf {
        if portable {
            if let Ok(exe) = std::env::current_exe() {
                if let Some(dir) = exe.parent() {
                    return dir.join("salahdesk-settings.json");
                }
            }
        }
        if let Ok(appdata) = std::env::var("APPDATA") {
            return PathBuf::from(appdata).join("SalahDesk").join("settings.json");
        }
        PathBuf::from("salahdesk-settings.json")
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

    pub fn card_radius(&self) -> f32 {
        match self.corner_style {
            CornerStyle::Rounded => 10.0,
            CornerStyle::Compact => 6.0,
            CornerStyle::Sharp => 2.0,
        }
    }

    pub fn control_radius(&self) -> f32 {
        match self.corner_style {
            CornerStyle::Rounded => 6.0,
            CornerStyle::Compact => 4.0,
            CornerStyle::Sharp => 2.0,
        }
    }

    pub fn widget_logical_size(&self) -> (f32, f32) {
        let scale = (self.widget_text_scale as f32 / 100.0).clamp(0.85, 1.25);
        if self.display_mode == DisplayMode::Ticker {
            (316.0 * scale, 42.0 * scale)
        } else {
            let rows = if self.show_sunrise_on_widget { 6.0 } else { 5.0 };
            (268.0 * scale, (118.0 + rows * 28.0) * scale)
        }
    }
}
