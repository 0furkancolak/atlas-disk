use std::fs;

use serde_json::json;
use tempfile::TempDir;

use super::*;

fn sample() -> TempDir {
    let folder = TempDir::new().unwrap();
    for name in ["first", "second"] {
        fs::write(folder.path().join(name), vec![7; 2 * 1024 * 1024]).unwrap();
    }
    folder
}

#[test]
fn a_scan_is_kept_until_a_new_one_is_wanted() {
    let folder = sample();
    let mut reports = Reports::default();
    let mut files = |refresh: bool| {
        reports.report(&json!({ "path": folder.path(), "topic": "files", "refresh": refresh })).unwrap()
    };
    assert!(files(false).contains("first"));
    fs::remove_file(folder.path().join("first")).unwrap();
    assert!(files(false).contains("first"));
    let new = files(true);
    assert!(!new.contains("first") && new.contains("second"), "{new}");
}

#[test]
fn long_work_goes_on_with_the_next_call() {
    let folder = sample();
    let mut reports = Reports { patience: Duration::ZERO, ..Reports::default() };
    let wanted = json!({ "path": folder.path(), "topic": "duplicates", "refresh": true });
    let mut calls = 0;
    let text = loop {
        let text = reports.report(&wanted).unwrap();
        if !text.starts_with("Still") {
            break text;
        }
        calls += 1;
        assert!(calls < 10_000, "{text}");
        thread::sleep(Duration::from_millis(1));
        // A refresh of a finished scan would start over.
        if reports.kept.is_some() {
            reports.patience = LONGEST_ANSWER;
            break reports.report(&json!({ "path": folder.path(), "topic": "duplicates" })).unwrap();
        }
    };
    assert!(text.contains("first") && text.contains("second"), "{text}");
}

#[test]
fn bad_arguments_are_explained() {
    let folder = sample();
    let mut problem = |arguments: Value| Reports::default().report(&arguments).unwrap_err();
    let path = folder.path();
    assert!(problem(json!({})).contains("path"));
    assert!(problem(json!({ "path": "relative" })).contains("full path"));
    assert!(problem(json!({ "path": path, "topic": "delete" })).contains("delete"));
    for count in [json!(0), json!(-1), json!("x"), json!(MAX_COUNT + 1)] {
        assert!(problem(json!({ "path": path, "count": count })).contains("count"));
    }
    assert!(problem(json!({ "path": path.join("missing") })).contains("missing"));
}
