//! MCP skills extension over the real stdio transport (contracts/mcp.md; INV-I2, INV-K1).
#![allow(
    clippy::panic,
    clippy::unwrap_used,
    clippy::expect_used,
    clippy::indexing_slicing,
    clippy::pedantic
)]
use std::{
    io::{BufRead, BufReader, Write},
    process::{Child, ChildStdin, Command, Stdio},
};

use serde_json::{Value, json};

struct Client {
    child: Child,
    stdin: ChildStdin,
    stdout: std::io::Lines<BufReader<std::process::ChildStdout>>,
    next: u64,
}

impl Client {
    fn start(protocol: &str) -> (Self, Value) {
        let mut child = Command::new(env!("CARGO_BIN_EXE_boxscape-mcp"))
            .stdin(Stdio::piped())
            .stdout(Stdio::piped())
            .spawn()
            .unwrap();
        let stdin = child.stdin.take().unwrap();
        let stdout = BufReader::new(child.stdout.take().unwrap()).lines();
        let mut c = Self {
            child,
            stdin,
            stdout,
            next: 1,
        };
        let init = c.call(
            "initialize",
            json!({"protocolVersion":protocol,"capabilities":{},"clientInfo":{"name":"test","version":"1"}}),
        );
        writeln!(
            c.stdin,
            "{}",
            json!({"jsonrpc":"2.0","method":"notifications/initialized"})
        )
        .unwrap();
        (c, init)
    }
    /// Sends a request and returns the whole response object (`result` or `error`).
    fn call(&mut self, method: &str, params: Value) -> Value {
        let id = self.next;
        self.next += 1;
        writeln!(
            self.stdin,
            "{}",
            json!({"jsonrpc":"2.0","id":id,"method":method,"params":params})
        )
        .unwrap();
        let line = self.stdout.next().expect("server closed stdout").unwrap();
        let response: Value =
            serde_json::from_str(&line).expect("stdout carries only JSON-RPC (INV-I2)");
        assert_eq!(response["id"], id, "{response}");
        response
    }
    fn tool(&mut self, name: &str, arguments: Value) -> Value {
        let r = self.call("tools/call", json!({"name":name,"arguments":arguments}));
        r["result"].clone()
    }
}

impl Drop for Client {
    fn drop(&mut self) {
        let _ = self.child.kill();
    }
}

fn core_skills() -> &'static [boxscape_core::skills::Skill] {
    boxscape_core::skills::list()
}

#[test]
fn declares_the_extension_and_resources_for_an_older_client_without_meta() {
    let (_c, init) = Client::start("2025-11-25");
    let caps = &init["result"]["capabilities"];
    assert!(caps["resources"].is_object(), "{caps}");
    assert_eq!(
        caps["extensions"]["io.modelcontextprotocol/skills"]["directoryRead"], true,
        "{caps}"
    );
    let instructions = init["result"]["instructions"].as_str().unwrap();
    assert!(instructions.len() < 600);
    for word in ["draw-diagram", "get_skill", "skill://"] {
        assert!(instructions.contains(word), "{word}");
    }
}

#[test]
fn skills_list_matches_the_embedded_set() {
    let (mut c, _) = Client::start("2025-11-25");
    let r = c.call("skills/list", json!({}))["result"].clone();
    assert!(
        r["resultType"].is_string() || r["resultType"].is_null(),
        "{r}"
    );
    let skills = r["skills"].as_array().unwrap();
    assert_eq!(skills.len(), core_skills().len());
    for (got, want) in skills.iter().zip(core_skills()) {
        let name = want.name().as_str();
        assert_eq!(got["uri"], format!("skill://{name}/SKILL.md"));
        assert_eq!(got["frontmatter"]["name"], name);
        assert_eq!(got["frontmatter"]["description"], want.description());
        let resources = got["resources"].as_array().unwrap();
        assert_eq!(resources.len(), want.files().len());
        for (res, file) in resources.iter().zip(want.files()) {
            assert_eq!(
                res["uri"],
                format!("skill://{name}/{}", file.path().as_str())
            );
            assert_eq!(res["digest"], file.digest().as_str());
            assert_eq!(res["size"], file.size());
        }
    }
    assert_eq!(skills[0]["frontmatter"]["name"], "draw-diagram");
}

#[test]
fn skills_work_for_a_client_that_sends_meta() {
    let (mut c, _) = Client::start("2025-11-25");
    let meta = json!({"io.modelcontextprotocol/protocolVersion":"2026-07-28",
        "io.modelcontextprotocol/clientInfo":{"name":"t","version":"1"},
        "io.modelcontextprotocol/clientCapabilities":{}});
    let r = c.call("skills/list", json!({"_meta": meta}));
    assert!(r["result"]["skills"].is_array(), "{r}");
}

#[test]
fn skills_get_returns_one_skill_and_rejects_unknown_uris() {
    let (mut c, _) = Client::start("2025-11-25");
    let ok = c.call("skills/get", json!({"uri":"skill://draw-diagram/SKILL.md"}));
    assert_eq!(
        ok["result"]["skill"]["frontmatter"]["name"], "draw-diagram",
        "{ok}"
    );
    for bad in [
        "skill://nope/SKILL.md",
        "skill://draw-diagram/references/x.md",
        "skill://draw-diagram",
        "https://x/SKILL.md",
    ] {
        let e = c.call("skills/get", json!({"uri":bad}));
        assert_eq!(e["error"]["code"], -32602, "{bad}: {e}");
    }
}

#[test]
fn resources_list_and_read_serve_every_file() {
    let (mut c, _) = Client::start("2025-11-25");
    let list = c.call("resources/list", json!({}))["result"]["resources"].clone();
    let uris: Vec<&str> = list
        .as_array()
        .unwrap()
        .iter()
        .map(|r| r["uri"].as_str().unwrap())
        .collect();
    for skill in core_skills() {
        for file in skill.files() {
            let uri = format!("skill://{}/{}", skill.name().as_str(), file.path().as_str());
            assert!(
                uris.contains(&uri.as_str()),
                "{uri} missing from resources/list"
            );
            let r = c.call("resources/read", json!({"uri":uri}));
            let content = &r["result"]["contents"][0];
            assert_eq!(
                content["text"].as_str().unwrap().as_bytes(),
                file.bytes(),
                "{uri}"
            );
            assert_eq!(content["mimeType"], file.media_type(), "{uri}");
        }
    }
    let skill_md = list
        .as_array()
        .unwrap()
        .iter()
        .find(|r| r["uri"] == "skill://draw-diagram/SKILL.md")
        .unwrap();
    assert_eq!(skill_md["name"], "draw-diagram");
    assert_eq!(skill_md["mimeType"], "text/markdown");
    let e = c.call(
        "resources/read",
        json!({"uri":"skill://draw-diagram/nope.md"}),
    );
    assert!(e["error"].is_object(), "{e}");
}

#[test]
fn directory_read_lists_direct_children() {
    let (mut c, _) = Client::start("2025-11-25");
    let root = c.call(
        "resources/directory/read",
        json!({"uri":"skill://draw-diagram"}),
    )["result"]["resources"]
        .clone();
    let children: Vec<(&str, &str)> = root
        .as_array()
        .unwrap()
        .iter()
        .map(|r| (r["uri"].as_str().unwrap(), r["mimeType"].as_str().unwrap()))
        .collect();
    assert!(
        children.contains(&("skill://draw-diagram/SKILL.md", "text/markdown")),
        "{children:?}"
    );
    assert!(
        children.contains(&("skill://draw-diagram/examples", "inode/directory")),
        "{children:?}"
    );
    let examples = c.call(
        "resources/directory/read",
        json!({"uri":"skill://draw-diagram/examples"}),
    )["result"]["resources"]
        .clone();
    assert!(examples.as_array().unwrap().iter().all(|r| {
        r["uri"]
            .as_str()
            .unwrap()
            .starts_with("skill://draw-diagram/examples/")
    }));
    for bad in [
        "skill://draw-diagram/SKILL.md",
        "skill://nope",
        "skill://draw-diagram/zzz",
    ] {
        let e = c.call("resources/directory/read", json!({"uri":bad}));
        assert_eq!(e["error"]["code"], -32602, "{bad}: {e}");
    }
}

#[test]
fn get_skill_tool_lists_reads_and_rejects() {
    let (mut c, _) = Client::start("2025-11-25");
    let tools = c.call("tools/list", json!({}))["result"]["tools"].clone();
    let tool = tools
        .as_array()
        .unwrap()
        .iter()
        .find(|t| t["name"] == "get_skill")
        .expect("get_skill tool");
    assert_eq!(tool["annotations"]["readOnlyHint"], true);
    assert!(
        tool["description"]
            .as_str()
            .unwrap()
            .contains("draw-diagram")
    );
    assert_eq!(tool["inputSchema"]["additionalProperties"], false);

    let list = c.tool("get_skill", json!({}));
    assert_eq!(
        list["structuredContent"]["skills"][0]["name"], "draw-diagram",
        "{list}"
    );
    assert_eq!(list["structuredContent"]["schema_version"], "1");

    let doc = c.tool("get_skill", json!({"name":"draw-diagram"}));
    let want = boxscape_core::skills::file("draw-diagram", "SKILL.md").unwrap();
    assert_eq!(
        doc["structuredContent"]["content"]
            .as_str()
            .unwrap()
            .as_bytes(),
        want.bytes()
    );
    assert_eq!(
        doc["content"][0]["text"].as_str().unwrap().as_bytes(),
        want.bytes()
    );

    let file = c.tool(
        "get_skill",
        json!({"name":"draw-diagram","path":"examples/hello.boxscape.yaml"}),
    );
    assert_eq!(
        file["structuredContent"]["path"],
        "examples/hello.boxscape.yaml"
    );

    for (args, code) in [
        (json!({"name":"nope"}), "skills.not_found"),
        (
            json!({"name":"draw-diagram","path":"nope.md"}),
            "skills.file_not_found",
        ),
        (
            json!({"name":"draw-diagram","path":"../x"}),
            "skills.path_escape",
        ),
        (json!({"path":"SKILL.md"}), "skills.not_found"),
    ] {
        let r = c.tool("get_skill", args.clone());
        assert_eq!(r["isError"], true, "{args}: {r}");
        assert_eq!(r["structuredContent"]["error"]["code"], code, "{args}: {r}");
        assert!(r["structuredContent"]["error"]["hint"].is_string());
    }
}

#[test]
fn find_example_tool_matches_the_cli_json_and_validates_input() {
    let (mut c, _) = Client::start("2025-11-25");
    let tools = c.call("tools/list", json!({}))["result"]["tools"].clone();
    let tool = tools
        .as_array()
        .unwrap()
        .iter()
        .find(|t| t["name"] == "find_example")
        .expect("find_example tool");
    assert_eq!(tool["annotations"]["readOnlyHint"], true);
    assert_eq!(tool["inputSchema"]["additionalProperties"], false);
    assert_eq!(tool["inputSchema"]["required"], json!(["query"]));
    let r = c.tool("find_example", json!({"query":"starter"}));
    let want = boxscape_core::skills::examples::find("starter", &Default::default()).unwrap();
    assert_eq!(
        r["structuredContent"],
        boxscape_core::skills::examples::result_value(&want)
    );
    assert!(
        r["content"][0]["text"]
            .as_str()
            .unwrap()
            .contains("/examples/")
    );
    let with = c.tool(
        "find_example",
        json!({"query":"starter","include_content":true,"limit":1}),
    );
    assert!(
        with["structuredContent"]["matches"][0]["content"]
            .as_str()
            .unwrap()
            .contains("boxscape:")
    );
    for bad in [
        json!({}),
        json!({"query":""}),
        json!({"query":"x","limit":0}),
        json!({"query":"x","limit":21}),
        json!({"query":"x","extra":1}),
    ] {
        let r = c.tool("find_example", bad.clone());
        assert_eq!(r["isError"], true, "{bad}: {r}");
        assert!(
            r["structuredContent"]["error"]["code"].is_string(),
            "{bad}: {r}"
        );
    }
}

#[test]
fn skills_code_never_touches_the_filesystem_or_stdout() {
    let root = std::path::Path::new(env!("CARGO_MANIFEST_DIR"));
    let mut files = vec![root.join("src/skills.rs")];
    let core = root.join("../boxscape-core/src/skills");
    for entry in std::fs::read_dir(core).unwrap() {
        files.push(entry.unwrap().path());
    }
    for path in files {
        let text = std::fs::read_to_string(&path).unwrap();
        for banned in [
            "std::fs",
            "std::net",
            "std::process",
            "println!",
            "print!(",
            "tokio::fs",
        ] {
            assert!(!text.contains(banned), "{} uses {banned}", path.display());
        }
    }
}

#[test]
fn tool_calls_in_shipped_skills_match_the_tool_schemas() {
    use boxscape_core::skills::{
        check::{check_tool_arguments, tool_calls},
        embedded_files,
    };
    let (mut c, _) = Client::start("2026-07-28");
    let listed = c.call("tools/list", json!({}));
    let tools = listed["result"]["tools"].as_array().unwrap().clone();
    let files = embedded_files();
    let mut bad = Vec::new();
    let calls = tool_calls(&files);
    for call in &calls {
        let place = format!("{}:{}", call.path, call.line);
        let Some(tool) = tools.iter().find(|t| t["name"] == call.tool.as_str()) else {
            bad.push(format!("{place}: unknown tool `{}`", call.tool));
            continue;
        };
        match &call.arguments {
            Err(e) => bad.push(format!("{place}: invalid JSON: {e}")),
            Ok(args) => bad.extend(
                check_tool_arguments(&tool["inputSchema"], args)
                    .into_iter()
                    .map(|m| format!("{place}: {m}")),
            ),
        }
    }
    assert!(bad.is_empty(), "{}", bad.join("\n"));
}

#[test]
fn the_tool_call_checker_rejects_unknown_tools_keys_and_types() {
    use boxscape_core::skills::check::check_tool_arguments;
    let (mut c, _) = Client::start("2026-07-28");
    let listed = c.call("tools/list", json!({}));
    let tools = listed["result"]["tools"].as_array().unwrap();
    let find = tools.iter().find(|t| t["name"] == "find_example").unwrap();
    let schema = &find["inputSchema"];
    assert!(check_tool_arguments(schema, &json!({"query": "labels"})).is_empty());
    assert!(!check_tool_arguments(schema, &json!({"query": "labels", "bogus": 1})).is_empty());
    assert!(!check_tool_arguments(schema, &json!({"query": 5})).is_empty());
    assert!(!check_tool_arguments(schema, &json!({})).is_empty());
    assert!(tools.iter().all(|t| t["name"] != "nope"));
}

#[test]
fn find_icon_tool_returns_names_and_validates_input() {
    let (mut c, _) = Client::start("2025-11-25");
    let r = c.tool("find_icon", json!({"query":"aws lambda","limit":2}));
    assert_eq!(
        r["structuredContent"]["matches"][0], "aws:aws-lambda",
        "{r}"
    );
    for bad in [json!({}), json!({"query":"x","library":"nope"})] {
        let r = c.tool("find_icon", bad.clone());
        assert_eq!(r["isError"], true, "{bad}: {r}");
        assert!(r["structuredContent"]["error"]["hint"].is_string());
    }
}
