//! Native Rust Model Context Protocol (MCP) server and CLI toolkit for
//! [`animateicons_core`].
//!
//! Provides fuzzy bilingual icon search, icon scene-graph inspection,
//! framework-specific Rust code snippet generation, headless PNG frame export
//! via `animateicons-tiny-skia`, compact web catalog JSON export, and a
//! line-delimited JSON-RPC 2.0 stdio MCP server.

#![deny(missing_docs)]

pub mod catalog;
pub mod export;
pub mod mcp;
pub mod snippets;
pub mod web_export;

/// Errors returned by `animateicons-mcp` operations.
#[derive(Debug, thiserror::Error)]
pub enum McpError {
    /// Icon query could not be resolved to a known `Icon` variant.
    #[error("icon not found for query `{query}`{}", format_suggestions(.suggestions))]
    IconNotFound {
        /// Original user query.
        query: String,
        /// Top fuzzy-matched icon suggestions.
        suggestions: Vec<String>,
    },

    /// Requested framework identifier is not supported.
    #[error(
        "unsupported framework `{0}` (expected one of: egui, iced, slint, gtk4, tiny-skia, umbrella, core)"
    )]
    UnsupportedFramework(String),

    /// Hex color string could not be parsed.
    #[error("invalid hex color `{0}` (expected #RRGGBB or #RRGGBBAA)")]
    InvalidColor(String),

    /// Error compiling SVG geometry in `animateicons-core`.
    #[error("icon compilation error: {0}")]
    Core(#[from] animateicons_core::Error),

    /// Error rasterizing or encoding PNG frames.
    #[error("frame export failed: {0}")]
    Export(String),

    /// Filesystem or stdio I/O failure.
    #[error("I/O error: {0}")]
    Io(#[from] std::io::Error),

    /// JSON serialization or deserialization failure.
    #[error("JSON error: {0}")]
    Json(#[from] serde_json::Error),
}

fn format_suggestions(suggestions: &[String]) -> String {
    if suggestions.is_empty() {
        String::new()
    } else {
        format!("; did you mean: {}?", suggestions.join(", "))
    }
}
