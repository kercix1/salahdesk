import {
  ActionButton,
  DropdownSelect,
  NumberStepper,
  SectionHeading,
  SegmentedControl,
  SettingRow,
  SettingsCard,
} from '../Controls';
import type { PageProps } from './GeneralPage';
import type {
  AsrMethod,
  CalculationMethodId,
  HighLatitudeRule,
  PrayerKey,
} from '../../types/settings';
import {
  CALCULATION_METHODS,
  formatCountdown,
  formatMinutes,
  PRAYER_META,
  type CalculatedSchedule,
} from '../../utils/prayerTimes';

const METHOD_OPTIONS = (Object.keys(CALCULATION_METHODS) as CalculationMethodId[]).map((id) => ({
  value: id,
  label: CALCULATION_METHODS[id].name,
  sublabel: CALCULATION_METHODS[id].description,
}));

const HIGH_LAT_OPTIONS: { value: HighLatitudeRule; label: string; sublabel: string }[] = [
  { value: 'angle-based', label: 'Angle-based', sublabel: 'Proportional portion of the night' },
  { value: 'middle-of-night', label: 'Middle of the night', sublabel: 'Cap Fajr/Isha at half night' },
  { value: 'seventh-of-night', label: 'One-seventh of night', sublabel: 'Cap Fajr/Isha at 1/7 night' },
  { value: 'none', label: 'No adjustment', sublabel: 'Use raw solar depression angles' },
];

const ALL_PRAYERS: PrayerKey[] = ['fajr', 'sunrise', 'dhuhr', 'asr', 'maghrib', 'isha'];

export function PrayerTimesPage({
  settings,
  update,
  highlightedId,
  notify,
  schedule,
}: PageProps & { schedule: CalculatedSchedule }) {
  const compact = settings.density === 'compact';
  const activeMethod = CALCULATION_METHODS[settings.calculationMethod];
  const hasOffsets = ALL_PRAYERS.some((k) => settings.prayerOffsets[k] !== 0);

  return (
    <div>
      <SectionHeading title="Schedule Engine" />
      <SettingsCard>
        <SettingRow
          id="pt-method"
          highlighted={highlightedId === 'pt-method'}
          compact={compact}
          label="Calculation method"
          description={activeMethod.description}
        >
          <DropdownSelect
            label="Calculation method"
            value={settings.calculationMethod}
            options={METHOD_OPTIONS}
            minWidthClass="min-w-[218px]"
            onChange={(v) => update('calculationMethod', v)}
          />
        </SettingRow>
        <SettingRow
          id="pt-asr"
          highlighted={highlightedId === 'pt-asr'}
          compact={compact}
          label="Asr juristic method"
          description="Shafi uses 1× shadow length; Hanafi uses 2× shadow length."
        >
          <SegmentedControl<AsrMethod>
            label="Asr juristic method"
            value={settings.asrMethod}
            onChange={(v) => update('asrMethod', v)}
            options={[
              { value: 'shafi', label: 'Shafi / Standard' },
              { value: 'hanafi', label: 'Hanafi' },
            ]}
          />
        </SettingRow>
        <SettingRow
          id="pt-high-lat"
          highlighted={highlightedId === 'pt-high-lat'}
          compact={compact}
          label="High latitude rule"
          description="Fallback calculation during summer months at northern or southern latitudes."
        >
          <DropdownSelect
            label="High latitude rule"
            value={settings.highLatitudeRule}
            options={HIGH_LAT_OPTIONS}
            onChange={(v) => update('highLatitudeRule', v)}
          />
        </SettingRow>
        <SettingRow
          id="pt-hijri-offset"
          highlighted={highlightedId === 'pt-hijri-offset'}
          compact={compact}
          label="Hijri date adjustment"
          description="Offset the lunar date by days to match your local moon sighting."
        >
          <NumberStepper
            label="Hijri date adjustment"
            value={settings.hijriOffsetDays}
            min={-3}
            max={3}
            signed
            suffix="d"
            onChange={(v) => update('hijriOffsetDays', v)}
          />
        </SettingRow>
      </SettingsCard>

      <SectionHeading
        title="Fine-Tuning Offsets"
        description="Apply per-prayer minute corrections to match your local mosque timetable."
      />
      <SettingsCard>
        <div id="pt-offsets" data-setting-id="pt-offsets" className={highlightedId === 'pt-offsets' ? 'animate-setting-highlight' : ''}>
          {ALL_PRAYERS.map((key, idx) => (
            <div
              key={key}
              className={`flex items-center justify-between gap-3 px-4 ${
                compact ? 'py-2' : 'py-2.5'
              } ${idx > 0 ? 'border-t border-[var(--divider)]' : ''} hover:bg-white/[0.02] transition-colors`}
            >
              <div className="flex items-baseline gap-2.5 min-w-0">
                <span className="text-[13px] font-medium text-[var(--text-primary)]">
                  {PRAYER_META[key].name}
                </span>
                <span className="text-[11.5px] text-[var(--text-muted)]">
                  {PRAYER_META[key].arabic}
                </span>
              </div>
              <div className="flex items-center gap-4 shrink-0">
                <span className="text-[12px] font-mono-tabular text-[var(--text-secondary)]">
                  {formatMinutes(schedule.timesMinutes[key], settings.clockFormat)}
                </span>
                <NumberStepper
                  label={`${PRAYER_META[key].name} offset`}
                  value={settings.prayerOffsets[key]}
                  min={-60}
                  max={60}
                  signed
                  suffix="m"
                  onChange={(val) =>
                    update('prayerOffsets', {
                      ...settings.prayerOffsets,
                      [key]: val,
                    })
                  }
                />
              </div>
            </div>
          ))}
        </div>
        {hasOffsets && (
          <div className="px-4 py-2.5 flex items-center justify-between">
            <span className="text-[11.5px] text-[var(--text-secondary)]">
              Custom offsets are active.
            </span>
            <ActionButton
              onClick={() => {
                update('prayerOffsets', { fajr: 0, sunrise: 0, dhuhr: 0, asr: 0, maghrib: 0, isha: 0 });
                notify('Prayer minute offsets cleared');
              }}
            >
              Clear offsets
            </ActionButton>
          </div>
        )}
      </SettingsCard>

      <SectionHeading title="Daily Schedule" />
      <SettingsCard>
        <div id="pt-preview" data-setting-id="pt-preview" className={`px-4 py-3 ${highlightedId === 'pt-preview' ? 'animate-setting-highlight' : ''}`}>
          <div className="flex items-center justify-between gap-2 mb-3">
            <div className="text-[12px] text-[var(--text-secondary)]">
              {settings.cityName}, {settings.countryName}
              {settings.showHijriDate && schedule.hijriDateLabel ? ` · ${schedule.hijriDateLabel}` : ''}
            </div>
            <div className="text-[11.5px] font-mono-tabular text-[var(--text-primary)] whitespace-nowrap">
              Next: <span style={{ color: 'var(--accent)' }}>{PRAYER_META[schedule.nextPrayer].name}</span> in{' '}
              {formatCountdown(schedule.countdownSeconds, settings.showSeconds)}
            </div>
          </div>
          <div className="grid grid-cols-3 sm:grid-cols-6 gap-2">
            {ALL_PRAYERS.map((key) => {
              const isNext = key === schedule.nextPrayer;
              return (
                <div
                  key={key}
                  className="px-2.5 py-2 text-center border transition-colors"
                  style={{
                    borderRadius: 'var(--control-radius)',
                    backgroundColor: isNext ? 'var(--accent-soft)' : 'rgba(255,255,255,0.025)',
                    borderColor: isNext ? 'var(--accent)' : 'rgba(255,255,255,0.06)',
                  }}
                >
                  <div className="text-[11px] text-[var(--text-secondary)]">
                    {PRAYER_META[key].name}
                  </div>
                  <div className="text-[12px] font-mono-tabular font-medium text-white mt-0.5 whitespace-nowrap">
                    {formatMinutes(schedule.timesMinutes[key], settings.clockFormat)}
                  </div>
                </div>
              );
            })}
          </div>
        </div>
      </SettingsCard>
    </div>
  );
}
