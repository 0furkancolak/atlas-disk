use super::*;

/// The answers to these lines, as an assistant would read them.
fn answers(lines: &str) -> Vec<Value> {
    let mut output = Vec::new();
    serve(lines.as_bytes(), &mut output).unwrap();
    let output = String::from_utf8(output).unwrap();
    output.lines().map(|line| serde_json::from_str(line).unwrap()).collect()
}

fn request(method: &str, params: &Value) -> String {
    json!({ "jsonrpc": "2.0", "id": 7, "method": method, "params": params }).to_string() + "\n"
}

#[test]
fn starts_with_the_wanted_version_or_the_newest_known_one() {
    for (wanted, given) in [("2025-06-18", "2025-06-18"), ("2099-01-01", NEWEST_VERSION)] {
        let answer = &answers(&request("initialize", &json!({ "protocolVersion": wanted })))[0];
        assert_eq!(answer["id"], 7);
        assert_eq!(answer["result"]["protocolVersion"], given);
        assert_eq!(answer["result"]["serverInfo"]["name"], "atlas-disk");
        assert!(answer["result"]["capabilities"]["tools"].is_object());
    }
}

#[test]
fn every_tool_only_reads() {
    let answer = &answers(&request("tools/list", &json!({})))[0];
    let tools = answer["result"]["tools"].as_array().unwrap();
    assert_eq!(tools.len(), 2);
    for tool in tools {
        assert_eq!(tool["inputSchema"]["type"], "object");
        assert_eq!(tool["annotations"]["readOnlyHint"], true);
    }
}

#[test]
fn a_problem_of_a_tool_is_an_answer_and_not_an_error_of_the_protocol() {
    let call = json!({ "name": "disk_report", "arguments": { "path": "relative" } });
    let answer = &answers(&request("tools/call", &call))[0];
    assert_eq!(answer["result"]["isError"], true);
    let list = &answers(&request("tools/call", &json!({ "name": "list_disks" })))[0];
    assert_eq!(list["result"]["isError"], false);
    assert!(list["result"]["content"][0]["text"].as_str().unwrap().contains("Home folder"));
}

#[test]
fn broken_messages_do_not_end_the_connection() {
    let lines = [
        "not json\n",
        "\n",
        "{\"jsonrpc\":\"2.0\",\"method\":\"notifications/initialized\"}\n",
        "{\"id\":1}\n",
        "[]\n",
        &request("server/discover", &json!({})),
        &request("tools/call", &json!({ "name": "delete" })),
        &request("ping", &Value::Null),
    ];
    let answers = answers(&lines.concat());
    let codes: Vec<_> = answers.iter().map(|answer| answer["error"]["code"].as_i64()).collect();
    let expected = [
        Some(PARSE_ERROR),
        Some(INVALID_REQUEST),
        Some(INVALID_REQUEST),
        Some(UNKNOWN_METHOD),
        Some(INVALID_PARAMS),
        None,
    ];
    assert_eq!(codes, expected);
}

#[test]
fn an_endless_message_is_refused() {
    let line = vec![b' '; MAX_MESSAGE as usize + 1];
    assert!(serve(line.as_slice(), Vec::new()).is_err());
}
