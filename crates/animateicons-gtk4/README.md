# animateicons-gtk4

Native `gtk4::DrawingArea` + Cairo animated vector icon widget for [`animateicons-core`](https://crates.io/crates/animateicons-core) (1,500 animated vector icons).

## Quick Example

```rust
use std::{cell::Cell, rc::Rc};
use animateicons_gtk4::{Icon, animated_icon_widget};

fn build_icon() -> gtk4::DrawingArea {
    let looping = Rc::new(Cell::new(false));
    animated_icon_widget(Icon::LuRefreshCw, 32, (1.0, 1.0, 1.0, 1.0), looping)
}
```

## Attribution & Licensing

Rust crate licensed under MIT (`gtk4-rs` bindings are `MIT`; system GTK4 C library is `LGPL-2.1`). Icon definitions are ported from [AnimateIcons](https://github.com/Avijit07x/animateicons) (MIT), based on Lucide (ISC), Feather (MIT), and Hugeicons Free (MIT).
