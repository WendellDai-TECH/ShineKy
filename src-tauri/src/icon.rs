use std::collections::HashMap;
use std::sync::{Mutex, OnceLock};

static ICON_CACHE: OnceLock<Mutex<HashMap<String, Option<String>>>> = OnceLock::new();

pub fn resolve_item_icon(kind: &str, target: &str) -> Option<String> {
    if kind != "文件" {
        return None;
    }
    let cache = ICON_CACHE.get_or_init(|| Mutex::new(HashMap::new()));
    let cache_key = format!("{kind}\0{target}");
    if let Ok(guard) = cache.lock() {
        if let Some(cached) = guard.get(&cache_key) {
            return cached.clone();
        }
    }
    let resolved = resolve_file_icon_impl(target);
    if let Ok(mut guard) = cache.lock() {
        guard.insert(cache_key, resolved.clone());
    }
    resolved
}

#[cfg(not(windows))]
fn resolve_file_icon_impl(_target: &str) -> Option<String> {
    None
}

#[cfg(windows)]
fn resolve_file_icon_impl(target: &str) -> Option<String> {
    use std::path::Path;

    let path = Path::new(target);
    if !path.exists() {
        return None;
    }

    let ext = path
        .extension()
        .and_then(|value| value.to_str())
        .map(|value| value.to_ascii_lowercase())
        .unwrap_or_default();

    // Shortcuts and executables show the file's own icon directly.
    if matches!(ext.as_str(), "exe" | "lnk" | "msi" | "ico" | "scr" | "cpl") {
        return extract_icon_png_data_url(path);
    }

    // Batch scripts run via Command Prompt (cmd.exe); prefer cmd.exe's app icon.
    if matches!(ext.as_str(), "bat" | "cmd") {
        if let Some(cmd_exe) = system32_tool("cmd.exe") {
            if let Some(icon) = extract_icon_png_data_url(&cmd_exe) {
                return Some(icon);
            }
        }
        return extract_icon_png_data_url(path);
    }

    // Documents and other files opened by an external app: prefer that app's icon.
    if !ext.is_empty() {
        if let Some(assoc_exe) = associated_executable(&format!(".{ext}")) {
            if let Some(icon) = extract_icon_png_data_url(&assoc_exe) {
                return Some(icon);
            }
        }
        if ext == "ps1" {
            if let Some(ps_exe) = system32_tool(r"WindowsPowerShell\v1.0\powershell.exe") {
                if let Some(icon) = extract_icon_png_data_url(&ps_exe) {
                    return Some(icon);
                }
            }
        }
    }

    // Fallback to the file's own Windows shell icon.
    extract_icon_png_data_url(path)
}

#[cfg(windows)]
fn system32_tool(relative: &str) -> Option<std::path::PathBuf> {
    let root = std::env::var_os("SystemRoot").unwrap_or_else(|| "C:\\Windows".into());
    let candidate = std::path::PathBuf::from(root)
        .join("System32")
        .join(relative);
    candidate.is_file().then_some(candidate)
}

#[cfg(windows)]
fn associated_executable(dot_ext: &str) -> Option<std::path::PathBuf> {
    use std::ffi::OsStr;
    use std::os::windows::ffi::OsStrExt;
    use std::path::PathBuf;
    use windows_sys::Win32::UI::Shell::{AssocQueryStringW, ASSOCF_NONE, ASSOCSTR_EXECUTABLE};

    let wide_ext: Vec<u16> = OsStr::new(dot_ext)
        .encode_wide()
        .chain(std::iter::once(0))
        .collect();
    let mut len: u32 = 0;
    unsafe {
        AssocQueryStringW(
            ASSOCF_NONE as _,
            ASSOCSTR_EXECUTABLE,
            wide_ext.as_ptr(),
            std::ptr::null(),
            std::ptr::null_mut(),
            &mut len,
        );
    }
    if len <= 1 {
        return None;
    }
    let mut buf = vec![0u16; len as usize];
    let hr = unsafe {
        AssocQueryStringW(
            ASSOCF_NONE as _,
            ASSOCSTR_EXECUTABLE,
            wide_ext.as_ptr(),
            std::ptr::null(),
            buf.as_mut_ptr(),
            &mut len,
        )
    };
    if hr < 0 {
        return None;
    }
    let end = buf.iter().position(|&c| c == 0).unwrap_or(buf.len());
    let exe_str = String::from_utf16_lossy(&buf[..end]).trim().to_string();
    if exe_str.is_empty() || exe_str == "%1" {
        return None;
    }
    let candidate = PathBuf::from(exe_str);
    candidate.is_file().then_some(candidate)
}

#[cfg(windows)]
fn extract_hicon_without_overlay(
    wide_path: &[u16],
) -> Option<windows_sys::Win32::UI::WindowsAndMessaging::HICON> {
    use windows_sys::core::GUID;
    use windows_sys::Win32::UI::Controls::{ImageList_GetIcon, ILD_TRANSPARENT};
    use windows_sys::Win32::UI::Shell::{
        SHGetFileInfoW, SHGetImageList, SHFILEINFOW, SHGFI_ICON, SHGFI_LARGEICON,
        SHGFI_SYSICONINDEX, SHIL_EXTRALARGE,
    };

    static SYSTEM_IMAGELIST: OnceLock<usize> = OnceLock::new();

    // Use system image list (SHIL_EXTRALARGE = 48x48) + ILD_TRANSPARENT so .lnk shortcuts
    // get the clean target/custom icon with zero shortcut-arrow overlay.
    let mut shfi: SHFILEINFOW = unsafe { std::mem::zeroed() };
    let idx_res = unsafe {
        SHGetFileInfoW(
            wide_path.as_ptr(),
            0,
            &mut shfi,
            std::mem::size_of::<SHFILEINFOW>() as u32,
            SHGFI_SYSICONINDEX,
        )
    };
    if idx_res != 0 {
        let himl_addr = *SYSTEM_IMAGELIST.get_or_init(|| {
            let iid_iimagelist = GUID::from_u128(0x46EB_5926_582E_4017_9FDF_E899_8DAA_0950);
            let mut himl: *mut core::ffi::c_void = std::ptr::null_mut();
            let hr = unsafe { SHGetImageList(SHIL_EXTRALARGE as i32, &iid_iimagelist, &mut himl) };
            if hr >= 0 && !himl.is_null() {
                himl as usize
            } else {
                0
            }
        });
        if himl_addr != 0 {
            let hicon = unsafe { ImageList_GetIcon(himl_addr as _, shfi.iIcon, ILD_TRANSPARENT) };
            if !hicon.is_null() {
                return Some(hicon);
            }
        }
    }

    // Fallback to SHGetFileInfoW large icon if system image list is unavailable.
    let mut fallback_info: SHFILEINFOW = unsafe { std::mem::zeroed() };
    let res = unsafe {
        SHGetFileInfoW(
            wide_path.as_ptr(),
            0,
            &mut fallback_info,
            std::mem::size_of::<SHFILEINFOW>() as u32,
            SHGFI_ICON | SHGFI_LARGEICON,
        )
    };
    if res != 0 && !fallback_info.hIcon.is_null() {
        Some(fallback_info.hIcon)
    } else {
        None
    }
}

#[cfg(windows)]
fn extract_icon_png_data_url(path: &std::path::Path) -> Option<String> {
    use base64::Engine;
    use std::os::windows::ffi::OsStrExt;
    use windows_sys::Win32::Graphics::Gdi::{
        DeleteObject, GetDC, GetDIBits, GetObjectW, ReleaseDC, BITMAP, BITMAPINFO,
        BITMAPINFOHEADER, BI_RGB, DIB_RGB_COLORS,
    };
    use windows_sys::Win32::System::Com::{CoInitializeEx, COINIT_APARTMENTTHREADED};
    use windows_sys::Win32::UI::WindowsAndMessaging::{DestroyIcon, GetIconInfo, ICONINFO};

    unsafe {
        let _ = CoInitializeEx(std::ptr::null(), COINIT_APARTMENTTHREADED as u32);
    }

    let wide_path: Vec<u16> = path
        .as_os_str()
        .encode_wide()
        .chain(std::iter::once(0))
        .collect();
    let hicon = extract_hicon_without_overlay(&wide_path)?;

    let rgba_result = unsafe {
        let mut icon_info: ICONINFO = std::mem::zeroed();
        if GetIconInfo(hicon, &mut icon_info) == 0 {
            DestroyIcon(hicon);
            return None;
        }
        let color_bmp = icon_info.hbmColor;
        let mask_bmp = icon_info.hbmMask;

        let extracted = (|| -> Option<(u32, u32, Vec<u8>)> {
            let source_bmp = if !color_bmp.is_null() {
                color_bmp
            } else {
                mask_bmp
            };
            if source_bmp.is_null() {
                return None;
            }
            let mut bmp: BITMAP = std::mem::zeroed();
            if GetObjectW(
                source_bmp as _,
                std::mem::size_of::<BITMAP>() as i32,
                &mut bmp as *mut BITMAP as _,
            ) == 0
            {
                return None;
            }
            let width = bmp.bmWidth;
            let height = if color_bmp.is_null() {
                bmp.bmHeight / 2
            } else {
                bmp.bmHeight
            };
            if width <= 0 || height <= 0 || width > 512 || height > 512 {
                return None;
            }

            let hdc = GetDC(std::ptr::null_mut());
            if hdc.is_null() {
                return None;
            }

            let pixel_count = (width as usize) * (height as usize);
            let mut bgra = vec![0u8; pixel_count * 4];
            let mut bmi = BITMAPINFO {
                bmiHeader: BITMAPINFOHEADER {
                    biSize: std::mem::size_of::<BITMAPINFOHEADER>() as u32,
                    biWidth: width,
                    biHeight: -height,
                    biPlanes: 1,
                    biBitCount: 32,
                    biCompression: BI_RGB,
                    biSizeImage: 0,
                    biXPelsPerMeter: 0,
                    biYPelsPerMeter: 0,
                    biClrUsed: 0,
                    biClrImportant: 0,
                },
                bmiColors: [std::mem::zeroed()],
            };

            let target_bmp = if !color_bmp.is_null() {
                color_bmp
            } else {
                mask_bmp
            };
            let copied = GetDIBits(
                hdc,
                target_bmp,
                0,
                height as u32,
                bgra.as_mut_ptr() as _,
                &mut bmi,
                DIB_RGB_COLORS,
            );
            if copied == 0 {
                ReleaseDC(std::ptr::null_mut(), hdc);
                return None;
            }

            let has_alpha = !color_bmp.is_null() && bgra.chunks_exact(4).any(|px| px[3] != 0);
            let mut mask_bgra = Vec::new();
            if !has_alpha && !mask_bmp.is_null() {
                mask_bgra.resize(pixel_count * 4, 0);
                let mut mask_bmi = bmi;
                GetDIBits(
                    hdc,
                    mask_bmp,
                    0,
                    height as u32,
                    mask_bgra.as_mut_ptr() as _,
                    &mut mask_bmi,
                    DIB_RGB_COLORS,
                );
            }
            ReleaseDC(std::ptr::null_mut(), hdc);

            let mut rgba = vec![0u8; pixel_count * 4];
            for i in 0..pixel_count {
                let offset = i * 4;
                rgba[offset] = bgra[offset + 2];
                rgba[offset + 1] = bgra[offset + 1];
                rgba[offset + 2] = bgra[offset];
                rgba[offset + 3] = if has_alpha {
                    bgra[offset + 3]
                } else if !mask_bgra.is_empty() {
                    if mask_bgra[offset] == 0 {
                        255
                    } else {
                        0
                    }
                } else {
                    255
                };
            }
            Some((width as u32, height as u32, rgba))
        })();

        if !color_bmp.is_null() {
            DeleteObject(color_bmp as _);
        }
        if !mask_bmp.is_null() {
            DeleteObject(mask_bmp as _);
        }
        DestroyIcon(hicon);
        extracted
    };

    let (width, height, rgba) = rgba_result?;
    let mut png_bytes = Vec::new();
    {
        let mut encoder = png::Encoder::new(&mut png_bytes, width, height);
        encoder.set_color(png::ColorType::Rgba);
        encoder.set_depth(png::BitDepth::Eight);
        let mut writer = encoder.write_header().ok()?;
        writer.write_image_data(&rgba).ok()?;
    }
    let encoded = base64::engine::general_purpose::STANDARD.encode(png_bytes);
    Some(format!("data:image/png;base64,{encoded}"))
}

#[cfg(all(test, windows))]
mod tests {
    use super::*;

    #[test]
    fn resolves_icons_for_exe_bat_txt_and_skips_folder_or_url() {
        let tmp = tempfile::tempdir().unwrap();
        let txt = tmp.path().join("sample.txt");
        let bat = tmp.path().join("run.bat");
        let pdf = tmp.path().join("doc.pdf");
        std::fs::write(&txt, b"hello").unwrap();
        std::fs::write(&bat, b"@echo off\r\n").unwrap();
        std::fs::write(&pdf, b"%PDF-1.4\r\n").unwrap();

        let txt_icon = resolve_item_icon("文件", txt.to_str().unwrap());
        let bat_icon = resolve_item_icon("文件", bat.to_str().unwrap());
        let pdf_icon = resolve_item_icon("文件", pdf.to_str().unwrap());
        let exe_icon = resolve_item_icon("文件", r"C:\Windows\System32\notepad.exe");

        assert!(txt_icon
            .as_deref()
            .is_some_and(|v| v.starts_with("data:image/png;base64,")));
        assert!(bat_icon
            .as_deref()
            .is_some_and(|v| v.starts_with("data:image/png;base64,")));
        assert!(pdf_icon
            .as_deref()
            .is_some_and(|v| v.starts_with("data:image/png;base64,")));
        assert!(exe_icon
            .as_deref()
            .is_some_and(|v| v.starts_with("data:image/png;base64,")));
        assert!(resolve_item_icon("文件夹", tmp.path().to_str().unwrap()).is_none());
        assert!(resolve_item_icon("网址", "https://example.com").is_none());
    }
}
