# AnimateIcons for Rust Plugin

A shareable agent plugin bundling the **`animateicons-rs`** integration skill and the **`animateicons-mcp`** server for all 1,500 native animated Rust vector icons (999 Lucide + 501 Hugeicons) across `egui`, `Iced`, `Slint`, `GTK4`, and `tiny-skia`.

## 1. Install `animateicons-mcp`

Install from crates.io:

```bash
cargo install animateicons-mcp
```

Or install directly from a local checkout of `animateicons-rs`:

```bash
cargo install --path crates/animateicons-mcp
```

Verify the binary is on your `PATH`:

```bash
animateicons-mcp search bell
```

## 2. Connect the MCP Server

This plugin's [`mcp_config.json`](./mcp_config.json) configures the stdio MCP server:

```json
{
  "mcpServers": {
    "animateicons-rs": {
      "command": "animateicons-mcp",
      "args": ["mcp"]
    }
  }
}
```

### Antigravity

Install or import the `plugins/animateicons-rs` plugin bundle, or merge `mcp_config.json` into your Antigravity MCP configuration so `animateicons-mcp mcp` is launched automatically.

### Claude Code

Register the MCP server via the Claude Code CLI:

```bash
claude mcp add animateicons-rs -- animateicons-mcp mcp
```

Or add the `mcpServers` block from `mcp_config.json` to your project's `.mcp.json`.

### Cursor

Copy the `mcpServers` entry from `mcp_config.json` into `.cursor/mcp.json` (project-level) or `~/.cursor/mcp.json` (global).

### Claude Desktop

Merge the `mcpServers` entry from `mcp_config.json` into your `claude_desktop_config.json`:
- **macOS**: `~/Library/Application Support/Claude/claude_desktop_config.json`
- **Linux**: `~/.config/Claude/claude_desktop_config.json`
- **Windows**: `%APPDATA%\Claude\claude_desktop_config.json`

### Available MCP Tools

- `search_icons` — search the 1,500 Lucide & Huge icons by keyword and inspect exact `Icon::Lu*` / `Icon::Hu*` Rust enum variants.
- `get_icon_info` — view animation duration, `viewBox`, stroke width, and metadata for a specific icon.
- `get_snippet` — generate ready-to-use `Cargo.toml` and Rust code snippets for `egui`, `iced`, `slint`, `gtk4`, `tiny-skia`, or `core`.

## 3. Using the Bundled Skill

The plugin includes the [`animateicons-rs` skill](./skills/animateicons-rs/SKILL.md) and its [framework reference guide](./skills/animateicons-rs/references/frameworks.md).

When installed as a plugin (or copied into `.agents/skills/animateicons-rs/`), your coding agent automatically uses it to:
- Pick between the `animateicons` umbrella crate and individual backend crates (`animateicons-egui`, `animateicons-iced`, `animateicons-slint`, `animateicons-gtk4`, `animateicons-tiny-skia`, `animateicons-core`).
- Restrict icon libraries with `default-features = false, features = ["lucide"]` or `["huge"]`.
- Verify exact `Icon::Lu*` / `Icon::Hu*` variant names before writing code.
- Follow zero-idle-CPU and compile-once rendering best practices, plus upstream license notices (`LICENSE` and `THIRD_PARTY_NOTICES.md`).
