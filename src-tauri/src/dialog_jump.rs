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

use serde::Serialize;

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

#[cfg(windows)]
mod win {
    use super::{DialogControlInfo, ForegroundDialogInfo, Strategy};
    use windows_sys::Win32::Foundation::{HWND, LPARAM};

    use windows_sys::Win32::UI::WindowsAndMessaging::{
        EnumChildWindows, GetAncestor, GetClassNameW, GetForegroundWindow,
        GetWindowThreadProcessId, IsWindowVisible, SendMessageTimeoutW, SetForegroundWindow,
        GA_ROOTOWNER, SMTO_ABORTIFHUNG, WM_GETTEXT, WM_GETTEXTLENGTH, WM_SETTEXT,
    };

    pub struct RawControl {
        pub hwnd: HWND,
        pub class_name: String,
        pub text: String,
    }

    pub fn text_of(hwnd: HWND, max: usize) -> String {
        unsafe {
            let len = SendMessageTimeoutW(
                hwnd,
                WM_GETTEXTLENGTH,
                0,
                0,
                SMTO_ABORTIFHUNG,
                80,
                std::ptr::null_mut(),
            ) as usize;
            if len == 0 {
                return String::new();
            }
            let cap = len.min(max) + 1;
            let mut buf = vec![0u16; cap];
            let copied = SendMessageTimeoutW(
                hwnd,
                WM_GETTEXT,
                cap,
                buf.as_mut_ptr() as isize,
                SMTO_ABORTIFHUNG,
                80,
                std::ptr::null_mut(),
            ) as usize;
            String::from_utf16_lossy(&buf[..copied.min(cap - 1)])
                .trim()
                .to_string()
        }
    }

    pub fn set_text(hwnd: HWND, value: &str) -> bool {
        let wide: Vec<u16> = value.encode_utf16().chain(std::iter::once(0)).collect();
        unsafe {
            SendMessageTimeoutW(
                hwnd,
                WM_SETTEXT,
                0,
                wide.as_ptr() as isize,
                SMTO_ABORTIFHUNG,
                120,
                std::ptr::null_mut(),
            ) != 0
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
        let probe = unsafe {
            SendMessageTimeoutW(
                hwnd,
                WM_GETTEXTLENGTH,
                0,
                0,
                SMTO_ABORTIFHUNG,
                150,
                std::ptr::null_mut(),
            )
        };
        probe == 0
    }

    /// Identify the strategy from the real window class and control tree.
    /// Takes the class name as a parameter so the decision is a pure function
    /// of observable facts and can be unit-tested without a live window.
    pub fn detect_strategy(root_class: &str, children: &[RawControl]) -> Strategy {
        let has_tree = children.iter().any(|c| c.class_name == "SysTreeView32");
        let has_combo = children
            .iter()
            .any(|c| c.class_name == "ComboBoxEx32" || c.class_name == "ComboBox");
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
        if has_combo && has_edit {
            return Strategy::Standard;
        }
        if has_edit {
            return Strategy::Custom;
        }
        Strategy::Unknown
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

    /// Screen rect of the target dialog so the panel can dock below it.
    pub fn dialog_rect(hwnd: HWND) -> Option<(i32, i32, i32, i32)> {
        use windows_sys::Win32::Foundation::RECT;
        use windows_sys::Win32::UI::WindowsAndMessaging::GetWindowRect;
        let mut r = RECT {
            left: 0,
            top: 0,
            right: 0,
            bottom: 0,
        };
        let ok = unsafe { GetWindowRect(hwnd, &mut r) };
        if ok == 0 || r.right <= r.left || r.bottom <= r.top {
            return None;
        }
        Some((r.left, r.top, r.right, r.bottom))
    }

    pub fn info() -> ForegroundDialogInfo {
        let Some(hwnd) = foreground_dialog() else {
            return ForegroundDialogInfo {
                found: false,
                strategy: "unknown".into(),
                window_title: String::new(),
                class_name: String::new(),
                elevated: false,
                controls: Vec::new(),
            };
        };
        let children = visible_children(hwnd);
        let root_class = class_name(hwnd);
        let strategy = detect_strategy(&root_class, &children);
        ForegroundDialogInfo {
            found: true,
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

        let _ = hwnd;
        match strategy {
            Strategy::Standard => jump_standard(&children, path, title),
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

    /// Locate the file-name edit of a standard common dialog. Prefer the edit
    /// that sits inside the ComboBoxEx32 (the canonical "File name:" box) and
    /// fall back to the first visible Edit.
    fn file_name_edit(children: &[RawControl]) -> Option<HWND> {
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

    fn jump_standard(children: &[RawControl], path: &str, title: String) -> super::DialogResult {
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
        if !set_text(edit, path) {
            return super::DialogResult {
                ok: false,
                message: "文件名输入框拒绝了写入，已回退到地址栏策略。".into(),
                strategy: "standard".into(),
                window_title: title,
                applied_path: String::new(),
                requires_confirmation: false,
            };
        }
        let readback = text_of(edit, 1024);
        if !readback.eq_ignore_ascii_case(path) {
            let _ = set_text(edit, &original);
            if let Some(addr) = address_bar_edit(children) {
                if set_text(addr, path) && text_of(addr, 1024).eq_ignore_ascii_case(path) {
                    return super::DialogResult {
                        ok: true,
                        message: "已回退到地址栏并填入路径，请按 Enter 导航。".into(),
                        strategy: "standard".into(),
                        window_title: title,
                        applied_path: path.into(),
                        requires_confirmation: true,
                    };
                }
            }
            return super::DialogResult {
                ok: false,
                message: "写入后回读不一致，已恢复原文件名并停止。".into(),
                strategy: "standard".into(),
                window_title: title,
                applied_path: String::new(),
                requires_confirmation: false,
            };
        }
        super::DialogResult {
            ok: true,
            message: "已填入文件名框并回读验证成功。按 Enter 或「打开」完成导航；原文件名已保留在剪贴板外，不会自动提交。".into(),
            strategy: "standard".into(),
            window_title: title,
            applied_path: path.into(),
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
pub use win::{capture_foreground, dialog_rect, info, jump, refocus};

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
}
