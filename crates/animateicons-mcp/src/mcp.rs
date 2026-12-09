//! Line-delimited JSON-RPC 2.0 stdio server implementing the Model Context Protocol (MCP).

use std::io::{self, BufRead, Write};
use std::path::Path;

use animateicons_core::{Icon, Library};
use serde::Deserialize;
use serde_json::{Value, json};

use crate::catalog::{icon_details, resolve_or_suggest, search_icons};
use crate::export::export_frames;
use crate::snippets::{generate_snippet, list_frameworks};

const SUPPORTED_PROTOCOL_VERSIONS: [&str; 3] = ["2024-11-05", "2025-03-26", "2025-06-18"];

#[derive(Deserialize)]
struct JsonRpcRequest {
    #[serde(default)]
    jsonrpc: Option<String>,
    #[serde(default)]
    id: Option<Value>,
    method: String,
    #[serde(default)]
    params: Option<Value>,
}

/// Runs the line-delimited JSON-RPC 2.0 MCP server over `reader` and `writer`.
///
/// Writes only valid JSON-RPC responses to `writer` (never diagnostic logs).
pub fn serve_stdio<R: BufRead, W: Write>(reader: R, mut writer: W) -> io::Result<()> {
    for line in reader.lines() {
        let line = line?;
        let trimmed = line.trim();
        if trimmed.is_empty() {
            continue;
        }

        let req: JsonRpcRequest = match serde_json::from_str(trimmed) {
            Ok(req) => req,
            Err(err) => {
                write_error(
                    &mut writer,
                    Value::Null,
                    -32700,
                    &format!("parse error: {err}"),
                )?;
                continue;
            }
        };

        if let Some(ref version) = req.jsonrpc
            && version != "2.0"
        {
            if let Some(id) = req.id {
                write_error(&mut writer, id, -32600, "invalid jsonrpc version")?;
            }
            continue;
        }

        // Notifications omit `id` (or pass null for notification methods) and expect no response.
        let Some(id) = req.id else {
            continue;
        };

        if req.method.starts_with("notifications/") {
            continue;
        }

        let params = req.params.unwrap_or_else(|| json!({}));
        let response = dispatch_request(id, &req.method, &params);
        serde_json::to_writer(&mut writer, &response)
            .map_err(|err| io::Error::new(io::ErrorKind::InvalidData, err))?;
        writer.write_all(b"\n")?;
        writer.flush()?;
    }

    Ok(())
}

fn write_error<W: Write>(writer: &mut W, id: Value, code: i64, message: &str) -> io::Result<()> {
    let payload = rpc_error(id, code, message);
    serde_json::to_writer(&mut *writer, &payload)
        .map_err(|err| io::Error::new(io::ErrorKind::InvalidData, err))?;
    writer.write_all(b"\n")?;
    writer.flush()
}

fn rpc_ok(id: Value, result: Value) -> Value {
    json!({
        "jsonrpc": "2.0",
        "id": id,
        "result": result,
    })
}

fn rpc_error(id: Value, code: i64, message: &str) -> Value {
    json!({
        "jsonrpc": "2.0",
        "id": id,
        "error": {
            "code": code,
            "message": message,
        },
    })
}

fn dispatch_request(id: Value, method: &str, params: &Value) -> Value {
    match method {
        "initialize" => rpc_ok(id, handle_initialize(params)),
        "ping" => rpc_ok(id, json!({})),
        "tools/list" => rpc_ok(id, handle_tools_list()),
        "tools/call" => match handle_tools_call(params) {
            Ok(result) => rpc_ok(id, result),
            Err((code, msg)) => rpc_error(id, code, &msg),
        },
        "resources/list" => rpc_ok(id, handle_resources_list()),
        "resources/read" => match handle_resources_read(params) {
            Ok(result) => rpc_ok(id, result),
            Err((code, msg)) => rpc_error(id, code, &msg),
        },
        "prompts/list" => rpc_ok(id, handle_prompts_list()),
        "prompts/get" => match handle_prompts_get(params) {
            Ok(result) => rpc_ok(id, result),
            Err((code, msg)) => rpc_error(id, code, &msg),
        },
        _ => rpc_error(id, -32601, &format!("method not found: {method}")),
    }
}

fn handle_initialize(params: &Value) -> Value {
    let client_version = params
        .get("protocolVersion")
        .and_then(Value::as_str)
        .unwrap_or("2024-11-05");

    let negotiated = if SUPPORTED_PROTOCOL_VERSIONS.contains(&client_version) {
        client_version
    } else {
        "2024-11-05"
    };

    json!({
        "protocolVersion": negotiated,
        "capabilities": {
            "tools": { "listChanged": false },
            "resources": { "subscribe": false, "listChanged": false },
            "prompts": { "listChanged": false }
        },
        "serverInfo": {
            "name": "animateicons-mcp",
            "version": env!("CARGO_PKG_VERSION")
        }
    })
}

fn handle_tools_list() -> Value {
    json!({
        "tools": [
            {
                "name": "search_icons",
                "description": "Search the 1,500 AnimateIcons (Lucide + Huge) using fuzzy matching and EN/ES/CA UI synonyms.",
                "inputSchema": {
                    "type": "object",
                    "properties": {
                        "query": {
                            "type": "string",
                            "description": "Search query (icon name, ID, or EN/ES/CA keyword like 'notificacion', 'ajustes', 'bell')."
                        },
                        "library": {
                            "type": "string",
                            "enum": ["lucide", "huge"],
                            "description": "Optional library filter."
                        },
                        "limit": {
                            "type": "integer",
                            "minimum": 1,
                            "maximum": 100,
                            "default": 10,
                            "description": "Maximum number of results to return."
                        }
                    },
                    "required": ["query"]
                }
            },
            {
                "name": "get_snippet",
                "description": "Generate ready-to-paste Rust integration code, Cargo setup, and feature-flag tips for an animated icon.",
                "inputSchema": {
                    "type": "object",
                    "properties": {
                        "icon": {
                            "type": "string",
                            "description": "Icon ID ('lu-bell-ring'), short name ('bell-ring'), or Rust variant ('Icon::LuBellRing')."
                        },
                        "framework": {
                            "type": "string",
                            "enum": ["egui", "iced", "slint", "gtk4", "tiny-skia", "umbrella", "core"],
                            "description": "Target Rust framework or crate."
                        },
                        "size": {
                            "type": "number",
                            "default": 24.0,
                            "description": "Icon size in logical or physical pixels."
                        }
                    },
                    "required": ["icon", "framework"]
                }
            },
            {
                "name": "get_icon_info",
                "description": "Inspect geometry node counts, animation duration, stroke/fill usage, and upstream license for an icon.",
                "inputSchema": {
                    "type": "object",
                    "properties": {
                        "icon": {
                            "type": "string",
                            "description": "Icon ID, short name, or Rust variant."
                        }
                    },
                    "required": ["icon"]
                }
            },
            {
                "name": "list_frameworks",
                "description": "List all crates in the animateicons-rs workspace with renderers, targets, and license notes.",
                "inputSchema": {
                    "type": "object",
                    "properties": {}
                }
            },
            {
                "name": "export_frames",
                "description": "Render an animated icon into sequential PNG files using tiny-skia.",
                "inputSchema": {
                    "type": "object",
                    "properties": {
                        "icon": {
                            "type": "string",
                            "description": "Icon ID, short name, or Rust variant."
                        },
                        "out_dir": {
                            "type": "string",
                            "description": "Directory path where PNG frames will be written."
                        },
                        "frames": {
                            "type": "integer",
                            "minimum": 1,
                            "maximum": 120,
                            "default": 12,
                            "description": "Number of frames to export (clamped to 1..=120)."
                        },
                        "size_px": {
                            "type": "integer",
                            "minimum": 16,
                            "maximum": 1024,
                            "default": 128,
                            "description": "Square output size in pixels (clamped to 16..=1024)."
                        },
                        "color": {
                            "type": "string",
                            "default": "#FF7043",
                            "description": "Foreground hex color (#RRGGBB or #RRGGBBAA)."
                        }
                    },
                    "required": ["icon", "out_dir"]
                }
            }
        ]
    })
}

fn tool_text(text: String, is_error: bool) -> Value {
    json!({
        "content": [{
            "type": "text",
            "text": text,
        }],
        "isError": is_error,
    })
}

fn parse_library_arg(val: Option<&Value>) -> Result<Option<Library>, (i64, String)> {
    let Some(raw) = val.and_then(Value::as_str) else {
        return Ok(None);
    };
    match raw.trim().to_ascii_lowercase().as_str() {
        "lucide" => Ok(Some(Library::Lucide)),
        "huge" => Ok(Some(Library::Huge)),
        other => Err((-32602, format!("invalid library `{other}`; expected 'lucide' or 'huge'"))),
    }
}

fn handle_tools_call(params: &Value) -> Result<Value, (i64, String)> {
    let name = params
        .get("name")
        .and_then(Value::as_str)
        .ok_or_else(|| (-32602, "missing string `name` in tools/call".to_string()))?;
    let args = params
        .get("arguments")
        .cloned()
        .unwrap_or_else(|| json!({}));

    match name {
        "search_icons" => {
            let query = args
                .get("query")
                .and_then(Value::as_str)
                .ok_or_else(|| (-32602, "missing string argument `query`".to_string()))?;
            let library = parse_library_arg(args.get("library"))?;
            let limit = args
                .get("limit")
                .and_then(Value::as_u64)
                .map_or(10, |n| n.clamp(1, 100) as usize);

            let results = search_icons(query, library, limit);
            let json_text = serde_json::to_string_pretty(&results)
                .map_err(|err| (-32603, err.to_string()))?;
            Ok(tool_text(json_text, false))
        }
        "get_snippet" => {
            let icon_query = args
                .get("icon")
                .and_then(Value::as_str)
                .ok_or_else(|| (-32602, "missing string argument `icon`".to_string()))?;
            let framework = args
                .get("framework")
                .and_then(Value::as_str)
                .ok_or_else(|| (-32602, "missing string argument `framework`".to_string()))?;
            let size = args
                .get("size")
                .and_then(Value::as_f64)
                .map_or(24.0, |v| v as f32);

            let icon = match resolve_or_suggest(icon_query) {
                Ok(ic) => ic,
                Err(err) => return Ok(tool_text(err.to_string(), true)),
            };

            match generate_snippet(icon, framework, size) {
                Ok(bundle) => {
                    let json_text = serde_json::to_string_pretty(&bundle)
                        .map_err(|err| (-32603, err.to_string()))?;
                    Ok(tool_text(json_text, false))
                }
                Err(err) => Ok(tool_text(err.to_string(), true)),
            }
        }
        "get_icon_info" => {
            let icon_query = args
                .get("icon")
                .and_then(Value::as_str)
                .ok_or_else(|| (-32602, "missing string argument `icon`".to_string()))?;

            let icon = match resolve_or_suggest(icon_query) {
                Ok(ic) => ic,
                Err(err) => return Ok(tool_text(err.to_string(), true)),
            };

            let details = icon_details(icon);
            let json_text = serde_json::to_string_pretty(&details)
                .map_err(|err| (-32603, err.to_string()))?;
            Ok(tool_text(json_text, false))
        }
        "list_frameworks" => {
            let frameworks = list_frameworks();
            let json_text = serde_json::to_string_pretty(&frameworks)
                .map_err(|err| (-32603, err.to_string()))?;
            Ok(tool_text(json_text, false))
        }
        "export_frames" => {
            let icon_query = args
                .get("icon")
                .and_then(Value::as_str)
                .ok_or_else(|| (-32602, "missing string argument `icon`".to_string()))?;
            let out_dir = args
                .get("out_dir")
                .and_then(Value::as_str)
                .ok_or_else(|| (-32602, "missing string argument `out_dir`".to_string()))?;
            let frames = args
                .get("frames")
                .and_then(Value::as_u64)
                .map_or(12, |n| n as u32);
            let size_px = args
                .get("size_px")
                .and_then(Value::as_u64)
                .map_or(128, |n| n as u32);
            let color = args.get("color").and_then(Value::as_str);

            let icon = match resolve_or_suggest(icon_query) {
                Ok(ic) => ic,
                Err(err) => return Ok(tool_text(err.to_string(), true)),
            };

            match export_frames(icon, Path::new(out_dir), frames, size_px, color) {
                Ok(paths) => {
                    let payload = json!({
                        "icon_id": icon.id(),
                        "frames": paths.len(),
                        "files": paths,
                    });
                    let json_text = serde_json::to_string_pretty(&payload)
                        .map_err(|err| (-32603, err.to_string()))?;
                    Ok(tool_text(json_text, false))
                }
                Err(err) => Ok(tool_text(err.to_string(), true)),
            }
        }
        other => Err((-32602, format!("unknown tool: {other}"))),
    }
}

fn handle_resources_list() -> Value {
    json!({
        "resources": [
            {
                "uri": "animateicons://frameworks",
                "name": "AnimateIcons Workspace Frameworks",
                "description": "Metadata for all crates and GUI backends in animateicons-rs.",
                "mimeType": "application/json"
            },
            {
                "uri": "animateicons://catalog/summary",
                "name": "AnimateIcons Catalog Summary",
                "description": "Counts of Lucide, Huge, and total animated icons in the compiled catalog.",
                "mimeType": "application/json"
            },
            {
                "uri": "animateicons://licenses",
                "name": "AnimateIcons Licensing Summary",
                "description": "Upstream icon attribution and optional GUI framework license notes.",
                "mimeType": "text/markdown"
            }
        ]
    })
}

fn handle_resources_read(params: &Value) -> Result<Value, (i64, String)> {
    let uri = params
        .get("uri")
        .and_then(Value::as_str)
        .ok_or_else(|| (-32602, "missing string `uri` in resources/read".to_string()))?;

    match uri {
        "animateicons://frameworks" => {
            let text = serde_json::to_string_pretty(&list_frameworks())
                .map_err(|err| (-32603, err.to_string()))?;
            Ok(json!({
                "contents": [{
                    "uri": uri,
                    "mimeType": "application/json",
                    "text": text
                }]
            }))
        }
        "animateicons://catalog/summary" => {
            let total = Icon::ALL.len();
            let lucide = Icon::ALL
                .iter()
                .filter(|ic| ic.library() == Library::Lucide)
                .count();
            let huge = Icon::ALL
                .iter()
                .filter(|ic| ic.library() == Library::Huge)
                .count();
            let summary = json!({
                "total_icons": total,
                "lucide_icons": lucide,
                "huge_icons": huge,
                "default_features": ["lucide", "huge"]
            });
            let text =
                serde_json::to_string_pretty(&summary).map_err(|err| (-32603, err.to_string()))?;
            Ok(json!({
                "contents": [{
                    "uri": uri,
                    "mimeType": "application/json",
                    "text": text
                }]
            }))
        }
        "animateicons://licenses" => {
            let text = "\
# AnimateIcons Licensing & Attribution\n\n\
- **Rust workspace crates**: MIT License.\n\
- **AnimateIcons**: MIT License (Copyright (c) 2025 Avijit Dey).\n\
- **Lucide**: ISC License (Copyright (c) 2026 Lucide Icons and Contributors); some icons derived from Feather (MIT, Cole Bemis).\n\
- **Hugeicons Free**: MIT License (Copyright (c) 2025 Hugeicons).\n\
- **GUI Adapter Notes**:\n\
  - `animateicons-core`, `animateicons-tiny-skia`, `animateicons-egui`, `animateicons-iced`: permissive (`MIT` / `Apache-2.0` / `BSD-3-Clause`).\n\
  - `animateicons-gtk4`: `MIT` bindings dynamically linking GTK4 (`LGPL-2.1`).\n\
  - `animateicons-slint`: `MIT` helper wrapping `slint` (`GPL-3.0-only` OR `Slint-Royalty-free-2.0` OR Commercial).\n";
            Ok(json!({
                "contents": [{
                    "uri": uri,
                    "mimeType": "text/markdown",
                    "text": text
                }]
            }))
        }
        _ => Err((-32602, format!("unknown resource URI: {uri}"))),
    }
}

fn handle_prompts_list() -> Value {
    json!({
        "prompts": [
            {
                "name": "integrate-animated-icon",
                "description": "Guided workflow to pick and integrate an animated icon into a Rust GUI framework.",
                "arguments": [
                    {
                        "name": "framework",
                        "description": "Target framework (egui, iced, slint, gtk4, tiny-skia, umbrella, core).",
                        "required": true
                    },
                    {
                        "name": "query",
                        "description": "Optional icon search keyword (EN/ES/CA).",
                        "required": false
                    }
                ]
            }
        ]
    })
}

fn handle_prompts_get(params: &Value) -> Result<Value, (i64, String)> {
    let name = params
        .get("name")
        .and_then(Value::as_str)
        .ok_or_else(|| (-32602, "missing string `name` in prompts/get".to_string()))?;

    if name != "integrate-animated-icon" {
        return Err((-32602, format!("unknown prompt: {name}")));
    }

    let args = params
        .get("arguments")
        .cloned()
        .unwrap_or_else(|| json!({}));
    let framework = args
        .get("framework")
        .and_then(Value::as_str)
        .ok_or_else(|| (-32602, "missing required prompt argument `framework`".to_string()))?;
    let query = args.get("query").and_then(Value::as_str);

    let sample_icon = query
        .and_then(|q| search_icons(q, None, 1).into_iter().next())
        .and_then(|summary| crate::catalog::resolve_icon(summary.id))
        .unwrap_or(Icon::LuBellRing);

    let snippet = generate_snippet(sample_icon, framework, 24.0)
        .map_err(|err| (-32602, err.to_string()))?;

    let matches_section = if let Some(q) = query {
        let candidates = search_icons(q, None, 5);
        let list = candidates
            .iter()
            .map(|c| format!("- `{}` (`{}`)", c.id, c.variant))
            .collect::<Vec<_>>()
            .join("\n");
        format!("\nTop icon matches for `{q}`:\n{list}\n")
    } else {
        String::new()
    };

    let prompt_text = format!(
        "Integrate an AnimateIcons animated vector icon into `{fw}`.\n\
         {matches_section}\n\
         Install command:\n```bash\n{cargo_add}\n```\n\n\
         Recommended code pattern (`{variant}`):\n```rust\n{code}\n```\n\n\
         Feature flag tip: {tip}\n\
         License note: {lic}",
        fw = snippet.framework,
        cargo_add = snippet.cargo_add,
        variant = snippet.variant,
        code = snippet.code,
        tip = snippet.feature_flag_tip,
        lic = snippet.license_note,
    );

    Ok(json!({
        "description": "Step-by-step instructions to integrate an AnimateIcons icon into a Rust GUI crate.",
        "messages": [
            {
                "role": "user",
                "content": {
                    "type": "text",
                    "text": prompt_text
                }
            }
        ]
    }))
}
