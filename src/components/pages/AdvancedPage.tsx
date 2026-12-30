import React, { useRef, useState } from 'react';
import { Copy, Download, Upload } from 'lucide-react';
import {
  ActionButton,
  SectionHeading,
  SettingRow,
  SettingsCard,
  SliderControl,
  ToggleSwitch,
} from '../Controls';
import type { PageProps } from './GeneralPage';
import { DEFAULT_SETTINGS, type SalahDeskSettings } from '../../types/settings';

export function AdvancedPage({
  settings,
  update,
  highlightedId,
  notify,
  onImportSettings,
  onRequestReset,
}: PageProps & {
  onImportSettings: (next: SalahDeskSettings) => void;
  onRequestReset: () => void;
}) {
  const compact = settings.density === 'compact';
  const fileInputRef = useRef<HTMLInputElement>(null);
  const [showJson, setShowJson] = useState(false);

  const handleExport = () => {
    const blob = new Blob([JSON.stringify(settings, null, 2)], { type: 'application/json' });
    const url = URL.createObjectURL(blob);
    const a = document.createElement('a');
    a.href = url;
    a.download = 'salahdesk-settings.json';
    a.click();
    URL.revokeObjectURL(url);
    notify('Exported settings to salahdesk-settings.json');
  };

  const handleImportFile = (e: React.ChangeEvent<HTMLInputElement>) => {
    const file = e.target.files?.[0];
    if (!file) return;
    const reader = new FileReader();
    reader.onload = () => {
      try {
        const parsed = JSON.parse(String(reader.result));
        if (typeof parsed !== 'object' || parsed === null) {
          throw new Error('Invalid JSON');
        }
        const merged: SalahDeskSettings = {
          ...DEFAULT_SETTINGS,
          ...parsed,
          prayerOffsets: {
            ...DEFAULT_SETTINGS.prayerOffsets,
            ...(parsed.prayerOffsets ?? {}),
          },
          prayerAlerts: {
            ...DEFAULT_SETTINGS.prayerAlerts,
            ...(parsed.prayerAlerts ?? {}),
          },
        };
        onImportSettings(merged);
        notify('Settings imported and saved');
      } catch {
        notify('Could not parse settings file — expected valid SalahDesk JSON');
      }
    };
    reader.readAsText(file);
    e.target.value = '';
  };

  const handleCopyJson = async () => {
    try {
      await navigator.clipboard.writeText(JSON.stringify(settings, null, 2));
      notify('Configuration JSON copied to clipboard');
    } catch {
      notify('Clipboard access denied');
    }
  };

  return (
    <div>
      <SectionHeading title="Rendering & Integration" />
      <SettingsCard>
        <SettingRow
          id="adv-hw"
          highlighted={highlightedId === 'adv-hw'}
          compact={compact}
          label="Hardware acceleration"
          description="Prefer GPU-accelerated Direct2D rendering for smooth animations and crisp text."
        >
          <ToggleSwitch
            label="Hardware acceleration"
            checked={settings.hardwareAcceleration}
            onChange={(v) => update('hardwareAcceleration', v)}
          />
        </SettingRow>
        <SettingRow
          id="adv-dwm"
          highlighted={highlightedId === 'adv-dwm'}
          compact={compact}
          label="DWM rounded window frame"
          description="Request native Windows 11 rounded corners and subtle border shadow."
        >
          <ToggleSwitch
            label="DWM rounded window frame"
            checked={settings.dwmRoundedCorners}
            onChange={(v) => update('dwmRoundedCorners', v)}
          />
        </SettingRow>
        <SettingRow
          id="adv-refresh"
          highlighted={highlightedId === 'adv-refresh'}
          compact={compact}
          label="Schedule refresh interval"
          description="How frequently background countdown calculations synchronize."
        >
          <SliderControl
            label="Schedule refresh interval"
            value={settings.refreshIntervalSeconds}
            min={10}
            max={120}
            step={10}
            unit="s"
            onChange={(v) => update('refreshIntervalSeconds', v)}
          />
        </SettingRow>
      </SettingsCard>

      <SectionHeading title="Storage & Data" />
      <SettingsCard>
        <SettingRow
          id="adv-portable"
          highlighted={highlightedId === 'adv-portable'}
          compact={compact}
          label="Portable configuration mode"
          description="Store configuration alongside the executable instead of user AppData."
        >
          <ToggleSwitch
            label="Portable configuration mode"
            checked={settings.portableConfigMode}
            onChange={(v) => update('portableConfigMode', v)}
          />
        </SettingRow>
        <SettingRow
          id="adv-keep-awake"
          highlighted={highlightedId === 'adv-keep-awake'}
          compact={compact}
          label="Prevent sleep before adhan"
          description="Briefly keep the system awake within 2 minutes of an enabled prayer alert."
        >
          <ToggleSwitch
            label="Prevent sleep before adhan"
            checked={settings.keepAwakeForAdhan}
            onChange={(v) => update('keepAwakeForAdhan', v)}
          />
        </SettingRow>
        <SettingRow
          id="adv-logging"
          highlighted={highlightedId === 'adv-logging'}
          compact={compact}
          label="Write diagnostic logs"
          description="Record local schedule recalculation and notification events for troubleshooting."
        >
          <ToggleSwitch
            label="Write diagnostic logs"
            checked={settings.diagnosticLogging}
            onChange={(v) => update('diagnosticLogging', v)}
          />
        </SettingRow>
      </SettingsCard>

      <SectionHeading title="Backup & Reset" />
      <SettingsCard>
        <SettingRow
          id="adv-backup"
          highlighted={highlightedId === 'adv-backup'}
          compact={compact}
          label="Export or import settings"
          description="Save your configuration as a JSON file or restore from an existing backup."
        >
          <div className="flex items-center gap-2">
            <input
              ref={fileInputRef}
              type="file"
              accept="application/json,.json"
              onChange={handleImportFile}
              className="hidden"
            />
            <ActionButton onClick={() => fileInputRef.current?.click()}>
              <Upload className="w-3.5 h-3.5" />
              Import
            </ActionButton>
            <ActionButton onClick={handleExport}>
              <Download className="w-3.5 h-3.5" />
              Export
            </ActionButton>
          </div>
        </SettingRow>
        <SettingRow
          compact={compact}
          label="Inspect saved configuration"
          description="View the live JSON state persisted in local storage."
        >
          <div className="flex items-center gap-2">
            <ActionButton onClick={handleCopyJson}>
              <Copy className="w-3.5 h-3.5" />
              Copy JSON
            </ActionButton>
            <ActionButton onClick={() => setShowJson((s) => !s)}>
              {showJson ? 'Hide' : 'Preview'}
            </ActionButton>
          </div>
        </SettingRow>
        {showJson && (
          <div className="px-4 py-3 bg-[#19191b]">
            <pre className="desktop-scroll max-h-[220px] overflow-auto text-[11px] leading-relaxed font-mono-tabular text-[#c9cbd1]">
              {JSON.stringify(settings, null, 2)}
            </pre>
          </div>
        )}
        <SettingRow
          id="adv-reset"
          highlighted={highlightedId === 'adv-reset'}
          compact={compact}
          label="Restore factory defaults"
          description="Clear all saved preferences and return SalahDesk to its initial configuration."
        >
          <ActionButton variant="danger" onClick={onRequestReset}>
            Restore defaults
          </ActionButton>
        </SettingRow>
      </SettingsCard>
    </div>
  );
}
