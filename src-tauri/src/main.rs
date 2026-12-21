// ShineKy (闪启) - Windows Quick Launcher
// Copyright (C) 2026 Wendell Dai
// SPDX-License-Identifier: GPL-3.0-only

#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]
mod backup;
mod backup_commands;
mod dialog_jump;
mod everything;
mod extensions;
mod icon;
mod pockets;
mod preview;
mod secret;
mod shell_actions;
mod store;
mod store_commands;
mod updater;
mod webdav;
mod webdav_commands;
mod withicons;

struct TrayLabels {
    show: &'static str,
    settings: &'static str,
    quit: &'static str,
    tooltip: &'static str,
}

/// Tray labels depend on the effective UI language. "system" follows Windows,
/// and any unsupported locale falls back to English.
fn tray_labels(language: &str) -> TrayLabels {
    let effective = if language == "system" || language.is_empty() {
        let locale = sys_locale();
        TrayLabels {
            show: match locale.as_str() {
                l if l.starts_with("zh") => "打开闪启",
                l if l.starts_with("ja") => "ShineKy を開く",
                l if l.starts_with("ko") => "ShineKy 열기",
                l if l.starts_with("de") => "ShineKy öffnen",
                l if l.starts_with("es") => "Abrir ShineKy",
                l if l.starts_with("fr") => "Ouvrir ShineKy",
                _ => "Open ShineKy",
            },
            settings: match locale.as_str() {
                l if l.starts_with("zh") => "设置",
                l if l.starts_with("ja") => "設定",
                l if l.starts_with("ko") => "설정",
                l if l.starts_with("de") => "Einstellungen",
                l if l.starts_with("es") => "Configuración",
                l if l.starts_with("fr") => "Paramètres",
                _ => "Settings",
            },
            quit: match locale.as_str() {
                l if l.starts_with("zh") => "退出",
                l if l.starts_with("ja") => "終了",
                l if l.starts_with("ko") => "종료",
                l if l.starts_with("de") => "Beenden",
                l if l.starts_with("es") => "Salir",
                l if l.starts_with("fr") => "Quitter",
                _ => "Quit",
            },
            tooltip: "ShineKy",
        }
    } else {
        match language {
            "zh" => TrayLabels {
                show: "打开闪启",
                settings: "设置",
                quit: "退出",
                tooltip: "ShineKy 闪启",
            },
            "ja" => TrayLabels {
                show: "ShineKy を開く",
                settings: "設定",
                quit: "終了",
                tooltip: "ShineKy",
            },
            "ko" => TrayLabels {
                show: "ShineKy 열기",
                settings: "설정",
                quit: "종료",
                tooltip: "ShineKy",
            },
            "de" => TrayLabels {
                show: "ShineKy öffnen",
                settings: "Einstellungen",
                quit: "Beenden",
                tooltip: "ShineKy",
            },
            "es" => TrayLabels {
                show: "Abrir ShineKy",
                settings: "Configuración",
                quit: "Salir",
                tooltip: "ShineKy",
            },
            "fr" => TrayLabels {
                show: "Ouvrir ShineKy",
                settings: "Paramètres",
                quit: "Quitter",
                tooltip: "ShineKy",
            },
            _ => TrayLabels {
                show: "Open ShineKy",
                settings: "Settings",
                quit: "Quit",
                tooltip: "ShineKy",
            },
        }
    };
    effective
}

#[cfg(windows)]
fn sys_locale() -> String {
    use windows_sys::Win32::Globalization::GetUserDefaultLocaleName;
    let mut buf = [0u16; 85];
    let len = unsafe { GetUserDefaultLocaleName(buf.as_mut_ptr(), buf.len() as i32) };
    if len <= 1 {
        return String::new();
    }
    String::from_utf16_lossy(&buf[..(len as usize) - 1]).to_lowercase()
}

#[cfg(not(windows))]
fn sys_locale() -> String {
    std::env::var("LANG").unwrap_or_default().to_lowercase()
}

#[cfg(windows)]
fn rebuild_tray_menu(app: &tauri::AppHandle) {
    use tauri::menu::{Menu, MenuItem};
    let labels = tray_labels(
        &app.state::<store::Store>()
            .settings()
            .unwrap_or_default()
            .get("ui_language")
            .cloned()
            .unwrap_or_else(|| "system".into()),
    );
    let show = MenuItem::with_id(app, "show", labels.show, true, None::<&str>);
    let settings = MenuItem::with_id(app, "settings", labels.settings, true, None::<&str>);
    let quit = MenuItem::with_id(app, "quit", labels.quit, true, None::<&str>);
    if let (Ok(show), Ok(settings), Ok(quit)) = (show, settings, quit) {
        if let Ok(menu) = Menu::with_items(app, &[&show, &settings, &quit]) {
            if let Some(tray) = app.tray_by_id("main-tray") {
                let _ = tray.set_menu(Some(menu));
                let _ = tray.set_tooltip(Some(labels.tooltip));
            }
        }
    }
}
use std::sync::{
    atomic::{AtomicBool, AtomicUsize, Ordering},
    OnceLock,
};
use tauri::{Emitter, Manager};

#[cfg(windows)]
static SHORTCUT_APP: OnceLock<tauri::AppHandle> = OnceLock::new();
#[cfg(windows)]
static PRESSED_SHORTCUT_KEY: std::sync::atomic::AtomicU32 = std::sync::atomic::AtomicU32::new(0);
#[cfg(windows)]
static SHORTCUT_RECORDING: AtomicBool = AtomicBool::new(false);
#[cfg(windows)]
static QUICK_SEARCH_ACTIVE: AtomicBool = AtomicBool::new(false);
#[cfg(windows)]
static MAIN_AUTO_HIDE_ON_BLUR: AtomicBool = AtomicBool::new(false);
#[cfg(windows)]
static PREVIEW_CLOSE_ON_BLUR: AtomicBool = AtomicBool::new(true);
#[cfg(windows)]
static LAST_AUTO_PREVIEW_SIZE: std::sync::LazyLock<
    std::sync::Mutex<std::collections::HashMap<String, (u32, u32)>>,
> = std::sync::LazyLock::new(|| std::sync::Mutex::new(std::collections::HashMap::new()));
#[cfg(windows)]
static PREVIEW_PINNED: std::sync::LazyLock<std::sync::Mutex<std::collections::HashSet<String>>> =
    std::sync::LazyLock::new(|| std::sync::Mutex::new(std::collections::HashSet::new()));
#[cfg(windows)]
static PREVIEW_WINDOW_SEQ: AtomicUsize = AtomicUsize::new(0);
#[cfg(windows)]
static QUICK_SEARCH_SOURCE: AtomicUsize = AtomicUsize::new(0);
#[cfg(windows)]
static SHORTCUT_BINDINGS: OnceLock<std::sync::RwLock<ShortcutBindings>> = OnceLock::new();
#[cfg(windows)]
static CTRL_TAP_PENDING: AtomicBool = AtomicBool::new(false);
#[cfg(windows)]
static ALT_TAP_PENDING: AtomicBool = AtomicBool::new(false);
#[cfg(windows)]
static DIALOG_TARGET_HWND: std::sync::atomic::AtomicIsize = std::sync::atomic::AtomicIsize::new(0);
#[cfg(windows)]
static DIALOG_PANEL_HWND: std::sync::atomic::AtomicIsize = std::sync::atomic::AtomicIsize::new(0);
#[cfg(windows)]
static DIALOG_PANEL_ACTIVE: AtomicBool = AtomicBool::new(false);
#[cfg(windows)]
static DIALOG_PANEL_PREVIEW: AtomicBool = AtomicBool::new(false);
#[cfg(windows)]
static DIALOG_PANEL_MANUAL_FOR: std::sync::atomic::AtomicIsize =
    std::sync::atomic::AtomicIsize::new(0);
#[cfg(windows)]
static DIALOG_PANEL_DISMISSED_FOR: std::sync::atomic::AtomicIsize =
    std::sync::atomic::AtomicIsize::new(0);
#[cfg(windows)]
static DIALOG_WATCHER_CONFIG: OnceLock<std::sync::RwLock<dialog_jump::DialogWatcherConfig>> =
    OnceLock::new();
#[cfg(windows)]
static DIALOG_WATCHER_THREAD_ID: std::sync::atomic::AtomicU32 =
    std::sync::atomic::AtomicU32::new(0);
#[cfg(windows)]
static DIALOG_DRAGGING_HWND: std::sync::atomic::AtomicIsize =
    std::sync::atomic::AtomicIsize::new(0);
#[cfg(windows)]
static DIALOG_PANEL_SCALE_MILLI: std::sync::atomic::AtomicU32 =
    std::sync::atomic::AtomicU32::new(1000);
#[cfg(windows)]
static DIALOG_PANEL_LAST_W: std::sync::atomic::AtomicI32 = std::sync::atomic::AtomicI32::new(0);
#[cfg(windows)]
static DIALOG_PANEL_LAST_H: std::sync::atomic::AtomicI32 = std::sync::atomic::AtomicI32::new(0);
#[cfg(windows)]
const WM_DIALOG_WATCHER_CHECK: u32 = 0x8001;
#[cfg(windows)]
const WM_DIALOG_DRAG_START: u32 = 0x8002;
#[cfg(windows)]
const WM_DIALOG_DRAG_END: u32 = 0x8003;
#[cfg(windows)]
static LAST_CTRL_TAP_MS: std::sync::atomic::AtomicU64 = std::sync::atomic::AtomicU64::new(0);
#[cfg(windows)]
static LAST_ALT_TAP_MS: std::sync::atomic::AtomicU64 = std::sync::atomic::AtomicU64::new(0);
#[cfg(windows)]
static DOUBLE_TAP_KEY: std::sync::atomic::AtomicU32 = std::sync::atomic::AtomicU32::new(0);
#[cfg(windows)]
static DOUBLE_TAP_PENDING: AtomicBool = AtomicBool::new(false);
#[cfg(windows)]
static DOUBLE_TAP_LAST_MS: std::sync::atomic::AtomicU64 = std::sync::atomic::AtomicU64::new(0);
#[cfg(windows)]
#[cfg(windows)]
fn now_millis() -> u64 {
    std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .unwrap_or_default()
        .as_millis() as u64
}

/// Resolve a "Double <Key>" binding to the virtual-key code it watches.
/// Returns `None` when the binding is not a double-tap form, so any chord
/// (for example "Ctrl+P") is handled by `shortcut_matches` instead.
#[cfg(windows)]
fn double_tap_target(binding: &str) -> Option<u32> {
    let rest = binding.trim().strip_prefix("Double ")?.trim();
    if rest.is_empty() || rest.eq_ignore_ascii_case("ctrl") || rest.eq_ignore_ascii_case("alt") {
        // Modifier double-taps keep their own dedicated path.
        return None;
    }
    let code = match rest.to_ascii_uppercase().as_str() {
        "SPACE" => 0x20,
        "ENTER" => 0x0D,
        "TAB" => 0x09,
        "ESCAPE" => 0x1B,
        "ARROWUP" => 0x26,
        "ARROWDOWN" => 0x28,
        "ARROWLEFT" => 0x25,
        "ARROWRIGHT" => 0x27,
        value if value.len() == 1 && value.as_bytes()[0].is_ascii_alphanumeric() => {
            value.as_bytes()[0] as u32
        }
        value => value
            .strip_prefix('F')
            .and_then(|number| number.parse::<u32>().ok())
            .filter(|number| (1..=24).contains(number))
            .map(|number| 0x70 + number - 1)?,
    };
    Some(code)
}

#[cfg(windows)]
fn handle_double_modifier_tap(vk: u32, is_key_down: bool, is_key_up: bool) {
    const VK_LCONTROL: u32 = 0xA2;
    const VK_RCONTROL: u32 = 0xA3;
    const VK_CONTROL: u32 = 0x11;
    const VK_LMENU: u32 = 0xA4;
    const VK_RMENU: u32 = 0xA5;
    const VK_MENU: u32 = 0x12;
    const DOUBLE_TAP_WINDOW_MS: u64 = 500;

    let is_ctrl = matches!(vk, VK_LCONTROL | VK_RCONTROL | VK_CONTROL);
    let is_alt = matches!(vk, VK_LMENU | VK_RMENU | VK_MENU);

    // Which modifier the "show / hide main window" action listens for when
    // the user recorded a double tap (e.g. "Double Ctrl" or "Double Alt").
    let main_binding = SHORTCUT_BINDINGS
        .get()
        .and_then(|lock| lock.read().ok())
        .map(|b| b.main_window.clone())
        .unwrap_or_default();
    let wants_ctrl = main_binding.eq_ignore_ascii_case("double ctrl");
    let wants_alt = main_binding.eq_ignore_ascii_case("double alt");

    if is_key_down {
        if is_ctrl {
            if wants_ctrl {
                CTRL_TAP_PENDING.store(true, Ordering::Release);
            }
            ALT_TAP_PENDING.store(false, Ordering::Release);
        } else if is_alt {
            if wants_alt {
                ALT_TAP_PENDING.store(true, Ordering::Release);
            }
            CTRL_TAP_PENDING.store(false, Ordering::Release);
        } else {
            CTRL_TAP_PENDING.store(false, Ordering::Release);
            ALT_TAP_PENDING.store(false, Ordering::Release);
        }
    } else if is_key_up {
        if is_ctrl && wants_ctrl {
            if CTRL_TAP_PENDING.swap(false, Ordering::AcqRel) {
                let now = now_millis();
                let prev = LAST_CTRL_TAP_MS.swap(now, Ordering::AcqRel);
                if prev > 0 && now.saturating_sub(prev) <= DOUBLE_TAP_WINDOW_MS {
                    LAST_CTRL_TAP_MS.store(0, Ordering::Release);
                    if let Some(app) = SHORTCUT_APP.get() {
                        let handle = app.clone();
                        let _ = app.run_on_main_thread(move || {
                            let _ = toggle_between_main_and_quick(&handle);
                        });
                    }
                }
            }
        } else if is_alt && wants_alt {
            if ALT_TAP_PENDING.swap(false, Ordering::AcqRel) {
                let now = now_millis();
                let prev = LAST_ALT_TAP_MS.swap(now, Ordering::AcqRel);
                if prev > 0 && now.saturating_sub(prev) <= DOUBLE_TAP_WINDOW_MS {
                    LAST_ALT_TAP_MS.store(0, Ordering::Release);
                    if let Some(app) = SHORTCUT_APP.get() {
                        let handle = app.clone();
                        let _ = app.run_on_main_thread(move || {
                            let _ = toggle_between_main_and_quick(&handle);
                        });
                    }
                }
            }
        }
    }
}

#[cfg(windows)]
#[tauri::command]
fn set_shortcut_recording(recording: bool) {
    SHORTCUT_RECORDING.store(recording, Ordering::Release);
    if !recording {
        PRESSED_SHORTCUT_KEY.store(0, Ordering::Release);
    }
}

#[cfg(windows)]
#[tauri::command]
fn set_quick_search_active(active: bool) {
    QUICK_SEARCH_ACTIVE.store(active, Ordering::Release);
}

#[cfg(windows)]
#[tauri::command]
fn set_quick_search_source(source: usize) {
    if source < 4 {
        QUICK_SEARCH_SOURCE.store(source, Ordering::Release);
    }
}

#[cfg(windows)]
#[tauri::command]
fn update_shortcut_bindings(shortcuts: String) -> Result<(), String> {
    let bindings: ShortcutBindings =
        serde_json::from_str(&shortcuts).map_err(|error| format!("快捷键配置无效：{error}"))?;
    if let Some(current) = SHORTCUT_BINDINGS.get() {
        *current
            .write()
            .map_err(|_| "快捷键配置暂时不可用".to_string())? = bindings;
    }
    Ok(())
}

#[cfg(not(windows))]
#[tauri::command]
fn set_shortcut_recording(_recording: bool) {}
#[cfg(not(windows))]
#[tauri::command]
fn set_quick_search_active(_active: bool) {}
#[cfg(not(windows))]
#[tauri::command]
fn set_quick_search_source(_source: usize) {}
#[cfg(not(windows))]
#[tauri::command]
fn update_shortcut_bindings(_shortcuts: String) -> Result<(), String> {
    Ok(())
}

#[cfg(windows)]
const HOOK_HEARTBEAT_MS: u32 = 30_000;

#[cfg(windows)]
struct ShortcutHook {
    thread_id: u32,
    join: Option<std::thread::JoinHandle<()>>,
}

#[cfg(windows)]
fn install_keyboard_hook() -> Result<windows_sys::Win32::UI::WindowsAndMessaging::HHOOK, String> {
    use windows_sys::Win32::UI::WindowsAndMessaging::{SetWindowsHookExW, WH_KEYBOARD_LL};

    let hook =
        unsafe { SetWindowsHookExW(WH_KEYBOARD_LL, Some(keyboard_hook), std::ptr::null_mut(), 0) };
    if hook.is_null() {
        return Err(format!(
            "注册全局快捷键钩子失败：{}",
            std::io::Error::last_os_error()
        ));
    }
    Ok(hook)
}

/// Own the low-level keyboard hook on a dedicated message-loop thread.
///
/// Windows silently removes a low-level hook when its callback exceeds
/// [`LowLevelHooksTimeout`] ten times in a row, so the hook is rebuilt on a
/// 30-second timer while the thread stays alive.
#[cfg(windows)]
fn run_hook_thread(ready: std::sync::mpsc::Sender<Result<u32, String>>) {
    use windows_sys::Win32::System::Threading::GetCurrentThreadId;
    use windows_sys::Win32::UI::WindowsAndMessaging::{
        DispatchMessageW, GetMessageW, KillTimer, PeekMessageW, SetTimer, TranslateMessage, MSG,
        PM_NOREMOVE, WM_TIMER,
    };

    unsafe {
        let mut message = MSG::default();
        PeekMessageW(&mut message, std::ptr::null_mut(), 0, 0, PM_NOREMOVE);
    }
    let thread_id = unsafe { GetCurrentThreadId() };
    let mut hook = match install_keyboard_hook() {
        Ok(hook) => hook,
        Err(error) => {
            let _ = ready.send(Err(error));
            return;
        }
    };
    let timer = unsafe { SetTimer(std::ptr::null_mut(), 0, HOOK_HEARTBEAT_MS, None) };
    eprintln!("Global low-level keyboard hook registered");
    if ready.send(Ok(thread_id)).is_err() {
        unsafe {
            if !hook.is_null() {
                windows_sys::Win32::UI::WindowsAndMessaging::UnhookWindowsHookEx(hook);
            }
        }
        return;
    }
    loop {
        let mut message = MSG::default();
        let result = unsafe { GetMessageW(&mut message, std::ptr::null_mut(), 0, 0) };
        if result <= 0 {
            break;
        }
        if message.message == WM_TIMER {
            unsafe {
                if !hook.is_null() {
                    windows_sys::Win32::UI::WindowsAndMessaging::UnhookWindowsHookEx(hook);
                }
            }
            match install_keyboard_hook() {
                Ok(fresh) => {
                    hook = fresh;
                    #[cfg(debug_assertions)]
                    eprintln!("Global keyboard hook heartbeat ok");
                }
                Err(error) => {
                    eprintln!("Global keyboard hook heartbeat failed: {error}");
                    hook = std::ptr::null_mut();
                }
            }
            continue;
        }
        unsafe {
            TranslateMessage(&message);
            DispatchMessageW(&message);
        }
    }
    unsafe {
        if timer != 0 {
            KillTimer(std::ptr::null_mut(), timer);
        }
        if !hook.is_null() {
            windows_sys::Win32::UI::WindowsAndMessaging::UnhookWindowsHookEx(hook);
        }
    }
}

#[cfg(windows)]
impl ShortcutHook {
    fn install(app: &tauri::AppHandle) -> Result<Self, String> {
        SHORTCUT_APP
            .set(app.clone())
            .map_err(|_| "全局快捷键已经初始化".to_string())?;
        let (sender, receiver) = std::sync::mpsc::channel();
        let join = std::thread::Builder::new()
            .name("shineky-keyboard-hook".into())
            .spawn(move || run_hook_thread(sender))
            .map_err(|error| format!("无法启动全局快捷键线程：{error}"))?;
        match receiver.recv_timeout(std::time::Duration::from_secs(5)) {
            Ok(Ok(thread_id)) => Ok(Self {
                thread_id,
                join: Some(join),
            }),
            Ok(Err(error)) => {
                let _ = join.join();
                Err(error)
            }
            Err(_) => Err("全局快捷键钩子启动超时".into()),
        }
    }
}

#[cfg(windows)]
impl Drop for ShortcutHook {
    fn drop(&mut self) {
        let posted = unsafe {
            windows_sys::Win32::UI::WindowsAndMessaging::PostThreadMessageW(
                self.thread_id,
                windows_sys::Win32::UI::WindowsAndMessaging::WM_QUIT,
                0,
                0,
            )
        };
        if posted != 0 {
            if let Some(join) = self.join.take() {
                let _ = join.join();
            }
        }
    }
}

/// Track double-taps for the configured preview key. Returns `true` when the
/// second tap of a pair arrives inside the window, so the caller can act.
#[cfg(windows)]
fn handle_preview_double_tap(vk: u32) -> bool {
    const DOUBLE_TAP_WINDOW_MS: u64 = 400;
    let binding = SHORTCUT_BINDINGS
        .get()
        .and_then(|lock| lock.read().ok())
        .map(|b| b.preview.clone())
        .unwrap_or_default();
    let Some(target) = double_tap_target(&binding) else {
        return false;
    };
    if vk == target {
        if !DOUBLE_TAP_PENDING.swap(false, Ordering::AcqRel) {
            // First tap: arm and wait for the second one.
            DOUBLE_TAP_PENDING.store(true, Ordering::Release);
            DOUBLE_TAP_LAST_MS.store(now_millis(), Ordering::Release);
            DOUBLE_TAP_KEY.store(vk, Ordering::Release);
            return false;
        }
        let now = now_millis();
        let prev = DOUBLE_TAP_LAST_MS.swap(now, Ordering::AcqRel);
        if prev > 0 && now.saturating_sub(prev) <= DOUBLE_TAP_WINDOW_MS {
            DOUBLE_TAP_PENDING.store(false, Ordering::Release);
            DOUBLE_TAP_LAST_MS.store(0, Ordering::Release);
            return true;
        }
        DOUBLE_TAP_PENDING.store(true, Ordering::Release);
        DOUBLE_TAP_LAST_MS.store(now, Ordering::Release);
        return false;
    }
    if vk != target {
        // Any other key cancels the pending double-tap.
        if DOUBLE_TAP_PENDING.swap(false, Ordering::AcqRel) {
            DOUBLE_TAP_LAST_MS.store(0, Ordering::Release);
        }
    }
    false
}

/// True when the foreground window belongs to File Explorer or the desktop,
/// which are the only surfaces where "preview the selected item" makes sense.
#[cfg(windows)]
fn foreground_accepts_preview() -> bool {
    use windows_sys::Win32::UI::WindowsAndMessaging::{
        GetAncestor, GetClassNameW, GetForegroundWindow, GA_ROOT,
    };

    let foreground = unsafe { GetForegroundWindow() };
    if foreground.is_null() {
        return false;
    }
    let root = unsafe { GetAncestor(foreground, GA_ROOT) };
    let target = if root.is_null() { foreground } else { root };
    let mut class = [0u16; 64];
    let len = unsafe { GetClassNameW(target, class.as_mut_ptr(), class.len() as i32) } as usize;
    if len == 0 {
        return false;
    }
    let name = String::from_utf16_lossy(&class[..len]);
    matches!(
        name.as_str(),
        "CabinetWClass" | "ExploreWClass" | "ShellTabWindowClass" | "Progman" | "WorkerW"
    )
}

#[cfg(windows)]
unsafe extern "system" fn keyboard_hook(code: i32, message: usize, data: isize) -> isize {
    use windows_sys::Win32::UI::WindowsAndMessaging::{
        CallNextHookEx, HC_ACTION, KBDLLHOOKSTRUCT, WM_KEYDOWN, WM_KEYUP, WM_SYSKEYDOWN,
        WM_SYSKEYUP,
    };

    if code == HC_ACTION as i32 {
        if SHORTCUT_RECORDING.load(Ordering::Acquire) {
            return unsafe { CallNextHookEx(std::ptr::null_mut(), code, message, data) };
        }
        let key = unsafe { &*(data as *const KBDLLHOOKSTRUCT) };
        let is_key_down = message == WM_KEYDOWN as usize || message == WM_SYSKEYDOWN as usize;
        let key_up = message == WM_KEYUP as usize || message == WM_SYSKEYUP as usize;
        handle_double_modifier_tap(key.vkCode, is_key_down, key_up);
        // Preview double-tap: only arm on Explorer / desktop, swallow the
        // second tap so Explorer does not also act on it (Space toggles
        // selection there).
        let preview_binding = SHORTCUT_BINDINGS
            .get()
            .and_then(|lock| lock.read().ok())
            .map(|b| b.preview.clone())
            .unwrap_or_default();
        if double_tap_target(&preview_binding) == Some(key.vkCode) && is_key_down {
            let explorer_front = foreground_accepts_preview();
            if explorer_front {
                if handle_preview_double_tap(key.vkCode) {
                    if let Some(app) = SHORTCUT_APP.get() {
                        let handle = app.clone();
                        let _ = app.run_on_main_thread(move || {
                            dispatch_preview_request(handle);
                        });
                    }
                    return 1;
                }
                // Swallow the first tap too while in Explorer so the key
                // never reaches the shell's type-to-search box.
                return 1;
            }
        }
        let foreground = foreground_is_shineky();
        let has_modifier = [0x11, 0x12, 0x10, 0x5B, 0x5C]
            .iter()
            .any(|key| key_down(*key));
        if is_key_down {
            // Only intercept Esc when the folder panel itself holds focus;
            // pressing Esc inside Notepad's Save As dialog must dismiss the
            // dialog naturally.
            #[cfg(windows)]
            if key.vkCode == 0x1B
                && DIALOG_PANEL_ACTIVE.load(Ordering::Acquire)
                && foreground_is_dialog_panel()
            {
                if let Some(app) = SHORTCUT_APP.get() {
                    let handle = app.clone();
                    let _ = app.run_on_main_thread(move || {
                        let auto_show = dialog_watcher_config().auto_show;
                        let is_preview = DIALOG_PANEL_PREVIEW.swap(false, Ordering::AcqRel);
                        if is_preview || !auto_show {
                            hide_dialog_panel(&handle);
                        }
                        let hwnd = DIALOG_TARGET_HWND.load(Ordering::Acquire);
                        if hwnd != 0 {
                            dialog_jump::refocus(hwnd as windows_sys::Win32::Foundation::HWND);
                        }
                    });
                }
                return 1;
            }
            if let Some(shortcut) = matched_shortcut(key.vkCode) {
                if has_modifier || foreground {
                    let prev = PRESSED_SHORTCUT_KEY.swap(key.vkCode, Ordering::AcqRel);
                    if prev != key.vkCode {
                        if let Some(app) = SHORTCUT_APP.get() {
                            let handle = app.clone();
                            let _ = app.run_on_main_thread(move || {
                                let event_name = shortcut.event();
                                let handled = match shortcut {
                                    GlobalShortcut::QuickSearch => toggle_quick_search(&handle),
                                    GlobalShortcut::MainWindow => {
                                        toggle_between_main_and_quick(&handle)
                                    }
                                    GlobalShortcut::Source(index) => {
                                        toggle_quick_source(&handle, index)
                                    }
                                    GlobalShortcut::DialogJump => open_dialog_panel(&handle, true),
                                    GlobalShortcut::DialogPanel => {
                                        open_dialog_panel(&handle, false)
                                    }
                                    GlobalShortcut::Preview => {
                                        dispatch_preview_request(handle.clone());
                                        Ok(())
                                    }
                                    _ => Ok(()),
                                };
                                if let Err(error) = handled.and_then(|_| {
                                    handle
                                        .emit("global-shortcut-pressed", event_name)
                                        .map_err(|e| e.into())
                                }) {
                                    eprintln!("Global shortcut dispatch failed: {error}");
                                }
                            });
                        }
                    }
                    return 1;
                }
            }
        }
        if key_up {
            let tracked = PRESSED_SHORTCUT_KEY.load(Ordering::Acquire);
            if tracked != 0 && (tracked == key.vkCode || !has_modifier) {
                PRESSED_SHORTCUT_KEY.store(0, Ordering::Release);
                if tracked == key.vkCode && (has_modifier || foreground) {
                    return 1;
                }
            }
        }
    }

    unsafe { CallNextHookEx(std::ptr::null_mut(), code, message, data) }
}

#[cfg(windows)]
fn monitor_work_area(x: i32, y: i32) -> (i32, i32, i32, i32) {
    use windows_sys::Win32::Foundation::POINT;
    use windows_sys::Win32::Graphics::Gdi::{
        GetMonitorInfoW, MonitorFromPoint, MONITORINFO, MONITOR_DEFAULTTONEAREST,
    };
    let pt = POINT { x, y };
    let monitor = unsafe { MonitorFromPoint(pt, MONITOR_DEFAULTTONEAREST) };
    if monitor.is_null() {
        return (0, 0, 1920, 1080);
    }
    let mut info: MONITORINFO = unsafe { std::mem::zeroed() };
    info.cbSize = std::mem::size_of::<MONITORINFO>() as u32;
    let ok = unsafe { GetMonitorInfoW(monitor, &mut info) };
    if ok == 0 {
        return (0, 0, 1920, 1080);
    }
    let r = info.rcWork;
    (r.left, r.top, r.right - r.left, r.bottom - r.top)
}

#[cfg(windows)]
fn dialog_watcher_config() -> dialog_jump::DialogWatcherConfig {
    DIALOG_WATCHER_CONFIG
        .get()
        .and_then(|lock| lock.read().ok().map(|g| g.clone()))
        .unwrap_or_default()
}

#[cfg(windows)]
fn update_dialog_watcher_config(raw: &str) {
    let cfg = dialog_jump::DialogWatcherConfig::from_settings_json(raw);
    if let Some(lock) = DIALOG_WATCHER_CONFIG.get() {
        if let Ok(mut guard) = lock.write() {
            *guard = cfg;
        }
    } else {
        let _ = DIALOG_WATCHER_CONFIG.set(std::sync::RwLock::new(cfg));
    }
}

#[cfg(windows)]
fn foreground_is_dialog_panel() -> bool {
    use windows_sys::Win32::UI::WindowsAndMessaging::GetForegroundWindow;
    let panel = DIALOG_PANEL_HWND.load(Ordering::Acquire);
    if panel == 0 {
        return false;
    }
    let fg = unsafe { GetForegroundWindow() } as isize;
    fg != 0 && fg == panel
}

#[cfg(windows)]
fn hide_dialog_panel(app: &tauri::AppHandle) {
    DIALOG_PANEL_ACTIVE.store(false, Ordering::Release);
    DIALOG_PANEL_PREVIEW.store(false, Ordering::Release);
    DIALOG_PANEL_MANUAL_FOR.store(0, Ordering::Release);
    let panel_raw = DIALOG_PANEL_HWND.load(Ordering::Acquire);
    if panel_raw != 0 {
        dialog_jump::hide_panel_immediate(panel_raw as windows_sys::Win32::Foundation::HWND);
    }
    if let Some(window) = app.get_webview_window("dialog_panel") {
        let _ = window.hide();
        let _ = window.emit("dialog-panel-dismiss", ());
    }
}

#[cfg(windows)]
fn compute_panel_rect_for_dialog(
    target_hwnd: windows_sys::Win32::Foundation::HWND,
    scale: f64,
) -> Option<(i32, i32, i32, i32)> {
    let cfg = dialog_watcher_config();
    let logical_height = (128 + cfg.panel_rows.clamp(3, 10) * 32) as f64;
    let panel_height = (logical_height * scale).round() as i32;
    let min_width = (420.0 * scale).round() as i32;
    let width_pref = match cfg.panel_width {
        dialog_jump::PanelWidthPref::Auto => dialog_jump::PanelWidthPref::Auto,
        dialog_jump::PanelWidthPref::Fixed(px) => {
            dialog_jump::PanelWidthPref::Fixed(((px as f64) * scale).round() as i32)
        }
    };
    let (l, t, r, b) = dialog_jump::dialog_rect(target_hwnd)?;
    let work = monitor_work_area((l + r) / 2, (t + b) / 2);
    Some(dialog_jump::compute_panel_placement(
        (l, t, r, b),
        work,
        &width_pref,
        panel_height,
        min_width,
    ))
}

#[cfg(windows)]
fn dock_dialog_panel_for(
    app: &tauri::AppHandle,
    target_hwnd: windows_sys::Win32::Foundation::HWND,
    activate: bool,
    jump_mode: bool,
    notify_frontend: bool,
) -> Result<(), Box<dyn std::error::Error>> {
    use windows_sys::Win32::Foundation::HWND;
    use windows_sys::Win32::System::Threading::{AttachThreadInput, GetCurrentThreadId};
    use windows_sys::Win32::UI::Input::KeyboardAndMouse::GetAsyncKeyState;
    use windows_sys::Win32::UI::WindowsAndMessaging::{
        GetForegroundWindow, GetWindowThreadProcessId, SetForegroundWindow,
    };

    let Some(window) = app.get_webview_window("dialog_panel") else {
        return Ok(());
    };
    let Ok(raw_hwnd) = window.hwnd() else {
        return Ok(());
    };
    let panel_hwnd = raw_hwnd.0 as HWND;
    DIALOG_PANEL_HWND.store(panel_hwnd as isize, Ordering::Release);

    // Guard against stale main-thread tasks: if auto-docking (!activate) and
    // the user has already switched away from the dialog, do NOT show the panel.
    if !activate {
        let current_fg = dialog_jump::capture_foreground();
        if current_fg != target_hwnd && current_fg != panel_hwnd {
            dialog_jump::hide_panel_immediate(panel_hwnd);
            DIALOG_PANEL_ACTIVE.store(false, Ordering::Release);
            return Ok(());
        }
    }
    DIALOG_TARGET_HWND.store(target_hwnd as isize, Ordering::Release);

    // Capture target dialog info BEFORE focusing/activating our panel window.
    let info = if notify_frontend {
        Some(dialog_jump::info_for(target_hwnd))
    } else {
        None
    };

    let scale = window.scale_factor().unwrap_or(1.0);
    DIALOG_PANEL_SCALE_MILLI.store((scale * 1000.0).round() as u32, Ordering::Release);

    if let Some((x, y, w, h)) = compute_panel_rect_for_dialog(target_hwnd, scale) {
        DIALOG_PANEL_LAST_W.store(w, Ordering::Release);
        DIALOG_PANEL_LAST_H.store(h, Ordering::Release);
        dialog_jump::dock_panel_no_activate(panel_hwnd, x, y, w, h);
    } else {
        dialog_jump::configure_panel_window(panel_hwnd);
        let _ = window.show();
    }

    if activate {
        unsafe {
            let fg = GetForegroundWindow();
            if !fg.is_null() && fg != panel_hwnd {
                let fg_thread = GetWindowThreadProcessId(fg, std::ptr::null_mut());
                let cur_thread = GetCurrentThreadId();
                if fg_thread != 0 && fg_thread != cur_thread {
                    let _ = GetAsyncKeyState(0x10);
                    if AttachThreadInput(cur_thread, fg_thread, 1) != 0 {
                        let _ = SetForegroundWindow(panel_hwnd);
                        let _ = AttachThreadInput(cur_thread, fg_thread, 0);
                    }
                }
            } else {
                let _ = SetForegroundWindow(panel_hwnd);
            }
        }
        let _ = window.set_focus();
    }

    DIALOG_PANEL_ACTIVE.store(true, Ordering::Release);
    if let Some(info) = info {
        let payload = serde_json::json!({
            "jumpMode": jump_mode,
            "autoShown": !activate,
            "info": info,
        });
        let _ = window.emit("dialog-panel-open", payload);
    }
    Ok(())
}

#[cfg(windows)]
fn open_dialog_panel(
    app: &tauri::AppHandle,
    jump_mode: bool,
) -> Result<(), Box<dyn std::error::Error>> {
    use windows_sys::Win32::Foundation::HWND;
    let cfg = dialog_watcher_config();
    if !cfg.enabled {
        return Ok(());
    }
    DIALOG_PANEL_PREVIEW.store(false, Ordering::Release);
    let panel_hwnd = DIALOG_PANEL_HWND.load(Ordering::Acquire);
    let fg = dialog_jump::capture_foreground();

    // Pressing the hotkey again while the panel itself already has focus closes
    // or unfocuses it back to the target dialog.
    if panel_hwnd != 0 && fg as isize == panel_hwnd {
        let auto_show = dialog_watcher_config().auto_show;
        if !auto_show {
            hide_dialog_panel(app);
        }
        let target = DIALOG_TARGET_HWND.load(Ordering::Acquire);
        if target != 0 {
            dialog_jump::refocus(target as HWND);
        }
        return Ok(());
    }

    let target = if !fg.is_null() && !dialog_jump::is_own_window(fg) {
        fg
    } else {
        DIALOG_TARGET_HWND.load(Ordering::Acquire) as HWND
    };
    if target.is_null() {
        let _ = app.emit("dialog-jump-status", "未检测到前台窗口");
        return Ok(());
    }
    // Ctrl+G (jump_mode): jump immediately to the frontmost open Explorer
    // folder (or configured defaultDir) just like ALTRun's QuickSwitch.
    if jump_mode && dialog_jump::is_recognized_file_dialog_window(target, &cfg) {
        let quick_target = dialog_jump::frontmost_explorer_folder().or_else(|| {
            if !cfg.default_dir.is_empty() && std::path::Path::new(&cfg.default_dir).is_dir() {
                Some(cfg.default_dir.clone())
            } else {
                None
            }
        });
        if let Some(folder) = quick_target {
            let res = dialog_jump::jump_to(target, &folder, cfg.elevated_helper);
            let _ = app.emit_to("dialog_panel", "dialog-jump-status", res.message);
            if res.ok {
                record_recent_folder(&folder);
                return Ok(());
            }
        }
    }
    DIALOG_PANEL_DISMISSED_FOR.store(0, Ordering::Release);
    DIALOG_PANEL_MANUAL_FOR.store(target as isize, Ordering::Release);
    dock_dialog_panel_for(app, target, true, jump_mode, true)
}

#[cfg(windows)]
unsafe extern "system" fn dialog_win_event_proc(
    _hook: windows_sys::Win32::UI::Accessibility::HWINEVENTHOOK,
    event: u32,
    hwnd: windows_sys::Win32::Foundation::HWND,
    id_object: i32,
    id_child: i32,
    _thread: u32,
    _time: u32,
) {
    use windows_sys::Win32::Foundation::HWND;
    use windows_sys::Win32::UI::WindowsAndMessaging::PostThreadMessageW;
    if id_object != 0 || id_child != 0 {
        return;
    }
    // Live drag/resize tracking (EVENT_OBJECT_LOCATIONCHANGE = 0x800B):
    // move the panel directly with zero timer/main-thread latency!
    if event == 0x800B {
        let target = DIALOG_TARGET_HWND.load(Ordering::Acquire);
        let panel_raw = DIALOG_PANEL_HWND.load(Ordering::Acquire);
        if target != 0
            && panel_raw != 0
            && hwnd as isize == target
            && DIALOG_PANEL_ACTIVE.load(Ordering::Acquire)
        {
            let scale = (DIALOG_PANEL_SCALE_MILLI.load(Ordering::Acquire) as f64 / 1000.0).max(0.5);
            if let Some((x, y, w, h)) = compute_panel_rect_for_dialog(hwnd, scale) {
                let prev_w = DIALOG_PANEL_LAST_W.swap(w, Ordering::AcqRel);
                let prev_h = DIALOG_PANEL_LAST_H.swap(h, Ordering::AcqRel);
                dialog_jump::move_panel_fast(
                    panel_raw as HWND,
                    x,
                    y,
                    w,
                    h,
                    w != prev_w || h != prev_h,
                );
            }
        }
        return;
    }
    let tid = DIALOG_WATCHER_THREAD_ID.load(Ordering::Acquire);
    if tid == 0 {
        return;
    }
    if event == 0x000A {
        if hwnd as isize == DIALOG_TARGET_HWND.load(Ordering::Acquire) && !hwnd.is_null() {
            let _ = PostThreadMessageW(tid, WM_DIALOG_DRAG_START, hwnd as usize, 0);
        }
        return;
    }
    if event == 0x000B {
        if hwnd as isize == DIALOG_DRAGGING_HWND.load(Ordering::Acquire) {
            let _ = PostThreadMessageW(tid, WM_DIALOG_DRAG_END, hwnd as usize, 0);
        }
        return;
    }
    let _ = PostThreadMessageW(tid, WM_DIALOG_WATCHER_CHECK, 0, 0);
}

#[cfg(windows)]
fn start_dialog_watcher(app: tauri::AppHandle) {
    use windows_sys::Win32::Foundation::HWND;
    use windows_sys::Win32::System::Threading::GetCurrentThreadId;
    use windows_sys::Win32::UI::Accessibility::{SetWinEventHook, UnhookWinEvent};
    use windows_sys::Win32::UI::WindowsAndMessaging::{
        DispatchMessageW, GetForegroundWindow, GetMessageW, KillTimer, SetTimer, TranslateMessage,
        MSG,
    };

    if let Some(panel) = app.get_webview_window("dialog_panel") {
        if let Ok(h) = panel.hwnd() {
            DIALOG_PANEL_HWND.store(h.0 as isize, Ordering::Release);
            dialog_jump::configure_panel_window(h.0 as HWND);
        }
    }

    std::thread::spawn(move || {
        let tid = unsafe { GetCurrentThreadId() };
        DIALOG_WATCHER_THREAD_ID.store(tid, Ordering::Release);

        // Watch foreground changes and move/size events (ALTRun QuickSwitch model),
        // paired with a lightweight 200ms timer so dialogs that open or move
        // without firing an event (e.g. Win+Arrows snap) are always tracked.
        let fg_hook = unsafe {
            SetWinEventHook(
                0x0003,
                0x0003,
                std::ptr::null_mut(),
                Some(dialog_win_event_proc),
                0,
                0,
                0,
            )
        };
        let move_hook = unsafe {
            SetWinEventHook(
                0x000A,
                0x000B,
                std::ptr::null_mut(),
                Some(dialog_win_event_proc),
                0,
                0,
                0,
            )
        };
        let timer_id = unsafe { SetTimer(std::ptr::null_mut(), 0, 200, None) };
        let mut drag_hook: windows_sys::Win32::UI::Accessibility::HWINEVENTHOOK =
            std::ptr::null_mut();

        let mut docked_hwnd: isize = 0;
        let mut docked_rect: Option<(i32, i32, i32, i32)> = None;
        let mut prev_fg: isize = 0;
        let mut prev_fg_at = std::time::Instant::now();
        let mut from_explorer_hwnd: isize = 0;
        let mut seen_dialogs: std::collections::HashSet<isize> = std::collections::HashSet::new();

        let mut msg: MSG = unsafe { std::mem::zeroed() };
        while unsafe { GetMessageW(&mut msg, std::ptr::null_mut(), 0, 0) } > 0 {
            unsafe {
                TranslateMessage(&msg);
                DispatchMessageW(&msg);
            }
            if msg.message == WM_DIALOG_DRAG_START {
                let target = msg.wParam as isize;
                if !drag_hook.is_null() {
                    unsafe { UnhookWinEvent(drag_hook) };
                    drag_hook = std::ptr::null_mut();
                }
                DIALOG_DRAGGING_HWND.store(target, Ordering::Release);
                if let Some((pid, dlg_tid)) = dialog_jump::window_thread_process(target as HWND) {
                    drag_hook = unsafe {
                        SetWinEventHook(
                            0x800B,
                            0x800B,
                            std::ptr::null_mut(),
                            Some(dialog_win_event_proc),
                            pid,
                            dlg_tid,
                            0,
                        )
                    };
                }
                continue;
            }
            if msg.message == WM_DIALOG_DRAG_END {
                if !drag_hook.is_null() {
                    unsafe { UnhookWinEvent(drag_hook) };
                    drag_hook = std::ptr::null_mut();
                }
                DIALOG_DRAGGING_HWND.store(0, Ordering::Release);
                // Fall through to do one final exact placement check.
            } else if msg.message != WM_DIALOG_WATCHER_CHECK && msg.message != 0x0113 {
                continue;
            }
            let cfg = dialog_watcher_config();
            let fg = unsafe { GetForegroundWindow() };
            let panel_hwnd = DIALOG_PANEL_HWND.load(Ordering::Acquire);

            if DIALOG_PANEL_PREVIEW.load(Ordering::Acquire) {
                if !DIALOG_PANEL_ACTIVE.load(Ordering::Acquire) {
                    DIALOG_PANEL_PREVIEW.store(false, Ordering::Release);
                }
                continue;
            }

            if panel_hwnd != 0 && fg as isize == panel_hwnd {
                let target = DIALOG_TARGET_HWND.load(Ordering::Acquire) as HWND;
                if !target.is_null() && !dialog_jump::is_valid_visible_window(target) {
                    docked_hwnd = 0;
                    docked_rect = None;
                    let handle = app.clone();
                    let _ = app.run_on_main_thread(move || hide_dialog_panel(&handle));
                }
                continue;
            }

            // Track foreground transitions (with ALTRun's 500ms owner pass-through
            // so clicking Notepad's taskbar icon while Save As is open still
            // remembers that the user came from File Explorer).
            if !fg.is_null()
                && !dialog_jump::is_passing_window(fg)
                && !dialog_jump::is_own_window(fg)
                && fg as isize != prev_fg
            {
                let owner = dialog_jump::window_owner(fg) as isize;
                let owner_pass = owner != 0
                    && owner == prev_fg
                    && prev_fg_at.elapsed() < std::time::Duration::from_millis(500);
                if !owner_pass {
                    from_explorer_hwnd =
                        if prev_fg != 0 && dialog_jump::is_explorer_window(prev_fg as HWND) {
                            prev_fg
                        } else {
                            0
                        };
                }
                prev_fg = fg as isize;
                prev_fg_at = std::time::Instant::now();
            }

            let is_recognized_dialog =
                cfg.enabled && dialog_jump::is_recognized_file_dialog_window(fg, &cfg);

            if is_recognized_dialog {
                let auto_jump_folder = if cfg.auto_jump_to_current && from_explorer_hwnd != 0 {
                    let src = from_explorer_hwnd;
                    from_explorer_hwnd = 0;
                    dialog_jump::explorer_folder_for_window(src as HWND)
                        .or_else(dialog_jump::frontmost_explorer_folder)
                } else if cfg.auto_jump_on_open && seen_dialogs.insert(fg as isize) {
                    if seen_dialogs.len() > 32 {
                        seen_dialogs.retain(|&h| dialog_jump::is_valid_visible_window(h as HWND));
                    }
                    dialog_jump::frontmost_explorer_folder().or_else(|| {
                        if !cfg.default_dir.is_empty()
                            && std::path::Path::new(&cfg.default_dir).is_dir()
                        {
                            Some(cfg.default_dir.clone())
                        } else {
                            None
                        }
                    })
                } else {
                    None
                };

                if let Some(folder) = auto_jump_folder {
                    let res = dialog_jump::jump_to(fg, &folder, cfg.elevated_helper);
                    let _ = app.emit_to("dialog_panel", "dialog-jump-status", res.message);
                    if res.ok {
                        record_recent_folder(&folder);
                    }
                }
            }

            let manual_for = DIALOG_PANEL_MANUAL_FOR.load(Ordering::Acquire);
            let dismissed_for = DIALOG_PANEL_DISMISSED_FOR.load(Ordering::Acquire);
            if dismissed_for != 0 && fg as isize != dismissed_for {
                DIALOG_PANEL_DISMISSED_FOR.store(0, Ordering::Release);
            }
            let is_manual_dialog = !fg.is_null()
                && manual_for != 0
                && fg as isize == manual_for
                && dialog_jump::is_valid_visible_window(fg);
            let is_auto_dialog =
                is_recognized_dialog && cfg.auto_show && fg as isize != dismissed_for;

            if is_auto_dialog || is_manual_dialog {
                let rect = dialog_jump::dialog_rect(fg);
                let is_new_dialog = docked_hwnd != fg as isize
                    || !DIALOG_PANEL_ACTIVE.load(Ordering::Acquire)
                    || (panel_hwnd != 0 && !dialog_jump::is_window_visible(panel_hwnd as HWND));
                if is_new_dialog || docked_rect != rect {
                    docked_hwnd = fg as isize;
                    docked_rect = rect;
                    if !is_new_dialog && panel_hwnd != 0 {
                        let scale = (DIALOG_PANEL_SCALE_MILLI.load(Ordering::Acquire) as f64
                            / 1000.0)
                            .max(0.5);
                        if let Some((x, y, w, h)) = compute_panel_rect_for_dialog(fg, scale) {
                            let prev_w = DIALOG_PANEL_LAST_W.swap(w, Ordering::AcqRel);
                            let prev_h = DIALOG_PANEL_LAST_H.swap(h, Ordering::AcqRel);
                            dialog_jump::move_panel_fast(
                                panel_hwnd as HWND,
                                x,
                                y,
                                w,
                                h,
                                w != prev_w || h != prev_h,
                            );
                        }
                    } else {
                        let handle = app.clone();
                        let target_raw = fg as isize;
                        let _ = app.run_on_main_thread(move || {
                            let _ = dock_dialog_panel_for(
                                &handle,
                                target_raw as HWND,
                                false,
                                false,
                                true,
                            );
                        });
                    }
                }
            } else if DIALOG_PANEL_ACTIVE.load(Ordering::Acquire)
                || (panel_hwnd != 0 && dialog_jump::is_window_visible(panel_hwnd as HWND))
            {
                if !drag_hook.is_null() {
                    unsafe { UnhookWinEvent(drag_hook) };
                    drag_hook = std::ptr::null_mut();
                }
                DIALOG_DRAGGING_HWND.store(0, Ordering::Release);
                docked_hwnd = 0;
                docked_rect = None;
                // Hide immediately at the Win32 level so the topmost panel
                // disappears the instant the user switches to another window.
                if panel_hwnd != 0 {
                    dialog_jump::hide_panel_immediate(panel_hwnd as HWND);
                }
                DIALOG_PANEL_ACTIVE.store(false, Ordering::Release);
                DIALOG_PANEL_MANUAL_FOR.store(0, Ordering::Release);
                let handle = app.clone();
                let _ = app.run_on_main_thread(move || hide_dialog_panel(&handle));
            } else {
                docked_hwnd = 0;
                docked_rect = None;
            }
        }

        unsafe {
            if !drag_hook.is_null() {
                UnhookWinEvent(drag_hook);
            }
            if timer_id != 0 {
                KillTimer(std::ptr::null_mut(), timer_id);
            }
            if !fg_hook.is_null() {
                UnhookWinEvent(fg_hook);
            }
            if !move_hook.is_null() {
                UnhookWinEvent(move_hook);
            }
        }
    });
}

#[cfg(windows)]
fn toggle_quick_search(app: &tauri::AppHandle) -> Result<(), Box<dyn std::error::Error>> {
    if let Some(window) = app.get_webview_window("quick_search") {
        let visible = window.is_visible()?;
        if visible {
            window.hide()?;
            QUICK_SEARCH_ACTIVE.store(false, Ordering::Release);
            let _ = window.emit("quick-search-dismiss", ());
        } else {
            if let Some(main) = app.get_webview_window("main") {
                main.hide()?;
            }
            window.center()?;
            window.show()?;
            window.set_focus()?;
            QUICK_SEARCH_ACTIVE.store(true, Ordering::Release);
        }
    }
    Ok(())
}

#[cfg(windows)]
fn toggle_quick_source(
    app: &tauri::AppHandle,
    index: usize,
) -> Result<(), Box<dyn std::error::Error>> {
    if let Some(window) = app.get_webview_window("quick_search") {
        let visible = window.is_visible()?;
        if visible && QUICK_SEARCH_SOURCE.load(Ordering::Acquire) == index {
            window.hide()?;
            QUICK_SEARCH_ACTIVE.store(false, Ordering::Release);
            let _ = window.emit("quick-search-dismiss", ());
            return Ok(());
        }
        if let Some(main) = app.get_webview_window("main") {
            main.hide()?;
        }
        QUICK_SEARCH_SOURCE.store(index, Ordering::Release);
        QUICK_SEARCH_ACTIVE.store(true, Ordering::Release);
        let _ = window.emit("quick-search-source", index);
        if !visible {
            window.center()?;
            window.show()?;
        }
        window.set_focus()?;
    }
    Ok(())
}

#[cfg(windows)]
fn toggle_between_main_and_quick(app: &tauri::AppHandle) -> Result<(), Box<dyn std::error::Error>> {
    if let Some(window) = app.get_webview_window("quick_search") {
        if window.is_visible()? {
            window.hide()?;
            let _ = window.emit("quick-search-dismiss", ());
            if let Some(main) = app.get_webview_window("main") {
                main.unminimize()?;
                main.show()?;
                force_foreground(&main);
            }
            QUICK_SEARCH_ACTIVE.store(false, Ordering::Release);
            return Ok(());
        }
    }
    if let Some(main) = app.get_webview_window("main") {
        let visible = main.is_visible()?;
        let minimized = main.is_minimized().unwrap_or(false);
        let foreground = window_is_foreground(&main);
        if !visible || minimized {
            // Hidden (or minimized): show and bring to the front.
            main.unminimize()?;
            main.show()?;
            force_foreground(&main);
        } else if !foreground {
            // Visible but behind another window: just bring it forward.
            force_foreground(&main);
        } else {
            // Visible and already in front: hide.
            main.hide()?;
        }
    }
    Ok(())
}

#[cfg(windows)]
fn window_is_foreground(window: &tauri::WebviewWindow) -> bool {
    use windows_sys::Win32::UI::WindowsAndMessaging::GetForegroundWindow;

    let Ok(hwnd) = window.hwnd() else {
        return false;
    };
    unsafe { GetForegroundWindow() == hwnd.0 as _ }
}
#[cfg(not(windows))]
fn window_is_foreground(_window: &tauri::WebviewWindow) -> bool {
    true
}

#[cfg(windows)]
fn foreground_is_shineky() -> bool {
    use windows_sys::Win32::UI::WindowsAndMessaging::{
        GetForegroundWindow, GetWindowThreadProcessId,
    };

    let window = unsafe { GetForegroundWindow() };
    if window.is_null() {
        return false;
    }
    let mut process_id = 0u32;
    unsafe { GetWindowThreadProcessId(window, &mut process_id) };
    process_id == std::process::id()
}

#[cfg(windows)]
#[derive(Clone, Copy)]
enum GlobalShortcut {
    MainWindow,
    QuickSearch,
    Source(usize),
    SourceNext,
    SourcePrevious,
    ExpandResults,
    CloseQuick,
    OpenSelected,
    MoveSelectionUp,
    MoveSelectionDown,
    DialogJump,
    DialogPanel,
    Preview,
}

#[cfg(windows)]
impl GlobalShortcut {
    fn event(self) -> String {
        match self {
            Self::MainWindow => "main-window".into(),
            Self::QuickSearch => "quick-search".into(),
            Self::Source(index) => format!("source-{index}"),
            Self::SourceNext => "source-next".into(),
            Self::SourcePrevious => "source-previous".into(),
            Self::ExpandResults => "expand-results".into(),
            Self::CloseQuick => "close-quick-search".into(),
            Self::OpenSelected => "open-selected".into(),
            Self::MoveSelectionUp => "move-selection-up".into(),
            Self::MoveSelectionDown => "move-selection-down".into(),
            Self::DialogJump => "dialog-jump".into(),
            Self::DialogPanel => "dialog-panel".into(),
            Self::Preview => "preview".into(),
        }
    }
}

#[cfg(windows)]
fn matched_shortcut(key_code: u32) -> Option<GlobalShortcut> {
    use windows_sys::Win32::UI::Input::KeyboardAndMouse::{
        VK_CONTROL, VK_LMENU, VK_LSHIFT, VK_LWIN, VK_MENU, VK_RMENU, VK_RSHIFT, VK_SHIFT,
    };

    let bindings_cache = SHORTCUT_BINDINGS.get()?;
    let bindings = bindings_cache.read().ok()?;
    let ctrl = key_down(VK_CONTROL as i32);
    let alt = key_down(VK_MENU as i32) || key_down(VK_LMENU as i32) || key_down(VK_RMENU as i32);
    let shift =
        key_down(VK_SHIFT as i32) || key_down(VK_LSHIFT as i32) || key_down(VK_RSHIFT as i32);
    let win = key_down(VK_LWIN as i32) || key_down(0x5C);
    if shortcut_matches(key_code, ctrl, alt, shift, win, &bindings.quick_search) {
        return Some(GlobalShortcut::QuickSearch);
    }
    if shortcut_matches(key_code, ctrl, alt, shift, win, &bindings.main_window) {
        return Some(GlobalShortcut::MainWindow);
    }
    if shortcut_matches(key_code, ctrl, alt, shift, win, &bindings.preview) {
        return Some(GlobalShortcut::Preview);
    }
    if shortcut_matches(key_code, ctrl, alt, shift, win, &bindings.dialog_panel) {
        return Some(GlobalShortcut::DialogPanel);
    }
    if shortcut_matches(key_code, ctrl, alt, shift, win, &bindings.dialog_jump) {
        return Some(GlobalShortcut::DialogJump);
    }
    if QUICK_SEARCH_ACTIVE.load(Ordering::Acquire) {
        let shortcuts = [
            (&bindings.source_next, GlobalShortcut::SourceNext),
            (&bindings.source_previous, GlobalShortcut::SourcePrevious),
            (&bindings.expand_results, GlobalShortcut::ExpandResults),
            (&bindings.close_quick, GlobalShortcut::CloseQuick),
            (&bindings.open_selected, GlobalShortcut::OpenSelected),
            (&bindings.move_selection_up, GlobalShortcut::MoveSelectionUp),
            (
                &bindings.move_selection_down,
                GlobalShortcut::MoveSelectionDown,
            ),
        ];
        for (binding, action) in shortcuts {
            if shortcut_matches(key_code, ctrl, alt, shift, win, binding) {
                return Some(action);
            }
        }
    }
    if ctrl || alt || shift || win {
        for (index, shortcut) in bindings.sources.iter().enumerate() {
            if shortcut_matches(key_code, ctrl, alt, shift, win, shortcut) {
                return Some(GlobalShortcut::Source(index));
            }
        }
    }
    None
}

#[cfg(windows)]
fn key_down(key: i32) -> bool {
    use windows_sys::Win32::UI::Input::KeyboardAndMouse::GetAsyncKeyState;
    unsafe { GetAsyncKeyState(key) < 0 }
}

#[cfg(windows)]
#[derive(serde::Deserialize)]
#[serde(rename_all = "camelCase", default)]
struct ShortcutBindings {
    main_window: String,
    quick_search: String,
    sources: Vec<String>,
    source_next: String,
    source_previous: String,
    expand_results: String,
    close_quick: String,
    open_selected: String,
    move_selection_up: String,
    move_selection_down: String,
    dialog_jump: String,
    dialog_panel: String,
    preview: String,
}

#[cfg(windows)]
impl Default for ShortcutBindings {
    fn default() -> Self {
        Self {
            main_window: "Alt+Shift+Space".into(),
            quick_search: "Alt+Space".into(),
            sources: ["Alt+1", "Alt+2", "Alt+3", "Alt+4"]
                .map(str::to_string)
                .to_vec(),
            source_next: "Ctrl+Tab".into(),
            source_previous: "Ctrl+Shift+Tab".into(),
            expand_results: "F3".into(),
            close_quick: "Escape".into(),
            open_selected: "Enter".into(),
            move_selection_up: "ArrowUp".into(),
            move_selection_down: "ArrowDown".into(),
            dialog_jump: "Ctrl+G".into(),
            dialog_panel: "Ctrl+Shift+G".into(),
            preview: "Double Space".into(),
        }
    }
}

#[cfg(windows)]
fn shortcut_matches(
    key_code: u32,
    ctrl: bool,
    alt: bool,
    shift: bool,
    win: bool,
    shortcut: &str,
) -> bool {
    let mut parts = shortcut.split('+').map(str::trim);
    let modifiers: Vec<_> = parts.by_ref().collect();
    let Some(key) = modifiers.last() else {
        return false;
    };
    let expects_ctrl = modifiers[..modifiers.len() - 1]
        .iter()
        .any(|part| part.eq_ignore_ascii_case("ctrl"));
    let expects_alt = modifiers[..modifiers.len() - 1]
        .iter()
        .any(|part| part.eq_ignore_ascii_case("alt"));
    let expects_shift = modifiers[..modifiers.len() - 1]
        .iter()
        .any(|part| part.eq_ignore_ascii_case("shift"));
    let expects_win = modifiers[..modifiers.len() - 1]
        .iter()
        .any(|part| part.eq_ignore_ascii_case("win"));
    if (ctrl, alt, shift, win) != (expects_ctrl, expects_alt, expects_shift, expects_win) {
        return false;
    }
    let expected_key = match key.to_ascii_uppercase().as_str() {
        "SPACE" => 0x20,
        "ENTER" => 0x0D,
        "TAB" => 0x09,
        "ESCAPE" => 0x1B,
        "ARROWUP" => 0x26,
        "ARROWDOWN" => 0x28,
        value if value.len() == 1 => value.as_bytes()[0] as u32,
        value => {
            let Some(number) = value
                .strip_prefix('F')
                .and_then(|number| number.parse::<u32>().ok())
            else {
                return match value {
                    "BACKSPACE" => key_code == 0x08,
                    "DELETE" => key_code == 0x2E,
                    "HOME" => key_code == 0x24,
                    "END" => key_code == 0x23,
                    "PAGEUP" => key_code == 0x21,
                    "PAGEDOWN" => key_code == 0x22,
                    _ => false,
                };
            };
            if !(1..=24).contains(&number) {
                return false;
            }
            0x70 + number - 1
        }
    };
    key_code == expected_key
}

#[cfg(all(test, windows))]
mod shortcut_tests {
    use super::{double_tap_target, shortcut_matches};

    #[test]
    fn ctrl_shift_s_does_not_match_ctrl_shift_g() {
        assert!(!shortcut_matches(
            0x53,
            true,
            false,
            true,
            false,
            "Ctrl+Shift+G"
        ));
        assert!(shortcut_matches(
            0x47,
            true,
            false,
            true,
            false,
            "Ctrl+Shift+G"
        ));
        assert!(!shortcut_matches(
            0x47,
            true,
            false,
            false,
            false,
            "Ctrl+Shift+G"
        ));
    }

    #[test]
    fn matches_configured_modifiers_and_virtual_keys() {
        assert!(shortcut_matches(
            0x20,
            false,
            true,
            false,
            false,
            "Alt+Space"
        ));
        assert!(!shortcut_matches(
            0x20,
            false,
            false,
            false,
            false,
            "Alt+Space"
        ));
        assert!(shortcut_matches(0x1B, false, false, false, false, "Escape"));
        assert!(shortcut_matches(0x72, false, false, false, false, "F3"));
        assert!(!shortcut_matches(0x89, false, false, false, false, "F26"));
        assert!(shortcut_matches(
            0x26, false, false, false, false, "ArrowUp"
        ));
        assert!(shortcut_matches(0x2E, false, false, false, false, "Delete"));
    }

    #[test]
    fn double_tap_bindings_resolve_to_virtual_keys() {
        // The preview hotkey is user-configurable: any "Double <Key>" form is
        // a double-tap, anything else is an ordinary chord handled by
        // `shortcut_matches`.
        assert_eq!(double_tap_target("Double Space"), Some(0x20));
        assert_eq!(double_tap_target("Double  F4"), Some(0x73));
        assert_eq!(double_tap_target("Double Q"), Some(b'Q' as u32));
        assert_eq!(double_tap_target("Double ArrowDown"), Some(0x28));
        // Modifier double-taps keep their dedicated handler.
        assert_eq!(double_tap_target("Double Ctrl"), None);
        assert_eq!(double_tap_target("Double Alt"), None);
        // Chords are not double-taps.
        assert_eq!(double_tap_target("Ctrl+P"), None);
        assert_eq!(double_tap_target("Alt+Space"), None);
        assert_eq!(double_tap_target("Double "), None);
        assert_eq!(double_tap_target("Double F26"), None);
    }
}

#[derive(Debug, serde::Serialize, serde::Deserialize)]
struct EnvVarEntry {
    key: String,
    value: String,
}

#[derive(Debug, serde::Serialize)]
struct DetectedBrowser {
    name: String,
    path: String,
}

fn valid_category_name(category: &str) -> bool {
    let trimmed = category.trim();
    !trimmed.is_empty()
        && trimmed.chars().count() <= 40
        && !trimmed.chars().any(char::is_control)
        && trimmed != "最近使用"
}

fn expand_env_vars_with_list(raw: &str, custom_vars: &[EnvVarEntry]) -> String {
    let mut out = String::with_capacity(raw.len());
    let mut rest = raw;
    while let Some(start) = rest.find('%') {
        out.push_str(&rest[..start]);
        let after_start = &rest[start + 1..];
        if let Some(end) = after_start.find('%') {
            let var_name = &after_start[..end];
            if !var_name.is_empty()
                && var_name
                    .chars()
                    .all(|ch| ch.is_ascii_alphanumeric() || ch == '_')
            {
                let custom = custom_vars
                    .iter()
                    .find(|entry| entry.key.eq_ignore_ascii_case(var_name))
                    .map(|entry| entry.value.clone());
                let resolved = custom.or_else(|| std::env::var(var_name).ok());
                if let Some(val) = resolved {
                    out.push_str(&val);
                    rest = &after_start[end + 1..];
                    continue;
                }
            }
            out.push('%');
            rest = after_start;
        } else {
            out.push_str(&rest[start..]);
            return out;
        }
    }
    out.push_str(rest);
    out
}

fn load_custom_env_vars(store: &store::Store) -> Vec<EnvVarEntry> {
    store
        .settings()
        .ok()
        .and_then(|s| s.get("env_vars").cloned())
        .and_then(|raw| serde_json::from_str::<Vec<EnvVarEntry>>(&raw).ok())
        .unwrap_or_default()
}

fn resolve_target_path(target: &str, store: &store::Store) -> String {
    if target.starts_with("http://") || target.starts_with("https://") || !target.contains('%') {
        return target.to_string();
    }
    let custom_vars = load_custom_env_vars(store);
    expand_env_vars_with_list(target, &custom_vars)
}

#[tauri::command]
fn list_items(state: tauri::State<'_, store::Store>) -> Result<Vec<store::Item>, String> {
    let mut items = state.list()?;
    let custom_vars = load_custom_env_vars(&state);
    for item in &mut items {
        let resolved = if item.target.contains('%') {
            expand_env_vars_with_list(&item.target, &custom_vars)
        } else {
            item.target.clone()
        };
        item.icon = item
            .custom_icon
            .clone()
            .or_else(|| icon::resolve_item_icon(&item.kind, &resolved));
    }
    Ok(items)
}

#[derive(Debug, serde::Serialize)]
struct DropImportResult {
    added: Vec<store::Item>,
    skipped_duplicates: usize,
    failed: Vec<String>,
}
#[tauri::command]
fn add_item(
    name: String,
    target: String,
    kind: String,
    category: String,
    custom_icon: Option<String>,
    cover_image: Option<String>,
    run_as_admin: Option<bool>,
    state: tauri::State<'_, store::Store>,
) -> Result<store::Item, String> {
    let n = name.trim();
    let t = target.trim();
    if n.is_empty() || n.len() > 180 {
        return Err("名称不能为空，且需少于 180 字".into());
    }
    if t.is_empty() || t.len() > 4096 {
        return Err("路径不能为空，且需少于 4096 字".into());
    }
    if t.chars().any(char::is_control) {
        return Err("路径包含控制字符".into());
    }
    let resolved = resolve_target_path(t, &state);
    if !match kind.as_str() {
        "网址" => valid_url(t),
        "文件" | "文件夹" => {
            std::path::Path::new(&resolved).is_absolute()
                && std::path::Path::new(&resolved).exists()
        }
        _ => false,
    } {
        return Err("请选择存在的本地文件、文件夹或有效 HTTP(S) 网址".into());
    }
    if !valid_category_name(&category) {
        return Err("分类无效，请刷新闪启后重试".into());
    }
    let mut item = state.add_with_cover(
        n,
        t,
        &resolved,
        &kind,
        category.trim(),
        custom_icon.as_deref(),
        cover_image.as_deref(),
        run_as_admin.unwrap_or(false),
    )?;
    item.icon = item
        .custom_icon
        .clone()
        .or_else(|| icon::resolve_item_icon(&item.kind, &resolved));
    Ok(item)
}
#[tauri::command]
fn update_item(
    id: i64,
    name: String,
    target: String,
    kind: String,
    category: String,
    custom_icon: Option<String>,
    cover_image: Option<String>,
    clear_cover: Option<bool>,
    run_as_admin: Option<bool>,
    state: tauri::State<'_, store::Store>,
) -> Result<store::Item, String> {
    let n = name.trim();
    let t = target.trim();
    if n.is_empty() || n.chars().count() > 180 {
        return Err("名称不能为空，且需少于 180 字".into());
    }
    if t.is_empty() || t.len() > 4096 {
        return Err("路径不能为空，且需少于 4096 字".into());
    }
    if t.chars().any(char::is_control) {
        return Err("路径包含控制字符".into());
    }
    let resolved = resolve_target_path(t, &state);
    if !match kind.as_str() {
        "网址" => valid_url(t),
        "文件" | "文件夹" => {
            std::path::Path::new(&resolved).is_absolute()
                && std::path::Path::new(&resolved).exists()
        }
        _ => false,
    } {
        return Err("请选择存在的本地文件、文件夹或有效 HTTP(S) 网址".into());
    }
    if !valid_category_name(&category) {
        return Err("分类无效，请刷新闪启后重试".into());
    }
    let mut item = state.update_with_cover(
        id,
        n,
        t,
        &resolved,
        &kind,
        category.trim(),
        custom_icon.as_deref(),
        cover_image.as_deref(),
        clear_cover.unwrap_or(false),
        run_as_admin.unwrap_or(false),
    )?;
    item.icon = item
        .custom_icon
        .clone()
        .or_else(|| icon::resolve_item_icon(&item.kind, &resolved));
    Ok(item)
}
#[tauri::command]
async fn list_icon_candidates(
    kind: String,
    target: String,
    state: tauri::State<'_, store::Store>,
) -> Result<Vec<icon::IconCandidate>, String> {
    let resolved = resolve_target_path(target.trim(), &state);
    tauri::async_runtime::spawn_blocking(move || icon::list_icon_candidates(&kind, &resolved))
        .await
        .map_err(|e| format!("读取图标候选异常：{e}"))
}
#[tauri::command]
async fn pick_custom_icon() -> Result<Vec<icon::IconCandidate>, String> {
    tauri::async_runtime::spawn_blocking(|| {
        let Some(path) = rfd::FileDialog::new()
            .set_title("选择图标或图片文件")
            .add_filter(
                "图标与图片文件",
                &[
                    "png", "jpg", "jpeg", "webp", "svg", "gif", "ico", "exe", "dll",
                ],
            )
            .pick_file()
        else {
            return Ok(Vec::new());
        };
        icon::load_custom_icon_file(&path)
    })
    .await
    .map_err(|e| format!("打开图标选择器异常：{e}"))?
}
#[tauri::command]
async fn pick_cover_image() -> Result<Option<String>, String> {
    tauri::async_runtime::spawn_blocking(|| {
        let Some(path) = rfd::FileDialog::new()
            .set_title("选择封面图片")
            .add_filter("图片文件", &["png", "jpg", "jpeg", "webp", "gif"])
            .pick_file()
        else {
            return Ok(None);
        };
        let mime = match path
            .extension()
            .and_then(|e| e.to_str())
            .map(|e| e.to_ascii_lowercase())
            .as_deref()
        {
            Some("jpg") | Some("jpeg") => "image/jpeg",
            Some("webp") => "image/webp",
            Some("gif") => "image/gif",
            _ => "image/png",
        };
        let bytes = std::fs::read(&path).map_err(|e| format!("无法读取封面图片：{e}"))?;
        if bytes.len() > 2_400_000 {
            return Err("封面图片超过 2MB，请选择更小的图片".into());
        }
        use base64::Engine;
        let encoded = base64::engine::general_purpose::STANDARD.encode(bytes);
        Ok(Some(format!("data:{mime};base64,{encoded}")))
    })
    .await
    .map_err(|e| format!("打开封面选择器异常：{e}"))?
}
#[tauri::command]
async fn fetch_website_meta(url: String) -> Result<icon::WebsiteMeta, String> {
    tauri::async_runtime::spawn_blocking(move || icon::fetch_website_meta(&url))
        .await
        .map_err(|e| format!("获取网页信息异常：{e}"))
}
#[tauri::command]
async fn scan_local_icon_dirs(
    dirs: Vec<String>,
    query: Option<String>,
    source_filter: Option<String>,
    offset: Option<usize>,
    limit: Option<usize>,
    force_refresh: Option<bool>,
) -> Result<icon::LocalIconPage, String> {
    tauri::async_runtime::spawn_blocking(move || {
        icon::scan_local_icon_dirs(
            &dirs,
            query.as_deref(),
            source_filter.as_deref(),
            offset.unwrap_or(0),
            limit.unwrap_or(48),
            force_refresh.unwrap_or(false),
        )
    })
    .await
    .map_err(|e| format!("扫描本地图标库异常：{e}"))
}
#[tauri::command]
async fn load_local_icon_data(path: String) -> Result<String, String> {
    let trimmed = path.trim().to_string();
    if trimmed.is_empty() || trimmed.len() > 4096 || trimmed.chars().any(char::is_control) {
        return Err("图标文件路径无效".into());
    }
    tauri::async_runtime::spawn_blocking(move || {
        icon::load_local_icon_data(std::path::Path::new(&trimmed))
    })
    .await
    .map_err(|e| format!("读取本地图标异常：{e}"))?
}
#[tauri::command]
async fn withicons_meta() -> Result<withicons::WithIconsCatalogInfo, String> {
    tauri::async_runtime::spawn_blocking(withicons::catalog_info)
        .await
        .map_err(|e| format!("读取 WithIcons 元数据异常：{e}"))?
}
#[tauri::command]
async fn query_withicons(
    style: String,
    query: Option<String>,
    category: Option<String>,
    offset: Option<usize>,
    limit: Option<usize>,
) -> Result<withicons::WithIconsPage, String> {
    tauri::async_runtime::spawn_blocking(move || {
        withicons::query_icons(
            &style,
            query.as_deref(),
            category.as_deref(),
            offset.unwrap_or(0),
            limit.unwrap_or(48),
        )
    })
    .await
    .map_err(|e| format!("查询 WithIcons 图标异常：{e}"))?
}
#[tauri::command]
fn reveal_in_explorer(target: String) -> Result<(), String> {
    let t = target.trim();
    if t.is_empty() || t.len() > 4096 || t.chars().any(char::is_control) {
        return Err("路径无效或超过长度限制".into());
    }
    let path = std::path::Path::new(t);
    if !path.is_absolute() || !path.exists() {
        return Err("仅支持打开存在的本地文件或文件夹所在位置".into());
    }
    #[cfg(windows)]
    {
        let normalized = t.replace('/', "\\");
        if path.is_file() {
            std::process::Command::new("explorer.exe")
                .arg(format!("/select,{normalized}"))
                .spawn()
                .map_err(|e| format!("无法打开所在位置：{e}"))?;
            return Ok(());
        }
    }
    open::that(path).map_err(|e| format!("无法打开所在位置：{e}"))
}
#[tauri::command]
fn get_data_dir() -> Result<String, String> {
    store::Store::data_dir().map(|p| p.to_string_lossy().into_owned())
}
#[tauri::command]
fn open_data_dir() -> Result<(), String> {
    let dir = store::Store::data_dir()?;
    open::that(dir).map_err(|e| format!("无法打开数据目录：{e}"))
}
#[tauri::command]
fn rename_category(
    old_name: String,
    new_name: String,
    state: tauri::State<'_, store::Store>,
) -> Result<usize, String> {
    if !valid_category_name(&new_name) {
        return Err("分类名称无效，请使用 1–40 个字符".into());
    }
    state.rename_category(&old_name, &new_name)
}
#[tauri::command]
fn reassign_category(
    from_category: String,
    to_category: String,
    state: tauri::State<'_, store::Store>,
) -> Result<usize, String> {
    if !valid_category_name(&to_category) {
        return Err("目标分类名称无效".into());
    }
    state.rename_category(&from_category, &to_category)
}
#[tauri::command]
fn reorder_items(ids: Vec<i64>, state: tauri::State<'_, store::Store>) -> Result<(), String> {
    state.reorder_items(&ids)
}
#[tauri::command]
fn check_invalid_items(state: tauri::State<'_, store::Store>) -> Result<Vec<store::Item>, String> {
    let items = state.list()?;
    let custom_vars = load_custom_env_vars(&state);
    let invalid = items
        .into_iter()
        .filter(|item| {
            if !matches!(item.kind.as_str(), "文件" | "文件夹") {
                return false;
            }
            let resolved = if item.target.contains('%') {
                expand_env_vars_with_list(&item.target, &custom_vars)
            } else {
                item.target.clone()
            };
            !std::path::Path::new(&resolved).exists()
        })
        .collect();
    Ok(invalid)
}
#[tauri::command]
fn detect_browsers() -> Vec<DetectedBrowser> {
    let mut found = Vec::new();
    let pf = std::env::var("ProgramFiles").unwrap_or_else(|_| r"C:\Program Files".into());
    let pf86 =
        std::env::var("ProgramFiles(x86)").unwrap_or_else(|_| r"C:\Program Files (x86)".into());
    let local = std::env::var("LOCALAPPDATA").unwrap_or_default();
    let candidates = [
        (
            "Microsoft Edge",
            vec![
                format!(r"{pf86}\Microsoft\Edge\Application\msedge.exe"),
                format!(r"{pf}\Microsoft\Edge\Application\msedge.exe"),
            ],
        ),
        (
            "Google Chrome",
            vec![
                format!(r"{pf}\Google\Chrome\Application\chrome.exe"),
                format!(r"{pf86}\Google\Chrome\Application\chrome.exe"),
                format!(r"{local}\Google\Chrome\Application\chrome.exe"),
            ],
        ),
        (
            "Mozilla Firefox",
            vec![
                format!(r"{pf}\Mozilla Firefox\firefox.exe"),
                format!(r"{pf86}\Mozilla Firefox\firefox.exe"),
            ],
        ),
        (
            "Brave",
            vec![
                format!(r"{pf}\BraveSoftware\Brave-Browser\Application\brave.exe"),
                format!(r"{local}\BraveSoftware\Brave-Browser\Application\brave.exe"),
            ],
        ),
        (
            "Vivaldi",
            vec![format!(r"{local}\Vivaldi\Application\vivaldi.exe")],
        ),
    ];
    for (name, paths) in candidates {
        if let Some(existing) = paths
            .into_iter()
            .find(|p| std::path::Path::new(p).is_file())
        {
            found.push(DetectedBrowser {
                name: name.into(),
                path: existing,
            });
        }
    }
    found
}
#[tauri::command]
fn open_web_url(url: String, state: tauri::State<'_, store::Store>) -> Result<(), String> {
    let trimmed = url.trim();
    if !valid_url(trimmed) {
        return Err("仅支持打开有效的 HTTP(S) 网址".into());
    }
    launch_url_with_preference(trimmed, &state)
}

#[tauri::command]
async fn search_everything(
    query: String,
    max_results: Option<u32>,
) -> Result<everything::EverythingSearchResponse, String> {
    let limit = max_results.unwrap_or(100);
    tauri::async_runtime::spawn_blocking(move || everything::query(&query, limit))
        .await
        .map_err(|e| format!("Everything 查询线程异常：{e}"))
}

/// Folder-only search for the dialog-jump panel.
///
/// The panel's candidate list used to be built from three fixed sources
/// (open Explorer windows, launcher folder items, three profile subfolders),
/// so typing a name that only exists somewhere else on disk found nothing.
/// This asks Everything for folders matching the query and returns their
/// full paths, which the panel merges into its candidates.
#[tauri::command]
async fn search_dialog_folders(
    query: String,
    max_results: Option<u32>,
) -> Result<Vec<String>, String> {
    let trimmed = query.trim();
    if trimmed.is_empty() {
        return Ok(Vec::new());
    }
    if trimmed.chars().count() > 200 || trimmed.chars().any(char::is_control) {
        return Err("搜索词无效或过长".into());
    }
    let limit = max_results.unwrap_or(30).min(100);
    let everything_query = format!("folder: {trimmed}");
    let response =
        tauri::async_runtime::spawn_blocking(move || everything::query(&everything_query, limit))
            .await
            .map_err(|e| format!("Everything 查询线程异常：{e}"))?;
    if !response.available {
        return Ok(Vec::new());
    }
    let mut folders: Vec<String> = response
        .items
        .into_iter()
        .filter(|item| item.is_folder)
        .map(|item| item.full_path)
        .collect();
    folders.sort_by_key(|path| path.chars().count());
    folders.dedup();
    folders.truncate(limit as usize);
    Ok(folders)
}

#[tauri::command]
fn open_local_path(path: String) -> Result<(), String> {
    let trimmed = path.trim();
    if trimmed.is_empty() || trimmed.len() > 4096 || trimmed.chars().any(char::is_control) {
        return Err("路径无效或超过长度限制".into());
    }
    let target = std::path::Path::new(trimmed);
    if !target.is_absolute() || !target.exists() {
        return Err("目标文件或文件夹已不存在".into());
    }
    open::that(target).map_err(|e| format!("无法打开：{e}"))
}

#[tauri::command]
fn run_as_admin(target: String, state: tauri::State<'_, store::Store>) -> Result<(), String> {
    let resolved = resolve_target_path(target.trim(), &state);
    shell_actions::run_as_admin(&resolved)
}

#[tauri::command]
fn open_with_dialog(target: String, state: tauri::State<'_, store::Store>) -> Result<(), String> {
    let resolved = resolve_target_path(target.trim(), &state);
    shell_actions::open_with_dialog(&resolved)
}

#[tauri::command]
async fn show_explorer_context_menu(
    target: String,
    state: tauri::State<'_, store::Store>,
) -> Result<(), String> {
    let resolved = resolve_target_path(target.trim(), &state);
    tauri::async_runtime::spawn_blocking(move || {
        shell_actions::show_explorer_context_menu(&resolved)
    })
    .await
    .map_err(|e| format!("弹出资源管理器菜单异常：{e}"))?
}

#[tauri::command]
async fn create_desktop_shortcut(
    name: String,
    target: String,
    kind: String,
    state: tauri::State<'_, store::Store>,
) -> Result<String, String> {
    let resolved = if kind == "网址" {
        target.trim().to_string()
    } else {
        resolve_target_path(target.trim(), &state)
    };
    tauri::async_runtime::spawn_blocking(move || {
        shell_actions::create_desktop_shortcut(&name, &resolved, &kind)
    })
    .await
    .map_err(|e| format!("创建桌面快捷方式异常：{e}"))?
}

#[tauri::command]
fn exit_app(app: tauri::AppHandle) {
    app.exit(0);
}
#[tauri::command]
fn hide_main_window(app: tauri::AppHandle) {
    if let Some(window) = app.get_webview_window("main") {
        let _ = window.hide();
        // Tauri's is_visible() tracks internal state and can report true right
        // after hide() on transparent WebView2 windows; enforce the hide at
        // the Win32 level so the window is really gone from screen.
        #[cfg(windows)]
        if let Ok(hwnd) = window.hwnd() {
            use windows_sys::Win32::UI::WindowsAndMessaging::{ShowWindow, SW_HIDE};
            unsafe {
                let _ = ShowWindow(hwnd.0 as _, SW_HIDE);
            }
        }
    }
}
#[tauri::command]
fn reveal_main_window(app: tauri::AppHandle) {
    // Called by the frontend once settings and items are loaded, so the
    // window never appears in an unstyled or empty state.
    if let Some(window) = app.get_webview_window("main") {
        let _ = window.unminimize();
        let _ = window.show();
        force_foreground(&window);
    }
}
fn load_proxy_setting(state: &store::Store) -> Option<updater::ProxySetting> {
    let raw = state.settings().ok()?.get("network_proxy")?.clone();
    serde_json::from_str::<updater::ProxySetting>(&raw).ok()
}
#[tauri::command]
async fn check_for_updates(
    state: tauri::State<'_, store::Store>,
    source: Option<String>,
) -> Result<updater::UpdateCheckResult, String> {
    let proxy = load_proxy_setting(&state);
    let source_pref = source.unwrap_or_else(|| "auto".into());
    tauri::async_runtime::spawn_blocking(move || {
        updater::check_for_updates(&source_pref, proxy.as_ref())
    })
    .await
    .map_err(|e| format!("检查更新异常：{e}"))?
}
#[tauri::command]
async fn download_and_apply_update(
    app: tauri::AppHandle,
    state: tauri::State<'_, store::Store>,
    download_url: String,
    expected_name: String,
    expected_size: u64,
    sha256_url: Option<String>,
) -> Result<String, String> {
    let proxy = load_proxy_setting(&state);
    let app_for_progress = app.clone();
    let hash = tauri::async_runtime::spawn_blocking(move || {
        updater::download_and_apply_update(
            &download_url,
            &expected_name,
            expected_size,
            sha256_url.as_deref(),
            proxy.as_ref(),
            |evt| {
                let _ = app_for_progress.emit("update-progress", evt);
            },
        )
    })
    .await
    .map_err(|e| format!("下载更新异常：{e}"))??;

    let app_exit = app.clone();
    std::thread::spawn(move || {
        std::thread::sleep(std::time::Duration::from_millis(450));
        app_exit.exit(0);
    });
    Ok(hash)
}

fn validate_terminal_command(raw: &str) -> Result<String, String> {
    let trimmed = raw.trim();
    if trimmed.is_empty() {
        return Err("请输入要执行的命令".into());
    }
    if trimmed.len() > 4096 {
        return Err("命令长度超过 4096 字符限制".into());
    }
    if trimmed.chars().any(|c| c == '\0' || c == '\r' || c == '\n') {
        return Err("命令不能包含换行符或空字符".into());
    }
    Ok(trimmed.to_string())
}

#[tauri::command]
fn run_terminal_command(
    command: String,
    shell: Option<String>,
    keep_open: Option<bool>,
) -> Result<(), String> {
    let cmd_text = validate_terminal_command(&command)?;
    let use_powershell = matches!(
        shell.as_deref().map(str::trim),
        Some("powershell" | "pwsh" | "ps")
    );
    let keep = keep_open.unwrap_or(true);
    let work_dir = std::env::var_os("USERPROFILE")
        .or_else(|| std::env::var_os("HOME"))
        .map(std::path::PathBuf::from)
        .filter(|p| p.is_dir());

    #[cfg(windows)]
    {
        use std::os::windows::process::CommandExt;
        const CREATE_NEW_CONSOLE: u32 = 0x0000_0010;

        let mut proc = if use_powershell {
            let mut p = std::process::Command::new("powershell.exe");
            if keep {
                p.arg("-NoExit");
            }
            p.args(["-Command", &cmd_text]);
            p
        } else {
            let mut p = std::process::Command::new("cmd.exe");
            let flag = if keep { "/K" } else { "/C" };
            p.raw_arg(format!("{flag} {cmd_text}"));
            p
        };
        if let Some(dir) = work_dir {
            proc.current_dir(dir);
        }
        proc.creation_flags(CREATE_NEW_CONSOLE)
            .spawn()
            .map_err(|e| format!("无法启动终端窗口：{e}"))?;
        Ok(())
    }
    #[cfg(not(windows))]
    {
        let _ = (use_powershell, keep, work_dir, cmd_text);
        Err("命令行终端启动仅支持 Windows 桌面端".into())
    }
}
#[tauri::command]
fn test_proxy_connection(mode: String, host: String, port: u16) -> Result<String, String> {
    use std::net::{TcpStream, ToSocketAddrs};
    use std::time::{Duration, Instant};

    match mode.as_str() {
        "direct" => Ok("当前为直连模式，不使用代理".into()),
        "system" => Ok("当前使用系统代理设置".into()),
        "manual" => {
            let h = host.trim();
            if h.is_empty() || port == 0 {
                return Err("请填写有效的代理主机和端口".into());
            }
            let addr_text = format!("{h}:{port}");
            let mut addrs = addr_text
                .to_socket_addrs()
                .map_err(|e| format!("无法解析代理地址：{e}"))?;
            let Some(addr) = addrs.next() else {
                return Err("代理地址未解析出可用 IP".into());
            };
            let start = Instant::now();
            TcpStream::connect_timeout(&addr, Duration::from_secs(3))
                .map_err(|e| format!("连接代理失败：{e}"))?;
            Ok(format!(
                "代理端口连通（{} ms）",
                start.elapsed().as_millis()
            ))
        }
        _ => Err("未知的代理模式".into()),
    }
}
#[cfg(windows)]
fn wide_null(value: &str) -> Vec<u16> {
    use std::os::windows::ffi::OsStrExt;
    std::ffi::OsStr::new(value)
        .encode_wide()
        .chain(std::iter::once(0))
        .collect()
}
#[cfg(windows)]
#[tauri::command]
fn get_autostart() -> Result<bool, String> {
    use windows_sys::Win32::System::Registry::{
        RegCloseKey, RegOpenKeyExW, RegQueryValueExW, HKEY, HKEY_CURRENT_USER, KEY_READ,
    };
    let subkey = wide_null(r"Software\Microsoft\Windows\CurrentVersion\Run");
    let value_name = wide_null("ShineKy");
    let mut hkey: HKEY = std::ptr::null_mut();
    let open_res =
        unsafe { RegOpenKeyExW(HKEY_CURRENT_USER, subkey.as_ptr(), 0, KEY_READ, &mut hkey) };
    if open_res != 0 {
        return Ok(false);
    }
    let mut size: u32 = 0;
    let query_res = unsafe {
        RegQueryValueExW(
            hkey,
            value_name.as_ptr(),
            std::ptr::null_mut(),
            std::ptr::null_mut(),
            std::ptr::null_mut(),
            &mut size,
        )
    };
    unsafe {
        RegCloseKey(hkey);
    }
    Ok(query_res == 0 && size > 0)
}
#[cfg(windows)]
#[tauri::command]
fn set_autostart(enabled: bool) -> Result<bool, String> {
    use windows_sys::Win32::System::Registry::{
        RegCloseKey, RegDeleteValueW, RegOpenKeyExW, RegSetValueExW, HKEY, HKEY_CURRENT_USER,
        KEY_SET_VALUE, REG_SZ,
    };
    let subkey = wide_null(r"Software\Microsoft\Windows\CurrentVersion\Run");
    let value_name = wide_null("ShineKy");
    let mut hkey: HKEY = std::ptr::null_mut();
    let open_res = unsafe {
        RegOpenKeyExW(
            HKEY_CURRENT_USER,
            subkey.as_ptr(),
            0,
            KEY_SET_VALUE,
            &mut hkey,
        )
    };
    if open_res != 0 {
        return Err("无法访问当前用户的 Windows 开机启动注册表项".into());
    }
    let result = if enabled {
        let exe = std::env::current_exe().map_err(|e| format!("无法获取当前程序路径：{e}"))?;
        let cmd = format!("\"{}\"", exe.to_string_lossy());
        let wide_cmd = wide_null(&cmd);
        let status = unsafe {
            RegSetValueExW(
                hkey,
                value_name.as_ptr(),
                0,
                REG_SZ,
                wide_cmd.as_ptr() as *const u8,
                (wide_cmd.len() * 2) as u32,
            )
        };
        if status == 0 {
            Ok(true)
        } else {
            Err(format!("写入开机启动失败（错误码 {status}）"))
        }
    } else {
        let status = unsafe { RegDeleteValueW(hkey, value_name.as_ptr()) };
        if status == 0 || status == 2 {
            Ok(false)
        } else {
            Err(format!("关闭开机启动失败（错误码 {status}）"))
        }
    };
    unsafe {
        RegCloseKey(hkey);
    }
    result
}
#[cfg(not(windows))]
#[tauri::command]
fn get_autostart() -> Result<bool, String> {
    Ok(false)
}
#[cfg(not(windows))]
#[tauri::command]
fn set_autostart(_enabled: bool) -> Result<bool, String> {
    Err("仅支持 Windows 系统开机启动".into())
}

fn parse_internet_shortcut_url(path: &std::path::Path) -> Option<String> {
    let raw = std::fs::read(path).ok()?;
    let content = String::from_utf8_lossy(&raw);
    for line in content.lines() {
        let trimmed = line.trim();
        if trimmed.len() > 4 && trimmed[..4].eq_ignore_ascii_case("url=") {
            let url = trimmed[4..].trim();
            if valid_url(url) {
                return Some(url.to_string());
            }
        }
    }
    None
}

fn clean_item_name(path: &std::path::Path, strip_extension: bool) -> String {
    let raw_name = if strip_extension {
        path.file_stem()
            .or_else(|| path.file_name())
            .map(|value| value.to_string_lossy().into_owned())
    } else {
        path.file_name()
            .map(|value| value.to_string_lossy().into_owned())
    };
    let candidate = raw_name
        .unwrap_or_else(|| path.to_string_lossy().into_owned())
        .trim()
        .to_string();
    let fallback = if candidate.is_empty() {
        path.to_string_lossy().trim().to_string()
    } else {
        candidate
    };
    fallback.chars().take(180).collect()
}

fn prepare_dropped_path(raw: &str) -> Result<(String, String, String), String> {
    let target = raw.trim();
    if target.is_empty() || target.len() > 4096 || target.chars().any(char::is_control) {
        return Err("拖入路径无效或超出长度限制".into());
    }
    let path = std::path::Path::new(target);
    if !path.is_absolute() || !path.exists() {
        return Err(format!("目标不存在：{target}"));
    }
    if path.is_dir() {
        let name = clean_item_name(path, false);
        return Ok((name, target.to_string(), "文件夹".into()));
    }
    let ext = path
        .extension()
        .and_then(|value| value.to_str())
        .map(|value| value.to_ascii_lowercase())
        .unwrap_or_default();
    if ext == "url" {
        let name = clean_item_name(path, true);
        if let Some(url) = parse_internet_shortcut_url(path) {
            return Ok((name, url, "网址".into()));
        }
        return Ok((name, target.to_string(), "文件".into()));
    }
    let name = clean_item_name(path, true);
    Ok((name, target.to_string(), "文件".into()))
}

fn import_dropped_paths_into(
    paths: &[String],
    category: &str,
    store: &store::Store,
) -> Result<DropImportResult, String> {
    let effective_category = if category == "最近使用" {
        "常用收藏"
    } else if valid_category_name(category) {
        category.trim()
    } else {
        return Err("分类无效，请刷新闪启后重试".into());
    };
    let mut result = DropImportResult {
        added: Vec::new(),
        skipped_duplicates: 0,
        failed: Vec::new(),
    };
    for raw in paths {
        match prepare_dropped_path(raw) {
            Ok((name, target, kind)) => {
                match store.add(&name, &target, &kind, effective_category) {
                    Ok(item) => result.added.push(item),
                    Err(error) if error.contains("已经添加") => {
                        result.skipped_duplicates += 1;
                    }
                    Err(error) => result.failed.push(error),
                }
            }
            Err(error) => result.failed.push(error),
        }
    }
    Ok(result)
}

#[tauri::command]
fn add_dropped_paths(
    paths: Vec<String>,
    category: String,
    state: tauri::State<'_, store::Store>,
) -> Result<DropImportResult, String> {
    if paths.is_empty() {
        return Err("未检测到可添加的文件或文件夹".into());
    }
    let mut result = import_dropped_paths_into(&paths, &category, &state)?;
    for item in &mut result.added {
        item.icon = icon::resolve_item_icon(&item.kind, &item.target);
    }
    Ok(result)
}
#[cfg(windows)]
fn apply_windows_surface(window: &tauri::WebviewWindow, frost: bool, dark: bool, corner: u8) {
    use std::ffi::c_void;
    use windows_sys::core::BOOL;
    use windows_sys::Win32::Foundation::HWND;
    use windows_sys::Win32::Graphics::Dwm::{
        DwmSetWindowAttribute, DWMSBT_NONE, DWMWA_BORDER_COLOR, DWMWA_COLOR_NONE,
        DWMWA_SYSTEMBACKDROP_TYPE, DWMWA_USE_IMMERSIVE_DARK_MODE, DWMWA_WINDOW_CORNER_PREFERENCE,
        DWMWCP_DONOTROUND, DWMWCP_ROUND,
    };
    use windows_sys::Win32::System::LibraryLoader::{GetProcAddress, LoadLibraryA};

    #[repr(C)]
    struct AccentPolicy {
        accent_state: u32,
        accent_flags: u32,
        gradient_color: u32,
        animation_id: u32,
    }

    #[repr(C)]
    struct WindowCompositionAttribData {
        attrib: u32,
        pv_data: *mut c_void,
        cb_data: usize,
    }

    type SetWindowCompositionAttributeFn =
        unsafe extern "system" fn(HWND, *mut WindowCompositionAttribData) -> BOOL;

    let Ok(hwnd) = window.hwnd() else {
        return;
    };
    let hwnd_raw: HWND = hwnd.0 as _;
    let border_color = DWMWA_COLOR_NONE;
    let dark_flag: i32 = if dark { 1 } else { 0 };
    let backdrop = DWMSBT_NONE;
    let corner_pref = if !frost {
        DWMWCP_DONOTROUND
    } else if corner == 0 {
        DWMWCP_DONOTROUND
    } else {
        DWMWCP_ROUND
    };
    unsafe {
        DwmSetWindowAttribute(
            hwnd_raw,
            DWMWA_BORDER_COLOR as u32,
            &border_color as *const u32 as _,
            std::mem::size_of_val(&border_color) as u32,
        );
        DwmSetWindowAttribute(
            hwnd_raw,
            DWMWA_USE_IMMERSIVE_DARK_MODE as u32,
            &dark_flag as *const i32 as _,
            std::mem::size_of_val(&dark_flag) as u32,
        );
        DwmSetWindowAttribute(
            hwnd_raw,
            DWMWA_WINDOW_CORNER_PREFERENCE as u32,
            &corner_pref as *const i32 as _,
            std::mem::size_of_val(&corner_pref) as u32,
        );
        DwmSetWindowAttribute(
            hwnd_raw,
            DWMWA_SYSTEMBACKDROP_TYPE as u32,
            &backdrop as *const i32 as _,
            std::mem::size_of_val(&backdrop) as u32,
        );
        let module = LoadLibraryA(c"user32.dll".as_ptr() as _);
        if !module.is_null() {
            if let Some(proc) =
                GetProcAddress(module, c"SetWindowCompositionAttribute".as_ptr() as _)
            {
                let set_wca: SetWindowCompositionAttributeFn = std::mem::transmute(proc);
                let mut policy = if frost {
                    // ACCENT_ENABLE_ACRYLICBLURBEHIND (4) with 1/255 alpha so CSS controls exact opacity & theme
                    let tint = if dark { 0x0118_1412u32 } else { 0x01F8_F5F2u32 };
                    AccentPolicy {
                        accent_state: 4,
                        accent_flags: 0,
                        gradient_color: tint,
                        animation_id: 0,
                    }
                } else {
                    AccentPolicy {
                        accent_state: 0,
                        accent_flags: 0,
                        gradient_color: 0,
                        animation_id: 0,
                    }
                };
                let mut data = WindowCompositionAttribData {
                    attrib: 0x13, // WCA_ACCENT_POLICY
                    pv_data: &mut policy as *mut _ as _,
                    cb_data: std::mem::size_of_val(&policy),
                };
                set_wca(hwnd_raw, &mut data as *mut _);
            }
        }
    }
}

#[tauri::command]
fn apply_window_appearance(
    frost: bool,
    dark: bool,
    corner: u8,
    app: tauri::AppHandle,
) -> Result<(), String> {
    #[cfg(windows)]
    for window in [
        app.get_webview_window("main"),
        app.get_webview_window("quick_search"),
        app.get_webview_window("dialog_panel"),
        app.get_webview_window("preview"),
    ]
    .into_iter()
    .flatten()
    {
        apply_windows_surface(&window, frost, dark, corner);
    }
    #[cfg(not(windows))]
    let _ = (frost, dark, corner, app);
    Ok(())
}
#[tauri::command]
fn remove_item(id: i64, state: tauri::State<'_, store::Store>) -> Result<(), String> {
    state.remove(id)
}
fn serve_shared(which: &str, file: &str) -> Result<(Vec<u8>, &'static str), String> {
    if file.contains("..") {
        return Err("非法路径".into());
    }
    store_commands::ensure_shared_runtime()?;
    let dir = store::Store::data_dir()?
        .join("extensions")
        .join("_shared")
        .join(which);
    let bytes = std::fs::read(dir.join(file)).map_err(|_| "共享运行时文件不存在".to_string())?;
    let mime = if file.ends_with(".css") {
        "text/css; charset=utf-8"
    } else {
        "application/javascript; charset=utf-8"
    };
    Ok((bytes, mime))
}

#[tauri::command]
fn launch_item(
    app: tauri::AppHandle,
    id: i64,
    state: tauri::State<'_, store::Store>,
) -> Result<(), String> {
    let item = state.by_id(id)?.ok_or("此项目已被移除，请刷新列表")?;
    if item.target.starts_with("skext://") {
        // Tools run in their own window, never inside the launcher itself.
        let target = item.target.clone();
        tauri::async_runtime::spawn(async move {
            if let Err(e) = store_commands::open_tool_window(app, target).await {
                eprintln!("open tool window failed: {e}");
            }
        });
        return state.launched(id);
    }
    if item.target.starts_with("pocket://") {
        let _ = app.emit_to("main", "pocket-open", &item.target);
        return Ok(());
    }
    let resolved = resolve_target_path(&item.target, &state);
    if resolved.starts_with("https://") || resolved.starts_with("http://") {
        launch_url_with_preference(&resolved, &state)?;
    } else if item.run_as_admin {
        // Persisted per-item preference: always elevate on launch.
        shell_actions::run_as_admin(&resolved)?;
    } else {
        launch(&resolved)?;
    }
    state.launched(id)
}
fn launch_url_with_preference(target: &str, state: &store::Store) -> Result<(), String> {
    if !valid_url(target) {
        return Err("网址无效".into());
    }
    let custom_browser = state
        .settings()
        .ok()
        .and_then(|s| s.get("default_browser").cloned())
        .filter(|path| !path.is_empty() && path != "system");
    if let Some(browser_exe) = custom_browser {
        let exe_path = std::path::Path::new(&browser_exe);
        if exe_path.is_file() {
            let file_name = exe_path
                .file_name()
                .and_then(|v| v.to_str())
                .unwrap_or_default()
                .to_ascii_lowercase();
            let mut command = std::process::Command::new(exe_path);
            // Firefox has no --new-window flag; Chromium browsers open the URL reliably with it.
            if file_name != "firefox.exe" {
                command.arg("--new-window");
            }
            command
                .arg(target)
                .spawn()
                .map_err(|e| format!("无法使用所选浏览器打开网址：{e}"))?;
            return Ok(());
        }
    }
    open::that(target).map_err(|e| format!("无法打开网址：{e}"))
}
#[tauri::command]
fn choose_target(kind: String) -> Option<String> {
    let dialog = rfd::FileDialog::new();
    if kind == "folder" {
        dialog
            .pick_folder()
            .map(|p| p.to_string_lossy().into_owned())
    } else if kind == "file" {
        dialog.pick_file().map(|p| p.to_string_lossy().into_owned())
    } else {
        None
    }
}
#[tauri::command]
fn choose_folder() -> Option<String> {
    rfd::FileDialog::new()
        .pick_folder()
        .map(|p| p.to_string_lossy().into_owned())
}
#[tauri::command]
fn preview_open(
    window: tauri::WebviewWindow,
    path: String,
    source: Option<String>,
) -> Result<preview::OpenedPreview, String> {
    let source: &'static str = match source.as_deref() {
        Some("desktop") => "desktop",
        _ => "explorer",
    };
    preview::open_for(window.label(), &path, source)
}

#[tauri::command]
fn preview_list_dir(path: String) -> Result<preview::DirListing, String> {
    preview::list_dir(&path)
}

#[tauri::command]
async fn preview_list_archive(
    path: String,
    inner: Option<String>,
) -> Result<preview::archive::ArchiveListing, String> {
    tauri::async_runtime::spawn_blocking(move || preview::archive::list(&path, inner.as_deref()))
        .await
        .map_err(|error| format!("读取压缩包线程异常：{error}"))?
}

#[tauri::command]
fn preview_read_text(
    path: String,
    offset: u64,
    max_bytes: Option<u64>,
) -> Result<preview::TextPage, String> {
    preview::read_text(&path, offset, max_bytes.unwrap_or(256 * 1024))
}

#[tauri::command]
fn preview_read_bytes(path: String) -> Result<Vec<u8>, String> {
    preview::read_bytes(&path)
}

/// Size the preview window to its content. Called by the webview once it
/// knows the file's kind and natural size, so the Rust side can consult the
/// monitor under the cursor and the user's remembered window size.
#[cfg(windows)]
#[tauri::command]
fn preview_resize(
    window: tauri::WebviewWindow,
    app: tauri::AppHandle,
    kind: String,
    natural: Option<preview::natural_size::NaturalSize>,
) -> Result<(), String> {
    let label = window.label().to_string();
    let scale = window.scale_factor().unwrap_or(1.0) as f32;
    let area = monitor_work_area_under_cursor(&window);
    let remembered = remembered_preview_size(&app);
    let rect = preview::window_fit::fit(natural, remembered, &kind, scale, area);
    window
        .set_size(tauri::PhysicalSize::new(rect.width, rect.height))
        .map_err(|error| format!("无法调整预览窗口尺寸：{error}"))?;
    window
        .set_position(tauri::PhysicalPosition::new(rect.x, rect.y))
        .map_err(|error| format!("无法调整预览窗口位置：{error}"))?;
    preview_auto_size_set(
        &label,
        (
            (rect.width as f32 / scale).round() as u32,
            (rect.height as f32 / scale).round() as u32,
        ),
    );
    Ok(())
}

/// Work area of the monitor the cursor is on, falling back to the primary.
#[cfg(windows)]
fn monitor_work_area_under_cursor(window: &tauri::WebviewWindow) -> preview::window_fit::WorkArea {
    use windows_sys::Win32::Foundation::POINT;
    use windows_sys::Win32::Graphics::Gdi::{
        GetMonitorInfoW, MonitorFromPoint, MONITORINFO, MONITOR_DEFAULTTONEAREST,
    };
    use windows_sys::Win32::UI::WindowsAndMessaging::GetCursorPos;
    let mut point = POINT { x: 0, y: 0 };
    unsafe { GetCursorPos(&mut point) };
    let monitor = unsafe { MonitorFromPoint(point, MONITOR_DEFAULTTONEAREST) };
    let mut info = MONITORINFO {
        cbSize: std::mem::size_of::<MONITORINFO>() as u32,
        ..unsafe { std::mem::zeroed() }
    };
    let (left, top, width, height) = if unsafe { GetMonitorInfoW(monitor, &mut info) } != 0 {
        let work = info.rcWork;
        (
            work.left,
            work.top,
            (work.right - work.left).max(1) as u32,
            (work.bottom - work.top).max(1) as u32,
        )
    } else if let Ok(Some(found)) = window.current_monitor() {
        let position = found.position();
        let size = found.size();
        (position.x, position.y, size.width, size.height)
    } else {
        (0, 0, 1920, 1080)
    };
    preview::window_fit::WorkArea {
        left,
        top,
        width,
        height,
    }
}

/// The user's last preview window size, read from settings.
#[cfg(windows)]
fn remembered_preview_size(app: &tauri::AppHandle) -> (u32, u32) {
    use tauri::Manager;
    let store = app.state::<store::Store>();
    let settings = store.settings().unwrap_or_default();
    settings
        .get("preview_window_size")
        .and_then(|value| {
            let (width, height) = value.split_once('x')?;
            let width = width.parse::<u32>().ok()?;
            let height = height.parse::<u32>().ok()?;
            if width >= 320 && height >= 240 {
                Some((width, height))
            } else {
                None
            }
        })
        .unwrap_or((
            preview::window_fit::DEFAULT_WIDTH,
            preview::window_fit::DEFAULT_HEIGHT,
        ))
}

/// Persist the preview window size so the next session opens the same way.
#[cfg(windows)]
fn remember_preview_size(app: &tauri::AppHandle, width: u32, height: u32) {
    use tauri::Manager;
    if width < 320 || height < 240 {
        return;
    }
    let store = app.state::<store::Store>();
    let _ = store.setting("preview_window_size", &format!("{width}x{height}"));
}

/// Hysteresis for window resizing: the webview asks before calling
/// `preview_resize` so same-category walks do not make the window jump.
#[tauri::command]
fn preview_should_resize(
    previous_kind: Option<String>,
    next_kind: String,
    previous_natural: Option<preview::natural_size::NaturalSize>,
    next_natural: Option<preview::natural_size::NaturalSize>,
) -> bool {
    preview::window_fit::should_resize(
        previous_kind.as_deref().unwrap_or(""),
        &next_kind,
        previous_natural,
        next_natural,
    )
}

#[cfg(windows)]
fn preview_is_pinned(label: &str) -> bool {
    PREVIEW_PINNED
        .lock()
        .map(|set| set.contains(label))
        .unwrap_or(false)
}

#[cfg(windows)]
fn set_preview_pinned(label: &str, pinned: bool) {
    if let Ok(mut set) = PREVIEW_PINNED.lock() {
        if pinned {
            set.insert(label.to_string());
        } else {
            set.remove(label);
        }
    }
}

#[cfg(windows)]
fn preview_auto_size_set(label: &str, size: (u32, u32)) {
    if let Ok(mut map) = LAST_AUTO_PREVIEW_SIZE.lock() {
        map.insert(label.to_string(), size);
    }
}

#[cfg(windows)]
fn preview_auto_size_take(label: &str) -> Option<(u32, u32)> {
    LAST_AUTO_PREVIEW_SIZE
        .lock()
        .ok()
        .and_then(|mut map| map.remove(label))
}

/// Persist the window size, hide the preview and drop its asset allow-list.
#[cfg(windows)]
fn hide_preview_window(app: &tauri::AppHandle, label: &str) {
    set_preview_pinned(label, false);
    clear_pending_preview(label);
    if let Some(window) = app.get_webview_window(label) {
        if let (Ok(size), Ok(scale)) = (window.inner_size(), window.scale_factor()) {
            if scale > 0.0 {
                let width = (size.width as f64 / scale).round() as u32;
                let height = (size.height as f64 / scale).round() as u32;
                let remembered = remembered_preview_size(app);
                let auto_size = preview_auto_size_take(label);
                let manually_sized = match auto_size {
                    Some((auto_w, auto_h)) => {
                        width.abs_diff(auto_w) > 2 || height.abs_diff(auto_h) > 2
                    }
                    None => width != remembered.0 || height != remembered.1,
                };
                if manually_sized {
                    remember_preview_size(app, width, height);
                }
            }
        }
        let _ = app.emit_to(label, "preview-hidden", ());
        let _ = window.hide();
    }
    preview::protocol::reset(label);
}

#[tauri::command]
fn preview_close(window: tauri::WebviewWindow, app: tauri::AppHandle) {
    #[cfg(windows)]
    {
        let label = window.label().to_string();
        set_preview_pinned(&label, false);
        if label == "preview" {
            hide_preview_window(&app, &label);
        } else {
            let _ = app.emit_to(&label, "preview-hidden", ());
            preview::protocol::reset(&label);
            preview_auto_size_take(&label);
            clear_pending_preview(&label);
            let _ = window.destroy();
        }
    }
    #[cfg(not(windows))]
    let _ = (window, app);
}

#[cfg(windows)]
#[tauri::command]
fn preview_set_pinned(window: tauri::WebviewWindow, pinned: bool) -> Result<bool, String> {
    let label = window.label().to_string();
    set_preview_pinned(&label, pinned);
    window
        .set_always_on_top(pinned)
        .map_err(|error| format!("无法设置预览窗口置顶状态：{error}"))?;
    if pinned {
        let _ = window.set_focus();
    }
    Ok(pinned)
}
/// Resolve the Explorer selection and hand the result to the preview window
/// (or to the main window until the preview window exists).
#[cfg(windows)]
/// Target waiting for the preview webview to finish mounting. The webview
/// takes it via `preview_take_pending` once its event listener is attached,
/// so a `--preview` launch never loses the request.
#[cfg(windows)]
static PENDING_PREVIEW: std::sync::LazyLock<
    std::sync::Mutex<std::collections::HashMap<String, preview::PreviewTarget>>,
> = std::sync::LazyLock::new(|| std::sync::Mutex::new(std::collections::HashMap::new()));

#[cfg(windows)]
fn set_pending_preview(label: &str, target: preview::PreviewTarget) {
    if let Ok(mut map) = PENDING_PREVIEW.lock() {
        map.insert(label.to_string(), target);
    }
}

#[cfg(windows)]
fn clear_pending_preview(label: &str) {
    if let Ok(mut map) = PENDING_PREVIEW.lock() {
        map.remove(label);
    }
}

#[tauri::command]
fn preview_take_pending(window: tauri::WebviewWindow) -> Option<preview::PreviewTarget> {
    let label = window.label();
    match PENDING_PREVIEW.lock() {
        Ok(mut map) => map.remove(label),
        Err(poisoned) => poisoned.into_inner().remove(label),
    }
}
/// `--preview <path>` lets the app be driven from the command line (and
/// gives us a way to test the preview window without stealing focus).
#[cfg(windows)]
fn preview_path_from_args() -> Option<String> {
    let mut args = std::env::args().skip(1);
    while let Some(arg) = args.next() {
        if arg.eq_ignore_ascii_case("--preview") {
            return args
                .next()
                .filter(|value| std::path::Path::new(value).exists());
        }
    }
    None
}

/// Resolve the Explorer selection and hand the result to the preview window.
#[cfg(windows)]
fn dispatch_preview_request(app: tauri::AppHandle) {
    use windows_sys::Win32::UI::WindowsAndMessaging::GetForegroundWindow;
    let foreground = unsafe { GetForegroundWindow() } as isize;
    tauri::async_runtime::spawn(async move {
        let target =
            tauri::async_runtime::spawn_blocking(move || preview::resolve_target(foreground))
                .await
                .unwrap_or_else(|error| {
                    eprintln!("Preview selection task failed: {error}");
                    None
                });
        match &target {
            Some(found) => eprintln!("Preview target: {} ({})", found.path, found.source),
            None => eprintln!("Preview requested but nothing is selected"),
        }
        let Some(found) = target else {
            // Nothing selected: if a preview window is already open, treat
            // the hotkey as "close"; otherwise stay quiet.
            for label in preview_window_labels(&app) {
                if preview_is_pinned(&label) {
                    continue;
                }
                if let Some(window) = app.get_webview_window(&label) {
                    if window.is_visible().unwrap_or(false) {
                        hide_preview_window(&app, &label);
                    }
                }
            }
            return;
        };
        if let Err(error) = show_preview_window(&app, &found) {
            eprintln!("Preview window failed: {error}");
        }
    });
}

/// Bring the preview window up (or reuse it) and tell it what to show.
#[cfg(windows)]
fn show_preview_window(
    app: &tauri::AppHandle,
    target: &preview::PreviewTarget,
) -> Result<(), String> {
    let window = pick_preview_window(app)?;
    let label = window.label().to_string();
    let was_visible = window.is_visible().unwrap_or(false);
    if !was_visible {
        window
            .show()
            .map_err(|error| format!("无法显示预览窗口：{error}"))?;
    }
    set_preview_pinned(&label, false);
    // Temporarily topmost so a fresh preview appears above any pinned window.
    let _ = window.set_always_on_top(true);
    set_pending_preview(&label, target.clone());
    app.emit_to(
        &label,
        "preview-target",
        serde_json::json!({ "path": target.path, "source": target.source }),
    )
    .map_err(|error| format!("无法通知预览窗口：{error}"))?;
    window
        .set_focus()
        .map_err(|error| format!("无法聚焦预览窗口：{error}"))?;
    #[cfg(debug_assertions)]
    eprintln!("Preview window {label} shown and focused");
    Ok(())
}

#[cfg(windows)]
fn preview_window_labels(app: &tauri::AppHandle) -> Vec<String> {
    use tauri::Manager;
    let mut labels: Vec<String> = app
        .webview_windows()
        .keys()
        .filter(|label| label.as_str() == "preview" || label.starts_with("preview-"))
        .cloned()
        .collect();
    labels.sort();
    labels
}

/// Reuse a hidden/unpinned preview window; when every preview is pinned,
/// create a new window so the pinned one stays untouched.
#[cfg(windows)]
fn pick_preview_window(app: &tauri::AppHandle) -> Result<tauri::WebviewWindow, String> {
    let mut hidden: Option<tauri::WebviewWindow> = None;
    let mut visible: Option<tauri::WebviewWindow> = None;
    for label in preview_window_labels(app) {
        if preview_is_pinned(&label) {
            continue;
        }
        let Some(window) = app.get_webview_window(&label) else {
            continue;
        };
        if window.is_visible().unwrap_or(false) {
            if visible.is_none() {
                visible = Some(window);
            }
        } else if hidden.is_none() {
            hidden = Some(window);
        }
    }
    if let Some(window) = hidden.or(visible) {
        return Ok(window);
    }
    let seq = PREVIEW_WINDOW_SEQ.fetch_add(1, Ordering::AcqRel) + 1;
    let label = format!("preview-{seq}");
    create_preview_window(app, &label)
}

#[cfg(windows)]
fn create_preview_window(
    app: &tauri::AppHandle,
    label: &str,
) -> Result<tauri::WebviewWindow, String> {
    use tauri::{WebviewUrl, WebviewWindowBuilder};
    let window = WebviewWindowBuilder::new(app, label, WebviewUrl::App("preview.html".into()))
        .title("ShineKy 预览")
        .inner_size(860.0, 600.0)
        .min_inner_size(420.0, 300.0)
        .decorations(false)
        .transparent(true)
        .shadow(false)
        .always_on_top(false)
        .skip_taskbar(true)
        .resizable(true)
        .visible(false)
        .build()
        .map_err(|error| format!("无法创建预览窗口：{error}"))?;
    attach_preview_window_handlers(&window, app);
    apply_saved_surface(app, &window);
    Ok(window)
}

#[cfg(windows)]
fn apply_saved_surface(app: &tauri::AppHandle, window: &tauri::WebviewWindow) {
    use tauri::Manager;
    let saved = app.state::<store::Store>().settings().unwrap_or_default();
    let frost = saved.get("frost").map(|v| v == "true").unwrap_or(false);
    let dark = saved.get("theme").map(|v| v == "dark").unwrap_or(false);
    let corner = saved
        .get("corner")
        .and_then(|v| v.parse::<u8>().ok())
        .unwrap_or(65);
    apply_windows_surface(window, frost, dark, corner);
}

#[cfg(windows)]
fn attach_preview_window_handlers(window: &tauri::WebviewWindow, app: &tauri::AppHandle) {
    let label = window.label().to_string();
    let handle = app.clone();
    let _ = window.on_window_event(move |event| {
        if !matches!(event, tauri::WindowEvent::Focused(false)) {
            return;
        }
        if preview_is_pinned(&label) {
            return;
        }
        let label = label.clone();
        let app = handle.clone();
        std::thread::spawn(move || {
            std::thread::sleep(std::time::Duration::from_millis(120));
            if preview_is_pinned(&label) {
                return;
            }
            if let Some(window) = app.get_webview_window(&label) {
                if window_is_foreground(&window) {
                    return;
                }
                let _ = window.set_always_on_top(false);
                if PREVIEW_CLOSE_ON_BLUR.load(Ordering::Acquire)
                    && window.is_visible().unwrap_or(false)
                {
                    #[cfg(debug_assertions)]
                    eprintln!("Preview window {label} auto-hidden after focus loss");
                    hide_preview_window(&app, &label);
                }
            }
        });
    });
}

/// Called from the low-level hook after the preview double-tap resolves.
#[cfg(windows)]
#[tauri::command]
async fn preview_from_selection() -> Result<Option<preview::PreviewTarget>, String> {
    use windows_sys::Win32::UI::WindowsAndMessaging::GetForegroundWindow;
    let foreground = unsafe { GetForegroundWindow() } as isize;
    let target = tauri::async_runtime::spawn_blocking(move || preview::resolve_target(foreground))
        .await
        .map_err(|error| format!("读取选中项线程异常：{error}"))?;
    match &target {
        Some(found) => eprintln!("Preview target: {} ({})", found.path, found.source),
        None => eprintln!("Preview requested but nothing is selected"),
    }
    Ok(target)
}

#[tauri::command]
fn open_dialog_panel_preview(app: tauri::AppHandle) {
    #[cfg(windows)]
    {
        if let Some(window) = app.get_webview_window("dialog_panel") {
            DIALOG_TARGET_HWND.store(0, Ordering::Release);
            let _ = window.center();
            let _ = window.show();
            let _ = window.set_focus();
            DIALOG_PANEL_ACTIVE.store(true, Ordering::Release);
            DIALOG_PANEL_PREVIEW.store(true, Ordering::Release);
            let info = dialog_jump::info();
            let _ = window.emit(
                "dialog-panel-open",
                serde_json::json!({ "jumpMode": false, "autoShown": false, "info": info }),
            );
        }
    }
}
#[tauri::command]
fn list_dialog_quick_folders(state: tauri::State<'_, store::Store>) -> Vec<String> {
    let mut result: Vec<String> = Vec::new();
    let mut seen: std::collections::HashSet<String> = std::collections::HashSet::new();
    let mut push_dir = |candidate: String| {
        let trimmed = candidate.trim().trim_end_matches(['\\', '/']).to_string();
        if trimmed.is_empty() {
            return;
        }
        let key = trimmed.to_lowercase();
        if seen.contains(&key) {
            return;
        }
        if std::path::Path::new(&trimmed).is_dir() {
            seen.insert(key);
            result.push(trimmed);
        }
    };

    #[cfg(windows)]
    for dir in dialog_jump::list_open_explorer_folders() {
        push_dir(dir);
    }
    if let Ok(items) = state.list() {
        for item in items {
            if item.kind == "文件夹" {
                push_dir(item.target);
            }
        }
    }
    if let Ok(profile) = std::env::var("USERPROFILE") {
        for sub in ["Desktop", "Documents", "Downloads"] {
            push_dir(format!("{profile}\\{sub}"));
        }
    }
    result
}
#[tauri::command]
fn get_dialog_info() -> serde_json::Value {
    #[cfg(windows)]
    {
        let target =
            DIALOG_TARGET_HWND.load(Ordering::Acquire) as windows_sys::Win32::Foundation::HWND;
        if !target.is_null() && dialog_jump::is_valid_visible_window(target) {
            return serde_json::to_value(dialog_jump::info_for(target))
                .unwrap_or(serde_json::Value::Null);
        }
    }
    serde_json::to_value(dialog_jump::info()).unwrap_or(serde_json::Value::Null)
}

/// Remember a folder the user just jumped into.
///
/// Every successful jump goes through here, including the automatic ones, so
/// the panel's "recent" list matches what actually happened instead of only
/// what was typed into its search box. The list is capped by the configured
/// `recentFolders` setting (default 10).
#[cfg(windows)]
fn record_recent_folder(path: &str) {
    use tauri::Manager;
    let trimmed = path.trim();
    if trimmed.is_empty() {
        return;
    }
    let Some(app) = SHORTCUT_APP.get() else {
        return;
    };
    let state = app.state::<store::Store>();
    let settings = state.settings().ok();
    let limit = settings
        .as_ref()
        .and_then(|map| map.get("dialog_jump").cloned())
        .and_then(|raw| {
            serde_json::from_str::<serde_json::Value>(&raw)
                .ok()
                .and_then(|value| value.get("recentFolders").and_then(|n| n.as_u64()))
        })
        .map(|n| (n as usize).clamp(1, 50))
        .unwrap_or(10);
    let raw = settings
        .as_ref()
        .and_then(|map| map.get("dialog_recent").cloned())
        .unwrap_or_default();
    let now_ms = std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .map(|d| d.as_millis() as i64)
        .unwrap_or(0);
    let next = dialog_jump::push_recent_folder(&raw, trimmed, now_ms, limit);
    let _ = state.setting("dialog_recent", &next);
}

#[tauri::command]
fn jump_dialog_to_folder(path: String, elevated_allowed: bool) -> serde_json::Value {
    let valid = {
        let b = path.as_bytes();
        (b.len() >= 3 && b[1] == b':' && (b[2] == b'\\' || b[2] == b'/'))
            || path.starts_with("\\\\")
    };
    if !valid {
        return serde_json::json!({
            "ok": false,
            "message": "请输入有效的本地或网络路径（如 D:\\Workspace 或 \\\\server\\share）",
            "strategy": "unknown",
            "windowTitle": "",
            "appliedPath": "",
            "requiresConfirmation": false
        });
    }
    #[cfg(windows)]
    let result = {
        let target =
            DIALOG_TARGET_HWND.load(Ordering::Acquire) as windows_sys::Win32::Foundation::HWND;
        let res = if !target.is_null() {
            dialog_jump::jump_to(target, &path, elevated_allowed)
        } else {
            dialog_jump::jump(&path, elevated_allowed)
        };
        if res.ok && !target.is_null() {
            dialog_jump::refocus(target);
        }
        res
    };
    #[cfg(not(windows))]
    let result = dialog_jump::jump(&path, elevated_allowed);
    #[cfg(windows)]
    if result.ok {
        let applied = if result.applied_path.is_empty() {
            path.clone()
        } else {
            result.applied_path.clone()
        };
        record_recent_folder(&applied);
    }
    serde_json::to_value(result).unwrap_or(serde_json::Value::Null)
}
#[tauri::command]
fn refocus_dialog_window() {
    #[cfg(windows)]
    {
        let hwnd = DIALOG_TARGET_HWND.load(Ordering::Acquire);
        if hwnd != 0 {
            dialog_jump::refocus(hwnd as windows_sys::Win32::Foundation::HWND);
        }
    }
}
#[tauri::command]
fn close_dialog_panel(app: tauri::AppHandle) {
    #[cfg(windows)]
    {
        let target = DIALOG_TARGET_HWND.load(Ordering::Acquire);
        if target != 0 {
            DIALOG_PANEL_DISMISSED_FOR.store(target, Ordering::Release);
        }
        hide_dialog_panel(&app);
        refocus_dialog_window();
    }
}
#[tauri::command]
fn open_dialog_panel_settings(app: tauri::AppHandle) {
    #[cfg(windows)]
    hide_dialog_panel(&app);
    if let Some(window) = app.get_webview_window("main") {
        let _ = window.emit("open-settings-tab", 11usize);
    }
    restore(&app);
}
#[tauri::command]
fn settings_get(
    state: tauri::State<'_, store::Store>,
) -> Result<std::collections::HashMap<String, String>, String> {
    state.settings()
}
#[tauri::command]
fn settings_set(
    key: String,
    value: String,
    state: tauri::State<'_, store::Store>,
    app: tauri::AppHandle,
) -> Result<(), String> {
    state.setting(&key, &value)?;
    #[cfg(windows)]
    match key.as_str() {
        "shortcuts" => update_shortcut_bindings(value)?,
        "dialog_jump" => update_dialog_watcher_config(&value),
        "main_auto_hide_on_blur" => {
            MAIN_AUTO_HIDE_ON_BLUR.store(value == "true", Ordering::Release)
        }
        "preview_close_on_blur" => PREVIEW_CLOSE_ON_BLUR.store(value == "true", Ordering::Release),
        _ => {}
    }
    #[cfg(windows)]
    if key == "ui_language" {
        rebuild_tray_menu(&app);
    }
    if matches!(
        key.as_str(),
        "dialog_jump"
            | "dialog_favorites"
            | "dialog_recent"
            | "theme"
            | "skin"
            | "ui_language"
            | "frost"
            | "corner"
            | "opacity"
    ) {
        let _ = app.emit_to("dialog_panel", "dialog-panel-settings-updated", ());
    }
    Ok(())
}
fn valid_url(t: &str) -> bool {
    url::Url::parse(t)
        .map(|u| {
            (u.scheme() == "http" || u.scheme() == "https")
                && u.host().is_some()
                && u.username().is_empty()
                && u.password().is_none()
        })
        .unwrap_or(false)
}
fn validate(target: &str) -> Result<(), String> {
    if target.len() > 4096 || target.chars().any(char::is_control) {
        return Err("路径无效或超过长度限制".into());
    }
    let path = std::path::Path::new(target);
    if path.is_absolute() && path.exists() {
        return Ok(());
    }
    if valid_url(target) {
        return Ok(());
    }
    Err("请选择现存的文件、文件夹或有效 HTTP(S) 网址".into())
}
fn launch(target: &str) -> Result<(), String> {
    validate(target)?;
    if target.len() > 4096 {
        return Err("路径过长".into());
    }
    if target.starts_with("https://") || target.starts_with("http://") {
        return open::that(target).map_err(|e| format!("无法打开网址：{e}"));
    }
    let p = std::path::Path::new(target);
    if !p.exists() {
        return Err(format!("目标不存在：{target}"));
    }
    if p.is_dir() {
        return open::that(p).map_err(|e| format!("无法打开文件夹：{e}"));
    }
    open::that(p).map_err(|e| format!("无法打开文件：{e}"))
}
fn restore(app: &tauri::AppHandle) {
    if let Some(quick) = app.get_webview_window("quick_search") {
        let _ = quick.hide();
        let _ = quick.emit("quick-search-dismiss", ());
    }
    #[cfg(windows)]
    QUICK_SEARCH_ACTIVE.store(false, Ordering::Release);
    if let Some(w) = app.get_webview_window("main") {
        let _ = w.unminimize();
        let _ = w.show();
        force_foreground(&w);
    }
}
#[cfg(windows)]
fn force_foreground(window: &tauri::WebviewWindow) {
    use windows_sys::Win32::Foundation::HWND;
    use windows_sys::Win32::UI::Input::KeyboardAndMouse::{keybd_event, GetAsyncKeyState};
    use windows_sys::Win32::UI::WindowsAndMessaging::{
        BringWindowToTop, GetForegroundWindow, GetWindowThreadProcessId, SetForegroundWindow,
    };

    const VK_SHIFT: u8 = 0x10;
    const KEYEVENTF_KEYUP: u32 = 0x0002;

    let Ok(hwnd) = window.hwnd() else {
        let _ = window.set_focus();
        return;
    };
    let hwnd = hwnd.0 as HWND;
    unsafe {
        let fg = GetForegroundWindow();
        if fg == hwnd {
            return;
        }
        let window_thread = GetWindowThreadProcessId(hwnd, std::ptr::null_mut());
        let fg_thread = if fg.is_null() {
            0
        } else {
            GetWindowThreadProcessId(fg, std::ptr::null_mut())
        };
        // Attach the window's own thread (not the caller's — that was the
        // original bug) to the foreground thread so the request is allowed.
        if window_thread != 0 && fg_thread != 0 && window_thread != fg_thread {
            if windows_sys::Win32::System::Threading::AttachThreadInput(window_thread, fg_thread, 1)
                != 0
            {
                let _ = BringWindowToTop(hwnd);
                let _ = SetForegroundWindow(hwnd);
                let _ = windows_sys::Win32::System::Threading::AttachThreadInput(
                    window_thread,
                    fg_thread,
                    0,
                );
            }
        }
        // A background process may only take the foreground after receiving
        // the last input event; a released Shift press satisfies that cheaply.
        let _ = GetAsyncKeyState(VK_SHIFT as i32);
        keybd_event(VK_SHIFT, 0, 0, 0);
        keybd_event(VK_SHIFT, 0, KEYEVENTF_KEYUP, 0);
        let _ = BringWindowToTop(hwnd);
        if SetForegroundWindow(hwnd) == 0 {
            // Still refused: a momentary always-on-top lifts the window above
            // whatever holds the foreground, and clearing the flag right after
            // leaves it in place without pinning it.
            let was_on_top = window.is_always_on_top().unwrap_or(false);
            let _ = window.set_always_on_top(true);
            let _ = window.set_always_on_top(was_on_top);
            let _ = SetForegroundWindow(hwnd);
        }
    }
    let _ = window.set_focus();
}
#[cfg(not(windows))]
fn force_foreground(window: &tauri::WebviewWindow) {
    let _ = window.set_focus();
}
fn main() {
    let db = store::Store::open().expect("无法初始化 ShineKy 本地数据库");
    #[cfg(windows)]
    {
        let saved_settings = db.settings().unwrap_or_default();
        let bindings = saved_settings
            .get("shortcuts")
            .cloned()
            .and_then(|value| serde_json::from_str::<ShortcutBindings>(&value).ok())
            .unwrap_or_default();
        let _ = SHORTCUT_BINDINGS.set(std::sync::RwLock::new(bindings));
        update_dialog_watcher_config(
            saved_settings
                .get("dialog_jump")
                .map(String::as_str)
                .unwrap_or(""),
        );
        MAIN_AUTO_HIDE_ON_BLUR.store(
            saved_settings
                .get("main_auto_hide_on_blur")
                .map(|v| v == "true")
                .unwrap_or(false),
            Ordering::Release,
        );
        PREVIEW_CLOSE_ON_BLUR.store(
            saved_settings
                .get("preview_close_on_blur")
                .map(|v| v == "true")
                .unwrap_or(true),
            Ordering::Release,
        );
    }
    tauri::Builder::default()
        .register_uri_scheme_protocol("preview-asset", |ctx, request| {
            preview::protocol::handle(ctx.webview_label(), &request)
        })
        .register_uri_scheme_protocol("ext-asset", |_ctx, request| {
            // http://ext-asset.localhost/<pkg>/<version>/<rel>  or  /_shared/<sdk|vue>/<file>
            let path = request.uri().path().to_string();
            let segments: Vec<&str> = path.trim_start_matches('/').split('/').collect();
            let served = match segments.as_slice() {
                ["_shared", which, file] => serve_shared(which, file),
                [pkg, version, rest @ ..] if !rest.is_empty() => {
                    store_commands::serve_asset(pkg, version, &rest.join("/"))
                }
                _ => Err("非法路径".to_string()),
            };
            match served {
                Ok((bytes, mime)) => tauri::http::Response::builder()
                    .status(200)
                    .header("Content-Type", mime)
                    .header("Cache-Control", "public, max-age=31536000, immutable")
                    // Module scripts are fetched cross-origin (app origin vs.
                    // ext-asset.localhost); without this WebView2 blocks the
                    // dynamic import with "Failed to fetch dynamically imported
                    // module".
                    .header("Access-Control-Allow-Origin", "*")
                    .body(bytes)
                    .unwrap(),
                Err(msg) => tauri::http::Response::builder()
                    .status(404)
                    .header("Content-Type", "text/plain; charset=utf-8")
                    .header("Access-Control-Allow-Origin", "*")
                    .body(msg.into_bytes())
                    .unwrap(),
            }
        })
        .plugin(tauri_plugin_single_instance::init(|app, _, _| {
            restore(app);
        }))
        .manage(db)
        .setup(|app| {
            use tauri::{
                menu::{Menu, MenuItem},
                tray::{MouseButton, MouseButtonState, TrayIconBuilder, TrayIconEvent},
            };
            // Guard against a build that still points at the Vite dev server.
            //
            // `tauri build` replaces `devUrl` with the embedded `frontendDist`,
            // but a bare `cargo build --release` leaves `devUrl` in place, so
            // the app opens `http://127.0.0.1:1420` and shows "connection
            // refused" on a machine that is not running Vite.
            //
            // A refused connection never fires a page-load event, so the only
            // reliable signal is time: poll the webview's URL for ~10s and, if
            // it never reaches the bundled origin, navigate there by absolute
            // URL. A healthy build returns on the first poll and never
            // redirects.
            //
            // This cannot rescue a build that has no embedded frontend at all
            // (a bare `cargo build --release`); `scripts/verify-bundle.mjs`
            // exists to stop that from shipping. It covers the other case: a
            // correctly bundled build whose window was pointed somewhere else.
            //
            // Only the release path is guarded: in a real dev build the dev
            // server is the intended target.
            #[cfg(not(debug_assertions))]
            {
                let handle = app.handle().clone();
                std::thread::spawn(move || {
                    for _ in 0..40 {
                        std::thread::sleep(std::time::Duration::from_millis(250));
                        let Some(main) = handle.get_webview_window("main") else {
                            return;
                        };
                        let url = main.url().map(|u| u.to_string()).unwrap_or_default();
                        let embedded = url.starts_with("tauri://")
                            || url.starts_with("http://tauri.localhost")
                            || url.starts_with("https://tauri.localhost");
                        if embedded {
                            return;
                        }
                    }
                    let Some(main) = handle.get_webview_window("main") else {
                        return;
                    };
                    eprintln!("shineky: bundled assets did not load in time; redirecting to the embedded origin");
                    // Absolute, because a relative URL would resolve against the
                    // very devUrl we are trying to escape.
                    let _ = main.eval(
                        "window.location.replace('http://tauri.localhost/index.html');",
                    );
                });
                // The window is created hidden and is normally revealed by the
                // frontend once its first paint is ready. If that never happens
                // (a frontend exception before `reveal_main_window`, or a failed
                // asset load) the user would be left with a process that seems to
                // do nothing. After a generous grace period, show whatever is
                // there — a visible broken window is recoverable, an invisible
                // one is not.
                let handle = app.handle().clone();
                std::thread::spawn(move || {
                    std::thread::sleep(std::time::Duration::from_secs(8));
                    let start_hidden = handle
                        .state::<store::Store>()
                        .settings()
                        .unwrap_or_default()
                        .get("start_hidden")
                        .map(|v| v == "true")
                        .unwrap_or(false);
                    if start_hidden {
                        return;
                    }
                    if let Some(main) = handle.get_webview_window("main") {
                        if !main.is_visible().unwrap_or(true) {
                            eprintln!("shineky: main window was never revealed; showing it as a fallback");
                            let _ = main.show();
                        }
                    }
                });
            }
            #[cfg(windows)]
            {
                // Hide the main window when it loses focus, if the user turned
                // that on. Debounced because focus can flicker briefly when a
                // dialog or another ShineKy window takes over.
                if let Some(main) = app.get_webview_window("main") {
                    let handle = app.handle().clone();
                    let _ = main.on_window_event(move |event| {
                        if !matches!(event, tauri::WindowEvent::Focused(false)) {
                            return;
                        }
                        if !MAIN_AUTO_HIDE_ON_BLUR.load(Ordering::Acquire) {
                            return;
                        }
                        let app = handle.clone();
                        std::thread::spawn(move || {
                            std::thread::sleep(std::time::Duration::from_millis(120));
                            // The switch is the only rule: when it is on, the
                            // launcher hides whenever it is no longer in front,
                            // no matter which window took focus — a tool
                            // window is independent and must not change that.
                            if let Some(w) = app.get_webview_window("main") {
                                if !window_is_foreground(&w) {
                                    let _ = w.hide();
                                }
                            }
                        });
                    });
                }
            }
            let initial_language = app
                .state::<store::Store>()
                .settings()
                .unwrap_or_default()
                .get("ui_language")
                .cloned()
                .unwrap_or_else(|| "system".into());
            let labels = tray_labels(&initial_language);
            let show = MenuItem::with_id(app, "show", labels.show, true, None::<&str>)?;
            let settings = MenuItem::with_id(app, "settings", labels.settings, true, None::<&str>)?;
            let quit = MenuItem::with_id(app, "quit", labels.quit, true, None::<&str>)?;
            let menu = Menu::with_items(app, &[&show, &settings, &quit])?;
            TrayIconBuilder::with_id("main-tray")
                .tooltip(labels.tooltip)
                .icon(
                    app.default_window_icon()
                        .cloned()
                        .ok_or("缺少默认窗口图标")?,
                )
                .menu(&menu)
                .show_menu_on_left_click(false)
                .on_menu_event(|app, e| match e.id.as_ref() {
                    "quit" => app.exit(0),
                    "settings" => {
                        if let Some(window) = app.get_webview_window("main") {
                            let _ = window.emit("tray-open-settings", ());
                        }
                        restore(app)
                    }
                    _ => {
                        if let Some(window) = app.get_webview_window("main") {
                            let _ = window.emit("tray-open-main", ());
                        }
                        restore(app)
                    }
                })
                .on_tray_icon_event(|tray, e| {
                    if matches!(
                        e,
                        TrayIconEvent::Click {
                            button: MouseButton::Left,
                            button_state: MouseButtonState::Up,
                            ..
                        }
                    ) {
                        if let Some(window) = tray.app_handle().get_webview_window("main") {
                            let _ = window.emit("tray-open-main", ());
                        }
                        restore(tray.app_handle())
                    }
                })
                .build(app)?;
            #[cfg(windows)]
            {
                let saved = app.state::<store::Store>().settings().unwrap_or_default();
                let frost = saved.get("frost").map(|v| v == "true").unwrap_or(false);
                let dark = saved.get("theme").map(|v| v == "dark").unwrap_or(false);
                let corner = saved
                    .get("corner")
                    .and_then(|v| v.parse::<u8>().ok())
                    .unwrap_or(65);
                for window in [
                    app.get_webview_window("main"),
                    app.get_webview_window("quick_search"),
                    app.get_webview_window("dialog_panel"),
                    app.get_webview_window("preview"),
                ]
                .into_iter()
                .flatten()
                {
                    apply_windows_surface(&window, frost, dark, corner);
                }

                if let Some(preview) = app.get_webview_window("preview") {
                    attach_preview_window_handlers(&preview, app.handle());
                }
            }
            #[cfg(windows)]
            match ShortcutHook::install(app.handle()) {
                Ok(hook) => {
                    app.manage(hook);
                }
                Err(error) => {
                    eprintln!("{error}");
                    app.handle().emit("quick-search-shortcut-error", error)?;
                }
            }
            #[cfg(windows)]
            start_dialog_watcher(app.handle().clone());
            #[cfg(windows)]
            if let Some(preview_path) = preview_path_from_args() {
                let handle = app.handle().clone();
                tauri::async_runtime::spawn(async move {
                    let target = preview::PreviewTarget {
                        path: preview_path.clone(),
                        folder: String::new(),
                        is_dir: std::path::Path::new(&preview_path).is_dir(),
                        source: "explorer",
                    };
                    if let Err(error) = show_preview_window(&handle, &target) {
                        eprintln!("Preview window failed: {error}");
                    }
                });
            }
            Ok(())
        })
        .invoke_handler(tauri::generate_handler![
            list_items,
            add_item,
            update_item,
            list_icon_candidates,
            pick_custom_icon,
            pick_cover_image,
            fetch_website_meta,
            scan_local_icon_dirs,
            load_local_icon_data,
            withicons_meta,
            query_withicons,
            check_for_updates,
            download_and_apply_update,
            add_dropped_paths,
            reveal_in_explorer,
            get_data_dir,
            open_data_dir,
            rename_category,
            reassign_category,
            reorder_items,
            check_invalid_items,
            backup_commands::backup_export,
            backup_commands::backup_probe,
            backup_commands::pick_backup_file,
            backup_commands::backup_restore,
            webdav_commands::webdav_status,
            webdav_commands::webdav_save,
            webdav_commands::webdav_test,
            webdav_commands::webdav_list,
            webdav_commands::webdav_upload_backup,
            webdav_commands::webdav_download_restore,
            webdav_commands::webdav_delete,
            store_commands::store_installed,
            store_commands::store_fetch_catalog,
            store_commands::store_catalog,
            store_commands::store_download,
            store_commands::store_install,
            store_commands::store_uninstall,
            store_commands::store_place_tools,
            store_commands::store_verify_all,
            store_commands::store_open_dir,
            store_commands::pick_skpack,
            store_commands::open_tool_window,
            store_commands::take_tool_target,
            pockets::pocket_create,
            pockets::pocket_create_at,
            pockets::pocket_list,
            pockets::pocket_entries,
            pockets::pocket_add,
            pockets::pocket_remove,
            pockets::pocket_reorder,
            pockets::pocket_dissolve,
            pockets::pocket_move_out,
            pockets::pocket_member_ids,
            pockets::pocket_add_to_category,
            detect_browsers,
            open_web_url,
            search_everything,
            search_dialog_folders,
            open_local_path,
            run_as_admin,
            open_with_dialog,
            show_explorer_context_menu,
            create_desktop_shortcut,
            exit_app,
            hide_main_window,
            reveal_main_window,
            run_terminal_command,
            test_proxy_connection,
            get_autostart,
            set_autostart,
            apply_window_appearance,
            remove_item,
            launch_item,
            choose_target,
            choose_folder,
            settings_get,
            settings_set,
            list_dialog_quick_folders,
            get_dialog_info,
            jump_dialog_to_folder,
            preview_from_selection,
            preview_open,
            preview_list_dir,
            preview_list_archive,
            preview_read_text,
            preview_read_bytes,
            preview_resize,
            preview_should_resize,
            preview_close,
            preview_take_pending,
            preview_set_pinned,
            open_dialog_panel_preview,
            refocus_dialog_window,
            close_dialog_panel,
            open_dialog_panel_settings,
            set_shortcut_recording,
            set_quick_search_active,
            set_quick_search_source,
            update_shortcut_bindings
        ])
        .run(tauri::generate_context!())
        .expect("ShineKy 启动失败")
}

#[cfg(test)]
mod drop_import_tests {
    use super::*;
    use tauri::Emitter;

    #[test]
    fn imports_files_folders_lnk_and_url_shortcuts_without_duplicates() {
        let tmp = tempfile::tempdir().unwrap();
        let db_path = tmp.path().join("drop.db");
        let file_path = tmp.path().join("工作笔记.txt");
        let folder_path = tmp.path().join("项目资料");
        let lnk_path = tmp.path().join("Visual Studio Code.lnk");
        let url_path = tmp.path().join("闪启文档.url");

        std::fs::write(&file_path, b"hello").unwrap();
        std::fs::create_dir(&folder_path).unwrap();
        std::fs::write(&lnk_path, b"dummy shortcut bytes").unwrap();
        std::fs::write(
            &url_path,
            "[InternetShortcut]\r\nURL=https://dawnlauncher.com/zh-cn/guide\r\n",
        )
        .unwrap();

        let store = store::Store::at(db_path).unwrap();
        let paths = vec![
            file_path.to_string_lossy().into_owned(),
            folder_path.to_string_lossy().into_owned(),
            lnk_path.to_string_lossy().into_owned(),
            url_path.to_string_lossy().into_owned(),
            file_path.to_string_lossy().into_owned(),
        ];
        let imported = import_dropped_paths_into(&paths, "最近使用", &store).unwrap();
        assert_eq!(imported.added.len(), 4);
        assert_eq!(imported.skipped_duplicates, 1);
        assert!(imported.failed.is_empty());

        assert_eq!(imported.added[0].name, "工作笔记");
        assert_eq!(imported.added[0].kind, "文件");
        assert_eq!(imported.added[0].category, "常用收藏");
        assert_eq!(imported.added[1].name, "项目资料");
        assert_eq!(imported.added[1].kind, "文件夹");
        assert_eq!(imported.added[2].name, "Visual Studio Code");
        assert_eq!(imported.added[2].kind, "文件");
        assert_eq!(imported.added[3].name, "闪启文档");
        assert_eq!(imported.added[3].kind, "网址");
        assert_eq!(
            imported.added[3].target,
            "https://dawnlauncher.com/zh-cn/guide"
        );
    }

    #[test]
    fn expands_custom_env_vars_in_paths() {
        let custom = vec![EnvVarEntry {
            key: "WORK".into(),
            value: r"D:\Workspace".into(),
        }];
        assert_eq!(
            expand_env_vars_with_list(r"%WORK%\ShineKy\notes.txt", &custom),
            r"D:\Workspace\ShineKy\notes.txt"
        );
        assert_eq!(
            expand_env_vars_with_list(r"%work%\sub", &custom),
            r"D:\Workspace\sub"
        );
        assert_eq!(
            expand_env_vars_with_list(r"%UNKNOWN_SHINEKY_VAR%\a.txt", &custom),
            r"%UNKNOWN_SHINEKY_VAR%\a.txt"
        );
    }

    #[test]
    fn validates_terminal_commands_strictly() {
        assert!(validate_terminal_command("").is_err());
        assert!(validate_terminal_command("   ").is_err());
        assert!(validate_terminal_command("echo hi\ncalc").is_err());
        assert_eq!(
            validate_terminal_command("  ipconfig /all  ").unwrap(),
            "ipconfig /all"
        );
    }
}
