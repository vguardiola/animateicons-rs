---
name: animateicons-rs
description: Integrates native animated vector icons from animateicons-rs into Rust GUI applications (egui, Iced, Slint, GTK4, tiny-skia, Bevy), selects crates and feature flags, searches the 1,500 Lucide and Huge icons, and queries animateicons-mcp.
---

# AnimateIcons for Rust (`animateicons-rs`)

Use this skill when adding native, zero-WebView animated SVG icons (999 Lucide + 501 Huge) to Rust GUI applications or headless renderers.

## Quick Crate Chooser

Choose either the `animateicons` umbrella crate (with backend feature flags) or a standalone backend crate:

| Use Case | Umbrella Crate (`animateicons`) | Individual Crate | Rendering / Notes |
| --- | --- | --- | --- |
| Multi-backend / quick setup | `features = ["egui"]` (any combo of `egui`, `iced`, `slint`, `gtk4`, `tiny-skia`) | — | Re-exports `animateicons-core` + selected backend(s) |
| **egui** (`0.31`) | `features = ["egui"]` | `animateicons-egui` | `AnimatedIcon` widget (`egui::Widget`) & `paint_compiled_icon` |
| **Iced** (`0.13`) | `features = ["iced"]` | `animateicons-iced` | `AnimatedIconProgram` (`canvas::Program`) & `draw_compiled_icon` |
| **Slint** (`1.19`) | `features = ["slint"]` | `animateicons-slint` | `render_slint_image` (`slint::Image` via `tiny-skia`) |
| **GTK4** (`0.9`) | `features = ["gtk4"]` | `animateicons-gtk4` | `animated_icon_widget` (`DrawingArea` + Cairo) & `draw_cairo` |
| **Bevy / `softbuffer` / PNG** | `features = ["tiny-skia"]` | `animateicons-tiny-skia` | CPU RGBA `tiny_skia::Pixmap` (`render_to_pixmap`, `render_into_pixmap`) |
| **Custom renderer** | `default-features = false, features = ["lucide"]` | `animateicons-core` | Pure Rust `kurbo::BezPath` + keyframe engine, no GUI deps |

For `Cargo.toml` snippets and complete examples for every backend, see [frameworks.md](./references/frameworks.md).

## Never Hallucinate `Icon::Lu*` or `Icon::Hu*` Variants

Do **not** guess enum variant names from memory (naming varies between `LuRefreshCw`, `HuArrowReloadHorizontal`, `LuBellRing`, etc.). Always verify the exact variant before writing Rust code using one of:

1. **MCP tools** (`animateicons-mcp`):
   - `search_icons` — find matching icon IDs (`lu-*` / `hu-*`) and `Icon::*` variants by keyword.
   - `get_icon_info` — inspect duration, viewBox, stroke width, and variant metadata.
   - `get_snippet` — generate a ready-to-paste snippet for a verified icon and target framework.
2. **CLI**:
   ```bash
   animateicons-mcp search bell
   ```
3. **Rust catalog lookup**:
   - `Icon::search("bell")` returns an iterator over matching `Icon` values.
   - `Icon::from_id("lu-bell-ring")` looks up a registry ID or short name at runtime.

Convention: Lucide variants start with `Icon::Lu*` (`stroke-width = 2.0`), and Hugeicons variants start with `Icon::Hu*` (`stroke-width = 1.5`).

## Lean Compile Times & Binary Sizes

Both `lucide` (999 icons) and `huge` (501 icons) are enabled by default. If your app only uses one icon set, disable defaults to shrink compile time and binary size:

```toml
# Umbrella crate with only Lucide + egui
animateicons = { version = "0.1", default-features = false, features = ["lucide", "egui"] }

# Or restrict animateicons-core directly when using an individual backend crate
animateicons-core = { version = "0.1", default-features = false, features = ["huge"] }
```

Available feature flags on `animateicons`: `lucide`, `huge`, `egui`, `iced`, `slint`, `gtk4`, `tiny-skia`.

## Core Invariants

1. **Compile once, evaluate per frame**: Call `icon.def().compile()` once (or use `compiled_icon(icon)` / `std::sync::OnceLock`), never inside the draw loop. Evaluate frames with `CompiledIcon::evaluate_into(active, elapsed, duration_scale, &mut strokes)` to reuse a single `Vec<EvaluatedStroke>`.
2. **Zero idle CPU**: Only request repaints/redraws while an animation is actively playing (`elapsed < compiled.total_duration * duration_scale`) or explicitly configured to loop (`Trigger::Loop` in egui, `.looping(true)` in Iced, etc.).
3. **Respect stroke/fill flags and opacity**: Always render with round line caps and round line joins (`LineCap::Round`, `LineJoin::Round`), honor both `item.stroked` and `item.filled`, and scale alpha by `item.opacity`.
4. **No `.unwrap()` or `.expect()`**: Handle `IconDef::compile()` `Result` via `?`, `let ... else`, or pattern matching.
5. **Licensing & notices**:
   - Preserve `LICENSE` (MIT) and `THIRD_PARTY_NOTICES.md` when redistributing icons: **AnimateIcons** (MIT, Avijit Dey), **Lucide** (ISC), **Feather** (MIT), and **Hugeicons Free** (MIT).
   - **Permissive backends**: `animateicons-core`, `animateicons-tiny-skia`, `animateicons-egui`, and `animateicons-iced` use permissive dependencies (`MIT` / `Apache-2.0` / `BSD-3-Clause`).
   - **GTK4**: `animateicons-gtk4` dynamically links system GTK4 (**`LGPL-2.1`**).
   - **Slint**: `animateicons-slint` depends on `slint` (**`GPL-3.0-only`** OR **`Slint-Royalty-free-2.0`** with attribution OR Commercial).
