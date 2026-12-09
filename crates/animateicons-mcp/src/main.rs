//! CLI and stdio MCP server entry point for `animateicons-mcp`.

use std::io;
use std::path::PathBuf;
use std::process::ExitCode;

use animateicons_core::Library;
use animateicons_mcp::catalog::{icon_details, resolve_or_suggest, search_icons};
use animateicons_mcp::export::export_frames;
use animateicons_mcp::mcp::serve_stdio;
use animateicons_mcp::snippets::{generate_snippet, list_frameworks};
use animateicons_mcp::web_export::dump_web_catalog;

fn main() -> ExitCode {
    match run() {
        Ok(()) => ExitCode::SUCCESS,
        Err(err) => {
            eprintln!("error: {err}");
            ExitCode::FAILURE
        }
    }
}

fn run() -> Result<(), Box<dyn std::error::Error>> {
    let args: Vec<String> = std::env::args().skip(1).collect();
    let Some(first) = args.first().map(String::as_str) else {
        serve_stdio(io::stdin().lock(), io::stdout().lock())?;
        return Ok(());
    };

    match first {
        "mcp" | "--stdio" => {
            serve_stdio(io::stdin().lock(), io::stdout().lock())?;
        }
        "--help" | "-h" | "help" => {
            print_help();
        }
        "--version" | "-V" => {
            println!("animateicons-mcp {}", env!("CARGO_PKG_VERSION"));
        }
        "search" => cmd_search(&args[1..])?,
        "snippet" => cmd_snippet(&args[1..])?,
        "info" => cmd_info(&args[1..])?,
        "frameworks" => cmd_frameworks(&args[1..])?,
        "export" => cmd_export(&args[1..])?,
        "dump-web-catalog" => cmd_dump_web_catalog(&args[1..])?,
        other => {
            return Err(format!("unknown command `{other}` (run `--help` for usage)").into());
        }
    }

    Ok(())
}

fn print_help() {
    println!(
        "\
animateicons-mcp {} — Native Rust MCP server & CLI for AnimateIcons (1,500 icons)

USAGE:
    animateicons-mcp [mcp | --stdio]
    animateicons-mcp search <query> [--library lucide|huge] [--limit N] [--json]
    animateicons-mcp snippet <icon> [--framework egui] [--size 24] [--json]
    animateicons-mcp info <icon> [--json]
    animateicons-mcp frameworks [--json]
    animateicons-mcp export <icon> --out <dir> [--frames 12] [--size 128] [--color \"#ff7043\"]
    animateicons-mcp dump-web-catalog <output.json>
    animateicons-mcp --help | --version",
        env!("CARGO_PKG_VERSION")
    );
}

fn next_flag_value<'a>(
    args: &'a [String],
    idx: &mut usize,
    flag: &str,
) -> Result<&'a str, Box<dyn std::error::Error>> {
    *idx += 1;
    args.get(*idx)
        .map(String::as_str)
        .ok_or_else(|| format!("missing value after `{flag}`").into())
}

fn cmd_search(args: &[String]) -> Result<(), Box<dyn std::error::Error>> {
    let mut query: Option<String> = None;
    let mut library: Option<Library> = None;
    let mut limit: usize = 10;
    let mut as_json = false;

    let mut i = 0;
    while i < args.len() {
        match args[i].as_str() {
            "--library" => {
                let val = next_flag_value(args, &mut i, "--library")?;
                library = Some(match val.to_ascii_lowercase().as_str() {
                    "lucide" => Library::Lucide,
                    "huge" => Library::Huge,
                    other => {
                        return Err(format!(
                            "invalid library `{other}` (expected `lucide` or `huge`)"
                        )
                        .into());
                    }
                });
            }
            "--limit" => {
                let val = next_flag_value(args, &mut i, "--limit")?;
                limit = val.parse::<usize>()?;
            }
            "--json" => as_json = true,
            flag if flag.starts_with('-') => {
                return Err(format!("unknown option `{flag}` for `search`").into());
            }
            positional => {
                if query.is_some() {
                    return Err(format!("unexpected extra argument `{positional}`").into());
                }
                query = Some(positional.to_string());
            }
        }
        i += 1;
    }

    let query = query.ok_or("missing <query> for `search`")?;
    let results = search_icons(&query, library, limit);

    if as_json {
        println!("{}", serde_json::to_string_pretty(&results)?);
    } else if results.is_empty() {
        println!("No icons found matching `{query}`.");
    } else {
        for item in results {
            println!(
                "{:<28} {:<28} [{:<6}] {:.2}s",
                item.id, item.variant, item.library, item.duration_secs
            );
        }
    }

    Ok(())
}

fn cmd_snippet(args: &[String]) -> Result<(), Box<dyn std::error::Error>> {
    let mut icon_arg: Option<String> = None;
    let mut framework = String::from("egui");
    let mut size: f32 = 24.0;
    let mut as_json = false;

    let mut i = 0;
    while i < args.len() {
        match args[i].as_str() {
            "--framework" => {
                framework = next_flag_value(args, &mut i, "--framework")?.to_string();
            }
            "--size" => {
                let val = next_flag_value(args, &mut i, "--size")?;
                size = val.parse::<f32>()?;
            }
            "--json" => as_json = true,
            flag if flag.starts_with('-') => {
                return Err(format!("unknown option `{flag}` for `snippet`").into());
            }
            positional => {
                if icon_arg.is_some() {
                    return Err(format!("unexpected extra argument `{positional}`").into());
                }
                icon_arg = Some(positional.to_string());
            }
        }
        i += 1;
    }

    let icon_query = icon_arg.ok_or("missing <icon> for `snippet`")?;
    let icon = resolve_or_suggest(&icon_query)?;
    let bundle = generate_snippet(icon, &framework, size)?;

    if as_json {
        println!("{}", serde_json::to_string_pretty(&bundle)?);
    } else {
        println!("// {} ({})", bundle.icon_id, bundle.framework);
        println!("// Install: {}", bundle.cargo_add);
        println!("// Cargo.toml: {}", bundle.cargo_toml);
        println!();
        println!("{}", bundle.code);
        println!();
        println!("// Tip: {}", bundle.feature_flag_tip);
        println!("// License: {}", bundle.license_note);
    }

    Ok(())
}

fn cmd_info(args: &[String]) -> Result<(), Box<dyn std::error::Error>> {
    let mut icon_arg: Option<String> = None;
    let mut as_json = false;

    for arg in args {
        match arg.as_str() {
            "--json" => as_json = true,
            flag if flag.starts_with('-') => {
                return Err(format!("unknown option `{flag}` for `info`").into());
            }
            positional => {
                if icon_arg.is_some() {
                    return Err(format!("unexpected extra argument `{positional}`").into());
                }
                icon_arg = Some(positional.to_string());
            }
        }
    }

    let icon_query = icon_arg.ok_or("missing <icon> for `info`")?;
    let icon = resolve_or_suggest(&icon_query)?;
    let details = icon_details(icon);

    if as_json {
        println!("{}", serde_json::to_string_pretty(&details)?);
    } else {
        println!("ID:            {}", details.id);
        println!("Name:          {}", details.name);
        println!("Variant:       {}", details.variant);
        println!("Library:       {}", details.library);
        println!("License:       {}", details.license);
        println!("ViewBox:       {}x{}", details.view_box, details.view_box);
        println!("Stroke Width:  {}", details.stroke_width);
        println!("Duration:      {:.3}s", details.total_duration_secs);
        println!(
            "Nodes:         {} shapes, {} groups ({} animated)",
            details.shapes, details.groups, details.animated_nodes
        );
        println!(
            "Rendering:     fill={}, stroke={}, dash/pathLength={}",
            details.uses_fill, details.uses_stroke, details.uses_dash_or_path_length
        );
    }

    Ok(())
}

fn cmd_frameworks(args: &[String]) -> Result<(), Box<dyn std::error::Error>> {
    let mut as_json = false;
    for arg in args {
        match arg.as_str() {
            "--json" => as_json = true,
            other => return Err(format!("unknown option `{other}` for `frameworks`").into()),
        }
    }

    let list = list_frameworks();
    if as_json {
        println!("{}", serde_json::to_string_pretty(&list)?);
    } else {
        for fw in list {
            println!(
                "{:<22} ({:<9})  {} — {}",
                fw.crate_name, fw.framework_id, fw.target, fw.renderer
            );
        }
    }

    Ok(())
}

fn cmd_export(args: &[String]) -> Result<(), Box<dyn std::error::Error>> {
    let mut icon_arg: Option<String> = None;
    let mut out_dir: Option<PathBuf> = None;
    let mut frames: u32 = 12;
    let mut size_px: u32 = 128;
    let mut color: Option<String> = None;

    let mut i = 0;
    while i < args.len() {
        match args[i].as_str() {
            "--out" => {
                let val = next_flag_value(args, &mut i, "--out")?;
                out_dir = Some(PathBuf::from(val));
            }
            "--frames" => {
                let val = next_flag_value(args, &mut i, "--frames")?;
                frames = val.parse::<u32>()?;
            }
            "--size" => {
                let val = next_flag_value(args, &mut i, "--size")?;
                size_px = val.parse::<u32>()?;
            }
            "--color" => {
                let val = next_flag_value(args, &mut i, "--color")?;
                color = Some(val.to_string());
            }
            flag if flag.starts_with('-') => {
                return Err(format!("unknown option `{flag}` for `export`").into());
            }
            positional => {
                if icon_arg.is_some() {
                    return Err(format!("unexpected extra argument `{positional}`").into());
                }
                icon_arg = Some(positional.to_string());
            }
        }
        i += 1;
    }

    let icon_query = icon_arg.ok_or("missing <icon> for `export`")?;
    let out_dir = out_dir.ok_or("missing `--out <dir>` for `export`")?;
    let icon = resolve_or_suggest(&icon_query)?;

    let paths = export_frames(icon, &out_dir, frames, size_px, color.as_deref())?;
    println!("Exported {} frames to {}:", paths.len(), out_dir.display());
    for path in paths {
        println!("  {}", path.display());
    }

    Ok(())
}

fn cmd_dump_web_catalog(args: &[String]) -> Result<(), Box<dyn std::error::Error>> {
    let [output] = args else {
        return Err("usage: dump-web-catalog <output.json>".into());
    };
    let out_path = PathBuf::from(output);
    if let Some(parent) = out_path.parent()
        && !parent.as_os_str().is_empty()
    {
        std::fs::create_dir_all(parent)?;
    }

    let json = dump_web_catalog()?;
    std::fs::write(&out_path, &json)?;
    println!("Wrote {} bytes to {}", json.len(), out_path.display());
    Ok(())
}
