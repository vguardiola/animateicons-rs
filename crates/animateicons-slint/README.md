# animateicons-slint

Slint `slint::Image` rasterization helper for [`animateicons-core`](https://crates.io/crates/animateicons-core) backed by `animateicons-tiny-skia` (1,500 animated vector icons).

## Quick Example

```rust
use animateicons_slint::{Color, Icon, RenderOptions, render_slint_image};

fn render_frame(elapsed_secs: f32) -> Result<slint::Image, animateicons_core::Error> {
    let compiled = Icon::LuDownload.def().compile()?;
    Ok(render_slint_image(
        &compiled,
        true,
        elapsed_secs,
        RenderOptions {
            size_px: 64,
            color: Color::WHITE,
            ..Default::default()
        },
    ))
}
```

## Attribution & Licensing

Rust crate licensed under MIT (`slint` is licensed under `GPL-3.0-only` OR `Slint-Royalty-free-2.0` OR Commercial). Icon definitions are ported from [AnimateIcons](https://github.com/Avijit07x/animateicons) (MIT), based on Lucide (ISC), Feather (MIT), and Hugeicons Free (MIT).
