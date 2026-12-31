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

/// Builds a synthetic dark environment buffer when no wallpaper file is configured
/// (e.g., solid desktop background) so Liquid Glass still exhibits realistic lens depth.
fn build_solid_fallback_backdrop(work_w: usize, work_h: usize, tint_rgb: [u8; 3]) -> Vec<u8> {
    let sys_col = unsafe { GetSysColor(COLOR_DESKTOP) };
    let dr = (sys_col & 0xFF) as f32;
    let dg = ((sys_col >> 8) & 0xFF) as f32;
    let db = ((sys_col >> 16) & 0xFF) as f32;

    let mut out = vec![0u8; work_w * work_h * 4];
    for y in 0..work_h {
        let vy = y as f32 / work_h.max(1) as f32;
        for x in 0..work_w {
            let vx = x as f32 / work_w.max(1) as f32;
            let orb1 = (-((vx - 0.22).powi(2) + (vy - 0.18).powi(2)) * 5.8).exp();
            let orb2 = (-((vx - 0.80).powi(2) + (vy - 0.85).powi(2)) * 4.5).exp();
            let r = (dr * 0.55 + tint_rgb[0] as f32 * 0.45 + orb1 * 92.0 + orb2 * 36.0).clamp(0.0, 255.0);
            let g = (dg * 0.55 + tint_rgb[1] as f32 * 0.45 + orb1 * 116.0 + orb2 * 52.0).clamp(0.0, 255.0);
            let b = (db * 0.55 + tint_rgb[2] as f32 * 0.45 + orb1 * 142.0 + orb2 * 78.0).clamp(0.0, 255.0);
            let di = (y * work_w + x) * 4;
            out[di] = b as u8;
            out[di + 1] = g as u8;
            out[di + 2] = r as u8;
            out[di + 3] = 255;
        }
    }
    out
}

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

#[inline]
fn micro_grain(x: usize, y: usize) -> f32 {
    let mut n = (x.wrapping_mul(374_761_393) ^ y.wrapping_mul(668_265_263)) as u32;
    n = (n ^ (n >> 13)).wrapping_mul(1_274_126_177);
    n ^= n >> 16;
    (n as f32 / u32::MAX as f32) - 0.5
}

/// Builds a high-depth cached premultiplied-BGRA Liquid Glass bitmap combining:
/// 1) Real cropped desktop wallpaper (or studio-lit dark environment fallback)
/// 2) 3-pass separable Gaussian blur (tuned to Subtle / Clear / Frosted)
/// 3) Thick convex meniscus SDF refraction with interior dome magnification
/// 4) Tri-band RGB chromatic dispersion along curved corners & bevels
/// 5) Adaptive environment sheen so dark/solid desktops still look unmistakably glassy
/// 6) Specular crown arc, diagonal softbox sweep, caustic rebound & inner slab depth ring
/// 7) Fine deterministic frost grain + anti-aliased rounded-rect alpha mask
pub unsafe fn build_liquid_glass_bitmap(
    hwnd: HWND,
    key: &GlassSceneKey,
) -> Option<GlassBitmapBuffer> {
    if key.w_px < 4 || key.h_px < 4 {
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
        0 => 4.5,  // Subtle
        2 => 17.0, // Frosted
        _ => 10.0, // Clear
    };
    let blur_radius = ((base_blur_px * scale) / 1.65).round().clamp(2.0, 20.0) as usize;
    let margin = (blur_radius * 2 + 28) as i32;

    let work_w = (key.w_px as i32 + margin * 2) as usize;
    let work_h = (key.h_px as i32 + margin * 2) as usize;

    let mut work = if !key.wallpaper_path.is_empty() {
        load_cropped_wallpaper(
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
        )
        .unwrap_or_else(|| build_solid_fallback_backdrop(work_w, work_h, key.tint_rgb))
    } else {
        build_solid_fallback_backdrop(work_w, work_h, key.tint_rgb)
    };

    let mut tmp = vec![0u8; work.len()];
    for _ in 0..3 {
        box_blur_h(&work, &mut tmp, work_w, work_h, blur_radius);
        box_blur_v(&tmp, &mut work, work_w, work_h, blur_radius);
    }
    drop(tmp);

    // Measure ambient wallpaper luminance to adapt glass reflection strength on dark desktops.
    let mut sum_luma = 0.0f32;
    let mut sample_cnt = 0u32;
    let step_y = (work_h / 16).max(1);
    let step_x = (work_w / 16).max(1);
    for y in (0..work_h).step_by(step_y) {
        for x in (0..work_w).step_by(step_x) {
            let idx = (y * work_w + x) * 4;
            let b = work[idx] as f32 / 255.0;
            let g = work[idx + 1] as f32 / 255.0;
            let r = work[idx + 2] as f32 / 255.0;
            sum_luma += 0.2126 * r + 0.7152 * g + 0.0722 * b;
            sample_cnt += 1;
        }
    }
    let avg_luma = if sample_cnt > 0 { sum_luma / sample_cnt as f32 } else { 0.2 };
    let dark_scene_boost = (1.0 - (avg_luma / 0.42).clamp(0.0, 1.0)).powf(1.25);

    let out_w = key.w_px as usize;
    let out_h = key.h_px as usize;
    let mut out = vec![0u8; out_w * out_h * 4];

    let hx = out_w as f32 * 0.5;
    let hy = out_h as f32 * 0.5;
    let radius = key.radius_px as f32;
    let bevel_w = (radius * 1.15).max(16.0 * scale).min(38.0 * scale);
    let rim_f = key.rim_intensity as f32 / 100.0;
    let frost_tint_delta = match key.blur_preset {
        0 => -0.08,
        2 => 0.14,
        _ => 0.0,
    };
    let tint_a = ((key.tint_opacity as f32 / 100.0) + frost_tint_delta).clamp(0.04, 0.88);
    let sat_boost = match key.blur_preset {
        0 => 1.24,
        2 => 1.20,
        _ => 1.32,
    };
    let grain_amp = match key.blur_preset {
        0 => 1.2,
        2 => 4.2,
        _ => 2.4,
    };

    let tr = key.tint_rgb[0] as f32;
    let tg = key.tint_rgb[1] as f32;
    let tb = key.tint_rgb[2] as f32;
    let refract_max = (18.0 + rim_f * 16.0) * scale;
    let chroma_disp = (1.5 + rim_f * 2.6) * scale;

    for oy in 0..out_h {
        let py = oy as f32 + 0.5 - hy;
        let vn = oy as f32 / out_h.max(1) as f32;
        for ox in 0..out_w {
            let px = ox as f32 + 0.5 - hx;
            let un = ox as f32 / out_w.max(1) as f32;
            let (sd, nx, ny) = rounded_rect_sdf(px, py, hx, hy, radius);
            let coverage = (-sd + 0.65).clamp(0.0, 1.0);
            if coverage <= 0.002 {
                continue;
            }

            let depth = (-sd).max(0.0);
            let base_sx = ox as f32 + margin as f32;
            let base_sy = oy as f32 + margin as f32;

            // Curved convex glass meniscus profile (stronger Snell bend toward outer rim)
            let edge_t = if depth < bevel_w {
                let u = 1.0 - (depth / bevel_w);
                u * u * (2.6 - 1.6 * u)
            } else {
                0.0
            };

            // Dome magnification pulls center subtly inward for authentic thick-lens feel
            let dome_mag_x = -px * (0.015 + rim_f * 0.010);
            let dome_mag_y = -py * (0.015 + rim_f * 0.010);
            let disp_x = nx * edge_t * refract_max + dome_mag_x;
            let disp_y = ny * edge_t * refract_max + dome_mag_y;
            let cd = edge_t * chroma_disp;

            // Tri-band chromatic dispersion sampled along curved normal
            let b_raw = sample_bilinear_channel(&work, work_w, work_h, base_sx + disp_x - nx * cd, base_sy + disp_y - ny * cd, 0);
            let g_raw = sample_bilinear_channel(&work, work_w, work_h, base_sx + disp_x, base_sy + disp_y, 1);
            let r_raw = sample_bilinear_channel(&work, work_w, work_h, base_sx + disp_x + nx * cd, base_sy + disp_y + ny * cd, 2);

            // Vibrancy boost so refracted wallpaper colors glow cleanly through glass
            let luma = 0.2126 * r_raw + 0.7152 * g_raw + 0.0722 * b_raw;
            let mut r = (luma + (r_raw - luma) * sat_boost).clamp(0.0, 255.0);
            let mut g = (luma + (g_raw - luma) * sat_boost).clamp(0.0, 255.0);
            let mut b = (luma + (b_raw - luma) * sat_boost).clamp(0.0, 255.0);

            // Adaptive cool studio environment reflection so black/dark wallpapers still look glassy
            let sky_curve = (1.0 - vn).powf(2.4);
            let env_glow = (0.08 + sky_curve * 0.20) * dark_scene_boost * (0.45 + rim_f * 0.55);
            r = (r + (205.0 - r) * env_glow).clamp(0.0, 255.0);
            g = (g + (222.0 - g) * env_glow).clamp(0.0, 255.0);
            b = (b + (248.0 - b) * env_glow).clamp(0.0, 255.0);

            // User dark/colored glaze tint
            r = r * (1.0 - tint_a) + tr * tint_a;
            g = g * (1.0 - tint_a) + tg * tint_a;
            b = b * (1.0 - tint_a) + tb * tint_a;

            // Subtle inner thickness shadow ring right behind the bright meniscus rim
            let inner_shadow_band = (-((depth - bevel_w * 0.36).abs()) / (bevel_w * 0.34)).exp();
            let depth_shade = inner_shadow_band * (0.14 + 0.10 * rim_f);
            r *= 1.0 - depth_shade;
            g *= 1.0 - depth_shade;
            b *= 1.0 - depth_shade;

            // Diagonal glossy overhead softbox sweep across the glass dome
            let diag = (un * 0.62 + vn * 0.78 - 0.18).abs();
            let gloss_band = (-(diag * diag) / 0.045).exp() * (0.045 + rim_f * 0.095) * (1.0 - vn * 0.55);

            // Sharp directional Fresnel crown arc (top-left light + bottom-right caustic rebound)
            let dir_tl = ((-nx * 0.72 - ny * 0.69).max(0.0)).powf(1.25);
            let dir_br = ((nx * 0.72 + ny * 0.69).max(0.0)).powf(1.45);
            let rim_sharp = (-(depth - 1.15 * scale).abs() / (1.8 * scale)).exp();
            let rim_soft = (-(depth - 3.2 * scale).abs() / (6.8 * scale)).exp();

            let crown_arc = (dir_tl * 0.78 + dir_br * 0.38 + 0.14) * rim_sharp * (0.35 + rim_f * 0.65);
            let meniscus_glow = (dir_tl * 0.24 + dir_br * 0.14 + 0.05) * rim_soft * (0.30 + rim_f * 0.70);

            // Subtle top-to-bottom internal lens reflection
            let top_light = (1.0 - vn).powf(2.6) * (0.06 + rim_f * 0.10);

            // Slight prismatic tint inside the caustic bevel
            let caustic_warm = dir_br * edge_t * 0.09 * rim_f;
            let caustic_cool = dir_tl * edge_t * 0.11 * rim_f;

            let total_spec = (top_light + gloss_band + crown_arc + meniscus_glow).clamp(0.0, 0.88);
            let grain = micro_grain(ox, oy) * grain_amp;

            r = (r + (255.0 - r) * (total_spec + caustic_warm * 0.8) + grain).clamp(0.0, 255.0);
            g = (g + (255.0 - g) * (total_spec + caustic_cool * 0.35 + caustic_warm * 0.3) + grain).clamp(0.0, 255.0);
            b = (b + (255.0 - b) * (total_spec + caustic_cool * 0.95) + grain).clamp(0.0, 255.0);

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
