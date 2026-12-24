use super::*;
use crate::tree::Tree;

/// The root holds big.bin(100), folder(50) with one file, and empty(0).
fn browser() -> Browser {
    let mut tree = Tree::new("/data".into(), 0);
    tree.add(ROOT, "big.bin".into(), NodeKind::File, 100);
    let folder = tree.add(ROOT, "folder".into(), NodeKind::Folder, 0);
    tree.add(folder, "inner".into(), NodeKind::File, 50);
    tree.add(ROOT, "empty".into(), NodeKind::Folder, 0);
    tree.add_up_sizes();
    Browser::new(ScanReport { tree, ..ScanReport::default() })
}

fn open_name(browser: &Browser) -> &str {
    browser.node(browser.folder()).name.to_str().unwrap()
}

#[test]
fn selection_stays_inside_the_list() {
    let mut browser = browser();
    browser.select(Movement::Previous);
    assert_eq!(browser.selected(), 0);
    browser.select(Movement::Next);
    assert_eq!(browser.selected(), 1);
    browser.select(Movement::PageDown);
    assert_eq!(browser.selected(), 2);
    browser.select(Movement::Next);
    assert_eq!(browser.selected(), 2);
    browser.select(Movement::First);
    assert_eq!(browser.selected(), 0);
    browser.select(Movement::Last);
    assert_eq!(browser.selected(), 2);
}

#[test]
fn opening_and_leaving_returns_to_the_same_entry() {
    let mut browser = browser();
    browser.select(Movement::Next);
    browser.open_selected();
    assert_eq!(open_name(&browser), "folder");
    assert_eq!(browser.selected(), 0);
    browser.leave_folder();
    assert_eq!(open_name(&browser), "/data");
    assert_eq!(browser.selected(), 1);
}

#[test]
fn files_cannot_be_opened_and_the_root_cannot_be_left() {
    let mut browser = browser();
    browser.open_selected();
    browser.leave_folder();
    assert_eq!(open_name(&browser), "/data");
}

#[test]
fn empty_folders_are_harmless() {
    let mut browser = browser();
    browser.select(Movement::Last);
    browser.open_selected();
    assert_eq!(open_name(&browser), "empty");
    browser.select(Movement::Next);
    browser.select(Movement::Last);
    browser.open_selected();
    assert_eq!((open_name(&browser), browser.selected()), ("empty", 0));
}

/// A report whose files are given by path. Folders appear as needed; every file has size 1.
fn report_with(files: &[&str]) -> ScanReport {
    let mut tree = Tree::new("/data".into(), 0);
    for file in files {
        let (folders, name) = file.rsplit_once('/').unwrap_or(("", file));
        let mut parent = ROOT;
        for folder in folders.split('/').filter(|folder| !folder.is_empty()) {
            let known = tree.node(parent).children.iter().copied().find(|&id| tree.node(id).name == folder);
            parent = known.unwrap_or_else(|| tree.add(parent, folder.into(), NodeKind::Folder, 0));
        }
        tree.add(parent, name.into(), NodeKind::File, 1);
    }
    tree.add_up_sizes();
    ScanReport { tree, ..ScanReport::default() }
}

fn selected_name(browser: &Browser) -> &str {
    browser.node(browser.selected_entry().unwrap()).name.to_str().unwrap()
}

#[test]
fn a_new_scan_keeps_the_open_folder_and_the_selection() {
    let mut browser = Browser::new(report_with(&["a/b/one", "a/b/two"]));
    browser.open_selected();
    browser.open_selected();
    browser.select(Movement::Last);
    assert_eq!((open_name(&browser), selected_name(&browser)), ("b", "two"));

    browser.replace_report(report_with(&["a/b/another", "a/b/one", "a/b/two", "z"]));
    assert_eq!((open_name(&browser), selected_name(&browser)), ("b", "two"));
}

#[test]
fn a_new_scan_falls_back_to_the_closest_folder_that_still_exists() {
    let mut browser = Browser::new(report_with(&["a/b/one"]));
    browser.open_selected();
    browser.open_selected();

    // "b" is a file now, so it cannot be opened.
    browser.replace_report(report_with(&["a/b"]));
    assert_eq!((open_name(&browser), browser.selected()), ("a", 0));
    browser.replace_report(report_with(&[]));
    assert_eq!((open_name(&browser), browser.selected_entry()), ("/data", None));
}

#[test]
fn showing_an_entry_opens_its_folder() {
    let mut browser = Browser::new(report_with(&["a/b/one", "a/b/two"]));
    let folder = browser.entries()[0];
    let deeper = browser.node(folder).children[0];
    let file = browser.node(deeper).children[1];
    browser.show(file);
    assert_eq!((open_name(&browser), selected_name(&browser)), ("b", "two"));
    browser.show(ROOT);
    assert_eq!(open_name(&browser), "b", "the root has no parent to open");
}
