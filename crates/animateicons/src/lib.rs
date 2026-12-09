//! Umbrella crate for [`animateicons_core`] and its native Rust GUI adapters.
//!
//! Enable only the icon sets (`lucide`, `huge`) and GUI backends (`egui`, `iced`,
//! `slint`, `gtk4`, `tiny-skia`) you need via Cargo features:
//!
//! ```toml
//! animateicons = { version = "0.1.1", default-features = false, features = ["lucide", "egui"] }
//! ```

#![deny(missing_docs)]

pub use animateicons_core::*;

#[cfg(feature = "tiny-skia")]
pub use animateicons_tiny_skia as tiny_skia;

#[cfg(feature = "egui")]
pub use animateicons_egui as egui;

#[cfg(feature = "iced")]
pub use animateicons_iced as iced;

#[cfg(feature = "slint")]
pub use animateicons_slint as slint;

#[cfg(feature = "gtk4")]
pub use animateicons_gtk4 as gtk4;

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn umbrella_reexports_compile_and_evaluate() -> Result<(), Error> {
        let mut strokes = Vec::new();
        for &icon in Icon::ALL.iter().take(10) {
            let compiled = icon.def().compile()?;
            compiled.evaluate_into(true, compiled.total_duration * 0.5, 1.0, &mut strokes);
            assert!(!strokes.is_empty());
        }
        Ok(())
    }
}
