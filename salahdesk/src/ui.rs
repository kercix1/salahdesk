use crate::settings::PageId;

#[derive(Debug, Clone, Copy, PartialEq)]
pub struct RectF {
    pub x: f32,
    pub y: f32,
    pub w: f32,
    pub h: f32,
}

impl RectF {
    pub fn new(x: f32, y: f32, w: f32, h: f32) -> Self {
        Self { x, y, w, h }
    }

    pub fn right(self) -> f32 {
        self.x + self.w
    }

    pub fn bottom(self) -> f32 {
        self.y + self.h
    }

    pub fn contains(self, px: f32, py: f32) -> bool {
        px >= self.x && px <= self.x + self.w && py >= self.y && py <= self.y + self.h
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum ControlAction {
    // Window chrome
    ToggleSidebar,
    NavBack,
    NavForward,
    MinimizeWindow,
    MaximizeWindow,
    CloseWindow,
    FocusSearch,
    ClearSearch,
    SelectPage(PageId),
    SelectSearchResult(PageId, &'static str),

    // General
    ToggleStartup,
    ToggleStartMinimized,
    ToggleCloseToTray,
    SetClockFormat(bool), // true = 24h
    ToggleShowSeconds,
    ToggleShowHijri,
    CycleLanguage,
    ToggleAutoUpdates,
    CheckUpdates,
    ResetDefaults,

    // Prayer Times
    CycleMethod,
    SetAsrHanafi(bool),
    CycleHighLat,
    StepHijriOffset(i32),
    StepPrayerOffset(usize, i32),
    ClearOffsets,

    // Appearance
    SetAccent(usize),
    SetBackdrop(u8), // 0 mica, 1 acrylic, 2 solid
    SetCorners(u8),  // 0 rounded, 1 compact, 2 sharp
    SetDensity(bool), // true = compact
    DragUiScale,
    DragWidgetOpacity,
    DragWidgetTextScale,
    ToggleArabicNames,
    ToggleShowSunrise,

    // Location
    CycleCity,
    ToggleAutoDetect,
    StepLatitude(i32),  // * 0.5 deg
    StepLongitude(i32), // * 0.5 deg
    StepElevation(i32), // * 50 m
    StepTimezone(i32),

    // Desktop Mode
    ToggleWidgetPreview,
    SetDisplayMode(u8),
    CycleScreenCorner,
    CycleTargetMonitor,
    DragEdgeMargin,
    ToggleAlwaysOnTop,
    ToggleClickThrough,
    ToggleSnapToEdges,
    ToggleLockPosition,

    // Notifications
    ToggleNotifications,
    SetLeadTime(i32),
    DragToastDuration,
    TogglePlayAdhan,
    DragAdhanVolume,
    ToggleQuietHours,
    TogglePrayerAlert(usize),

    // Advanced
    ToggleHwAccel,
    ToggleDwmCorners,
    DragRefreshInterval,
    TogglePortableConfig,
    ToggleKeepAwake,
    ToggleLogging,
}

#[derive(Debug, Clone)]
pub struct HitRegion {
    pub rect: RectF,
    pub action: ControlAction,
    pub cursor_ibeam: bool,
}

pub struct SearchItem {
    pub page: PageId,
    pub id: &'static str,
    pub title: &'static str,
    pub section: &'static str,
    pub keywords: &'static str,
}

pub const SEARCH_INDEX: [SearchItem; 39] = [
    SearchItem { page: PageId::General, id: "gen-startup", title: "Launch at Windows startup", section: "Startup", keywords: "boot auto login run" },
    SearchItem { page: PageId::General, id: "gen-min", title: "Start minimized to system tray", section: "Startup", keywords: "hide background minimize" },
    SearchItem { page: PageId::General, id: "gen-close", title: "Close button minimizes to tray", section: "Startup", keywords: "exit tray" },
    SearchItem { page: PageId::General, id: "gen-clock", title: "Time format", section: "Regional & Time", keywords: "12h 24h clock am pm" },
    SearchItem { page: PageId::General, id: "gen-sec", title: "Show seconds in countdown", section: "Regional & Time", keywords: "seconds timer live" },
    SearchItem { page: PageId::General, id: "gen-hijri", title: "Show Hijri date", section: "Regional & Time", keywords: "islamic lunar calendar" },
    SearchItem { page: PageId::General, id: "gen-lang", title: "Display language", section: "Regional & Time", keywords: "locale english arabic turkish urdu" },
    SearchItem { page: PageId::General, id: "gen-upd", title: "Check for updates automatically", section: "Application", keywords: "version release" },

    SearchItem { page: PageId::PrayerTimes, id: "pt-method", title: "Calculation method", section: "Schedule Engine", keywords: "mwl isna egypt makkah karachi tehran jafari" },
    SearchItem { page: PageId::PrayerTimes, id: "pt-asr", title: "Asr juristic method", section: "Schedule Engine", keywords: "shafi hanafi shadow" },
    SearchItem { page: PageId::PrayerTimes, id: "pt-highlat", title: "High latitude rule", section: "Schedule Engine", keywords: "angle middle seventh europe" },
    SearchItem { page: PageId::PrayerTimes, id: "pt-hijri", title: "Hijri date adjustment", section: "Schedule Engine", keywords: "moon sighting days offset" },
    SearchItem { page: PageId::PrayerTimes, id: "pt-offsets", title: "Manual minute adjustments", section: "Fine-Tuning Offsets", keywords: "fajr sunrise dhuhr asr maghrib isha" },

    SearchItem { page: PageId::Appearance, id: "app-accent", title: "Accent color", section: "Theme & Material", keywords: "blue color highlight active" },
    SearchItem { page: PageId::Appearance, id: "app-mat", title: "Window material", section: "Theme & Material", keywords: "mica acrylic solid dwm" },
    SearchItem { page: PageId::Appearance, id: "app-corner", title: "Corner radius", section: "Theme & Material", keywords: "rounded compact sharp" },
    SearchItem { page: PageId::Appearance, id: "app-density", title: "Interface density", section: "Layout & Typography", keywords: "compact comfortable spacing" },
    SearchItem { page: PageId::Appearance, id: "app-scale", title: "Settings text scale", section: "Layout & Typography", keywords: "font zoom dpi" },
    SearchItem { page: PageId::Appearance, id: "app-opacity", title: "Widget opacity", section: "Prayer Widget", keywords: "transparency alpha" },
    SearchItem { page: PageId::Appearance, id: "app-wscale", title: "Widget text scale", section: "Prayer Widget", keywords: "size zoom widget" },
    SearchItem { page: PageId::Appearance, id: "app-arabic", title: "Show Arabic prayer names", section: "Prayer Widget", keywords: "arabic labels script" },
    SearchItem { page: PageId::Appearance, id: "app-sunrise", title: "Show Sunrise row on widget", section: "Prayer Widget", keywords: "shuruq sunrise" },

    SearchItem { page: PageId::Location, id: "loc-city", title: "City preset", section: "Active Location", keywords: "london makkah madinah istanbul cairo dubai new york" },
    SearchItem { page: PageId::Location, id: "loc-auto", title: "Automatic location detection", section: "Active Location", keywords: "gps detect travel" },
    SearchItem { page: PageId::Location, id: "loc-lat", title: "Latitude", section: "Coordinates", keywords: "north south degrees" },
    SearchItem { page: PageId::Location, id: "loc-lon", title: "Longitude", section: "Coordinates", keywords: "east west degrees" },
    SearchItem { page: PageId::Location, id: "loc-elev", title: "Elevation", section: "Coordinates", keywords: "altitude meters" },
    SearchItem { page: PageId::Location, id: "loc-tz", title: "UTC timezone offset", section: "Coordinates", keywords: "gmt utc hours" },
    SearchItem { page: PageId::Location, id: "loc-qibla", title: "Qibla bearing", section: "Qibla Direction", keywords: "compass kaaba degrees" },

    SearchItem { page: PageId::DesktopMode, id: "dm-prev", title: "Show desktop widget preview", section: "Placement", keywords: "visible hide right" },
    SearchItem { page: PageId::DesktopMode, id: "dm-mode", title: "Display mode", section: "Placement", keywords: "floating pinned ticker tray" },
    SearchItem { page: PageId::DesktopMode, id: "dm-corner", title: "Screen anchor corner", section: "Placement", keywords: "top left right bottom" },
    SearchItem { page: PageId::DesktopMode, id: "dm-mon", title: "Target monitor", section: "Placement", keywords: "primary secondary screen" },
    SearchItem { page: PageId::DesktopMode, id: "dm-margin", title: "Edge margin offset", section: "Placement", keywords: "padding distance px" },
    SearchItem { page: PageId::DesktopMode, id: "dm-top", title: "Always on top", section: "Window Behavior", keywords: "z order float topmost" },
    SearchItem { page: PageId::DesktopMode, id: "dm-click", title: "Click-through mode", section: "Window Behavior", keywords: "mouse transparent pass" },
    SearchItem { page: PageId::DesktopMode, id: "dm-snap", title: "Snap to screen edges", section: "Window Behavior", keywords: "dock magnetic" },
    SearchItem { page: PageId::DesktopMode, id: "dm-lock", title: "Lock widget position", section: "Window Behavior", keywords: "freeze drag" },

    SearchItem { page: PageId::Advanced, id: "adv-hw", title: "Hardware acceleration", section: "Rendering", keywords: "direct2d gpu dwm" },
];
