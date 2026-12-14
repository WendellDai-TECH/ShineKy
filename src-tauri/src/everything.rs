// ShineKy (闪启) - Windows Quick Launcher
// Copyright (C) 2026 Wendell Dai
// SPDX-License-Identifier: GPL-3.0-only

use serde::Serialize;

#[derive(Clone, Debug, PartialEq, Eq, Serialize)]
pub struct EverythingItem {
    pub name: String,
    pub path: String,
    pub full_path: String,
    pub is_folder: bool,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize)]
pub struct EverythingSearchResponse {
    pub available: bool,
    pub total: u32,
    pub items: Vec<EverythingItem>,
    pub message: Option<String>,
}

pub fn normalize_everything_query(raw: &str) -> Option<String> {
    let trimmed = raw.trim();
    if trimmed.is_empty() {
        return None;
    }
    let lower = trimmed.to_ascii_lowercase();
    if lower == "/all" || lower == "/f" || lower == "/fo" {
        return None;
    }
    if let Some(rest) = strip_prefix_ci(trimmed, "/all") {
        let q = rest.trim();
        return if q.is_empty() {
            None
        } else {
            Some(q.to_string())
        };
    }
    if let Some(rest) = strip_prefix_ci(trimmed, "/fo") {
        let q = rest.trim();
        return if q.is_empty() {
            None
        } else {
            Some(format!("folder: {q}"))
        };
    }
    if let Some(rest) = strip_prefix_ci(trimmed, "/f") {
        let q = rest.trim();
        return if q.is_empty() {
            None
        } else {
            Some(format!("file: {q}"))
        };
    }
    Some(trimmed.to_string())
}

fn strip_prefix_ci<'a>(input: &'a str, prefix: &str) -> Option<&'a str> {
    let bytes = input.as_bytes();
    let pbytes = prefix.as_bytes();
    if bytes.len() <= pbytes.len() {
        return None;
    }
    if !bytes[..pbytes.len()].eq_ignore_ascii_case(pbytes) {
        return None;
    }
    let next = input[pbytes.len()..].chars().next()?;
    if next.is_whitespace() {
        Some(&input[pbytes.len()..])
    } else {
        None
    }
}

pub fn parse_everything_reply_bytes(data: &[u8]) -> Result<(u32, Vec<EverythingItem>), String> {
    const HEADER_SIZE: usize = 28;
    const ITEM_SIZE: usize = 12;
    const FLAG_FOLDER: u32 = 0x0000_0001;
    const FLAG_DRIVE: u32 = 0x0000_0002;

    if data.len() < HEADER_SIZE {
        return Err("Everything IPC 返回数据长度异常".into());
    }
    let totitems = read_u32_le(data, 8)?;
    let numitems = read_u32_le(data, 20)? as usize;
    let items_end = HEADER_SIZE
        .checked_add(numitems.saturating_mul(ITEM_SIZE))
        .ok_or_else(|| "Everything IPC 返回条目数溢出".to_string())?;
    if items_end > data.len() {
        return Err("Everything IPC 返回条目区越界".into());
    }

    let mut items = Vec::with_capacity(numitems.min(256));
    for idx in 0..numitems {
        let base = HEADER_SIZE + idx * ITEM_SIZE;
        let flags = read_u32_le(data, base)?;
        let filename_offset = read_u32_le(data, base + 4)? as usize;
        let path_offset = read_u32_le(data, base + 8)? as usize;
        let name = read_utf16_z(data, filename_offset)?;
        let path = read_utf16_z(data, path_offset)?;
        let full_path = if path.is_empty() {
            name.clone()
        } else if path.ends_with('\\') || path.ends_with('/') {
            format!("{path}{name}")
        } else {
            format!("{path}\\{name}")
        };
        let is_folder = (flags & (FLAG_FOLDER | FLAG_DRIVE)) != 0;
        items.push(EverythingItem {
            name,
            path,
            full_path,
            is_folder,
        });
    }
    Ok((totitems, items))
}

fn read_u32_le(data: &[u8], offset: usize) -> Result<u32, String> {
    let slice = data
        .get(offset..offset + 4)
        .ok_or_else(|| "Everything IPC 数据读取越界".to_string())?;
    Ok(u32::from_le_bytes([slice[0], slice[1], slice[2], slice[3]]))
}

fn read_utf16_z(data: &[u8], offset: usize) -> Result<String, String> {
    if offset >= data.len() {
        return Err("Everything IPC 字符串偏移越界".into());
    }
    let mut units = Vec::new();
    let mut pos = offset;
    while pos + 1 < data.len() {
        let unit = u16::from_le_bytes([data[pos], data[pos + 1]]);
        if unit == 0 {
            return Ok(String::from_utf16_lossy(&units));
        }
        units.push(unit);
        pos += 2;
    }
    Ok(String::from_utf16_lossy(&units))
}

#[cfg(windows)]
pub fn query(raw_query: &str, max_results: u32) -> EverythingSearchResponse {
    use std::ffi::c_void;
    use std::ptr::{null, null_mut};
    use std::sync::Once;
    use windows_sys::Win32::Foundation::{HWND, LPARAM, LRESULT, WPARAM};
    use windows_sys::Win32::System::DataExchange::COPYDATASTRUCT;
    use windows_sys::Win32::System::LibraryLoader::GetModuleHandleW;
    use windows_sys::Win32::UI::WindowsAndMessaging::{
        CreateWindowExW, DefWindowProcW, DestroyWindow, DispatchMessageW, FindWindowW, GetMessageW,
        GetWindowLongPtrW, KillTimer, PostMessageW, RegisterClassW, SendMessageTimeoutW, SetTimer,
        SetWindowLongPtrW, TranslateMessage, GWLP_USERDATA, HWND_MESSAGE, MSG, SMTO_ABORTIFHUNG,
        SMTO_BLOCK, WM_APP, WM_COPYDATA, WM_TIMER, WNDCLASSW,
    };

    const EVERYTHING_IPC_COPYDATAQUERYW: usize = 2;
    const REPLY_COPYDATA_ID: u32 = 0x534B_4556;
    const TIMEOUT_TIMER_ID: usize = 1;
    const REPLY_TIMEOUT_MS: u32 = 2000;

    struct ReplyState {
        done: bool,
        timed_out: bool,
        total: u32,
        items: Vec<EverythingItem>,
        error: Option<String>,
    }

    unsafe extern "system" fn reply_wnd_proc(
        hwnd: HWND,
        msg: u32,
        wparam: WPARAM,
        lparam: LPARAM,
    ) -> LRESULT {
        match msg {
            WM_COPYDATA => {
                let state_ptr = GetWindowLongPtrW(hwnd, GWLP_USERDATA) as *mut ReplyState;
                if !state_ptr.is_null() && lparam != 0 {
                    let cds = &*(lparam as *const COPYDATASTRUCT);
                    if cds.dwData == REPLY_COPYDATA_ID as usize {
                        let state = &mut *state_ptr;
                        if cds.lpData.is_null() || cds.cbData == 0 {
                            state.error = Some("Everything 返回了空响应".into());
                        } else {
                            let slice = std::slice::from_raw_parts(
                                cds.lpData as *const u8,
                                cds.cbData as usize,
                            );
                            match parse_everything_reply_bytes(slice) {
                                Ok((total, items)) => {
                                    state.total = total;
                                    state.items = items;
                                }
                                Err(err) => {
                                    state.error = Some(err);
                                }
                            }
                        }
                        state.done = true;
                        PostMessageW(hwnd, WM_APP, 0, 0);
                        return 1;
                    }
                }
                0
            }
            WM_TIMER => {
                if wparam == TIMEOUT_TIMER_ID {
                    let state_ptr = GetWindowLongPtrW(hwnd, GWLP_USERDATA) as *mut ReplyState;
                    if !state_ptr.is_null() {
                        (*state_ptr).timed_out = true;
                    }
                    return 0;
                }
                DefWindowProcW(hwnd, msg, wparam, lparam)
            }
            _ => DefWindowProcW(hwnd, msg, wparam, lparam),
        }
    }

    fn wide_z(text: &str) -> Vec<u16> {
        text.encode_utf16().chain(std::iter::once(0)).collect()
    }

    let everything_hwnd = unsafe {
        let default_cls = wide_z("EVERYTHING_TASKBAR_NOTIFICATION");
        let hwnd = FindWindowW(default_cls.as_ptr(), null());
        if !hwnd.is_null() {
            hwnd
        } else {
            let alpha_cls = wide_z("EVERYTHING_TASKBAR_NOTIFICATION_(1.5a)");
            FindWindowW(alpha_cls.as_ptr(), null())
        }
    };

    if everything_hwnd.is_null() {
        return EverythingSearchResponse {
            available: false,
            total: 0,
            items: Vec::new(),
            message: Some("未检测到正在运行的 Everything 服务，请先启动 Everything。".into()),
        };
    }

    let Some(search_text) = normalize_everything_query(raw_query) else {
        return EverythingSearchResponse {
            available: true,
            total: 0,
            items: Vec::new(),
            message: None,
        };
    };

    let class_name = wide_z("ShineKyEverythingIpcReply");
    static REGISTER_ONCE: Once = Once::new();
    unsafe {
        let hinstance = GetModuleHandleW(null());
        REGISTER_ONCE.call_once(|| {
            let wc = WNDCLASSW {
                style: 0,
                lpfnWndProc: Some(reply_wnd_proc),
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

        let reply_hwnd = CreateWindowExW(
            0,
            class_name.as_ptr(),
            null(),
            0,
            0,
            0,
            0,
            0,
            HWND_MESSAGE,
            null_mut(),
            hinstance,
            null(),
        );
        if reply_hwnd.is_null() {
            return EverythingSearchResponse {
                available: true,
                total: 0,
                items: Vec::new(),
                message: Some("无法创建 Everything IPC 接收窗口".into()),
            };
        }

        let mut state = Box::new(ReplyState {
            done: false,
            timed_out: false,
            total: 0,
            items: Vec::new(),
            error: None,
        });
        let state_ptr = &mut *state as *mut ReplyState;
        SetWindowLongPtrW(reply_hwnd, GWLP_USERDATA, state_ptr as isize);

        let max_count = max_results.clamp(1, 200);
        let query_wide = wide_z(&search_text);
        let mut payload = Vec::with_capacity(20 + query_wide.len() * 2);
        payload.extend_from_slice(&((reply_hwnd as usize) as u32).to_le_bytes());
        payload.extend_from_slice(&REPLY_COPYDATA_ID.to_le_bytes());
        payload.extend_from_slice(&0u32.to_le_bytes());
        payload.extend_from_slice(&0u32.to_le_bytes());
        payload.extend_from_slice(&max_count.to_le_bytes());
        for unit in query_wide {
            payload.extend_from_slice(&unit.to_le_bytes());
        }

        let cds = COPYDATASTRUCT {
            dwData: EVERYTHING_IPC_COPYDATAQUERYW,
            cbData: payload.len() as u32,
            lpData: payload.as_mut_ptr() as *mut c_void,
        };

        let mut send_result: usize = 0;
        let sent = SendMessageTimeoutW(
            everything_hwnd,
            WM_COPYDATA,
            reply_hwnd as usize,
            &cds as *const COPYDATASTRUCT as isize,
            SMTO_ABORTIFHUNG | SMTO_BLOCK,
            1500,
            &mut send_result,
        );

        if sent == 0 || send_result == 0 {
            SetWindowLongPtrW(reply_hwnd, GWLP_USERDATA, 0);
            DestroyWindow(reply_hwnd);
            return EverythingSearchResponse {
                available: false,
                total: 0,
                items: Vec::new(),
                message: Some(
                    "Everything 未响应 IPC 查询，请确认 Everything 正在运行且索引已就绪。".into(),
                ),
            };
        }

        if !state.done {
            SetTimer(reply_hwnd, TIMEOUT_TIMER_ID, REPLY_TIMEOUT_MS, None);
            let mut msg: MSG = std::mem::zeroed();
            while !state.done && !state.timed_out {
                let ret = GetMessageW(&mut msg, reply_hwnd, 0, 0);
                if ret <= 0 {
                    break;
                }
                TranslateMessage(&msg);
                DispatchMessageW(&msg);
            }
            KillTimer(reply_hwnd, TIMEOUT_TIMER_ID);
        }

        SetWindowLongPtrW(reply_hwnd, GWLP_USERDATA, 0);
        DestroyWindow(reply_hwnd);

        if let Some(err) = state.error {
            EverythingSearchResponse {
                available: true,
                total: 0,
                items: Vec::new(),
                message: Some(err),
            }
        } else if state.timed_out && !state.done {
            EverythingSearchResponse {
                available: true,
                total: 0,
                items: Vec::new(),
                message: Some("Everything 查询超时，请确认索引是否正在重建。".into()),
            }
        } else {
            EverythingSearchResponse {
                available: true,
                total: state.total,
                items: state.items,
                message: None,
            }
        }
    }
}

#[cfg(not(windows))]
pub fn query(_raw_query: &str, _max_results: u32) -> EverythingSearchResponse {
    EverythingSearchResponse {
        available: false,
        total: 0,
        items: Vec::new(),
        message: Some("Everything 本地搜索仅支持 Windows 桌面端。".into()),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn normalizes_filter_prefixes_for_everything_syntax() {
        assert_eq!(normalize_everything_query(""), None);
        assert_eq!(normalize_everything_query("   "), None);
        assert_eq!(normalize_everything_query("/all"), None);
        assert_eq!(normalize_everything_query("/f   "), None);
        assert_eq!(normalize_everything_query("/fo"), None);
        assert_eq!(
            normalize_everything_query("shineky"),
            Some("shineky".to_string())
        );
        assert_eq!(
            normalize_everything_query("/all ShineKy.html"),
            Some("ShineKy.html".to_string())
        );
        assert_eq!(
            normalize_everything_query("/f 笔记"),
            Some("file: 笔记".to_string())
        );
        assert_eq!(
            normalize_everything_query("/FO Workspace"),
            Some("folder: Workspace".to_string())
        );
    }

    #[test]
    fn parses_packed_everything_ipc_listw_payload() {
        let mut buf = Vec::new();
        // Header: totfolders=1, totfiles=1, totitems=2, numfolders=1, numfiles=1, numitems=2, offset=0
        for v in [1u32, 1, 2, 1, 1, 2, 0] {
            buf.extend_from_slice(&v.to_le_bytes());
        }
        let strings_start = 28 + 2 * 12;
        let mut strings = Vec::new();
        let mut push_w = |s: &str| -> u32 {
            let off = (strings_start + strings.len()) as u32;
            for u in s.encode_utf16().chain(std::iter::once(0)) {
                strings.extend_from_slice(&u.to_le_bytes());
            }
            off
        };
        let f1 = push_w("ShineKy");
        let p1 = push_w(r"E:\Workspace");
        let f2 = push_w("交接笔记.md");
        let p2 = push_w(r"E:\Workspace\ShineKy");

        // Item 0: folder
        buf.extend_from_slice(&1u32.to_le_bytes());
        buf.extend_from_slice(&f1.to_le_bytes());
        buf.extend_from_slice(&p1.to_le_bytes());
        // Item 1: file
        buf.extend_from_slice(&0u32.to_le_bytes());
        buf.extend_from_slice(&f2.to_le_bytes());
        buf.extend_from_slice(&p2.to_le_bytes());
        buf.extend_from_slice(&strings);

        let (total, items) = parse_everything_reply_bytes(&buf).unwrap();
        assert_eq!(total, 2);
        assert_eq!(items.len(), 2);
        assert_eq!(items[0].name, "ShineKy");
        assert_eq!(items[0].full_path, r"E:\Workspace\ShineKy");
        assert!(items[0].is_folder);
        assert_eq!(items[1].name, "交接笔记.md");
        assert_eq!(items[1].full_path, r"E:\Workspace\ShineKy\交接笔记.md");
        assert!(!items[1].is_folder);
    }

    #[test]
    fn queries_running_everything_ipc_when_available() {
        let started = std::time::Instant::now();
        let res = query("ShineKy.html", 10);
        let elapsed = started.elapsed();
        if res.available {
            assert!(
                res.message.is_none(),
                "Everything IPC returned error: {:?}",
                res.message
            );
            assert!(
                elapsed.as_millis() < 1500,
                "Everything IPC took too long: {elapsed:?}"
            );
            eprintln!(
                "Live Everything IPC ok in {:?}: total={}, returned={}, first={:?}",
                elapsed,
                res.total,
                res.items.len(),
                res.items.first().map(|i| &i.full_path)
            );
        }
    }
}
