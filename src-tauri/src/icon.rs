// ShineKy (闪启) - Windows Quick Launcher
// Copyright (C) 2026 Wendell Dai
// SPDX-License-Identifier: GPL-3.0-only

use base64::Engine;
use serde::Serialize;
use std::collections::{HashMap, HashSet};
use std::path::{Path, PathBuf};
use std::sync::{Mutex, OnceLock};

#[derive(Debug, Clone, Serialize)]
pub struct IconCandidate {
    pub id: String,
    pub label: String,
    pub group: String,
    pub data_url: String,
}

#[derive(Debug, Clone, Serialize)]
pub struct WebsiteMeta {
    pub title: Option<String>,
    pub favicons: Vec<IconCandidate>,
    pub error: Option<String>,
}

#[derive(Debug, Clone, Serialize)]
pub struct LocalIconItem {
    pub path: String,
    pub name: String,
    pub file_name: String,
    pub source_dir: String,
    pub rel_path: String,
    pub data_url: String,
}

#[derive(Debug, Clone, Serialize)]
pub struct LocalIconPage {
    pub total: usize,
    pub matched: usize,
    pub offset: usize,
    pub has_more: bool,
    pub items: Vec<LocalIconItem>,
    pub missing_dirs: Vec<String>,
    pub sources: Vec<String>,
}

#[derive(Debug, Clone)]
struct IndexedLocalIcon {
    path: PathBuf,
    name: String,
    name_lower: String,
    file_name: String,
    source_dir: String,
    rel_path: String,
    search_haystack: String,
}

struct CachedLocalIconIndex {
    dirs_key: Vec<String>,
    entries: Vec<IndexedLocalIcon>,
    missing_dirs: Vec<String>,
    sources: Vec<String>,
}

static ICON_CACHE: OnceLock<Mutex<HashMap<String, Option<String>>>> = OnceLock::new();
static LOCAL_ICON_INDEX_CACHE: OnceLock<Mutex<Option<CachedLocalIconIndex>>> = OnceLock::new();

const MAX_LOCAL_ICON_DEPTH: usize = 6;
const MAX_LOCAL_ICON_FILES: usize = 20_000;
const MAX_LOCAL_ICON_RAW_FILE_BYTES: u64 = 12 * 1024 * 1024;
const SKIP_DIR_NAMES: &[&str] = &[
    "node_modules",
    "__macosx",
    "target",
    "$recycle.bin",
    "system volume information",
];

pub fn resolve_item_icon(kind: &str, target: &str) -> Option<String> {
    if kind != "文件" {
        return None;
    }
    let cache = ICON_CACHE.get_or_init(|| Mutex::new(HashMap::new()));
    let cache_key = format!("{kind}\0{target}");
    if let Ok(guard) = cache.lock() {
        if let Some(cached) = guard.get(&cache_key) {
            return cached.clone();
        }
    }
    let resolved = resolve_file_icon_impl(target);
    if let Ok(mut guard) = cache.lock() {
        guard.insert(cache_key, resolved.clone());
    }
    resolved
}

pub fn list_icon_candidates(kind: &str, target: &str) -> Vec<IconCandidate> {
    #[cfg(windows)]
    {
        list_icon_candidates_windows(kind, target)
    }
    #[cfg(not(windows))]
    {
        let _ = (kind, target);
        Vec::new()
    }
}

pub fn load_custom_icon_file(path: &Path) -> Result<Vec<IconCandidate>, String> {
    if !path.is_file() {
        return Err("所选图标文件不存在".into());
    }
    let file_name = path
        .file_name()
        .and_then(|v| v.to_str())
        .unwrap_or("自定义图标")
        .to_string();
    let ext = path
        .extension()
        .and_then(|v| v.to_str())
        .map(|v| v.to_ascii_lowercase())
        .unwrap_or_default();

    if matches!(
        ext.as_str(),
        "png" | "jpg" | "jpeg" | "webp" | "gif" | "svg"
    ) {
        let meta = std::fs::metadata(path).map_err(|e| format!("读取图片失败：{e}"))?;
        if meta.len() == 0 {
            return Err("所选图片文件内容为空".into());
        }
        if meta.len() > MAX_LOCAL_ICON_RAW_FILE_BYTES {
            return Err("所选图片文件过大（超过 12MB），请改用更小的图标文件".into());
        }
        let bytes = std::fs::read(path).map_err(|e| format!("读取图片失败：{e}"))?;
        if bytes.is_empty() {
            return Err("所选图片文件内容为空".into());
        }
        if ext == "png" && bytes.len() > 240_000 {
            let data_url = encode_png_with_downscale(&bytes, 128)?;
            return Ok(vec![IconCandidate {
                id: format!("custom:{file_name}"),
                label: file_name,
                group: "自定义图标".into(),
                data_url,
            }]);
        }
        if bytes.len() > 380_000 {
            return Err("所选图片超过 380KB，请改用更小的图标文件".into());
        }
        let mime = match ext.as_str() {
            "png" => "image/png",
            "jpg" | "jpeg" => "image/jpeg",
            "webp" => "image/webp",
            "gif" => "image/gif",
            "svg" => "image/svg+xml",
            _ => "image/png",
        };
        let encoded = base64::engine::general_purpose::STANDARD.encode(bytes);
        return Ok(vec![IconCandidate {
            id: format!("custom:{file_name}"),
            label: file_name,
            group: "自定义图标".into(),
            data_url: format!("data:{mime};base64,{encoded}"),
        }]);
    }

    if matches!(ext.as_str(), "ico" | "exe" | "dll" | "cpl" | "scr") {
        #[cfg(windows)]
        {
            let mut seen = HashSet::new();
            let mut list =
                extract_all_icons_from_file(path, "自定义图标", &file_name, 32, &mut seen);
            if list.is_empty() {
                if let Some(single) = extract_icon_png_data_url(path) {
                    list.push(IconCandidate {
                        id: format!("custom:{file_name}:0"),
                        label: file_name.clone(),
                        group: "自定义图标".into(),
                        data_url: single,
                    });
                }
            }
            if list.is_empty() && ext == "ico" {
                let bytes = std::fs::read(path).map_err(|e| format!("读取图标失败：{e}"))?;
                if !bytes.is_empty() && bytes.len() <= 380_000 {
                    let encoded = base64::engine::general_purpose::STANDARD.encode(bytes);
                    list.push(IconCandidate {
                        id: format!("custom:{file_name}:raw"),
                        label: file_name,
                        group: "自定义图标".into(),
                        data_url: format!("data:image/x-icon;base64,{encoded}"),
                    });
                }
            }
            if list.is_empty() {
                return Err("未能从该文件中提取到可用图标".into());
            }
            return Ok(list);
        }
        #[cfg(not(windows))]
        {
            return Err("当前平台暂不支持从可执行文件提取图标".into());
        }
    }

    Err("不支持的图标格式，请选择 PNG/JPG/WEBP/SVG/ICO/EXE/DLL 文件".into())
}

pub fn scan_local_icon_dirs(
    dirs: &[String],
    query: Option<&str>,
    source_filter: Option<&str>,
    offset: usize,
    limit: usize,
    force_refresh: bool,
) -> LocalIconPage {
    let clean_dirs = normalize_icon_dirs(dirs);
    if clean_dirs.is_empty() {
        return LocalIconPage {
            total: 0,
            matched: 0,
            offset: 0,
            has_more: false,
            items: Vec::new(),
            missing_dirs: Vec::new(),
            sources: Vec::new(),
        };
    }

    let (entries, missing_dirs, sources) =
        load_or_build_local_icon_index(&clean_dirs, force_refresh);
    let total = entries.len();

    let tokens: Vec<String> = query
        .unwrap_or("")
        .split_whitespace()
        .map(|s| s.to_lowercase())
        .filter(|s| !s.is_empty())
        .collect();
    let source_key = source_filter
        .map(str::trim)
        .filter(|s| !s.is_empty() && *s != "全部");

    let matched_indices: Vec<usize> = entries
        .iter()
        .enumerate()
        .filter(|(_, entry)| {
            if let Some(src) = source_key {
                if entry.source_dir != src {
                    return false;
                }
            }
            if tokens.is_empty() {
                return true;
            }
            tokens.iter().all(|tok| entry.search_haystack.contains(tok))
        })
        .map(|(idx, _)| idx)
        .collect();

    let matched = matched_indices.len();
    let safe_limit = limit.clamp(1, 120);
    let safe_offset = offset.min(matched);
    let end = (safe_offset + safe_limit).min(matched);

    let mut items = Vec::with_capacity(end.saturating_sub(safe_offset));
    for idx in &matched_indices[safe_offset..end] {
        let entry = &entries[*idx];
        if let Ok(data_url) = read_local_icon_data_url(&entry.path, 96, 1_500_000) {
            items.push(LocalIconItem {
                path: entry.path.to_string_lossy().to_string(),
                name: entry.name.clone(),
                file_name: entry.file_name.clone(),
                source_dir: entry.source_dir.clone(),
                rel_path: entry.rel_path.clone(),
                data_url,
            });
        }
    }

    LocalIconPage {
        total,
        matched,
        offset: safe_offset,
        has_more: end < matched,
        items,
        missing_dirs,
        sources,
    }
}

pub fn load_local_icon_data(path: &Path) -> Result<String, String> {
    if !path.is_file() {
        return Err("所选本地图标文件不存在".into());
    }
    read_local_icon_data_url(path, 128, 2_000_000)
}

fn normalize_icon_dirs(dirs: &[String]) -> Vec<String> {
    let mut out = Vec::new();
    let mut seen = HashSet::new();
    for raw in dirs {
        let trimmed = raw.trim().trim_end_matches(['\\', '/']);
        if trimmed.is_empty() {
            continue;
        }
        let key = trimmed.to_ascii_lowercase();
        if seen.insert(key) {
            out.push(trimmed.to_string());
        }
    }
    out
}

fn load_or_build_local_icon_index(
    clean_dirs: &[String],
    force_refresh: bool,
) -> (Vec<IndexedLocalIcon>, Vec<String>, Vec<String>) {
    let dirs_key: Vec<String> = clean_dirs.iter().map(|s| s.to_ascii_lowercase()).collect();
    let cache = LOCAL_ICON_INDEX_CACHE.get_or_init(|| Mutex::new(None));
    if !force_refresh {
        if let Ok(guard) = cache.lock() {
            if let Some(cached) = guard.as_ref() {
                if cached.dirs_key == dirs_key {
                    return (
                        cached.entries.clone(),
                        cached.missing_dirs.clone(),
                        cached.sources.clone(),
                    );
                }
            }
        }
    }

    let mut entries = Vec::new();
    let mut missing_dirs = Vec::new();
    let mut sources = Vec::new();
    let mut source_name_counts: HashMap<String, usize> = HashMap::new();

    for dir in clean_dirs {
        let root = PathBuf::from(dir);
        if !root.is_dir() {
            missing_dirs.push(dir.clone());
            continue;
        }
        let base_label = root
            .file_name()
            .and_then(|v| v.to_str())
            .filter(|v| !v.is_empty())
            .unwrap_or(dir.as_str())
            .to_string();
        let count = source_name_counts.entry(base_label.clone()).or_insert(0);
        *count += 1;
        let source_label = if *count == 1 {
            base_label
        } else {
            format!("{base_label} ({count})")
        };
        sources.push(source_label.clone());
        walk_local_icon_dir(&root, &root, &source_label, 0, &mut entries);
        if entries.len() >= MAX_LOCAL_ICON_FILES {
            break;
        }
    }

    entries.sort_by(|a, b| {
        a.source_dir
            .cmp(&b.source_dir)
            .then_with(|| a.name_lower.cmp(&b.name_lower))
            .then_with(|| a.rel_path.cmp(&b.rel_path))
    });

    if let Ok(mut guard) = cache.lock() {
        *guard = Some(CachedLocalIconIndex {
            dirs_key,
            entries: entries.clone(),
            missing_dirs: missing_dirs.clone(),
            sources: sources.clone(),
        });
    }

    (entries, missing_dirs, sources)
}

fn walk_local_icon_dir(
    root: &Path,
    current: &Path,
    source_label: &str,
    depth: usize,
    out: &mut Vec<IndexedLocalIcon>,
) {
    if depth > MAX_LOCAL_ICON_DEPTH || out.len() >= MAX_LOCAL_ICON_FILES {
        return;
    }
    let Ok(read_dir) = std::fs::read_dir(current) else {
        return;
    };
    let mut subdirs = Vec::new();
    for entry in read_dir.flatten() {
        if out.len() >= MAX_LOCAL_ICON_FILES {
            break;
        }
        let path = entry.path();
        let Ok(ft) = entry.file_type() else {
            continue;
        };
        if ft.is_dir() {
            let dir_name = entry.file_name().to_string_lossy().to_string();
            let lower = dir_name.to_ascii_lowercase();
            if dir_name.starts_with('.') || SKIP_DIR_NAMES.contains(&lower.as_str()) {
                continue;
            }
            subdirs.push(path);
            continue;
        }
        if !ft.is_file() {
            continue;
        }
        let ext = path
            .extension()
            .and_then(|v| v.to_str())
            .map(|v| v.to_ascii_lowercase())
            .unwrap_or_default();
        if !matches!(
            ext.as_str(),
            "png" | "webp" | "svg" | "ico" | "jpg" | "jpeg" | "gif"
        ) {
            continue;
        }
        let file_name = path
            .file_name()
            .and_then(|v| v.to_str())
            .unwrap_or("")
            .to_string();
        if file_name.is_empty() {
            continue;
        }
        let name = path
            .file_stem()
            .and_then(|v| v.to_str())
            .filter(|v| !v.is_empty())
            .unwrap_or(&file_name)
            .to_string();
        let rel_path = path
            .strip_prefix(root)
            .unwrap_or(&path)
            .to_string_lossy()
            .replace('\\', "/");
        let name_lower = name.to_lowercase();
        let search_haystack = format!(
            "{} {} {}",
            name_lower,
            rel_path.to_lowercase(),
            source_label.to_lowercase()
        );
        out.push(IndexedLocalIcon {
            path,
            name,
            name_lower,
            file_name,
            source_dir: source_label.to_string(),
            rel_path,
            search_haystack,
        });
    }
    for sub in subdirs {
        if out.len() >= MAX_LOCAL_ICON_FILES {
            break;
        }
        walk_local_icon_dir(root, &sub, source_label, depth + 1, out);
    }
}

fn read_local_icon_data_url(
    path: &Path,
    max_png_dim: u32,
    max_other_bytes: usize,
) -> Result<String, String> {
    let meta = std::fs::metadata(path).map_err(|e| format!("读取图标文件失败：{e}"))?;
    if meta.len() == 0 {
        return Err("图标文件内容为空".into());
    }
    if meta.len() > MAX_LOCAL_ICON_RAW_FILE_BYTES {
        return Err("图标文件超过 12MB 限制".into());
    }
    let ext = path
        .extension()
        .and_then(|v| v.to_str())
        .map(|v| v.to_ascii_lowercase())
        .unwrap_or_default();

    if ext == "ico" {
        #[cfg(windows)]
        if let Some(png_url) = extract_icon_png_data_url(path) {
            return Ok(png_url);
        }
        let bytes = std::fs::read(path).map_err(|e| format!("读取图标失败：{e}"))?;
        if bytes.len() <= 380_000 {
            let encoded = base64::engine::general_purpose::STANDARD.encode(bytes);
            return Ok(format!("data:image/x-icon;base64,{encoded}"));
        }
        return Err("ICO 图标文件过大".into());
    }

    let bytes = std::fs::read(path).map_err(|e| format!("读取图标失败：{e}"))?;
    if ext == "png" {
        if bytes.len() <= 140_000 || max_png_dim == 0 {
            let encoded = base64::engine::general_purpose::STANDARD.encode(bytes);
            return Ok(format!("data:image/png;base64,{encoded}"));
        }
        return encode_png_with_downscale(&bytes, max_png_dim);
    }
    if ext == "svg" {
        if bytes.len() > 512_000 {
            return Err("SVG 图标超过 512KB".into());
        }
        let encoded = base64::engine::general_purpose::STANDARD.encode(bytes);
        return Ok(format!("data:image/svg+xml;base64,{encoded}"));
    }
    let mime = match ext.as_str() {
        "webp" => "image/webp",
        "jpg" | "jpeg" => "image/jpeg",
        "gif" => "image/gif",
        _ => return Err("不支持的图标格式".into()),
    };
    if bytes.len() > max_other_bytes {
        return Err("图片文件超过体积限制".into());
    }
    let encoded = base64::engine::general_purpose::STANDARD.encode(bytes);
    Ok(format!("data:{mime};base64,{encoded}"))
}

fn encode_png_with_downscale(bytes: &[u8], max_dim: u32) -> Result<String, String> {
    let mut decoder = png::Decoder::new(std::io::Cursor::new(bytes));
    decoder.set_transformations(
        png::Transformations::EXPAND | png::Transformations::STRIP_16 | png::Transformations::ALPHA,
    );
    let mut reader = match decoder.read_info() {
        Ok(r) => r,
        Err(_) => {
            if bytes.len() <= 380_000 {
                let encoded = base64::engine::general_purpose::STANDARD.encode(bytes);
                return Ok(format!("data:image/png;base64,{encoded}"));
            }
            return Err("无法解析该 PNG 图片".into());
        }
    };
    let mut buf = vec![0u8; reader.output_buffer_size().unwrap_or(0)];
    let info = reader
        .next_frame(&mut buf)
        .map_err(|e| format!("解码 PNG 失败：{e}"))?;
    let src_w = info.width;
    let src_h = info.height;
    if src_w == 0 || src_h == 0 {
        return Err("PNG 尺寸无效".into());
    }
    let raw = &buf[..info.buffer_size()];
    let rgba: Vec<u8> = match info.color_type {
        png::ColorType::Rgba => raw.to_vec(),
        png::ColorType::Rgb => {
            let mut out = Vec::with_capacity((src_w * src_h * 4) as usize);
            for chunk in raw.chunks_exact(3) {
                out.extend_from_slice(&[chunk[0], chunk[1], chunk[2], 255]);
            }
            out
        }
        png::ColorType::GrayscaleAlpha => {
            let mut out = Vec::with_capacity((src_w * src_h * 4) as usize);
            for chunk in raw.chunks_exact(2) {
                out.extend_from_slice(&[chunk[0], chunk[0], chunk[0], chunk[1]]);
            }
            out
        }
        png::ColorType::Grayscale => {
            let mut out = Vec::with_capacity((src_w * src_h * 4) as usize);
            for &g in raw {
                out.extend_from_slice(&[g, g, g, 255]);
            }
            out
        }
        _ => return Err("暂不支持该 PNG 色彩格式".into()),
    };

    let (dst_w, dst_h, resized) = if src_w <= max_dim && src_h <= max_dim {
        (src_w, src_h, rgba)
    } else {
        let scale = (max_dim as f64 / src_w as f64).min(max_dim as f64 / src_h as f64);
        let dw = ((src_w as f64 * scale).round() as u32).max(1);
        let dh = ((src_h as f64 * scale).round() as u32).max(1);
        let mut dst = vec![0u8; (dw * dh * 4) as usize];
        for y in 0..dh {
            let sy0 = (y as u64 * src_h as u64 / dh as u64) as u32;
            let sy1 = (((y + 1) as u64 * src_h as u64 + dh as u64 - 1) / dh as u64)
                .max(sy0 as u64 + 1)
                .min(src_h as u64) as u32;
            for x in 0..dw {
                let sx0 = (x as u64 * src_w as u64 / dw as u64) as u32;
                let sx1 = (((x + 1) as u64 * src_w as u64 + dw as u64 - 1) / dw as u64)
                    .max(sx0 as u64 + 1)
                    .min(src_w as u64) as u32;
                let mut r_sum = 0u64;
                let mut g_sum = 0u64;
                let mut b_sum = 0u64;
                let mut a_sum = 0u64;
                let mut count = 0u64;
                for sy in sy0..sy1 {
                    let row_off = (sy * src_w) as usize;
                    for sx in sx0..sx1 {
                        let idx = (row_off + sx as usize) * 4;
                        let a = rgba[idx + 3] as u64;
                        r_sum += rgba[idx] as u64 * a;
                        g_sum += rgba[idx + 1] as u64 * a;
                        b_sum += rgba[idx + 2] as u64 * a;
                        a_sum += a;
                        count += 1;
                    }
                }
                let dst_idx = ((y * dw + x) * 4) as usize;
                if a_sum > 0 && count > 0 {
                    dst[dst_idx] = ((r_sum + a_sum / 2) / a_sum).min(255) as u8;
                    dst[dst_idx + 1] = ((g_sum + a_sum / 2) / a_sum).min(255) as u8;
                    dst[dst_idx + 2] = ((b_sum + a_sum / 2) / a_sum).min(255) as u8;
                    dst[dst_idx + 3] = ((a_sum + count / 2) / count).min(255) as u8;
                }
            }
        }
        (dw, dh, dst)
    };

    let mut png_bytes = Vec::new();
    {
        let mut encoder = png::Encoder::new(&mut png_bytes, dst_w, dst_h);
        encoder.set_color(png::ColorType::Rgba);
        encoder.set_depth(png::BitDepth::Eight);
        let mut writer = encoder
            .write_header()
            .map_err(|e| format!("写入 PNG 头失败：{e}"))?;
        writer
            .write_image_data(&resized)
            .map_err(|e| format!("编码 PNG 失败：{e}"))?;
    }
    let encoded = base64::engine::general_purpose::STANDARD.encode(png_bytes);
    Ok(format!("data:image/png;base64,{encoded}"))
}

pub fn fetch_website_meta(raw_url: &str) -> WebsiteMeta {
    let trimmed = raw_url.trim();
    let parsed = match url::Url::parse(trimmed) {
        Ok(u) if matches!(u.scheme(), "http" | "https") && u.host_str().is_some() => u,
        _ => {
            return WebsiteMeta {
                title: None,
                favicons: Vec::new(),
                error: Some("请输入有效的 http:// 或 https:// 网址".into()),
            }
        }
    };

    #[cfg(not(windows))]
    {
        let _ = parsed;
        return WebsiteMeta {
            title: None,
            favicons: Vec::new(),
            error: Some("抓取网页标题与图标仅支持 Windows 桌面端".into()),
        };
    }

    #[cfg(windows)]
    {
        let mut title: Option<String> = None;
        let mut icon_urls: Vec<String> = Vec::new();
        let mut html_error: Option<String> = None;

        match winhttp_get(parsed.as_str(), 6000, 262_144) {
            Ok((bytes, content_type)) => {
                let html = decode_html_bytes(&bytes, &content_type);
                title = extract_html_title(&html);
                for href in extract_favicon_hrefs(&html) {
                    if let Ok(resolved) = parsed.join(&href) {
                        if matches!(resolved.scheme(), "http" | "https") {
                            let s = resolved.to_string();
                            if !icon_urls.contains(&s) {
                                icon_urls.push(s);
                            }
                        }
                    }
                }
            }
            Err(err) => {
                html_error = Some(err);
            }
        }

        if let Ok(default_ico) = parsed.join("/favicon.ico") {
            let s = default_ico.to_string();
            if !icon_urls.contains(&s) {
                icon_urls.push(s);
            }
        }

        let mut favicons = Vec::new();
        let mut seen = HashSet::new();
        for (idx, icon_url) in icon_urls.into_iter().take(5).enumerate() {
            if favicons.len() >= 3 {
                break;
            }
            if let Ok((bytes, ct)) = winhttp_get(&icon_url, 4000, 262_144) {
                if let Some(mime) = detect_image_mime(&bytes, &ct, &icon_url) {
                    let encoded = base64::engine::general_purpose::STANDARD.encode(&bytes);
                    let data_url = format!("data:{mime};base64,{encoded}");
                    if seen.insert(data_url.clone()) {
                        favicons.push(IconCandidate {
                            id: format!("favicon:{idx}"),
                            label: if favicons.is_empty() {
                                "网站 Favicon".into()
                            } else {
                                format!("网站图标 #{}", favicons.len() + 1)
                            },
                            group: "网站图标".into(),
                            data_url,
                        });
                    }
                }
            }
        }

        let error = if title.is_none() && favicons.is_empty() {
            Some(html_error.unwrap_or_else(|| {
                "未能获取到网页标题或网站图标，可改用文字生成图标或默认图标".into()
            }))
        } else {
            None
        };

        WebsiteMeta {
            title,
            favicons,
            error,
        }
    }
}

fn extract_html_title(html: &str) -> Option<String> {
    let lower = html.to_ascii_lowercase();
    let open_pos = lower.find("<title")?;
    let after_open = &html[open_pos..];
    let gt_offset = after_open.find('>')?;
    let content_start = open_pos + gt_offset + 1;
    let close_rel = lower[content_start..].find("</title>")?;
    let raw_title = &html[content_start..content_start + close_rel];
    let decoded = decode_html_entities(raw_title);
    let compact: String = decoded.split_whitespace().collect::<Vec<_>>().join(" ");
    let trimmed = compact.trim();
    if trimmed.is_empty() {
        None
    } else {
        Some(trimmed.chars().take(120).collect())
    }
}

fn extract_favicon_hrefs(html: &str) -> Vec<String> {
    let mut result = Vec::new();
    let lower = html.to_ascii_lowercase();
    let mut cursor = 0usize;
    while let Some(pos) = lower[cursor..].find("<link") {
        let start = cursor + pos;
        let Some(end_rel) = lower[start..].find('>') else {
            break;
        };
        let tag = &html[start..start + end_rel + 1];
        let rel = extract_html_attr(tag, "rel")
            .unwrap_or_default()
            .to_ascii_lowercase();
        let is_icon = rel.split_whitespace().any(|token| {
            matches!(
                token,
                "icon" | "apple-touch-icon" | "apple-touch-icon-precomposed"
            )
        }) || rel.contains("shortcut icon");
        if is_icon {
            if let Some(href) = extract_html_attr(tag, "href") {
                let clean = decode_html_entities(href.trim());
                if !clean.is_empty() && !clean.starts_with("data:") && !result.contains(&clean) {
                    result.push(clean);
                }
            }
        }
        cursor = start + end_rel + 1;
    }
    result
}

fn extract_html_attr(tag: &str, attr_name: &str) -> Option<String> {
    let bytes = tag.as_bytes();
    let target = attr_name.as_bytes();
    let mut i = 0usize;
    while i + target.len() < bytes.len() {
        let prev_ok = i == 0 || bytes[i - 1].is_ascii_whitespace();
        if prev_ok && bytes[i..i + target.len()].eq_ignore_ascii_case(target) {
            let mut j = i + target.len();
            while j < bytes.len() && bytes[j].is_ascii_whitespace() {
                j += 1;
            }
            if j < bytes.len() && bytes[j] == b'=' {
                j += 1;
                while j < bytes.len() && bytes[j].is_ascii_whitespace() {
                    j += 1;
                }
                if j >= bytes.len() {
                    return None;
                }
                if bytes[j] == b'"' || bytes[j] == b'\'' {
                    let quote = bytes[j];
                    let start = j + 1;
                    let end = tag[start..].find(quote as char)? + start;
                    return Some(tag[start..end].to_string());
                } else {
                    let start = j;
                    let mut end = start;
                    while end < bytes.len()
                        && !bytes[end].is_ascii_whitespace()
                        && bytes[end] != b'>'
                    {
                        end += 1;
                    }
                    return Some(tag[start..end].to_string());
                }
            }
        }
        i += 1;
    }
    None
}

fn decode_html_entities(input: &str) -> String {
    let mut out = String::with_capacity(input.len());
    let chars: Vec<char> = input.chars().collect();
    let mut i = 0;
    while i < chars.len() {
        if chars[i] == '&' {
            if let Some(rel_semi) = chars[i + 1..].iter().take(10).position(|&c| c == ';') {
                let entity: String = chars[i + 1..i + 1 + rel_semi].iter().collect();
                let decoded = match entity.as_str() {
                    "amp" => Some('&'),
                    "lt" => Some('<'),
                    "gt" => Some('>'),
                    "quot" => Some('"'),
                    "apos" | "#39" => Some('\''),
                    "nbsp" => Some(' '),
                    s if s.starts_with("#x") || s.starts_with("#X") => {
                        u32::from_str_radix(&s[2..], 16)
                            .ok()
                            .and_then(char::from_u32)
                    }
                    s if s.starts_with('#') => s[1..].parse::<u32>().ok().and_then(char::from_u32),
                    _ => None,
                };
                if let Some(ch) = decoded {
                    out.push(ch);
                    i += rel_semi + 2;
                    continue;
                }
            }
        }
        out.push(chars[i]);
        i += 1;
    }
    out
}

fn detect_image_mime(bytes: &[u8], content_type: &str, url_str: &str) -> Option<&'static str> {
    if bytes.len() < 4 || bytes.len() > 380_000 {
        return None;
    }
    if bytes.starts_with(b"\x89PNG\r\n\x1a\n") {
        return Some("image/png");
    }
    if bytes.starts_with(&[0xFF, 0xD8, 0xFF]) {
        return Some("image/jpeg");
    }
    if bytes.starts_with(b"GIF87a") || bytes.starts_with(b"GIF89a") {
        return Some("image/gif");
    }
    if bytes.len() >= 12 && &bytes[0..4] == b"RIFF" && &bytes[8..12] == b"WEBP" {
        return Some("image/webp");
    }
    if bytes.starts_with(&[0x00, 0x00, 0x01, 0x00]) {
        return Some("image/x-icon");
    }
    let head = String::from_utf8_lossy(&bytes[..bytes.len().min(512)]).to_ascii_lowercase();
    if head.contains("<svg") {
        return Some("image/svg+xml");
    }
    let ct = content_type.to_ascii_lowercase();
    if ct.contains("image/svg") {
        return Some("image/svg+xml");
    }
    if ct.contains("image/png") {
        return Some("image/png");
    }
    if ct.contains("image/x-icon") || ct.contains("image/vnd.microsoft.icon") {
        return Some("image/x-icon");
    }
    if ct.contains("image/jpeg") {
        return Some("image/jpeg");
    }
    if ct.contains("image/webp") {
        return Some("image/webp");
    }
    if url_str.to_ascii_lowercase().ends_with(".ico")
        && !head.contains("<html")
        && !head.contains("<!doctype")
    {
        return Some("image/x-icon");
    }
    None
}

pub fn parse_lnk_paths(path: &Path) -> (Option<PathBuf>, Option<PathBuf>) {
    let Ok(data) = std::fs::read(path) else {
        return (None, None);
    };
    if data.len() < 0x4C {
        return (None, None);
    }
    let header_size = u32::from_le_bytes([data[0], data[1], data[2], data[3]]);
    if header_size != 0x4C {
        return (None, None);
    }
    let flags = u32::from_le_bytes([data[0x14], data[0x15], data[0x16], data[0x17]]);
    let has_id_list = (flags & 0x01) != 0;
    let has_link_info = (flags & 0x02) != 0;
    let has_name = (flags & 0x04) != 0;
    let has_rel_path = (flags & 0x08) != 0;
    let has_working_dir = (flags & 0x10) != 0;
    let has_arguments = (flags & 0x20) != 0;
    let has_icon_location = (flags & 0x40) != 0;
    let is_unicode = (flags & 0x80) != 0;

    let mut pos = 0x4Cusize;
    if has_id_list {
        if pos + 2 > data.len() {
            return (None, None);
        }
        let id_len = u16::from_le_bytes([data[pos], data[pos + 1]]) as usize;
        pos = pos.saturating_add(2 + id_len);
    }

    let mut target_path: Option<PathBuf> = None;
    if has_link_info && pos + 0x1C <= data.len() {
        let info_start = pos;
        let info_size = u32::from_le_bytes([
            data[info_start],
            data[info_start + 1],
            data[info_start + 2],
            data[info_start + 3],
        ]) as usize;
        let info_hdr_size = u32::from_le_bytes([
            data[info_start + 4],
            data[info_start + 5],
            data[info_start + 6],
            data[info_start + 7],
        ]) as usize;
        let info_flags = u32::from_le_bytes([
            data[info_start + 8],
            data[info_start + 9],
            data[info_start + 10],
            data[info_start + 11],
        ]);
        if (info_flags & 0x01) != 0 && info_start + info_size <= data.len() {
            let info_slice = &data[info_start..info_start + info_size];
            let unicode_path = if info_hdr_size >= 0x24 && info_slice.len() >= 0x24 {
                let off = u32::from_le_bytes([
                    info_slice[0x1C],
                    info_slice[0x1D],
                    info_slice[0x1E],
                    info_slice[0x1F],
                ]) as usize;
                read_utf16_cstr(info_slice, off)
            } else {
                None
            };
            let ansi_path = if info_slice.len() >= 0x14 {
                let off = u32::from_le_bytes([
                    info_slice[0x10],
                    info_slice[0x11],
                    info_slice[0x12],
                    info_slice[0x13],
                ]) as usize;
                read_ansi_cstr(info_slice, off)
            } else {
                None
            };
            if let Some(p) = unicode_path.or(ansi_path) {
                let pb = PathBuf::from(p);
                if pb.is_file() {
                    target_path = Some(pb);
                }
            }
        }
        pos = info_start.saturating_add(info_size);
    }

    let read_counted = |cursor: &mut usize| -> Option<String> {
        if *cursor + 2 > data.len() {
            return None;
        }
        let count = u16::from_le_bytes([data[*cursor], data[*cursor + 1]]) as usize;
        *cursor += 2;
        if is_unicode {
            let byte_len = count.checked_mul(2)?;
            if *cursor + byte_len > data.len() {
                return None;
            }
            let mut units = Vec::with_capacity(count);
            for chunk in data[*cursor..*cursor + byte_len].chunks_exact(2) {
                units.push(u16::from_le_bytes([chunk[0], chunk[1]]));
            }
            *cursor += byte_len;
            Some(String::from_utf16_lossy(&units))
        } else {
            if *cursor + count > data.len() {
                return None;
            }
            let s = String::from_utf8_lossy(&data[*cursor..*cursor + count]).into_owned();
            *cursor += count;
            Some(s)
        }
    };

    if has_name {
        let _ = read_counted(&mut pos);
    }
    if has_rel_path {
        let _ = read_counted(&mut pos);
    }
    if has_working_dir {
        let _ = read_counted(&mut pos);
    }
    if has_arguments {
        let _ = read_counted(&mut pos);
    }
    let icon_location = if has_icon_location {
        read_counted(&mut pos).and_then(|raw| {
            let expanded = expand_system_env(&raw);
            let pb = PathBuf::from(expanded.trim());
            pb.is_file().then_some(pb)
        })
    } else {
        None
    };

    (target_path, icon_location)
}

fn read_utf16_cstr(slice: &[u8], offset: usize) -> Option<String> {
    if offset >= slice.len() {
        return None;
    }
    let mut units = Vec::new();
    let mut pos = offset;
    while pos + 1 < slice.len() {
        let u = u16::from_le_bytes([slice[pos], slice[pos + 1]]);
        if u == 0 {
            break;
        }
        units.push(u);
        pos += 2;
    }
    (!units.is_empty()).then(|| String::from_utf16_lossy(&units))
}

fn read_ansi_cstr(slice: &[u8], offset: usize) -> Option<String> {
    if offset >= slice.len() {
        return None;
    }
    let end = slice[offset..]
        .iter()
        .position(|&b| b == 0)
        .map(|rel| offset + rel)
        .unwrap_or(slice.len());
    if end <= offset {
        return None;
    }
    Some(String::from_utf8_lossy(&slice[offset..end]).into_owned())
}

fn expand_system_env(input: &str) -> String {
    let mut out = String::with_capacity(input.len());
    let chars: Vec<char> = input.chars().collect();
    let mut i = 0;
    while i < chars.len() {
        if chars[i] == '%' {
            if let Some(rel) = chars[i + 1..].iter().position(|&c| c == '%') {
                let name: String = chars[i + 1..i + 1 + rel].iter().collect();
                if !name.is_empty() {
                    if let Ok(val) = std::env::var(&name) {
                        out.push_str(&val);
                        i += rel + 2;
                        continue;
                    }
                }
            }
        }
        out.push(chars[i]);
        i += 1;
    }
    out
}

#[cfg(windows)]
fn decode_html_bytes(bytes: &[u8], content_type: &str) -> String {
    let ct_lower = content_type.to_ascii_lowercase();
    let raw_hint = String::from_utf8_lossy(&bytes[..bytes.len().min(2048)]).to_ascii_lowercase();
    let wants_gbk = ct_lower.contains("gbk")
        || ct_lower.contains("gb2312")
        || ct_lower.contains("gb18030")
        || raw_hint.contains("charset=gbk")
        || raw_hint.contains("charset=gb2312")
        || raw_hint.contains("charset=\"gbk")
        || raw_hint.contains("charset=\"gb2312")
        || raw_hint.contains("charset=gb18030");

    if !wants_gbk {
        if let Ok(utf8) = std::str::from_utf8(bytes) {
            return utf8.to_string();
        }
    }

    use windows_sys::Win32::Globalization::MultiByteToWideChar;
    const CP_GB18030: u32 = 54936;
    if !bytes.is_empty() {
        unsafe {
            let len = MultiByteToWideChar(
                CP_GB18030,
                0,
                bytes.as_ptr(),
                bytes.len() as i32,
                std::ptr::null_mut(),
                0,
            );
            if len > 0 {
                let mut wide = vec![0u16; len as usize];
                let written = MultiByteToWideChar(
                    CP_GB18030,
                    0,
                    bytes.as_ptr(),
                    bytes.len() as i32,
                    wide.as_mut_ptr(),
                    len,
                );
                if written > 0 {
                    return String::from_utf16_lossy(&wide[..written as usize]);
                }
            }
        }
    }
    String::from_utf8_lossy(bytes).into_owned()
}

#[cfg(windows)]
fn winhttp_get(
    raw_url: &str,
    timeout_ms: i32,
    max_bytes: usize,
) -> Result<(Vec<u8>, String), String> {
    use std::ffi::c_void;
    use std::ptr::{null, null_mut};
    use windows_sys::Win32::Networking::WinHttp::{
        WinHttpCloseHandle, WinHttpConnect, WinHttpOpen, WinHttpOpenRequest,
        WinHttpQueryDataAvailable, WinHttpQueryHeaders, WinHttpReadData, WinHttpReceiveResponse,
        WinHttpSendRequest, WinHttpSetOption, WinHttpSetTimeouts,
        WINHTTP_ACCESS_TYPE_AUTOMATIC_PROXY, WINHTTP_FLAG_SECURE, WINHTTP_OPTION_REDIRECT_POLICY,
        WINHTTP_OPTION_REDIRECT_POLICY_ALWAYS, WINHTTP_QUERY_CONTENT_TYPE,
        WINHTTP_QUERY_FLAG_NUMBER, WINHTTP_QUERY_STATUS_CODE,
    };

    fn wide_z(s: &str) -> Vec<u16> {
        s.encode_utf16().chain(std::iter::once(0)).collect()
    }

    let parsed = url::Url::parse(raw_url).map_err(|_| "网址格式无效".to_string())?;
    let host = parsed.host_str().ok_or("网址缺少主机名")?;
    let is_https = parsed.scheme() == "https";
    let port = parsed
        .port_or_known_default()
        .unwrap_or(if is_https { 443 } else { 80 });
    let mut path_and_query = parsed.path().to_string();
    if path_and_query.is_empty() {
        path_and_query.push('/');
    }
    if let Some(q) = parsed.query() {
        path_and_query.push('?');
        path_and_query.push_str(q);
    }

    let ua = wide_z("Mozilla/5.0 (Windows NT 10.0; Win64; x64) AppleWebKit/537.36 (KHTML, like Gecko) Chrome/126.0.0.0 Safari/537.36");
    let host_w = wide_z(host);
    let verb_w = wide_z("GET");
    let path_w = wide_z(&path_and_query);

    unsafe {
        let session = WinHttpOpen(
            ua.as_ptr(),
            WINHTTP_ACCESS_TYPE_AUTOMATIC_PROXY,
            null(),
            null(),
            0,
        );
        if session.is_null() {
            return Err("无法初始化系统网络组件".into());
        }
        let _ = WinHttpSetTimeouts(session, timeout_ms, timeout_ms, timeout_ms, timeout_ms);
        let redirect_policy: u32 = WINHTTP_OPTION_REDIRECT_POLICY_ALWAYS;
        let _ = WinHttpSetOption(
            session,
            WINHTTP_OPTION_REDIRECT_POLICY,
            &redirect_policy as *const u32 as *const c_void,
            std::mem::size_of::<u32>() as u32,
        );

        let connect = WinHttpConnect(session, host_w.as_ptr(), port, 0);
        if connect.is_null() {
            WinHttpCloseHandle(session);
            return Err("无法连接目标站点".into());
        }

        let flags = if is_https { WINHTTP_FLAG_SECURE } else { 0 };
        let request = WinHttpOpenRequest(
            connect,
            verb_w.as_ptr(),
            path_w.as_ptr(),
            null(),
            null(),
            null(),
            flags,
        );
        if request.is_null() {
            WinHttpCloseHandle(connect);
            WinHttpCloseHandle(session);
            return Err("无法创建网络请求".into());
        }

        let sent = WinHttpSendRequest(request, null(), 0, null_mut(), 0, 0, 0);
        if sent == 0 || WinHttpReceiveResponse(request, null_mut()) == 0 {
            WinHttpCloseHandle(request);
            WinHttpCloseHandle(connect);
            WinHttpCloseHandle(session);
            return Err("请求超时或站点拒绝连接".into());
        }

        let mut status_code: u32 = 0;
        let mut status_size: u32 = std::mem::size_of::<u32>() as u32;
        let _ = WinHttpQueryHeaders(
            request,
            WINHTTP_QUERY_STATUS_CODE | WINHTTP_QUERY_FLAG_NUMBER,
            null(),
            &mut status_code as *mut u32 as *mut c_void,
            &mut status_size,
            null_mut(),
        );
        if status_code >= 400 {
            WinHttpCloseHandle(request);
            WinHttpCloseHandle(connect);
            WinHttpCloseHandle(session);
            return Err(format!("站点返回 HTTP {status_code}"));
        }

        let mut ct_buf = [0u16; 256];
        let mut ct_len = (ct_buf.len() * 2) as u32;
        let content_type = if WinHttpQueryHeaders(
            request,
            WINHTTP_QUERY_CONTENT_TYPE,
            null(),
            ct_buf.as_mut_ptr() as *mut c_void,
            &mut ct_len,
            null_mut(),
        ) != 0
        {
            let units = (ct_len as usize) / 2;
            let end = ct_buf[..units.min(ct_buf.len())]
                .iter()
                .position(|&c| c == 0)
                .unwrap_or(units.min(ct_buf.len()));
            String::from_utf16_lossy(&ct_buf[..end])
        } else {
            String::new()
        };

        let mut body = Vec::new();
        loop {
            let mut avail: u32 = 0;
            if WinHttpQueryDataAvailable(request, &mut avail) == 0 || avail == 0 {
                break;
            }
            let remaining = max_bytes.saturating_sub(body.len());
            if remaining == 0 {
                break;
            }
            let to_read = (avail as usize).min(remaining).min(16_384);
            let mut chunk = vec![0u8; to_read];
            let mut read: u32 = 0;
            if WinHttpReadData(
                request,
                chunk.as_mut_ptr() as *mut c_void,
                to_read as u32,
                &mut read,
            ) == 0
                || read == 0
            {
                break;
            }
            body.extend_from_slice(&chunk[..read as usize]);
        }

        WinHttpCloseHandle(request);
        WinHttpCloseHandle(connect);
        WinHttpCloseHandle(session);
        Ok((body, content_type))
    }
}

#[cfg(windows)]
fn list_icon_candidates_windows(kind: &str, target: &str) -> Vec<IconCandidate> {
    let mut out = Vec::new();
    let mut seen = HashSet::new();
    let path = Path::new(target.trim());

    if kind == "文件" {
        if !path.exists() {
            return out;
        }
        let file_name = path
            .file_name()
            .and_then(|v| v.to_str())
            .unwrap_or("文件")
            .to_string();
        let ext = path
            .extension()
            .and_then(|v| v.to_str())
            .map(|v| v.to_ascii_lowercase())
            .unwrap_or_default();

        if matches!(ext.as_str(), "exe" | "dll" | "ico" | "cpl" | "scr") {
            if let Some(main_icon) = extract_icon_png_data_url(path) {
                if seen.insert(main_icon.clone()) {
                    out.push(IconCandidate {
                        id: "file:default".into(),
                        label: format!("{file_name}（默认）"),
                        group: "当前文件".into(),
                        data_url: main_icon,
                    });
                }
            }
            out.extend(extract_all_icons_from_file(
                path,
                "当前文件",
                &file_name,
                24,
                &mut seen,
            ));
            return out;
        }

        if ext == "lnk" {
            if let Some(lnk_icon) = extract_icon_png_data_url(path) {
                if seen.insert(lnk_icon.clone()) {
                    out.push(IconCandidate {
                        id: "lnk:default".into(),
                        label: "快捷方式当前图标".into(),
                        group: "快捷方式".into(),
                        data_url: lnk_icon,
                    });
                }
            }
            let (target_exe, icon_src) = parse_lnk_paths(path);
            if let Some(ref icon_file) = icon_src {
                let label = icon_file
                    .file_name()
                    .and_then(|v| v.to_str())
                    .unwrap_or("图标源");
                out.extend(extract_all_icons_from_file(
                    icon_file,
                    "快捷方式图标源",
                    label,
                    16,
                    &mut seen,
                ));
            }
            if let Some(ref exe_file) = target_exe {
                if icon_src.as_deref() != Some(exe_file.as_path()) {
                    let label = exe_file
                        .file_name()
                        .and_then(|v| v.to_str())
                        .unwrap_or("目标程序");
                    out.extend(extract_all_icons_from_file(
                        exe_file,
                        "目标可执行文件",
                        label,
                        16,
                        &mut seen,
                    ));
                }
            }
            return out;
        }

        if let Some(own) = extract_icon_png_data_url(path) {
            if seen.insert(own.clone()) {
                out.push(IconCandidate {
                    id: "file:shell".into(),
                    label: "文件自身图标".into(),
                    group: "当前文件".into(),
                    data_url: own,
                });
            }
        }
        let opener_exe = if matches!(ext.as_str(), "bat" | "cmd") {
            system32_tool("cmd.exe")
        } else if ext == "ps1" {
            system32_tool(r"WindowsPowerShell\v1.0\powershell.exe")
        } else if !ext.is_empty() {
            associated_executable(&format!(".{ext}"))
        } else {
            None
        };
        if let Some(exe) = opener_exe {
            let label = exe
                .file_name()
                .and_then(|v| v.to_str())
                .unwrap_or("默认应用");
            out.extend(extract_all_icons_from_file(
                &exe,
                "默认打开应用",
                label,
                16,
                &mut seen,
            ));
        }
        return out;
    }

    if kind == "文件夹" {
        if path.is_dir() {
            let exe_files = collect_folder_executables(path, 12);
            let per_file_limit = if exe_files.len() <= 2 { 6 } else { 2 };
            for exe in exe_files {
                if out.len() >= 20 {
                    break;
                }
                let label = exe.file_name().and_then(|v| v.to_str()).unwrap_or("程序");
                out.extend(extract_all_icons_from_file(
                    &exe,
                    "文件夹内程序",
                    label,
                    per_file_limit,
                    &mut seen,
                ));
            }
        }
        out.extend(extract_system_folder_icons(&mut seen));
    }

    out
}

#[cfg(windows)]
fn collect_folder_executables(dir: &Path, limit: usize) -> Vec<PathBuf> {
    let mut found = Vec::new();
    let mut subdirs = Vec::new();
    if let Ok(entries) = std::fs::read_dir(dir) {
        for entry in entries.flatten() {
            let p = entry.path();
            if p.is_file() {
                let ext = p
                    .extension()
                    .and_then(|v| v.to_str())
                    .map(|v| v.to_ascii_lowercase())
                    .unwrap_or_default();
                if matches!(ext.as_str(), "exe" | "ico") {
                    found.push(p);
                    if found.len() >= limit {
                        return found;
                    }
                }
            } else if p.is_dir() && subdirs.len() < 12 {
                subdirs.push(p);
            }
        }
    }
    for sub in subdirs {
        if found.len() >= limit {
            break;
        }
        if let Ok(entries) = std::fs::read_dir(sub) {
            for entry in entries.flatten() {
                let p = entry.path();
                if p.is_file() {
                    let ext = p
                        .extension()
                        .and_then(|v| v.to_str())
                        .map(|v| v.to_ascii_lowercase())
                        .unwrap_or_default();
                    if matches!(ext.as_str(), "exe" | "ico") {
                        found.push(p);
                        if found.len() >= limit {
                            return found;
                        }
                    }
                }
            }
        }
    }
    found
}

#[cfg(windows)]
fn extract_system_folder_icons(seen: &mut HashSet<String>) -> Vec<IconCandidate> {
    use std::os::windows::ffi::OsStrExt;
    use windows_sys::Win32::UI::Shell::ExtractIconExW;
    use windows_sys::Win32::UI::WindowsAndMessaging::HICON;

    let Some(shell32) = system32_tool("shell32.dll") else {
        return Vec::new();
    };
    let wide: Vec<u16> = shell32
        .as_os_str()
        .encode_wide()
        .chain(std::iter::once(0))
        .collect();
    let picks: &[(i32, &str)] = &[
        (3, "经典文件夹"),
        (4, "打开文件夹"),
        (15, "此电脑"),
        (18, "网络目录"),
        (21, "工具设置"),
        (35, "主页目录"),
        (43, "星标收藏"),
        (45, "归档目录"),
        (110, "共享目录"),
        (126, "文档"),
        (127, "图片"),
        (128, "音乐"),
        (129, "视频"),
        (137, "应用工具"),
        (165, "开发组件"),
        (166, "安全目录"),
        (210, "搜索目录"),
        (235, "收藏夹"),
    ];
    let mut out = Vec::new();
    for &(index, label) in picks {
        let mut large: HICON = std::ptr::null_mut();
        let count =
            unsafe { ExtractIconExW(wide.as_ptr(), index, &mut large, std::ptr::null_mut(), 1) };
        if count > 0 && !large.is_null() {
            if let Some(data_url) = hicon_to_png_data_url(large) {
                if seen.insert(data_url.clone()) {
                    out.push(IconCandidate {
                        id: format!("sys:shell32:{index}"),
                        label: label.to_string(),
                        group: "系统自带图标".into(),
                        data_url,
                    });
                }
            }
        }
    }
    out
}

#[cfg(windows)]
fn extract_all_icons_from_file(
    path: &Path,
    group: &str,
    label_prefix: &str,
    limit: usize,
    seen: &mut HashSet<String>,
) -> Vec<IconCandidate> {
    use std::os::windows::ffi::OsStrExt;
    use windows_sys::Win32::UI::Shell::ExtractIconExW;
    use windows_sys::Win32::UI::WindowsAndMessaging::HICON;

    let wide: Vec<u16> = path
        .as_os_str()
        .encode_wide()
        .chain(std::iter::once(0))
        .collect();
    let total = unsafe {
        ExtractIconExW(
            wide.as_ptr(),
            -1,
            std::ptr::null_mut(),
            std::ptr::null_mut(),
            0,
        )
    };
    if total == 0 || total == u32::MAX {
        return Vec::new();
    }
    let want = (total as usize).min(limit);
    let mut large_icons: Vec<HICON> = vec![std::ptr::null_mut(); want];
    let extracted = unsafe {
        ExtractIconExW(
            wide.as_ptr(),
            0,
            large_icons.as_mut_ptr(),
            std::ptr::null_mut(),
            want as u32,
        )
    } as usize;
    let mut out = Vec::new();
    for (idx, hicon) in large_icons.into_iter().take(extracted).enumerate() {
        if hicon.is_null() {
            continue;
        }
        if let Some(data_url) = hicon_to_png_data_url(hicon) {
            if seen.insert(data_url.clone()) {
                let label = if extracted == 1 {
                    label_prefix.to_string()
                } else {
                    format!("{label_prefix} #{}", idx + 1)
                };
                out.push(IconCandidate {
                    id: format!("res:{}:{idx}", path.to_string_lossy()),
                    label,
                    group: group.to_string(),
                    data_url,
                });
            }
        }
    }
    out
}
#[cfg(not(windows))]
fn resolve_file_icon_impl(_target: &str) -> Option<String> {
    None
}

#[cfg(windows)]
fn resolve_file_icon_impl(target: &str) -> Option<String> {
    use std::path::Path;

    let path = Path::new(target);
    if !path.exists() {
        return None;
    }

    let ext = path
        .extension()
        .and_then(|value| value.to_str())
        .map(|value| value.to_ascii_lowercase())
        .unwrap_or_default();

    // Shortcuts and executables show the file's own icon directly.
    if matches!(ext.as_str(), "exe" | "lnk" | "msi" | "ico" | "scr" | "cpl") {
        return extract_icon_png_data_url(path);
    }

    // Batch scripts run via Command Prompt (cmd.exe); prefer cmd.exe's app icon.
    if matches!(ext.as_str(), "bat" | "cmd") {
        if let Some(cmd_exe) = system32_tool("cmd.exe") {
            if let Some(icon) = extract_icon_png_data_url(&cmd_exe) {
                return Some(icon);
            }
        }
        return extract_icon_png_data_url(path);
    }

    // Documents and other files opened by an external app: prefer that app's icon.
    if !ext.is_empty() {
        if let Some(assoc_exe) = associated_executable(&format!(".{ext}")) {
            if let Some(icon) = extract_icon_png_data_url(&assoc_exe) {
                return Some(icon);
            }
        }
        if ext == "ps1" {
            if let Some(ps_exe) = system32_tool(r"WindowsPowerShell\v1.0\powershell.exe") {
                if let Some(icon) = extract_icon_png_data_url(&ps_exe) {
                    return Some(icon);
                }
            }
        }
    }

    // Fallback to the file's own Windows shell icon.
    extract_icon_png_data_url(path)
}

#[cfg(windows)]
fn system32_tool(relative: &str) -> Option<std::path::PathBuf> {
    let root = std::env::var_os("SystemRoot").unwrap_or_else(|| "C:\\Windows".into());
    let candidate = std::path::PathBuf::from(root)
        .join("System32")
        .join(relative);
    candidate.is_file().then_some(candidate)
}

#[cfg(windows)]
fn associated_executable(dot_ext: &str) -> Option<std::path::PathBuf> {
    use std::ffi::OsStr;
    use std::os::windows::ffi::OsStrExt;
    use std::path::PathBuf;
    use windows_sys::Win32::UI::Shell::{AssocQueryStringW, ASSOCF_NONE, ASSOCSTR_EXECUTABLE};

    let wide_ext: Vec<u16> = OsStr::new(dot_ext)
        .encode_wide()
        .chain(std::iter::once(0))
        .collect();
    let mut len: u32 = 0;
    unsafe {
        AssocQueryStringW(
            ASSOCF_NONE as _,
            ASSOCSTR_EXECUTABLE,
            wide_ext.as_ptr(),
            std::ptr::null(),
            std::ptr::null_mut(),
            &mut len,
        );
    }
    if len <= 1 {
        return None;
    }
    let mut buf = vec![0u16; len as usize];
    let hr = unsafe {
        AssocQueryStringW(
            ASSOCF_NONE as _,
            ASSOCSTR_EXECUTABLE,
            wide_ext.as_ptr(),
            std::ptr::null(),
            buf.as_mut_ptr(),
            &mut len,
        )
    };
    if hr < 0 {
        return None;
    }
    let end = buf.iter().position(|&c| c == 0).unwrap_or(buf.len());
    let exe_str = String::from_utf16_lossy(&buf[..end]).trim().to_string();
    if exe_str.is_empty() || exe_str == "%1" {
        return None;
    }
    let candidate = PathBuf::from(exe_str);
    candidate.is_file().then_some(candidate)
}

#[cfg(windows)]
fn extract_hicon_without_overlay(
    wide_path: &[u16],
) -> Option<windows_sys::Win32::UI::WindowsAndMessaging::HICON> {
    use windows_sys::core::GUID;
    use windows_sys::Win32::UI::Controls::{ImageList_GetIcon, ILD_TRANSPARENT};
    use windows_sys::Win32::UI::Shell::{
        SHGetFileInfoW, SHGetImageList, SHFILEINFOW, SHGFI_ICON, SHGFI_LARGEICON,
        SHGFI_SYSICONINDEX, SHIL_EXTRALARGE,
    };

    static SYSTEM_IMAGELIST: OnceLock<usize> = OnceLock::new();

    // Use system image list (SHIL_EXTRALARGE = 48x48) + ILD_TRANSPARENT so .lnk shortcuts
    // get the clean target/custom icon with zero shortcut-arrow overlay.
    let mut shfi: SHFILEINFOW = unsafe { std::mem::zeroed() };
    let idx_res = unsafe {
        SHGetFileInfoW(
            wide_path.as_ptr(),
            0,
            &mut shfi,
            std::mem::size_of::<SHFILEINFOW>() as u32,
            SHGFI_SYSICONINDEX,
        )
    };
    if idx_res != 0 {
        let himl_addr = *SYSTEM_IMAGELIST.get_or_init(|| {
            let iid_iimagelist = GUID::from_u128(0x46EB_5926_582E_4017_9FDF_E899_8DAA_0950);
            let mut himl: *mut core::ffi::c_void = std::ptr::null_mut();
            let hr = unsafe { SHGetImageList(SHIL_EXTRALARGE as i32, &iid_iimagelist, &mut himl) };
            if hr >= 0 && !himl.is_null() {
                himl as usize
            } else {
                0
            }
        });
        if himl_addr != 0 {
            let hicon = unsafe { ImageList_GetIcon(himl_addr as _, shfi.iIcon, ILD_TRANSPARENT) };
            if !hicon.is_null() {
                return Some(hicon);
            }
        }
    }

    // Fallback to SHGetFileInfoW large icon if system image list is unavailable.
    let mut fallback_info: SHFILEINFOW = unsafe { std::mem::zeroed() };
    let res = unsafe {
        SHGetFileInfoW(
            wide_path.as_ptr(),
            0,
            &mut fallback_info,
            std::mem::size_of::<SHFILEINFOW>() as u32,
            SHGFI_ICON | SHGFI_LARGEICON,
        )
    };
    if res != 0 && !fallback_info.hIcon.is_null() {
        Some(fallback_info.hIcon)
    } else {
        None
    }
}

#[cfg(windows)]
fn extract_icon_png_data_url(path: &std::path::Path) -> Option<String> {
    use std::os::windows::ffi::OsStrExt;
    use windows_sys::Win32::System::Com::{CoInitializeEx, COINIT_APARTMENTTHREADED};

    unsafe {
        let _ = CoInitializeEx(std::ptr::null(), COINIT_APARTMENTTHREADED as u32);
    }

    let wide_path: Vec<u16> = path
        .as_os_str()
        .encode_wide()
        .chain(std::iter::once(0))
        .collect();
    let hicon = extract_hicon_without_overlay(&wide_path)?;
    hicon_to_png_data_url(hicon)
}

#[cfg(windows)]
fn hicon_to_png_data_url(
    hicon: windows_sys::Win32::UI::WindowsAndMessaging::HICON,
) -> Option<String> {
    use windows_sys::Win32::Graphics::Gdi::{
        DeleteObject, GetDC, GetDIBits, GetObjectW, ReleaseDC, BITMAP, BITMAPINFO,
        BITMAPINFOHEADER, BI_RGB, DIB_RGB_COLORS,
    };
    use windows_sys::Win32::UI::WindowsAndMessaging::{DestroyIcon, GetIconInfo, ICONINFO};

    let rgba_result = unsafe {
        let mut icon_info: ICONINFO = std::mem::zeroed();
        if GetIconInfo(hicon, &mut icon_info) == 0 {
            DestroyIcon(hicon);
            return None;
        }
        let color_bmp = icon_info.hbmColor;
        let mask_bmp = icon_info.hbmMask;

        let extracted = (|| -> Option<(u32, u32, Vec<u8>)> {
            let source_bmp = if !color_bmp.is_null() {
                color_bmp
            } else {
                mask_bmp
            };
            if source_bmp.is_null() {
                return None;
            }
            let mut bmp: BITMAP = std::mem::zeroed();
            if GetObjectW(
                source_bmp as _,
                std::mem::size_of::<BITMAP>() as i32,
                &mut bmp as *mut BITMAP as _,
            ) == 0
            {
                return None;
            }
            let width = bmp.bmWidth;
            let height = if color_bmp.is_null() {
                bmp.bmHeight / 2
            } else {
                bmp.bmHeight
            };
            if width <= 0 || height <= 0 || width > 512 || height > 512 {
                return None;
            }

            let hdc = GetDC(std::ptr::null_mut());
            if hdc.is_null() {
                return None;
            }

            let pixel_count = (width as usize) * (height as usize);
            let mut bgra = vec![0u8; pixel_count * 4];
            let mut bmi = BITMAPINFO {
                bmiHeader: BITMAPINFOHEADER {
                    biSize: std::mem::size_of::<BITMAPINFOHEADER>() as u32,
                    biWidth: width,
                    biHeight: -height,
                    biPlanes: 1,
                    biBitCount: 32,
                    biCompression: BI_RGB,
                    biSizeImage: 0,
                    biXPelsPerMeter: 0,
                    biYPelsPerMeter: 0,
                    biClrUsed: 0,
                    biClrImportant: 0,
                },
                bmiColors: [std::mem::zeroed()],
            };

            let target_bmp = if !color_bmp.is_null() {
                color_bmp
            } else {
                mask_bmp
            };
            let copied = GetDIBits(
                hdc,
                target_bmp,
                0,
                height as u32,
                bgra.as_mut_ptr() as _,
                &mut bmi,
                DIB_RGB_COLORS,
            );
            if copied == 0 {
                ReleaseDC(std::ptr::null_mut(), hdc);
                return None;
            }

            let has_alpha = !color_bmp.is_null() && bgra.chunks_exact(4).any(|px| px[3] != 0);
            let mut mask_bgra = Vec::new();
            if !has_alpha && !mask_bmp.is_null() {
                mask_bgra.resize(pixel_count * 4, 0);
                let mut mask_bmi = bmi;
                GetDIBits(
                    hdc,
                    mask_bmp,
                    0,
                    height as u32,
                    mask_bgra.as_mut_ptr() as _,
                    &mut mask_bmi,
                    DIB_RGB_COLORS,
                );
            }
            ReleaseDC(std::ptr::null_mut(), hdc);

            let mut rgba = vec![0u8; pixel_count * 4];
            for i in 0..pixel_count {
                let offset = i * 4;
                rgba[offset] = bgra[offset + 2];
                rgba[offset + 1] = bgra[offset + 1];
                rgba[offset + 2] = bgra[offset];
                rgba[offset + 3] = if has_alpha {
                    bgra[offset + 3]
                } else if !mask_bgra.is_empty() {
                    if mask_bgra[offset] == 0 {
                        255
                    } else {
                        0
                    }
                } else {
                    255
                };
            }
            Some((width as u32, height as u32, rgba))
        })();

        if !color_bmp.is_null() {
            DeleteObject(color_bmp as _);
        }
        if !mask_bmp.is_null() {
            DeleteObject(mask_bmp as _);
        }
        DestroyIcon(hicon);
        extracted
    };

    let (width, height, rgba) = rgba_result?;
    let mut png_bytes = Vec::new();
    {
        let mut encoder = png::Encoder::new(&mut png_bytes, width, height);
        encoder.set_color(png::ColorType::Rgba);
        encoder.set_depth(png::BitDepth::Eight);
        let mut writer = encoder.write_header().ok()?;
        writer.write_image_data(&rgba).ok()?;
    }
    let encoded = base64::engine::general_purpose::STANDARD.encode(png_bytes);
    Some(format!("data:image/png;base64,{encoded}"))
}

#[cfg(all(test, windows))]
mod tests {
    use super::*;

    #[test]
    fn resolves_icons_for_exe_bat_txt_and_skips_folder_or_url() {
        let tmp = tempfile::tempdir().unwrap();
        let txt = tmp.path().join("sample.txt");
        let bat = tmp.path().join("run.bat");
        let pdf = tmp.path().join("doc.pdf");
        std::fs::write(&txt, b"hello").unwrap();
        std::fs::write(&bat, b"@echo off\r\n").unwrap();
        std::fs::write(&pdf, b"%PDF-1.4\r\n").unwrap();

        let txt_icon = resolve_item_icon("文件", txt.to_str().unwrap());
        let bat_icon = resolve_item_icon("文件", bat.to_str().unwrap());
        let pdf_icon = resolve_item_icon("文件", pdf.to_str().unwrap());
        let exe_icon = resolve_item_icon("文件", r"C:\Windows\System32\notepad.exe");

        assert!(txt_icon
            .as_deref()
            .is_some_and(|v| v.starts_with("data:image/png;base64,")));
        assert!(bat_icon
            .as_deref()
            .is_some_and(|v| v.starts_with("data:image/png;base64,")));
        assert!(pdf_icon
            .as_deref()
            .is_some_and(|v| v.starts_with("data:image/png;base64,")));
        assert!(exe_icon
            .as_deref()
            .is_some_and(|v| v.starts_with("data:image/png;base64,")));
        assert!(resolve_item_icon("文件夹", tmp.path().to_str().unwrap()).is_none());
        assert!(resolve_item_icon("网址", "https://example.com").is_none());
    }

    #[test]
    fn lists_multi_icons_for_file_and_system_icons_for_folder() {
        let shell_icons = list_icon_candidates("文件", r"C:\Windows\System32\shell32.dll");
        assert!(
            shell_icons.len() >= 10,
            "expected multiple embedded icons from shell32.dll, got {}",
            shell_icons.len()
        );
        let tmp = tempfile::tempdir().unwrap();
        std::fs::copy(
            r"C:\Windows\System32\notepad.exe",
            tmp.path().join("notepad.exe"),
        )
        .unwrap();
        let folder_icons = list_icon_candidates("文件夹", tmp.path().to_str().unwrap());
        assert!(
            folder_icons.iter().any(|c| c.group == "系统自带图标"),
            "expected system folder icon candidates"
        );
        assert!(
            folder_icons.iter().any(|c| c.group == "文件夹内程序"),
            "expected executable icons discovered inside folder"
        );
    }

    #[test]
    fn extracts_html_title_entities_and_favicon_links() {
        let html = r#"
        <html><head>
          <title>  GitHub &amp; ShineKy &#8212; 闪启  </title>
          <link rel="shortcut icon" href="/assets/favicon.ico">
          <link rel="apple-touch-icon" href="https://cdn.example.com/apple.png">
        </head></html>
        "#;
        assert_eq!(
            extract_html_title(html).as_deref(),
            Some("GitHub & ShineKy — 闪启")
        );
        let hrefs = extract_favicon_hrefs(html);
        assert_eq!(
            hrefs,
            vec!["/assets/favicon.ico", "https://cdn.example.com/apple.png"]
        );
    }

    fn make_noisy_png(width: u32, height: u32) -> Vec<u8> {
        let mut rgba = vec![0u8; (width * height * 4) as usize];
        let mut seed: u32 = 0x1234_5678;
        for px in rgba.chunks_exact_mut(4) {
            seed = seed.wrapping_mul(1664525).wrapping_add(1013904223);
            px[0] = (seed >> 24) as u8;
            px[1] = (seed >> 16) as u8;
            px[2] = (seed >> 8) as u8;
            px[3] = 255;
        }
        let mut out = Vec::new();
        {
            let mut encoder = png::Encoder::new(&mut out, width, height);
            encoder.set_color(png::ColorType::Rgba);
            encoder.set_depth(png::BitDepth::Eight);
            let mut writer = encoder.write_header().unwrap();
            writer.write_image_data(&rgba).unwrap();
        }
        out
    }

    #[test]
    fn scans_local_icon_dirs_recursively_with_search_pagination_and_skip_hidden() {
        let tmp = tempfile::tempdir().unwrap();
        let pack_a = tmp.path().join("CraftEcho");
        let nested = pack_a.join("drawable-nodpi");
        let git_dir = pack_a.join(".git");
        let pack_b = tmp.path().join("Thiings");
        std::fs::create_dir_all(&nested).unwrap();
        std::fs::create_dir_all(&git_dir).unwrap();
        std::fs::create_dir_all(&pack_b).unwrap();

        let tiny_svg = b"<svg xmlns='http://www.w3.org/2000/svg' width='24' height='24'><rect width='24' height='24'/></svg>";
        std::fs::write(nested.join("wechat.svg"), tiny_svg).unwrap();
        std::fs::write(nested.join("telegram.svg"), tiny_svg).unwrap();
        std::fs::write(nested.join("readme.txt"), b"ignore me").unwrap();
        std::fs::write(git_dir.join("hidden.svg"), tiny_svg).unwrap();
        std::fs::write(pack_b.join("rune-stone.png"), make_noisy_png(32, 32)).unwrap();

        let missing = tmp.path().join("NotExists");
        let dirs = vec![
            pack_a.to_string_lossy().to_string(),
            pack_b.to_string_lossy().to_string(),
            missing.to_string_lossy().to_string(),
        ];

        let page1 = scan_local_icon_dirs(&dirs, None, None, 0, 2, true);
        assert_eq!(page1.total, 3);
        assert_eq!(page1.matched, 3);
        assert_eq!(page1.items.len(), 2);
        assert!(page1.has_more);
        assert_eq!(page1.missing_dirs.len(), 1);
        assert_eq!(page1.sources, vec!["CraftEcho", "Thiings"]);

        let page2 = scan_local_icon_dirs(&dirs, None, None, 2, 2, false);
        assert_eq!(page2.items.len(), 1);
        assert!(!page2.has_more);

        let searched = scan_local_icon_dirs(&dirs, Some("rune thiings"), None, 0, 10, false);
        assert_eq!(searched.matched, 1);
        assert_eq!(searched.items[0].name, "rune-stone");
        assert!(searched.items[0]
            .data_url
            .starts_with("data:image/png;base64,"));

        let filtered_src = scan_local_icon_dirs(&dirs, None, Some("CraftEcho"), 0, 10, false);
        assert_eq!(filtered_src.matched, 2);
        assert!(filtered_src
            .items
            .iter()
            .all(|i| i.source_dir == "CraftEcho"));
    }

    #[test]
    fn auto_downscales_oversized_png_in_custom_and_local_loader() {
        let tmp = tempfile::tempdir().unwrap();
        let big_png = make_noisy_png(512, 512);
        assert!(
            big_png.len() > 380_000,
            "expected noisy 512x512 png > 380KB, got {}",
            big_png.len()
        );
        let file = tmp.path().join("thiings-3d.png");
        std::fs::write(&file, &big_png).unwrap();

        let picked = load_custom_icon_file(&file).expect("should auto-downscale oversized png");
        assert_eq!(picked.len(), 1);
        assert!(picked[0].data_url.starts_with("data:image/png;base64,"));
        let raw_b64 = picked[0]
            .data_url
            .strip_prefix("data:image/png;base64,")
            .unwrap();
        let decoded_png = base64::engine::general_purpose::STANDARD
            .decode(raw_b64)
            .unwrap();
        let decoder = png::Decoder::new(std::io::Cursor::new(&decoded_png));
        let reader = decoder.read_info().unwrap();
        assert_eq!(reader.info().width, 128);
        assert_eq!(reader.info().height, 128);

        let local_url = load_local_icon_data(&file).expect("local loader should downscale png");
        assert!(local_url.starts_with("data:image/png;base64,"));
    }
}
