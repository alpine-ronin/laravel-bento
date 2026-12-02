mod common;

use std::io::{BufRead, BufReader, Write};
use std::process::{Command, Stdio};

use serde_json::{Value, json};

/// Drives the built binary over stdio the way an MCP client does.
#[test]
fn initialize_list_and_call_over_stdio() {
    let home = common::fake_cargo_home();
    let mut child = Command::new(env!("CARGO_BIN_EXE_bento-mcp"))
        .arg("--project")
        .arg(common::sandbox())
        .env("CARGO_HOME", home.path())
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .spawn()
        .unwrap();
    let mut stdin = child.stdin.take().unwrap();
    let mut stdout = BufReader::new(child.stdout.take().unwrap());
    let mut send = |message: Value| writeln!(stdin, "{message}").unwrap();
    let mut receive = || {
        let mut line = String::new();
        stdout.read_line(&mut line).unwrap();
        serde_json::from_str::<Value>(&line).unwrap()
    };

    send(
        json!({"jsonrpc": "2.0", "id": 1, "method": "initialize", "params": {
            "protocolVersion": "2025-11-25",
            "capabilities": {},
            "clientInfo": {"name": "test", "version": "0"}
        }}),
    );
    let init = receive();
    assert_eq!(init["result"]["serverInfo"]["name"], "bento-mcp", "{init}");
    send(json!({"jsonrpc": "2.0", "method": "notifications/initialized"}));

    send(json!({"jsonrpc": "2.0", "id": 2, "method": "tools/list"}));
    let tools = receive();
    let names: Vec<&str> = tools["result"]["tools"]
        .as_array()
        .unwrap()
        .iter()
        .map(|t| t["name"].as_str().unwrap())
        .collect();
    assert_eq!(
        names,
        [
            "check_traps",
            "laravel_rust_version",
            "list_module",
            "lookup_symbol",
            "search_docs"
        ]
    );

    send(
        json!({"jsonrpc": "2.0", "id": 3, "method": "tools/call", "params": {
            "name": "laravel_rust_version", "arguments": {}
        }}),
    );
    let call = receive();
    assert_eq!(call["result"]["isError"], false, "{call}");
    assert_eq!(
        call["result"]["structuredContent"]["laravel_rust"], "0.1.4",
        "{call}"
    );

    send(
        json!({"jsonrpc": "2.0", "id": 4, "method": "tools/call", "params": {
            "name": "check_traps", "arguments": {"code": "Post::create(&[(\"title\", t)]).await?;"}
        }}),
    );
    let call = receive();
    assert_eq!(call["result"]["isError"], false, "{call}");
    assert_eq!(
        call["result"]["structuredContent"]["warnings"][0]["rule"], "create-slice",
        "{call}"
    );

    drop(stdin);
    assert!(child.wait().unwrap().success());
}
