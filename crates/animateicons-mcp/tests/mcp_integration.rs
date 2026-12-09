//! End-to-end integration tests for `animateicons-mcp` JSON-RPC 2.0 server and web catalog export.

use std::io::Cursor;

use animateicons_mcp::mcp::serve_stdio;
use animateicons_mcp::web_export::dump_web_catalog;
use serde_json::{Value, json};

fn run_rpc_session(requests: &[Value]) -> Result<Vec<Value>, Box<dyn std::error::Error>> {
    let mut input = String::new();
    for req in requests {
        input.push_str(&serde_json::to_string(req)?);
        input.push('\n');
    }

    let reader = Cursor::new(input.as_bytes());
    let mut output = Vec::new();
    serve_stdio(reader, &mut output)?;

    let text = String::from_utf8(output)?;
    let mut responses = Vec::new();
    for line in text.lines() {
        if !line.trim().is_empty() {
            responses.push(serde_json::from_str::<Value>(line)?);
        }
    }
    Ok(responses)
}

#[test]
fn initialize_negotiates_supported_protocol_versions() -> Result<(), Box<dyn std::error::Error>> {
    let reqs = [
        json!({"jsonrpc":"2.0","id":1,"method":"initialize","params":{"protocolVersion":"2025-06-18"}}),
        json!({"jsonrpc":"2.0","id":2,"method":"initialize","params":{"protocolVersion":"2025-03-26"}}),
        json!({"jsonrpc":"2.0","id":3,"method":"initialize","params":{"protocolVersion":"1999-01-01"}}),
        json!({"jsonrpc":"2.0","method":"notifications/initialized"}),
        json!({"jsonrpc":"2.0","id":4,"method":"ping"}),
    ];

    let res = run_rpc_session(&reqs)?;
    // notifications/initialized must not produce a response -> 4 responses total.
    assert_eq!(res.len(), 4);

    assert_eq!(res[0]["result"]["protocolVersion"], "2025-06-18");
    assert_eq!(res[1]["result"]["protocolVersion"], "2025-03-26");
    assert_eq!(res[2]["result"]["protocolVersion"], "2024-11-05");
    assert!(res[0]["result"]["capabilities"]["tools"].is_object());
    assert!(res[0]["result"]["capabilities"]["resources"].is_object());
    assert!(res[0]["result"]["capabilities"]["prompts"].is_object());
    assert_eq!(res[3]["id"], 4);
    assert_eq!(res[3]["result"], json!({}));

    Ok(())
}

#[test]
fn tools_list_and_all_five_tools_call_work() -> Result<(), Box<dyn std::error::Error>> {
    let unique = format!(
        "animateicons-mcp-int-{}",
        std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)?
            .as_nanos()
    );
    let out_dir = std::env::temp_dir().join(unique);
    let out_dir_str = out_dir.to_string_lossy().into_owned();

    let reqs = [
        json!({"jsonrpc":"2.0","id":1,"method":"tools/list"}),
        json!({"jsonrpc":"2.0","id":2,"method":"tools/call","params":{"name":"search_icons","arguments":{"query":"notificacion","limit":5}}}),
        json!({"jsonrpc":"2.0","id":3,"method":"tools/call","params":{"name":"get_snippet","arguments":{"icon":"lu-bell-ring","framework":"egui","size":28}}}),
        json!({"jsonrpc":"2.0","id":4,"method":"tools/call","params":{"name":"get_icon_info","arguments":{"icon":"Icon::LuSettings"}}}),
        json!({"jsonrpc":"2.0","id":5,"method":"tools/call","params":{"name":"list_frameworks","arguments":{}}}),
        json!({"jsonrpc":"2.0","id":6,"method":"tools/call","params":{"name":"export_frames","arguments":{"icon":"lu-bell-ring","out_dir":out_dir_str,"frames":2,"size_px":32,"color":"#ff7043"}}}),
        json!({"jsonrpc":"2.0","id":7,"method":"tools/call","params":{"name":"get_snippet","arguments":{"icon":"bel-rng-typo","framework":"egui"}}}),
        json!({"jsonrpc":"2.0","id":8,"method":"tools/call","params":{"name":"get_icon_info","arguments":{"icon":"ajustes"}}}),
    ];

    let res = run_rpc_session(&reqs)?;
    assert_eq!(res.len(), 8);

    // 1: tools/list
    let tools = res[0]["result"]["tools"]
        .as_array()
        .ok_or("tools should be an array")?;
    assert_eq!(tools.len(), 5);

    // 2: search_icons
    assert_eq!(res[1]["result"]["isError"], false);
    let search_text = res[1]["result"]["content"][0]["text"]
        .as_str()
        .ok_or("missing text")?;
    assert!(search_text.contains("bell"));

    // 3: get_snippet
    assert_eq!(res[2]["result"]["isError"], false);
    let snippet_text = res[2]["result"]["content"][0]["text"]
        .as_str()
        .ok_or("missing text")?;
    assert!(snippet_text.contains("Icon::LuBellRing"));
    assert!(snippet_text.contains("AnimatedIcon::new"));

    // 4: get_icon_info
    assert_eq!(res[3]["result"]["isError"], false);
    let info_text = res[3]["result"]["content"][0]["text"]
        .as_str()
        .ok_or("missing text")?;
    assert!(info_text.contains("lu-settings"));

    // 5: list_frameworks
    assert_eq!(res[4]["result"]["isError"], false);
    let fw_text = res[4]["result"]["content"][0]["text"]
        .as_str()
        .ok_or("missing text")?;
    assert!(fw_text.contains("animateicons-mcp"));
    assert!(fw_text.contains("animateicons-egui"));

    // 6: export_frames
    assert_eq!(res[5]["result"]["isError"], false);
    let export_text = res[5]["result"]["content"][0]["text"]
        .as_str()
        .ok_or("missing text")?;
    let export_json: Value = serde_json::from_str(export_text)?;
    assert_eq!(export_json["frames"], 2);
    let files = export_json["files"]
        .as_array()
        .ok_or("files should be an array")?;
    assert_eq!(files.len(), 2);
    let _ = std::fs::remove_dir_all(&out_dir);

    // 7 & 8: unknown icon suggestion fallback
    assert_eq!(res[6]["result"]["isError"], true);
    let err_text = res[6]["result"]["content"][0]["text"]
        .as_str()
        .ok_or("missing error text")?;
    assert!(err_text.contains("icon not found"));

    assert_eq!(res[7]["result"]["isError"], true);
    let syn_err_text = res[7]["result"]["content"][0]["text"]
        .as_str()
        .ok_or("missing suggestion text")?;
    assert!(syn_err_text.contains("did you mean:"));
    assert!(syn_err_text.contains("settings"));

    Ok(())
}

#[test]
fn resources_prompts_and_rpc_errors_work() -> Result<(), Box<dyn std::error::Error>> {
    let reqs = [
        json!({"jsonrpc":"2.0","id":1,"method":"resources/list"}),
        json!({"jsonrpc":"2.0","id":2,"method":"resources/read","params":{"uri":"animateicons://frameworks"}}),
        json!({"jsonrpc":"2.0","id":3,"method":"resources/read","params":{"uri":"animateicons://catalog/summary"}}),
        json!({"jsonrpc":"2.0","id":4,"method":"resources/read","params":{"uri":"animateicons://licenses"}}),
        json!({"jsonrpc":"2.0","id":5,"method":"prompts/list"}),
        json!({"jsonrpc":"2.0","id":6,"method":"prompts/get","params":{"name":"integrate-animated-icon","arguments":{"framework":"iced","query":"campana"}}}),
        json!({"jsonrpc":"2.0","id":7,"method":"unknown/method"}),
        json!({"jsonrpc":"2.0","id":8,"method":"resources/read","params":{"uri":"animateicons://missing"}}),
    ];

    let res = run_rpc_session(&reqs)?;
    assert_eq!(res.len(), 8);

    assert_eq!(
        res[0]["result"]["resources"]
            .as_array()
            .ok_or("resources array")?
            .len(),
        3
    );
    assert!(
        res[1]["result"]["contents"][0]["text"]
            .as_str()
            .ok_or("frameworks text")?
            .contains("animateicons-core")
    );
    let summary_text = res[2]["result"]["contents"][0]["text"]
        .as_str()
        .ok_or("summary text")?;
    let summary_json: Value = serde_json::from_str(summary_text)?;
    assert_eq!(summary_json["total_icons"], 1500);
    assert_eq!(summary_json["lucide_icons"], 999);
    assert_eq!(summary_json["huge_icons"], 501);

    assert!(
        res[3]["result"]["contents"][0]["text"]
            .as_str()
            .ok_or("licenses text")?
            .contains("AnimateIcons")
    );

    assert_eq!(
        res[4]["result"]["prompts"]
            .as_array()
            .ok_or("prompts array")?
            .len(),
        1
    );
    let prompt_text = res[5]["result"]["messages"][0]["content"]["text"]
        .as_str()
        .ok_or("prompt text")?;
    assert!(prompt_text.contains("AnimatedIconProgram"));
    assert!(prompt_text.contains("bell"));

    assert_eq!(res[6]["error"]["code"], -32601);
    assert_eq!(res[7]["error"]["code"], -32602);

    Ok(())
}

#[test]
fn web_catalog_matches_shared_contract_schema() -> Result<(), Box<dyn std::error::Error>> {
    let json = dump_web_catalog()?;
    let catalog: Vec<Value> = serde_json::from_str(&json)?;
    assert_eq!(catalog.len(), 1500);

    let bell = catalog
        .iter()
        .find(|item| item["id"] == "lu-bell-ring")
        .ok_or("lu-bell-ring missing from web catalog")?;
    assert_eq!(bell["n"], "bell-ring");
    assert_eq!(bell["v"], "Icon::LuBellRing");
    assert_eq!(bell["l"], "lucide");
    // view_box is 24.0 and stroke_width is 2.0, so vb and sw must be omitted.
    assert!(bell.get("vb").is_none());
    assert!(bell.get("sw").is_none());
    assert!(bell["d"].as_f64().ok_or("duration should be number")? > 0.0);
    assert!(bell["c"].is_array());

    // lu-alarm-clock has root_anim with Origin::BBox(0.5, 0.5) and child with Origin::ViewBox.
    let alarm = catalog
        .iter()
        .find(|item| item["id"] == "lu-alarm-clock")
        .ok_or("lu-alarm-clock missing from web catalog")?;
    assert_eq!(alarm["ra"]["box"], "fill");
    assert_eq!(alarm["ra"]["o"], "50% 50%");
    assert!(alarm["ra"]["tr"].is_array());
    let alarm_children = alarm["c"]
        .as_array()
        .ok_or("alarm children should be array")?;
    assert_eq!(alarm_children[1]["a"]["box"], "view");

    // Huge icon entry has library "huge" and valid children.
    let huge = catalog
        .iter()
        .find(|item| item["l"] == "huge")
        .ok_or("no huge icon found")?;
    assert!(huge["c"].is_array());

    Ok(())
}
