// ShineKy (闪启) - Windows Quick Launcher
// Copyright (C) 2026 Wendell Dai
// SPDX-License-Identifier: GPL-3.0-only

use serde::{Deserialize, Serialize};
use std::collections::VecDeque;
use std::io::Read;
use std::sync::{Arc, Mutex, OnceLock};

const META_BR: &[u8] = include_bytes!("../assets/withicons/meta.json.br");

fn style_brotli_bytes(style: &str) -> Option<&'static [u8]> {
    match style {
        "anime" => Some(include_bytes!("../assets/withicons/anime.json.br")),
        "bauhaus" => Some(include_bytes!("../assets/withicons/bauhaus.json.br")),
        "bento" => Some(include_bytes!("../assets/withicons/bento.json.br")),
        "blueprint" => Some(include_bytes!("../assets/withicons/blueprint.json.br")),
        "brutal" => Some(include_bytes!("../assets/withicons/brutal.json.br")),
        "christmas" => Some(include_bytes!("../assets/withicons/christmas.json.br")),
        "chrome" => Some(include_bytes!("../assets/withicons/chrome.json.br")),
        "clay" => Some(include_bytes!("../assets/withicons/clay.json.br")),
        "coquette" => Some(include_bytes!("../assets/withicons/coquette.json.br")),
        "dock" => Some(include_bytes!("../assets/withicons/dock.json.br")),
        "duo" => Some(include_bytes!("../assets/withicons/duo.json.br")),
        "engrave" => Some(include_bytes!("../assets/withicons/engrave.json.br")),
        "glass" => Some(include_bytes!("../assets/withicons/glass.json.br")),
        "gloss" => Some(include_bytes!("../assets/withicons/gloss.json.br")),
        "gothic" => Some(include_bytes!("../assets/withicons/gothic.json.br")),
        "halloween" => Some(include_bytes!("../assets/withicons/halloween.json.br")),
        "kawaii" => Some(include_bytes!("../assets/withicons/kawaii.json.br")),
        "line" => Some(include_bytes!("../assets/withicons/line.json.br")),
        "liquid" => Some(include_bytes!("../assets/withicons/liquid.json.br")),
        "lunar" => Some(include_bytes!("../assets/withicons/lunar.json.br")),
        "luxe" => Some(include_bytes!("../assets/withicons/luxe.json.br")),
        "pastel" => Some(include_bytes!("../assets/withicons/pastel.json.br")),
        "pixel" => Some(include_bytes!("../assets/withicons/pixel.json.br")),
        "plush" => Some(include_bytes!("../assets/withicons/plush.json.br")),
        "rangoli" => Some(include_bytes!("../assets/withicons/rangoli.json.br")),
        "retro" => Some(include_bytes!("../assets/withicons/retro.json.br")),
        "sketch" => Some(include_bytes!("../assets/withicons/sketch.json.br")),
        "skeuo" => Some(include_bytes!("../assets/withicons/skeuo.json.br")),
        "soft3d" => Some(include_bytes!("../assets/withicons/soft3d.json.br")),
        "solid" => Some(include_bytes!("../assets/withicons/solid.json.br")),
        "sticker" => Some(include_bytes!("../assets/withicons/sticker.json.br")),
        "suite" => Some(include_bytes!("../assets/withicons/suite.json.br")),
        "utsav" => Some(include_bytes!("../assets/withicons/utsav.json.br")),
        "valentine" => Some(include_bytes!("../assets/withicons/valentine.json.br")),
        _ => None,
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct WithIconsStyleInfo {
    pub name: String,
    pub title: String,
    pub label_zh: String,
    pub group: String,
    pub palette: bool,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct WithIconsCategoryInfo {
    pub id: String,
    pub label_zh: String,
    pub count: usize,
}

#[derive(Debug, Clone, Deserialize)]
struct IconMetaEntry {
    name: String,
    category: String,
    category_zh: String,
    q: String,
}

#[derive(Debug, Clone, Deserialize)]
struct RawMetaBundle {
    version: String,
    styles: Vec<WithIconsStyleInfo>,
    categories: Vec<WithIconsCategoryInfo>,
    icons: Vec<IconMetaEntry>,
}

#[derive(Debug, Clone, Serialize)]
pub struct WithIconsCatalogInfo {
    pub version: String,
    pub total_icons: usize,
    pub total_styles: usize,
    pub total_variants: usize,
    pub styles: Vec<WithIconsStyleInfo>,
    pub categories: Vec<WithIconsCategoryInfo>,
}

#[derive(Debug, Clone, Serialize)]
pub struct WithIconsItem {
    pub name: String,
    pub category: String,
    pub category_zh: String,
    pub style: String,
    pub palette: bool,
    pub svg: String,
}

#[derive(Debug, Clone, Serialize)]
pub struct WithIconsPage {
    pub total: usize,
    pub matched: usize,
    pub offset: usize,
    pub has_more: bool,
    pub style: String,
    pub style_palette: bool,
    pub items: Vec<WithIconsItem>,
}

const MAX_CACHED_STYLES: usize = 4;

static META_CACHE: OnceLock<Result<RawMetaBundle, String>> = OnceLock::new();
static STYLE_CACHE: OnceLock<Mutex<VecDeque<(String, Arc<Vec<String>>)>>> = OnceLock::new();

fn decompress_brotli(input: &[u8]) -> Result<Vec<u8>, String> {
    let mut reader = brotli_decompressor::Decompressor::new(input, 32 * 1024);
    let mut out = Vec::new();
    reader
        .read_to_end(&mut out)
        .map_err(|e| format!("解压 WithIcons 数据失败：{e}"))?;
    Ok(out)
}

fn get_meta() -> Result<&'static RawMetaBundle, String> {
    let res = META_CACHE.get_or_init(|| {
        let bytes = decompress_brotli(META_BR)?;
        serde_json::from_slice::<RawMetaBundle>(&bytes)
            .map_err(|e| format!("解析 WithIcons 元数据失败：{e}"))
    });
    match res {
        Ok(meta) => Ok(meta),
        Err(err) => Err(err.clone()),
    }
}

fn load_style_svgs(style: &str) -> Result<Arc<Vec<String>>, String> {
    let cache = STYLE_CACHE.get_or_init(|| Mutex::new(VecDeque::new()));
    if let Ok(mut guard) = cache.lock() {
        if let Some(pos) = guard.iter().position(|(k, _)| k == style) {
            if let Some(entry) = guard.remove(pos) {
                let cloned = Arc::clone(&entry.1);
                guard.push_back(entry);
                return Ok(cloned);
            }
        }
    }

    let compressed =
        style_brotli_bytes(style).ok_or_else(|| format!("未知的 WithIcons 风格：{style}"))?;
    let bytes = decompress_brotli(compressed)?;
    let svgs: Vec<String> = serde_json::from_slice(&bytes)
        .map_err(|e| format!("解析 WithIcons 风格 {style} 失败：{e}"))?;
    let arc = Arc::new(svgs);

    if let Ok(mut guard) = cache.lock() {
        if !guard.iter().any(|(k, _)| k == style) {
            if guard.len() >= MAX_CACHED_STYLES {
                guard.pop_front();
            }
            guard.push_back((style.to_string(), Arc::clone(&arc)));
        }
    }

    Ok(arc)
}

pub fn catalog_info() -> Result<WithIconsCatalogInfo, String> {
    let meta = get_meta()?;
    let total_icons = meta.icons.len();
    let total_styles = meta.styles.len();
    Ok(WithIconsCatalogInfo {
        version: meta.version.clone(),
        total_icons,
        total_styles,
        total_variants: total_icons * total_styles,
        styles: meta.styles.clone(),
        categories: meta.categories.clone(),
    })
}

pub fn query_icons(
    style: &str,
    query: Option<&str>,
    category: Option<&str>,
    offset: usize,
    limit: usize,
) -> Result<WithIconsPage, String> {
    let meta = get_meta()?;
    let clean_style = style.trim();
    let style_meta = meta
        .styles
        .iter()
        .find(|s| s.name == clean_style)
        .ok_or_else(|| format!("未知的 WithIcons 风格：{clean_style}"))?;
    let svgs = load_style_svgs(clean_style)?;
    if svgs.len() != meta.icons.len() {
        return Err(format!(
            "WithIcons 风格 {clean_style} 图标数量不匹配（{} vs {}）",
            svgs.len(),
            meta.icons.len()
        ));
    }

    let tokens: Vec<String> = query
        .unwrap_or("")
        .split_whitespace()
        .map(|s| s.to_lowercase())
        .filter(|s| !s.is_empty())
        .collect();
    let cat_filter = category
        .map(str::trim)
        .filter(|s| !s.is_empty() && *s != "all" && *s != "全部");

    let matched_indices: Vec<usize> = meta
        .icons
        .iter()
        .enumerate()
        .filter(|(_, entry)| {
            if let Some(cat) = cat_filter {
                if entry.category != cat {
                    return false;
                }
            }
            if tokens.is_empty() {
                return true;
            }
            tokens.iter().all(|tok| entry.q.contains(tok))
        })
        .map(|(idx, _)| idx)
        .collect();

    let total = meta.icons.len();
    let matched = matched_indices.len();
    let safe_limit = limit.clamp(1, 120);
    let safe_offset = offset.min(matched);
    let end = (safe_offset + safe_limit).min(matched);

    let items = matched_indices[safe_offset..end]
        .iter()
        .map(|&idx| {
            let entry = &meta.icons[idx];
            WithIconsItem {
                name: entry.name.clone(),
                category: entry.category.clone(),
                category_zh: entry.category_zh.clone(),
                style: style_meta.name.clone(),
                palette: style_meta.palette,
                svg: svgs[idx].clone(),
            }
        })
        .collect();

    Ok(WithIconsPage {
        total,
        matched,
        offset: safe_offset,
        has_more: end < matched,
        style: style_meta.name.clone(),
        style_palette: style_meta.palette,
        items,
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn loads_full_withicons_catalog_and_decompresses_all_34_styles() {
        let info = catalog_info().expect("catalog metadata should load");
        assert_eq!(info.total_icons, 1200);
        assert_eq!(info.total_styles, 34);
        assert_eq!(info.total_variants, 40800);

        for st in &info.styles {
            let svgs = load_style_svgs(&st.name)
                .unwrap_or_else(|e| panic!("style {} failed to decompress: {e}", st.name));
            assert_eq!(
                svgs.len(),
                1200,
                "style {} should contain 1200 icons",
                st.name
            );
            assert!(
                svgs[0].starts_with("<svg"),
                "style {} first entry should be valid SVG",
                st.name
            );
        }
    }

    #[test]
    fn queries_withicons_by_english_chinese_category_and_pagination() {
        let page1 = query_icons("dock", Some("火箭"), None, 0, 20).unwrap();
        assert!(page1.matched >= 1);
        assert!(page1.items.iter().any(|i| i.name == "rocket"));
        assert!(page1.style_palette);

        let page_ai = query_icons("soft3d", None, Some("ai"), 0, 10).unwrap();
        assert!(page_ai.matched >= 10);
        assert_eq!(page_ai.items.len(), 10);
        assert!(page_ai.items.iter().all(|i| i.category == "ai"));

        let page_line = query_icons("line", Some("folder"), Some("files"), 0, 12).unwrap();
        assert!(!page_line.style_palette);
        assert!(page_line.matched >= 5);
        assert!(page_line.items.iter().all(|i| i.svg.starts_with("<svg")));
    }
}
