// ShineKy (闪启) - Windows Quick Launcher
// Copyright (C) 2026 Wendell Dai
// SPDX-License-Identifier: GPL-3.0-only

//! Tauri commands for WebDAV backup. The password is stored in `settings`
//! DPAPI-protected; the UI never receives it back (only whether one is set).

use serde::{Deserialize, Serialize};
use tauri::State;

use crate::backup::{self, BackupPayload, WriteOptions};
use crate::store::Store;
use crate::webdav::{self, WebDavConfig};

const KEY_URL: &str = "webdav_url";
const KEY_USER: &str = "webdav_user";
const KEY_PASS: &str = "webdav_pass_dpapi";
const KEY_FOLDER: &str = "webdav_folder";

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct WebDavSettings {
    pub url: String,
    pub username: String,
    pub folder: String,
    /// True when a password is stored (never returned in clear).
    pub has_password: bool,
}

#[derive(Debug, Serialize)]
pub struct WebDavStatus {
    pub configured: bool,
    pub settings: Option<WebDavSettings>,
}

fn load_config(state: &Store) -> Result<Option<WebDavConfig>, String> {
    let s = state.settings()?;
    let url = s.get(KEY_URL).cloned().unwrap_or_default();
    if url.trim().is_empty() {
        return Ok(None);
    }
    let pass = match s.get(KEY_PASS) {
        Some(enc) => crate::secret::unprotect(enc)?,
        None => String::new(),
    };
    Ok(Some(WebDavConfig {
        url,
        username: s.get(KEY_USER).cloned().unwrap_or_default(),
        password: pass,
        folder: s.get(KEY_FOLDER).cloned().unwrap_or_default(),
    }))
}

#[tauri::command]
pub fn webdav_status(state: State<'_, Store>) -> Result<WebDavStatus, String> {
    let s = state.settings()?;
    let url = s.get(KEY_URL).cloned().unwrap_or_default();
    if url.trim().is_empty() {
        return Ok(WebDavStatus {
            configured: false,
            settings: None,
        });
    }
    Ok(WebDavStatus {
        configured: true,
        settings: Some(WebDavSettings {
            url,
            username: s.get(KEY_USER).cloned().unwrap_or_default(),
            folder: s.get(KEY_FOLDER).cloned().unwrap_or_default(),
            has_password: s.contains_key(KEY_PASS),
        }),
    })
}

/// Persist settings. An empty `password` keeps the stored one; `clear_password`
/// removes it. Validates the URL and (optionally) tests the connection first.
#[tauri::command]
pub fn webdav_save(
    url: String,
    username: String,
    password: Option<String>,
    folder: String,
    clear_password: Option<bool>,
    test: Option<bool>,
    state: State<'_, Store>,
) -> Result<String, String> {
    let url = url.trim().to_string();
    webdav::validate_url(&url)?;
    let folder = folder.trim().trim_matches(['/', '\\']).to_string();

    let existing = state.settings()?;
    let pass = if clear_password.unwrap_or(false) {
        String::new()
    } else if let Some(p) = password.filter(|p| !p.is_empty()) {
        p
    } else {
        match existing.get(KEY_PASS) {
            Some(enc) => crate::secret::unprotect(enc)?,
            None => String::new(),
        }
    };

    let cfg = WebDavConfig {
        url: url.clone(),
        username: username.clone(),
        password: pass.clone(),
        folder: folder.clone(),
    };
    if test.unwrap_or(true) {
        let msg = webdav::test_connection(&cfg)?;
        if !pass.is_empty() {
            state.setting(KEY_PASS, &crate::secret::protect(&pass)?)?;
        } else if clear_password.unwrap_or(false) {
            state.setting(KEY_PASS, "")?;
        }
        state.setting(KEY_URL, &url)?;
        state.setting(KEY_USER, &username)?;
        state.setting(KEY_FOLDER, &folder)?;
        return Ok(msg);
    }
    if !pass.is_empty() {
        state.setting(KEY_PASS, &crate::secret::protect(&pass)?)?;
    }
    state.setting(KEY_URL, &url)?;
    state.setting(KEY_USER, &username)?;
    state.setting(KEY_FOLDER, &folder)?;
    Ok("已保存".into())
}

#[tauri::command]
pub fn webdav_test(state: State<'_, Store>) -> Result<String, String> {
    let cfg = load_config(&state)?.ok_or("尚未配置 WebDAV")?;
    webdav::test_connection(&cfg)
}

#[tauri::command]
pub fn webdav_list(state: State<'_, Store>) -> Result<Vec<webdav::RemoteEntry>, String> {
    let cfg = load_config(&state)?.ok_or("尚未配置 WebDAV")?;
    webdav::ensure_folder(&cfg)?;
    webdav::list(&cfg)
}

/// Build a backup in memory and PUT it. Returns the remote URL and SHA-256.
#[tauri::command]
pub fn webdav_upload_backup(
    password: Option<String>,
    include_packages: Option<bool>,
    state: State<'_, Store>,
) -> Result<webdav::UploadResult, String> {
    let cfg = load_config(&state)?.ok_or("尚未配置 WebDAV")?;
    let packages = if include_packages.unwrap_or(true) {
        collect_packages()?
    } else {
        Vec::new()
    };
    let payload = BackupPayload {
        items_json: serde_json::to_string(&state.export_items_json()?)
            .map_err(|e| e.to_string())?,
        settings_json: serde_json::to_string(&state.settings()?).map_err(|e| e.to_string())?,
        extensions_json: serde_json::to_string(
            &serde_json::json!({ "extensions": state.list_extensions()? }),
        )
        .map_err(|e| e.to_string())?,
        packages,
    };
    let bytes = backup::write_backup(
        &payload,
        &WriteOptions {
            app_version: env!("CARGO_PKG_VERSION").to_string(),
            password: password.filter(|p| !p.is_empty()),
        },
    )?;
    let ts = chrono_like_ts();
    let name = format!("shineky-backup-{ts}.skbackup");
    webdav::upload(&cfg, &name, &bytes)
}

/// Download a remote backup and restore it (after the usual safety snapshot).
#[tauri::command]
pub fn webdav_download_restore(
    file: String,
    password: Option<String>,
    state: State<'_, Store>,
) -> Result<Option<crate::backup_commands::RestoreResult>, String> {
    let cfg = load_config(&state)?.ok_or("尚未配置 WebDAV")?;
    let bytes = webdav::download(&cfg, &file)?;
    let dir = Store::data_dir()?.join("downloads");
    std::fs::create_dir_all(&dir).map_err(|e| format!("无法创建下载目录：{e}"))?;
    let local = dir.join(&file);
    std::fs::write(&local, &bytes).map_err(|e| format!("写入下载文件失败：{e}"))?;
    crate::backup_commands::backup_restore(
        Some(local.to_string_lossy().into_owned()),
        password,
        state,
    )
}

#[tauri::command]
pub fn webdav_delete(file: String, state: State<'_, Store>) -> Result<(), String> {
    let cfg = load_config(&state)?.ok_or("尚未配置 WebDAV")?;
    webdav::delete(&cfg, &file)
}

fn collect_packages() -> Result<Vec<(String, Vec<u8>)>, String> {
    let dir = Store::data_dir()?.join("extensions");
    let mut out = Vec::new();
    let Ok(entries) = std::fs::read_dir(&dir) else {
        return Ok(out);
    };
    for entry in entries.flatten() {
        let path = entry.path();
        if path.extension().and_then(|e| e.to_str()) == Some("skpack") {
            if let Ok(bytes) = std::fs::read(&path) {
                if let Some(name) = path.file_name().and_then(|n| n.to_str()) {
                    out.push((name.to_string(), bytes));
                }
            }
        }
    }
    Ok(out)
}

/// `YYYYMMDD-HHMMSS` in local time without pulling in chrono.
fn chrono_like_ts() -> String {
    let secs = std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .unwrap_or_default()
        .as_secs() as i64;
    let (y, m, d, hh, mm, ss) = civil_from_unix(secs);
    format!("{y:04}{m:02}{d:02}-{hh:02}{mm:02}{ss:02}")
}

/// UTC → civil date (Howard Hinnant's algorithm). Good enough for a file name.
fn civil_from_unix(secs: i64) -> (i64, u32, u32, u32, u32, u32) {
    let days = secs.div_euclid(86_400);
    let rem = secs.rem_euclid(86_400);
    let z = days + 719_468;
    let era = z.div_euclid(146_097);
    let doe = z - era * 146_097;
    let yoe = (doe - doe / 1_460 + doe / 36_524 - doe / 146_096) / 365;
    let y = yoe + era * 400;
    let doy = doe - (365 * yoe + yoe / 4 - yoe / 100);
    let mp = (5 * doy + 2) / 153;
    let d = (doy - (153 * mp + 2) / 5 + 1) as u32;
    let m = if mp < 10 { mp + 3 } else { mp - 9 } as u32;
    (
        if m <= 2 { y + 1 } else { y },
        m,
        d,
        (rem / 3600) as u32,
        ((rem % 3600) / 60) as u32,
        (rem % 60) as u32,
    )
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn timestamp_is_sortable_and_civil() {
        // 2026-12-15 13:30:45 UTC
        let (y, m, d, hh, mm, ss) = civil_from_unix(1_797_341_445);
        assert_eq!((y, m, d), (2026, 12, 15));
        assert_eq!((hh, mm, ss), (13, 30, 45));
        let ts = chrono_like_ts();
        assert_eq!(ts.len(), 15);
        assert_eq!(&ts[8..9], "-");
    }
}
