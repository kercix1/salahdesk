use crate::settings::{GlassBlurPreset, Settings};
use std::ffi::c_void;
use windows::core::{Interface, PCWSTR};
use windows::Win32::Foundation::{GENERIC_READ, HWND};
use windows::Win32::Graphics::Gdi::{
    GetMonitorInfoW, GetSysColor, MonitorFromWindow, COLOR_DESKTOP, MONITORINFO,
    MONITOR_DEFAULTTONEAREST,
};
use windows::Win32::Graphics::Imaging::{
    CLSID_WICImagingFactory, GUID_WICPixelFormat32bppPBGRA, IWICBitmapSource, IWICImagingFactory,
    WICBitmapDitherTypeNone, WICBitmapPaletteTypeCustom, WICDecodeMetadataCacheOnDemand, WICRect,
};
use windows::Win32::System::Com::{
    CoCreateInstance, CoInitializeEx, CoUninitialize, CLSCTX_INPROC_SERVER, COINIT_APARTMENTTHREADED,
};
use windows::Win32::System::Registry::{
    RegCloseKey, RegOpenKeyExW, RegQueryValueExW, HKEY, HKEY_CURRENT_USER, KEY_READ,
    REG_VALUE_TYPE,
};
use windows::Win32::UI::WindowsAndMessaging::{
    GetWindowRect, SystemParametersInfoW, SPI_GETDESKWALLPAPER, SYSTEM_PARAMETERS_INFO_UPDATE_FLAGS,
};

pub struct GlassBitmapBuffer {
    pub width: u32,
    pub height: u32,
    pub pixels: Vec<u8>, // premultiplied BGRA (width * height * 4)
}

#[derive(Clone, PartialEq, Eq)]
pub struct GlassSceneKey {
    pub x: i32,
    pub y: i32,
    pub w_px: u32,
    pub h_px: u32,
    pub radius_px: i32,
    pub tint_rgb: [u8; 3],
    pub tint_opacity: i32,
    pub rim_intensity: i32,
    pub blur_preset: u8,
    pub wallpaper_path: String,
    pub wallpaper_style: u32,
    pub wallpaper_tile: bool,
    pub dpi_x10: i32,
}

#[derive(Clone, Copy)]
pub struct WallpaperInfo {
    pub style: u32,
    pub tile: bool,
}

pub unsafe fn read_wallpaper_path() -> Option<String> {
    let mut buf = [0u16; 1024];
    let res = SystemParametersInfoW(
        SPI_GETDESKWALLPAPER,
        buf.len() as u32,
        Some(buf.as_mut_ptr() as *mut c_void),
        SYSTEM_PARAMETERS_INFO_UPDATE_FLAGS(0),
    );
    if res.is_err() {
        return None;
    }
    let nul = buf.iter().position(|&c| c == 0).unwrap_or(buf.len());
    if nul == 0 {
        return None;
    }
    let path = String::from_utf16_lossy(&buf[..nul]);
    if path.is_empty() {
        None
    } else {
        Some(path)
    }
}

unsafe fn reg_read_string(hkey: HKEY, name: &str) -> Option<String> {
    let name_w: Vec<u16> = name.encode_utf16().chain(std::iter::once(0)).collect();
    let mut vtype = REG_VALUE_TYPE(0);
    let mut buf = [0u16; 128];
    let mut byte_len = (buf.len() * std::mem::size_of::<u16>()) as u32;
    let err = RegQueryValueExW(
        hkey,
        PCWSTR(name_w.as_ptr()),
        None,
        Some(&mut vtype),
        Some(buf.as_mut_ptr() as *mut u8),
        Some(&mut byte_len),
    );
    if err.is_err() || byte_len == 0 {
        return None;
    }
    let u16_len = (byte_len as usize / 2).min(buf.len());
    let nul = buf[..u16_len].iter().position(|&c| c == 0).unwrap_or(u16_len);
    Some(String::from_utf16_lossy(&buf[..nul]))
}

pub unsafe fn read_wallpaper_style() -> WallpaperInfo {
    let mut hkey = HKEY::default();
    let subkey: Vec<u16> = "Control Panel\\Desktop"
        .encode_utf16()
        .chain(std::iter::once(0))
        .collect();
    if RegOpenKeyExW(
        HKEY_CURRENT_USER,
        PCWSTR(subkey.as_ptr()),
        0,
        KEY_READ,
        &mut hkey,
    )
    .is_err()
    {
        return WallpaperInfo {
            style: 10,
            tile: false,
        };
    }
    let style = reg_read_string(hkey, "WallpaperStyle")
        .and_then(|s| s.trim().parse::<u32>().ok())
        .unwrap_or(10);
    let tile = reg_read_string(hkey, "TileWallpaper")
        .map(|s| s.trim() == "1")
        .unwrap_or(false);
    let _ = RegCloseKey(hkey);
    WallpaperInfo { style, tile }
}

pub unsafe fn build_scene_key(
    hwnd: HWND,
    w_px: u32,
    h_px: u32,
    dpi: f32,
    settings: &Settings,
) -> Option<GlassSceneKey> {
    let mut wr = windows::Win32::Foundation::RECT::default();
    if GetWindowRect(hwnd, &mut wr).is_err() {
        return None;
    }
    let scale = (dpi / 96.0).max(1.0);
    let radius_px = (settings.widget_corner_radius.clamp(0, 24) as f32 * scale).round() as i32;
    let wp_path = read_wallpaper_path().unwrap_or_default();
    let wp_info = read_wallpaper_style();
    let preset_code = match settings.glass_blur_preset {
        GlassBlurPreset::Subtle => 0u8,
        GlassBlurPreset::Clear => 1u8,
        GlassBlurPreset::Frosted => 2u8,
    };
    Some(GlassSceneKey {
        x: wr.left,
        y: wr.top,
        w_px,
        h_px,
        radius_px,
        tint_rgb: settings.widget_bg_rgb,
        tint_opacity: settings.glass_tint_opacity.clamp(5, 90),
        rim_intensity: settings.glass_rim_intensity.clamp(0, 100),
        blur_preset: preset_code,
        wallpaper_path: wp_path,
        wallpaper_style: wp_info.style,
        wallpaper_tile: wp_info.tile,
        dpi_x10: (dpi * 10.0).round() as i32,
    })
}

/// Computes the mapping from monitor-local pixel coordinates to source wallpaper pixel coordinates.
/// Returns (dest_offset_x, dest_offset_y, draw_w, draw_h, tile_mode).
fn wallpaper_transform(
    mon_w: f32,
    mon_h: f32,
    src_w: f32,
    src_h: f32,
    info: WallpaperInfo,
) -> (f32, f32, f32, f32, bool) {
    if src_w <= 1.0 || src_h <= 1.0 || mon_w <= 1.0 || mon_h <= 1.0 {
        return (0.0, 0.0, mon_w, mon_h, false);
    }
    if info.style == 0 && info.tile {
        return (0.0, 0.0, src_w, src_h, true);
    }
    match info.style {
        // Fill / Span (cover)
        10 | 22 => {
            let s = (mon_w / src_w).max(mon_h / src_h);
            let dw = src_w * s;
            let dh = src_h * s;
            ((mon_w - dw) * 0.5, (mon_h - dh) * 0.5, dw, dh, false)
        }
        // Fit (contain)
        6 => {
            let s = (mon_w / src_w).min(mon_h / src_h);
            let dw = src_w * s;
            let dh = src_h * s;
            ((mon_w - dw) * 0.5, (mon_h - dh) * 0.5, dw, dh, false)
        }
        // Stretch
        2 => (0.0, 0.0, mon_w, mon_h, false),
        // Center
        _ => ((mon_w - src_w) * 0.5, (mon_h - src_h) * 0.5, src_w, src_h, false),
    }
}

/// Decodes ONLY the cropped wallpaper region overlapping the widget (plus blur margin),
/// discarding the full wallpaper decoder immediately so peak RAM stays minimal.
unsafe fn load_cropped_wallpaper(
    path: &str,
    win_x: i32,
    win_y: i32,
    out_w: u32,
    out_h: u32,
    margin: i32,
    mon_l: i32,
    mon_t: i32,
    mon_w: i32,
    mon_h: i32,
    info: WallpaperInfo,
) -> Option<Vec<u8>> {
    if path.is_empty() {
        return None;
    }

    let hr_com = CoInitializeEx(None, COINIT_APARTMENTTHREADED);
    let need_uninit = hr_com.is_ok();

    let result = (|| -> Option<Vec<u8>> {
        let factory: IWICImagingFactory =
            CoCreateInstance(&CLSID_WICImagingFactory, None, CLSCTX_INPROC_SERVER).ok()?;
        let path_w: Vec<u16> = path.encode_utf16().chain(std::iter::once(0)).collect();
        let decoder = factory
            .CreateDecoderFromFilename(
                PCWSTR(path_w.as_ptr()),
                None,
                GENERIC_READ,
                WICDecodeMetadataCacheOnDemand,
            )
            .ok()?;
        let frame = decoder.GetFrame(0).ok()?;
        let mut src_w = 0u32;
        let mut src_h = 0u32;
        frame.GetSize(&mut src_w, &mut src_h).ok()?;
        if src_w < 2 || src_h < 2 {
            return None;
        }

        let src_interface: IWICBitmapSource = frame.cast().ok()?;
        let converter = factory.CreateFormatConverter().ok()?;
        converter
            .Initialize(
                Some(&src_interface),
                &GUID_WICPixelFormat32bppPBGRA,
                WICBitmapDitherTypeNone,
                None,
                0.0,
                WICBitmapPaletteTypeCustom,
            )
            .ok()?;

        let (ox, oy, dw, dh, is_tile) =
            wallpaper_transform(mon_w as f32, mon_h as f32, src_w as f32, src_h as f32, info);

        let work_w = (out_w as i32 + margin * 2).max(1) as usize;
        let work_h = (out_h as i32 + margin * 2).max(1) as usize;

        // Desktop solid fallback color for Fit/Center letterboxing
        let sys_col = GetSysColor(COLOR_DESKTOP);
        let fb_r = (sys_col & 0xFF) as u8;
        let fb_g = ((sys_col >> 8) & 0xFF) as u8;
        let fb_b = ((sys_col >> 16) & 0xFF) as u8;

        let mut out = vec![0u8; work_w * work_h * 4];
        for p in out.chunks_exact_mut(4) {
            p[0] = fb_b;
            p[1] = fb_g;
            p[2] = fb_r;
            p[3] = 255;
        }

        let local_x0 = (win_x - mon_l - margin) as f32;
        let local_y0 = (win_y - mon_t - margin) as f32;

        if is_tile {
            // Limit tile read to actual image dimensions (or small crop)
            let tw = src_w.min(1920);
            let th = src_h.min(1080);
            let stride = tw * 4;
            let mut tile_buf = vec![0u8; (stride * th) as usize];
            let rc = WICRect {
                X: 0,
                Y: 0,
                Width: tw as i32,
                Height: th as i32,
            };
            converter.CopyPixels(&rc as *const WICRect, stride, &mut tile_buf).ok()?;
            for y in 0..work_h {
                let sy = ((local_y0 as i32 + y as i32).rem_euclid(th as i32)) as usize;
                for x in 0..work_w {
                    let sx = ((local_x0 as i32 + x as i32).rem_euclid(tw as i32)) as usize;
                    let si = (sy * tw as usize + sx) * 4;
                    let di = (y * work_w + x) * 4;
                    out[di] = tile_buf[si];
                    out[di + 1] = tile_buf[si + 1];
                    out[di + 2] = tile_buf[si + 2];
                    out[di + 3] = 255;
                }
            }
            return Some(out);
        }

        // Map desired screen region to source wallpaper pixel rect
        let sx_f0 = (local_x0 - ox) * (src_w as f32 / dw);
        let sy_f0 = (local_y0 - oy) * (src_h as f32 / dh);
        let sx_f1 = (local_x0 + work_w as f32 - ox) * (src_w as f32 / dw);
        let sy_f1 = (local_y0 + work_h as f32 - oy) * (src_h as f32 / dh);

        let crop_x0 = (sx_f0.floor() as i32 - 2).clamp(0, src_w as i32 - 1);
        let crop_y0 = (sy_f0.floor() as i32 - 2).clamp(0, src_h as i32 - 1);
        let crop_x1 = (sx_f1.ceil() as i32 + 2).clamp(crop_x0 + 1, src_w as i32);
        let crop_y1 = (sy_f1.ceil() as i32 + 2).clamp(crop_y0 + 1, src_h as i32);
        let crop_w = (crop_x1 - crop_x0) as u32;
        let crop_h = (crop_y1 - crop_y0) as u32;

        // Safety cap against extreme aspect/DPI ratios
        if crop_w.saturating_mul(crop_h) > 8_500_000 {
            return None;
        }

        let stride = crop_w * 4;
        let mut crop_buf = vec![0u8; (stride * crop_h) as usize];
        let wic_rc = WICRect {
            X: crop_x0,
            Y: crop_y0,
            Width: crop_w as i32,
            Height: crop_h as i32,
        };
        converter
            .CopyPixels(&wic_rc as *const WICRect, stride, &mut crop_buf)
            .ok()?;

        // Bilinear resample crop -> widget + blur margin buffer
        let inv_scale_x = src_w as f32 / dw;
        let inv_scale_y = src_h as f32 / dh;
        for y in 0..work_h {
            let sy = (local_y0 + y as f32 - oy) * inv_scale_y - crop_y0 as f32;
            if sy < 0.0 || sy > (crop_h - 1) as f32 {
                continue;
            }
            let y0 = (sy.floor() as usize).min(crop_h as usize - 1);
            let y1 = (y0 + 1).min(crop_h as usize - 1);
            let fy = sy - y0 as f32;
            for x in 0..work_w {
                let sx = (local_x0 + x as f32 - ox) * inv_scale_x - crop_x0 as f32;
                if sx < 0.0 || sx > (crop_w - 1) as f32 {
                    continue;
                }
                let x0 = (sx.floor() as usize).min(crop_w as usize - 1);
                let x1 = (x0 + 1).min(crop_w as usize - 1);
                let fx = sx - x0 as f32;

                let i00 = (y0 * crop_w as usize + x0) * 4;
                let i10 = (y0 * crop_w as usize + x1) * 4;
                let i01 = (y1 * crop_w as usize + x0) * 4;
                let i11 = (y1 * crop_w as usize + x1) * 4;

                let di = (y * work_w + x) * 4;
                for c in 0..3 {
                    let top = crop_buf[i00 + c] as f32 * (1.0 - fx)
                        + crop_buf[i10 + c] as f32 * fx;
                    let bot = crop_buf[i01 + c] as f32 * (1.0 - fx)
                        + crop_buf[i11 + c] as f32 * fx;
                    out[di + c] = (top * (1.0 - fy) + bot * fy).round().clamp(0.0, 255.0) as u8;
                }
                out[di + 3] = 255;
            }
        }
        Some(out)
    })();

    if need_uninit {
        CoUninitialize();
    }
    result
}

/// O(1)-per-pixel separable horizontal box blur pass (RGB channels, opaque alpha).
fn box_blur_h(src: &[u8], dst: &mut [u8], w: usize, h: usize, radius: usize) {
    if radius == 0 || w == 0 {
        dst.copy_from_slice(src);
        return;
    }
    let div = (radius * 2 + 1) as u32;
    let wm1 = w - 1;
    for y in 0..h {
        let row = y * w * 4;
        let mut sb = 0u32;
        let mut sg = 0u32;
        let mut sr = 0u32;
        for k in -(radius as isize)..=(radius as isize) {
            let sx = k.clamp(0, wm1 as isize) as usize;
            let idx = row + sx * 4;
            sb += src[idx] as u32;
            sg += src[idx + 1] as u32;
            sr += src[idx + 2] as u32;
        }
        for x in 0..w {
            let di = row + x * 4;
            dst[di] = (sb / div) as u8;
            dst[di + 1] = (sg / div) as u8;
            dst[di + 2] = (sr / div) as u8;
            dst[di + 3] = 255;

            let add_x = (x + radius + 1).min(wm1);
            let sub_x = x.saturating_sub(radius);
            let ai = row + add_x * 4;
            let si = row + sub_x * 4;
            sb = sb + src[ai] as u32 - src[si] as u32;
            sg = sg + src[ai + 1] as u32 - src[si + 1] as u32;
            sr = sr + src[ai + 2] as u32 - src[si + 2] as u32;
        }
    }
}

/// O(1)-per-pixel separable vertical box blur pass (RGB channels, opaque alpha).
fn box_blur_v(src: &[u8], dst: &mut [u8], w: usize, h: usize, radius: usize) {
    if radius == 0 || h == 0 {
        dst.copy_from_slice(src);
        return;
    }
    let div = (radius * 2 + 1) as u32;
    let hm1 = h - 1;
    let stride = w * 4;
    for x in 0..w {
        let col = x * 4;
        let mut sb = 0u32;
        let mut sg = 0u32;
        let mut sr = 0u32;
        for k in -(radius as isize)..=(radius as isize) {
            let sy = k.clamp(0, hm1 as isize) as usize;
            let idx = sy * stride + col;
            sb += src[idx] as u32;
            sg += src[idx + 1] as u32;
            sr += src[idx + 2] as u32;
        }
        for y in 0..h {
            let di = y * stride + col;
            dst[di] = (sb / div) as u8;
            dst[di + 1] = (sg / div) as u8;
            dst[di + 2] = (sr / div) as u8;
            dst[di + 3] = 255;

            let add_y = (y + radius + 1).min(hm1);
            let sub_y = y.saturating_sub(radius);
            let ai = add_y * stride + col;
            let si = sub_y * stride + col;
            sb = sb + src[ai] as u32 - src[si] as u32;
            sg = sg + src[ai + 1] as u32 - src[si + 1] as u32;
            sr = sr + src[ai + 2] as u32 - src[si + 2] as u32;
        }
    }
}

#[inline]
fn sample_bilinear_channel(buf: &[u8], w: usize, h: usize, sx: f32, sy: f32, ch: usize) -> f32 {
    let cx = sx.clamp(0.0, (w - 1) as f32);
    let cy = sy.clamp(0.0, (h - 1) as f32);
    let x0 = cx.floor() as usize;
    let y0 = cy.floor() as usize;
    let x1 = (x0 + 1).min(w - 1);
    let y1 = (y0 + 1).min(h - 1);
    let fx = cx - x0 as f32;
    let fy = cy - y0 as f32;

    let i00 = (y0 * w + x0) * 4 + ch;
    let i10 = (y0 * w + x1) * 4 + ch;
    let i01 = (y1 * w + x0) * 4 + ch;
    let i11 = (y1 * w + x1) * 4 + ch;

    let top = buf[i00] as f32 * (1.0 - fx) + buf[i10] as f32 * fx;
    let bot = buf[i01] as f32 * (1.0 - fx) + buf[i11] as f32 * fx;
    top * (1.0 - fy) + bot * fy
}

/// Exact signed distance and outward unit normal for a rounded rectangle centered at origin.
#[inline]
fn rounded_rect_sdf(px: f32, py: f32, hx: f32, hy: f32, r: f32) -> (f32, f32, f32) {
    let rc = r.min(hx).min(hy).max(0.0);
    let qx = px.abs() - (hx - rc);
    let qy = py.abs() - (hy - rc);
    let ox = qx.max(0.0);
    let oy = qy.max(0.0);
    let outside_len = (ox * ox + oy * oy).sqrt();
    let sd = outside_len + qx.max(qy).min(0.0) - rc;

    let (nx, ny) = if outside_len > 1e-4 {
        (ox / outside_len, oy / outside_len)
    } else if qx > qy {
        (1.0, 0.0)
    } else {
        (0.0, 1.0)
    };
    (
        sd,
        if px < 0.0 { -nx } else { nx },
        if py < 0.0 { -ny } else { ny },
    )
}

/// Builds a single cached premultiplied-BGRA Liquid Glass bitmap combining:
/// 1) Real desktop wallpaper cropped strictly to widget bounds
/// 2) 3-pass separable Gaussian blur (preset-tuned)
/// 3) Vibrancy boost so glass picks up rich ambient wallpaper hues
/// 4) Rounded-rect SDF bevel refraction with subtle RGB chromatic dispersion
/// 5) Directional Fresnel specular rim + caustic rebound
/// 6) Tinted dark/user glass glaze + AA rounded-rect alpha mask
pub unsafe fn build_liquid_glass_bitmap(
    hwnd: HWND,
    key: &GlassSceneKey,
) -> Option<GlassBitmapBuffer> {
    if key.w_px < 4 || key.h_px < 4 || key.wallpaper_path.is_empty() {
        return None;
    }

    let hmon = MonitorFromWindow(hwnd, MONITOR_DEFAULTTONEAREST);
    let mut mi = MONITORINFO {
        cbSize: std::mem::size_of::<MONITORINFO>() as u32,
        ..Default::default()
    };
    if !GetMonitorInfoW(hmon, &mut mi).as_bool() {
        return None;
    }
    let mon_l = mi.rcMonitor.left;
    let mon_t = mi.rcMonitor.top;
    let mon_w = (mi.rcMonitor.right - mi.rcMonitor.left).max(1);
    let mon_h = (mi.rcMonitor.bottom - mi.rcMonitor.top).max(1);

    let scale = (key.dpi_x10 as f32 / 960.0).max(1.0);
    let base_blur_px = match key.blur_preset {
        0 => 4.0,  // Subtle
        2 => 15.0, // Frosted
        _ => 9.0,  // Clear
    };
    let blur_radius = ((base_blur_px * scale) / 1.7).round().clamp(2.0, 18.0) as usize;
    let margin = (blur_radius * 2 + 12) as i32;

    let mut work = load_cropped_wallpaper(
        &key.wallpaper_path,
        key.x,
        key.y,
        key.w_px,
        key.h_px,
        margin,
        mon_l,
        mon_t,
        mon_w,
        mon_h,
        WallpaperInfo {
            style: key.wallpaper_style,
            tile: key.wallpaper_tile,
        },
    )?;

    let work_w = (key.w_px as i32 + margin * 2) as usize;
    let work_h = (key.h_px as i32 + margin * 2) as usize;
    let mut tmp = vec![0u8; work.len()];

    // 3-pass separable box blur approximates a true smooth Gaussian kernel
    for _ in 0..3 {
        box_blur_h(&work, &mut tmp, work_w, work_h, blur_radius);
        box_blur_v(&tmp, &mut work, work_w, work_h, blur_radius);
    }
    drop(tmp);

    let out_w = key.w_px as usize;
    let out_h = key.h_px as usize;
    let mut out = vec![0u8; out_w * out_h * 4];

    let hx = out_w as f32 * 0.5;
    let hy = out_h as f32 * 0.5;
    let radius = key.radius_px as f32;
    let bevel_w = (radius * 0.90).max(10.0 * scale).min(24.0 * scale);
    let rim_f = key.rim_intensity as f32 / 100.0;
    let frost_tint_delta = match key.blur_preset {
        0 => -0.07,
        2 => 0.14,
        _ => 0.0,
    };
    let tint_a = ((key.tint_opacity as f32 / 100.0) + frost_tint_delta).clamp(0.05, 0.90);
    let sat_boost = match key.blur_preset {
        0 => 1.18,
        2 => 1.16,
        _ => 1.24,
    };
    let tr = key.tint_rgb[0] as f32;
    let tg = key.tint_rgb[1] as f32;
    let tb = key.tint_rgb[2] as f32;
    let refract_max = (9.5 + rim_f * 9.0) * scale;
    let chroma_disp = (0.7 + rim_f * 1.4) * scale;

    for oy in 0..out_h {
        let py = oy as f32 + 0.5 - hy;
        for ox in 0..out_w {
            let px = ox as f32 + 0.5 - hx;
            let (sd, nx, ny) = rounded_rect_sdf(px, py, hx, hy, radius);
            let coverage = (-sd + 0.65).clamp(0.0, 1.0);
            if coverage <= 0.002 {
                continue;
            }

            let depth = (-sd).max(0.0);
            let base_sx = ox as f32 + margin as f32;
            let base_sy = oy as f32 + margin as f32;

            // Subtle curved-glass bevel refraction along SDF surface normal + slight center magnification
            let edge_t = if depth < bevel_w {
                let u = 1.0 - (depth / bevel_w);
                u * u * (2.2 - 1.2 * u)
            } else {
                0.0
            };

            let mag_x = -px * 0.006;
            let mag_y = -py * 0.006;
            let disp_x = nx * edge_t * refract_max + mag_x;
            let disp_y = ny * edge_t * refract_max + mag_y;
            let cd = edge_t * chroma_disp;

            let b_raw = sample_bilinear_channel(&work, work_w, work_h, base_sx + disp_x - nx * cd, base_sy + disp_y - ny * cd, 0);
            let g_raw = sample_bilinear_channel(&work, work_w, work_h, base_sx + disp_x, base_sy + disp_y, 1);
            let r_raw = sample_bilinear_channel(&work, work_w, work_h, base_sx + disp_x + nx * cd, base_sy + disp_y + ny * cd, 2);

            // Optical vibrancy boost around Rec.709 luminance
            let luma = 0.2126 * r_raw + 0.7152 * g_raw + 0.0722 * b_raw;
            let mut r = (luma + (r_raw - luma) * sat_boost).clamp(0.0, 255.0);
            let mut g = (luma + (g_raw - luma) * sat_boost).clamp(0.0, 255.0);
            let mut b = (luma + (b_raw - luma) * sat_boost).clamp(0.0, 255.0);

            // User dark/colored glass tint
            r = r * (1.0 - tint_a) + tr * tint_a;
            g = g * (1.0 - tint_a) + tg * tint_a;
            b = b * (1.0 - tint_a) + tb * tint_a;

            // Internal optical brightness curve: subtle top-lit sheen & Fresnel rim glow
            let top_light = (1.0 - (oy as f32 / out_h.max(1) as f32)).powf(2.1) * (0.045 + rim_f * 0.075);
            let dir_tl = ((-nx * 0.72 - ny * 0.69).max(0.0)).powf(1.35);
            let dir_br = ((nx * 0.72 + ny * 0.69).max(0.0)).powf(1.55);
            let rim_band = (-(depth - 1.2).abs() / (3.2 * scale)).exp();
            let fresnel = (dir_tl * 0.56 + dir_br * 0.22 + 0.08) * rim_band * (0.25 + rim_f * 0.75);
            let inner_bevel = edge_t * (dir_tl * 0.08 + dir_br * 0.04) * rim_f;
            let glow = (top_light + fresnel + inner_bevel).clamp(0.0, 0.78);

            r = (r + (255.0 - r) * glow).clamp(0.0, 255.0);
            g = (g + (255.0 - g) * glow).clamp(0.0, 255.0);
            b = (b + (255.0 - b) * glow).clamp(0.0, 255.0);

            // Premultiplied BGRA output
            let di = (oy * out_w + ox) * 4;
            out[di] = (b * coverage).round().clamp(0.0, 255.0) as u8;
            out[di + 1] = (g * coverage).round().clamp(0.0, 255.0) as u8;
            out[di + 2] = (r * coverage).round().clamp(0.0, 255.0) as u8;
            out[di + 3] = (coverage * 255.0).round().clamp(0.0, 255.0) as u8;
        }
    }

    Some(GlassBitmapBuffer {
        width: key.w_px,
        height: key.h_px,
        pixels: out,
    })
}
