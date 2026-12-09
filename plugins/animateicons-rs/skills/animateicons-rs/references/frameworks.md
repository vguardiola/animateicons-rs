# AnimateIcons Framework Integration Guide

Complete `Cargo.toml` snippets and verified Rust API examples for every `animateicons-rs` crate.

> Before choosing an icon variant (`Icon::Lu*` or `Icon::Hu*`), verify the exact name via `animateicons-mcp` (`search_icons`, `get_icon_info`, `get_snippet`), `animateicons-mcp search <query>`, or `Icon::search("...")`.

---

## 1. Umbrella Crate (`animateicons`)

Use the `animateicons` umbrella crate to enable one or more backends and icon sets via Cargo feature flags.

Available features:
- **Backends**: `egui`, `iced`, `slint`, `gtk4`, `tiny-skia`
- **Icon sets** (both enabled by default): `lucide` (999 icons), `huge` (501 icons)

```toml
[dependencies]
# Default icon sets (lucide + huge) with egui enabled
animateicons = { version = "0.1", features = ["egui"] }

# Lean build: only Lucide icons + tiny-skia rasterizer
# animateicons = { version = "0.1", default-features = false, features = ["lucide", "tiny-skia"] }
```

Each enabled backend is re-exported under `animateicons::{egui, iced, slint, gtk4, tiny_skia}`, while core types (`Icon`, `IconDef`, `CompiledIcon`, `Library`, `EvaluatedStroke`) are re-exported at the crate root:

```rust
use animateicons::{Icon, egui::{AnimatedIcon, Trigger}};

fn umbrella_toolbar(ui: &mut egui::Ui) {
    ui.add(
        AnimatedIcon::new(Icon::LuSettings)
            .size(24.0)
            .trigger(Trigger::Hover),
    );
}
```

You can also depend on the individual backend crates directly as shown below.

---

## 2. `animateicons-egui` (`egui 0.38`)

```toml
[dependencies]
animateicons-egui = "0.1"
egui = "0.31"
```

### Widget Usage (`AnimatedIcon` & `Trigger`)

`AnimatedIcon` implements `egui::Widget`, caches compiled geometry via `compiled_icon(icon)`, and only calls `ui.ctx().request_repaint()` while an animation is playing or looping.

```rust
use animateicons_egui::{AnimatedIcon, Icon, Trigger};

fn toolbar(ui: &mut egui::Ui, is_syncing: bool) {
    // Play once on hover (default Trigger::Hover)
    if ui
        .add(
            AnimatedIcon::new(Icon::LuSettings)
                .size(24.0)
                .color(egui::Color32::from_rgb(203, 213, 225))
                .hover_color(egui::Color32::LIGHT_BLUE)
                .duration_scale(1.0)
                .stroke_scale(1.0)
                .trigger(Trigger::Hover),
        )
        .clicked()
    {
        // open settings
    }

    // Play while a boolean condition is active; reset at rest when false
    ui.add(
        AnimatedIcon::new(Icon::LuRefreshCw)
            .size(24.0)
            .trigger(Trigger::Active(is_syncing)),
    );

    // Continuous loop
    ui.add(
        AnimatedIcon::new(Icon::LuBellRing)
            .size(28.0)
            .trigger(Trigger::Loop),
    );

    // Static resting pose (zero animation CPU)
    ui.add(
        AnimatedIcon::new(Icon::LuDownload)
            .size(20.0)
            .trigger(Trigger::Static),
    );
}
```

### Custom Painter Rect (`paint_compiled_icon`)

```rust
use animateicons_egui::{Icon, compiled_icon, paint_compiled_icon};

fn draw_in_rect(ui: &mut egui::Ui, rect: egui::Rect, active: bool, elapsed: f32) {
    if let Some(compiled) = compiled_icon(Icon::LuBellRing) {
        paint_compiled_icon(
            ui.painter(),
            rect,
            &compiled,
            active,
            elapsed,
            1.0,
            ui.visuals().text_color(),
            1.0,
        );
    }
}
```

---

## 3. `animateicons-iced` (`iced 0.14`)

```toml
[dependencies]
animateicons-iced = "0.1"
iced = { version = "0.13", features = ["canvas"] }
```

### Canvas Widget (`AnimatedIconProgram`)

`AnimatedIconProgram` implements `iced::widget::canvas::Program`. Pass a current `std::time::Instant` (`now`) from your application state (driven by an `iced::time::every` subscription while animating or looping).

```rust
use std::time::Instant;
use animateicons_iced::{AnimatedIconProgram, Icon};
use iced::{Color, Element};

#[derive(Debug, Clone)]
enum Message {
    BellClicked,
}

fn bell_button<'a>(now: Instant, is_looping: bool) -> Element<'a, Message> {
    AnimatedIconProgram::new(Icon::LuBellRing, now)
        .size(32.0)
        .color(Color::WHITE)
        .hover_color(Color::from_rgb(0.4, 0.7, 1.0))
        .looping(is_looping)
        .on_click(Message::BellClicked)
        .view()
}
```

Additional builders on `AnimatedIconProgram`:
- `.duration_scale(f32)` — scales animation speed (`0.5` = 2x faster, `2.0` = 2x slower).
- `.stroke_scale(f32)` — scales SVG `stroke-width`.

For custom `canvas::Frame` rendering, use `compiled_icon(icon)` and `draw_compiled_icon(&mut frame, &compiled, active, elapsed, duration_scale, color, stroke_scale)`.

---

## 4. `animateicons-slint` (`slint 1.19`)

```toml
[dependencies]
animateicons-slint = "0.1"
slint = "1.19"
```

> **License note**: `slint` is licensed under `GPL-3.0-only OR Slint-Royalty-free-2.0 OR Commercial`.

### Rendering a `slint::Image` (`render_slint_image`)

Compile the `IconDef` once at startup and render frames into `slint::Image` via `render_slint_image` only while active or looping:

```rust
use animateicons_slint::{Color, Icon, RenderOptions, render_slint_image};

fn make_slint_icon_frame(
    compiled: &animateicons_slint::CompiledIcon,
    active: bool,
    elapsed_secs: f32,
) -> slint::Image {
    render_slint_image(
        compiled,
        active,
        elapsed_secs,
        RenderOptions {
            size_px: 64,
            color: Color::WHITE,
            stroke_scale: 1.0,
            duration_scale: 1.0,
        },
    )
}

fn compile_download_icon() -> Result<animateicons_slint::CompiledIcon, animateicons_core::Error> {
    Ok(Icon::LuDownload.def().compile()?)
}
```

---

## 5. `animateicons-gtk4` (`gtk4 0.11`)

```toml
[dependencies]
animateicons-gtk4 = "0.1"
gtk4 = "0.9"
```

> **System & license note**: Requires GTK4 system development libraries (e.g., `libgtk-4-dev` on Debian/Ubuntu). `animateicons-gtk4` dynamically links GTK4 (`LGPL-2.1`).

### Ready-Made Widget (`animated_icon_widget`)

`animated_icon_widget` returns a `gtk4::DrawingArea` wired with `EventControllerMotion` (hover trigger) and a frame tick callback that only queues redraws while active or looping:

```rust
use std::cell::Cell;
use std::rc::Rc;
use animateicons_gtk4::{Icon, animated_icon_widget};

fn build_refresh_icon() -> gtk4::DrawingArea {
    let looping = Rc::new(Cell::new(false));
    // Toggle `looping.set(true)` at any time to switch to continuous looping.
    animated_icon_widget(Icon::LuRefreshCw, 32, (1.0, 1.0, 1.0, 1.0), looping)
}
```

### Custom Cairo Drawing (`draw_cairo`)

```rust
use animateicons_gtk4::{CompiledIcon, draw_cairo};
use gtk4::cairo;

fn paint_in_cairo(
    cr: &cairo::Context,
    width: i32,
    height: i32,
    compiled: &CompiledIcon,
    active: bool,
    elapsed: f32,
) {
    draw_cairo(
        cr,
        f64::from(width),
        f64::from(height),
        compiled,
        active,
        elapsed,
        (0.95, 0.96, 0.98, 1.0),
    );
}
```

---

## 6. `animateicons-tiny-skia` (Bevy, `softbuffer`, PNG Export)

```toml
[dependencies]
animateicons-tiny-skia = "0.1"
```

### Export Animated PNG Frames (`render_to_pixmap`)

```rust
use animateicons_tiny_skia::{Color, Icon, RenderOptions, render_to_pixmap};
use std::path::Path;

fn export_png_sequence(out_dir: &Path) -> Result<(), Box<dyn std::error::Error>> {
    let icon = Icon::LuBellRing;
    let compiled = icon.def().compile()?;
    std::fs::create_dir_all(out_dir)?;

    let frames = 12;
    let opts = RenderOptions {
        size_px: 128,
        color: Color::from_rgba8(255, 112, 67, 255),
        stroke_scale: 1.0,
        duration_scale: 1.0,
    };

    for i in 0..frames {
        let t = compiled.total_duration * (i as f32 / (frames - 1) as f32);
        if let Some(pixmap) = render_to_pixmap(&compiled, true, t, opts) {
            pixmap.save_png(out_dir.join(format!("{}-{i:02}.png", icon.id())))?;
        }
    }
    Ok(())
}
```

### Reuse a `Pixmap` Buffer for Bevy / `softbuffer` (`render_into_pixmap`)

Use `render_into_pixmap` to clear and redraw into an existing `Pixmap` with zero per-frame pixel buffer allocation. Note that `tiny_skia::Pixmap` stores premultiplied RGBA bytes (`pixmap.data()` or `pixmap.pixels()` with `.demultiply()` if straight RGBA is needed):

```rust
use animateicons_tiny_skia::{
    Color, CompiledIcon, Pixmap, RenderOptions, render_into_pixmap,
};

fn update_texture_buffer(
    pixmap: &mut Pixmap,
    compiled: &CompiledIcon,
    active: bool,
    elapsed: f32,
) {
    let opts = RenderOptions {
        size_px: pixmap.width(),
        color: Color::WHITE,
        stroke_scale: 1.0,
        duration_scale: 1.0,
    };
    render_into_pixmap(pixmap, compiled, active, elapsed, opts);

    // Copy `pixmap.data()` into a Bevy `Image` or `softbuffer` surface
    // (or demultiply each pixel via `px.demultiply()` if straight RGBA8 is required).
}
```

---

## 7. `animateicons-core` (Custom Vector Renderers)

```toml
[dependencies]
animateicons-core = "0.1"
# Or lean single-library build:
# animateicons-core = { version = "0.1", default-features = false, features = ["lucide"] }
```

### Compile Once & Evaluate Per Frame

```rust
use animateicons_core::{CompiledIcon, Error, EvaluatedStroke, Icon};

fn evaluate_custom_renderer(elapsed: f32) -> Result<(), Error> {
    // 1. Compile once and cache (e.g. OnceLock / app state)
    let compiled: CompiledIcon = Icon::LuBellRing.def().compile()?;

    // 2. Reuse a scratch buffer across frames
    let mut strokes: Vec<EvaluatedStroke> = Vec::new();
    compiled.evaluate_into(true, elapsed, 1.0, &mut strokes);

    // 3. Draw each EvaluatedStroke in viewBox coordinates (0.0..compiled.view_box)
    for item in &strokes {
        // - `item.path`: `kurbo::BezPath` (MoveTo, LineTo, QuadTo, CurveTo, ClosePath)
        // - `item.opacity`: `f32` in `0.0..=1.0`
        // - `item.stroke_width`: `f64` in `viewBox` units
        // - `item.filled`: fill path if true
        // - `item.stroked`: stroke path with round caps & round joins if true
        let _ = (
            &item.path,
            item.opacity,
            item.stroke_width,
            item.filled,
            item.stroked,
        );
    }

    Ok(())
}
```

### Searching Icons in Rust

```rust
use animateicons_core::Icon;

fn lookup_examples() {
    // Exact registry ID (or short name) lookup
    let bell = Icon::from_id("lu-bell-ring");
    assert_eq!(bell, Some(Icon::LuBellRing));

    // Case-insensitive substring search across all enabled icons
    let matches: Vec<Icon> = Icon::search("settings").collect();
    assert!(!matches.is_empty());
}
```
