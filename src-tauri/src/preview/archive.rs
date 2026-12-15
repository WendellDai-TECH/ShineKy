// ShineKy (闪启) - Windows Quick Launcher
// Copyright (C) 2026 Wendell Dai
// SPDX-License-Identifier: GPL-3.0-only

//! Read-only archive listings for the preview window.
//!
//! `.zip` is parsed in-process with the `zip` crate. Other formats (`.7z`,
//! `.rar`, `.tar`, `.gz`, `.bz2`, `.xz`, `.zst`) are listed through a local
//! 7-Zip installation when present; nothing is ever extracted to disk.

use serde::Serialize;
use std::collections::HashMap;
use std::path::Path;
use std::process::Command;

const MAX_ENTRIES_PER_LEVEL: usize = 2000;
const MAX_TOOL_OUTPUT: usize = 64 * 1024 * 1024;

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct ArchiveEntry {
    pub name: String,
    pub path: String,
    pub is_dir: bool,
    pub size: Option<u64>,
    pub compressed_size: Option<u64>,
    pub modified: Option<String>,
    pub extension: Option<String>,
}

#[derive(Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct ArchiveListing {
    pub path: String,
    pub inner_path: String,
    pub parent: Option<String>,
    pub entries: Vec<ArchiveEntry>,
    pub total_entries: usize,
    pub total_size: u64,
    pub format: String,
    pub truncated: bool,
}

fn clean_inner(input: &str) -> String {
    let normalized = input.replace('\\', "/");
    normalized
        .split('/')
        .filter(|part| !part.is_empty() && *part != "." && *part != "..")
        .collect::<Vec<_>>()
        .join("/")
}

fn extension_of(name: &str) -> Option<String> {
    let trimmed = name.trim_end_matches('/');
    let (_, ext) = trimmed.rsplit_once('.')?;
    if ext.is_empty() || ext.len() > 16 || ext.contains('/') {
        return None;
    }
    Some(ext.to_ascii_lowercase())
}

fn join_inner(parent: &str, name: &str) -> String {
    if parent.is_empty() {
        name.to_string()
    } else {
        format!("{parent}/{name}")
    }
}

fn insert_dir(
    map: &mut HashMap<String, ArchiveEntry>,
    name: &str,
    path: &str,
    modified: Option<String>,
) {
    let key = path.to_lowercase();
    match map.get_mut(&key) {
        Some(existing) => {
            if existing.modified.is_none() {
                existing.modified = modified;
            }
        }
        None => {
            map.insert(
                key,
                ArchiveEntry {
                    name: name.to_string(),
                    path: path.to_string(),
                    is_dir: true,
                    size: None,
                    compressed_size: None,
                    modified,
                    extension: None,
                },
            );
        }
    }
}

fn insert_file(
    map: &mut HashMap<String, ArchiveEntry>,
    name: &str,
    path: &str,
    size: Option<u64>,
    compressed_size: Option<u64>,
    modified: Option<String>,
) {
    map.entry(path.to_lowercase())
        .or_insert_with(|| ArchiveEntry {
            name: name.to_string(),
            path: path.to_string(),
            is_dir: false,
            size,
            compressed_size,
            modified,
            extension: extension_of(name),
        });
}

fn add_record(
    map: &mut HashMap<String, ArchiveEntry>,
    archive_root: &str,
    entry_path: &str,
    is_dir: bool,
    size: Option<u64>,
    compressed_size: Option<u64>,
    modified: Option<String>,
) {
    let cleaned = clean_inner(entry_path);
    if cleaned.is_empty() {
        return;
    }
    let remainder = if archive_root.is_empty() {
        cleaned.as_str()
    } else {
        let prefix = format!("{archive_root}/");
        match cleaned.strip_prefix(&prefix) {
            Some(rest) if !rest.is_empty() => rest,
            _ => return,
        }
    };
    let mut parts = remainder.split('/');
    let Some(first) = parts.next() else {
        return;
    };
    let child_path = join_inner(archive_root, first);
    if parts.next().is_some() {
        insert_dir(map, first, &child_path, None);
    } else if is_dir {
        insert_dir(map, first, &child_path, modified);
    } else {
        insert_file(map, first, &child_path, size, compressed_size, modified);
    }
}

fn finish_listing(
    archive_path: &Path,
    inner_path: &str,
    map: HashMap<String, ArchiveEntry>,
    total_entries: usize,
    total_size: u64,
    format: String,
) -> ArchiveListing {
    let mut entries: Vec<ArchiveEntry> = map.into_values().collect();
    entries.sort_by(|a, b| match (a.is_dir, b.is_dir) {
        (true, false) => std::cmp::Ordering::Less,
        (false, true) => std::cmp::Ordering::Greater,
        _ => a.name.to_lowercase().cmp(&b.name.to_lowercase()),
    });
    let truncated = entries.len() > MAX_ENTRIES_PER_LEVEL;
    if truncated {
        entries.truncate(MAX_ENTRIES_PER_LEVEL);
    }
    let parent = if inner_path.is_empty() {
        None
    } else {
        Some(
            inner_path
                .rsplit_once('/')
                .map(|(parent, _)| parent.to_string())
                .unwrap_or_default(),
        )
    };
    ArchiveListing {
        path: archive_path.to_string_lossy().into_owned(),
        inner_path: inner_path.to_string(),
        parent,
        entries,
        total_entries,
        total_size,
        format,
        truncated,
    }
}

fn zip_time(datetime: zip::DateTime) -> String {
    format!(
        "{:04}-{:02}-{:02} {:02}:{:02}:{:02}",
        datetime.year(),
        datetime.month(),
        datetime.day(),
        datetime.hour(),
        datetime.minute(),
        datetime.second()
    )
}

fn list_zip(path: &Path, inner_path: &str) -> Result<ArchiveListing, String> {
    let file = std::fs::File::open(path).map_err(|error| format!("无法打开压缩包：{error}"))?;
    let mut archive =
        zip::ZipArchive::new(file).map_err(|error| format!("不是有效的 ZIP 压缩包：{error}"))?;
    let mut map: HashMap<String, ArchiveEntry> = HashMap::new();
    let mut total_entries = 0usize;
    let mut total_size = 0u64;
    for index in 0..archive.len() {
        let Ok(entry) = archive.by_index(index) else {
            continue;
        };
        let is_dir = entry.is_dir();
        if !is_dir {
            total_entries += 1;
            total_size = total_size.saturating_add(entry.size());
        }
        let modified = entry.last_modified().map(zip_time);
        add_record(
            &mut map,
            inner_path,
            entry.name(),
            is_dir,
            if is_dir { None } else { Some(entry.size()) },
            if is_dir {
                None
            } else {
                Some(entry.compressed_size())
            },
            modified,
        );
    }
    Ok(finish_listing(
        path,
        inner_path,
        map,
        total_entries,
        total_size,
        "zip".into(),
    ))
}

fn find_seven_zip() -> Option<std::path::PathBuf> {
    for env_key in ["ProgramFiles", "ProgramFiles(x86)", "ProgramW6432"] {
        if let Ok(base) = std::env::var(env_key) {
            let candidate = Path::new(&base).join("7-Zip").join("7z.exe");
            if candidate.is_file() {
                return Some(candidate);
            }
        }
    }
    let fallback = Path::new("7z.exe");
    Some(fallback.to_path_buf())
}

fn parse_7z_listing(text: &str) -> Vec<HashMap<String, String>> {
    let mut records = Vec::new();
    let mut current: HashMap<String, String> = HashMap::new();
    for line in text.lines() {
        if line.trim().is_empty() {
            if !current.is_empty() {
                records.push(std::mem::take(&mut current));
            }
            continue;
        }
        if let Some((key, value)) = line.split_once(" = ") {
            current.insert(key.trim().to_string(), value.trim().to_string());
        }
    }
    if !current.is_empty() {
        records.push(current);
    }
    records
}

fn is_7z_directory(record: &HashMap<String, String>, normalized: &str) -> bool {
    let flagged = record
        .get("Folder")
        .map(|value| value == "+" || value.eq_ignore_ascii_case("true"))
        .unwrap_or(false);
    let attr_dir = record
        .get("Attributes")
        .map(|value| value.split_whitespace().any(|part| part.starts_with('D')))
        .unwrap_or(false);
    flagged || attr_dir || normalized.ends_with('/')
}

fn normalize_modified(raw: &str) -> Option<String> {
    let trimmed = raw.trim();
    if trimmed.is_empty() {
        return None;
    }
    let base = trimmed.split('.').next().unwrap_or(trimmed);
    Some(base.chars().take(19).collect())
}

fn list_with_seven_zip(
    path: &Path,
    inner_path: &str,
    format: &str,
) -> Result<ArchiveListing, String> {
    let program =
        find_seven_zip().ok_or_else(|| "未找到 7-Zip，无法预览此格式的压缩包".to_string())?;
    let output = Command::new(&program)
        .args(["-sccUTF-8", "l", "-slt", "-ba", "--"])
        .arg(path)
        .output()
        .map_err(|error| {
            if error.kind() == std::io::ErrorKind::NotFound {
                "未找到 7-Zip，无法预览此格式的压缩包".to_string()
            } else {
                format!("无法调用 7-Zip：{error}")
            }
        })?;
    if !output.status.success() {
        let message = String::from_utf8_lossy(&output.stderr).trim().to_string();
        return Err(if message.is_empty() {
            "7-Zip 无法读取该压缩包".to_string()
        } else {
            format!("7-Zip 无法读取该压缩包：{message}")
        });
    }
    if output.stdout.len() > MAX_TOOL_OUTPUT {
        return Err("压缩包条目过多，无法预览".into());
    }
    let text = String::from_utf8_lossy(&output.stdout);
    let mut map: HashMap<String, ArchiveEntry> = HashMap::new();
    let mut total_entries = 0usize;
    let mut total_size = 0u64;
    for record in parse_7z_listing(&text) {
        let Some(raw_path) = record.get("Path") else {
            continue;
        };
        let normalized = raw_path.replace('\\', "/");
        let is_dir = is_7z_directory(&record, &normalized);
        let size = record
            .get("Size")
            .and_then(|value| value.parse::<u64>().ok());
        let compressed = record
            .get("Packed Size")
            .and_then(|value| value.parse::<u64>().ok());
        let modified = record
            .get("Modified")
            .and_then(|value| normalize_modified(value));
        if !is_dir {
            total_entries += 1;
            total_size = total_size.saturating_add(size.unwrap_or(0));
        }
        add_record(
            &mut map,
            inner_path,
            raw_path,
            is_dir,
            if is_dir { None } else { size },
            if is_dir { None } else { compressed },
            modified,
        );
    }
    Ok(finish_listing(
        path,
        inner_path,
        map,
        total_entries,
        total_size,
        format.to_string(),
    ))
}

pub fn list(path: &str, inner: Option<&str>) -> Result<ArchiveListing, String> {
    let archive_path = Path::new(path);
    if !archive_path.is_absolute() || !archive_path.is_file() {
        return Err("压缩包不存在".into());
    }
    let inner_path = clean_inner(inner.unwrap_or(""));
    let ext = archive_path
        .extension()
        .and_then(|value| value.to_str())
        .unwrap_or("")
        .to_ascii_lowercase();
    if ext == "zip" {
        return list_zip(archive_path, &inner_path);
    }
    list_with_seven_zip(archive_path, &inner_path, &ext)
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::io::Write;

    #[test]
    fn cleans_inner_paths() {
        assert_eq!(clean_inner("\\sub//deep\\"), "sub/deep");
        assert_eq!(clean_inner("./a/../b/"), "a/b");
        assert_eq!(clean_inner(""), "");
    }

    #[test]
    fn groups_entries_and_navigates_folders() {
        let dir = tempfile::tempdir().unwrap();
        let zip_path = dir.path().join("sample.zip");
        let file = std::fs::File::create(&zip_path).unwrap();
        let mut writer = zip::ZipWriter::new(file);
        let options = zip::write::SimpleFileOptions::default()
            .compression_method(zip::CompressionMethod::Stored);
        writer.start_file("root.txt", options).unwrap();
        writer.write_all(b"root").unwrap();
        writer.start_file("docs/readme.md", options).unwrap();
        writer.write_all(b"hello").unwrap();
        writer.start_file("docs/nested/note.txt", options).unwrap();
        writer.write_all(b"note").unwrap();
        writer.finish().unwrap();

        let root = list_zip(&zip_path, "").unwrap();
        assert_eq!(root.total_entries, 3);
        assert_eq!(root.total_size, 4 + 5 + 4);
        let names: Vec<_> = root.entries.iter().map(|e| e.name.as_str()).collect();
        assert_eq!(names, vec!["docs", "root.txt"]);
        assert!(root.entries[0].is_dir);
        assert_eq!(root.entries[1].size, Some(4));
        assert_eq!(root.entries[1].extension.as_deref(), Some("txt"));
        assert_eq!(root.parent, None);

        let docs = list_zip(&zip_path, "docs").unwrap();
        let names: Vec<_> = docs.entries.iter().map(|e| e.name.as_str()).collect();
        assert_eq!(names, vec!["nested", "readme.md"]);
        assert_eq!(docs.parent.as_deref(), Some(""));
        assert_eq!(docs.entries[0].path, "docs/nested");

        let nested = list_zip(&zip_path, "docs/nested").unwrap();
        assert_eq!(nested.entries.len(), 1);
        assert_eq!(nested.entries[0].path, "docs/nested/note.txt");
        assert_eq!(nested.parent.as_deref(), Some("docs"));
    }

    #[test]
    fn parses_7z_slt_records() {
        let sample = "Path = sub\\a.txt\nFolder = -\nSize = 12\nPacked Size = 8\nModified = 2026-12-15 12:00:00\n\nPath = sub\nFolder = +\nSize = 0\n\n";
        let records = parse_7z_listing(sample);
        assert_eq!(records.len(), 2);
        assert_eq!(
            records[0].get("Path").map(String::as_str),
            Some("sub\\a.txt")
        );
        assert_eq!(records[0].get("Size").map(String::as_str), Some("12"));
        assert_eq!(records[1].get("Folder").map(String::as_str), Some("+"));
    }

    #[test]
    fn recognizes_7z_directories_from_attributes() {
        let mut record = HashMap::new();
        record.insert("Attributes".to_string(), "D".to_string());
        assert!(is_7z_directory(&record, "docs"));
        record.insert("Attributes".to_string(), "A".to_string());
        assert!(!is_7z_directory(&record, "a.txt"));
        assert!(is_7z_directory(&record, "docs/"));
        assert_eq!(
            normalize_modified("2026-12-15 17:05:42.0092998").as_deref(),
            Some("2026-12-15 17:05:42")
        );
    }
}
