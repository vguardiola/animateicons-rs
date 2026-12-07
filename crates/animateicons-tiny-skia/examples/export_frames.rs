//! Renders a sequence of PNG frames for an animated icon into `/tmp/animateicons-frames`.

use animateicons_tiny_skia::{Color, Icon, RenderOptions, render_to_pixmap};
use std::path::PathBuf;

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let icon = Icon::LuBellRing;
    let compiled = icon.def().compile()?;
    let out_dir = PathBuf::from("/tmp/animateicons-frames");
    std::fs::create_dir_all(&out_dir)?;

    let frames = 12;
    let opts = RenderOptions {
        size_px: 128,
        color: Color::from_rgba8(99, 179, 237, 255),
        stroke_scale: 1.0,
        duration_scale: 1.0,
    };

    for i in 0..frames {
        let t = compiled.total_duration * (i as f32 / (frames - 1) as f32);
        if let Some(pixmap) = render_to_pixmap(&compiled, true, t, opts) {
            let path = out_dir.join(format!("{}-{i:02}.png", icon.id()));
            pixmap.save_png(&path)?;
        }
    }

    println!("Exported {frames} PNG frames to {}", out_dir.display());
    Ok(())
}
