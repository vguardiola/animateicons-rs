//! Framework snippet generation and workspace crate catalog.

use animateicons_core::{Icon, Library};
use serde::Serialize;

use crate::McpError;

/// Generated Rust code snippet and dependency configuration for integrating an icon.
#[derive(Debug, Clone, Serialize)]
pub struct SnippetBundle {
    /// Canonical framework identifier.
    pub framework: &'static str,
    /// AnimateIcons registry identifier (e.g. `"lu-bell-ring"`).
    pub icon_id: &'static str,
    /// Rust enum variant expression (e.g. `"Icon::LuBellRing"`).
    pub variant: String,
    /// `cargo add` command to install the crate.
    pub cargo_add: String,
    /// Recommended `Cargo.toml` dependency snippet.
    pub cargo_toml: String,
    /// Ready-to-paste Rust source code snippet.
    pub code: String,
    /// Binary-size optimization tip using `lucide` / `huge` feature flags.
    pub feature_flag_tip: String,
    /// Upstream icon and GUI backend license summary.
    pub license_note: &'static str,
}

/// Metadata describing one crate in the `animateicons-rs` workspace.
#[derive(Debug, Clone, Serialize)]
pub struct FrameworkInfo {
    /// Cargo crate name.
    pub crate_name: &'static str,
    /// Short identifier used in `get_snippet` / CLI `--framework`.
    pub framework_id: &'static str,
    /// Target framework or runtime.
    pub target: &'static str,
    /// Rendering backend used.
    pub renderer: &'static str,
    /// Crate + primary dependency license summary.
    pub license: &'static str,
    /// Cargo command to run the interactive demo (if applicable).
    pub example_command: Option<&'static str>,
    /// Concise summary of the crate's role.
    pub description: &'static str,
}

/// Generates a verified Rust integration snippet for `icon` and `framework`.
pub fn generate_snippet(
    icon: Icon,
    framework: &str,
    size: f32,
) -> Result<SnippetBundle, McpError> {
    let size = if size.is_finite() && size > 0.0 {
        size.clamp(4.0, 1024.0)
    } else {
        24.0
    };
    let size_px = size.round() as u32;
    let variant = format!("Icon::{icon:?}");
    let lib_feature = match icon.library() {
        Library::Lucide => "lucide",
        Library::Huge => "huge",
    };
    let other_feature = match icon.library() {
        Library::Lucide => "huge",
        Library::Huge => "lucide",
    };

    let pkg_ver = env!("CARGO_PKG_VERSION");
    let norm = framework.trim().to_ascii_lowercase();
    let (canonical, cargo_add, cargo_toml, code, license_note) = match norm.as_str() {
        "egui" | "animateicons-egui" => (
            "egui",
            "cargo add animateicons-egui".to_string(),
            format!("animateicons-egui = \"{pkg_ver}\""),
            format!(
                "use animateicons_egui::{{AnimatedIcon, Icon, Trigger}};\n\n\
                 fn render_icon(ui: &mut egui::Ui) {{\n    \
                     if ui\n        \
                         .add(\n            \
                             AnimatedIcon::new({variant})\n                \
                                 .size({size:.1})\n                \
                                 .hover_color(egui::Color32::LIGHT_BLUE)\n                \
                                 .trigger(Trigger::Hover),\n        \
                         )\n        \
                         .clicked()\n    \
                     {{\n        \
                         // handle click\n    \
                     }}\n\
                 }}"
            ),
            "MIT (animateicons-egui) + MIT/Apache-2.0 (egui); icons under AnimateIcons MIT / Lucide ISC / Hugeicons MIT.",
        ),
        "iced" | "animateicons-iced" => (
            "iced",
            "cargo add animateicons-iced".to_string(),
            format!("animateicons-iced = \"{pkg_ver}\""),
            format!(
                "use std::time::Instant;\n\
                 use animateicons_iced::{{AnimatedIconProgram, Icon}};\n\n\
                 fn view_icon<Message: Clone + 'static>(\n    \
                     now: Instant,\n    \
                     on_click: Message,\n\
                 ) -> iced::Element<'static, Message> {{\n    \
                     AnimatedIconProgram::new({variant}, now)\n        \
                         .size({size:.1})\n        \
                         .color(iced::Color::WHITE)\n        \
                         .on_click(on_click)\n        \
                         .view()\n\
                 }}"
            ),
            "MIT (animateicons-iced) + MIT (iced); icons under AnimateIcons MIT / Lucide ISC / Hugeicons MIT.",
        ),
        "slint" | "animateicons-slint" => (
            "slint",
            "cargo add animateicons-slint".to_string(),
            format!("animateicons-slint = \"{pkg_ver}\""),
            format!(
                "use animateicons_slint::{{Color, Icon, RenderOptions, render_slint_image}};\n\n\
                 fn render_frame(elapsed_secs: f32) -> Result<slint::Image, animateicons_core::Error> {{\n    \
                     let compiled = {variant}.def().compile()?;\n    \
                     Ok(render_slint_image(\n        \
                         &compiled,\n        \
                         true,\n        \
                         elapsed_secs,\n        \
                         RenderOptions {{\n            \
                             size_px: {size_px},\n            \
                             color: Color::WHITE,\n            \
                             ..Default::default()\n        \
                         }},\n    \
                     ))\n\
                 }}"
            ),
            "MIT (animateicons-slint); slint is GPL-3.0-only OR Slint-Royalty-free-2.0 OR Commercial.",
        ),
        "gtk4" | "gtk" | "animateicons-gtk4" => (
            "gtk4",
            "cargo add animateicons-gtk4".to_string(),
            format!("animateicons-gtk4 = \"{pkg_ver}\""),
            format!(
                "use std::{{cell::Cell, rc::Rc}};\n\
                 use animateicons_gtk4::{{Icon, animated_icon_widget}};\n\n\
                 fn build_icon() -> gtk4::DrawingArea {{\n    \
                     let looping = Rc::new(Cell::new(false));\n    \
                     animated_icon_widget({variant}, {size_px}, (1.0, 1.0, 1.0, 1.0), looping)\n\
                 }}"
            ),
            "MIT (animateicons-gtk4, gtk4-rs bindings); system GTK4 C library is LGPL-2.1.",
        ),
        "tiny-skia" | "tiny_skia" | "skia" | "bevy" | "animateicons-tiny-skia" => {
            let bevy_note = if norm == "bevy" {
                "// Feed `pixmap.data()` (premultiplied RGBA8) into `bevy::render::texture::Image`.\n"
            } else {
                ""
            };
            (
                "tiny-skia",
                "cargo add animateicons-tiny-skia".to_string(),
                format!("animateicons-tiny-skia = \"{pkg_ver}\""),
                format!(
                    "{bevy_note}\
                     use animateicons_tiny_skia::{{Color, Icon, RenderOptions, render_to_pixmap}};\n\n\
                     fn rasterize_frame(elapsed_secs: f32) -> Result<(), Box<dyn std::error::Error>> {{\n    \
                         let compiled = {variant}.def().compile()?;\n    \
                         if let Some(pixmap) = render_to_pixmap(\n        \
                             &compiled,\n        \
                             true,\n        \
                             elapsed_secs,\n        \
                             RenderOptions {{\n            \
                                 size_px: {size_px},\n            \
                                 color: Color::WHITE,\n            \
                                 ..Default::default()\n        \
                             }},\n    \
                         ) {{\n        \
                             pixmap.save_png(\"{id}.png\")?;\n    \
                         }}\n    \
                         Ok(())\n\
                     }}",
                    id = icon.id(),
                ),
                "MIT (animateicons-tiny-skia) + BSD-3-Clause (tiny-skia); icons under AnimateIcons MIT / Lucide ISC / Hugeicons MIT.",
            )
        }
        "umbrella" | "animateicons" => (
            "umbrella",
            format!("cargo add animateicons --no-default-features --features {lib_feature},egui"),
            format!(
                "animateicons = {{ version = \"{pkg_ver}\", default-features = false, features = [\"{lib_feature}\", \"egui\"] }}"
            ),
            format!(
                "use animateicons::{{Icon, egui::{{AnimatedIcon, Trigger}}}};\n\n\
                 fn render_icon(ui: &mut egui::Ui) {{\n    \
                     ui.add(\n        \
                         AnimatedIcon::new({variant})\n            \
                             .size({size:.1})\n            \
                             .trigger(Trigger::Hover),\n    \
                     );\n\
                 }}"
            ),
            "MIT (animateicons umbrella); optional GUI adapter licenses apply per enabled feature.",
        ),
        "core" | "animateicons-core" => (
            "core",
            format!("cargo add animateicons-core --no-default-features --features {lib_feature}"),
            format!(
                "animateicons-core = {{ version = \"{pkg_ver}\", default-features = false, features = [\"{lib_feature}\"] }}"
            ),
            format!(
                "use animateicons_core::{{EvaluatedStroke, Icon}};\n\n\
                 fn evaluate_icon(elapsed_secs: f32) -> Result<Vec<EvaluatedStroke>, animateicons_core::Error> {{\n    \
                     let compiled = {variant}.def().compile()?;\n    \
                     let mut strokes = Vec::new();\n    \
                     compiled.evaluate_into(true, elapsed_secs, 1.0, &mut strokes);\n    \
                     Ok(strokes)\n\
                 }}"
            ),
            "MIT (animateicons-core) + MIT/Apache-2.0 (kurbo, thiserror); icons under AnimateIcons MIT / Lucide ISC / Hugeicons MIT.",
        ),
        _ => return Err(McpError::UnsupportedFramework(framework.to_string())),
    };

    let feature_flag_tip = format!(
        "`{id}` belongs to the `{lib_feature}` catalog. Use `default-features = false, features = [\"{lib_feature}\"]` on `animateicons-core` or `animateicons` to exclude the `{other_feature}` icons and reduce binary size.",
        id = icon.id(),
    );

    Ok(SnippetBundle {
        framework: canonical,
        icon_id: icon.id(),
        variant,
        cargo_add,
        cargo_toml,
        code,
        feature_flag_tip,
        license_note,
    })
}

/// Lists all crates in the `animateicons-rs` workspace with targets, renderers, and licenses.
#[must_use]
pub fn list_frameworks() -> Vec<FrameworkInfo> {
    vec![
        FrameworkInfo {
            crate_name: "animateicons",
            framework_id: "umbrella",
            target: "All supported backends via Cargo features",
            renderer: "Re-exports animateicons-core + optional GUI adapters",
            license: "MIT (per-feature GUI licenses apply)",
            example_command: None,
            description: "Umbrella crate combining animateicons-core with opt-in egui, iced, slint, gtk4, and tiny-skia modules.",
        },
        FrameworkInfo {
            crate_name: "animateicons-core",
            framework_id: "core",
            target: "Pure Rust (no GUI dependency)",
            renderer: "kurbo::BezPath + keyframe animation evaluator",
            license: "MIT (kurbo/thiserror: MIT OR Apache-2.0)",
            example_command: None,
            description: "Framework-agnostic SVG geometry compiler and zero-parse per-frame pose evaluator for all 1,500 icons.",
        },
        FrameworkInfo {
            crate_name: "animateicons-egui",
            framework_id: "egui",
            target: "egui 0.38",
            renderer: "egui::Painter + AnimatedIcon widget",
            license: "MIT (egui: MIT OR Apache-2.0)",
            example_command: Some("cargo run -p animateicons-egui --example desktop_demo"),
            description: "Interactive egui widget with hover, loop, active, and static triggers plus zero-idle-CPU repaint scheduling.",
        },
        FrameworkInfo {
            crate_name: "animateicons-iced",
            framework_id: "iced",
            target: "iced 0.14",
            renderer: "iced::widget::canvas::Program",
            license: "MIT (iced: MIT)",
            example_command: Some("cargo run -p animateicons-iced --example iced_demo"),
            description: "Native Iced Canvas widget supporting hover playback, looping, click messages, and cached BezPath geometry.",
        },
        FrameworkInfo {
            crate_name: "animateicons-slint",
            framework_id: "slint",
            target: "slint 1.19",
            renderer: "slint::Image via animateicons-tiny-skia",
            license: "MIT (slint: GPL-3.0-only OR Slint-Royalty-free-2.0 OR Commercial)",
            example_command: Some("cargo run -p animateicons-slint --example slint_demo"),
            description: "Renders animated icon frames into straight-RGBA slint::Image buffers for declarative Slint UIs.",
        },
        FrameworkInfo {
            crate_name: "animateicons-gtk4",
            framework_id: "gtk4",
            target: "gtk4 0.11",
            renderer: "gtk4::DrawingArea + native Cairo",
            license: "MIT (gtk4-rs: MIT; system GTK4: LGPL-2.1)",
            example_command: Some("cargo run -p animateicons-gtk4 --example gtk4_demo"),
            description: "Native GTK4 DrawingArea widget driven by the GTK frame clock and Cairo vector strokes/fills.",
        },
        FrameworkInfo {
            crate_name: "animateicons-tiny-skia",
            framework_id: "tiny-skia",
            target: "CPU RGBA / PNG / Bevy / softbuffer",
            renderer: "tiny-skia::Pixmap",
            license: "MIT (tiny-skia: BSD-3-Clause)",
            example_command: Some("cargo run -p animateicons-tiny-skia --example export_frames"),
            description: "Anti-aliased CPU vector rasterizer producing RGBA pixmaps and PNG files for textures or sprite sheets.",
        },
        FrameworkInfo {
            crate_name: "animateicons-mcp",
            framework_id: "mcp",
            target: "CLI + MCP stdio (JSON-RPC 2.0)",
            renderer: "animateicons-tiny-skia (for export)",
            license: "MIT (serde/serde_json: MIT OR Apache-2.0)",
            example_command: Some("cargo run -p animateicons-mcp -- --help"),
            description: "Native Rust Model Context Protocol server and CLI for icon search, snippets, inspection, PNG export, and web catalog dump.",
        },
    ]
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn snippets_generate_for_all_supported_frameworks() -> Result<(), McpError> {
        for fw in [
            "egui",
            "iced",
            "slint",
            "gtk4",
            "tiny-skia",
            "skia",
            "bevy",
            "umbrella",
            "core",
        ] {
            let bundle = generate_snippet(Icon::LuBellRing, fw, 32.0)?;
            assert!(!bundle.code.is_empty());
            assert!(bundle.code.contains("Icon::LuBellRing"));
            assert!(bundle.feature_flag_tip.contains("lucide"));
        }
        assert!(generate_snippet(Icon::LuBellRing, "unknown-fw", 24.0).is_err());
        Ok(())
    }

    #[test]
    fn list_frameworks_includes_all_eight_workspace_crates() {
        let list = list_frameworks();
        assert_eq!(list.len(), 8);
    }
}
