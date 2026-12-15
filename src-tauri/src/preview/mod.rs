// ShineKy (闪启) - Windows Quick Launcher
// Copyright (C) 2026 Wendell Dai
// SPDX-License-Identifier: GPL-3.0-only

//! File preview: probing, directory listing, paged text reads and the
//! `preview-asset://` scheme that hands file bytes to the webview.
//!
//! Security model: the scheme only serves paths that were explicitly
//! registered by `preview_open` for the current session, never serves
//! executable/script extensions, and derives `Content-Type` from the file
//! magic rather than from the extension.

pub mod archive;
pub mod explorer_selection;
pub mod natural_size;
pub mod protocol;
pub mod window_fit;

use serde::Serialize;
use std::path::{Path, PathBuf};

/// Result of a preview request. `path` is the item to preview; `folder` is
/// its parent directory so the window can offer sibling navigation.
#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct PreviewTarget {
    pub path: String,
    pub folder: String,
    pub is_dir: bool,
    pub source: &'static str,
}

/// Resolve the hotkey into a concrete target by asking the shell what is
/// selected in the foreground Explorer window or on the desktop.
pub fn resolve_target(foreground: isize) -> Option<PreviewTarget> {
    let selection = explorer_selection::selected_items(foreground)?;
    let first = selection.items.into_iter().next()?;
    let path = Path::new(&first);
    if !path.exists() {
        return None;
    }
    let is_dir = path.is_dir();
    let folder = if is_dir {
        first.clone()
    } else {
        selection.folder
    };
    Some(PreviewTarget {
        path: first,
        folder,
        is_dir,
        source: selection.source,
    })
}

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct DirEntry {
    pub name: String,
    pub path: String,
    pub is_dir: bool,
    pub size: Option<u64>,
    pub modified: Option<u64>,
    pub icon: Option<String>,
}

#[derive(Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct DirListing {
    pub path: String,
    pub parent: Option<String>,
    pub entries: Vec<DirEntry>,
    pub total: usize,
    pub truncated: bool,
}

#[derive(Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct TextPage {
    pub encoding: &'static str,
    pub chunk: String,
    pub offset: u64,
    pub next_offset: Option<u64>,
    pub total_bytes: u64,
    pub truncated: bool,
}

const MAX_ENTRIES: usize = 500;
const MAX_TEXT_PAGE: u64 = 1024 * 1024;

pub fn list_dir(path: &str) -> Result<DirListing, String> {
    let dir = PathBuf::from(path);
    if !dir.is_absolute() {
        return Err("路径无效".into());
    }
    if !dir.is_dir() {
        return Err("不是文件夹".into());
    }
    let mut entries: Vec<DirEntry> = Vec::new();
    let read = std::fs::read_dir(&dir).map_err(|error| format!("无法读取文件夹：{error}"))?;
    for item in read.flatten() {
        let meta = match item.metadata() {
            Ok(meta) => meta,
            Err(_) => continue,
        };
        let is_dir = meta.is_dir();
        let entry_path = item.path();
        let name = item.file_name().to_string_lossy().into_owned();
        let modified = meta
            .modified()
            .ok()
            .and_then(|time| time.duration_since(std::time::UNIX_EPOCH).ok())
            .map(|duration| duration.as_millis() as u64);
        entries.push(DirEntry {
            name,
            path: entry_path.to_string_lossy().into_owned(),
            is_dir,
            size: if is_dir { None } else { Some(meta.len()) },
            modified,
            icon: if is_dir {
                None
            } else {
                crate::icon::resolve_item_icon("文件", &entry_path.to_string_lossy())
            },
        });
        if entries.len() >= MAX_ENTRIES {
            break;
        }
    }
    let truncated = entries.len() >= MAX_ENTRIES;
    entries.sort_by(|a, b| match (a.is_dir, b.is_dir) {
        (true, false) => std::cmp::Ordering::Less,
        (false, true) => std::cmp::Ordering::Greater,
        _ => a.name.to_lowercase().cmp(&b.name.to_lowercase()),
    });
    Ok(DirListing {
        parent: dir
            .parent()
            .map(|parent| parent.to_string_lossy().into_owned()),
        entries,
        total: 0,
        truncated,
        path: dir.to_string_lossy().into_owned(),
    })
}

/// Detect the encoding of a text file from its BOM, falling back to UTF-8
/// and finally to GB18030 for legacy Chinese content.
fn detect_encoding(head: &[u8]) -> &'static str {
    if head.starts_with(&[0xEF, 0xBB, 0xBF]) {
        "utf-8"
    } else if head.starts_with(&[0xFF, 0xFE]) {
        "utf-16le"
    } else if head.starts_with(&[0xFE, 0xFF]) {
        "utf-16be"
    } else {
        match std::str::from_utf8(head) {
            Ok(_) => "utf-8",
            // A probe buffer may end in the middle of a multi-byte sequence;
            // that is still valid UTF-8, not a reason to fall back to GBK.
            Err(error) if error.error_len().is_none() => "utf-8",
            Err(_) => "gb18030",
        }
    }
}

fn decode_text(bytes: &[u8], encoding: &str) -> String {
    let units: Vec<u16> = match encoding {
        "utf-16le" => bytes
            .chunks_exact(2)
            .map(|pair| u16::from_le_bytes([pair[0], pair[1]]))
            .collect(),
        "utf-16be" => bytes
            .chunks_exact(2)
            .map(|pair| u16::from_be_bytes([pair[0], pair[1]]))
            .collect(),
        "gb18030" => return decode_gb18030(bytes),
        _ => return String::from_utf8_lossy(bytes).into_owned(),
    };
    let end = units
        .iter()
        .position(|&unit| unit == 0)
        .unwrap_or(units.len());
    String::from_utf16_lossy(&units[..end])
}
fn decode_gb18030(bytes: &[u8]) -> String {
    #[cfg(windows)]
    {
        use windows_sys::Win32::Globalization::MultiByteToWideChar;
        // CP_GB18030 is not exported by windows-sys; value from winnls.h.
        const CP_GB18030: u32 = 54936;
        if bytes.is_empty() {
            return String::new();
        }
        let len = unsafe {
            MultiByteToWideChar(
                CP_GB18030,
                0,
                bytes.as_ptr() as *const u8,
                bytes.len() as i32,
                std::ptr::null_mut(),
                0,
            )
        };
        if len <= 0 {
            return String::from_utf8_lossy(bytes).into_owned();
        }
        let mut buffer = vec![0u16; len as usize];
        let written = unsafe {
            MultiByteToWideChar(
                CP_GB18030,
                0,
                bytes.as_ptr() as *const u8,
                bytes.len() as i32,
                buffer.as_mut_ptr(),
                len,
            )
        };
        if written <= 0 {
            return String::from_utf8_lossy(bytes).into_owned();
        }
        String::from_utf16_lossy(&buffer[..written as usize])
    }
    #[cfg(not(windows))]
    {
        String::from_utf8_lossy(bytes).into_owned()
    }
}

pub fn read_text(path: &str, offset: u64, max_bytes: u64) -> Result<TextPage, String> {
    use std::io::{Read, Seek, SeekFrom};
    let file_path = PathBuf::from(path);
    if !file_path.is_absolute() || !file_path.is_file() {
        return Err("文件不存在".into());
    }
    let mut file =
        std::fs::File::open(&file_path).map_err(|error| format!("无法打开文件：{error}"))?;
    let total_bytes = file.metadata().map(|meta| meta.len()).unwrap_or(0);
    let limit = max_bytes.clamp(1, MAX_TEXT_PAGE);
    let mut head = [0u8; 64 * 1024];
    let head_len = file.read(&mut head).unwrap_or(0);
    let encoding = detect_encoding(&head[..head_len]);
    let (start, bom_skip) = if offset == 0 {
        let skip = match encoding {
            "utf-8" => {
                if head.starts_with(&[0xEF, 0xBB, 0xBF]) {
                    3
                } else {
                    0
                }
            }
            "utf-16le" | "utf-16be" => 2,
            _ => 0,
        };
        (0u64, skip as u64)
    } else {
        (offset, 0u64)
    };
    file.seek(SeekFrom::Start(start + bom_skip))
        .map_err(|error| format!("无法定位文件：{error}"))?;
    let mut buffer = Vec::with_capacity(limit.min(u32::MAX as u64) as usize);
    let mut chunk = file.take(limit);
    chunk
        .read_to_end(&mut buffer)
        .map_err(|error| format!("无法读取文件：{error}"))?;
    let read_bytes = buffer.len() as u64;
    let end = start + bom_skip + read_bytes;
    let next_offset = if end < total_bytes { Some(end) } else { None };
    let text = decode_text(&buffer, encoding);
    let trimmed = if next_offset.is_some() {
        trim_to_char_boundary(&text)
    } else {
        text
    };
    Ok(TextPage {
        encoding,
        chunk: trimmed,
        offset,
        next_offset,
        total_bytes,
        truncated: next_offset.is_some(),
    })
}

/// Avoid splitting a multi-byte character at a page boundary.
fn trim_to_char_boundary(text: &str) -> String {
    let mut end = text.len();
    while end > 0 && !text.is_char_boundary(end) {
        end -= 1;
    }
    text[..end].to_string()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn detects_utf8_when_probe_splits_a_character() {
        let text = "姓名,部门".as_bytes();
        assert_eq!(detect_encoding(&text[..5]), "utf-8");
        assert_eq!(detect_encoding(&text[..4]), "utf-8");
    }

    #[test]
    fn detects_gb18030_and_boms() {
        let gbk = [0xD0u8, 0xD5, 0xC3, 0xFB];
        assert_eq!(detect_encoding(&gbk), "gb18030");
        assert_eq!(decode_text(&gbk, "gb18030"), "姓名");
        assert_eq!(detect_encoding(&[0xEF, 0xBB, 0xBF, b'a']), "utf-8");
        assert_eq!(detect_encoding(&[0xFF, 0xFE, b'a', 0]), "utf-16le");
    }
}

/// Coarse file category used to pick a renderer on the webview side.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub enum FileKind {
    Image,
    Text,
    Csv,
    Code,
    Markdown,
    Pdf,
    Audio,
    Video,
    Font,
    Archive,
    Office,
    Folder,
    Binary,
    Other,
}

const CODE_EXTENSIONS: &[&str] = &[
    "js", "mjs", "cjs", "ts", "tsx", "jsx", "vue", "rs", "py", "go", "java", "kt", "c", "h", "cpp",
    "hpp", "cs", "css", "scss", "less", "sql", "sh", "bat", "ps1", "json", "xml", "yaml", "yml",
    "toml", "php", "rb", "swift", "m", "dart", "lua", "r", "scala", "gradle", "cmake", "proto",
];
const TEXT_EXTENSIONS: &[&str] = &[
    "txt",
    "log",
    "csv",
    "tsv",
    "ini",
    "cfg",
    "conf",
    "env",
    "gitignore",
    "editorconfig",
    "srt",
    "vtt",
    "ass",
    "ssa",
    "nfo",
    "me",
];
const IMAGE_EXTENSIONS: &[&str] = &[
    "png", "jpg", "jpeg", "gif", "webp", "bmp", "ico", "svg", "avif", "jfif",
];
const AUDIO_EXTENSIONS: &[&str] = &["mp3", "wav", "flac", "ogg", "m4a", "aac", "opus", "wma"];
const VIDEO_EXTENSIONS: &[&str] = &["mp4", "webm", "mov", "mkv", "m4v"];
const FONT_EXTENSIONS: &[&str] = &["ttf", "otf", "woff", "woff2", "ttc"];
const ARCHIVE_EXTENSIONS: &[&str] = &["zip", "7z", "rar", "tar", "gz", "tgz", "bz2", "xz", "zst"];
const OFFICE_EXTENSIONS: &[&str] = &[
    "docx", "docm", "dotx", "xlsx", "xlsm", "xltx", "xlsb", "xls", "pptx", "pptm", "potx", "ppsx",
];
const BINARY_EXTENSIONS: &[&str] = &["exe", "dll", "sys", "ocx", "cpl", "so", "dylib"];

fn extension_of(path: &Path) -> String {
    path.extension()
        .and_then(|ext| ext.to_str())
        .unwrap_or("")
        .to_ascii_lowercase()
}

pub fn classify(path: &Path) -> FileKind {
    if path.is_dir() {
        return FileKind::Folder;
    }
    let ext = extension_of(path);
    let kind = match ext.as_str() {
        "md" | "markdown" => FileKind::Markdown,
        "csv" => FileKind::Csv,
        "pdf" => FileKind::Pdf,
        "html" | "htm" => FileKind::Code,
        _ if IMAGE_EXTENSIONS.contains(&ext.as_str()) => FileKind::Image,
        _ if AUDIO_EXTENSIONS.contains(&ext.as_str()) => FileKind::Audio,
        _ if VIDEO_EXTENSIONS.contains(&ext.as_str()) => FileKind::Video,
        _ if FONT_EXTENSIONS.contains(&ext.as_str()) => FileKind::Font,
        _ if ARCHIVE_EXTENSIONS.contains(&ext.as_str()) => FileKind::Archive,
        _ if OFFICE_EXTENSIONS.contains(&ext.as_str()) => FileKind::Office,
        _ if CODE_EXTENSIONS.contains(&ext.as_str()) => FileKind::Code,
        _ if TEXT_EXTENSIONS.contains(&ext.as_str()) => FileKind::Text,
        _ if BINARY_EXTENSIONS.contains(&ext.as_str()) => FileKind::Binary,
        _ => {
            // Extensionless or unknown: sniff the head. Pure ASCII/UTF-8 with
            // no NUL bytes reads as text, everything else is binary.
            match sniff_text(path) {
                Some(true) => FileKind::Text,
                Some(false) => FileKind::Binary,
                None => FileKind::Other,
            }
        }
    };
    kind
}

/// `Some(true)` when the head looks like text, `Some(false)` when it is
/// clearly binary, `None` when the file cannot be read.
fn sniff_text(path: &Path) -> Option<bool> {
    use std::io::Read;
    let mut file = std::fs::File::open(path).ok()?;
    let mut head = [0u8; 4096];
    let len = file.read(&mut head).ok()?;
    let slice = &head[..len];
    if slice.is_empty() {
        return Some(true);
    }
    if slice.iter().take(512).any(|&byte| byte == 0) {
        return Some(false);
    }
    Some(std::str::from_utf8(slice).is_ok())
}

#[derive(Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct OpenedPreview {
    pub path: String,
    pub name: String,
    pub folder: String,
    pub is_dir: bool,
    pub kind: FileKind,
    pub size: Option<u64>,
    pub modified: Option<u64>,
    pub siblings: Vec<String>,
    pub source: &'static str,
    /// True when Windows has its own preview handler for this file type.
    pub has_shell_handler: bool,
    /// Intrinsic content size in CSS pixels, when the type has one.
    pub natural: Option<natural_size::NaturalSize>,
}

const MAX_SIBLINGS: usize = 2000;

/// Files that sit next to `path` and share its extension, used by the
/// `↑` / `↓` keys to walk through a folder without leaving the preview.
pub fn siblings(path: &Path) -> Vec<String> {
    let Some(parent) = path.parent() else {
        return Vec::new();
    };
    let Some(ext) = path.extension().and_then(|ext| ext.to_str()) else {
        return Vec::new();
    };
    let ext = ext.to_ascii_lowercase();
    let Ok(read) = std::fs::read_dir(parent) else {
        return Vec::new();
    };
    let mut list: Vec<String> = read
        .flatten()
        .filter(|item| item.path().is_file())
        .filter(|item| {
            item.path()
                .extension()
                .and_then(|value| value.to_str())
                .map(|value| value.eq_ignore_ascii_case(&ext))
                .unwrap_or(false)
        })
        .map(|item| item.path().to_string_lossy().into_owned())
        .take(MAX_SIBLINGS)
        .collect();
    list.sort_by_key(|path| path.to_lowercase());
    list
}

/// Build the descriptor the preview window needs for one file or folder.
/// `webview` scopes the `preview-asset://` allow-list to the calling window.
pub fn open_for(webview: &str, path: &str, source: &'static str) -> Result<OpenedPreview, String> {
    let target = PathBuf::from(path);
    if !target.is_absolute() {
        return Err("路径无效".into());
    }
    let meta = std::fs::metadata(&target).map_err(|error| format!("无法访问：{error}"))?;
    let is_dir = meta.is_dir();
    let modified = meta
        .modified()
        .ok()
        .and_then(|time| time.duration_since(std::time::UNIX_EPOCH).ok())
        .map(|duration| duration.as_millis() as u64);
    let folder = if is_dir {
        target.to_string_lossy().into_owned()
    } else {
        target
            .parent()
            .map(|parent| parent.to_string_lossy().into_owned())
            .unwrap_or_default()
    };
    protocol::reset(webview);
    if is_dir {
        for entry in std::fs::read_dir(&target).into_iter().flatten().flatten() {
            let entry_path = entry.path();
            if entry_path.is_file() {
                protocol::allow(webview, &entry_path);
            }
        }
    } else {
        protocol::allow(webview, &target);
        for sibling in siblings(&target) {
            protocol::allow(webview, Path::new(&sibling));
        }
    }
    let name = target
        .file_name()
        .map(|name| name.to_string_lossy().into_owned())
        .unwrap_or_else(|| target.to_string_lossy().into_owned());
    Ok(OpenedPreview {
        path: target.to_string_lossy().into_owned(),
        name,
        folder,
        is_dir,
        kind: classify(&target),
        size: if is_dir { None } else { Some(meta.len()) },
        modified,
        siblings: if is_dir {
            Vec::new()
        } else {
            siblings(&target)
        },
        source,
        has_shell_handler: !is_dir && has_shell_preview_handler(&target),
        natural: if is_dir {
            None
        } else {
            natural_size::natural_size(&target, kind_name(&classify(&target)))
        },
    })
}

/// Lower-case category name as the webview sees it.
pub fn kind_name(kind: &FileKind) -> &'static str {
    match kind {
        FileKind::Image => "image",
        FileKind::Text => "text",
        FileKind::Csv => "csv",
        FileKind::Code => "code",
        FileKind::Markdown => "markdown",
        FileKind::Pdf => "pdf",
        FileKind::Audio => "audio",
        FileKind::Video => "video",
        FileKind::Font => "font",
        FileKind::Archive => "archive",
        FileKind::Office => "office",
        FileKind::Folder => "folder",
        FileKind::Binary => "binary",
        FileKind::Other => "other",
    }
}

const MAX_BYTES_RESPONSE: u64 = 64 * 1024 * 1024;

/// Read a whole file for the webview. Office viewers need the complete
/// archive in memory, so this is deliberately capped.
pub fn read_bytes(path: &str) -> Result<Vec<u8>, String> {
    let target = PathBuf::from(path);
    if !target.is_absolute() || !target.is_file() {
        return Err("文件不存在".into());
    }
    let size = std::fs::metadata(&target)
        .map(|meta| meta.len())
        .map_err(|error| format!("无法访问文件：{error}"))?;
    if size > MAX_BYTES_RESPONSE {
        return Err("文件超过 64 MB，无法预览".into());
    }
    std::fs::read(&target).map_err(|error| format!("无法读取文件：{error}"))
}

/// True when Windows has a registered preview handler for this file type.
/// Used to prefer the system viewer over the in-app fallback when the user
/// has the originating application installed.
pub fn has_shell_preview_handler(path: &Path) -> bool {
    #[cfg(windows)]
    {
        use windows_sys::Win32::System::Registry::{
            RegCloseKey, RegGetValueW, HKEY_CLASSES_ROOT, RRF_RT_REG_SZ,
        };
        let Some(ext) = path.extension().and_then(|ext| ext.to_str()) else {
            return false;
        };
        let key: Vec<u16> = format!(".{ext}\\ShellEx\\{{8895b1c6-b41f-4c1c-a562-0d564250836f}}\0")
            .encode_utf16()
            .collect();
        let mut buffer = [0u16; 64];
        let mut size = buffer.len() as u32 * 2;
        let status = unsafe {
            RegGetValueW(
                HKEY_CLASSES_ROOT,
                key.as_ptr(),
                std::ptr::null(),
                RRF_RT_REG_SZ,
                std::ptr::null_mut(),
                buffer.as_mut_ptr() as *mut _,
                &mut size,
            )
        };
        if status == 0 {
            unsafe { RegCloseKey(std::ptr::null_mut()) };
        }
        status == 0
    }
    #[cfg(not(windows))]
    {
        let _ = path;
        false
    }
}
