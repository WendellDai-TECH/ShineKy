// ShineKy (闪启) - Windows Quick Launcher
// Copyright (C) 2026 Wendell Dai
// SPDX-License-Identifier: GPL-3.0-only

//! Tauri commands for the `.skbackup` container. Keeps the legacy plain-JSON
//! format readable so backups made by older builds still restore.

use std::path::PathBuf;

use serde::Serialize;
use tauri::State;

use crate::backup::{self, BackupError, BackupPayload, WriteOptions};
use crate::store::{self, Store};

pub const BACKUP_EXT: &str = "skbackup";

#[derive(Debug, Serialize)]
pub struct BackupExportResult {
    pub path: String,
    pub encrypted: bool,
    pub bytes: usize,
    pub packages: usize,
}

#[derive(Debug, Serialize)]
pub struct BackupProbe {
    pub is_backup: bool,
    pub encrypted: bool,
    pub needs_password: bool,
    pub created_at: Option<i64>,
    pub app_version: Option<String>,
    pub packages: Option<usize>,
    pub message: Option<String>,
}

#[derive(Debug, Serialize)]
pub struct RestoreResult {
    pub manifest: backup::BackupManifest,
    pub restored_items: usize,
    pub skipped_items: usize,
    pub restored_settings: usize,
    pub restored_packages: usize,
    pub missing_packages: Vec<String>,
    pub safety_backup_path: String,
}

fn extensions_json(state: &Store) -> Result<String, String> {
    // The extension table is created by the store migration; if the runtime
    // has not been installed yet the table is simply empty.
    let list = state.list_extensions()?;
    Ok(
        serde_json::to_string(&serde_json::json!({ "extensions": list }))
            .map_err(|e| e.to_string())?,
    )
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

#[tauri::command]
pub fn backup_export(
    password: Option<String>,
    include_packages: Option<bool>,
    state: State<'_, Store>,
) -> Result<Option<BackupExportResult>, String> {
    let Some(path) = rfd::FileDialog::new()
        .set_file_name("shineky-backup.skbackup")
        .add_filter("ShineKy 备份", &["skbackup"])
        .save_file()
    else {
        return Ok(None);
    };
    let path = ensure_ext(path, BACKUP_EXT);
    let packages = if include_packages.unwrap_or(true) {
        collect_packages()?
    } else {
        Vec::new()
    };
    let payload = BackupPayload {
        items_json: serde_json::to_string(&state.export_items_json()?)
            .map_err(|e| e.to_string())?,
        settings_json: serde_json::to_string(&state.settings()?).map_err(|e| e.to_string())?,
        extensions_json: extensions_json(&state)?,
        packages,
    };
    let encrypted = password.as_deref().map(|p| !p.is_empty()).unwrap_or(false);
    let bytes = backup::write_backup(
        &payload,
        &WriteOptions {
            app_version: env!("CARGO_PKG_VERSION").to_string(),
            password: password.filter(|p| !p.is_empty()),
        },
    )?;
    std::fs::write(&path, &bytes).map_err(|e| format!("写入备份文件失败：{e}"))?;
    let count = serde_json::from_str::<serde_json::Value>(&payload.extensions_json)
        .ok()
        .and_then(|v| v["extensions"].as_array().map(|a| a.len()))
        .unwrap_or(0);
    Ok(Some(BackupExportResult {
        path: path.to_string_lossy().into_owned(),
        encrypted,
        bytes: bytes.len(),
        packages: count,
    }))
}

/// File picker for restore (`.skbackup` + legacy `.json`).
#[tauri::command]
pub fn pick_backup_file() -> Option<String> {
    rfd::FileDialog::new()
        .add_filter("ShineKy 备份", &["skbackup", "json"])
        .pick_file()
        .map(|p| p.to_string_lossy().into_owned())
}

/// Inspect a backup without restoring. Lets the UI ask for a password only
/// when the file is actually encrypted, and show what it contains first.
#[tauri::command]
pub fn backup_probe(path: String) -> Result<BackupProbe, String> {
    let bytes = std::fs::read(&path).map_err(|e| format!("读取备份文件失败：{e}"))?;
    match backup::probe(&bytes) {
        Ok((encrypted, needs_password)) => {
            if needs_password {
                return Ok(BackupProbe {
                    is_backup: true,
                    encrypted,
                    needs_password,
                    created_at: None,
                    app_version: None,
                    packages: None,
                    message: None,
                });
            }
            match backup::read_backup(&bytes, None) {
                Ok((manifest, _)) => Ok(BackupProbe {
                    is_backup: true,
                    encrypted,
                    needs_password,
                    created_at: Some(manifest.created_at),
                    app_version: Some(manifest.app_version),
                    packages: Some(manifest.packages.len()),
                    message: None,
                }),
                Err(e) => Ok(BackupProbe {
                    is_backup: true,
                    encrypted,
                    needs_password,
                    created_at: None,
                    app_version: None,
                    packages: None,
                    message: Some(e.to_string()),
                }),
            }
        }
        Err(BackupError::NotBackup) => {
            // Legacy plain-JSON backups (v0.2.x) are not containers.
            let legacy =
                serde_json::from_str::<store::BackupPayload>(&String::from_utf8_lossy(&bytes))
                    .is_ok();
            Ok(BackupProbe {
                is_backup: legacy,
                encrypted: false,
                needs_password: false,
                created_at: None,
                app_version: None,
                packages: Some(0),
                message: if legacy {
                    None
                } else {
                    Some(BackupError::NotBackup.to_string())
                },
            })
        }
        Err(e) => Ok(BackupProbe {
            is_backup: true,
            encrypted: true,
            needs_password: false,
            created_at: None,
            app_version: None,
            packages: None,
            message: Some(e.to_string()),
        }),
    }
}

#[tauri::command]
pub fn backup_restore(
    path: Option<String>,
    password: Option<String>,
    state: State<'_, Store>,
) -> Result<Option<RestoreResult>, String> {
    let path: PathBuf = match path {
        Some(p) => PathBuf::from(p),
        None => match rfd::FileDialog::new()
            .add_filter("ShineKy 备份", &["skbackup", "json"])
            .pick_file()
        {
            Some(p) => p,
            None => return Ok(None),
        },
    };
    let bytes = std::fs::read(&path).map_err(|e| format!("读取备份文件失败：{e}"))?;

    // Safety snapshot of the current state before anything is touched.
    let backup_dir = Store::data_dir()?.join("backups");
    std::fs::create_dir_all(&backup_dir).map_err(|e| format!("无法创建安全备份目录：{e}"))?;
    let ts = backup::now();
    let safety_path = backup_dir.join(format!("pre-restore-{ts}.json"));
    std::fs::write(&safety_path, state.export_backup_json()?)
        .map_err(|e| format!("写入恢复前安全备份失败：{e}"))?;
    let safety_str = safety_path.to_string_lossy().into_owned();

    // Legacy v0.2 plain JSON: restore directly through the old path.
    if backup::probe(&bytes).map(|_| false).unwrap_or(true) {
        let raw = String::from_utf8_lossy(&bytes).to_string();
        let summary = state.import_backup_json(&raw, safety_str.clone())?;
        return Ok(Some(RestoreResult {
            manifest: backup::BackupManifest {
                format: 1,
                app_version: "0.2.x".into(),
                created_at: 0,
                encrypted: false,
                includes: vec!["items".into(), "settings".into()],
                packages: vec![],
            },
            restored_items: summary.restored_items,
            skipped_items: summary.skipped_items,
            restored_settings: summary.restored_settings,
            restored_packages: 0,
            missing_packages: vec![],
            safety_backup_path: summary.safety_backup_path,
        }));
    }

    let (manifest, payload) =
        backup::read_backup(&bytes, password.as_deref()).map_err(|e| e.to_string())?;

    // Restore items + settings through the existing, well-tested importer.
    let legacy_json = serde_json::json!({
        "version": 1,
        "exported_at": manifest.created_at,
        "items": serde_json::from_str::<serde_json::Value>(&payload.items_json).unwrap_or(serde_json::json!([])),
        "settings": serde_json::from_str::<serde_json::Value>(&payload.settings_json).unwrap_or(serde_json::json!({})),
    });
    let summary = state.import_backup_json(&legacy_json.to_string(), safety_str.clone())?;

    // Restore extension records and bundled .skpack bodies.
    let mut restored_packages = 0usize;
    let mut missing = Vec::new();
    let ext_dir = Store::data_dir()?.join("extensions");
    std::fs::create_dir_all(&ext_dir).map_err(|e| format!("无法创建扩展目录：{e}"))?;
    let ext_value: serde_json::Value =
        serde_json::from_str(&payload.extensions_json).unwrap_or(serde_json::json!({}));
    let entries = ext_value["extensions"]
        .as_array()
        .cloned()
        .unwrap_or_default();
    for entry in &entries {
        let id = entry["id"].as_str().unwrap_or("").to_string();
        let version = entry["version"].as_str().unwrap_or("").to_string();
        if id.is_empty() {
            continue;
        }
        let file_name = format!("{id}-{version}.skpack");
        let bundled = payload.packages.iter().find(|(n, _)| *n == file_name);
        if let Some((_, bytes)) = bundled {
            std::fs::write(ext_dir.join(&file_name), bytes)
                .map_err(|e| format!("写入扩展包失败：{e}"))?;
            if state.upsert_extension_record(&entry).is_ok() {
                restored_packages += 1;
            }
        } else if state.extension_record_exists(&id) {
            restored_packages += 1;
        } else {
            missing.push(format!("{id}@{version}"));
            let _ = state.upsert_extension_record(&serde_json::json!({
                "id": id, "version": version, "source": "backup", "fingerprint": entry["fingerprint"],
                "state": "pending-download"
            }));
        }
    }
    Ok(Some(RestoreResult {
        manifest,
        restored_items: summary.restored_items,
        skipped_items: summary.skipped_items,
        restored_settings: summary.restored_settings,
        restored_packages,
        missing_packages: missing,
        safety_backup_path: summary.safety_backup_path,
    }))
}

fn ensure_ext(path: PathBuf, ext: &str) -> PathBuf {
    if path.extension().and_then(|e| e.to_str()).is_some() {
        path
    } else {
        path.with_extension(ext)
    }
}
