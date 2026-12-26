use std::path::PathBuf;

use serde_json::{Value, json};

use super::*;
use crate::scan::UnreadableFolder;
use crate::tree::{NodeKind, Tree};

fn written(report: &ScanReport, folder_count: usize) -> Value {
    let mut output = Vec::new();
    write_report(report, folder_count, &mut output).unwrap();
    serde_json::from_slice(&output).unwrap()
}

#[test]
fn holds_totals_folders_and_unreadable_paths() {
    let mut tree = Tree::new("/data".into(), 0);
    let media = tree.add(ROOT, "media".into(), NodeKind::Folder, 0);
    tree.add(media, "one".into(), NodeKind::File, u64::MAX / 2);
    tree.add(ROOT, "small".into(), NodeKind::Folder, 5);
    tree.add_up_sizes();
    let unreadable =
        vec![UnreadableFolder { path: PathBuf::from("/data/x"), error: io::Error::other("no \"right\"") }];
    let report = ScanReport { tree, files: 1, folders: 3, unreadable, skipped_mounts: 2 };

    let below_data = |name: &str| Path::new("/data").join(name).to_str().unwrap().to_string();
    let expected = json!({
        "root": "/data",
        "bytes": u64::MAX / 2 + 5,
        "files": 1,
        "folders": 3,
        "skipped_mounts": 2,
        "largest_folders": [
            {"path": below_data("media"), "bytes": u64::MAX / 2},
            {"path": below_data("small"), "bytes": 5},
        ],
        "unreadable": [{"path": "/data/x", "error": "no \"right\""}],
    });
    assert_eq!(written(&report, 10), expected);
    assert_eq!(written(&report, 1)["largest_folders"].as_array().unwrap().len(), 1);
}

#[test]
fn an_empty_scan_has_empty_lists() {
    let report = ScanReport { tree: Tree::new("/".into(), 0), ..ScanReport::default() };
    let value = written(&report, 10);
    assert_eq!((&value["largest_folders"], &value["unreadable"]), (&json!([]), &json!([])));
}

#[test]
fn special_characters_survive_and_control_characters_are_escaped() {
    let name = "a\"b\\c\n\t\u{1b}[31m\u{9b}ş🎵";
    let text = quoted(name);
    assert!(!text.contains(|c: char| c.is_control()), "{text:?}");
    assert_eq!(serde_json::from_str::<String>(&text).unwrap(), name);
}
