# AGENTS.md

Guidance for AI coding agents working in `animateicons-rs`.

## Project Overview

`animateicons-rs` is a Rust Cargo workspace porting all 1,500 animated SVG icons from [AnimateIcons](https://github.com/Avijit07x/animateicons) (999 Lucide + 501 Huge) to native Rust GUI frameworks.

### Workspace Layout

- `crates/animateicons` — Umbrella crate re-exporting `animateicons-core` and feature-gated GUI adapters (`egui`, `iced`, `slint`, `gtk4`, `tiny-skia`).
- `crates/animateicons-core` — Framework-agnostic SVG + keyframe animation engine (`kurbo`). No GUI dependencies.
  - `src/easing.rs` — CSS/Motion cubic-Bézier curves (`Linear`, `EaseIn`, `EaseOut`, `EaseInOut`, `CubicBezier`).
  - `src/anim.rs` — `Origin`, `Track`, `NodeAnimation`, `EvaluatedPose`, 2D affine transforms.
  - `src/svg.rs` — `ShapeKind`, `Node`, `IconDef`, `CompiledIcon`, `EvaluatedStroke`.
  - `src/generated/` — Auto-generated `lucide.rs`, `huge.rs`, `mod.rs` (**do not hand-edit**; regenerate via `tools/generate_icons.py`).
- `crates/animateicons-tiny-skia` — CPU vector rasterizer (`tiny-skia::Pixmap`).
- `crates/animateicons-egui` — `egui` widget (`AnimatedIcon`) + `examples/desktop_demo.rs`.
- `crates/animateicons-iced` — `iced` canvas widget (`AnimatedIconProgram`) + `examples/iced_demo.rs`.
- `crates/animateicons-slint` — `slint::Image` helper (via `animateicons-tiny-skia`) + `examples/slint_demo.rs`.
- `crates/animateicons-gtk4` — `gtk4::DrawingArea` + Cairo widget + `examples/gtk4_demo.rs`.
- `crates/animateicons-mcp` — Native Rust MCP stdio server (JSON-RPC 2.0) and CLI (`search`, `snippet`, `info`, `frameworks`, `export`, `dump-web-catalog`).
- `tools/generate_icons.py` — Code generator converting extracted AnimateIcons JSON into `crates/animateicons-core/src/generated/`.
- `tools/publish_crates.sh` — Packaging verification (`--check`) and topological publish script (`--publish`).

## Coding Standards & Invariants

1. **Workspace lints**: `Cargo.toml` enables `clippy::all`, `clippy::perf`, `clippy::unwrap_used`, and `clippy::expect_used` as warnings. All library crates enable `#![deny(missing_docs)]`. Never introduce `.unwrap()` or `.expect()` in library or test code (prefer `?` or pattern matching).
2. **Zero per-frame SVG parsing**: Always compile `IconDef` once into `CompiledIcon` (cached lazily per `Icon`) and call `CompiledIcon::evaluate_into(...)` per frame.
3. **Zero idle CPU**: GUI widgets should only request repaints while an animation is actively playing or explicitly set to `Loop`.
4. **Generated code**: Never manually edit files under `crates/animateicons-core/src/generated/`. Update `tools/generate_icons.py` and re-run it instead.
5. **License preservation**: Keep `LICENSE` and `THIRD_PARTY_NOTICES.md` intact whenever modifying or adding icon sets (AnimateIcons MIT, Lucide ISC, Feather MIT, Hugeicons MIT). Do not add non-free/proprietary icon sets.

## Verification Commands

Run these before finishing changes:

```bash
# Check all crates and all 5 framework demos
cargo check --all-targets

# Run all unit tests (including compilation/evaluation of all 1,500 icons) and doc-tests
cargo test

# Enforce clippy lints across all targets
cargo clippy --all-targets -- -D warnings
```

If adding a new GUI backend crate:
- Depend only on `animateicons-core` (or `animateicons-tiny-skia` for pixel-buffer frameworks).
- Support both `item.stroked` (with round line caps & joins) and `item.filled`, plus `item.opacity`.
- Provide an interactive example in `examples/<framework>_demo.rs` and document its dependency license in `THIRD_PARTY_NOTICES.md` and `README.md`.
