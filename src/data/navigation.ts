import {
  Bell,
  Clock,
  MapPin,
  Monitor,
  Palette,
  Settings,
  SlidersHorizontal,
  type LucideIcon,
} from 'lucide-react';
import type { PageId } from '../types/settings';

export interface NavItem {
  id: PageId;
  label: string;
  description: string;
  icon: LucideIcon;
  iconBg: string;
}

export const NAV_ITEMS: NavItem[] = [
  {
    id: 'general',
    label: 'General',
    description: 'Startup, tray behavior, clock format, and updates',
    icon: Settings,
    iconBg: '#5e6673',
  },
  {
    id: 'prayer-times',
    label: 'Prayer Times',
    description: 'Calculation method, Asr rule, and minute offsets',
    icon: Clock,
    iconBg: '#10b981',
  },
  {
    id: 'appearance',
    label: 'Appearance',
    description: 'Accent color, material, corners, and text scale',
    icon: Palette,
    iconBg: '#8b5cf6',
  },
  {
    id: 'location',
    label: 'Location',
    description: 'City preset, coordinates, timezone, and Qibla',
    icon: MapPin,
    iconBg: '#0ea5e9',
  },
  {
    id: 'desktop-mode',
    label: 'Desktop Mode',
    description: 'Widget placement, layering, snapping, and monitors',
    icon: Monitor,
    iconBg: '#f59e0b',
  },
  {
    id: 'notifications',
    label: 'Notifications',
    description: 'Reminders, adhan audio, quiet hours, and alerts',
    icon: Bell,
    iconBg: '#ef4444',
  },
  {
    id: 'advanced',
    label: 'Advanced',
    description: 'Rendering, persistence, import/export, and reset',
    icon: SlidersHorizontal,
    iconBg: '#64748b',
  },
];

export interface SearchableSetting {
  id: string;
  pageId: PageId;
  title: string;
  section: string;
  keywords: string;
}

export const SEARCHABLE_SETTINGS: SearchableSetting[] = [
  // General
  { id: 'gen-startup', pageId: 'general', title: 'Launch at Windows startup', section: 'Startup', keywords: 'boot login auto start run windows' },
  { id: 'gen-minimized', pageId: 'general', title: 'Start minimized to system tray', section: 'Startup', keywords: 'hide background minimize tray' },
  { id: 'gen-close-tray', pageId: 'general', title: 'Close button minimizes to tray', section: 'Startup', keywords: 'exit hide notification area' },
  { id: 'gen-clock-format', pageId: 'general', title: 'Time format', section: 'Regional & Time', keywords: '12h 24h am pm military clock' },
  { id: 'gen-seconds', pageId: 'general', title: 'Show seconds in countdown', section: 'Regional & Time', keywords: 'timer seconds precision live' },
  { id: 'gen-hijri', pageId: 'general', title: 'Show Hijri date', section: 'Regional & Time', keywords: 'islamic calendar lunar date' },
  { id: 'gen-language', pageId: 'general', title: 'Display language', section: 'Regional & Time', keywords: 'locale english arabic turkish urdu indonesian french' },
  { id: 'gen-updates', pageId: 'general', title: 'Check for updates automatically', section: 'Application', keywords: 'version release upgrade check' },

  // Prayer Times
  { id: 'pt-method', pageId: 'prayer-times', title: 'Calculation method', section: 'Schedule Engine', keywords: 'mwl isna egypt makkah umm al qura karachi tehran jafari angle' },
  { id: 'pt-asr', pageId: 'prayer-times', title: 'Asr juristic method', section: 'Schedule Engine', keywords: 'shafi hanafi maliki hanbali shadow' },
  { id: 'pt-high-lat', pageId: 'prayer-times', title: 'High latitude rule', section: 'Schedule Engine', keywords: 'angle based middle seventh night europe north' },
  { id: 'pt-hijri-offset', pageId: 'prayer-times', title: 'Hijri date adjustment', section: 'Schedule Engine', keywords: 'moon sighting days offset' },
  { id: 'pt-offsets', pageId: 'prayer-times', title: 'Manual minute adjustments', section: 'Fine-Tuning Offsets', keywords: 'fajr sunrise dhuhr asr maghrib isha delay earlier minutes' },
  { id: 'pt-preview', pageId: 'prayer-times', title: "Today's calculated schedule", section: 'Daily Schedule', keywords: 'table preview times live' },

  // Appearance
  { id: 'app-accent', pageId: 'appearance', title: 'Accent color', section: 'Theme & Material', keywords: 'blue color picker hex highlight active' },
  { id: 'app-material', pageId: 'appearance', title: 'Window material', section: 'Theme & Material', keywords: 'mica acrylic solid charcoal dwm backdrop' },
  { id: 'app-corners', pageId: 'appearance', title: 'Corner radius', section: 'Theme & Material', keywords: 'rounded compact sharp border radius' },
  { id: 'app-density', pageId: 'appearance', title: 'Interface density', section: 'Layout & Typography', keywords: 'compact comfortable spacing padding' },
  { id: 'app-ui-scale', pageId: 'appearance', title: 'Settings text scale', section: 'Layout & Typography', keywords: 'font size zoom dpi scale' },
  { id: 'app-widget-opacity', pageId: 'appearance', title: 'Widget opacity', section: 'Prayer Widget', keywords: 'transparency alpha glass' },
  { id: 'app-widget-scale', pageId: 'appearance', title: 'Widget text scale', section: 'Prayer Widget', keywords: 'widget font zoom size' },
  { id: 'app-arabic-names', pageId: 'appearance', title: 'Show Arabic prayer names', section: 'Prayer Widget', keywords: 'arabic script labels widget' },
  { id: 'app-sunrise-widget', pageId: 'appearance', title: 'Show Sunrise row on widget', section: 'Prayer Widget', keywords: 'shuruq sunrise visibility' },

  // Location
  { id: 'loc-city', pageId: 'location', title: 'City preset', section: 'Active Location', keywords: 'makkah madinah london istanbul cairo dubai new york toronto tokyo jakarta' },
  { id: 'loc-auto', pageId: 'location', title: 'Automatic location detection', section: 'Active Location', keywords: 'gps geolocation browser detect' },
  { id: 'loc-coords', pageId: 'location', title: 'Coordinates', section: 'Manual Coordinates', keywords: 'latitude longitude elevation altitude' },
  { id: 'loc-tz', pageId: 'location', title: 'UTC timezone offset', section: 'Manual Coordinates', keywords: 'timezone gmt utc offset hours' },
  { id: 'loc-qibla', pageId: 'location', title: 'Qibla direction', section: 'Qibla Bearing', keywords: 'compass north kaaba degrees bearing' },

  // Desktop Mode
  { id: 'dm-preview', pageId: 'desktop-mode', title: 'Show desktop widget preview', section: 'Placement', keywords: 'visible hide show preview widget' },
  { id: 'dm-mode', pageId: 'desktop-mode', title: 'Display mode', section: 'Placement', keywords: 'floating pinned desktop taskbar ticker tray only' },
  { id: 'dm-corner', pageId: 'desktop-mode', title: 'Screen anchor corner', section: 'Placement', keywords: 'top left right bottom position' },
  { id: 'dm-monitor', pageId: 'desktop-mode', title: 'Target monitor', section: 'Placement', keywords: 'display screen primary secondary active' },
  { id: 'dm-margin', pageId: 'desktop-mode', title: 'Edge margin offset', section: 'Placement', keywords: 'padding distance screen border pixels' },
  { id: 'dm-top', pageId: 'desktop-mode', title: 'Always on top', section: 'Window Behavior', keywords: 'z order topmost float windows' },
  { id: 'dm-click-through', pageId: 'desktop-mode', title: 'Click-through mode', section: 'Window Behavior', keywords: 'mouse transparent pass through' },
  { id: 'dm-snap', pageId: 'desktop-mode', title: 'Snap to screen edges', section: 'Window Behavior', keywords: 'dock magnetic edge drag' },
  { id: 'dm-lock', pageId: 'desktop-mode', title: 'Lock widget position', section: 'Window Behavior', keywords: 'freeze disable drag move' },

  // Notifications
  { id: 'not-enabled', pageId: 'notifications', title: 'Enable prayer reminders', section: 'Alerts', keywords: 'toast alert notify banner' },
  { id: 'not-lead', pageId: 'notifications', title: 'Reminder lead time', section: 'Alerts', keywords: 'minutes before pre prayer advance' },
  { id: 'not-duration', pageId: 'notifications', title: 'Banner duration', section: 'Alerts', keywords: 'seconds timeout toast display' },
  { id: 'not-adhan', pageId: 'notifications', title: 'Play adhan audio chime', section: 'Sound', keywords: 'audio sound adhan alert play' },
  { id: 'not-tone', pageId: 'notifications', title: 'Notification tone', section: 'Sound', keywords: 'makkah chime soft bell warm chord test' },
  { id: 'not-volume', pageId: 'notifications', title: 'Audio volume', section: 'Sound', keywords: 'loud quiet gain level percent' },
  { id: 'not-quiet', pageId: 'notifications', title: 'Quiet hours', section: 'Do Not Disturb', keywords: 'mute sleep night dnd schedule' },
  { id: 'not-per-prayer', pageId: 'notifications', title: 'Per-prayer alerts', section: 'Prayer Alerts', keywords: 'fajr sunrise dhuhr asr maghrib isha toggle' },

  // Advanced
  { id: 'adv-hw', pageId: 'advanced', title: 'Hardware acceleration', section: 'Rendering & Integration', keywords: 'direct2d gpu rendering performance' },
  { id: 'adv-dwm', pageId: 'advanced', title: 'DWM rounded window frame', section: 'Rendering & Integration', keywords: 'dwm windows 11 border shadow' },
  { id: 'adv-refresh', pageId: 'advanced', title: 'Schedule refresh interval', section: 'Rendering & Integration', keywords: 'polling sync seconds timer' },
  { id: 'adv-portable', pageId: 'advanced', title: 'Portable configuration mode', section: 'Storage & Data', keywords: 'json appdata local storage config' },
  { id: 'adv-keep-awake', pageId: 'advanced', title: 'Prevent sleep before adhan', section: 'Storage & Data', keywords: 'power sleep wake timer' },
  { id: 'adv-logging', pageId: 'advanced', title: 'Write diagnostic logs', section: 'Storage & Data', keywords: 'debug troubleshoot log file' },
  { id: 'adv-backup', pageId: 'advanced', title: 'Export or import settings', section: 'Backup & Reset', keywords: 'json download upload restore backup' },
  { id: 'adv-reset', pageId: 'advanced', title: 'Restore factory defaults', section: 'Backup & Reset', keywords: 'reset clear wipe defaults' },
];
