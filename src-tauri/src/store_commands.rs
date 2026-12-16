// ShineKy (闪启) - Windows Quick Launcher
// Copyright (C) 2026 Wendell Dai
// SPDX-License-Identifier: GPL-3.0-only

//! 应用商店: catalog fetch, download, install, update check, tool placement.

use serde::{Deserialize, Serialize};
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
#[derive(Debug, Clone, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct PlaceRequest {
    pub package_id: String,
    pub tool_ids: Vec<String>,
    /// Categories the package's pocket is shown in. The first one owns the
    /// pocket; the others get alias tiles pointing at the same pocket.
    /// Empty → a category named after the package.
    #[serde(default)]
    pub categories: Vec<String>,
}

#[tauri::command]
pub fn store_place_tools(
    req: PlaceRequest,
    state: State<'_, Store>,
) -> Result<PlaceResult, String> {
    place_tools(&state, &req)
}

/// Store-level implementation of [`store_place_tools`].
pub fn place_tools(
    state: &Store,
    req: &PlaceRequest,
) -> Result<PlaceResult, String> {
    let pkgs = extensions::list_installed(state)?;
    let pkg = pkgs
        .iter()
        .find(|p| p.id == req.package_id)
        .ok_or("扩展未安装")?;
    let Some(manifest) = &pkg.manifest else {
        return Err("扩展缺少 manifest".into());
    };
    let mut categories = req
        .categories
        .iter()
        .map(|c| c.trim())
        .filter(|c| !c.is_empty())
        .map(str::to_string)
        .collect::<Vec<_>>();
    categories.dedup();
    if categories.is_empty() {
        categories.push(default_category_name(manifest));
    }
    // One package = one pocket, named after the package. Reuse the existing
    // pocket if this package already has one.
    let pocket_name = localize(&manifest.name);
    let existing = state
        .list()?
        .into_iter()
        .find(|i| crate::pockets::is_pocket_owner(i) && i.name == pocket_name)
        .map(|i| i.id);
    let pocket = match existing {
        Some(id) => crate::pockets::pocket_by_id_in(state, id)?,
        None => crate::pockets::pocket_create_in(state, &pocket_name, &categories[0], &[])?,
    };
    for extra in &categories[1..] {
        crate::pockets::pocket_add_to_category_in(state, pocket.id, extra)?;
    }
    let category = pocket.category.clone();
    let mut placed = Vec::new();
    for tool_id in &req.tool_ids {
        let Some(tool) = manifest.tools.iter().find(|t| &t.id == tool_id) else {
            continue;
        };
        // Already inside this pocket → skip, placing is idempotent.
        if pocket.entries.iter().any(|m| m.target == format!("skext://{}#{}", pkg.id, tool.id)) {
            continue;
        }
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
        let _ = state.pocket_add(pocket.id, item.id, state.pocket_len(pocket.id).unwrap_or(0) as i64);
        placed.push(item);
    }
    Ok(PlaceResult {
        pocket: pocket.id,
        placed: placed.len(),
        categories,
    })
}

#[derive(Debug, Clone, Serialize)]
pub struct PlaceResult {
    pub pocket: i64,
    pub placed: usize,
    pub categories: Vec<String>,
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

/// Open a tool in its own window. Every tool gets its own window, so several
/// tools can be open side by side; launching the same tool again just focuses
/// the window that already shows it.
#[tauri::command]
pub async fn open_tool_window(app: AppHandle, target: String) -> Result<(), String> {
    use tauri::Manager;
    let (pkg, tool) = target
        .strip_prefix("skext://")
        .and_then(|rest| rest.split_once('#'))
        .ok_or("无效的工具地址")?;
    let label = format!(
        "ext-{}-{}",
        pkg.rsplit('.').next().unwrap_or("pkg"),
        tool
    )
    .chars()
    .map(|c| if c.is_ascii_alphanumeric() || c == '-' { c } else { '-' })
    .collect::<String>();

    if let Some(win) = app.get_webview_window(&label) {
        let _ = win.unminimize();
        let _ = win.show();
        let _ = win.set_focus();
        return Ok(());
    }

    // A plain asset path: a query or fragment would be treated as part of the
    // file name and the webview would come up blank. The target is handed over
    // through the `ext-target` event once the page has its listener up.
    // Webview creation must happen on the main thread. A Tauri command may be
    // invoked from any thread, so hop over and wait for the result.
    let (tx, rx) = std::sync::mpsc::channel();
    let app2 = app.clone();
    let label2 = label.clone();
    let title = format!("ShineKy 工具 — {tool}");
    app.run_on_main_thread(move || {
            let built = tauri::WebviewWindowBuilder::new(
                &app2,
                &label2,
                tauri::WebviewUrl::App("ext.html".into()),
            )
            .title(title)
            .inner_size(960.0, 680.0)
            .min_inner_size(520.0, 400.0)
            .resizable(true)
            .center()
            .build()
            .map(|_| ())
            .map_err(|e| e.to_string());
            let _ = tx.send(built);
        })
        .map_err(|e| format!("无法调度工具窗口：{e}"))?;
    rx.recv()
        .map_err(|_| "工具窗口创建超时".to_string())?
        .map_err(|e| format!("无法创建工具窗口：{e}"))?;
    let win = app
        .get_webview_window(&label)
        .ok_or("工具窗口未就绪")?;
    let _ = win.show();
    let _ = win.set_focus();

    // Stash the target; the page asks for it once it has mounted (see
    // `take_tool_target`). An event would race the page's listener.
    PENDING_TOOL_TARGETS
        .lock()
        .unwrap_or_else(|e| e.into_inner())
        .insert(label, target);
    Ok(())
}

/// label → `skext://pkg#tool`, consumed by the tool page on mount.
static PENDING_TOOL_TARGETS: std::sync::LazyLock<
    std::sync::Mutex<std::collections::HashMap<String, String>>,
> = std::sync::LazyLock::new(|| std::sync::Mutex::new(std::collections::HashMap::new()));

/// Called by `ExtApp` on mount: returns (and clears) the target this window
/// was opened for. Falls back to the URL fragment for direct navigation.
#[tauri::command]
pub fn take_tool_target(window: tauri::WebviewWindow) -> Option<String> {
    PENDING_TOOL_TARGETS
        .lock()
        .unwrap_or_else(|e| e.into_inner())
        .remove(window.label())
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

#[cfg(test)]
mod place_tests {
    use super::*;

    fn store_with_pkg(tools: &[&str]) -> (tempfile::TempDir, Store) {
        let dir = tempfile::tempdir().unwrap();
        // `uninstall` touches the on-disk extensions dir; keep it inside the tempdir.
        std::env::set_var("LOCALAPPDATA", dir.path());
        let store = Store::at(dir.path().join("place.db")).unwrap();
        let manifest = serde_json::json!({
            "id": "app.test.place",
            "version": "0.1.0",
            "name": { "zh": "测试工具集", "en": "Test Set" },
            "description": { "zh": "d", "en": "d" },
            "tools": tools.iter().enumerate().map(|(i, id)| serde_json::json!({
                "id": id,
                "name": { "zh": format!("工具{i}"), "en": format!("Tool{i}") },
                "description": { "zh": "", "en": "" }
            })).collect::<Vec<_>>(),
            "files": {}
        });
        store
            .upsert_extension_record(&serde_json::json!({
                "id": "app.test.place",
                "version": "0.1.0",
                "source": "store",
                "state": "ok",
                "manifest": manifest,
            }))
            .unwrap();
        (dir, store)
    }

    /// One package = one pocket: every tool lands inside a new pocket named
    /// after the package, and nothing is left loose on the category grid.
    #[test]
    fn placing_creates_one_pocket_named_after_the_package() {
        let (_dir, store) = store_with_pkg(&["a", "b", "c"]);
        let r = place_tools(
            &store,
            &PlaceRequest {
                package_id: "app.test.place".into(),
                tool_ids: vec!["a".into(), "b".into(), "c".into()],
                categories: vec!["开发工具".into()],
            },
        )
        .unwrap();
        assert_eq!(r.placed, 3);
        assert_eq!(r.categories, vec!["开发工具"]);

        let pocket = store
            .list()
            .unwrap()
            .into_iter()
            .find(|i| i.kind == "收纳格")
            .expect("a pocket must exist");
        assert_eq!(pocket.name, "测试工具集", "pocket is named after the package");
        assert_eq!(pocket.category, "开发工具");
        assert_eq!(pocket.target, format!("pocket://{}", pocket.id));

        let members = store.pocket_entries(pocket.id).unwrap();
        let mut targets: Vec<_> = members.iter().map(|m| m.target.clone()).collect();
        targets.sort();
        assert_eq!(
            targets,
            vec!["skext://app.test.place#a", "skext://app.test.place#b", "skext://app.test.place#c"]
        );
        // Members keep their category but are hidden from the flat grid.
        for m in &members {
            assert_eq!(m.category, "开发工具");
        }
        assert_eq!(store.extension_placed_tools().unwrap()["app.test.place"].len(), 3);
    }

    #[test]
    fn placing_is_idempotent_and_reuses_the_pocket() {
        let (_dir, store) = store_with_pkg(&["a", "b"]);
        place_tools(
            &store,
            &PlaceRequest {
                package_id: "app.test.place".into(),
                tool_ids: vec!["a".into(), "b".into()],
                categories: vec!["开发工具".into()],
            },
        )
        .unwrap();
        // Place again (e.g. user re-opens and clicks once more): no duplicates.
        let r = place_tools(
            &store,
            &PlaceRequest {
                package_id: "app.test.place".into(),
                tool_ids: vec!["a".into(), "b".into()],
                categories: vec!["开发工具".into()],
            },
        )
        .unwrap();
        assert_eq!(r.placed, 0, "tools already in the pocket are skipped");
        assert_eq!(store.list().unwrap().iter().filter(|i| i.kind == "收纳格").count(), 1);
        assert_eq!(store.pocket_entries(r.pocket).unwrap().len(), 2);
    }

    #[test]
    fn placing_in_several_categories_shows_the_same_pocket_in_each() {
        let (_dir, store) = store_with_pkg(&["a", "b"]);
        let r = place_tools(
            &store,
            &PlaceRequest {
                package_id: "app.test.place".into(),
                tool_ids: vec!["a".into(), "b".into()],
                categories: vec!["开发工具".into(), "常用收藏".into(), "  ".into()],
            },
        )
        .unwrap();
        assert_eq!(r.categories, vec!["开发工具", "常用收藏"], "blank entries dropped");
        let tiles: Vec<_> = store
            .list()
            .unwrap()
            .into_iter()
            .filter(|i| i.kind == "收纳格")
            .collect();
        assert_eq!(tiles.len(), 2, "one owner + one alias");
        let owner = tiles.iter().find(|i| i.id == r.pocket).unwrap();
        let alias = tiles.iter().find(|i| i.id != r.pocket).unwrap();
        assert_eq!(owner.category, "开发工具");
        assert_eq!(alias.category, "常用收藏");
        assert_eq!(alias.target, owner.target, "alias points at the same pocket");
        assert_eq!(alias.name, owner.name);

        // pocket_list sees one pocket, with the extra category reported.
        let listed = crate::pockets::pocket_by_id_in(&store, r.pocket).unwrap();
        assert_eq!(listed.also_in, vec!["常用收藏"]);
    }

    /// Uninstalling removes the package's tools; a pocket that still holds the
    /// user's own items survives, one that is left empty goes with the package.
    #[test]
    fn uninstall_removes_tools_and_only_empty_pockets() {
        let (_dir, store) = store_with_pkg(&["a", "b"]);
        let r = place_tools(
            &store,
            &PlaceRequest {
                package_id: "app.test.place".into(),
                tool_ids: vec!["a".into(), "b".into()],
                categories: vec!["开发工具".into(), "常用收藏".into()],
            },
        )
        .unwrap();
        let pocket_id = r.pocket;
        // The user also drops an unrelated item into that pocket.
        let loose = store.add("记事本", "C:/Windows/notepad.exe", "文件", "开发工具").unwrap();
        store.pocket_add(pocket_id, loose.id, 0).unwrap();

        crate::extensions::uninstall(&store, "app.test.place").unwrap();

        // Pocket survives: it still holds the user's own item, tools are gone.
        let left = store.pocket_entries(pocket_id).unwrap();
        assert_eq!(left.len(), 1);
        assert_eq!(left[0].id, loose.id);
        assert!(store.list().unwrap().iter().all(|i| !i.target.starts_with("skext://app.test.place")));
        assert_eq!(store.extension_placed_tools().unwrap().get("app.test.place"), None);
        // The alias in 常用收藏 is still there (pocket still exists).
        assert_eq!(store.list().unwrap().iter().filter(|i| i.kind == "收纳格").count(), 2);

        // Dissolving the pocket now takes the alias with it.
        crate::pockets::pocket_dissolve_in(&store, pocket_id, "keep").unwrap();
        assert!(store.list().unwrap().iter().all(|i| i.kind != "收纳格"));
    }

    #[test]
    fn uninstall_removes_a_pocket_that_only_held_the_package() {
        let (_dir, store) = store_with_pkg(&["a"]);
        place_tools(
            &store,
            &PlaceRequest {
                package_id: "app.test.place".into(),
                tool_ids: vec!["a".into()],
                categories: vec!["开发工具".into()],
            },
        )
        .unwrap();
        let owner = store
            .list()
            .unwrap()
            .into_iter()
            .find(|i| crate::pockets::is_pocket_owner(i))
            .unwrap()
            .id;
        // Uninstall must also drop alias tiles pointing at the package pocket.
        crate::pockets::pocket_add_to_category_in(&store, owner, "常用收藏").unwrap();
        assert_eq!(store.list().unwrap().iter().filter(|i| i.kind == "收纳格").count(), 2);

        crate::extensions::uninstall(&store, "app.test.place").unwrap();

        assert!(store.list().unwrap().iter().all(|i| i.kind != "收纳格"));
    }
}
