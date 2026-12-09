# animateicons-rs

Native Rust port of [AnimateIcons](https://animateicons.in) — **1,500 animated vector icons** (999 Lucide + 501 Huge) with a framework-agnostic Rust animation engine and native renderers for **egui**, **Iced**, **Slint**, **GTK4**, and **tiny-skia**.

No WebView, no JavaScript runtime: every icon is compiled directly to `kurbo::BezPath` geometry and evaluated per frame with exact CSS/Motion cubic-Bézier keyframes.

## Workspace Crates

| Crate | Target | Rendering Backend | Interactive Demo |
| --- | --- | --- | --- |
| `animateicons` | Umbrella crate | Re-exports `core` + optional GUI adapters | — |
| `animateicons-core` | Pure Rust (no GUI) | `kurbo::BezPath` + keyframe engine | — |
| `animateicons-egui` | `egui 0.38` | `egui::Painter` + `AnimatedIcon` widget | `cargo run -p animateicons-egui --example desktop_demo` |
| `animateicons-iced` | `iced 0.14` | `iced::widget::canvas::Program` | `cargo run -p animateicons-iced --example iced_demo` |
| `animateicons-slint` | `slint 1.19` | `slint::Image` via `animateicons-tiny-skia` | `cargo run -p animateicons-slint --example slint_demo` |
| `animateicons-gtk4` | `gtk4 0.11` | `gtk4::DrawingArea` + native `cairo` | `cargo run -p animateicons-gtk4 --example gtk4_demo` |
| `animateicons-tiny-skia` | CPU RGBA / PNG | `tiny-skia::Pixmap` (Bevy, `softbuffer`, sprites) | `cargo run -p animateicons-tiny-skia --example export_frames` |
| `animateicons-mcp` | MCP stdio + CLI | JSON-RPC 2.0 server, snippets, PNG export | `cargo run -p animateicons-mcp -- --help` |

## Architecture

```text
AnimateIcons (1,500 icons)
        │  tools/generate_icons.py
        ▼
animateicons-core  (Icon enum, IconDef, Easing, Track, NodeAnimation, CompiledIcon -> Vec<EvaluatedStroke>)
        ├──▶ animateicons-egui       (egui::Widget + Painter)
        ├──▶ animateicons-iced       (iced::widget::canvas::Program)
        ├──▶ animateicons-gtk4       (gtk4::DrawingArea + Cairo)
        └──▶ animateicons-tiny-skia  (tiny-skia::Pixmap RGBA / PNG)
                 └──▶ animateicons-slint (slint::Image)
```

### Umbrella Crate (`animateicons`)

Install `animateicons` with only the icon sets and GUI backends you need:

```toml
animateicons = { version = "0.1.2", default-features = false, features = ["lucide", "egui"] }
```

### Feature Flags (`animateicons-core`)

Both icon sets are enabled by default. You can disable either one to reduce binary size:

```toml
animateicons-core = { path = "crates/animateicons-core", default-features = false, features = ["lucide"] }
```

- `lucide` — 999 Lucide icons (`Icon::Lu*`, `stroke-width = 2.0`)
- `huge` — 501 Hugeicons (`Icon::Hu*`, `stroke-width = 1.5`)

## Quick Examples

### egui

```rust
use animateicons_egui::{AnimatedIcon, Icon, Trigger};

if ui.add(
    AnimatedIcon::new(Icon::LuSettings)
        .size(24.0)
        .hover_color(egui::Color32::LIGHT_BLUE)
        .trigger(Trigger::Hover),
).clicked() {
    // handle click
}
```

### Iced

```rust
use animateicons_iced::{AnimatedIconProgram, Icon};

AnimatedIconProgram::new(Icon::LuBellRing, now)
    .size(32.0)
    .color(iced::Color::WHITE)
    .on_click(Message::BellClicked)
    .view()
```

### GTK4

```rust
use std::{cell::Cell, rc::Rc};
use animateicons_gtk4::{Icon, animated_icon_widget};

let looping = Rc::new(Cell::new(false));
let widget = animated_icon_widget(Icon::LuRefreshCw, 32, (1.0, 1.0, 1.0, 1.0), looping);
```

### Slint / tiny-skia

```rust
use animateicons_slint::{Color, Icon, RenderOptions, render_slint_image};

let compiled = Icon::LuDownload.def().compile()?;
let image = render_slint_image(&compiled, true, elapsed_secs, RenderOptions {
    size_px: 64,
    color: Color::WHITE,
    ..Default::default()
});
```

## Running the Demos

```bash
# egui: searchable gallery of all 1,500 icons + desktop toolbar
cargo run -p animateicons-egui --example desktop_demo

# Iced: searchable gallery of all 1,500 icons
cargo run -p animateicons-iced --example iced_demo

# Slint: declarative interactive desktop window
cargo run -p animateicons-slint --example slint_demo

# GTK4: native GTK4 + Cairo window with live search (requires libgtk-4-dev)
cargo run -p animateicons-gtk4 --example gtk4_demo

# tiny-skia: renders 12 animated PNG frames to /tmp/animateicons-frames
cargo run -p animateicons-tiny-skia --example export_frames

# MCP server & CLI: search icons, generate snippets, or dump the web catalog JSON
cargo run -p animateicons-mcp -- search "notificación" --limit 5
```

## Regenerating the Icon Catalog

`tools/generate_icons.py` generates `crates/animateicons-core/src/generated/{lucide,huge,mod}.rs` from the extracted AnimateIcons JSON catalog:

```bash
python3 tools/generate_icons.py <all-icons.json> crates/animateicons-core/src/generated
```

## Licensing

- This repository's Rust code is licensed under the **MIT License** — see [LICENSE](LICENSE).
- The 1,500 icon definitions are ported from **AnimateIcons** (MIT), based on **Lucide** (ISC), **Feather** (MIT), and **Hugeicons Free** (MIT). Full upstream copyright notices are preserved in [THIRD_PARTY_NOTICES.md](THIRD_PARTY_NOTICES.md) and must be kept when redistributing the icons.
- Note on GUI adapters: `animateicons-core`, `animateicons-tiny-skia`, `animateicons-egui`, and `animateicons-iced` use purely permissive dependencies (`MIT` / `Apache-2.0` / `BSD-3-Clause`). `animateicons-gtk4` dynamically links GTK4 (`LGPL-2.1`), and `animateicons-slint` depends on `slint` (`GPL-3.0-only` OR `Slint-Royalty-free-2.0` OR Commercial).
