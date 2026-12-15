// ShineKy (闪启) - Windows Quick Launcher
// Copyright (C) 2026 Wendell Dai
// SPDX-License-Identifier: GPL-3.0-only

//! Read the items the user currently has selected in File Explorer or on
//! the desktop. This is the input side of the preview feature: the hotkey
//! tells us *when*, this module tells us *what*.
//!
//! Design notes (independently implemented; the Win32 behaviour was
//! cross-checked against public write-ups of the same API):
//!
//! * `IShellWindows` registers one entry per Explorer *tab* (`ShellTabWindowClass`),
//!   not per top-level frame. Matching therefore compares the root ancestor
//!   of each candidate against the foreground root.
//! * A window may own several tabs. The visible tab is the active one, so
//!   candidates are sorted with visible ones first and tried in order until
//!   one yields a non-empty selection.
//! * An empty selection is reported through `S_FALSE` or
//!   `ERROR_NOT_FOUND`; it is a normal outcome, not an error.
//! * The desktop is not reliably present in the `IShellWindows` collection.
//!   When the foreground is `Progman` / `WorkerW` it is located with
//!   `FindWindowSW(SWC_DESKTOP)` instead, with a few retries because that
//!   call intermittently reports success with a null out-pointer.
//! * All shell COM calls run on one dedicated STA thread. Calling from a
//!   thread-pool thread silently yields empty results due to apartment
//!   marshalling.

use serde::Serialize;

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Selection {
    pub folder: String,
    pub items: Vec<String>,
    pub source: &'static str,
}

#[cfg(windows)]
mod win {
    use super::Selection;
    use std::sync::mpsc::{channel, Receiver, Sender};
    use windows::core::{Interface, GUID, PCWSTR};
    use windows::Win32::Foundation::HWND;
    use windows::Win32::System::Com::{
        CoCreateInstance, CoInitializeEx, CoTaskMemFree, CLSCTX_LOCAL_SERVER,
        COINIT_APARTMENTTHREADED,
    };
    use windows::Win32::System::Variant::VARIANT;
    use windows::Win32::UI::Shell::SIGDN_FILESYSPATH;
    use windows::Win32::UI::Shell::{
        IFolderView2, IShellBrowser, IShellItem, IShellItemArray, IShellWindows, SWC_DESKTOP,
        SWFO_NEEDDISPATCH,
    };
    use windows::Win32::UI::WindowsAndMessaging::{
        GetAncestor, GetClassNameW, IsWindowVisible, GA_ROOT,
    };

    // Not exported by the `windows` crate; values are from the public SDK headers.
    const CLSID_SHELL_WINDOWS: GUID = GUID::from_u128(0x9BA05972_F6A8_11CF_A442_00A0C90A8F39);
    const SID_SHELL_BROWSER: GUID = GUID::from_u128(0x000214E2_0000_0000_C000_000000000046);

    enum Request {
        Selection {
            hwnd: isize,
            reply: Sender<Option<Selection>>,
        },
    }

    static SENDER: std::sync::OnceLock<Sender<Request>> = std::sync::OnceLock::new();

    pub fn selected_items(foreground: isize) -> Option<Selection> {
        let sender = SENDER.get_or_init(spawn_sta_thread);
        let (reply, receiver) = channel();
        sender
            .send(Request::Selection {
                hwnd: foreground,
                reply,
            })
            .ok()?;
        receiver.recv().ok().flatten()
    }

    fn spawn_sta_thread() -> Sender<Request> {
        let (sender, receiver): (Sender<Request>, Receiver<Request>) = channel();
        std::thread::Builder::new()
            .name("shell-selection".into())
            .spawn(move || {
                let _apartment = unsafe { CoInitializeEx(None, COINIT_APARTMENTTHREADED) };
                let shell_windows: Option<IShellWindows> = unsafe {
                    CoCreateInstance(&CLSID_SHELL_WINDOWS, None, CLSCTX_LOCAL_SERVER).ok()
                };
                while let Ok(request) = receiver.recv() {
                    match request {
                        Request::Selection { hwnd, reply } => {
                            let result = shell_windows
                                .as_ref()
                                .and_then(|windows| selection_for(windows, hwnd));
                            let _ = reply.send(result);
                        }
                    }
                }
            })
            .expect("failed to spawn shell selection thread");
        sender
    }

    fn root_of(hwnd: HWND) -> HWND {
        if hwnd.is_invalid() {
            return hwnd;
        }
        let root = unsafe { GetAncestor(hwnd, GA_ROOT) };
        if root.is_invalid() {
            hwnd
        } else {
            root
        }
    }

    fn class_of(hwnd: HWND) -> String {
        let mut buffer = [0u16; 64];
        let len = unsafe { GetClassNameW(hwnd, &mut buffer) } as usize;
        String::from_utf16_lossy(&buffer[..len.min(buffer.len())])
    }

    fn is_desktop_root(hwnd: HWND) -> bool {
        matches!(class_of(root_of(hwnd)).as_str(), "Progman" | "WorkerW")
    }

    fn selection_for(shell_windows: &IShellWindows, foreground: isize) -> Option<Selection> {
        let foreground = HWND(foreground as *mut _);
        if foreground.is_invalid() {
            return None;
        }
        if is_desktop_root(foreground) {
            return desktop_selection(shell_windows);
        }
        explorer_selection(shell_windows, foreground)
    }

    fn selection_from_browser(browser: &IShellBrowser) -> Option<(String, Vec<String>)> {
        let view = unsafe { browser.QueryActiveShellView() }.ok()?;
        let folder_view: IFolderView2 = view.cast().ok()?;
        let array: IShellItemArray = unsafe { folder_view.GetSelection(false) }.ok()?;
        let count = unsafe { array.GetCount() }.unwrap_or(0);
        if count == 0 {
            return None;
        }
        let mut items = Vec::with_capacity(count.min(64) as usize);
        for index in 0..count {
            let Ok(item) = (unsafe { array.GetItemAt(index) }) else {
                continue;
            };
            if let Some(path) = file_system_path(&item) {
                items.push(path);
            }
        }
        if items.is_empty() {
            return None;
        }
        let folder = unsafe { folder_view.GetFolder::<IShellItem>() }
            .ok()
            .and_then(|folder| file_system_path(&folder))
            .unwrap_or_default();
        Some((folder, items))
    }

    fn file_system_path(item: &IShellItem) -> Option<String> {
        let ptr = unsafe { item.GetDisplayName(SIGDN_FILESYSPATH) }.ok()?;
        if ptr.is_null() {
            return None;
        }
        let wide = unsafe { PCWSTR(ptr.0).to_string() }.ok()?;
        unsafe { CoTaskMemFree(Some(ptr.0 as *const _)) };
        let path = wide.trim().to_string();
        if path.is_empty() {
            None
        } else {
            Some(path)
        }
    }

    fn explorer_selection(shell_windows: &IShellWindows, foreground: HWND) -> Option<Selection> {
        let foreground_root = root_of(foreground);
        let count = unsafe { shell_windows.Count() }.unwrap_or(0);
        let mut candidates: Vec<(bool, bool, IShellBrowser)> = Vec::new();
        for index in 0..count {
            let Ok(dispatch) = (unsafe { shell_windows.Item(&VARIANT::from(index)) }) else {
                continue;
            };
            let Ok(service) = dispatch.cast::<windows::Win32::System::Com::IServiceProvider>()
            else {
                continue;
            };
            let Ok(browser) =
                (unsafe { service.QueryService::<IShellBrowser>(&SID_SHELL_BROWSER) })
            else {
                continue;
            };
            let Ok(tab_hwnd) = (unsafe { browser.GetWindow() }) else {
                continue;
            };
            let exact = tab_hwnd == foreground;
            let same_root = !exact && root_of(tab_hwnd) == foreground_root;
            if !exact && !same_root {
                continue;
            }
            let visible = unsafe { IsWindowVisible(tab_hwnd) }.as_bool();
            candidates.push((exact, visible, browser));
        }
        // Exact hits first, then visible tabs, then the rest.
        candidates.sort_by(|a, b| {
            let (a_exact, a_visible, _) = a;
            let (b_exact, b_visible, _) = b;
            b_exact.cmp(a_exact).then_with(|| b_visible.cmp(a_visible))
        });
        for (_, _, browser) in &candidates {
            if let Some((folder, items)) = selection_from_browser(browser) {
                return Some(Selection {
                    folder,
                    items,
                    source: "explorer",
                });
            }
        }
        None
    }

    fn desktop_selection(shell_windows: &IShellWindows) -> Option<Selection> {
        // FindWindowSW occasionally reports S_OK with a null pointer, so try a
        // few times before giving up.
        for attempt in 0..3 {
            if attempt > 0 {
                std::thread::sleep(std::time::Duration::from_millis(15));
            }
            let mut hwnd_out: i32 = 0;
            let empty = VARIANT::default();
            let Ok(dispatch) = (unsafe {
                shell_windows.FindWindowSW(
                    &empty,
                    &empty,
                    SWC_DESKTOP,
                    &mut hwnd_out,
                    SWFO_NEEDDISPATCH,
                )
            }) else {
                continue;
            };
            let Ok(service) = dispatch.cast::<windows::Win32::System::Com::IServiceProvider>()
            else {
                continue;
            };
            let Ok(browser) =
                (unsafe { service.QueryService::<IShellBrowser>(&SID_SHELL_BROWSER) })
            else {
                continue;
            };
            if let Some((folder, items)) = selection_from_browser(&browser) {
                return Some(Selection {
                    folder: if folder.is_empty() {
                        desktop_directory()
                    } else {
                        folder
                    },
                    items,
                    source: "desktop",
                });
            }
            return None;
        }
        None
    }

    fn desktop_directory() -> String {
        std::env::var("USERPROFILE")
            .map(|profile| std::path::Path::new(&profile).join("Desktop"))
            .map(|path| path.to_string_lossy().into_owned())
            .unwrap_or_default()
    }
}

#[cfg(windows)]
pub use win::selected_items;

/// Ask which path the user has selected in the foreground Explorer window.
/// Returns `None` when there is no selection, the foreground is not Explorer
/// or the desktop, or the shell rejects the request.
#[cfg(not(windows))]
pub fn selected_items(_foreground: isize) -> Option<Selection> {
    None
}
