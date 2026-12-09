# animateicons-mcp

Native Rust **Model Context Protocol (MCP)** server and CLI for [`animateicons-core`](https://crates.io/crates/animateicons-core) — search all **1,500 animated icons** (with EN/ES/CA synonym expansion), inspect geometry and animation metadata, generate verified framework code snippets, render PNG frame sequences via `tiny-skia`, and export the compact web catalog JSON.

## CLI Usage

```bash
# Start line-delimited JSON-RPC 2.0 MCP server on stdio
cargo run -p animateicons-mcp

# Fuzzy search (supports EN / ES / CA UI synonyms)
cargo run -p animateicons-mcp -- search "notificación" --limit 5

# Generate a ready-to-paste Rust snippet for egui, iced, slint, gtk4, tiny-skia, umbrella, or core
cargo run -p animateicons-mcp -- snippet lu-bell-ring --framework egui --size 28

# Inspect icon geometry, duration, and licensing
cargo run -p animateicons-mcp -- info Icon::LuSettings --json

# Export animated PNG frames
cargo run -p animateicons-mcp -- export lu-bell-ring --out /tmp/bell-frames --frames 12 --size 128 --color "#ff7043"

# Dump compact web catalog JSON (1,500 icons)
cargo run -p animateicons-mcp -- dump-web-catalog /tmp/icons.json
```

## MCP Capabilities

- **Tools**: `search_icons`, `get_snippet`, `get_icon_info`, `list_frameworks`, `export_frames`
- **Resources**: `animateicons://frameworks`, `animateicons://catalog/summary`, `animateicons://licenses`
- **Prompts**: `integrate-animated-icon`

## Attribution & Licensing

Rust crate licensed under MIT. Icon definitions are ported from [AnimateIcons](https://github.com/Avijit07x/animateicons) (MIT), based on Lucide (ISC), Feather (MIT), and Hugeicons Free (MIT).
