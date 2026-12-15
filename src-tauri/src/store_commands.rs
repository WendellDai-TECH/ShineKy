// ShineKy (闪启) - Windows Quick Launcher
// Copyright (C) 2026 Wendell Dai
// SPDX-License-Identifier: GPL-3.0-only

//! 应用商店: catalog fetch, download, install, update check, tool placement.

use serde::Serialize;
use tauri::{AppHandle, Emitter, State};

use crate::extensions::{self, Catalog, InstallRequest, InstalledPackage};
use crate::store::Store;

pub const CATALOG_URL: &str = "https://wendelldai-tech.github.io/ShineKy/store/catalog.json";
pub const CATALOG_URL_MIRROR: &str = "https://shineky.pages.dev/store/catalog.json";
/// Bump when the cached catalog must be re-fetched (v2 added per-package `tools`).
const MIN_CATALOG_VERSION: u32 = 2;

#[derive(Debug, Serialize, Clone)]
pub struct DownloadProgress {
    pub package: String,
    pub stage: String,
    pub downloaded: u64,
    pub total: u64,
    pub percent: f64,
}

#[tauri::command]
pub fn store_installed(state: State<'_, Store>) -> Result<Vec<InstalledPackage>, String> {
    let catalog = extensions::load_catalog().unwrap_or_default();
    extensions::attach_updates(&state, &catalog)
}

/// Fetch catalog.json from the primary source, falling back to the mirror.
#[tauri::command]
pub fn store_fetch_catalog(force: Option<bool>) -> Result<Catalog, String> {
    if !force.unwrap_or(false) {
        if let Ok(c) = extensions::load_catalog() {
            if c.version >= MIN_CATALOG_VERSION && !c.packages.is_empty() {
                return Ok(c);
            }
        }
    }
    let proxy = None;
    let mut last = String::new();
    for url in [CATALOG_URL, CATALOG_URL_MIRROR] {
        match crate::updater::http_get_bytes_pub(
            url,
            proxy.as_ref(),
            15_000,
            4_000_000,
            "application/json",
        ) {
            Ok(bytes) => match serde_json::from_slice::<Catalog>(&bytes) {
                Ok(c) => {
                    extensions::save_catalog(&c)?;
                    return Ok(c);
                }
                Err(e) => {
                    // A 404 page or an SPA fallback is HTML; say so instead of
                    // "invalid JSON at 1:1".
                    let head = String::from_utf8_lossy(&bytes[..bytes.len().min(64)]);
                    let is_html = head.trim_start().starts_with('<');
                    if is_html && url != CATALOG_URL {
                        // Mirror served an HTML page (SPA fallback); don't let
                        // it overwrite the primary's more specific error.
                        continue;
                    }
                    last = if is_html {
                        "商店目录尚未发布（服务器返回了网页而非 JSON）".to_string()
                    } else {
                        format!("商店目录格式无效：{e}")
                    };
                }
            },
            Err(e) => {
                if url != CATALOG_URL && !last.is_empty() {
                    continue;
                }
                last = e;
            }
        }
    }
    Err(last)
}

#[tauri::command]
pub fn store_catalog() -> Result<Catalog, String> {
    extensions::load_catalog()
}

/// Download a `.skpack` into the cache dir, emitting `store-progress` events.
#[tauri::command]
pub async fn store_download(
    app: AppHandle,
    id: String,
    version: String,
    url: String,
    sha256: Option<String>,
    size: Option<u64>,
) -> Result<String, String> {
    let dir = Store::data_dir()?.join("store").join("downloads");
    std::fs::create_dir_all(&dir).map_err(|e| e.to_string())?;
    let target = dir.join(format!("{id}-{version}.skpack"));
    let emit = |stage: &str, d: u64, t: u64| {
        let _ = app.emit(
            "store-progress",
            DownloadProgress {
                package: id.clone(),
                stage: stage.into(),
                downloaded: d,
                total: t,
                percent: if t > 0 {
                    (d as f64 / t as f64) * 100.0
                } else {
                    0.0
                },
            },
        );
    };
    emit("downloading", 0, size.unwrap_or(0));
    let proxy = None;
    crate::updater::http_download_to_file_pub(
        &url,
        &target,
        size.unwrap_or(0),
        proxy.as_ref(),
        |d, t| {
            emit("downloading", d as u64, t as u64);
        },
    )?;
    let bytes = std::fs::read(&target).map_err(|e| format!("读取下载文件失败：{e}"))?;
    let actual = crate::backup::sha256_hex(&bytes);
    if let Some(expected) = sha256 {
        if !actual.eq_ignore_ascii_case(&expected) {
            let _ = std::fs::remove_file(&target);
            return Err("下载的扩展包哈希不匹配，已丢弃".into());
        }
    }
    emit("verifying", bytes.len() as u64, bytes.len() as u64);
    Ok(target.to_string_lossy().into_owned())
}

/// File picker for importing a user's own `.skpack`.
#[tauri::command]
pub fn pick_skpack() -> Option<String> {
    rfd::FileDialog::new()
        .add_filter("ShineKy 扩展包", &["skpack"])
        .pick_file()
        .map(|p| p.to_string_lossy().into_owned())
}

/// Install a downloaded/imported package. When the package is from a third party
/// the first call returns `needs_trust`; the UI shows the fingerprint and calls
/// again with `trusted_fingerprint`.
#[tauri::command]
pub fn store_install(
    path: String,
    source: Option<String>,
    trusted_fingerprint: Option<String>,
    state: State<'_, Store>,
) -> Result<extensions::InstallResult, String> {
    extensions::install(
        &state,
        &InstallRequest {
            path,
            source,
            trusted_fingerprint,
        },
    )
}

#[tauri::command]
pub fn store_uninstall(id: String, state: State<'_, Store>) -> Result<usize, String> {
    extensions::uninstall(&state, &id)
}

/// Create launcher items for selected tools of an installed package.
#[derive(serde::Deserialize)]
pub struct PlaceRequest {
    pub package_id: String,
    pub tool_ids: Vec<String>,
    /// Target category; when None a new category named after the package is created.
    pub category: Option<String>,
    /// When Some, tools go into this pocket instead of the category grid.
    pub pocket_id: Option<i64>,
}

#[tauri::command]
pub fn store_place_tools(
    req: PlaceRequest,
    state: State<'_, Store>,
) -> Result<Vec<crate::store::Item>, String> {
    let pkgs = extensions::list_installed(&state)?;
    let pkg = pkgs
        .iter()
        .find(|p| p.id == req.package_id)
        .ok_or("扩展未安装")?;
    let Some(manifest) = &pkg.manifest else {
        return Err("扩展缺少 manifest".into());
    };
    let category = req
        .category
        .clone()
        .unwrap_or_else(|| default_category_name(manifest));
    let mut placed = Vec::new();
    for tool_id in &req.tool_ids {
        let Some(tool) = manifest.tools.iter().find(|t| &t.id == tool_id) else {
            continue;
        };
        let name = localize(&tool.name);
        let target = format!("skext://{}#{}", pkg.id, tool.id);
        let icon = icon_data_url(&pkg.id, &pkg.version, tool_id);
        let item = state.add_with_cover_and_kind(
            &name,
            &target,
            "工具",
            &category,
            icon.as_deref(),
            None,
        )?;
        if let Some(pid) = req.pocket_id {
            let _ = state.pocket_add(pid, item.id, state.pocket_len(pid).unwrap_or(0) as i64);
        }
        placed.push(item);
    }
    Ok(placed)
}

/// Category name for a freshly placed package: its localized display name if the
/// manifest has one, otherwise the last id segment, otherwise "工具".
fn default_category_name(manifest: &extensions::Manifest) -> String {
    let from_name = manifest
        .name
        .get("zh")
        .and_then(|v| v.as_str())
        .map(str::to_string);
    from_name.unwrap_or_else(|| manifest.id.rsplit('.').next().unwrap_or("工具").to_string())
}

fn localize(v: &serde_json::Value) -> String {
    v.get("zh")
        .and_then(|s| s.as_str())
        .or_else(|| v.as_str())
        .unwrap_or("")
        .to_string()
}

fn icon_data_url(pkg: &str, version: &str, tool: &str) -> Option<String> {
    // Packages may ship assets/icon-<tool>.svg; otherwise fall back to a letter badge.
    if let Ok((bytes, mime)) = extensions::serve(pkg, version, &format!("assets/icon-{tool}.svg")) {
        return Some(format!("data:{mime};base64,{}", extensions::b64(&bytes)));
    }
    let letter = tool.chars().next().unwrap_or('T').to_uppercase();
    let svg = format!(
        "<svg xmlns='http://www.w3.org/2000/svg' viewBox='0 0 64 64'><rect width='64' height='64' rx='14' fill='#4365ed'/><text x='32' y='42' font-size='30' font-family='Segoe UI, sans-serif' font-weight='600' fill='#fff' text-anchor='middle'>{letter}</text></svg>"
    );
    Some(format!(
        "data:image/svg+xml;base64,{}",
        extensions::b64(svg.as_bytes())
    ))
}

/// Verify every installed package on disk against its manifest (settings → 修复).
#[tauri::command]
pub fn store_verify_all(state: State<'_, Store>) -> Result<Vec<String>, String> {
    let mut broken = Vec::new();
    for pkg in extensions::list_installed(&state)? {
        if let Ok((m, _, _)) =
            extensions::inspect(&std::path::Path::new(&pkg.directory).with_extension("skpack"))
        {
            let _ = m;
        } else {
            broken.push(pkg.id);
        }
    }
    Ok(broken)
}

#[tauri::command]
pub fn store_open_dir(id: String, version: String) -> Result<(), String> {
    let dir = Store::data_dir()?
        .join("extensions")
        .join(format!("{id}-{version}"));
    if !dir.exists() {
        return Err("扩展目录不存在".into());
    }
    open::that(&dir).map_err(|e| e.to_string())
}

/// Read a file from an installed package (used by the `ext-asset` protocol).
pub fn serve_asset(pkg: &str, version: &str, rel: &str) -> Result<(Vec<u8>, &'static str), String> {
    extensions::serve(pkg, version, rel)
}

/// The SDK runtime and Vue are shared by all packages. They are written to
/// `_shared/` on first launch from the embedded copies so `ext-asset` can serve
/// them like any other package file.
pub fn ensure_shared_runtime() -> Result<(), String> {
    let dir = Store::data_dir()?.join("extensions").join("_shared");
    let sdk_dir = dir.join("sdk");
    let vue_dir = dir.join("vue");
    std::fs::create_dir_all(&sdk_dir).map_err(|e| e.to_string())?;
    std::fs::create_dir_all(&vue_dir).map_err(|e| e.to_string())?;
    let sdk_js = include_bytes!("../dist-tools/sdk/index.js");
    let sdk_css = include_bytes!("../dist-tools/sdk/index.css");
    let vue_js = include_bytes!("../dist-tools/vue/vue.esm-browser.prod.js");
    let write_if_changed = |path: &std::path::Path, bytes: &[u8]| -> Result<(), String> {
        if std::fs::read(path).map(|b| b != bytes).unwrap_or(true) {
            std::fs::write(path, bytes).map_err(|e| format!("写入共享运行时失败：{e}"))?;
        }
        Ok(())
    };
    write_if_changed(&sdk_dir.join("index.js"), sdk_js)?;
    write_if_changed(&sdk_dir.join("index.css"), sdk_css)?;
    write_if_changed(&vue_dir.join("index.js"), vue_js)
}

#[cfg(test)]
mod live_tests {
    use super::*;

    /// Online check against the real store (not part of the regular test run).
    #[test]
    #[ignore]
    fn live_catalog_parses_and_first_package_is_fetchable() {
        let bytes = crate::updater::http_get_bytes_pub(
            CATALOG_URL,
            None,
            15_000,
            4_000_000,
            "application/json",
        )
        .expect("catalog fetch");
        let catalog: Catalog = serde_json::from_slice(&bytes).expect("catalog parse");
        assert!(!catalog.packages.is_empty(), "catalog has no packages");
        let pkg = &catalog.packages[0];
        let url = pkg.url.clone().expect("package url");
        let bytes = crate::updater::http_get_bytes_pub(&url, None, 60_000, 64_000_000, "*/*")
            .expect("package fetch");
        if let Some(size) = pkg.size {
            assert_eq!(bytes.len() as u64, size, "package size mismatch");
        }
        if let Some(expected) = &pkg.sha256 {
            use sha2::{Digest, Sha256};
            let actual: String = Sha256::digest(&bytes).iter().map(|b| format!("{b:02x}")).collect();
            assert_eq!(&actual, expected, "package sha256 mismatch");
        }
    }
}
