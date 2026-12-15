// ShineKy (闪启) - Windows Quick Launcher
// Copyright (C) 2026 Wendell Dai
// SPDX-License-Identifier: GPL-3.0-only

//! Determine the "natural" pixel size of a file so the preview window can
//! hug its content: images use their pixel dimensions, PDF/Office/video use
//! the page or frame size, and everything else falls back to the default
//! window size.
//!
//! All values are CSS pixels at 96 DPI; the caller scales by the window's
//! scale factor.

use std::io::Read;
use std::path::Path;

/// Natural content size in CSS pixels, or `None` when the type has no
/// intrinsic size (text, folders, fonts, audio).
#[derive(Debug, Clone, Copy, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct NaturalSize {
    pub width: u32,
    pub height: u32,
}

impl NaturalSize {
    pub fn new(width: u32, height: u32) -> Option<Self> {
        if width == 0 || height == 0 {
            return None;
        }
        Some(Self {
            width: width.min(16_384),
            height: height.min(16_384),
        })
    }
}

pub fn natural_size(path: &Path, kind: &str) -> Option<NaturalSize> {
    match kind {
        "image" => image_size(path),
        "pdf" => pdf_first_page_size(path),
        "video" => video_size(path),
        "office" => office_page_size(path),
        _ => None,
    }
}

// ---------------------------------------------------------------- images

fn image_size(path: &Path) -> Option<NaturalSize> {
    let mut file = std::fs::File::open(path).ok()?;
    let mut head = [0u8; 32];
    let len = file.read(&mut head).ok()?;
    let bytes = &head[..len];
    if bytes.len() >= 24 && bytes.starts_with(&[0x89, b'P', b'N', b'G']) {
        let width = u32::from_be_bytes([bytes[16], bytes[17], bytes[18], bytes[19]]);
        let height = u32::from_be_bytes([bytes[20], bytes[21], bytes[22], bytes[23]]);
        return NaturalSize::new(width, height);
    }
    if bytes.len() >= 10 && bytes.starts_with(b"GIF8") {
        let width = u16::from_le_bytes([bytes[6], bytes[7]]) as u32;
        let height = u16::from_le_bytes([bytes[8], bytes[9]]) as u32;
        return NaturalSize::new(width, height);
    }
    if bytes.len() >= 30 && bytes.starts_with(b"RIFF") && &bytes[8..12] == b"WEBP" {
        match &bytes[12..16] {
            b"VP8X" => {
                if bytes.len() < 30 {
                    return None;
                }
                let width =
                    1 + (bytes[24] as u32 | (bytes[25] as u32) << 8 | (bytes[26] as u32) << 16);
                let height =
                    1 + (bytes[27] as u32 | (bytes[28] as u32) << 8 | (bytes[29] as u32) << 16);
                return NaturalSize::new(width, height);
            }
            b"VP8L" => {
                if bytes.len() < 25 {
                    return None;
                }
                let bits = u32::from_le_bytes([bytes[21], bytes[22], bytes[23], bytes[24]]);
                let width = (bits & 0x3FFF) + 1;
                let height = ((bits >> 14) & 0x3FFF) + 1;
                return NaturalSize::new(width, height);
            }
            _ => return None,
        }
    }
    if bytes.len() >= 4 && (bytes.starts_with(&[0xFF, 0xD8, 0xFF]) || bytes.starts_with(b"BM")) {
        return jpeg_or_bmp_size(path);
    }
    None
}

/// JPEG SOF markers and BMP headers need a deeper scan.
fn jpeg_or_bmp_size(path: &Path) -> Option<NaturalSize> {
    let file = std::fs::File::open(path).ok()?;
    let mut data = Vec::new();
    file.take(256 * 1024).read_to_end(&mut data).ok()?;
    if data.starts_with(b"BM") && data.len() >= 26 {
        let width = i32::from_le_bytes([data[18], data[19], data[20], data[21]]);
        let height = i32::from_le_bytes([data[22], data[23], data[24], data[25]]).abs();
        return NaturalSize::new(width as u32, height as u32);
    }
    if !data.starts_with(&[0xFF, 0xD8]) {
        return None;
    }
    let mut index = 2usize;
    while index + 9 < data.len() {
        if data[index] != 0xFF {
            index += 1;
            continue;
        }
        let marker = data[index + 1];
        // SOF0..SOF15 except DHT (C4), DAC (CC) and RSTn (D0-D7).
        let is_sof =
            (0xC0..=0xCF).contains(&marker) && marker != 0xC4 && marker != 0xC8 && marker != 0xCC;
        if is_sof {
            let height = u16::from_be_bytes([data[index + 5], data[index + 6]]) as u32;
            let width = u16::from_be_bytes([data[index + 7], data[index + 8]]) as u32;
            return NaturalSize::new(width, height);
        }
        if marker == 0xD8 || (0xD0..=0xD7).contains(&marker) || marker == 0x01 {
            index += 2;
            continue;
        }
        if index + 3 >= data.len() {
            return None;
        }
        let segment = u16::from_be_bytes([data[index + 2], data[index + 3]]) as usize;
        index += 2 + segment;
    }
    None
}

// ---------------------------------------------------------------- pdf

/// Read `/MediaBox [w h]` from the first page. PDF units are 1/72 inch, so
/// convert to CSS pixels at 96 DPI.
fn pdf_first_page_size(path: &Path) -> Option<NaturalSize> {
    let file = std::fs::File::open(path).ok()?;
    let mut data = Vec::new();
    file.take(2 * 1024 * 1024).read_to_end(&mut data).ok()?;
    let text = String::from_utf8_lossy(&data);
    let page_start = text.find("/Type /Page")?;
    let search_end = (page_start + 64 * 1024).min(text.len());
    let window = &text[page_start..search_end];
    let box_start = window.find("/MediaBox")?;
    let after = &window[box_start + "/MediaBox".len()..];
    let open = after.find('[')?;
    let close = after[open..].find(']')? + open;
    let values: Vec<f32> = after[open + 1..close]
        .split_whitespace()
        .filter_map(|value| value.parse::<f32>().ok())
        .collect();
    if values.len() < 4 {
        return None;
    }
    let width = (values[2] - values[0]).abs();
    let height = (values[3] - values[1]).abs();
    NaturalSize::new(
        (width * 96.0 / 72.0).round() as u32,
        (height * 96.0 / 72.0).round() as u32,
    )
}

// ---------------------------------------------------------------- video

/// Pull width/height out of an MP4 `tkhd` box. Other containers fall back to
/// the default size; the `<video>` element still letterboxes correctly.
fn video_size(path: &Path) -> Option<NaturalSize> {
    let file = std::fs::File::open(path).ok()?;
    let mut data = Vec::new();
    file.take(4 * 1024 * 1024).read_to_end(&mut data).ok()?;
    let mut index = 0usize;
    while index + 8 <= data.len() {
        let size = u32::from_be_bytes([
            data[index],
            data[index + 1],
            data[index + 2],
            data[index + 3],
        ]) as usize;
        let kind = &data[index + 4..index + 8];
        if size < 8 {
            break;
        }
        if kind == b"moov" || kind == b"trak" || kind == b"mdia" {
            index += 8;
            continue;
        }
        if kind == b"tkhd" {
            let body = &data[index + 8..(index + size).min(data.len())];
            if body.len() < 84 {
                return None;
            }
            // Width/height are 16.16 fixed point at the end of the box.
            let offset = body.len() - 8;
            let width = u32::from_be_bytes([
                body[offset],
                body[offset + 1],
                body[offset + 2],
                body[offset + 3],
            ]) >> 16;
            let height = u32::from_be_bytes([
                body[offset + 4],
                body[offset + 5],
                body[offset + 6],
                body[offset + 7],
            ]) >> 16;
            return NaturalSize::new(width, height);
        }
        index += size;
    }
    None
}

// ---------------------------------------------------------------- office

/// OOXML stores page size in EMU (914400 per inch). Word writes
/// `w:pgSz` in `document.xml`; PowerPoint writes `p:sldSz` in
/// `presentation.xml`; Excel has no page concept so it falls back.
fn office_page_size(path: &Path) -> Option<NaturalSize> {
    let file = std::fs::File::open(path).ok()?;
    let mut archive = zip::ZipArchive::new(file).ok()?;
    let ext = path
        .extension()
        .and_then(|value| value.to_str())
        .unwrap_or("")
        .to_ascii_lowercase();
    let (entry_name, tag) = match ext.as_str() {
        "docx" | "docm" => ("word/document.xml", "w:pgSz"),
        "pptx" | "pptm" | "ppsx" => ("ppt/presentation.xml", "p:sldSz"),
        _ => return None,
    };
    let mut entry = archive.by_name(entry_name).ok()?;
    let mut xml = String::new();
    entry.read_to_string(&mut xml).ok()?;
    let start = xml.find(tag)?;
    let end = xml[start..].find('/').unwrap_or(xml.len() - start) + start;
    let tag_text = &xml[start..end];
    let read_attr = |name: &str| -> Option<f64> {
        let key = format!("{name}=\"");
        let begin = tag_text.find(&key)? + key.len();
        let finish = tag_text[begin..].find('"')? + begin;
        tag_text[begin..finish].parse::<f64>().ok()
    };
    let (width, height) = if tag == "w:pgSz" {
        // Word uses twentieths of a point (1/1440 inch).
        let width = read_attr("w:w")? * 96.0 / 1440.0;
        let height = read_attr("w:h")? * 96.0 / 1440.0;
        (width, height)
    } else {
        let width = read_attr("cx")? / 914_400.0 * 96.0;
        let height = read_attr("cy")? / 914_400.0 * 96.0;
        (width, height)
    };
    NaturalSize::new(width.round() as u32, height.round() as u32)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn rejects_zero_and_oversized() {
        assert!(NaturalSize::new(0, 100).is_none());
        assert!(NaturalSize::new(100, 0).is_none());
        let huge = NaturalSize::new(99_999, 50_000).unwrap();
        assert_eq!(huge.width, 16_384);
        assert_eq!(huge.height, 16_384);
    }

    #[test]
    fn png_header_yields_dimensions() {
        let mut png = vec![0x89, b'P', b'N', b'G', 0x0D, 0x0A, 0x1A, 0x0A];
        png.extend_from_slice(&[0, 0, 0, 13, b'I', b'H', b'D', b'R']);
        png.extend_from_slice(&1920u32.to_be_bytes());
        png.extend_from_slice(&1080u32.to_be_bytes());
        png.extend_from_slice(&[8, 6, 0, 0, 0]);
        let path = std::env::temp_dir().join("shineky-natural-test.png");
        std::fs::write(&path, &png).unwrap();
        let size = image_size(&path).unwrap();
        assert_eq!((size.width, size.height), (1920, 1080));
        let _ = std::fs::remove_file(path);
    }
}
