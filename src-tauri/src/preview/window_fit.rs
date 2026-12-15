// ShineKy (闪启) - Windows Quick Launcher
// Copyright (C) 2026 Wendell Dai
// SPDX-License-Identifier: GPL-3.0-only

//! Turn a file's natural size into a concrete preview-window rectangle.
//!
//! Three layers bound the result, in order of increasing authority:
//!
//! 1. **Content** — images, PDF/Office pages and video frames have an
//!    intrinsic size; the window hugs it so there is no dead letterboxing.
//! 2. **Default** — the user's last window size (first run: 860×600). A tiny
//!    icon never shrinks the window below this, but a large photo may grow
//!    it.
//! 3. **Screen** — the monitor under the cursor, minus a margin. A 4K
//!    screenshot on a 1080p display is scaled to fit instead of spilling
//!    off-screen.
//!
//! Text, folders, fonts and audio have no intrinsic size and use the default
//! layer directly.

use super::natural_size::NaturalSize;

/// Default window size on first launch, in CSS pixels.
pub const DEFAULT_WIDTH: u32 = 860;
pub const DEFAULT_HEIGHT: u32 = 600;
/// Audio needs far less room; keep it from looking like an empty canvas.
pub const AUDIO_WIDTH: u32 = 560;
pub const AUDIO_HEIGHT: u32 = 360;
/// Fraction of the monitor work area the window may occupy.
const SCREEN_FILL: f32 = 0.92;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Rect {
    pub x: i32,
    pub y: i32,
    pub width: u32,
    pub height: u32,
}

/// Work area of one monitor, in physical pixels.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct WorkArea {
    pub left: i32,
    pub top: i32,
    pub width: u32,
    pub height: u32,
}

/// Compute the window rectangle for a preview.
///
/// * `natural` — content size in CSS pixels, when the type has one.
/// * `default_size` — the user's remembered window size in CSS pixels.
/// * `kind` — the file category, used to special-case audio.
/// * `scale` — window scale factor (1.0, 1.25, 1.5, …).
/// * `area` — work area of the monitor the window should appear on.
pub fn fit(
    natural: Option<NaturalSize>,
    default_size: (u32, u32),
    kind: &str,
    scale: f32,
    area: WorkArea,
) -> Rect {
    let scale = if scale.is_finite() && scale > 0.0 {
        scale
    } else {
        1.0
    };
    let (default_width, default_height) = if kind == "audio" {
        (AUDIO_WIDTH, AUDIO_HEIGHT)
    } else if default_size.0 >= 320 && default_size.1 >= 240 {
        default_size
    } else {
        (DEFAULT_WIDTH, DEFAULT_HEIGHT)
    };

    // Work area converted to CSS pixels is the hard ceiling.
    let max_width = ((area.width as f32 * SCREEN_FILL) / scale).max(320.0);
    let max_height = ((area.height as f32 * SCREEN_FILL) / scale).max(240.0);

    let (mut width, mut height) = match natural {
        // Content drives the size, but never below the default: a 200px
        // icon still gets a comfortable window.
        Some(size) => (
            size.width.max(default_width),
            size.height.max(default_height),
        ),
        None => (default_width, default_height),
    };

    // Clamp to the screen while preserving the aspect ratio of whatever we
    // ended up with, so an oversized photo scales instead of cropping.
    if width as f32 > max_width || height as f32 > max_height {
        let ratio = (max_width / width as f32).min(max_height / height as f32);
        width = ((width as f32 * ratio).round() as u32).max(320);
        height = ((height as f32 * ratio).round() as u32).max(240);
    }

    let pixel_width = (width as f32 * scale).round() as i32;
    let pixel_height = (height as f32 * scale).round() as i32;
    let x = area.left + ((area.width as i32 - pixel_width) / 2).max(0);
    let y = area.top + ((area.height as i32 - pixel_height) / 2).max(0);
    Rect {
        x,
        y,
        width: pixel_width as u32,
        height: pixel_height as u32,
    }
}

/// Kinds whose windows are sized the same way.
fn size_group(kind: &str) -> &'static str {
    match kind {
        "image" => "image",
        "pdf" => "pdf",
        "video" => "video",
        "office" => "office",
        "audio" => "audio",
        _ => "flow",
    }
}

/// Decide whether the window should be resized when switching files.
///
/// Resizing on every `↑`/`↓` press makes the window jump around, which is
/// the single most annoying thing a previewer can do. Only cross-category
/// switches (image → text) or a large change in content size resize it.
pub fn should_resize(
    previous_kind: &str,
    next_kind: &str,
    previous: Option<NaturalSize>,
    next: Option<NaturalSize>,
) -> bool {
    // Kinds that share a sizing model (no intrinsic size) must not trigger
    // a resize when the user walks from a .txt to a .json to a .md.
    if size_group(previous_kind) != size_group(next_kind) {
        return true;
    }
    match (previous, next) {
        (Some(before), Some(after)) => {
            let width_change = (before.width as i64 - after.width as i64).unsigned_abs();
            let height_change = (before.height as i64 - after.height as i64).unsigned_abs();
            width_change > 160 || height_change > 160
        }
        (None, Some(_)) | (Some(_), None) => true,
        (None, None) => false,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn area() -> WorkArea {
        WorkArea {
            left: 0,
            top: 0,
            width: 1920,
            height: 1040,
        }
    }

    #[test]
    fn text_uses_default_size() {
        let rect = fit(None, (860, 600), "text", 1.0, area());
        assert_eq!(rect.width, 860);
        assert_eq!(rect.height, 600);
    }

    #[test]
    fn audio_uses_compact_size() {
        let rect = fit(None, (860, 600), "audio", 1.0, area());
        assert_eq!(rect.width, AUDIO_WIDTH);
        assert_eq!(rect.height, AUDIO_HEIGHT);
    }

    #[test]
    fn small_image_never_shrinks_below_default() {
        let natural = NaturalSize::new(200, 100).unwrap();
        let rect = fit(Some(natural), (860, 600), "image", 1.0, area());
        assert_eq!(rect.width, 860);
        assert_eq!(rect.height, 600);
    }

    fn large_image_grows_to_content_when_it_fits() {
        let natural = NaturalSize::new(1400, 900).unwrap();
        let rect = fit(Some(natural), (860, 600), "image", 1.0, area());
        assert_eq!(rect.width, 1400);
        assert_eq!(rect.height, 900);
    }

    #[test]
    fn tall_image_is_clamped_by_height() {
        let natural = NaturalSize::new(1000, 3000).unwrap();
        let rect = fit(Some(natural), (860, 600), "image", 1.0, area());
        assert_eq!(rect.height, 957);
        // 957 * (1000 / 3000) = 319, lifted to the 320px floor.
        assert_eq!(rect.width, 320);
    }

    #[test]
    fn oversized_image_is_clamped_to_screen_preserving_ratio() {
        let natural = NaturalSize::new(3840, 2160).unwrap();
        let rect = fit(Some(natural), (860, 600), "image", 1.0, area());
        // 1920*0.92 = 1766 wide, 1040*0.92 = 956 tall; 16:9 fits width.
        assert_eq!(rect.width, 1701);
        assert_eq!(rect.height, 957);
    }

    #[test]
    fn centers_within_work_area() {
        let rect = fit(None, (860, 600), "text", 1.0, area());
        assert_eq!(rect.x, (1920 - 860) / 2);
        assert_eq!(rect.y, (1040 - 600) / 2);
    }

    #[test]
    fn accounts_for_scale_factor() {
        let rect = fit(None, (860, 600), "text", 1.5, area());
        assert_eq!(rect.width, 1290);
        assert_eq!(rect.height, 900);
    }

    #[test]
    fn resizes_only_on_meaningful_changes() {
        let small = NaturalSize::new(800, 600).unwrap();
        let big = NaturalSize::new(1600, 1200).unwrap();
        // Same category, similar size: leave the window alone.
        assert!(!should_resize(
            "image",
            "image",
            Some(small),
            Some(NaturalSize::new(900, 650).unwrap())
        ));
        // Same category, big jump: resize.
        assert!(should_resize("image", "image", Some(small), Some(big)));
        // Crossing categories always resizes.
        assert!(should_resize("image", "text", Some(small), None));
        // Both without intrinsic size: no jump.
        assert!(!should_resize("text", "code", None, None));
    }
}
