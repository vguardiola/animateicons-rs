# animateicons-tiny-skia

CPU vector rasterizer for [`animateicons-core`](https://crates.io/crates/animateicons-core) using `tiny-skia::Pixmap`. Renders any of the 1,500 animated icons into anti-aliased RGBA pixel buffers or PNG files (useful for `softbuffer`, Bevy textures, Slint, or sprite-sheet export).

## Quick Example

```rust
use animateicons_tiny_skia::{Color, Icon, RenderOptions, render_to_pixmap};

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let compiled = Icon::LuBellRing.def().compile()?;
    if let Some(pixmap) = render_to_pixmap(&compiled, true, 0.25, RenderOptions {
        size_px: 128,
        color: Color::WHITE,
        ..Default::default()
    }) {
        pixmap.save_png("bell-ring.png")?;
    }
    Ok(())
}
```

## Attribution & Licensing

Rust crate licensed under MIT (`tiny-skia` is `BSD-3-Clause`). Icon definitions are ported from [AnimateIcons](https://github.com/Avijit07x/animateicons) (MIT), based on Lucide (ISC), Feather (MIT), and Hugeicons Free (MIT).
