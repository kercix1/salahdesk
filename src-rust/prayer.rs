use crate::settings::{AsrMethod, CalculationMethod, ClockFormat, HighLatitudeRule, Settings};
use std::f64::consts::PI;

const D2R: f64 = PI / 180.0;
const R2D: f64 = 180.0 / PI;

pub const PRAYER_NAMES: [&str; 6] = ["Fajr", "Sunrise", "Dhuhr", "Asr", "Maghrib", "Isha"];
pub const PRAYER_ARABIC: [&str; 6] = [
    "\u{0627}\u{0644}\u{0641}\u{062C}\u{0631}",
    "\u{0627}\u{0644}\u{0634}\u{0631}\u{0648}\u{0642}",
    "\u{0627}\u{0644}\u{0638}\u{0647}\u{0631}",
    "\u{0627}\u{0644}\u{0639}\u{0635}\u{0631}",
    "\u{0627}\u{0644}\u{0645}\u{063A}\u{0631}\u{0628}",
    "\u{0627}\u{0644}\u{0639}\u{0634}\u{0627}\u{0621}",
];

#[derive(Debug, Clone)]
pub struct Schedule {
    pub minutes: [i32; 6],
    pub next_index: usize,
    pub countdown_seconds: i32,
    pub progress: f32,
}

fn fix_angle(a: f64) -> f64 {
    let mut r = a - 360.0 * (a / 360.0).floor();
    if r < 0.0 {
        r += 360.0;
    }
    r
}

fn fix_hour(h: f64) -> f64 {
    let mut r = h - 24.0 * (h / 24.0).floor();
    if r < 0.0 {
        r += 24.0;
    }
    r
}

fn julian_date(year: i32, month: i32, day: i32) -> f64 {
    let mut y = year;
    let mut m = month;
    if m <= 2 {
        y -= 1;
        m += 12;
    }
    let a = (y as f64 / 100.0).floor();
    let b = 2.0 - a + (a / 4.0).floor();
    (365.25 * (y as f64 + 4716.0)).floor()
        + (30.6001 * (m as f64 + 1.0)).floor()
        + day as f64
        + b
        - 1524.5
}

fn sun_position(jd: f64) -> (f64, f64) {
    let d = jd - 2451545.0;
    let g = fix_angle(357.529 + 0.98560028 * d);
    let q = fix_angle(280.459 + 0.98564736 * d);
    let l = fix_angle(q + 1.915 * (g * D2R).sin() + 0.020 * (2.0 * g * D2R).sin());
    let e = 23.439 - 0.00000036 * d;
    let ra = ((e * D2R).cos() * (l * D2R).sin()).atan2((l * D2R).cos()) * R2D / 15.0;
    let decl = ((e * D2R).sin() * (l * D2R).sin()).asin() * R2D;
    let eqt = q / 15.0 - fix_hour(ra);
    (decl, eqt)
}

fn sun_angle_offset(angle: f64, lat: f64, decl: f64) -> Option<f64> {
    let num = -(angle * D2R).sin() - (lat * D2R).sin() * (decl * D2R).sin();
    let den = (lat * D2R).cos() * (decl * D2R).cos();
    let cos_h = num / den;
    if !(-1.0..=1.0).contains(&cos_h) {
        return None;
    }
    Some(cos_h.acos() * R2D / 15.0)
}

fn adjust_high_lat(
    raw: Option<f64>,
    base: f64,
    night_dur: f64,
    angle: f64,
    is_morning: bool,
    rule: HighLatitudeRule,
) -> f64 {
    if let Some(v) = raw {
        if v.is_finite() {
            return v;
        }
    }
    let portion = match rule {
        HighLatitudeRule::MiddleOfNight => 0.5,
        HighLatitudeRule::SeventhOfNight => 1.0 / 7.0,
        HighLatitudeRule::AngleBased => angle / 60.0,
        HighLatitudeRule::None => return base,
    };
    let diff = portion * night_dur;
    if is_morning {
        base - diff
    } else {
        base + diff
    }
}

fn wrap_minutes(hours: f64, offset_min: i32) -> i32 {
    let total = (hours * 60.0).round() as i32 + offset_min;
    ((total % 1440) + 1440) % 1440
}

pub fn calculate_schedule(
    settings: &Settings,
    year: i32,
    month: i32,
    day: i32,
    now_hour: i32,
    now_min: i32,
    now_sec: i32,
) -> Schedule {
    let (fajr_angle, isha_angle, isha_min, maghrib_angle) = match settings.calculation_method {
        CalculationMethod::Mwl => (18.0, Some(17.0), None, None),
        CalculationMethod::Isna => (15.0, Some(15.0), None, None),
        CalculationMethod::Egypt => (19.5, Some(17.5), None, None),
        CalculationMethod::Makkah => (18.5, None, Some(90.0), None),
        CalculationMethod::Karachi => (18.0, Some(18.0), None, None),
        CalculationMethod::Tehran => (17.7, Some(14.0), None, Some(4.5)),
        CalculationMethod::Jafari => (16.0, Some(14.0), None, Some(4.0)),
    };

    let jd = julian_date(year, month, day) - settings.longitude / (15.0 * 24.0);
    let (decl, eqt) = sun_position(jd + 0.5);

    let dhuhr = fix_hour(12.0 + settings.timezone_offset_hours as f64 - settings.longitude / 15.0 - eqt);
    let elev = settings.elevation_meters.max(0) as f64;
    let rise_angle = 0.833 + 0.0347 * elev.sqrt();
    let rise_off = sun_angle_offset(rise_angle, settings.latitude, decl).unwrap_or(6.0);
    let sunrise = dhuhr - rise_off;
    let sunset = dhuhr + rise_off;
    let night_dur = fix_hour(sunrise + 24.0 - sunset);

    let raw_fajr = sun_angle_offset(fajr_angle, settings.latitude, decl).map(|o| dhuhr - o);
    let fajr = adjust_high_lat(
        raw_fajr,
        sunrise,
        night_dur,
        fajr_angle,
        true,
        settings.high_latitude_rule,
    );

    let shadow_factor = match settings.asr_method {
        AsrMethod::Shafi => 1.0,
        AsrMethod::Hanafi => 2.0,
    };
    let asr_angle = -(1.0 / (shadow_factor + ((settings.latitude - decl).abs() * D2R).tan())).atan() * R2D;
    let asr = dhuhr + sun_angle_offset(asr_angle, settings.latitude, decl).unwrap_or(4.0);

    let maghrib = if let Some(ma) = maghrib_angle {
        dhuhr + sun_angle_offset(ma, settings.latitude, decl).unwrap_or(rise_off)
    } else {
        sunset
    };

    let isha = if let Some(im) = isha_min {
        maghrib + im / 60.0
    } else {
        let ia = isha_angle.unwrap_or(17.0);
        let raw_isha = sun_angle_offset(ia, settings.latitude, decl).map(|o| dhuhr + o);
        adjust_high_lat(
            raw_isha,
            sunset,
            night_dur,
            ia,
            false,
            settings.high_latitude_rule,
        )
    };

    let minutes = [
        wrap_minutes(fajr, settings.offsets.fajr),
        wrap_minutes(sunrise, settings.offsets.sunrise),
        wrap_minutes(dhuhr, settings.offsets.dhuhr),
        wrap_minutes(asr, settings.offsets.asr),
        wrap_minutes(maghrib, settings.offsets.maghrib),
        wrap_minutes(isha, settings.offsets.isha),
    ];

    let now_sec_day = now_hour * 3600 + now_min * 60 + now_sec;
    let mut next_index = 0;
    let mut prev_index = 5;
    let mut found = false;

    for (i, &m) in minutes.iter().enumerate() {
        if m * 60 > now_sec_day {
            next_index = i;
            prev_index = (i + 5) % 6;
            found = true;
            break;
        }
    }

    let (countdown_seconds, span) = if found {
        let prev_s = minutes[prev_index] * 60;
        let next_s = minutes[next_index] * 60;
        let span = if next_s > prev_s {
            next_s - prev_s
        } else {
            next_s + 86400 - prev_s
        };
        (next_s - now_sec_day, span)
    } else {
        let fajr_s = minutes[0] * 60;
        let isha_s = minutes[5] * 60;
        (fajr_s + 86400 - now_sec_day, fajr_s + 86400 - isha_s)
    };

    let progress = if span > 0 {
        ((span - countdown_seconds) as f32 / span as f32).clamp(0.0, 1.0)
    } else {
        0.0
    };

    Schedule {
        minutes,
        next_index,
        countdown_seconds,
        progress,
    }
}

pub fn format_minutes(total_minutes: i32, fmt: ClockFormat) -> String {
    let m = ((total_minutes % 1440) + 1440) % 1440;
    let h24 = m / 60;
    let min = m % 60;
    match fmt {
        ClockFormat::Hour24 => format!("{:02}:{:02}", h24, min),
        ClockFormat::Hour12 => {
            let period = if h24 >= 12 { "PM" } else { "AM" };
            let h12 = if h24 % 12 == 0 { 12 } else { h24 % 12 };
            format!("{}:{:02} {}", h12, min, period)
        }
    }
}

pub fn format_countdown(seconds: i32, show_seconds: bool) -> String {
    let s = seconds.max(0);
    let hrs = s / 3600;
    let mins = (s % 3600) / 60;
    let secs = s % 60;
    if show_seconds {
        format!("{:02}:{:02}:{:02}", hrs, mins, secs)
    } else if hrs > 0 {
        format!("{}h {:02}m", hrs, mins)
    } else {
        format!("{}m", mins)
    }
}

pub fn calculate_qibla_bearing(latitude: f64, longitude: f64) -> f64 {
    let kaaba_lat = 21.4225 * D2R;
    let kaaba_lon = 39.8262 * D2R;
    let lat = latitude * D2R;
    let d_lon = kaaba_lon - longitude * D2R;
    let y = d_lon.sin() * kaaba_lat.cos();
    let x = lat.cos() * kaaba_lat.sin() - lat.sin() * kaaba_lat.cos() * d_lon.cos();
    fix_angle(y.atan2(x) * R2D)
}

pub fn bearing_to_cardinal(deg: f64) -> &'static str {
    const DIRS: [&str; 8] = ["N", "NE", "E", "SE", "S", "SW", "W", "NW"];
    DIRS[((fix_angle(deg) / 45.0).round() as usize) % 8]
}
