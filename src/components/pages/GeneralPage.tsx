import { RefreshCw } from 'lucide-react';
import {
  ActionButton,
  DropdownSelect,
  SectionHeading,
  SegmentedControl,
  SettingRow,
  SettingsCard,
  ToggleSwitch,
} from '../Controls';
import type { LanguageCode, SalahDeskSettings } from '../../types/settings';

export interface PageProps {
  settings: SalahDeskSettings;
  update: <K extends keyof SalahDeskSettings>(key: K, value: SalahDeskSettings[K]) => void;
  highlightedId: string | null;
  notify: (msg: string) => void;
}

const LANGUAGE_OPTIONS: { value: LanguageCode; label: string; sublabel: string }[] = [
  { value: 'en', label: 'English (US)', sublabel: 'System default' },
  { value: 'ar', label: 'العربية', sublabel: 'Arabic (names preview)' },
  { value: 'tr', label: 'Türkçe', sublabel: 'Turkish' },
  { value: 'ur', label: 'اردو', sublabel: 'Urdu' },
  { value: 'id', label: 'Bahasa Indonesia', sublabel: 'Indonesian' },
  { value: 'fr', label: 'Français', sublabel: 'French' },
];

export function GeneralPage({
  settings,
  update,
  highlightedId,
  notify,
  onRequestReset,
}: PageProps & { onRequestReset: () => void }) {
  const compact = settings.density === 'compact';

  return (
    <div>
      <SectionHeading title="Startup" />
      <SettingsCard>
        <SettingRow
          id="gen-startup"
          highlighted={highlightedId === 'gen-startup'}
          compact={compact}
          label="Launch at Windows startup"
          description="Automatically start SalahDesk in the background when you sign in."
        >
          <ToggleSwitch
            label="Launch at Windows startup"
            checked={settings.launchAtStartup}
            onChange={(v) => update('launchAtStartup', v)}
          />
        </SettingRow>
        <SettingRow
          id="gen-minimized"
          highlighted={highlightedId === 'gen-minimized'}
          compact={compact}
          label="Start minimized to system tray"
          description="Keep the settings window hidden on startup while prayer tracking runs."
        >
          <ToggleSwitch
            label="Start minimized to system tray"
            checked={settings.startMinimized}
            onChange={(v) => update('startMinimized', v)}
          />
        </SettingRow>
        <SettingRow
          id="gen-close-tray"
          highlighted={highlightedId === 'gen-close-tray'}
          compact={compact}
          label="Close button minimizes to tray"
          description="Hide this window to the notification area instead of exiting the app."
        >
          <ToggleSwitch
            label="Close button minimizes to tray"
            checked={settings.closeToTray}
            onChange={(v) => update('closeToTray', v)}
          />
        </SettingRow>
      </SettingsCard>

      <SectionHeading title="Regional & Time" />
      <SettingsCard>
        <SettingRow
          id="gen-clock-format"
          highlighted={highlightedId === 'gen-clock-format'}
          compact={compact}
          label="Time format"
          description="Applies across prayer schedule rows, alerts, and the desktop widget."
        >
          <SegmentedControl
            label="Time format"
            value={settings.clockFormat}
            onChange={(v) => update('clockFormat', v)}
            options={[
              { value: '12h', label: '12-hour' },
              { value: '24h', label: '24-hour' },
            ]}
          />
        </SettingRow>
        <SettingRow
          id="gen-seconds"
          highlighted={highlightedId === 'gen-seconds'}
          compact={compact}
          label="Show seconds in countdown"
          description="Display exact second-by-second time remaining to the next prayer."
        >
          <ToggleSwitch
            label="Show seconds in countdown"
            checked={settings.showSeconds}
            onChange={(v) => update('showSeconds', v)}
          />
        </SettingRow>
        <SettingRow
          id="gen-hijri"
          highlighted={highlightedId === 'gen-hijri'}
          compact={compact}
          label="Show Hijri date"
          description="Display the Islamic lunar calendar date alongside the Gregorian schedule."
        >
          <ToggleSwitch
            label="Show Hijri date"
            checked={settings.showHijriDate}
            onChange={(v) => update('showHijriDate', v)}
          />
        </SettingRow>
        <SettingRow
          id="gen-language"
          highlighted={highlightedId === 'gen-language'}
          compact={compact}
          label="Display language"
          description="Choose the preferred locale for labels and prayer formatting."
        >
          <DropdownSelect
            label="Display language"
            value={settings.language}
            options={LANGUAGE_OPTIONS}
            onChange={(v) => {
              update('language', v);
              const found = LANGUAGE_OPTIONS.find((o) => o.value === v);
              notify(`Language preference saved: ${found?.label ?? v}`);
            }}
          />
        </SettingRow>
      </SettingsCard>

      <SectionHeading title="Application" />
      <SettingsCard>
        <SettingRow
          id="gen-updates"
          highlighted={highlightedId === 'gen-updates'}
          compact={compact}
          label="Check for updates automatically"
          description="Periodically check for new SalahDesk releases in the background."
        >
          <ToggleSwitch
            label="Check for updates automatically"
            checked={settings.autoCheckUpdates}
            onChange={(v) => update('autoCheckUpdates', v)}
          />
        </SettingRow>
        <SettingRow
          compact={compact}
          label="SalahDesk version 1.0.0"
          description="All preferences are stored locally and restored automatically."
        >
          <ActionButton onClick={() => notify('SalahDesk is up to date (v1.0.0)')}>
            <RefreshCw className="w-3.5 h-3.5" />
            Check for updates
          </ActionButton>
        </SettingRow>
        <SettingRow
          compact={compact}
          label="Reset preferences"
          description="Restore General, Prayer Times, Appearance, and notification defaults."
        >
          <ActionButton variant="danger" onClick={onRequestReset}>
            Reset defaults
          </ActionButton>
        </SettingRow>
      </SettingsCard>
    </div>
  );
}
