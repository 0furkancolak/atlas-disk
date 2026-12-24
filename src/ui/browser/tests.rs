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
