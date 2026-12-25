use super::*;
use crate::date::SECONDS_PER_DAY;

const NOW: i64 = 1000 * SECONDS_PER_DAY;

/// The root holds old.mp4(100, 500 days), and docs(4) with new.pdf(30, 1 day) and empty(4).
fn report() -> ScanReport {
    let mut tree = Tree::new("/data".into(), 4);
    let old = tree.add(ROOT, "old.mp4".into(), NodeKind::File, 100);
    tree.set_modified(old, NOW - 500 * SECONDS_PER_DAY);
    let docs = tree.add(ROOT, "docs".into(), NodeKind::Folder, 4);
    tree.add(docs, "empty".into(), NodeKind::Folder, 4);
    let new = tree.add(docs, "new.pdf".into(), NodeKind::File, 30);
    tree.set_modified(new, NOW - SECONDS_PER_DAY);
    tree.add_up_sizes();
    ScanReport { tree, files: 2, folders: 3, ..ScanReport::default() }
}

fn kept(filter: Filter) -> Vec<String> {
    let filtered = filter.apply(&report(), NOW);
    let names = filtered.tree.below_root().map(|(_, node)| node.name.to_string_lossy().into_owned());
    names.collect()
}

#[test]
fn each_condition_works_alone_and_together() {
    let none = Filter::default();
    assert_eq!(kept(Filter { min_size: 50, ..none }), ["old.mp4"]);
    assert_eq!(kept(Filter { file_type: Some(FileType::Document), ..none }), ["docs", "new.pdf"]);
    assert_eq!(kept(Filter { age: Some(AgeLimit::OlderThan(500)), ..none }), ["old.mp4"]);
    assert_eq!(kept(Filter { age: Some(AgeLimit::NewerThan(500)), ..none }), ["docs", "new.pdf"]);
    let both = Filter { min_size: 50, file_type: Some(FileType::Document), age: None };
    assert!(kept(both).is_empty());
}

#[test]
fn totals_hold_only_the_accepted_files() {
    let filter = Filter { file_type: Some(FileType::Document), ..Filter::default() };
    let filtered = filter.apply(&report(), NOW);
    assert_eq!(filtered.tree.node(ROOT).size, 30);
    assert_eq!((filtered.files, filtered.folders), (1, 2));
}

#[test]
fn only_a_filter_with_a_condition_is_active() {
    assert!(!Filter::default().is_active());
    assert!(Filter { min_size: 1, ..Filter::default() }.is_active());
}
