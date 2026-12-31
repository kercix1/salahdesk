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
pub enum TextFieldId {
    Search,
    AccentHex,
    BgHex,
    BorderHex,
    SoundUrl,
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
    FocusField(TextFieldId),
    ClearSearch,
    SelectPage(PageId),
    SelectSearchResult(PageId, &'static str),

    // General
    ToggleStartup,
    SetClockFormat(bool),
    ToggleShowSeconds,
    ToggleShowHijri,
    CycleLanguage,
    ResetDefaults,

    // Prayer Times
    CycleMethod,
    SetAsrHanafi(bool),
    CycleHighLat,
    StepHijriOffset(i32),
    StepPrayerOffset(usize, i32),
    ClearOffsets,

    // Appearance — Accent, Background, Border, Material
    SetAccentSwatch(usize),
    DragHueSpectrum,
    DragAccentSat,
    DragAccentVal,
    SetBgSwatch(usize),
    SetBorderSwatch(usize),
    SetBackdrop(u8),
    SetSurfaceStyle(u8), // 0 solid, 1 blur, 2 liquid glass
    DragGlassTint,
    DragGlassRim,
    SetGlassBlurPreset(u8), // 0 subtle, 1 clear, 2 frosted
    ToggleWidgetBlur,
    SetDensity(bool),
    DragUiScale,
    DragWidgetOpacity,
    ToggleWidgetBorder,
    DragBorderThickness,

    // Appearance — Typography
    CycleFontFamily,
    DragWidgetTextScale,
    CycleFontWeight,
    DragLetterSpacing,

    // Appearance — Content Toggles
    ToggleCityHeader,
    ToggleShowCountdown,
    ToggleShowPrayerNames,
    ToggleArabicNames,
    TogglePrayerIcons,
    ToggleShowSunrise,

    // Location
    CycleCity,
    ToggleAutoTimezone,
    SyncTimezoneNow,
    StepLatitude(i32),
    StepLongitude(i32),
    StepElevation(i32),
    StepTimezone(i32),

    // Desktop Mode — Layout, Spacing & Positioning
    ToggleWidgetVisible,
    SetWidgetLayout(u8), // 0 vertical, 1 horizontal, 2 compact
    DragWidgetPadding,
    DragCornerRadius,
    DragItemSpacing,
    CycleScreenCorner,
    DragEdgeMargin,
    ToggleSnapToEdges,
    ToggleLockPosition,
    ResetWidgetPosition,

    // Notifications
    ToggleNotifications,
    SetLeadTime(i32),
    DragToastDuration,
    TogglePlayAdhan,
    SelectSoundPreset(u8),
    BrowseAdhanAudio,
    DownloadSoundUrl,
    TestAdhanAudio,
    StopAudioPreview,
    ClearAdhanAudio,
    DragAdhanVolume,
    ToggleQuietHours,
    TogglePrayerAlert(usize),

    // Onboarding
    OpenTutorial,
    OnboardingNext,
    OnboardingBack,
    OnboardingDismiss,

    // Advanced
    ToggleHwAccel,
    ToggleDwmCorners,
    ToggleTrimMemory,
    TrimMemoryNow,
    TogglePortableConfig,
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

pub const SEARCH_INDEX: [SearchItem; 52] = [
    SearchItem { page: PageId::General, id: "gen-startup", title: "Launch at Windows startup", section: "Startup", keywords: "boot auto login run" },
    SearchItem { page: PageId::General, id: "gen-clock", title: "Time format", section: "Regional & Time", keywords: "12h 24h clock am pm" },
    SearchItem { page: PageId::General, id: "gen-sec", title: "Show seconds in countdown", section: "Regional & Time", keywords: "seconds timer live" },
    SearchItem { page: PageId::General, id: "gen-hijri", title: "Show Hijri date", section: "Regional & Time", keywords: "islamic lunar calendar" },
    SearchItem { page: PageId::General, id: "gen-lang", title: "Display language", section: "Regional & Time", keywords: "locale english arabic turkish urdu" },

    SearchItem { page: PageId::PrayerTimes, id: "pt-method", title: "Calculation method", section: "Schedule Engine", keywords: "mwl isna egypt makkah dubai kuwait qatar singapore turkey diyanet karachi tehran jafari" },
    SearchItem { page: PageId::PrayerTimes, id: "pt-asr", title: "Asr juristic method", section: "Schedule Engine", keywords: "shafi hanafi shadow" },
    SearchItem { page: PageId::PrayerTimes, id: "pt-highlat", title: "High latitude rule", section: "Schedule Engine", keywords: "angle middle seventh europe" },
    SearchItem { page: PageId::PrayerTimes, id: "pt-hijri", title: "Hijri date adjustment", section: "Schedule Engine", keywords: "moon sighting days offset" },
    SearchItem { page: PageId::PrayerTimes, id: "pt-offsets", title: "Manual minute adjustments", section: "Fine-Tuning Offsets", keywords: "fajr sunrise dhuhr asr maghrib isha" },

    SearchItem { page: PageId::Appearance, id: "app-accent", title: "Custom accent color", section: "Accent & Theme", keywords: "color picker hex spectrum hue saturation brightness blue" },
    SearchItem { page: PageId::Appearance, id: "app-mat", title: "Settings window material", section: "Accent & Theme", keywords: "mica acrylic solid dwm" },
    SearchItem { page: PageId::Appearance, id: "app-density", title: "Settings density", section: "Accent & Theme", keywords: "compact comfortable spacing" },
    SearchItem { page: PageId::Appearance, id: "app-font", title: "Font family", section: "Widget Typography", keywords: "typeface font segoe cascadia consolas" },
    SearchItem { page: PageId::Appearance, id: "app-wscale", title: "Font size scale", section: "Widget Typography", keywords: "size zoom text" },
    SearchItem { page: PageId::Appearance, id: "app-weight", title: "Font weight", section: "Widget Typography", keywords: "light normal medium semibold bold" },
    SearchItem { page: PageId::Appearance, id: "app-spacing", title: "Letter spacing", section: "Widget Typography", keywords: "tracking character spacing" },
    SearchItem { page: PageId::Appearance, id: "app-bg", title: "Background color", section: "Widget Background & Border", keywords: "dark grey background hex" },
    SearchItem { page: PageId::Appearance, id: "app-blur", title: "Surface style (Solid / Blur / Liquid Glass)", section: "Widget Background & Border", keywords: "glass liquid refraction frosted acrylic blur solid material" },
    SearchItem { page: PageId::Appearance, id: "app-opacity", title: "Opacity / transparency", section: "Widget Background & Border", keywords: "alpha transparent" },
    SearchItem { page: PageId::Appearance, id: "app-glass-tint", title: "Glass tint opacity", section: "Widget Background & Border", keywords: "liquid glass tint opacity translucency" },
    SearchItem { page: PageId::Appearance, id: "app-glass-rim", title: "Rim highlight intensity", section: "Widget Background & Border", keywords: "liquid glass specular rim bevel glow refraction" },
    SearchItem { page: PageId::Appearance, id: "app-glass-blur", title: "Glass blur preset", section: "Widget Background & Border", keywords: "liquid glass subtle clear frosted backdrop" },
    SearchItem { page: PageId::Appearance, id: "app-border", title: "Border / stroke", section: "Widget Background & Border", keywords: "outline stroke toggle" },
    SearchItem { page: PageId::Appearance, id: "app-bthick", title: "Border thickness", section: "Widget Background & Border", keywords: "width stroke px" },
    SearchItem { page: PageId::Appearance, id: "app-bcolor", title: "Border color", section: "Widget Background & Border", keywords: "stroke color hex" },
    SearchItem { page: PageId::Appearance, id: "app-header", title: "Show city header", section: "Content Toggles", keywords: "location header title" },
    SearchItem { page: PageId::Appearance, id: "app-cd", title: "Show next prayer countdown", section: "Content Toggles", keywords: "countdown timer remaining" },
    SearchItem { page: PageId::Appearance, id: "app-names", title: "Show prayer name labels", section: "Content Toggles", keywords: "labels names hide show" },
    SearchItem { page: PageId::Appearance, id: "app-arabic", title: "Show Arabic / English dual labels", section: "Content Toggles", keywords: "arabic dual script" },
    SearchItem { page: PageId::Appearance, id: "app-icons", title: "Show icons per prayer", section: "Content Toggles", keywords: "sun moon icon glyph" },
    SearchItem { page: PageId::Appearance, id: "app-sunrise", title: "Show Sunrise row", section: "Content Toggles", keywords: "shuruq sunrise" },

    SearchItem { page: PageId::Location, id: "loc-city", title: "City preset", section: "Active Location", keywords: "london makkah madinah istanbul cairo dubai kuwait doha singapore new york" },
    SearchItem { page: PageId::Location, id: "loc-autotz", title: "Auto-sync Windows timezone & DST", section: "Active Location", keywords: "windows clock daylight saving automatic timezone" },
    SearchItem { page: PageId::Location, id: "loc-lat", title: "Latitude", section: "Coordinates", keywords: "north south degrees" },
    SearchItem { page: PageId::Location, id: "loc-lon", title: "Longitude", section: "Coordinates", keywords: "east west degrees" },
    SearchItem { page: PageId::Location, id: "loc-elev", title: "Elevation", section: "Coordinates", keywords: "altitude meters" },
    SearchItem { page: PageId::Location, id: "loc-tz", title: "UTC timezone offset", section: "Coordinates", keywords: "gmt utc hours dst" },

    SearchItem { page: PageId::DesktopMode, id: "dm-vis", title: "Show desktop widget", section: "Layout & Spacing", keywords: "visible hide show" },
    SearchItem { page: PageId::DesktopMode, id: "dm-layout", title: "Widget layout", section: "Layout & Spacing", keywords: "horizontal bar vertical card compact minimal" },
    SearchItem { page: PageId::DesktopMode, id: "dm-pad", title: "Widget padding", section: "Layout & Spacing", keywords: "inner padding spacing" },
    SearchItem { page: PageId::DesktopMode, id: "dm-rad", title: "Corner radius", section: "Layout & Spacing", keywords: "rounded border radius" },
    SearchItem { page: PageId::DesktopMode, id: "dm-gap", title: "Item spacing", section: "Layout & Spacing", keywords: "gap rows items" },
    SearchItem { page: PageId::DesktopMode, id: "dm-corner", title: "Default anchor corner", section: "Positioning", keywords: "top left right bottom" },
    SearchItem { page: PageId::DesktopMode, id: "dm-snap", title: "Snap to grid and edges", section: "Positioning", keywords: "dock magnetic grid" },
    SearchItem { page: PageId::DesktopMode, id: "dm-lock", title: "Lock widget position", section: "Positioning", keywords: "freeze drag" },

    SearchItem { page: PageId::Notifications, id: "not-adhan-file", title: "Built-in & custom sound", section: "Alerts & Sound", keywords: "mp3 wav adhan chime bell gong ping browse default allahu akbar" },
    SearchItem { page: PageId::Notifications, id: "not-adhan-url", title: "Add sound from web URL", section: "Alerts & Sound", keywords: "url link download web custom mp3 wav" },
    SearchItem { page: PageId::Notifications, id: "not-vol", title: "Audio volume", section: "Alerts & Sound", keywords: "sound volume adhan level" },

    SearchItem { page: PageId::Advanced, id: "adv-tour", title: "Welcome tutorial", section: "Performance & Memory", keywords: "onboarding guide walkthrough tour intro help" },
    SearchItem { page: PageId::Advanced, id: "adv-trim", title: "Auto-trim idle working set", section: "Performance & Memory", keywords: "ram memory empty working set" },
    SearchItem { page: PageId::Advanced, id: "adv-port", title: "Portable configuration", section: "Storage & Data", keywords: "json appdata exe" },
];
