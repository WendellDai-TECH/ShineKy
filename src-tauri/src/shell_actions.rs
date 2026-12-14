// ShineKy (闪启) - Windows Quick Launcher
// Copyright (C) 2026 Wendell Dai
// SPDX-License-Identifier: GPL-3.0-only

use std::path::Path;

pub fn sanitize_shortcut_filename(name: &str) -> String {
    let cleaned: String = name
        .trim()
        .chars()
        .map(|c| match c {
            '\\' | '/' | ':' | '*' | '?' | '"' | '<' | '>' | '|' => '_',
            c if c.is_control() => '_',
            _ => c,
        })
        .collect();
    let trimmed = cleaned.trim().trim_matches('.');
    if trimmed.is_empty() {
        "ShineKy快捷方式".into()
    } else {
        trimmed.chars().take(120).collect()
    }
}

#[cfg(windows)]
pub fn run_as_admin(path_str: &str) -> Result<(), String> {
    use std::os::windows::ffi::OsStrExt;
    use windows_sys::Win32::UI::Shell::ShellExecuteW;
    use windows_sys::Win32::UI::WindowsAndMessaging::SW_SHOWNORMAL;

    let path = Path::new(path_str.trim());
    if !path.is_absolute() || !path.exists() {
        return Err("目标文件不存在，无法以管理员身份运行".into());
    }
    let verb: Vec<u16> = "runas\0".encode_utf16().collect();
    let file_w: Vec<u16> = path
        .as_os_str()
        .encode_wide()
        .chain(std::iter::once(0))
        .collect();
    let dir_w: Option<Vec<u16>> = path.parent().map(|p| {
        p.as_os_str()
            .encode_wide()
            .chain(std::iter::once(0))
            .collect()
    });
    let ret = unsafe {
        ShellExecuteW(
            std::ptr::null_mut(),
            verb.as_ptr(),
            file_w.as_ptr(),
            std::ptr::null(),
            dir_w.as_ref().map_or(std::ptr::null(), |v| v.as_ptr()),
            SW_SHOWNORMAL,
        )
    } as isize;
    if ret <= 32 {
        return Err("管理员运行已取消或未能启动目标程序".into());
    }
    Ok(())
}

#[cfg(not(windows))]
pub fn run_as_admin(_path_str: &str) -> Result<(), String> {
    Err("管理员身份运行仅支持 Windows 桌面端".into())
}

#[cfg(windows)]
pub fn open_with_dialog(path_str: &str) -> Result<(), String> {
    let path = Path::new(path_str.trim());
    if !path.is_absolute() || !path.is_file() {
        return Err("仅支持对存在的本地文件打开「打开方式」对话框".into());
    }
    let normalized = path_str.trim().replace('/', "\\");
    std::process::Command::new("rundll32.exe")
        .arg("shell32.dll,OpenAs_RunDLL")
        .arg(&normalized)
        .spawn()
        .map_err(|e| format!("无法打开「打开方式」窗口：{e}"))?;
    Ok(())
}

#[cfg(not(windows))]
pub fn open_with_dialog(_path_str: &str) -> Result<(), String> {
    Err("打开方式仅支持 Windows 桌面端".into())
}

#[cfg(windows)]
pub fn create_desktop_shortcut(name: &str, target: &str, kind: &str) -> Result<String, String> {
    use std::os::windows::process::CommandExt;
    const CREATE_NO_WINDOW: u32 = 0x0800_0000;

    let desktop = std::env::var_os("USERPROFILE")
        .map(|u| std::path::PathBuf::from(u).join("Desktop"))
        .filter(|p| p.is_dir())
        .ok_or("未能定位当前用户的桌面目录")?;
    let safe_name = sanitize_shortcut_filename(name);

    if kind == "网址" {
        let mut shortcut_path = desktop.join(format!("{safe_name}.url"));
        let mut suffix = 2u32;
        while shortcut_path.exists() && suffix < 100 {
            shortcut_path = desktop.join(format!("{safe_name} ({suffix}).url"));
            suffix += 1;
        }
        let content = format!("[InternetShortcut]\r\nURL={}\r\n", target.trim());
        std::fs::write(&shortcut_path, content)
            .map_err(|e| format!("创建桌面网址快捷方式失败：{e}"))?;
        return Ok(shortcut_path.to_string_lossy().into_owned());
    }

    let target_path = Path::new(target.trim());
    if !target_path.is_absolute() || !target_path.exists() {
        return Err("目标文件或文件夹不存在，无法创建快捷方式".into());
    }
    let mut shortcut_path = desktop.join(format!("{safe_name}.lnk"));
    let mut suffix = 2u32;
    while shortcut_path.exists() && suffix < 100 {
        shortcut_path = desktop.join(format!("{safe_name} ({suffix}).lnk"));
        suffix += 1;
    }
    let work_dir = if target_path.is_dir() {
        target_path.to_string_lossy().into_owned()
    } else {
        target_path
            .parent()
            .map(|p| p.to_string_lossy().into_owned())
            .unwrap_or_default()
    };
    let script = "$ws = New-Object -ComObject WScript.Shell; $s = $ws.CreateShortcut($env:SHINEKY_LNK_PATH); $s.TargetPath = $env:SHINEKY_LNK_TARGET; if ($env:SHINEKY_LNK_WORKDIR) { $s.WorkingDirectory = $env:SHINEKY_LNK_WORKDIR }; $s.Save()";
    let status = std::process::Command::new("powershell.exe")
        .args(["-NoProfile", "-NonInteractive", "-Command", script])
        .env("SHINEKY_LNK_PATH", &shortcut_path)
        .env("SHINEKY_LNK_TARGET", target.trim())
        .env("SHINEKY_LNK_WORKDIR", &work_dir)
        .creation_flags(CREATE_NO_WINDOW)
        .status()
        .map_err(|e| format!("创建桌面快捷方式失败：{e}"))?;
    if !status.success() || !shortcut_path.exists() {
        return Err("系统未能生成桌面快捷方式".into());
    }
    Ok(shortcut_path.to_string_lossy().into_owned())
}

#[cfg(not(windows))]
pub fn create_desktop_shortcut(_name: &str, _target: &str, _kind: &str) -> Result<String, String> {
    Err("创建桌面快捷方式仅支持 Windows 桌面端".into())
}

#[cfg(windows)]
pub fn show_explorer_context_menu(path_str: &str) -> Result<(), String> {
    use std::ffi::c_void;
    use std::os::windows::ffi::OsStrExt;
    use std::ptr::{null, null_mut};
    use std::sync::Once;
    use windows_sys::core::{GUID, HRESULT};
    use windows_sys::Win32::Foundation::{HWND, POINT};
    use windows_sys::Win32::System::Com::{
        CoInitializeEx, CoTaskMemFree, CoUninitialize, COINIT_APARTMENTTHREADED,
    };
    use windows_sys::Win32::System::LibraryLoader::GetModuleHandleW;
    use windows_sys::Win32::UI::Shell::{
        SHBindToParent, SHParseDisplayName, CMF_NORMAL, CMINVOKECOMMANDINFO,
    };
    use windows_sys::Win32::UI::WindowsAndMessaging::{
        CreatePopupMenu, CreateWindowExW, DefWindowProcW, DestroyMenu, DestroyWindow, GetCursorPos,
        PostMessageW, RegisterClassW, SetForegroundWindow, TrackPopupMenuEx, HMENU, SW_SHOWNORMAL,
        TPM_RETURNCMD, TPM_RIGHTBUTTON, WM_NULL, WNDCLASSW, WS_POPUP,
    };

    let path = Path::new(path_str.trim());
    if !path.is_absolute() || !path.exists() {
        return Err("目标文件或文件夹不存在，无法打开资源管理器菜单".into());
    }

    const IID_ISHELLFOLDER: GUID = GUID::from_u128(0x000214E6_0000_0000_C000_000000000046);
    const IID_ICONTEXTMENU: GUID = GUID::from_u128(0x000214E4_0000_0000_C000_000000000046);

    type ReleaseFn = unsafe extern "system" fn(*mut c_void) -> u32;
    type GetUIObjectOfFn = unsafe extern "system" fn(
        *mut c_void,
        HWND,
        u32,
        *const *const c_void,
        *const GUID,
        *mut u32,
        *mut *mut c_void,
    ) -> HRESULT;
    type QueryContextMenuFn =
        unsafe extern "system" fn(*mut c_void, HMENU, u32, u32, u32, u32) -> HRESULT;
    type InvokeCommandFn =
        unsafe extern "system" fn(*mut c_void, *const CMINVOKECOMMANDINFO) -> HRESULT;

    let wide_path: Vec<u16> = path
        .as_os_str()
        .encode_wide()
        .chain(std::iter::once(0))
        .collect();

    unsafe {
        let _ = CoInitializeEx(null(), COINIT_APARTMENTTHREADED as u32);

        let class_name: Vec<u16> = "ShineKyShellMenuHost\0".encode_utf16().collect();
        let hinstance = GetModuleHandleW(null());
        static REG: Once = Once::new();
        REG.call_once(|| {
            let wc = WNDCLASSW {
                style: 0,
                lpfnWndProc: Some(DefWindowProcW),
                cbClsExtra: 0,
                cbWndExtra: 0,
                hInstance: hinstance,
                hIcon: null_mut(),
                hCursor: null_mut(),
                hbrBackground: null_mut(),
                lpszMenuName: null(),
                lpszClassName: class_name.as_ptr(),
            };
            RegisterClassW(&wc);
        });

        let mut pt = POINT { x: 0, y: 0 };
        GetCursorPos(&mut pt);

        let host_hwnd = CreateWindowExW(
            0,
            class_name.as_ptr(),
            null(),
            WS_POPUP,
            pt.x,
            pt.y,
            1,
            1,
            null_mut(),
            null_mut(),
            hinstance,
            null(),
        );
        if host_hwnd.is_null() {
            CoUninitialize();
            return Err("无法创建系统菜单宿主窗口".into());
        }

        let mut pidl_full: *mut windows_sys::Win32::UI::Shell::Common::ITEMIDLIST = null_mut();
        let mut sfgao = 0u32;
        let hr_parse = SHParseDisplayName(
            wide_path.as_ptr(),
            null_mut(),
            &mut pidl_full,
            0,
            &mut sfgao,
        );
        if hr_parse < 0 || pidl_full.is_null() {
            DestroyWindow(host_hwnd);
            CoUninitialize();
            return Err("无法解析目标的 Shell 标识".into());
        }

        let mut folder_ptr: *mut c_void = null_mut();
        let mut child_pidl: *mut windows_sys::Win32::UI::Shell::Common::ITEMIDLIST = null_mut();
        let hr_bind = SHBindToParent(
            pidl_full,
            &IID_ISHELLFOLDER,
            &mut folder_ptr,
            &mut child_pidl,
        );
        if hr_bind < 0 || folder_ptr.is_null() || child_pidl.is_null() {
            CoTaskMemFree(pidl_full as *const c_void);
            DestroyWindow(host_hwnd);
            CoUninitialize();
            return Err("无法绑定目标所在目录的 Shell 接口".into());
        }

        let folder_vtbl = *(folder_ptr as *const *const *const c_void);
        let get_ui_object_of: GetUIObjectOfFn = std::mem::transmute(*folder_vtbl.add(10));
        let folder_release: ReleaseFn = std::mem::transmute(*folder_vtbl.add(2));

        let child_arr = [child_pidl as *const c_void];
        let mut menu_obj: *mut c_void = null_mut();
        let hr_ui = get_ui_object_of(
            folder_ptr,
            host_hwnd,
            1,
            child_arr.as_ptr(),
            &IID_ICONTEXTMENU,
            null_mut(),
            &mut menu_obj,
        );
        folder_release(folder_ptr);
        CoTaskMemFree(pidl_full as *const c_void);

        if hr_ui < 0 || menu_obj.is_null() {
            DestroyWindow(host_hwnd);
            CoUninitialize();
            return Err("无法获取资源管理器右键菜单接口".into());
        }

        let menu_vtbl = *(menu_obj as *const *const *const c_void);
        let query_ctx_menu: QueryContextMenuFn = std::mem::transmute(*menu_vtbl.add(3));
        let invoke_cmd: InvokeCommandFn = std::mem::transmute(*menu_vtbl.add(4));
        let menu_release: ReleaseFn = std::mem::transmute(*menu_vtbl.add(2));

        let hmenu = CreatePopupMenu();
        if !hmenu.is_null() {
            let hr_q = query_ctx_menu(menu_obj, hmenu, 0, 1, 0x7FFF, CMF_NORMAL);
            if hr_q >= 0 {
                SetForegroundWindow(host_hwnd);
                let chosen = TrackPopupMenuEx(
                    hmenu,
                    TPM_RETURNCMD | TPM_RIGHTBUTTON,
                    pt.x,
                    pt.y,
                    host_hwnd,
                    null(),
                ) as u32;
                PostMessageW(host_hwnd, WM_NULL, 0, 0);
                if chosen >= 1 {
                    let ici = CMINVOKECOMMANDINFO {
                        cbSize: std::mem::size_of::<CMINVOKECOMMANDINFO>() as u32,
                        fMask: 0,
                        hwnd: host_hwnd,
                        lpVerb: ((chosen - 1) as usize) as *const u8,
                        lpParameters: null(),
                        lpDirectory: null(),
                        nShow: SW_SHOWNORMAL,
                        dwHotKey: 0,
                        hIcon: null_mut(),
                    };
                    let _ = invoke_cmd(menu_obj, &ici);
                }
            }
            DestroyMenu(hmenu);
        }

        menu_release(menu_obj);
        DestroyWindow(host_hwnd);
        CoUninitialize();
        Ok(())
    }
}

#[cfg(not(windows))]
pub fn show_explorer_context_menu(_path_str: &str) -> Result<(), String> {
    Err("资源管理器菜单仅支持 Windows 桌面端".into())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn sanitizes_shortcut_filenames_safely() {
        assert_eq!(
            sanitize_shortcut_filename("  VS:Code/2026*  "),
            "VS_Code_2026_"
        );
        assert_eq!(sanitize_shortcut_filename("..."), "ShineKy快捷方式");
        assert_eq!(sanitize_shortcut_filename("闪启笔记"), "闪启笔记");
    }
}
