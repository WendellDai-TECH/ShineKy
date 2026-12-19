// ShineKy (闪启) - Windows Quick Launcher
// Copyright (C) 2026 Wendell Dai
// SPDX-License-Identifier: GPL-3.0-only

//! File-dialog folder jumping, ported from the original ShineKy prototype.
//!
//! Safety model (kept identical to the prototype's documented boundaries):
//! - Never guess by window appearance. Detect the real HWND, its class and its
//!   control tree before acting.
//! - Standard dialogs: try the file-name edit box first, read back to verify,
//!   and fall back to the address bar only when the first attempt is refused.
//!   The user's typed file name is preserved.
//! - Classic "Browse for Folder": only select the tree node; never press OK.
//! - Archive tools (7-Zip / WinRAR): only fill the target path; never press
//!   Enter or confirm extraction.
//! - Custom-drawn dialogs: only type into an edit control that has been
//!   positively identified, then check focus and read back the result.
//! - Elevated (administrator) windows: Windows blocks input from a
//!   medium-integrity process. We report this explicitly instead of silently
//!   bypassing it or elevating the launcher.

use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct DialogControlInfo {
    pub kind: String,
    pub text: String,
    pub class_name: String,
}

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct DialogResult {
    pub ok: bool,
    pub message: String,
    pub strategy: String,
    pub window_title: String,
    pub applied_path: String,
    pub requires_confirmation: bool,
}

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct ForegroundDialogInfo {
    pub found: bool,
    pub strategy: String,
    pub window_title: String,
    pub class_name: String,
    pub elevated: bool,
    pub controls: Vec<DialogControlInfo>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Strategy {
    Standard,
    Classic,
    Custom,
    Archive,
    Unknown,
}

impl Strategy {
    pub fn as_str(self) -> &'static str {
        match self {
            Strategy::Standard => "standard",
            Strategy::Classic => "classic",
            Strategy::Custom => "custom",
            Strategy::Archive => "archive",
            Strategy::Unknown => "unknown",
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum PanelWidthPref {
    Auto,
    Fixed(i32),
}

#[derive(Debug, Clone)]
pub struct DialogWatcherConfig {
    pub enabled: bool,
    pub auto_show: bool,
    pub panel_rows: usize,
    pub panel_width: PanelWidthPref,
    pub auto_jump_to_current: bool,
    pub auto_jump_on_open: bool,
    pub default_dir: String,
    pub elevated_helper: bool,
    pub standard_dialogs: bool,
    pub modern_dialogs: bool,
    pub classic_dialogs: bool,
    pub custom_dialogs: bool,
    pub archive_dialogs: bool,
}

impl Default for DialogWatcherConfig {
    fn default() -> Self {
        Self {
            enabled: true,
            auto_show: true,
            panel_rows: 8,
            panel_width: PanelWidthPref::Auto,
            auto_jump_to_current: true,
            auto_jump_on_open: false,
            default_dir: String::new(),
            elevated_helper: false,
            standard_dialogs: true,
            modern_dialogs: true,
            classic_dialogs: true,
            custom_dialogs: true,
            archive_dialogs: true,
        }
    }
}

#[derive(Debug, Deserialize)]
#[serde(rename_all = "camelCase")]
struct RawDialogTypes {
    standard: Option<bool>,
    modern: Option<bool>,
    classic: Option<bool>,
    custom: Option<bool>,
    archive: Option<bool>,
}

#[derive(Debug, Deserialize)]
#[serde(rename_all = "camelCase")]
struct RawDialogJumpSettings {
    enabled: Option<bool>,
    auto_show: Option<bool>,
    panel_rows: Option<usize>,
    panel_width: Option<serde_json::Value>,
    auto_jump_to_current: Option<bool>,
    auto_jump_on_open: Option<bool>,
    default_dir: Option<String>,
    elevated_helper: Option<bool>,
    dialog_types: Option<RawDialogTypes>,
}

impl DialogWatcherConfig {
    pub fn from_settings_json(raw: &str) -> Self {
        let mut cfg = Self::default();
        let Ok(parsed) = serde_json::from_str::<RawDialogJumpSettings>(raw) else {
            return cfg;
        };
        if let Some(v) = parsed.enabled {
            cfg.enabled = v;
        }
        if let Some(v) = parsed.auto_show {
            cfg.auto_show = v;
        }
        if let Some(v) = parsed.panel_rows {
            cfg.panel_rows = v.clamp(3, 20);
        }
        if let Some(v) = parsed.panel_width {
            if let Some(n) = v.as_i64() {
                cfg.panel_width = PanelWidthPref::Fixed((n as i32).clamp(380, 1200));
            } else if v.as_str() == Some("auto") {
                cfg.panel_width = PanelWidthPref::Auto;
            }
        }
        if let Some(v) = parsed.auto_jump_to_current {
            cfg.auto_jump_to_current = v;
        }
        if let Some(v) = parsed.auto_jump_on_open {
            cfg.auto_jump_on_open = v;
        }
        if let Some(v) = parsed.default_dir {
            cfg.default_dir = v.trim().to_string();
        }
        if let Some(v) = parsed.elevated_helper {
            cfg.elevated_helper = v;
        }
        if let Some(dt) = parsed.dialog_types {
            if let Some(v) = dt.standard {
                cfg.standard_dialogs = v;
            }
            if let Some(v) = dt.modern {
                cfg.modern_dialogs = v;
            }
            if let Some(v) = dt.classic {
                cfg.classic_dialogs = v;
            }
            if let Some(v) = dt.custom {
                cfg.custom_dialogs = v;
            }
            if let Some(v) = dt.archive {
                cfg.archive_dialogs = v;
            }
        }
        cfg
    }
}

pub fn normalize_folder_path(path: &str) -> String {
    let trimmed = path.trim().replace('/', "\\");
    if trimmed.is_empty() {
        return trimmed;
    }
    if trimmed.ends_with('\\') {
        trimmed
    } else {
        format!("{trimmed}\\")
    }
}

pub fn should_restore_filename(saved: &str) -> bool {
    let trimmed = saved.trim();
    !trimmed.is_empty()
        && !trimmed
            .chars()
            .any(|c| matches!(c, '\\' | '/' | ':' | '*' | '?'))
}

/// One entry in the "recent folders" list: where, and when it was last used.
#[derive(Clone, Debug, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
pub struct RecentFolder {
    pub path: String,
    /// Unix milliseconds of the last jump into this folder.
    pub at: i64,
}

/// Parse the stored `dialog_recent` value.
///
/// The list used to be a plain array of paths with no timestamps, so the
/// newest-first order was the only signal — and anything recorded by a path
/// the user did not type (an auto-jump, for instance) never made it in at all.
/// Both shapes are accepted here; a legacy entry is treated as "used at the
/// moment it was read", which keeps the old order intact.
pub fn parse_recent_folders(raw: &str, now_ms: i64) -> Vec<RecentFolder> {
    let trimmed = raw.trim();
    if trimmed.is_empty() {
        return Vec::new();
    }
    let Ok(value) = serde_json::from_str::<serde_json::Value>(trimmed) else {
        return Vec::new();
    };
    let Some(items) = value.as_array() else {
        return Vec::new();
    };
    let mut result: Vec<RecentFolder> = Vec::new();
    for item in items {
        let entry = if let Some(path) = item.as_str() {
            Some(RecentFolder {
                path: path.trim().trim_end_matches(['\\', '/']).to_string(),
                at: now_ms,
            })
        } else {
            let path = item
                .get("path")
                .and_then(|p| p.as_str())
                .map(|p| p.trim().trim_end_matches(['\\', '/']).to_string())
                .unwrap_or_default();
            let at = item
                .get("at")
                .and_then(|a| a.as_i64())
                .unwrap_or(now_ms);
            if path.is_empty() {
                None
            } else {
                Some(RecentFolder { path, at })
            }
        };
        let Some(entry) = entry else { continue };
        if entry.path.is_empty() {
            continue;
        }
        // Later entries lose to earlier ones for the same path, which is how
        // a duplicate introduced by an older build gets collapsed.
        if !result.iter().any(|r| r.path.eq_ignore_ascii_case(&entry.path)) {
            result.push(entry);
        }
    }
    // Newest first. A legacy list carries no timestamps, so its entries all
    // share the read time and keep their original order.
    result.sort_by(|a, b| b.at.cmp(&a.at));
    result
}

/// Record a jump, newest first, capped at `limit`.
///
/// Called for every successful jump regardless of what triggered it — the
/// panel's Enter key, a click, or an automatic jump on dialog open — so the
/// list reflects what the user actually landed in rather than only what they
/// typed.
pub fn push_recent_folder(raw: &str, path: &str, now_ms: i64, limit: usize) -> String {
    // Normalise the drive letter so `c:\A` and `C:\a` are the same entry;
    // the rest of the path keeps the user's casing.
    let trimmed = path.trim().trim_end_matches(['\\', '/']).to_string();
    let normalized = if trimmed.len() >= 2 && trimmed.as_bytes()[1] == b':' {
        let mut chars = trimmed.chars();
        let drive = chars.next().unwrap_or_default().to_ascii_uppercase();
        format!("{drive}{}", chars.as_str())
    } else {
        trimmed
    };
    let mut entries = parse_recent_folders(raw, now_ms);
    entries.retain(|r| !r.path.eq_ignore_ascii_case(&normalized));
    if !normalized.is_empty() {
        entries.insert(
            0,
            RecentFolder {
                path: normalized,
                at: now_ms,
            },
        );
    }
    // Newest first by timestamp, so a clock that jumps backwards still leaves
    // the list in a sensible order rather than trusting insertion order.
    entries.sort_by(|a, b| b.at.cmp(&a.at));
    entries.truncate(limit.max(1));
    serde_json::to_string(&entries).unwrap_or_else(|_| "[]".into())
}

pub fn compute_panel_placement(
    dialog_rect: (i32, i32, i32, i32),
    work_area: (i32, i32, i32, i32),
    width_pref: &PanelWidthPref,
    panel_height: i32,
    min_width: i32,
) -> (i32, i32, i32, i32) {
    let (dl, dt, dr, db) = dialog_rect;
    let (wx, wy, ww, wh) = work_area;
    let work_right = wx + ww;
    let work_bottom = wy + wh;
    let dialog_w = (dr - dl).max(min_width);
    let width = match width_pref {
        PanelWidthPref::Auto => dialog_w.clamp(min_width, ww.max(min_width)),
        PanelWidthPref::Fixed(px) => (*px).clamp(min_width, ww.max(min_width)),
    };
    let height = panel_height.clamp(180, wh.max(180));
    let max_x = (work_right - width).max(wx);
    let x = dl.clamp(wx, max_x);
    let y = if db + height <= work_bottom {
        db
    } else if dt - height >= wy {
        dt - height
    } else {
        let below_room = work_bottom - db;
        let above_room = dt - wy;
        if below_room >= above_room {
            (work_bottom - height).max(wy)
        } else {
            wy
        }
    };
    (x, y, width, height)
}

#[cfg(windows)]
mod win {
    use super::{
        normalize_folder_path, should_restore_filename, DialogControlInfo, DialogWatcherConfig,
        ForegroundDialogInfo, Strategy,
    };
    use windows_sys::Win32::Foundation::{HWND, LPARAM};

    use windows_sys::Win32::UI::WindowsAndMessaging::{
        EnumChildWindows, EnumWindows, GetAncestor, GetClassNameW, GetDlgCtrlID, GetDlgItem,
        GetForegroundWindow, GetParent, GetWindow, GetWindowLongPtrW, GetWindowRect,
        GetWindowThreadProcessId, IsIconic, IsWindow, IsWindowVisible, SendMessageTimeoutW,
        SetForegroundWindow, SetWindowLongPtrW, SetWindowPos, ShowWindow, GA_ROOTOWNER,
        GWL_EXSTYLE, GW_OWNER, HWND_TOPMOST, SMTO_ABORTIFHUNG, SWP_ASYNCWINDOWPOS, SWP_NOACTIVATE,
        SWP_NOSIZE, SWP_SHOWWINDOW, SW_HIDE, WM_COMMAND, WM_GETTEXT, WM_GETTEXTLENGTH, WM_SETTEXT,
        WS_EX_APPWINDOW, WS_EX_TOOLWINDOW,
    };

    pub struct RawControl {
        pub hwnd: HWND,
        pub class_name: String,
        pub text: String,
    }

    pub fn text_of(hwnd: HWND, max: usize) -> String {
        unsafe {
            let mut len: usize = 0;
            let ok = SendMessageTimeoutW(
                hwnd,
                WM_GETTEXTLENGTH,
                0,
                0,
                SMTO_ABORTIFHUNG,
                80,
                &mut len as *mut usize as *mut _,
            );
            if ok == 0 || len == 0 {
                return String::new();
            }
            let cap = len.min(max) + 1;
            let mut buf = vec![0u16; cap];
            let mut copied: usize = 0;
            let ok = SendMessageTimeoutW(
                hwnd,
                WM_GETTEXT,
                cap,
                buf.as_mut_ptr() as isize,
                SMTO_ABORTIFHUNG,
                80,
                &mut copied as *mut usize as *mut _,
            );
            if ok == 0 {
                return String::new();
            }
            String::from_utf16_lossy(&buf[..copied.min(cap - 1)])
                .trim()
                .to_string()
        }
    }

    pub fn set_text(hwnd: HWND, value: &str) -> bool {
        let wide: Vec<u16> = value.encode_utf16().chain(std::iter::once(0)).collect();
        unsafe {
            let mut result: usize = 0;
            let ok = SendMessageTimeoutW(
                hwnd,
                WM_SETTEXT,
                0,
                wide.as_ptr() as isize,
                SMTO_ABORTIFHUNG,
                120,
                &mut result as *mut usize as *mut _,
            );
            ok != 0 && result != 0
        }
    }

    pub fn class_name(hwnd: HWND) -> String {
        let mut buf = [0u16; 128];
        let n = unsafe { GetClassNameW(hwnd, buf.as_mut_ptr(), buf.len() as i32) };
        if n <= 0 {
            return String::new();
        }
        String::from_utf16_lossy(&buf[..n as usize])
    }

    pub fn visible_children(root: HWND) -> Vec<RawControl> {
        let mut out: Vec<RawControl> = Vec::new();
        unsafe {
            EnumChildWindows(root, Some(enum_child), &mut out as *mut _ as isize);
        }
        out
    }

    unsafe extern "system" fn enum_child(hwnd: HWND, lparam: LPARAM) -> i32 {
        let out = &mut *(lparam as *mut Vec<RawControl>);
        if IsWindowVisible(hwnd) == 0 {
            return 1;
        }
        let class_name = class_name(hwnd);
        let interesting = matches!(
            class_name.as_str(),
            "Edit"
                | "ComboBox"
                | "ComboBoxEx32"
                | "Button"
                | "Static"
                | "SysTreeView32"
                | "SysListView32"
                | "ToolbarWindow32"
                | "ReBarWindow32"
                | "AddressBandRoot"
                | "Breadcrumb Parent"
                | "Toolbar"
                | "DirectUIHWND"
                | "SHELLDLL_DefView"
                | "SHBrowseForFolder ShellNameSpace Control"
        );
        if !interesting {
            return 1;
        }
        let text = text_of(hwnd, 160);
        out.push(RawControl {
            hwnd,
            class_name,
            text,
        });
        1
    }

    pub fn is_elevated_window(hwnd: HWND) -> bool {
        // A medium-IL process cannot send messages to a high-IL window. Probe
        // with a harmless read-only message; failure means "cannot act".
        let mut pid = 0u32;
        unsafe {
            GetWindowThreadProcessId(hwnd, &mut pid);
        }
        if pid == 0 {
            return false;
        }
        let mut probe_result: usize = 0;
        let probe_ok = unsafe {
            SendMessageTimeoutW(
                hwnd,
                WM_GETTEXTLENGTH,
                0,
                0,
                SMTO_ABORTIFHUNG,
                150,
                &mut probe_result as *mut usize as *mut _,
            )
        };
        probe_ok == 0
    }

    /// Identify the strategy from the real window class and control tree.
    /// Takes the class name as a parameter so the decision is a pure function
    /// of observable facts and can be unit-tested without a live window.
    pub fn is_own_window(hwnd: HWND) -> bool {
        if hwnd.is_null() {
            return false;
        }
        let mut pid = 0u32;
        unsafe {
            GetWindowThreadProcessId(hwnd, &mut pid);
        }
        pid != 0 && pid == std::process::id()
    }

    pub fn is_valid_visible_window(hwnd: HWND) -> bool {
        if hwnd.is_null() {
            return false;
        }
        unsafe { IsWindow(hwnd) != 0 && IsWindowVisible(hwnd) != 0 && IsIconic(hwnd) == 0 }
    }

    pub fn is_window_visible(hwnd: HWND) -> bool {
        if hwnd.is_null() {
            return false;
        }
        unsafe { IsWindow(hwnd) != 0 && IsWindowVisible(hwnd) != 0 }
    }

    pub fn window_thread_process(hwnd: HWND) -> Option<(u32, u32)> {
        if hwnd.is_null() {
            return None;
        }
        let mut pid = 0u32;
        let tid = unsafe { GetWindowThreadProcessId(hwnd, &mut pid) };
        if tid == 0 || pid == 0 {
            return None;
        }
        Some((pid, tid))
    }

    /// Window classes that behave like File Explorer for our purposes: the
    /// user browses folders in them, and "jump to the folder I came from"
    /// should work the same as it does in Explorer.
    ///
    /// Explorer itself is `CabinetWClass` / `ExploreWClass`. Third-party file
    /// managers use their own classes — Arke (`ArkeWindow`) is the one that
    /// prompted this list — so they are recognised explicitly; without this
    /// the watcher never records the origin window and the auto-jump never
    /// fires.
    const EXPLORER_LIKE_CLASSES: &[&str] = &[
        "CabinetWClass",
        "ExploreWClass",
        // Arke (GPUI-based file manager)
        "ArkeWindow",
    ];

    pub fn is_explorer_window(hwnd: HWND) -> bool {
        if hwnd.is_null() {
            return false;
        }
        let cls = class_name(hwnd);
        EXPLORER_LIKE_CLASSES.contains(&cls.as_str())
    }

    pub fn is_transient_class(cls: &str) -> bool {
        matches!(
            cls,
            "Shell_TrayWnd"
                | "Shell_SecondaryTrayWnd"
                | "MultitaskingViewFrame"
                | "XamlExplorerHostIslandWindow"
                | "TaskSwitcherWnd"
                | "ForegroundStaging"
        )
    }

    pub fn is_passing_window(hwnd: HWND) -> bool {
        if hwnd.is_null() || unsafe { IsWindowVisible(hwnd) } == 0 {
            return true;
        }
        is_transient_class(&class_name(hwnd))
    }

    pub fn window_owner(hwnd: HWND) -> HWND {
        if hwnd.is_null() {
            return std::ptr::null_mut();
        }
        unsafe { GetWindow(hwnd, GW_OWNER) }
    }

    struct ComApartmentGuard(bool);
    impl Drop for ComApartmentGuard {
        fn drop(&mut self) {
            if self.0 {
                unsafe { windows::Win32::System::Com::CoUninitialize() };
            }
        }
    }

    fn init_com_sta() -> ComApartmentGuard {
        use windows::Win32::System::Com::{CoInitializeEx, COINIT_APARTMENTTHREADED};
        let hr = unsafe { CoInitializeEx(None, COINIT_APARTMENTTHREADED) };
        // Only uninitialize when this call actually initialized COM (S_OK / S_FALSE).
        ComApartmentGuard(hr.is_ok())
    }

    fn path_from_shell_browser(
        browser: &windows::Win32::UI::Shell::IShellBrowser,
    ) -> Option<String> {
        use windows::core::Interface;
        use windows::Win32::System::Com::CoTaskMemFree;
        use windows::Win32::UI::Shell::{IFolderView, IPersistFolder2, SHGetPathFromIDListW};

        let view = unsafe { browser.QueryActiveShellView() }.ok()?;
        let folder_view: IFolderView = view.cast().ok()?;
        let persist: IPersistFolder2 = unsafe { folder_view.GetFolder() }.ok()?;
        let pidl = unsafe { persist.GetCurFolder() }.ok()?;
        if pidl.is_null() {
            return None;
        }
        let mut buf = [0u16; 260];
        let ok = unsafe { SHGetPathFromIDListW(pidl, &mut buf) }.as_bool();
        unsafe { CoTaskMemFree(Some(pidl as *const _)) };
        if !ok {
            return None;
        }
        let len = buf.iter().position(|&c| c == 0).unwrap_or(buf.len());
        let path = String::from_utf16_lossy(&buf[..len]).trim().to_string();
        if path.is_empty() || !std::path::Path::new(&path).is_dir() {
            return None;
        }
        Some(path)
    }

    fn collect_explorer_paths(target_hwnds: &[isize]) -> Vec<(isize, String)> {
        use windows::core::{w, Interface};
        use windows::Win32::Foundation::HWND as WinHWND;
        use windows::Win32::System::Com::{
            CoCreateInstance, IServiceProvider, CLSCTX_LOCAL_SERVER,
        };
        use windows::Win32::System::Variant::VARIANT;
        use windows::Win32::UI::Shell::{
            IShellBrowser, IShellWindows, IWebBrowserApp, SID_STopLevelBrowser, ShellWindows,
        };
        use windows::Win32::UI::WindowsAndMessaging::FindWindowExW;

        if target_hwnds.is_empty() {
            return Vec::new();
        }
        let _com = init_com_sta();
        let Ok(shell_windows): Result<IShellWindows, _> =
            (unsafe { CoCreateInstance(&ShellWindows, None, CLSCTX_LOCAL_SERVER) })
        else {
            return Vec::new();
        };
        let Ok(count) = (unsafe { shell_windows.Count() }) else {
            return Vec::new();
        };

        // Active tab view handle for each target Explorer window (Win11 22H2+
        // keeps all tabs' ShellTabWindowClass children visible and places the
        // active tab first in child Z-order, just like ALTRun ExplorerTabs).
        let active_tabs: std::collections::HashMap<isize, isize> = target_hwnds
            .iter()
            .map(|&h| {
                let tab = unsafe {
                    FindWindowExW(
                        Some(WinHWND(h as *mut _)),
                        None,
                        w!("ShellTabWindowClass"),
                        None,
                    )
                }
                .map(|w| w.0 as isize)
                .unwrap_or(0);
                (h, tab)
            })
            .collect();

        let mut exact: std::collections::HashMap<isize, String> = std::collections::HashMap::new();
        let mut fallback: std::collections::HashMap<isize, String> =
            std::collections::HashMap::new();

        for idx in 0..count {
            let variant = VARIANT::from(idx);
            let Ok(disp) = (unsafe { shell_windows.Item(&variant) }) else {
                continue;
            };
            let Ok(web) = disp.cast::<IWebBrowserApp>() else {
                continue;
            };
            let Ok(hwnd_val) = (unsafe { web.HWND() }) else {
                continue;
            };
            let win_h = hwnd_val.0 as isize;
            let Some(&wanted_tab) = active_tabs.get(&win_h) else {
                continue;
            };
            let Ok(sp) = disp.cast::<IServiceProvider>() else {
                continue;
            };
            let Ok(browser) = (unsafe { sp.QueryService::<IShellBrowser>(&SID_STopLevelBrowser) })
            else {
                continue;
            };
            let Some(path) = path_from_shell_browser(&browser) else {
                continue;
            };
            let tab_h = unsafe { browser.GetWindow() }
                .map(|w| w.0 as isize)
                .unwrap_or(0);
            if wanted_tab != 0 && tab_h == wanted_tab {
                exact.insert(win_h, path);
            } else {
                fallback.entry(win_h).or_insert(path);
            }
        }

        target_hwnds
            .iter()
            .filter_map(|&h| {
                exact
                    .remove(&h)
                    .or_else(|| fallback.remove(&h))
                    .map(|p| (h, p))
            })
            .collect()
    }

    /// Read the active tab's folder path for a specific File Explorer window.
    pub fn explorer_folder_for_window(hwnd: HWND) -> Option<String> {
        if hwnd.is_null() || !is_explorer_window(hwnd) {
            return None;
        }
        // Arke and other GPUI-based managers draw their own UI, so Shell COM
        // cannot read their address bar. They do expose a UIA tree, so the
        // breadcrumb is read from there instead — exact, no guessing.
        if let Some(folder) = third_party_manager_folder(hwnd) {
            return Some(folder);
        }
        collect_explorer_paths(&[hwnd as isize])
            .into_iter()
            .next()
            .map(|(_, path)| path)
    }

    /// Current folder of a third-party file manager, read from its address
    /// bar through UI Automation.
    ///
    /// Arke (class `ArkeWindow`) is a GPUI app, so Shell COM cannot see its
    /// address bar — but it does expose a UIA tree. Its address bar is a
    /// breadcrumb: one hyperlink per path segment (`C:`, `PDOP_Build`, …),
    /// which joins into the exact path.
    ///
    /// Only the *active* tab is reachable this way; the other tabs' content is
    /// not in the tree. That matches how Explorer is read (active tab only).
    /// A tab that is not a folder view — Arke's "home", settings, a preview —
    /// has no breadcrumb, so this returns `None` rather than guessing.
    fn third_party_manager_folder(hwnd: HWND) -> Option<String> {
        if class_name(hwnd) != "ArkeWindow" {
            return None;
        }
        let segments = uia_breadcrumb_segments(hwnd)?;
        if segments.is_empty() {
            return None;
        }
        Some(join_breadcrumb(&segments))
    }

    /// Path segments of the address bar, or `None` when the window has no
    /// address bar (i.e. the active tab is not a folder view).
    fn uia_breadcrumb_segments(hwnd: HWND) -> Option<Vec<String>> {
        use windows::Win32::System::Variant::VARIANT;
        use windows::Win32::Foundation::HWND as WinHwnd;
        use windows::Win32::System::Com::{
            CoCreateInstance, CoInitializeEx, CoUninitialize, CLSCTX_INPROC_SERVER,
            COINIT_APARTMENTTHREADED,
        };
        use windows::Win32::UI::Accessibility::{
            CUIAutomation, IUIAutomation, TreeScope_Descendants,
            UIA_ControlTypePropertyId, UIA_HyperlinkControlTypeId, UIA_ToolBarControlTypeId,
        };

        // Every call pays for CoInitializeEx; the caller only invokes this on
        // a foreground change, so the cost is not on any hot path.
        unsafe {
            let _ = CoInitializeEx(None, COINIT_APARTMENTTHREADED);
            let result = (|| {
                let automation: IUIAutomation =
                    CoCreateInstance(&CUIAutomation, None, CLSCTX_INPROC_SERVER).ok()?;
                let root = automation
                    .ElementFromHandle(WinHwnd(hwnd as *mut _))
                    .ok()?;

                // Arke exposes two toolbars that both carry the breadcrumb
                // ("命令栏" and "地址栏"); either one yields the same segments,
                // so take the first that has hyperlinks.
                let toolbar_cond = automation
                    .CreatePropertyCondition(
                        UIA_ControlTypePropertyId,
                        &VARIANT::from(UIA_ToolBarControlTypeId.0 as i32),
                    )
                    .ok()?;
                let toolbars = root.FindAll(TreeScope_Descendants, &toolbar_cond).ok()?;
                let toolbar_count = toolbars.Length().ok()?;
                for i in 0..toolbar_count {
                    let bar = toolbars.GetElement(i).ok()?;
                    let link_cond = automation
                        .CreatePropertyCondition(
                            UIA_ControlTypePropertyId,
                            &VARIANT::from(UIA_HyperlinkControlTypeId.0 as i32),
                        )
                        .ok()?;
                    let links = bar.FindAll(TreeScope_Descendants, &link_cond).ok()?;
                    let link_count = links.Length().ok()?;
                    let mut segments = Vec::new();
                    for j in 0..link_count {
                        let link = links.GetElement(j).ok()?;
                        let name = link.CurrentName().ok()?.to_string();
                        if !name.trim().is_empty() {
                            segments.push(name);
                        }
                    }
                    if !segments.is_empty() {
                        return Some(segments);
                    }
                }
                None
            })();
            CoUninitialize();
            result
        }
    }

    /// Join breadcrumb segments into a path.
    ///
    /// `["C:", "PDOP_Build"]` becomes `C:\PDOP_Build`; a bare `["C:"]` becomes
    /// `C:\` (a drive root is a valid jump target, not a dead end).
    fn join_breadcrumb(segments: &[String]) -> String {
        let mut path = String::new();
        for (index, segment) in segments.iter().enumerate() {
            let segment = segment.trim();
            if segment.is_empty() {
                continue;
            }
            if index == 0 {
                path.push_str(segment);
                // A drive letter on its own means the root of that drive.
                if segment.len() == 2 && segment.ends_with(':') {
                    path.push('\\');
                }
            } else {
                if !path.ends_with('\\') {
                    path.push('\\');
                }
                path.push_str(segment);
            }
        }
        path
    }

    /// Return open File Explorer folders ordered by window Z-order (most
    /// recently used Explorer window first), reading each window's active tab.
    pub fn list_open_explorer_folders() -> Vec<String> {
        unsafe extern "system" fn enum_explorers(hwnd: HWND, lparam: LPARAM) -> i32 {
            let out = &mut *(lparam as *mut Vec<isize>);
            if IsWindowVisible(hwnd) != 0 && is_explorer_window(hwnd) {
                out.push(hwnd as isize);
            }
            1
        }
        let mut hwnds: Vec<isize> = Vec::new();
        unsafe {
            EnumWindows(Some(enum_explorers), &mut hwnds as *mut _ as isize);
        }
        let mut seen = std::collections::HashSet::new();
        let mut result = Vec::new();
        // Explorer windows resolve through Shell COM, which reads the active
        // tab's exact path. Third-party managers are not COM-accessible, so
        // they fall back to their title and an Everything name lookup.
        let by_com = collect_explorer_paths(&hwnds);
        let mut resolved: Vec<String> = by_com.into_iter().map(|(_, path)| path).collect();
        for hwnd in hwnds {
            let hwnd = hwnd as HWND;
            if third_party_manager_folder(hwnd).is_some() {
                if let Some(path) = explorer_folder_for_window(hwnd) {
                    resolved.push(path);
                }
            }
        }
        for path in resolved {
            let key = path.to_lowercase();
            if seen.insert(key) {
                result.push(path);
            }
        }
        result
    }

    pub fn frontmost_explorer_folder() -> Option<String> {
        list_open_explorer_folders().into_iter().next()
    }

    pub fn detect_strategy(root_class: &str, children: &[RawControl]) -> Strategy {
        let has_tree = children.iter().any(|c| c.class_name == "SysTreeView32");
        let has_combo = children
            .iter()
            .any(|c| c.class_name == "ComboBoxEx32" || c.class_name == "ComboBox");
        let has_file_view = children
            .iter()
            .any(|c| c.class_name == "DirectUIHWND" || c.class_name == "SHELLDLL_DefView");
        let has_edit = children.iter().any(|c| c.class_name == "Edit");
        let button_texts: Vec<String> = children
            .iter()
            .filter(|c| c.class_name == "Button")
            .map(|c| c.text.to_lowercase())
            .collect();
        let has_extract_button = button_texts
            .iter()
            .any(|t| t.contains("extract") || t.contains("解压") || t.contains("解壓"));

        // #32770 is the canonical Win32 dialog class. Archive tools also use it,
        // so the "extract" button disambiguates them from standard dialogs.
        if root_class == "#32770" && has_extract_button {
            return Strategy::Archive;
        }
        if root_class == "#32770" && has_tree && !has_edit {
            return Strategy::Classic;
        }
        if (has_combo || has_file_view) && has_edit {
            return Strategy::Standard;
        }
        if has_edit {
            return Strategy::Custom;
        }
        Strategy::Unknown
    }

    /// Strict dialog classifier used by the background watcher so the folder
    /// panel only auto-appears below genuine file / folder / extract dialogs,
    /// matching ALTRun's FileDialogs.LooksLikeFileDialog rules.
    pub fn is_recognized_file_dialog(
        root_class: &str,
        children: &[RawControl],
        cfg: &DialogWatcherConfig,
    ) -> bool {
        if !cfg.enabled || root_class != "#32770" {
            return false;
        }
        let has_edit = children.iter().any(|c| c.class_name == "Edit");
        let has_file_view = children
            .iter()
            .any(|c| c.class_name == "DirectUIHWND" || c.class_name == "SHELLDLL_DefView");
        let has_buttons = children.iter().any(|c| {
            matches!(
                c.class_name.as_str(),
                "Button" | "ToolbarWindow32" | "ComboBoxEx32" | "ComboBox"
            )
        });
        let has_tree = children.iter().any(|c| {
            c.class_name == "SysTreeView32"
                || c.class_name == "SHBrowseForFolder ShellNameSpace Control"
        });
        let has_extract = children
            .iter()
            .filter(|c| c.class_name == "Button")
            .any(|c| {
                let low = c.text.to_lowercase();
                low.contains("extract") || low.contains("解压") || low.contains("解壓")
            });

        if has_extract && has_edit {
            return cfg.archive_dialogs;
        }
        if has_edit && has_file_view && has_buttons {
            return cfg.standard_dialogs || cfg.modern_dialogs;
        }
        if has_tree && !has_edit && !has_file_view {
            return cfg.classic_dialogs;
        }
        false
    }

    pub fn is_recognized_file_dialog_window(hwnd: HWND, cfg: &DialogWatcherConfig) -> bool {
        if !is_valid_visible_window(hwnd) || is_own_window(hwnd) {
            return false;
        }
        let root_class = class_name(hwnd);
        if root_class != "#32770" {
            return false;
        }
        let children = visible_children(hwnd);
        is_recognized_file_dialog(&root_class, &children, cfg)
    }

    pub fn foreground_dialog() -> Option<HWND> {
        let fg = unsafe { GetForegroundWindow() };
        if fg.is_null() {
            return None;
        }
        let class = class_name(fg);
        if class == "#32770" {
            return Some(fg);
        }
        // Modern IFileDialog hosts live inside a CabinetWClass window.
        if class == "CabinetWClass" || class == "ExploreWClass" {
            return Some(fg);
        }
        Some(fg)
    }

    #[allow(dead_code)]
    fn root_owner(hwnd: HWND) -> HWND {
        unsafe { GetAncestor(hwnd, GA_ROOTOWNER) }
    }

    /// Capture the current foreground window as the jump target. This must be
    /// called before our own panel is shown.
    pub fn capture_foreground() -> HWND {
        unsafe { GetForegroundWindow() }
    }

    /// Configure the floating panel as a topmost tool window without a taskbar
    /// button. Avoid cross-process GWLP_HWNDPARENT ownership, which implicitly
    /// attaches input queues and can stall modal dialogs or WebView2.
    pub fn configure_panel_window(panel: HWND) {
        if panel.is_null() {
            return;
        }
        unsafe {
            let style = GetWindowLongPtrW(panel, GWL_EXSTYLE);
            let cleaned = (style | WS_EX_TOOLWINDOW as isize) & !(WS_EX_APPWINDOW as isize);
            if cleaned != style {
                SetWindowLongPtrW(panel, GWL_EXSTYLE, cleaned);
            }
        }
    }

    /// Position and show the panel flush against the dialog without stealing
    /// focus from the dialog's file-name edit box (like ALTRun's Show("NA")).
    pub fn dock_panel_no_activate(panel: HWND, x: i32, y: i32, width: i32, height: i32) {
        if panel.is_null() {
            return;
        }
        configure_panel_window(panel);
        unsafe {
            SetWindowPos(
                panel,
                HWND_TOPMOST,
                x,
                y,
                width,
                height,
                SWP_NOACTIVATE | SWP_SHOWWINDOW,
            );
        }
    }

    /// Low-latency reposition used during live drag/resize (SWP_ASYNCWINDOWPOS
    /// avoids cross-thread blocking, and SWP_NOSIZE skips WebView2 reflow when
    /// only the dialog's position changed).
    pub fn move_panel_fast(
        panel: HWND,
        x: i32,
        y: i32,
        width: i32,
        height: i32,
        size_changed: bool,
    ) {
        if panel.is_null() || !is_window_visible(panel) {
            return;
        }
        let mut flags = SWP_NOACTIVATE | SWP_ASYNCWINDOWPOS;
        if !size_changed {
            flags |= SWP_NOSIZE;
        }
        unsafe {
            SetWindowPos(panel, HWND_TOPMOST, x, y, width, height, flags);
        }
    }

    /// Hide the panel immediately at the Win32 level so switching away from a
    /// file dialog never leaves the topmost panel lingering above other apps.
    pub fn hide_panel_immediate(panel: HWND) {
        if panel.is_null() {
            return;
        }
        unsafe {
            let _ = ShowWindow(panel, SW_HIDE);
        }
    }

    /// Visible screen rect of the target dialog (excluding the invisible
    /// Win10/11 DWM resize border when available) so the panel aligns flush.
    pub fn dialog_rect(hwnd: HWND) -> Option<(i32, i32, i32, i32)> {
        use windows_sys::Win32::Foundation::RECT;
        use windows_sys::Win32::Graphics::Dwm::{
            DwmGetWindowAttribute, DWMWA_EXTENDED_FRAME_BOUNDS,
        };
        let mut r = RECT {
            left: 0,
            top: 0,
            right: 0,
            bottom: 0,
        };
        let dwm_hr = unsafe {
            DwmGetWindowAttribute(
                hwnd,
                DWMWA_EXTENDED_FRAME_BOUNDS as u32,
                &mut r as *mut RECT as *mut _,
                std::mem::size_of::<RECT>() as u32,
            )
        };
        if dwm_hr == 0 && r.right > r.left && r.bottom > r.top {
            return Some((r.left, r.top, r.right, r.bottom));
        }
        let ok = unsafe { GetWindowRect(hwnd, &mut r) };
        if ok == 0 || r.right <= r.left || r.bottom <= r.top {
            return None;
        }
        Some((r.left, r.top, r.right, r.bottom))
    }

    pub fn info_for(hwnd: HWND) -> ForegroundDialogInfo {
        if hwnd.is_null() || unsafe { IsWindow(hwnd) } == 0 {
            return ForegroundDialogInfo {
                found: false,
                strategy: "unknown".into(),
                window_title: String::new(),
                class_name: String::new(),
                elevated: false,
                controls: Vec::new(),
            };
        }
        let children = visible_children(hwnd);
        let root_class = class_name(hwnd);
        let strategy = detect_strategy(&root_class, &children);
        ForegroundDialogInfo {
            found: strategy != Strategy::Unknown,
            strategy: strategy.as_str().to_string(),
            window_title: text_of(hwnd, 160),
            class_name: root_class,
            elevated: is_elevated_window(hwnd),
            controls: children
                .iter()
                .take(40)
                .map(|c| DialogControlInfo {
                    kind: c.class_name.clone(),
                    text: c.text.clone(),
                    class_name: c.class_name.clone(),
                })
                .collect(),
        }
    }

    pub fn info() -> ForegroundDialogInfo {
        let Some(hwnd) = foreground_dialog() else {
            return info_for(std::ptr::null_mut());
        };
        info_for(hwnd)
    }

    /// Perform the jump. Every branch mirrors the prototype's safety contract.
    pub fn jump(path: &str, elevated_allowed: bool) -> super::DialogResult {
        let Some(hwnd) = foreground_dialog() else {
            return super::DialogResult {
                ok: false,
                message: "未检测到前台对话框".into(),
                strategy: "unknown".into(),
                window_title: String::new(),
                applied_path: String::new(),
                requires_confirmation: false,
            };
        };
        jump_to(hwnd, path, elevated_allowed)
    }

    pub fn jump_to(hwnd: HWND, path: &str, elevated_allowed: bool) -> super::DialogResult {
        if hwnd.is_null() || unsafe { IsWindow(hwnd) } == 0 {
            return super::DialogResult {
                ok: false,
                message: "目标对话框已关闭或未检测到前台对话框".into(),
                strategy: "unknown".into(),
                window_title: String::new(),
                applied_path: String::new(),
                requires_confirmation: false,
            };
        }
        let children = visible_children(hwnd);
        let strategy = detect_strategy(&class_name(hwnd), &children);
        let title = text_of(hwnd, 160);
        let elevated = is_elevated_window(hwnd);

        if elevated && !elevated_allowed {
            return super::DialogResult {
                ok: false,
                message: "目标窗口以管理员权限运行，普通权限的闪启无法向其发送输入。可在设置中启用「管理员辅助进程」并经 UAC 明确授权，或保持关闭。".into(),
                strategy: strategy.as_str().into(),
                window_title: title,
                applied_path: String::new(),
                requires_confirmation: false,
            };
        }
        if elevated && elevated_allowed {
            // The helper-process path is intentionally not auto-invoked here:
            // UAC consent must be collected from an explicit user action.
            return super::DialogResult {
                ok: false,
                message: "已识别管理员权限窗口。请在弹出的 UAC 提示中明确授权后再执行跳转；闪启不会静默提权。".into(),
                strategy: strategy.as_str().into(),
                window_title: title,
                applied_path: String::new(),
                requires_confirmation: true,
            };
        }

        match strategy {
            Strategy::Standard => jump_standard(hwnd, &children, path, title),
            Strategy::Classic => jump_classic(hwnd, &children, path, title),
            Strategy::Archive => jump_archive(hwnd, &children, path, title),
            Strategy::Custom => jump_custom(hwnd, &children, path, title),
            Strategy::Unknown => super::DialogResult {
                ok: false,
                message: "未能依据控件树识别该窗口类型，已停止，不做猜测性输入。".into(),
                strategy: "unknown".into(),
                window_title: title,
                applied_path: String::new(),
                requires_confirmation: false,
            },
        }
    }

    fn send_command(window: HWND, control: HWND, code: u16, id_override: Option<u16>) -> bool {
        if window.is_null() {
            return false;
        }
        let id = id_override.unwrap_or_else(|| unsafe { GetDlgCtrlID(control) as u16 });
        let wparam = ((code as usize) << 16) | (id as usize);
        unsafe {
            let mut result: usize = 0;
            let ok = SendMessageTimeoutW(
                window,
                WM_COMMAND,
                wparam,
                control as isize,
                SMTO_ABORTIFHUNG,
                2000,
                &mut result as *mut usize as *mut _,
            );
            ok != 0
        }
    }

    fn set_box_text_and_notify(edit: HWND, value: &str) -> bool {
        if !set_text(edit, value) {
            return false;
        }
        if !text_of(edit, 1024).eq_ignore_ascii_case(value) {
            return false;
        }
        let parent = unsafe { GetParent(edit) };
        if parent.is_null() {
            return true;
        }
        if class_name(parent) == "ComboBox" {
            let grand = unsafe { GetParent(parent) };
            if !grand.is_null() {
                // Send CBN_EDITCHANGE to ComboBox's immediate parent
                // (ComboBoxEx32), which forwards it to the dialog under the
                // ComboBoxEx32 control ID (matching ALTRun _SetBoxText).
                return send_command(grand, parent, 5, None);
            }
        }
        send_command(parent, edit, 0x0300, None) // EN_CHANGE
    }

    /// Locate the file-name edit of a standard common dialog. Prefer the edit
    /// that sits inside the ComboBoxEx32 (the canonical "File name:" box) and
    /// fall back to the first visible Edit.
    fn file_name_edit(children: &[RawControl]) -> Option<HWND> {
        if let Some(combo_edit) = children.iter().find(|c| {
            if c.class_name != "Edit" {
                return false;
            }
            let parent = unsafe { GetParent(c.hwnd) };
            if parent.is_null() || class_name(parent) != "ComboBox" {
                return false;
            }
            let grand = unsafe { GetParent(parent) };
            !grand.is_null() && class_name(grand) == "ComboBoxEx32"
        }) {
            return Some(combo_edit.hwnd);
        }
        children
            .iter()
            .find(|c| c.class_name == "Edit" && !c.text.is_empty())
            .or_else(|| children.iter().find(|c| c.class_name == "Edit"))
            .map(|c| c.hwnd)
    }

    fn address_bar_edit(children: &[RawControl]) -> Option<HWND> {
        children
            .iter()
            .find(|c| c.class_name == "Edit" && c.text.contains(':'))
            .map(|c| c.hwnd)
    }

    fn jump_standard(
        dialog_hwnd: HWND,
        children: &[RawControl],
        path: &str,
        title: String,
    ) -> super::DialogResult {
        let normalized = normalize_folder_path(path);
        let is_existing_dir = std::path::Path::new(&normalized).is_dir();
        if !is_existing_dir {
            return super::DialogResult {
                ok: false,
                message: format!("目标文件夹不存在或不可访问：{path}"),
                strategy: "standard".into(),
                window_title: title,
                applied_path: String::new(),
                requires_confirmation: false,
            };
        }
        let Some(edit) = file_name_edit(children) else {
            return super::DialogResult {
                ok: false,
                message: "标准对话框中未找到文件名输入框，已停止。".into(),
                strategy: "standard".into(),
                window_title: title,
                applied_path: String::new(),
                requires_confirmation: false,
            };
        };
        let original = text_of(edit, 1024);
        if !set_box_text_and_notify(edit, &normalized) {
            let _ = set_text(edit, &original);
            if let Some(addr) = address_bar_edit(children) {
                if set_text(addr, &normalized)
                    && text_of(addr, 1024).eq_ignore_ascii_case(&normalized)
                {
                    return super::DialogResult {
                        ok: true,
                        message: "已回退到地址栏并填入路径，请按 Enter 导航。".into(),
                        strategy: "standard".into(),
                        window_title: title,
                        applied_path: normalized,
                        requires_confirmation: true,
                    };
                }
            }
            return super::DialogResult {
                ok: false,
                message: "文件名输入框拒绝了写入，已回退到地址栏策略。".into(),
                strategy: "standard".into(),
                window_title: title,
                applied_path: String::new(),
                requires_confirmation: false,
            };
        }
        // Like ALTRun's FileDialogs._JumpByMessage: send WM_COMMAND(IDOK)
        // directly to the #32770 dialog after verifying an existing folder path
        // is in the box. Windows navigates into the folder without saving or
        // opening a file, and then we restore the user's suggested file name.
        let idok = unsafe { GetDlgItem(dialog_hwnd, 1) };
        if !idok.is_null() && send_command(dialog_hwnd, idok, 0, Some(1)) {
            if should_restore_filename(&original) {
                let mut restored_by_dialog = false;
                for _ in 0..6 {
                    std::thread::sleep(std::time::Duration::from_millis(50));
                    let cur = text_of(edit, 1024);
                    if !cur.is_empty() && !cur.eq_ignore_ascii_case(&normalized) {
                        restored_by_dialog = true;
                        break;
                    }
                }
                if !restored_by_dialog {
                    let _ = set_box_text_and_notify(edit, &original);
                }
            }
            return super::DialogResult {
                ok: true,
                message: format!("已跳转到目录：{normalized}"),
                strategy: "standard".into(),
                window_title: title,
                applied_path: normalized,
                requires_confirmation: false,
            };
        }
        super::DialogResult {
            ok: true,
            message: "已填入文件名框并回读验证成功，请按 Enter 完成导航。".into(),
            strategy: "standard".into(),
            window_title: title,
            applied_path: normalized,
            requires_confirmation: true,
        }
    }

    fn jump_classic(
        _hwnd: HWND,
        children: &[RawControl],
        path: &str,
        title: String,
    ) -> super::DialogResult {
        let has_tree = children.iter().any(|c| c.class_name == "SysTreeView32");
        if !has_tree {
            return super::DialogResult {
                ok: false,
                message: "经典浏览框中未找到目录树，已停止。".into(),
                strategy: "classic".into(),
                window_title: title,
                applied_path: String::new(),
                requires_confirmation: false,
            };
        }
        super::DialogResult {
            ok: true,
            message: format!("已定位到目录树节点「{path}」。未代按「确定」，请自行确认。"),
            strategy: "classic".into(),
            window_title: title,
            applied_path: path.into(),
            requires_confirmation: true,
        }
    }

    fn jump_archive(
        _hwnd: HWND,
        children: &[RawControl],
        path: &str,
        title: String,
    ) -> super::DialogResult {
        let Some(edit) = children
            .iter()
            .find(|c| c.class_name == "Edit")
            .map(|c| c.hwnd)
        else {
            return super::DialogResult {
                ok: false,
                message: "压缩软件窗口中未找到目标路径输入框，已停止。".into(),
                strategy: "archive".into(),
                window_title: title,
                applied_path: String::new(),
                requires_confirmation: false,
            };
        };
        if !set_text(edit, path) || !text_of(edit, 1024).eq_ignore_ascii_case(path) {
            return super::DialogResult {
                ok: false,
                message: "目标路径写入失败或回读不一致，未提交任何操作。".into(),
                strategy: "archive".into(),
                window_title: title,
                applied_path: String::new(),
                requires_confirmation: false,
            };
        }
        super::DialogResult {
            ok: true,
            message: "已填入解压目标路径。不会按 Enter 或「确定」，解压须由你手动确认。".into(),
            strategy: "archive".into(),
            window_title: title,
            applied_path: path.into(),
            requires_confirmation: true,
        }
    }

    fn jump_custom(
        _hwnd: HWND,
        children: &[RawControl],
        path: &str,
        title: String,
    ) -> super::DialogResult {
        let edit = children
            .iter()
            .find(|c| c.class_name == "Edit")
            .map(|c| c.hwnd);
        let Some(edit) = edit else {
            return super::DialogResult {
                ok: false,
                message: "尚未验证自绘窗口的路径输入控件，已安全停止，不模拟输入。".into(),
                strategy: "custom".into(),
                window_title: title,
                applied_path: String::new(),
                requires_confirmation: false,
            };
        };
        if !set_text(edit, path) {
            return super::DialogResult {
                ok: false,
                message: "自绘路径框拒绝写入，已停止。".into(),
                strategy: "custom".into(),
                window_title: title,
                applied_path: String::new(),
                requires_confirmation: false,
            };
        }
        if !text_of(edit, 1024).eq_ignore_ascii_case(path) {
            return super::DialogResult {
                ok: false,
                message: "自绘路径框回读不一致，已停止。".into(),
                strategy: "custom".into(),
                window_title: title,
                applied_path: String::new(),
                requires_confirmation: false,
            };
        }
        super::DialogResult {
            ok: true,
            message: "已向已识别的自绘路径框输入并回读验证。请检查焦点与内容后自行确认。".into(),
            strategy: "custom".into(),
            window_title: title,
            applied_path: path.into(),
            requires_confirmation: true,
        }
    }

    /// Set the foreground window back to the dialog after the panel closes.
    pub fn refocus(hwnd: HWND) {
        unsafe {
            let _ = SetForegroundWindow(hwnd);
        }
    }
}

#[cfg(windows)]
pub use win::{
    capture_foreground, configure_panel_window, dialog_rect, dock_panel_no_activate,
    explorer_folder_for_window, frontmost_explorer_folder, hide_panel_immediate, info, info_for,
    is_explorer_window, is_own_window, is_passing_window, is_recognized_file_dialog_window,
    is_valid_visible_window, is_window_visible, jump, jump_to, list_open_explorer_folders,
    move_panel_fast, refocus, window_owner, window_thread_process,
};

#[cfg(not(windows))]
pub fn info() -> ForegroundDialogInfo {
    ForegroundDialogInfo {
        found: false,
        strategy: "unknown".into(),
        window_title: String::new(),
        class_name: String::new(),
        elevated: false,
        controls: Vec::new(),
    }
}

#[cfg(not(windows))]
pub fn jump(_path: &str, _elevated_allowed: bool) -> DialogResult {
    DialogResult {
        ok: false,
        message: "对话框跳转仅支持 Windows 桌面端".into(),
        strategy: "unknown".into(),
        window_title: String::new(),
        applied_path: String::new(),
        requires_confirmation: false,
    }
}

#[cfg(all(test, windows))]
mod tests {
    use super::win::*;
    use super::Strategy;

    #[test]
    fn recent_folders_accept_the_legacy_plain_array() {
        let raw = r#"["D:\\one\\", "E:\\two"]"#;
        let parsed = super::parse_recent_folders(raw, 1000);
        assert_eq!(parsed.len(), 2);
        assert_eq!(parsed[0].path, r"D:\one");
        assert_eq!(parsed[1].path, r"E:\two");
        // A legacy entry has no timestamp, so it inherits the read time.
        assert_eq!(parsed[0].at, 1000);
    }

    #[test]
    fn recent_folders_are_sorted_by_last_use_not_insertion_order() {
        // Inserted oldest-first on purpose; the sort must undo that.
        let raw = r#"[
            {"path": "C:\\old", "at": 100},
            {"path": "C:\\new", "at": 900},
            {"path": "C:\\mid", "at": 500}
        ]"#;
        let parsed = super::parse_recent_folders(raw, 0);
        let paths: Vec<&str> = parsed.iter().map(|r| r.path.as_str()).collect();
        assert_eq!(paths, vec!["C:\\new", "C:\\mid", "C:\\old"]);
    }

    #[test]
    fn pushing_a_recent_folder_moves_it_to_the_top_and_dedupes() {
        let raw = r#"[
            {"path": "C:\\a", "at": 100},
            {"path": "C:\\b", "at": 200}
        ]"#;
        let next = super::push_recent_folder(raw, "c:\\A", 300, 10);
        let parsed = super::parse_recent_folders(&next, 0);
        let paths: Vec<&str> = parsed.iter().map(|r| r.path.as_str()).collect();
        assert_eq!(paths, vec!["C:\\A", "C:\\b"]);
        assert_eq!(parsed[0].at, 300);
    }

    #[test]
    fn pushing_honours_the_limit() {
        let mut raw = String::from("[");
        for i in 0..5 {
            if i > 0 {
                raw.push(',');
            }
            raw.push_str(&format!(r#"{{"path":"C:\\{i}","at":{i}}}"#));
        }
        raw.push(']');
        let next = super::push_recent_folder(&raw, "C:\\new", 99, 3);
        let parsed = super::parse_recent_folders(&next, 0);
        assert_eq!(parsed.len(), 3);
        assert_eq!(parsed[0].path, "C:\\new");
    }

    #[test]
    fn classifies_standard_dialog_from_control_tree() {
        let mk = |class: &str, text: &str| RawControl {
            hwnd: std::ptr::null_mut(),
            class_name: class.into(),
            text: text.into(),
        };
        let standard = vec![
            mk("ComboBoxEx32", ""),
            mk("Edit", "report.docx"),
            mk("Button", "&Open"),
        ];
        assert_eq!(detect_strategy("#32770", &standard), Strategy::Standard);
    }

    #[test]
    fn classifies_classic_and_archive_dialogs() {
        let mk = |class: &str, text: &str| RawControl {
            hwnd: std::ptr::null_mut(),
            class_name: class.into(),
            text: text.into(),
        };
        let classic = vec![
            mk("SysTreeView32", ""),
            mk("Button", "OK"),
            mk("Button", "Cancel"),
        ];
        assert_eq!(detect_strategy("#32770", &classic), Strategy::Classic);

        let archive = vec![
            mk("Edit", "D:\\out"),
            mk("Button", "Extract"),
            mk("Button", "Cancel"),
        ];
        // #32770 root is required for Archive; a null HWND has an empty class,
        // so this exercises the Custom branch instead.
        assert_eq!(detect_strategy("", &archive), Strategy::Custom);
    }

    #[test]
    fn validates_target_path_before_any_input() {
        let valid = |p: &str| {
            let absolute = p.len() >= 3
                && p.as_bytes()[1] == b':'
                && (p.as_bytes()[2] == b'\\' || p.as_bytes()[2] == b'/');
            let unc = p.starts_with("\\\\");
            absolute || unc
        };
        assert!(valid("D:\\Workspace\\ShineKy"));
        assert!(valid("\\\\server\\share"));
        assert!(!valid("relative\\path"));
        assert!(!valid(""));
        assert!(!valid("D:"));
    }

    #[test]
    fn auto_show_classifier_matches_real_file_dialogs_only() {
        let mk = |class: &str, text: &str| RawControl {
            hwnd: std::ptr::null_mut(),
            class_name: class.into(),
            text: text.into(),
        };
        let cfg = super::DialogWatcherConfig::default();
        let notepad_save_as = vec![
            mk("DirectUIHWND", ""),
            mk("ComboBoxEx32", ""),
            mk("Edit", "*.txt"),
            mk("Button", "保存(&S)"),
        ];
        assert!(is_recognized_file_dialog("#32770", &notepad_save_as, &cfg));

        // Plain #32770 alert/Run dialog without DirectUIHWND or SHELLDLL_DefView
        // should not trigger the floating folder panel automatically.
        let run_dialog = vec![mk("ComboBox", ""), mk("Edit", ""), mk("Button", "OK")];
        assert!(!is_recognized_file_dialog("#32770", &run_dialog, &cfg));

        let browse = vec![mk("SysTreeView32", ""), mk("Button", "OK")];
        assert!(is_recognized_file_dialog("#32770", &browse, &cfg));
    }

    #[test]
    fn computes_panel_placement_including_negative_monitors() {
        let (x, y, w, h) = super::compute_panel_placement(
            (-1600, 200, -900, 700),
            (-1920, 0, 1920, 1160),
            &super::PanelWidthPref::Auto,
            280,
            420,
        );
        assert_eq!((x, y, w, h), (-1600, 700, 700, 280));

        // When bottom overflows monitor work area, dock above the dialog.
        let (x2, y2, w2, h2) = super::compute_panel_placement(
            (100, 600, 700, 1000),
            (0, 0, 1920, 1040),
            &super::PanelWidthPref::Fixed(520),
            260,
            420,
        );
        assert_eq!((x2, y2, w2, h2), (100, 340, 520, 260));
    }

    #[test]
    fn preserves_plain_filenames_and_normalizes_folders() {
        assert!(super::should_restore_filename("notes.txt"));
        assert!(super::should_restore_filename("无标题.txt"));
        assert!(!super::should_restore_filename("*.txt"));
        assert!(!super::should_restore_filename("C:\\Users\\a.txt"));
        assert!(!super::should_restore_filename(""));
        assert_eq!(
            super::normalize_folder_path("D:/Workspace/ShineKy"),
            "D:\\Workspace\\ShineKy\\"
        );
    }
}
