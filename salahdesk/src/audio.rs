use crate::settings::{Settings, SoundPreset};
use std::f32::consts::PI;
use std::ffi::c_void;
use std::fs;
use std::path::{Path, PathBuf};

const DEFAULT_ADHAN_MP3: &[u8] = include_bytes!("../assets/adhan_default.mp3");
const MAX_DOWNLOAD_BYTES: u64 = 25 * 1024 * 1024;

#[link(name = "winmm")]
extern "system" {
    fn mciSendStringW(
        lpsz_command: *const u16,
        lpsz_return_string: *mut u16,
        cch_return: u32,
        hwnd_callback: *mut c_void,
    ) -> u32;
}

#[link(name = "urlmon")]
extern "system" {
    fn URLDownloadToFileW(
        p_caller: *mut c_void,
        sz_url: *const u16,
        sz_file_name: *const u16,
        dw_reserved: u32,
        lpfn_cb: *mut c_void,
    ) -> i32;
}

fn wide_null(s: &str) -> Vec<u16> {
    s.encode_utf16().chain(std::iter::once(0)).collect()
}

pub unsafe fn mci_cmd(cmd: &str) -> u32 {
    let wcmd = wide_null(cmd);
    mciSendStringW(wcmd.as_ptr(), std::ptr::null_mut(), 0, std::ptr::null_mut())
}

pub fn sounds_dir(portable: bool) -> PathBuf {
    if portable {
        if let Ok(exe) = std::env::current_exe() {
            if let Some(dir) = exe.parent() {
                return dir.join("sounds");
            }
        }
    }
    if let Ok(appdata) = std::env::var("APPDATA") {
        return PathBuf::from(appdata).join("salahdesk").join("sounds");
    }
    std::env::temp_dir().join("salahdesk_sounds")
}

fn encode_wav_i16(sample_rate: u32, samples: &[i16]) -> Vec<u8> {
    let data_bytes = (samples.len() * 2) as u32;
    let mut out = Vec::with_capacity(44 + data_bytes as usize);
    out.extend_from_slice(b"RIFF");
    out.extend_from_slice(&(36 + data_bytes).to_le_bytes());
    out.extend_from_slice(b"WAVE");
    out.extend_from_slice(b"fmt ");
    out.extend_from_slice(&16u32.to_le_bytes()); // PCM chunk size
    out.extend_from_slice(&1u16.to_le_bytes()); // PCM format
    out.extend_from_slice(&1u16.to_le_bytes()); // mono
    out.extend_from_slice(&sample_rate.to_le_bytes());
    out.extend_from_slice(&(sample_rate * 2).to_le_bytes()); // byte rate
    out.extend_from_slice(&2u16.to_le_bytes()); // block align
    out.extend_from_slice(&16u16.to_le_bytes()); // bits per sample
    out.extend_from_slice(b"data");
    out.extend_from_slice(&data_bytes.to_le_bytes());
    for s in samples {
        out.extend_from_slice(&s.to_le_bytes());
    }
    out
}

fn synth_chime_wav(preset: SoundPreset) -> Option<Vec<u8>> {
    let sr = 22_050u32;
    let samples: Vec<i16> = match preset {
        SoundPreset::SoftBell => {
            let dur = 1.65f32;
            let n = (sr as f32 * dur) as usize;
            (0..n)
                .map(|i| {
                    let t = i as f32 / sr as f32;
                    let att = (t / 0.012).min(1.0);
                    let v = 0.52 * (-t * 2.6).exp() * (2.0 * PI * 659.25 * t).sin()
                        + 0.28 * (-t * 3.8).exp() * (2.0 * PI * 987.77 * t).sin()
                        + 0.14 * (-t * 5.2).exp() * (2.0 * PI * 1318.51 * t).sin();
                    (v * att * 22_000.0).clamp(-32_767.0, 32_767.0) as i16
                })
                .collect()
        }
        SoundPreset::WarmGong => {
            let dur = 2.1f32;
            let n = (sr as f32 * dur) as usize;
            (0..n)
                .map(|i| {
                    let t = i as f32 / sr as f32;
                    let att = (t / 0.025).min(1.0);
                    let v = 0.50 * (-t * 1.6).exp() * (2.0 * PI * 261.63 * t).sin()
                        + 0.30 * (-t * 2.1).exp() * (2.0 * PI * 392.00 * t).sin()
                        + 0.16 * (-t * 2.8).exp() * (2.0 * PI * 523.25 * t).sin()
                        + 0.08 * (-t * 3.6).exp() * (2.0 * PI * 587.33 * t).sin();
                    (v * att * 22_000.0).clamp(-32_767.0, 32_767.0) as i16
                })
                .collect()
        }
        SoundPreset::TwinChime => {
            let dur = 1.45f32;
            let n = (sr as f32 * dur) as usize;
            (0..n)
                .map(|i| {
                    let t = i as f32 / sr as f32;
                    let att1 = (t / 0.008).min(1.0);
                    let c1 = 0.48 * (-t * 4.2).exp() * (2.0 * PI * 783.99 * t).sin()
                        + 0.18 * (-t * 6.0).exp() * (2.0 * PI * 1567.98 * t).sin();
                    let t2 = t - 0.24;
                    let c2 = if t2 >= 0.0 {
                        let att2 = (t2 / 0.008).min(1.0);
                        att2 * (0.50 * (-t2 * 3.2).exp() * (2.0 * PI * 1174.66 * t2).sin()
                            + 0.16 * (-t2 * 5.0).exp() * (2.0 * PI * 1760.00 * t2).sin())
                    } else {
                        0.0
                    };
                    ((att1 * c1 + c2) * 20_500.0).clamp(-32_767.0, 32_767.0) as i16
                })
                .collect()
        }
        SoundPreset::SubtlePing => {
            let dur = 0.85f32;
            let n = (sr as f32 * dur) as usize;
            (0..n)
                .map(|i| {
                    let t = i as f32 / sr as f32;
                    let att = (t / 0.006).min(1.0);
                    let v = 0.62 * (-t * 5.8).exp() * (2.0 * PI * 880.0 * t).sin()
                        + 0.14 * (-t * 9.0).exp() * (2.0 * PI * 1760.0 * t).sin();
                    (v * att * 20_000.0).clamp(-32_767.0, 32_767.0) as i16
                })
                .collect()
        }
        _ => return None,
    };
    Some(encode_wav_i16(sr, &samples))
}

fn ensure_cached_file(dir: &Path, filename: &str, bytes: &[u8]) -> Option<String> {
    let path = dir.join(filename);
    if let Ok(meta) = fs::metadata(&path) {
        if meta.len() == bytes.len() as u64 {
            return Some(path.to_string_lossy().into_owned());
        }
    }
    let _ = fs::create_dir_all(dir);
    let tmp = dir.join(format!("{}.tmp", filename));
    if fs::write(&tmp, bytes).is_ok() {
        let _ = fs::rename(&tmp, &path);
        if path.exists() {
            return Some(path.to_string_lossy().into_owned());
        }
    }
    None
}

pub fn resolve_sound_path(settings: &Settings) -> Option<(String, String)> {
    let dir = sounds_dir(settings.portable_config_mode);
    match settings.selected_sound {
        SoundPreset::DefaultAdhan => ensure_cached_file(&dir, "adhan_default.mp3", DEFAULT_ADHAN_MP3)
            .map(|p| (p, "Default Adhan".to_string())),
        SoundPreset::SoftBell | SoundPreset::WarmGong | SoundPreset::TwinChime | SoundPreset::SubtlePing => {
            let fname = match settings.selected_sound {
                SoundPreset::SoftBell => "soft_bell.wav",
                SoundPreset::WarmGong => "warm_gong.wav",
                SoundPreset::TwinChime => "twin_chime.wav",
                SoundPreset::SubtlePing => "subtle_ping.wav",
                _ => "soft_bell.wav",
            };
            let path = dir.join(fname);
            if !path.exists() {
                let wav = synth_chime_wav(settings.selected_sound)?;
                let cached = ensure_cached_file(&dir, fname, &wav)?;
                Some((cached, settings.selected_sound.label().to_string()))
            } else {
                Some((
                    path.to_string_lossy().into_owned(),
                    settings.selected_sound.label().to_string(),
                ))
            }
        }
        SoundPreset::Custom => {
            if let Some(ref p) = settings.adhan_audio_path {
                if !p.is_empty() && Path::new(p).exists() {
                    let lbl = Path::new(p)
                        .file_name()
                        .and_then(|n| n.to_str())
                        .unwrap_or("Custom audio")
                        .to_string();
                    return Some((p.clone(), lbl));
                }
            }
            // Fall back cleanly to embedded Default Adhan if custom file moved/deleted.
            ensure_cached_file(&dir, "adhan_default.mp3", DEFAULT_ADHAN_MP3)
                .map(|p| (p, "Default Adhan".to_string()))
        }
    }
}

pub unsafe fn stop_audio() {
    let _ = mci_cmd("stop salahdesk_adhan");
    let _ = mci_cmd("close salahdesk_adhan");
}

pub unsafe fn play_sound_path(path: &str, volume_pct: i32) -> bool {
    stop_audio();
    let escaped = path.replace('"', "");
    let ext = Path::new(&escaped)
        .extension()
        .and_then(|e| e.to_str())
        .unwrap_or("")
        .to_ascii_lowercase();
    let mci_type = if ext == "wav" { "waveaudio" } else { "mpegvideo" };
    let open = format!("open \"{}\" type {} alias salahdesk_adhan", escaped, mci_type);
    if mci_cmd(&open) != 0 {
        // Retry with generic mpegvideo if waveaudio rejects compressed WAV
        let open_alt = format!("open \"{}\" type mpegvideo alias salahdesk_adhan", escaped);
        if mci_cmd(&open_alt) != 0 {
            return false;
        }
    }
    let vol_1000 = (volume_pct.clamp(0, 100) * 10).clamp(0, 1000);
    let _ = mci_cmd(&format!("setaudio salahdesk_adhan volume to {}", vol_1000));
    if mci_cmd("play salahdesk_adhan") == 0 {
        true
    } else {
        let _ = mci_cmd("close salahdesk_adhan");
        false
    }
}

fn pick_ext_from_url(url: &str) -> &'static str {
    let clean = url.split('?').next().unwrap_or(url);
    let lower = clean.to_ascii_lowercase();
    if lower.ends_with(".wav") {
        "wav"
    } else if lower.ends_with(".m4a") {
        "m4a"
    } else if lower.ends_with(".ogg") {
        "ogg"
    } else {
        "mp3"
    }
}

/// Validates and downloads a direct HTTP/HTTPS audio URL using built-in Windows urlmon.dll.
pub fn download_sound_url(url: &str, portable: bool) -> Result<String, String> {
    let trimmed = url.trim();
    if trimmed.is_empty() {
        return Err("Paste a direct audio URL first".to_string());
    }
    let lower = trimmed.to_ascii_lowercase();
    if !(lower.starts_with("https://") || lower.starts_with("http://")) {
        return Err("URL must start with https:// or http://".to_string());
    }
    if trimmed.len() > 2048 || trimmed.chars().any(|c| c.is_control() || c == ' ') {
        return Err("URL contains invalid characters".to_string());
    }

    let dir = sounds_dir(portable);
    fs::create_dir_all(&dir).map_err(|e| format!("Folder error: {}", e))?;

    let ext = pick_ext_from_url(trimmed);
    let dest = dir.join(format!("custom_web_audio.{}", ext));
    let tmp = dir.join(format!("custom_web_audio.{}.tmp", ext));
    let _ = fs::remove_file(&tmp);

    let url_w = wide_null(trimmed);
    let tmp_str = tmp.to_string_lossy();
    let tmp_w = wide_null(&tmp_str);

    let hr = unsafe {
        URLDownloadToFileW(
            std::ptr::null_mut(),
            url_w.as_ptr(),
            tmp_w.as_ptr(),
            0,
            std::ptr::null_mut(),
        )
    };
    if hr != 0 {
        let _ = fs::remove_file(&tmp);
        return Err(format!("Download failed (HRESULT 0x{:08X})", hr as u32));
    }

    let meta = fs::metadata(&tmp).map_err(|e| {
        let _ = fs::remove_file(&tmp);
        format!("Downloaded file unreadable: {}", e)
    })?;
    if meta.len() < 128 {
        let _ = fs::remove_file(&tmp);
        return Err("Downloaded file is empty or invalid".to_string());
    }
    if meta.len() > MAX_DOWNLOAD_BYTES {
        let _ = fs::remove_file(&tmp);
        return Err("Audio file exceeds 25 MB limit".to_string());
    }

    let _ = fs::remove_file(&dest);
    fs::rename(&tmp, &dest).map_err(|e| {
        let _ = fs::remove_file(&tmp);
        format!("Could not save sound: {}", e)
    })?;

    Ok(dest.to_string_lossy().into_owned())
}
