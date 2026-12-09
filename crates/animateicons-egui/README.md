# animateicons-egui

Native `egui` renderer and interactive `AnimatedIcon` widget for [`animateicons-core`](https://crates.io/crates/animateicons-core) (1,500 animated vector icons).

## Quick Example

```rust
use animateicons_egui::{AnimatedIcon, Icon, Trigger};

fn toolbar(ui: &mut egui::Ui) {
    if ui
        .add(
            AnimatedIcon::new(Icon::LuSettings)
                .size(24.0)
                .hover_color(egui::Color32::LIGHT_BLUE)
                .trigger(Trigger::Hover),
        )
        .clicked()
    {
        // handle click
    }
}
```

## Attribution & Licensing

Rust crate licensed under MIT (`egui` is `MIT OR Apache-2.0`). Icon definitions are ported from [AnimateIcons](https://github.com/Avijit07x/animateicons) (MIT), based on Lucide (ISC), Feather (MIT), and Hugeicons Free (MIT).
