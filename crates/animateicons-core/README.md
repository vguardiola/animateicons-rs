# animateicons-core

Framework-agnostic animated vector icon engine ported from [AnimateIcons](https://github.com/Avijit07x/animateicons) (**1,500 icons**: 999 Lucide + 501 Huge) using `kurbo::BezPath` and CSS/Motion cubic-Bézier keyframes.

## Quick Example

```rust
use animateicons_core::{EvaluatedStroke, Icon};

fn main() -> Result<(), animateicons_core::Error> {
    let compiled = Icon::LuBellRing.def().compile()?;
    let mut strokes: Vec<EvaluatedStroke> = Vec::new();
    compiled.evaluate_into(true, 0.25, 1.0, &mut strokes);
    println!("Evaluated {} strokes", strokes.len());
    Ok(())
}
```

## Feature Flags

Both icon sets are enabled by default. Disable one to reduce binary size:

```toml
animateicons-core = { version = "0.1.1", default-features = false, features = ["lucide"] }
```

- `lucide` — 999 Lucide icons (`Icon::Lu*`, `stroke-width = 2.0`)
- `huge` — 501 Hugeicons (`Icon::Hu*`, `stroke-width = 1.5`)

## Attribution & Licensing

Rust crate licensed under MIT. Icon definitions are ported from [AnimateIcons](https://github.com/Avijit07x/animateicons) (MIT), based on Lucide (ISC), Feather (MIT), and Hugeicons Free (MIT).
