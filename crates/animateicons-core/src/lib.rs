//! Framework-agnostic animated vector icon engine ported from AnimateIcons.
//!
//! Includes all 1,500 icons (999 Lucide + 501 Huge), gated by the `lucide` and
//! `huge` Cargo features (both enabled by default).
//!
//! Each icon is defined declaratively as an SVG scene tree ([`IconDef`]) with
//! per-node keyframe [`Track`]s. Calling [`IconDef::compile`] parses all SVG
//! paths once into [`kurbo::BezPath`] geometry so per-frame evaluation via
//! [`CompiledIcon::evaluate_into`] does zero SVG parsing.

#![deny(missing_docs)]

pub mod anim;
pub mod easing;
pub mod generated;
pub mod svg;

pub use anim::{EvaluatedPose, NodeAnimation, Origin, Track};
pub use easing::Easing;
pub use generated::{Icon, Library};
pub use svg::{CompiledIcon, EvaluatedStroke, IconDef, Node, ShapeKind};

/// Errors produced when compiling icon geometry.
#[derive(Debug, thiserror::Error)]
pub enum Error {
    /// An SVG `d` attribute could not be parsed by `kurbo`.
    #[error("invalid SVG path `{path}`: {reason}")]
    InvalidSvgPath {
        /// Original SVG path string.
        path: &'static str,
        /// Parser error message.
        reason: String,
    },
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn all_1500_icons_should_compile_and_evaluate() -> Result<(), Error> {
        assert_eq!(Icon::ALL.len(), 1500);

        let mut strokes = Vec::new();
        for &icon in Icon::ALL {
            let compiled = icon.def().compile()?;
            assert!(
                compiled.total_duration > 0.0,
                "icon {} should have positive duration",
                icon.id()
            );

            compiled.evaluate_into(false, 0.0, 1.0, &mut strokes);
            assert!(
                !strokes.is_empty(),
                "icon {} should emit strokes at rest",
                icon.id()
            );

            compiled.evaluate_into(true, compiled.total_duration * 0.5, 1.0, &mut strokes);
        }
        Ok(())
    }

    #[test]
    fn lookup_and_search_should_find_icons() {
        assert_eq!(Icon::from_id("lu-bell-ring"), Some(Icon::LuBellRing));
        assert_eq!(Icon::from_id("hu-bell-ring"), Some(Icon::HuBellRing));
        assert!(Icon::search("settings").count() >= 2);
    }
}
