// ShineKy (闪启) - Windows Quick Launcher
// Copyright (C) 2026 Wendell Dai
// SPDX-License-Identifier: GPL-3.0-only

//! `preview-asset://` — a read-only file scheme for the preview window.
//!
//! The webview fetches `http://preview-asset.localhost/<url-encoded-path>`
//! (Tauri maps custom schemes to `http://<scheme>.localhost` on Windows).
//! Every request is checked against the session allow-list populated by
//! `preview_open`, executable extensions are refused outright, and the
//! response `Content-Type` comes from the file's magic bytes rather than its
//! extension. Byte ranges are honoured so `<video>` and the built-in PDF
//! viewer can stream.

use std::collections::{HashMap, HashSet};
use std::io::{Read, Seek, SeekFrom};
use std::path::PathBuf;
use std::sync::Mutex;

use tauri::http::{Request, Response};

// Each preview window keeps its own allow-list so pinning one preview and
// opening another never widens or clears the first window's asset access.
static ALLOWED: Mutex<Option<HashMap<String, HashSet<PathBuf>>>> = Mutex::new(None);

fn normalize(path: &str) -> PathBuf {
    PathBuf::from(path.replace('/', "\\").trim_end_matches('\\'))
}

fn with_allowed<R>(f: impl FnOnce(&mut HashMap<String, HashSet<PathBuf>>) -> R) -> R {
    let mut guard = match ALLOWED.lock() {
        Ok(guard) => guard,
        Err(poisoned) => poisoned.into_inner(),
    };
    f(guard.get_or_insert_with(HashMap::new))
}

pub fn allow(webview: &str, path: &std::path::Path) {
    with_allowed(|sets| {
        sets.entry(webview.to_string())
            .or_default()
            .insert(normalize(&path.to_string_lossy()));
    });
}

pub fn reset(webview: &str) {
    with_allowed(|sets| {
        sets.remove(webview);
    });
}

fn is_allowed(webview: &str, path: &PathBuf) -> bool {
    with_allowed(|sets| {
        sets.get(webview)
            .map(|set| set.contains(&normalize(&path.to_string_lossy())))
            .unwrap_or(false)
    })
}

const DENY_EXTENSIONS: &[&str] = &[
    "lnk",
    "url",
    "bat",
    "cmd",
    "ps1",
    "psm1",
    "vbs",
    "js",
    "jse",
    "wsf",
    "scr",
    "com",
    "pif",
    "msi",
    "cpl",
    "hta",
    "reg",
    "jar",
    "exe",
    "dll",
    "msp",
    "mst",
    "scf",
    "inf",
    "application",
    "gadget",
    "msc",
    "vb",
];

fn denied_extension(path: &std::path::Path) -> bool {
    path.extension()
        .and_then(|ext| ext.to_str())
        .map(|ext| {
            let ext = ext.to_ascii_lowercase();
            DENY_EXTENSIONS.contains(&ext.as_str())
        })
        .unwrap_or(false)
}

fn mime_from_magic(head: &[u8], path: &std::path::Path) -> &'static str {
    if head.starts_with(&[0x89, b'P', b'N', b'G']) {
        return "image/png";
    }
    if head.starts_with(&[0xFF, 0xD8, 0xFF]) {
        return "image/jpeg";
    }
    if head.starts_with(b"GIF8") {
        return "image/gif";
    }
    if head.len() >= 12 && &head[0..4] == b"RIFF" && &head[8..12] == b"WEBP" {
        return "image/webp";
    }
    if head.starts_with(b"%PDF-") {
        return "application/pdf";
    }
    if head.starts_with(&[0x66, 0x74, 0x79, 0x70]) || (head.len() >= 12 && &head[4..8] == b"ftyp") {
        return "video/mp4";
    }
    if head.starts_with(b"fLaC") {
        return "audio/flac";
    }
    if head.starts_with(b"OggS") {
        return "audio/ogg";
    }
    if head.starts_with(b"ID3") {
        return "audio/mpeg";
    }
    if head.starts_with(b"wOFF") {
        return "font/woff";
    }
    if head.starts_with(b"wOF2") {
        return "font/woff2";
    }
    if head.starts_with(b"OTTO") {
        return "font/otf";
    }
    if head.starts_with(b"{\\rtf") {
        return "application/rtf";
    }
    if head.starts_with(b"PK\x03\x04") {
        return "application/zip";
    }
    let ext = path
        .extension()
        .and_then(|ext| ext.to_str())
        .unwrap_or("")
        .to_ascii_lowercase();
    match ext.as_str() {
        "svg" => "image/svg+xml",
        "avif" => "image/avif",
        "bmp" => "image/bmp",
        "ico" => "image/x-icon",
        "webm" => "video/webm",
        "mov" => "video/quicktime",
        "mp3" => "audio/mpeg",
        "wav" => "audio/wav",
        "ogg" => "audio/ogg",
        "m4a" => "audio/mp4",
        "aac" => "audio/aac",
        "ttf" => "font/ttf",
        "otf" => "font/otf",
        "woff" => "font/woff",
        "woff2" => "font/woff2",
        "html" | "htm" => "text/html; charset=utf-8",
        "css" => "text/css; charset=utf-8",
        "js" | "mjs" => "text/javascript; charset=utf-8",
        "json" => "application/json; charset=utf-8",
        "xml" => "application/xml; charset=utf-8",
        "txt" | "log" | "md" | "csv" | "ini" | "cfg" | "conf" | "yaml" | "yml" | "toml" => {
            "text/plain; charset=utf-8"
        }
        _ => "application/octet-stream",
    }
}

fn percent_decode(input: &str) -> String {
    let bytes = input.as_bytes();
    let mut out = Vec::with_capacity(bytes.len());
    let mut index = 0;
    while index < bytes.len() {
        if bytes[index] == b'%' && index + 2 < bytes.len() + 0 && index + 2 <= bytes.len() - 1 {
            let hex = &input[index + 1..index + 3];
            if let Ok(value) = u8::from_str_radix(hex, 16) {
                out.push(value);
                index += 3;
                continue;
            }
        }
        out.push(bytes[index]);
        index += 1;
    }
    String::from_utf8_lossy(&out).into_owned()
}

fn parse_range(header: Option<&str>, total: u64) -> Option<(u64, u64)> {
    let header = header?;
    let spec = header.strip_prefix("bytes=")?;
    let (start, end) = spec.split_once('-')?;
    let start = start.trim();
    let end = end.trim();
    if start.is_empty() {
        let suffix: u64 = end.parse().ok()?;
        if suffix == 0 {
            return None;
        }
        let begin = total.saturating_sub(suffix);
        return Some((begin, total - 1));
    }
    let begin: u64 = start.parse().ok()?;
    let finish = if end.is_empty() {
        total.saturating_sub(1)
    } else {
        end.parse::<u64>().ok()?.min(total.saturating_sub(1))
    };
    if begin >= total || begin > finish {
        return None;
    }
    Some((begin, finish))
}

fn error_response(status: u16, message: &'static str) -> Response<Vec<u8>> {
    Response::builder()
        .status(status)
        .header("Content-Type", "text/plain; charset=utf-8")
        .header("Cache-Control", "no-store")
        .body(message.as_bytes().to_vec())
        .unwrap_or_else(|_| Response::new(Vec::new()))
}

/// Handle `preview-asset://<percent-encoded-path>` for one preview window.
pub fn handle(webview: &str, request: &Request<Vec<u8>>) -> Response<Vec<u8>> {
    let uri = request.uri().to_string();
    let path_part = uri
        .splitn(4, '/')
        .nth(3)
        .map(percent_decode)
        .unwrap_or_default();
    if path_part.is_empty() {
        return error_response(400, "missing path");
    }
    let path = PathBuf::from(&path_part);
    if !path.is_absolute() {
        return error_response(403, "absolute path required");
    }
    if denied_extension(&path) {
        return error_response(403, "file type is not served");
    }
    if !is_allowed(webview, &path) {
        return error_response(403, "path not registered for this session");
    }
    let Ok(mut file) = std::fs::File::open(&path) else {
        return error_response(404, "file not found");
    };
    let Ok(meta) = file.metadata() else {
        return error_response(500, "cannot stat file");
    };
    let total = meta.len();
    let mut head = [0u8; 16];
    let head_len = file.read(&mut head).unwrap_or(0);
    let mime = mime_from_magic(&head[..head_len], &path);

    let range = parse_range(
        request
            .headers()
            .get("range")
            .and_then(|value| value.to_str().ok()),
        total,
    );
    let (status, start, length) = match range {
        Some((begin, end)) => (206u16, begin, end - begin + 1),
        None => (200u16, 0u64, total),
    };
    if file.seek(SeekFrom::Start(start)).is_err() {
        return error_response(500, "cannot seek file");
    }
    let mut body = Vec::with_capacity(length.min(64 * 1024 * 1024) as usize);
    if file.take(length).read_to_end(&mut body).is_err() {
        return error_response(500, "cannot read file");
    }
    let mut builder = Response::builder()
        .status(status)
        .header("Content-Type", mime)
        .header("Cache-Control", "no-store")
        .header("Accept-Ranges", "bytes")
        .header("Content-Length", body.len())
        // `fetch()` from the app origin needs CORS; `<img>`/`<video>` do not.
        .header("Access-Control-Allow-Origin", "*");
    if let Some((begin, end)) = range {
        builder = builder.header("Content-Range", format!("bytes {begin}-{end}/{total}"));
    }
    // Everything the preview shows is untrusted: forbid scripts and keep
    // the document from escaping into the app origin.
    builder = builder.header(
        "Content-Security-Policy",
        "sandbox; default-src 'none'; img-src 'self' data: blob:; media-src 'self' blob:; style-src 'unsafe-inline'",
    );
    builder
        .body(body)
        .unwrap_or_else(|_| Response::new(Vec::new()))
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::path::Path;

    #[test]
    fn refuses_executable_and_script_extensions() {
        for name in [
            "a.exe", "b.dll", "c.bat", "d.cmd", "e.ps1", "f.vbs", "g.js", "h.lnk", "i.url",
            "j.msi", "k.scr", "l.hta", "m.reg", "n.jar",
        ] {
            assert!(denied_extension(Path::new(name)), "{name} must be refused");
        }
        for name in ["a.txt", "b.png", "c.pdf", "d.mp4", "e.md", "f.docx"] {
            assert!(!denied_extension(Path::new(name)), "{name} must be allowed");
        }
        // Extension comparison is case-insensitive.
        assert!(denied_extension(Path::new("A.EXE")));
    }

    #[test]
    fn derives_mime_from_magic_before_extension() {
        assert_eq!(
            mime_from_magic(b"\x89PNG\r\n\x1a\n", Path::new("x.bin")),
            "image/png"
        );
        assert_eq!(
            mime_from_magic(b"\xFF\xD8\xFF\xE0", Path::new("x.bin")),
            "image/jpeg"
        );
        assert_eq!(
            mime_from_magic(b"%PDF-1.7", Path::new("x.bin")),
            "application/pdf"
        );
        // A mislabelled file: the magic wins over the extension.
        assert_eq!(
            mime_from_magic(b"%PDF-1.7", Path::new("x.png")),
            "application/pdf"
        );
        // No magic, fall back to the extension.
        assert_eq!(
            mime_from_magic(b"not a real magic", Path::new("x.svg")),
            "image/svg+xml"
        );
        assert_eq!(
            mime_from_magic(b"whatever", Path::new("x.unknown")),
            "application/octet-stream"
        );
    }

    #[test]
    fn parses_single_and_suffix_ranges() {
        assert_eq!(parse_range(Some("bytes=0-99"), 1000), Some((0, 99)));
        assert_eq!(parse_range(Some("bytes=500-"), 1000), Some((500, 999)));
        assert_eq!(parse_range(Some("bytes=-100"), 1000), Some((900, 999)));
        // End clamped to the file size.
        assert_eq!(parse_range(Some("bytes=0-5000"), 1000), Some((0, 999)));
        // Out of range and malformed inputs yield no range (full response).
        assert_eq!(parse_range(Some("bytes=1000-"), 1000), None);
        assert_eq!(parse_range(Some("bytes=abc"), 1000), None);
        assert_eq!(parse_range(None, 1000), None);
    }

    #[test]
    fn decodes_percent_encoded_paths() {
        assert_eq!(
            percent_decode("C%3A%5CUsers%5Ca%20b.txt"),
            "C:\\Users\\a b.txt"
        );
        assert_eq!(percent_decode("%E4%B8%AD%E6%96%87.md"), "中文.md");
        // Truncated escapes are passed through untouched.
        assert_eq!(percent_decode("a%2"), "a%2");
        assert_eq!(percent_decode("plain"), "plain");
    }

    #[test]
    fn allow_list_is_session_scoped() {
        reset("preview");
        reset("preview-1");
        let path = Path::new("C:\\temp\\allowed.txt");
        assert!(!is_allowed("preview", &normalize(&path.to_string_lossy())));
        allow("preview", path);
        assert!(is_allowed("preview", &normalize(&path.to_string_lossy())));
        assert!(!is_allowed(
            "preview-1",
            &normalize(&path.to_string_lossy())
        ));
        let other = Path::new("C:\\temp\\other.txt");
        assert!(!is_allowed("preview", &normalize(&other.to_string_lossy())));
        reset("preview");
        assert!(!is_allowed("preview", &normalize(&path.to_string_lossy())));
    }
}
