import type {
  AsrMethod,
  CalculationMethodId,
  ClockFormat,
  HighLatitudeRule,
  PrayerKey,
  SalahDeskSettings,
} from '../types/settings';

export const PRAYER_META: Record<PrayerKey, { name: string; arabic: string }> = {
  fajr: { name: 'Fajr', arabic: 'الفجر' },
  sunrise: { name: 'Sunrise', arabic: 'الشروق' },
  dhuhr: { name: 'Dhuhr', arabic: 'الظهر' },
  asr: { name: 'Asr', arabic: 'العصر' },
  maghrib: { name: 'Maghrib', arabic: 'المغرب' },
  isha: { name: 'Isha', arabic: 'العشاء' },
};

export const CALCULATION_METHODS: Record<
  CalculationMethodId,
  { name: string; fajrAngle: number; ishaAngle?: number; ishaMinutes?: number; maghribAngle?: number; description: string }
> = {
  mwl: {
    name: 'Muslim World League',
    fajrAngle: 18,
    ishaAngle: 17,
    description: 'Standard for Europe, Far East, and parts of the Americas',
  },
  isna: {
    name: 'ISNA (North America)',
    fajrAngle: 15,
    ishaAngle: 15,
    description: 'Islamic Society of North America — 15° Fajr and Isha angles',
  },
  egypt: {
    name: 'Egyptian General Authority',
    fajrAngle: 19.5,
    ishaAngle: 17.5,
    description: 'Used across Egypt, Africa, and parts of the Middle East',
  },
  makkah: {
    name: 'Umm al-Qura (Makkah)',
    fajrAngle: 18.5,
    ishaMinutes: 90,
    description: 'Used in Saudi Arabia — Isha 90 min after Maghrib',
  },
  karachi: {
    name: 'University of Karachi',
    fajrAngle: 18,
    ishaAngle: 18,
    description: 'Used in Pakistan, Bangladesh, India, and Afghanistan',
  },
  tehran: {
    name: 'University of Tehran',
    fajrAngle: 17.7,
    ishaAngle: 14,
    maghribAngle: 4.5,
    description: 'Institute of Geophysics, University of Tehran',
  },
  jafari: {
    name: 'Shia Ithna-Ashari (Jafari)',
    fajrAngle: 16,
    ishaAngle: 14,
    maghribAngle: 4,
    description: 'Leva Research Institute, Qum parameters',
  },
};

const D2R = Math.PI / 180;
const R2D = 180 / Math.PI;

function fixAngle(angle: number): number {
  let a = angle - 360 * Math.floor(angle / 360);
  if (a < 0) a += 360;
  return a;
}

function fixHour(hour: number): number {
  let h = hour - 24 * Math.floor(hour / 24);
  if (h < 0) h += 24;
  return h;
}

function julianDate(year: number, month: number, day: number): number {
  let y = year;
  let m = month;
  if (m <= 2) {
    y -= 1;
    m += 12;
  }
  const A = Math.floor(y / 100);
  const B = 2 - A + Math.floor(A / 4);
  return Math.floor(365.25 * (y + 4716)) + Math.floor(30.6001 * (m + 1)) + day + B - 1524.5;
}

function sunPosition(jd: number): { decl: number; eqt: number } {
  const D = jd - 2451545.0;
  const g = fixAngle(357.529 + 0.98560028 * D);
  const q = fixAngle(280.459 + 0.98564736 * D);
  const L = fixAngle(q + 1.915 * Math.sin(g * D2R) + 0.02 * Math.sin(2 * g * D2R));
  const e = 23.439 - 0.00000036 * D;
  const RA = (Math.atan2(Math.cos(e * D2R) * Math.sin(L * D2R), Math.cos(L * D2R)) * R2D) / 15;
  const decl = Math.asin(Math.sin(e * D2R) * Math.sin(L * D2R)) * R2D;
  const eqt = q / 15 - fixHour(RA);
  return { decl, eqt };
}

function sunAngleOffset(
  angle: number,
  lat: number,
  decl: number
): number | null {
  const numerator = -Math.sin(angle * D2R) - Math.sin(lat * D2R) * Math.sin(decl * D2R);
  const denominator = Math.cos(lat * D2R) * Math.cos(decl * D2R);
  const cosH = numerator / denominator;
  if (cosH < -1 || cosH > 1) return null;
  return (Math.acos(cosH) * R2D) / 15;
}

function asrOffset(asrMethod: AsrMethod, lat: number, decl: number): number {
  const shadowFactor = asrMethod === 'hanafi' ? 2 : 1;
  const angle = -Math.atan(1 / (shadowFactor + Math.tan(Math.abs(lat - decl) * D2R))) * R2D;
  const result = sunAngleOffset(angle, lat, decl);
  return result ?? 4;
}

export interface CalculatedSchedule {
  timesMinutes: Record<PrayerKey, number>;
  nextPrayer: PrayerKey;
  previousPrayer: PrayerKey;
  countdownSeconds: number;
  progressPercent: number;
  hijriDateLabel: string;
}

function adjustHighLatitude(
  prayerTime: number | null,
  base: number,
  nightDuration: number,
  angle: number,
  isMorning: boolean,
  rule: HighLatitudeRule
): number {
  if (prayerTime !== null && Number.isFinite(prayerTime)) {
    return prayerTime;
  }
  let portion = 0.5;
  if (rule === 'seventh-of-night') portion = 1 / 7;
  else if (rule === 'angle-based') portion = angle / 60;
  else if (rule === 'none') return base;
  const diff = portion * nightDuration;
  return isMorning ? base - diff : base + diff;
}

function getHijriLabel(date: Date, offsetDays: number): string {
  try {
    const adjusted = new Date(date.getTime() + offsetDays * 86400000);
    return new Intl.DateTimeFormat('en-TN-u-ca-islamic-umalqura', {
      day: 'numeric',
      month: 'long',
      year: 'numeric',
    }).format(adjusted);
  } catch {
    return '';
  }
}

export function calculatePrayerSchedule(settings: SalahDeskSettings, now: Date): CalculatedSchedule {
  const { latitude, longitude, elevationMeters, timezoneOffsetHours } = settings;
  const method = CALCULATION_METHODS[settings.calculationMethod];
  const jd = julianDate(now.getFullYear(), now.getMonth() + 1, now.getDate()) - longitude / (15 * 24);
  const { decl, eqt } = sunPosition(jd + 0.5);

  const dhuhrHour = fixHour(12 + timezoneOffsetHours - longitude / 15 - eqt);
  const sunriseAngle = 0.833 + 0.0347 * Math.sqrt(Math.max(0, elevationMeters));

  const riseOff = sunAngleOffset(sunriseAngle, latitude, decl) ?? 6;
  const sunriseHour = dhuhrHour - riseOff;
  const sunsetHour = dhuhrHour + riseOff;

  const nightDuration = fixHour(sunriseHour + 24 - sunsetHour);

  const fajrOff = sunAngleOffset(method.fajrAngle, latitude, decl);
  const rawFajr = fajrOff !== null ? dhuhrHour - fajrOff : null;
  const fajrHour = adjustHighLatitude(
    rawFajr,
    sunriseHour,
    nightDuration,
    method.fajrAngle,
    true,
    settings.highLatitudeRule
  );

  const asrHour = dhuhrHour + asrOffset(settings.asrMethod, latitude, decl);

  const maghribHour =
    method.maghribAngle !== undefined
      ? dhuhrHour + (sunAngleOffset(method.maghribAngle, latitude, decl) ?? riseOff)
      : sunsetHour;

  let ishaHour: number;
  if (method.ishaMinutes !== undefined) {
    ishaHour = maghribHour + method.ishaMinutes / 60;
  } else {
    const ishaAngle = method.ishaAngle ?? 17;
    const ishaOff = sunAngleOffset(ishaAngle, latitude, decl);
    const rawIsha = ishaOff !== null ? dhuhrHour + ishaOff : null;
    ishaHour = adjustHighLatitude(
      rawIsha,
      sunsetHour,
      nightDuration,
      ishaAngle,
      false,
      settings.highLatitudeRule
    );
  }

  const wrapMinutes = (hours: number, offsetMin: number): number => {
    const total = Math.round(hours * 60 + offsetMin);
    return ((total % 1440) + 1440) % 1440;
  };

  const timesMinutes: Record<PrayerKey, number> = {
    fajr: wrapMinutes(fajrHour, settings.prayerOffsets.fajr),
    sunrise: wrapMinutes(sunriseHour, settings.prayerOffsets.sunrise),
    dhuhr: wrapMinutes(dhuhrHour, settings.prayerOffsets.dhuhr),
    asr: wrapMinutes(asrHour, settings.prayerOffsets.asr),
    maghrib: wrapMinutes(maghribHour, settings.prayerOffsets.maghrib),
    isha: wrapMinutes(ishaHour, settings.prayerOffsets.isha),
  };

  const nowSeconds = now.getHours() * 3600 + now.getMinutes() * 60 + now.getSeconds();
  const order: PrayerKey[] = ['fajr', 'sunrise', 'dhuhr', 'asr', 'maghrib', 'isha'];

  let nextPrayer: PrayerKey = 'fajr';
  let previousPrayer: PrayerKey = 'isha';
  let found = false;

  for (let i = 0; i < order.length; i++) {
    const key = order[i];
    if (timesMinutes[key] * 60 > nowSeconds) {
      nextPrayer = key;
      previousPrayer = order[(i - 1 + order.length) % order.length];
      found = true;
      break;
    }
  }

  let countdownSeconds: number;
  let spanSeconds: number;
  if (found) {
    countdownSeconds = timesMinutes[nextPrayer] * 60 - nowSeconds;
    const prevSec = timesMinutes[previousPrayer] * 60;
    const nextSec = timesMinutes[nextPrayer] * 60;
    spanSeconds = nextSec > prevSec ? nextSec - prevSec : nextSec + 86400 - prevSec;
  } else {
    nextPrayer = 'fajr';
    previousPrayer = 'isha';
    countdownSeconds = timesMinutes.fajr * 60 + 86400 - nowSeconds;
    spanSeconds = timesMinutes.fajr * 60 + 86400 - timesMinutes.isha * 60;
  }

  const progressPercent =
    spanSeconds > 0 ? Math.min(100, Math.max(0, ((spanSeconds - countdownSeconds) / spanSeconds) * 100)) : 0;

  return {
    timesMinutes,
    nextPrayer,
    previousPrayer,
    countdownSeconds,
    progressPercent,
    hijriDateLabel: getHijriLabel(now, settings.hijriOffsetDays),
  };
}

export function formatMinutes(totalMinutes: number, clockFormat: ClockFormat): string {
  const m = ((Math.round(totalMinutes) % 1440) + 1440) % 1440;
  const h24 = Math.floor(m / 60);
  const min = m % 60;
  const mm = String(min).padStart(2, '0');
  if (clockFormat === '24h') {
    return `${String(h24).padStart(2, '0')}:${mm}`;
  }
  const period = h24 >= 12 ? 'PM' : 'AM';
  const h12 = h24 % 12 === 0 ? 12 : h24 % 12;
  return `${h12}:${mm} ${period}`;
}

export function formatCountdown(totalSeconds: number, showSeconds: boolean): string {
  const s = Math.max(0, Math.floor(totalSeconds));
  const hrs = Math.floor(s / 3600);
  const mins = Math.floor((s % 3600) / 60);
  const secs = s % 60;
  if (showSeconds) {
    return `${String(hrs).padStart(2, '0')}:${String(mins).padStart(2, '0')}:${String(secs).padStart(2, '0')}`;
  }
  return hrs > 0 ? `${hrs}h ${String(mins).padStart(2, '0')}m` : `${mins}m`;
}

export function calculateQiblaBearing(latitude: number, longitude: number): number {
  const kaabaLat = 21.4225 * D2R;
  const kaabaLon = 39.8262 * D2R;
  const lat = latitude * D2R;
  const dLon = kaabaLon - longitude * D2R;
  const y = Math.sin(dLon) * Math.cos(kaabaLat);
  const x = Math.cos(lat) * Math.sin(kaabaLat) - Math.sin(lat) * Math.cos(kaabaLat) * Math.cos(dLon);
  return fixAngle(Math.atan2(y, x) * R2D);
}

export function bearingToCardinal(deg: number): string {
  const dirs = ['N', 'NE', 'E', 'SE', 'S', 'SW', 'W', 'NW'];
  return dirs[Math.round(fixAngle(deg) / 45) % 8];
}
