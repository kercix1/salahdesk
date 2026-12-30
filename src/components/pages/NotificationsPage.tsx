import { Volume2 } from 'lucide-react';
import {
  ActionButton,
  DropdownSelect,
  SectionHeading,
  SegmentedControl,
  SettingRow,
  SettingsCard,
  SliderControl,
  ToggleSwitch,
} from '../Controls';
import type { PageProps } from './GeneralPage';
import type { PrayerKey, SalahDeskSettings } from '../../types/settings';
import { PRAYER_META } from '../../utils/prayerTimes';
import { playPreviewTone } from '../../utils/sound';

const ALL_PRAYERS: PrayerKey[] = ['fajr', 'sunrise', 'dhuhr', 'asr', 'maghrib', 'isha'];

const TONE_OPTIONS: { value: SalahDeskSettings['adhanTone']; label: string; sublabel: string }[] = [
  { value: 'makkah-chime', label: 'Makkah Chime', sublabel: 'Soft ascending four-note reminder' },
  { value: 'soft-bell', label: 'Soft Bell', sublabel: 'Two gentle resonant tones' },
  { value: 'warm-chord', label: 'Warm Chord', sublabel: 'Sustained ambient harmonic chime' },
];

export function NotificationsPage({ settings, update, highlightedId, notify }: PageProps) {
  const compact = settings.density === 'compact';

  const handleTestSound = () => {
    const ok = playPreviewTone(settings.adhanTone, settings.adhanVolume);
    notify(ok ? 'Playing preview notification tone' : 'Audio playback unavailable');
  };

  return (
    <div>
      <SectionHeading title="Alerts" />
      <SettingsCard>
        <SettingRow
          id="not-enabled"
          highlighted={highlightedId === 'not-enabled'}
          compact={compact}
          label="Enable prayer reminders"
          description="Show desktop notifications when prayer times arrive or approach."
        >
          <ToggleSwitch
            label="Enable prayer reminders"
            checked={settings.notificationsEnabled}
            onChange={(v) => update('notificationsEnabled', v)}
          />
        </SettingRow>
        <SettingRow
          id="not-lead"
          highlighted={highlightedId === 'not-lead'}
          compact={compact}
          label="Reminder lead time"
          description="Send a gentle advance notice before the scheduled prayer time."
        >
          <SegmentedControl<string>
            label="Reminder lead time"
            value={String(settings.leadTimeMinutes)}
            onChange={(v) => update('leadTimeMinutes', Number(v))}
            options={[
              { value: '0', label: 'On time' },
              { value: '5', label: '5m' },
              { value: '10', label: '10m' },
              { value: '15', label: '15m' },
              { value: '30', label: '30m' },
            ]}
          />
        </SettingRow>
        <SettingRow
          id="not-duration"
          highlighted={highlightedId === 'not-duration'}
          compact={compact}
          label="Banner duration"
          description="How long the notification banner stays visible before auto-dismissing."
        >
          <SliderControl
            label="Banner duration"
            value={settings.toastDurationSeconds}
            min={3}
            max={20}
            step={1}
            unit="s"
            disabled={!settings.notificationsEnabled}
            onChange={(v) => update('toastDurationSeconds', v)}
          />
        </SettingRow>
      </SettingsCard>

      <SectionHeading title="Sound" />
      <SettingsCard>
        <SettingRow
          id="not-adhan"
          highlighted={highlightedId === 'not-adhan'}
          compact={compact}
          label="Play adhan audio chime"
          description="Accompany prayer reminders with a gentle audio chime."
        >
          <ToggleSwitch
            label="Play adhan audio chime"
            checked={settings.playAdhanAudio}
            disabled={!settings.notificationsEnabled}
            onChange={(v) => update('playAdhanAudio', v)}
          />
        </SettingRow>
        <SettingRow
          id="not-tone"
          highlighted={highlightedId === 'not-tone'}
          compact={compact}
          label="Notification tone"
          description="Select the chime played on reminders and preview it immediately."
        >
          <div className="flex items-center gap-2">
            <DropdownSelect
              label="Notification tone"
              value={settings.adhanTone}
              options={TONE_OPTIONS}
              minWidthClass="min-w-[162px]"
              onChange={(v) => update('adhanTone', v)}
            />
            <ActionButton onClick={handleTestSound}>
              <Volume2 className="w-3.5 h-3.5" />
              Test
            </ActionButton>
          </div>
        </SettingRow>
        <SettingRow
          id="not-volume"
          highlighted={highlightedId === 'not-volume'}
          compact={compact}
          label="Audio volume"
          description="Independent playback volume for salahdesk reminders."
        >
          <SliderControl
            label="Audio volume"
            value={settings.adhanVolume}
            min={10}
            max={100}
            step={5}
            unit="%"
            disabled={!settings.playAdhanAudio || !settings.notificationsEnabled}
            onChange={(v) => update('adhanVolume', v)}
          />
        </SettingRow>
      </SettingsCard>

      <SectionHeading title="Do Not Disturb" />
      <SettingsCard>
        <SettingRow
          id="not-quiet"
          highlighted={highlightedId === 'not-quiet'}
          compact={compact}
          label="Quiet hours"
          description="Silence audio chimes during your configured overnight window."
        >
          <ToggleSwitch
            label="Quiet hours"
            checked={settings.quietHoursEnabled}
            onChange={(v) => update('quietHoursEnabled', v)}
          />
        </SettingRow>
        {settings.quietHoursEnabled && (
          <SettingRow
            compact={compact}
            label="Quiet window"
            description="Audio alerts remain muted between start and end time."
          >
            <div className="flex items-center gap-2">
              <input
                type="time"
                aria-label="Quiet hours start"
                value={settings.quietHoursStart}
                onChange={(e) => update('quietHoursStart', e.target.value)}
                className="focus-ring bg-[#1c1c1e] border border-[var(--control-border)] px-2 py-[4px] text-[12px] font-mono-tabular text-[var(--text-primary)] outline-none"
                style={{ borderRadius: 'var(--control-radius)' }}
              />
              <span className="text-[11.5px] text-[var(--text-muted)]">to</span>
              <input
                type="time"
                aria-label="Quiet hours end"
                value={settings.quietHoursEnd}
                onChange={(e) => update('quietHoursEnd', e.target.value)}
                className="focus-ring bg-[#1c1c1e] border border-[var(--control-border)] px-2 py-[4px] text-[12px] font-mono-tabular text-[var(--text-primary)] outline-none"
                style={{ borderRadius: 'var(--control-radius)' }}
              />
            </div>
          </SettingRow>
        )}
      </SettingsCard>

      <SectionHeading title="Prayer Alerts" />
      <SettingsCard>
        <div id="not-per-prayer" data-setting-id="not-per-prayer" className={highlightedId === 'not-per-prayer' ? 'animate-setting-highlight' : ''}>
          {ALL_PRAYERS.map((key, idx) => (
            <div
              key={key}
              className={`flex items-center justify-between gap-3 px-4 ${
                compact ? 'py-2' : 'py-2.5'
              } ${idx > 0 ? 'border-t border-[var(--divider)]' : ''} hover:bg-white/[0.02] transition-colors`}
            >
              <div className="flex items-baseline gap-2.5">
                <span className="text-[13px] font-medium text-[var(--text-primary)]">
                  {PRAYER_META[key].name}
                </span>
                <span className="text-[11.5px] text-[var(--text-muted)]">
                  {PRAYER_META[key].arabic}
                </span>
              </div>
              <ToggleSwitch
                label={`Notify for ${PRAYER_META[key].name}`}
                disabled={!settings.notificationsEnabled}
                checked={settings.prayerAlerts[key]}
                onChange={(val) =>
                  update('prayerAlerts', {
                    ...settings.prayerAlerts,
                    [key]: val,
                  })
                }
              />
            </div>
          ))}
        </div>
      </SettingsCard>
    </div>
  );
}
