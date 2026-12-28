//! Talks to the real program like an AI assistant does.

use std::fs;
use std::io::Write;
use std::process::{Command, Stdio};

use serde_json::{Value, json};
use tempfile::TempDir;

#[test]
fn an_assistant_gets_a_report_for_cleaning_up() {
    let folder = TempDir::new().unwrap();
    let project = folder.path().join("app");
    fs::create_dir_all(project.join("target")).unwrap();
    fs::write(project.join("Cargo.toml"), "[package]").unwrap();
    fs::write(project.join("target/program"), vec![7; 2 * 1024 * 1024]).unwrap();

    let start = json!({ "protocolVersion": "2025-11-25", "capabilities": {}, "clientInfo": { "name": "test", "version": "1" } });
    let call = json!({ "name": "disk_report", "arguments": { "path": folder.path(), "topic": "cleanup" } });
    let messages = [
        json!({ "jsonrpc": "2.0", "id": 1, "method": "initialize", "params": start }),
        json!({ "jsonrpc": "2.0", "method": "notifications/initialized" }),
        json!({ "jsonrpc": "2.0", "id": 2, "method": "tools/call", "params": call }),
    ];
    let mut program = Command::new(env!("CARGO_BIN_EXE_atlas-disk"))
        .arg("--mcp")
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .spawn()
        .unwrap();
    let mut input = program.stdin.take().unwrap();
    for message in messages {
        writeln!(input, "{message}").unwrap();
    }
    drop(input);
    let output = program.wait_with_output().unwrap();
    assert!(output.status.success());
    let lines = String::from_utf8(output.stdout).unwrap();
    let answers: Vec<Value> = lines.lines().map(|line| serde_json::from_str(line).unwrap()).collect();
    assert_eq!(answers.len(), 2, "{lines}");
    let text = answers[1]["result"]["content"][0]["text"].as_str().unwrap();
    // Which group an entry is in depends on where the system keeps temporary folders.
    assert!(text.contains("Safe to delete") && text.contains("Look first"), "{text}");
    assert!(project.join("target/program").exists(), "a report must not change anything");
}
