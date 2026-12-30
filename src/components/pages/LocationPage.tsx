import { useState } from 'react';
import { Compass, LocateFixed } from 'lucide-react';
import {
  ActionButton,
  DropdownSelect,
  SectionHeading,
  SettingRow,
  SettingsCard,
  ToggleSwitch,
} from '../Controls';
import type { PageProps } from './GeneralPage';
import { CITY_PRESETS } from '../../types/settings';
import { bearingToCardinal, calculateQiblaBearing } from '../../utils/prayerTimes';

const TIMEZONE_OPTIONS = Array.from({ length: 27 }, (_, i) => {
  const offset = i - 12;
  const label = `UTC${offset >= 0 ? `+${offset}` : offset}:00`;
  return { value: offset, label };
});

export function LocationPage({ settings, update, highlightedId, notify }: PageProps) {
  const compact = settings.density === 'compact';
  const [locating, setLocating] = useState(false);

  const qibla = calculateQiblaBearing(settings.latitude, settings.longitude);
  const cardinal = bearingToCardinal(qibla);

  const cityOptions = CITY_PRESETS.map((c) => ({
    value: c.city,
    label: c.city,
    sublabel: `${c.country} · ${c.lat.toFixed(2)}°, ${c.lon.toFixed(2)}°`,
  }));

  const handleSelectCity = (cityName: string) => {
    const preset = CITY_PRESETS.find((c) => c.city === cityName);
    if (!preset) return;
    update('cityName', preset.city);
    update('countryName', preset.country);
    update('latitude', preset.lat);
    update('longitude', preset.lon);
    update('elevationMeters', preset.elevation);
    update('timezoneOffsetHours', preset.tz);
    update('calculationMethod', preset.method);
    notify(`Location updated to ${preset.city}, ${preset.country}`);
  };

  const handleDetectLocation = () => {
    if (!navigator.geolocation) {
      notify('Geolocation is not available in this browser');
      return;
    }
    setLocating(true);
    navigator.geolocation.getCurrentPosition(
      (pos) => {
        const lat = Number(pos.coords.latitude.toFixed(4));
        const lon = Number(pos.coords.longitude.toFixed(4));
        const elev = pos.coords.altitude ? Math.round(pos.coords.altitude) : 0;
        const tzOffset = Math.round(-new Date().getTimezoneOffset() / 60);
        update('cityName', 'Current Location');
        update('countryName', 'Detected');
        update('latitude', lat);
        update('longitude', lon);
        update('elevationMeters', elev);
        update('timezoneOffsetHours', tzOffset);
        setLocating(false);
        notify(`Coordinates detected: ${lat}°, ${lon}°`);
      },
      () => {
        setLocating(false);
        notify('Location permission denied — choose a city preset or enter coordinates');
      },
      { timeout: 8000 }
    );
  };

  return (
    <div>
      <SectionHeading title="Active Location" />
      <SettingsCard>
        <SettingRow
          id="loc-city"
          highlighted={highlightedId === 'loc-city'}
          compact={compact}
          label="City preset"
          description="Sets coordinates, elevation, timezone, and the recommended regional method."
        >
          <DropdownSelect
            label="City preset"
            value={CITY_PRESETS.some((c) => c.city === settings.cityName) ? settings.cityName : 'London'}
            options={cityOptions}
            onChange={handleSelectCity}
          />
        </SettingRow>
        <SettingRow
          id="loc-auto"
          highlighted={highlightedId === 'loc-auto'}
          compact={compact}
          label="Automatic location detection"
          description="Allow salahdesk to update coordinates automatically when traveling."
        >
          <div className="flex items-center gap-2.5">
            <ActionButton onClick={handleDetectLocation} disabled={locating}>
              <LocateFixed className="w-3.5 h-3.5" />
              {locating ? 'Detecting…' : 'Detect now'}
            </ActionButton>
            <ToggleSwitch
              label="Automatic location detection"
              checked={settings.autoDetectLocation}
              onChange={(v) => update('autoDetectLocation', v)}
            />
          </div>
        </SettingRow>
      </SettingsCard>

      <SectionHeading title="Manual Coordinates" />
      <SettingsCard>
        <div id="loc-coords" data-setting-id="loc-coords" className={highlightedId === 'loc-coords' ? 'animate-setting-highlight' : ''}>
          <SettingRow
            compact={compact}
            label="Latitude"
            description="Decimal degrees from -90 (South) to +90 (North)."
          >
            <input
              type="number"
              step="0.0001"
              min={-90}
              max={90}
              aria-label="Latitude"
              value={settings.latitude}
              onChange={(e) => {
                const v = parseFloat(e.target.value);
                if (Number.isFinite(v) && v >= -90 && v <= 90) update('latitude', v);
              }}
              className="focus-ring w-[124px] bg-[#1c1c1e] border border-[var(--control-border)] px-2.5 py-[5px] text-right text-[12px] font-mono-tabular text-[var(--text-primary)] outline-none"
              style={{ borderRadius: 'var(--control-radius)' }}
            />
          </SettingRow>
          <SettingRow
            compact={compact}
            label="Longitude"
            description="Decimal degrees from -180 (West) to +180 (East)."
          >
            <input
              type="number"
              step="0.0001"
              min={-180}
              max={180}
              aria-label="Longitude"
              value={settings.longitude}
              onChange={(e) => {
                const v = parseFloat(e.target.value);
                if (Number.isFinite(v) && v >= -180 && v <= 180) update('longitude', v);
              }}
              className="focus-ring w-[124px] bg-[#1c1c1e] border border-[var(--control-border)] px-2.5 py-[5px] text-right text-[12px] font-mono-tabular text-[var(--text-primary)] outline-none"
              style={{ borderRadius: 'var(--control-radius)' }}
            />
          </SettingRow>
          <SettingRow
            compact={compact}
            label="Elevation"
            description="Meters above sea level used to refine Sunrise and Maghrib horizon dip."
          >
            <div className="flex items-center gap-1.5">
              <input
                type="number"
                step="1"
                min={0}
                max={6000}
                aria-label="Elevation in meters"
                value={settings.elevationMeters}
                onChange={(e) => {
                  const v = parseInt(e.target.value, 10);
                  if (Number.isFinite(v) && v >= 0 && v <= 6000) update('elevationMeters', v);
                }}
                className="focus-ring w-[96px] bg-[#1c1c1e] border border-[var(--control-border)] px-2.5 py-[5px] text-right text-[12px] font-mono-tabular text-[var(--text-primary)] outline-none"
                style={{ borderRadius: 'var(--control-radius)' }}
              />
              <span className="text-[11.5px] text-[var(--text-secondary)]">m</span>
            </div>
          </SettingRow>
        </div>
        <SettingRow
          id="loc-tz"
          highlighted={highlightedId === 'loc-tz'}
          compact={compact}
          label="UTC timezone offset"
          description="Fixed offset from Coordinated Universal Time for prayer schedule calculation."
        >
          <DropdownSelect
            label="UTC timezone offset"
            value={settings.timezoneOffsetHours}
            options={TIMEZONE_OPTIONS}
            minWidthClass="min-w-[138px]"
            onChange={(v) => update('timezoneOffsetHours', v)}
          />
        </SettingRow>
      </SettingsCard>

      <SectionHeading title="Qibla Bearing" />
      <SettingsCard>
        <div
          id="loc-qibla"
          data-setting-id="loc-qibla"
          className={`px-4 py-4 flex items-center justify-between gap-4 ${
            highlightedId === 'loc-qibla' ? 'animate-setting-highlight' : ''
          }`}
        >
          <div>
            <div className="flex items-center gap-1.5 text-[13px] font-medium text-[var(--text-primary)]">
              <Compass className="w-4 h-4 text-[var(--text-secondary)]" />
              <span>Direction to Makkah</span>
            </div>
            <div className="text-[11.5px] text-[var(--text-secondary)] mt-1">
              Great-circle bearing clockwise from true north for {settings.cityName}.
            </div>
            <div className="mt-2.5 text-[22px] font-semibold font-mono-tabular text-white tracking-tight">
              {qibla.toFixed(1)}° <span className="text-[13px] font-medium text-[var(--text-secondary)]">{cardinal}</span>
            </div>
          </div>

          {/* Crisp minimal Qibla compass */}
          <div className="w-[74px] h-[74px] shrink-0 rounded-full bg-[#1c1c1e] border border-white/[0.1] relative flex items-center justify-center">
            <span className="absolute top-1 text-[9px] font-mono-tabular text-[#8a8a93]">N</span>
            <span className="absolute bottom-1 text-[9px] font-mono-tabular text-[#67676e]">S</span>
            <span className="absolute left-1.5 text-[9px] font-mono-tabular text-[#67676e]">W</span>
            <span className="absolute right-1.5 text-[9px] font-mono-tabular text-[#67676e]">E</span>
            <svg
              viewBox="0 0 64 64"
              className="w-[48px] h-[48px] transition-transform duration-300 ease-out"
              style={{ transform: `rotate(${qibla}deg)` }}
            >
              <polygon points="32,8 37,32 32,28 27,32" fill="var(--accent)" />
              <polygon points="32,56 36,32 32,35 28,32" fill="#4f4f56" />
              <circle cx="32" cy="32" r="3" fill="#f2f2f3" />
            </svg>
          </div>
        </div>
      </SettingsCard>
    </div>
  );
}
