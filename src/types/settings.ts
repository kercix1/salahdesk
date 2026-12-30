export type PageId =
  | 'general'
  | 'prayer-times'
  | 'appearance'
  | 'location'
  | 'desktop-mode'
  | 'notifications'
  | 'advanced';

export type CalculationMethodId =
  | 'mwl'
  | 'isna'
  | 'egypt'
  | 'makkah'
  | 'karachi'
  | 'tehran'
  | 'jafari';

export type AsrMethod = 'shafi' | 'hanafi';
export type HighLatitudeRule = 'none' | 'middle-of-night' | 'seventh-of-night' | 'angle-based';
export type ClockFormat = '12h' | '24h';
export type BackdropMaterial = 'mica' | 'acrylic' | 'solid';
export type CornerStyle = 'rounded' | 'compact' | 'sharp';
export type DensityMode = 'comfortable' | 'compact';
export type DisplayMode = 'floating' | 'pinned' | 'ticker' | 'tray';
export type ScreenCorner = 'top-left' | 'top-right' | 'bottom-left' | 'bottom-right';
export type TargetMonitor = 'primary' | 'secondary' | 'active';
export type LanguageCode = 'en' | 'ar' | 'tr' | 'ur' | 'id' | 'fr';
export type PrayerKey = 'fajr' | 'sunrise' | 'dhuhr' | 'asr' | 'maghrib' | 'isha';

export interface PrayerOffsets {
  fajr: number;
  sunrise: number;
  dhuhr: number;
  asr: number;
  maghrib: number;
  isha: number;
}

export interface PrayerAlertFlags {
  fajr: boolean;
  sunrise: boolean;
  dhuhr: boolean;
  asr: boolean;
  maghrib: boolean;
  isha: boolean;
}

export interface SalahDeskSettings {
  // General
  launchAtStartup: boolean;
  startMinimized: boolean;
  closeToTray: boolean;
  clockFormat: ClockFormat;
  language: LanguageCode;
  showSeconds: boolean;
  showHijriDate: boolean;
  autoCheckUpdates: boolean;

  // Prayer Times
  calculationMethod: CalculationMethodId;
  asrMethod: AsrMethod;
  highLatitudeRule: HighLatitudeRule;
  hijriOffsetDays: number;
  prayerOffsets: PrayerOffsets;

  // Appearance
  accentColor: string;
  backdropMaterial: BackdropMaterial;
  cornerStyle: CornerStyle;
  density: DensityMode;
  uiScale: number;
  widgetOpacity: number;
  widgetTextScale: number;
  showArabicNames: boolean;
  showSunriseOnWidget: boolean;

  // Location
  cityName: string;
  countryName: string;
  latitude: number;
  longitude: number;
  elevationMeters: number;
  timezoneOffsetHours: number;
  autoDetectLocation: boolean;

  // Desktop Mode
  showWidgetPreview: boolean;
  displayMode: DisplayMode;
  alwaysOnTop: boolean;
  clickThrough: boolean;
  snapToEdges: boolean;
  lockPosition: boolean;
  screenCorner: ScreenCorner;
  targetMonitor: TargetMonitor;
  edgeMarginPx: number;
  widgetCustomPos: { x: number; y: number } | null;

  // Notifications
  notificationsEnabled: boolean;
  leadTimeMinutes: number;
  playAdhanAudio: boolean;
  adhanVolume: number;
  adhanTone: 'makkah-chime' | 'soft-bell' | 'warm-chord';
  quietHoursEnabled: boolean;
  quietHoursStart: string;
  quietHoursEnd: string;
  toastDurationSeconds: number;
  prayerAlerts: PrayerAlertFlags;

  // Advanced
  hardwareAcceleration: boolean;
  dwmRoundedCorners: boolean;
  refreshIntervalSeconds: number;
  diagnosticLogging: boolean;
  portableConfigMode: boolean;
  keepAwakeForAdhan: boolean;
}

export const DEFAULT_SETTINGS: SalahDeskSettings = {
  // General
  launchAtStartup: true,
  startMinimized: false,
  closeToTray: true,
  clockFormat: '12h',
  language: 'en',
  showSeconds: false,
  showHijriDate: true,
  autoCheckUpdates: true,

  // Prayer Times
  calculationMethod: 'mwl',
  asrMethod: 'shafi',
  highLatitudeRule: 'angle-based',
  hijriOffsetDays: 0,
  prayerOffsets: {
    fajr: 0,
    sunrise: 0,
    dhuhr: 0,
    asr: 0,
    maghrib: 0,
    isha: 0,
  },

  // Appearance
  accentColor: '#0078d4',
  backdropMaterial: 'mica',
  cornerStyle: 'rounded',
  density: 'comfortable',
  uiScale: 100,
  widgetOpacity: 88,
  widgetTextScale: 100,
  showArabicNames: true,
  showSunriseOnWidget: true,

  // Location
  cityName: 'London',
  countryName: 'United Kingdom',
  latitude: 51.5072,
  longitude: -0.1276,
  elevationMeters: 11,
  timezoneOffsetHours: 0,
  autoDetectLocation: false,

  // Desktop Mode
  showWidgetPreview: true,
  displayMode: 'floating',
  alwaysOnTop: true,
  clickThrough: false,
  snapToEdges: true,
  lockPosition: false,
  screenCorner: 'bottom-right',
  targetMonitor: 'primary',
  edgeMarginPx: 24,
  widgetCustomPos: null,

  // Notifications
  notificationsEnabled: true,
  leadTimeMinutes: 10,
  playAdhanAudio: true,
  adhanVolume: 65,
  adhanTone: 'makkah-chime',
  quietHoursEnabled: false,
  quietHoursStart: '23:00',
  quietHoursEnd: '04:30',
  toastDurationSeconds: 8,
  prayerAlerts: {
    fajr: true,
    sunrise: false,
    dhuhr: true,
    asr: true,
    maghrib: true,
    isha: true,
  },

  // Advanced
  hardwareAcceleration: true,
  dwmRoundedCorners: true,
  refreshIntervalSeconds: 30,
  diagnosticLogging: false,
  portableConfigMode: false,
  keepAwakeForAdhan: false,
};

export const ACCENT_SWATCHES = [
  { name: 'Windows Blue', value: '#0078d4' },
  { name: 'Sky Blue', value: '#0a84ff' },
  { name: 'Emerald', value: '#10b981' },
  { name: 'Teal', value: '#14b8a6' },
  { name: 'Amber', value: '#d97706' },
  { name: 'Indigo', value: '#6366f1' },
  { name: 'Rose', value: '#e11d48' },
];

export interface CityPreset {
  city: string;
  country: string;
  lat: number;
  lon: number;
  elevation: number;
  tz: number;
  method: CalculationMethodId;
}

export const CITY_PRESETS: CityPreset[] = [
  { city: 'London', country: 'United Kingdom', lat: 51.5072, lon: -0.1276, elevation: 11, tz: 0, method: 'mwl' },
  { city: 'Makkah', country: 'Saudi Arabia', lat: 21.4225, lon: 39.8262, elevation: 277, tz: 3, method: 'makkah' },
  { city: 'Madinah', country: 'Saudi Arabia', lat: 24.4672, lon: 39.6112, elevation: 608, tz: 3, method: 'makkah' },
  { city: 'Istanbul', country: 'Turkey', lat: 41.0082, lon: 28.9784, elevation: 40, tz: 3, method: 'mwl' },
  { city: 'Cairo', country: 'Egypt', lat: 30.0444, lon: 31.2357, elevation: 23, tz: 2, method: 'egypt' },
  { city: 'Dubai', country: 'UAE', lat: 25.2048, lon: 55.2708, elevation: 5, tz: 4, method: 'makkah' },
  { city: 'Karachi', country: 'Pakistan', lat: 24.8607, lon: 67.0011, elevation: 8, tz: 5, method: 'karachi' },
  { city: 'Jakarta', country: 'Indonesia', lat: -6.2088, lon: 106.8456, elevation: 8, tz: 7, method: 'mwl' },
  { city: 'Kuala Lumpur', country: 'Malaysia', lat: 3.139, lon: 101.6869, elevation: 22, tz: 8, method: 'mwl' },
  { city: 'New York', country: 'United States', lat: 40.7128, lon: -74.006, elevation: 10, tz: -5, method: 'isna' },
  { city: 'Toronto', country: 'Canada', lat: 43.6532, lon: -79.3832, elevation: 76, tz: -5, method: 'isna' },
  { city: 'Tokyo', country: 'Japan', lat: 35.6762, lon: 139.6503, elevation: 40, tz: 9, method: 'mwl' },
];
