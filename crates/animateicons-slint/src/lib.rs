//! [`slint`] helper that renders [`animateicons_core`] frames into crisp [`slint::Image`]s.

#![deny(missing_docs)]

pub use animateicons_core::{CompiledIcon, Icon, IconDef, Library};
pub use animateicons_tiny_skia::{Color, RenderOptions};
use slint::{Image, Rgba8Pixel, SharedPixelBuffer};

/// Renders a single frame of `compiled` into a [`slint::Image`].
#[must_use]
pub fn render_slint_image(
    compiled: &CompiledIcon,
    active: bool,
    elapsed: f32,
    opts: RenderOptions,
) -> Image {
    let Some(pixmap) = animateicons_tiny_skia::render_to_pixmap(compiled, active, elapsed, opts)
    else {
        return Image::default();
    };

    // Convert premultiplied RGBA from tiny-skia to straight RGBA8 for Slint.
    let width = pixmap.width();
    let height = pixmap.height();
    let mut buf = SharedPixelBuffer::<Rgba8Pixel>::new(width, height);
    let dst = buf.make_mut_slice();
    for (src_px, dst_px) in pixmap.pixels().iter().zip(dst.iter_mut()) {
        let c = src_px.demultiply();
        *dst_px = Rgba8Pixel::new(c.red(), c.green(), c.blue(), c.alpha());
    }
    Image::from_rgba8(buf)
}
