# animateicons

Umbrella crate for the **AnimateIcons** Rust ecosystem — **1,500 animated vector icons** (999 Lucide + 501 Huge) with feature-gated renderers for `egui`, `iced`, `slint`, `gtk4`, and `tiny-skia`.

## Quick Example

```toml
[dependencies]
animateicons = { version = "0.1.1", default-features = false, features = ["lucide", "egui"] }
```

```rust
use animateicons::{Icon, egui::{AnimatedIcon, Trigger}};

fn toolbar(ui: &mut egui::Ui) {
    if ui.add(AnimatedIcon::new(Icon::LuSettings).size(24.0).trigger(Trigger::Hover)).clicked() {
        // handle click
    }
}
```

## Feature Flags

- **Icon sets** (both enabled by default):
  - `lucide` — 999 Lucide icons (`Icon::Lu*`)
  - `huge` — 501 Hugeicons (`Icon::Hu*`)
- **GUI / rasterizer backends** (all opt-in):
  - `egui` — re-exports `animateicons_egui` as `animateicons::egui`
  - `iced` — re-exports `animateicons_iced` as `animateicons::iced`
  - `slint` — re-exports `animateicons_slint` as `animateicons::slint`
  - `gtk4` — re-exports `animateicons_gtk4` as `animateicons::gtk4`
  - `tiny-skia` — re-exports `animateicons_tiny_skia` as `animateicons::tiny_skia`

## Attribution & Licensing

Rust crate licensed under MIT. Icon definitions are ported from [AnimateIcons](https://github.com/Avijit07x/animateicons) (MIT), based on Lucide (ISC), Feather (MIT), and Hugeicons Free (MIT).
