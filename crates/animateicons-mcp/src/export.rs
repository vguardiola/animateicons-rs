//! Headless PNG frame-sequence export via [`animateicons_tiny_skia`].

use std::path::{Path, PathBuf};

use animateicons_core::Icon;
use animateicons_tiny_skia::{Color, RenderOptions, render_to_pixmap};

use crate::McpError;

/// Default accent color (`#FF7043`) used when `hex_color` is `None`.
pub const DEFAULT_HEX_COLOR: &str = "#FF7043";

/// Parses a `#RRGGBB` or `#RRGGBBAA` hex color string into a [`Color`].
pub fn parse_hex_color(raw: &str) -> Result<Color, McpError> {
    let trimmed = raw.trim();
    let hex = trimmed.strip_prefix('#').unwrap_or(trimmed);

    let parse_byte = |slice: &str| -> Result<u8, McpError> {
        u8::from_str_radix(slice, 16).map_err(|_| McpError::InvalidColor(raw.to_string()))
    };

    match hex.len() {
        6 => {
            let r = parse_byte(&hex[0..2])?;
            let g = parse_byte(&hex[2..4])?;
            let b = parse_byte(&hex[4..6])?;
            Ok(Color::from_rgba8(r, g, b, 255))
        }
        8 => {
            let r = parse_byte(&hex[0..2])?;
            let g = parse_byte(&hex[2..4])?;
            let b = parse_byte(&hex[4..6])?;
            let a = parse_byte(&hex[6..8])?;
            Ok(Color::from_rgba8(r, g, b, a))
        }
        _ => Err(McpError::InvalidColor(raw.to_string())),
    }
}

/// Renders `frames` (`1..=120`) PNG images of `icon` at `size_px` (`16..=1024`)
/// into `out_dir` using `hex_color` (default `#FF7043`).
pub fn export_frames(
    icon: Icon,
    out_dir: &Path,
    frames: u32,
    size_px: u32,
    hex_color: Option<&str>,
) -> Result<Vec<PathBuf>, McpError> {
    let frames = frames.clamp(1, 120);
    let size_px = size_px.clamp(16, 1024);
    let color = match hex_color {
        Some(raw) => parse_hex_color(raw)?,
        None => parse_hex_color(DEFAULT_HEX_COLOR)?,
    };

    let compiled = icon.def().compile()?;
    std::fs::create_dir_all(out_dir)?;

    let opts = RenderOptions {
        size_px,
        color,
        stroke_scale: 1.0,
        duration_scale: 1.0,
    };

    let mut paths = Vec::with_capacity(frames as usize);
    for i in 0..frames {
        let (active, elapsed) = if frames == 1 {
            (false, 0.0)
        } else {
            let t = compiled.total_duration * (i as f32 / (frames - 1) as f32);
            (true, t)
        };

        let pixmap = render_to_pixmap(&compiled, active, elapsed, opts)
            .ok_or_else(|| McpError::Export("failed to allocate pixmap".to_string()))?;

        let filename = format!("{}-{i:03}.png", icon.id());
        let path = out_dir.join(filename);
        pixmap
            .save_png(&path)
            .map_err(|err| McpError::Export(err.to_string()))?;
        paths.push(path);
    }

    Ok(paths)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parse_hex_color_handles_rgb_rgba_and_errors() -> Result<(), McpError> {
        let c6 = parse_hex_color("#ff7043")?;
        assert!((c6.alpha() - 1.0).abs() < 1e-4);

        let c8 = parse_hex_color("#ff704380")?;
        assert!((c8.alpha() - (128.0 / 255.0)).abs() < 0.01);

        assert!(parse_hex_color("not-a-color").is_err());
        assert!(parse_hex_color("#12345").is_err());
        Ok(())
    }

    #[test]
    fn export_frames_writes_clamped_png_files() -> Result<(), Box<dyn std::error::Error>> {
        let unique = format!(
            "animateicons-mcp-test-{}",
            std::time::SystemTime::now()
                .duration_since(std::time::UNIX_EPOCH)?
                .as_nanos()
        );
        let dir = std::env::temp_dir().join(unique);

        let paths = export_frames(Icon::LuBellRing, &dir, 3, 48, None)?;
        assert_eq!(paths.len(), 3);
        for path in &paths {
            let meta = std::fs::metadata(path)?;
            assert!(meta.len() > 0);
        }

        let _ = std::fs::remove_dir_all(&dir);
        Ok(())
    }
}
