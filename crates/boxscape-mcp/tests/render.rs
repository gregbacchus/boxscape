//! INV-C5, INV-I2, INV-I5, INV-I6: exercise the real MCP stdio transport.
#![allow(clippy::unwrap_used, clippy::indexing_slicing)]
use std::{
    io::{BufRead, BufReader, Write},
    process::{Command, Stdio},
};

use base64::{Engine, prelude::BASE64_STANDARD};
use boxscape_core::{Limits, render, resolver::InMemoryResolver};
use serde_json::{Value, json};

#[test]
fn render_png_over_stdio() {
    let mut child = Command::new(env!("CARGO_BIN_EXE_boxscape-mcp"))
        .current_dir(concat!(
            env!("CARGO_MANIFEST_DIR"),
            "/../../examples/geometry"
        ))
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .spawn()
        .unwrap();
    let mut stdin = child.stdin.take().unwrap();
    let mut stdout = BufReader::new(child.stdout.take().unwrap()).lines();
    let mut send = |request: Value| {
        writeln!(stdin, "{request}").unwrap();
        if request.get("id").is_none() {
            return Value::Null;
        }
        let response: Value = serde_json::from_str(&stdout.next().unwrap().unwrap()).unwrap();
        assert_eq!(response["id"], request["id"], "{response}");
        response
    };
    let init = send(
        json!({"jsonrpc":"2.0","id":1,"method":"initialize","params":{
            "protocolVersion":"2025-11-25","capabilities":{},"clientInfo":{"name":"test","version":"1"}
        }}),
    );
    assert_eq!(init["result"]["serverInfo"]["name"], "boxscape");
    send(json!({"jsonrpc":"2.0","method":"notifications/initialized"}));
    let list = send(json!({"jsonrpc":"2.0","id":2,"method":"tools/list","params":{}}));
    let tool = list["result"]["tools"]
        .as_array()
        .unwrap()
        .iter()
        .find(|t| t["name"] == "render_png")
        .expect("render_png is listed");
    assert_eq!(
        tool["inputSchema"]["properties"]["diagram"]["type"],
        "string"
    );
    assert_eq!(tool["annotations"]["readOnlyHint"], true);
    assert_eq!(tool["annotations"]["destructiveHint"], false);

    let mut call = |id: u8, arguments: Value| {
        send(
            json!({"jsonrpc":"2.0","id":id,"method":"tools/call","params":{"name":"render_png","arguments":arguments}}),
        )
    };
    let doc = include_str!("../../../examples/themes/night.boxscape.yaml");
    for (id, default_theme) in [(3, false), (4, true)] {
        let args = if default_theme {
            json!({"diagram":doc,"default_theme":true})
        } else {
            json!({"diagram":doc})
        };
        let response = call(id, args);
        let result = &response["result"];
        assert_eq!(result["isError"], false, "{response}");
        let meta = &result["structuredContent"];
        assert_eq!(meta["schema_version"], "1");
        assert_eq!(result["content"][0]["type"], "text");
        let image = &result["content"][1];
        assert_eq!(image["type"], "image");
        assert_eq!(image["mimeType"], "image/png");
        let expected = render::png(
            doc.as_bytes(),
            &Limits::default(),
            &InMemoryResolver::new(),
            default_theme,
        )
        .unwrap();
        assert_eq!(meta["width"], expected.width);
        assert_eq!(meta["height"], expected.height);
        assert_eq!(
            BASE64_STANDARD
                .decode(image["data"].as_str().unwrap())
                .unwrap(),
            expected.bytes
        );
    }
    let invalid = call(
        5,
        json!({"diagram":"boxscape: \"0.1\"\ntheme:\n  - ./plain.theme.yaml\n"}),
    );
    let error = &invalid["result"];
    assert_eq!(error["isError"], true, "{invalid}");
    assert_eq!(
        error["structuredContent"]["diagnostics"][0]["code"],
        "ref.unresolved_external"
    );
    assert_eq!(error["content"].as_array().unwrap().len(), 1);
    let malformed = call(6, json!({"diagram":123}));
    assert_eq!(malformed["result"]["isError"], true, "{malformed}");
    assert_eq!(
        malformed["result"]["structuredContent"]["diagnostics"][0]["code"],
        "schema.wrong_type"
    );
    drop(stdin);
    assert!(child.wait().unwrap().success());
    assert!(stdout.next().is_none());
}
