//! High-quality CPU vector rasterizer for [`animateicons_core`] using [`tiny_skia`].
//!
//! Renders any [`CompiledIcon`] into an RGBA [`tiny_skia::Pixmap`] with
//! anti-aliased strokes, round line caps/joins, fills, and per-node opacity.
//! Useful for Slint, Bevy textures, `softbuffer`, or headless PNG/sprite export.

#![deny(missing_docs)]

pub use animateicons_core::{CompiledIcon, Icon, IconDef, Library};
use kurbo::PathEl;
pub use tiny_skia::{Color, Pixmap};
use tiny_skia::{FillRule, LineCap, LineJoin, Paint, PathBuilder, Stroke, Transform};

/// Options controlling how an icon frame is rasterized.
#[derive(Debug, Clone, Copy)]
pub struct RenderOptions {
    /// Output width & height in physical pixels.
    pub size_px: u32,
    /// Foreground RGBA color.
    pub color: Color,
    /// Multiplier on the SVG `stroke-width` (default `1.0`).
    pub stroke_scale: f32,
    /// Duration scale multiplier (default `1.0`).
    pub duration_scale: f32,
}

impl Default for RenderOptions {
    fn default() -> Self {
        Self {
            size_px: 64,
            color: Color::WHITE,
            stroke_scale: 1.0,
            duration_scale: 1.0,
        }
    }
}

/// Renders a single frame of `compiled` into a newly allocated [`Pixmap`].
#[must_use]
pub fn render_to_pixmap(
    compiled: &CompiledIcon,
    active: bool,
    elapsed: f32,
    opts: RenderOptions,
) -> Option<Pixmap> {
    let mut pixmap = Pixmap::new(opts.size_px.max(1), opts.size_px.max(1))?;
    render_into_pixmap(&mut pixmap, compiled, active, elapsed, opts);
    Some(pixmap)
}

/// Renders a single frame of `compiled` into an existing [`Pixmap`] (clearing it first).
pub fn render_into_pixmap(
    pixmap: &mut Pixmap,
    compiled: &CompiledIcon,
    active: bool,
    elapsed: f32,
    opts: RenderOptions,
) {
    pixmap.fill(Color::TRANSPARENT);

    let side = pixmap.width().min(pixmap.height()) as f32;
    let scale = side / compiled.view_box as f32;
    let ox = (pixmap.width() as f32 - compiled.view_box as f32 * scale) * 0.5;
    let oy = (pixmap.height() as f32 - compiled.view_box as f32 * scale) * 0.5;
    let xform = Transform::from_row(scale, 0.0, 0.0, scale, ox, oy);

    let mut evaluated = Vec::new();
    compiled.evaluate_into(active, elapsed, opts.duration_scale, &mut evaluated);

    for item in &evaluated {
        let mut pb = PathBuilder::new();
        for el in item.path.elements() {
            match *el {
                PathEl::MoveTo(p) => pb.move_to(p.x as f32, p.y as f32),
                PathEl::LineTo(p) => pb.line_to(p.x as f32, p.y as f32),
                PathEl::QuadTo(p1, p2) => {
                    pb.quad_to(p1.x as f32, p1.y as f32, p2.x as f32, p2.y as f32);
                }
                PathEl::CurveTo(p1, p2, p3) => {
                    pb.cubic_to(
                        p1.x as f32,
                        p1.y as f32,
                        p2.x as f32,
                        p2.y as f32,
                        p3.x as f32,
                        p3.y as f32,
                    );
                }
                PathEl::ClosePath => pb.close(),
            }
        }
        let Some(path) = pb.finish() else {
            continue;
        };

        let mut paint = Paint {
            anti_alias: true,
            ..Paint::default()
        };
        let mut c = opts.color;
        c.set_alpha((c.alpha() * item.opacity).clamp(0.0, 1.0));
        paint.set_color(c);

        if item.filled {
            pixmap.fill_path(&path, &paint, FillRule::Winding, xform, None);
        }
        if item.stroked {
            let stroke = Stroke {
                width: item.stroke_width as f32 * opts.stroke_scale,
                line_cap: LineCap::Round,
                line_join: LineJoin::Round,
                ..Stroke::default()
            };
            pixmap.stroke_path(&path, &paint, &stroke, xform, None);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn render_to_pixmap_should_draw_non_empty_pixels() {
        let compiled = Icon::LuBellRing.def().compile().ok();
        assert!(compiled.is_some());
        if let Some(compiled) = compiled {
            let pixmap = render_to_pixmap(&compiled, true, 0.3, RenderOptions::default());
            assert!(pixmap.is_some());
            if let Some(pm) = pixmap {
                assert!(pm.data().iter().any(|&b| b != 0));
            }
        }
    }
}
