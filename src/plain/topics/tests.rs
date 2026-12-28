use super::*;
use crate::scan::{Filesystems, Target};
use crate::tree::NodeKind;

/// A path without a drive is not complete on Windows.
const DATA: &str = if cfg!(windows) { "C:/data" } else { "/data" };

/// The way in which a list shows a path below `/data`.
fn shown(text: &str) -> String {
    let separator = std::path::MAIN_SEPARATOR_STR;
    text.replace("/data/", &format!("{DATA}{separator}")).replace("modules/", &format!("modules{separator}"))
}

const MIB: u64 = 1024 * 1024;

fn report(film_size: u64) -> ScanReport {
    let mut tree = Tree::new(DATA.into(), 0);
    tree.add(ROOT, "film.mkv".into(), NodeKind::File, film_size);
    let modules = tree.add(ROOT, "node_modules".into(), NodeKind::Folder, 0);
    tree.add(modules, "index.js".into(), NodeKind::File, MIB);
    tree.add_up_sizes();
    ScanReport { tree, ..ScanReport::default() }
}

fn written(topic: Topic, count: usize) -> String {
    let mut output = Vec::new();
    write(&report(3 * MIB), topic, count, &mut output).unwrap();
    String::from_utf8(output).unwrap()
}

#[test]
fn files_are_listed_with_their_size_and_day() {
    let expected =
        "    3.0 MiB  1970-01-01  /data/film.mkv\n    1.0 MiB  1970-01-01  /data/node_modules/index.js\n";
    assert_eq!(written(Topic::Files, 9), shown(expected));
    assert_eq!(written(Topic::OldFiles, 1).lines().count(), 1);
}

#[test]
fn types_have_a_share_of_the_whole() {
    let expected = "    3.0 MiB  75.0%  Video     1 file\n    1.0 MiB  25.0%  Code      1 file\n";
    assert_eq!(written(Topic::Types, 1), expected);
}

#[test]
fn cleanup_says_that_nothing_was_deleted() {
    let text = written(Topic::Cleanup, 9);
    for part in
        ["Nothing was deleted", "Look first: 1.0 MiB in 1 entry", "/data/node_modules", "No package.json"]
    {
        assert!(text.contains(&shown(part)), "{part:?} is missing in\n{text}");
    }
}

fn saved(report: ScanReport) -> Snapshot {
    let target = Target { root: DATA.into(), filesystems: Filesystems::RootOnly };
    Snapshot { target, saved_at: 0, report }
}

#[test]
fn a_comparison_shows_the_total_and_each_change() {
    let mut output = Vec::new();
    write_changes(&saved(report(MIB)), &report(3 * MIB), 9, &mut output).unwrap();
    let expected = "+2.0 MiB since 1970-01-01, 1 grew or are new, 0 shrank or are gone\n\n    +2.0 MiB  /data/film.mkv\n";
    assert_eq!(String::from_utf8(output).unwrap(), shown(expected));
}

#[test]
fn scans_of_different_folders_cannot_be_compared() {
    let other = ScanReport { tree: Tree::new("/other".into(), 0), ..ScanReport::default() };
    let error = write_changes(&saved(other), &report(1), 9, &mut Vec::new()).unwrap_err();
    assert!(error.to_string().contains("/other"));
}

#[test]
fn a_short_list_keeps_the_largest_changes_of_both_kinds() {
    let change = |before, after| Change { path: "/x".into(), node: None, before, after };
    let changes = [change(0, 50), change(0, 5), change(9, 1), change(90, 0)];
    let grown: Vec<i128> = most_important(&changes, 2).iter().map(|change| change.grown_by()).collect();
    assert_eq!(grown, [50, -90]);
}
