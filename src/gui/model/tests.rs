use std::fs;
use std::path::Path;

use tempfile::TempDir;

use super::*;
use crate::gui::search;
use crate::scan::Filesystems;

fn target(root: &Path) -> Target {
    Target { root: root.to_path_buf(), filesystems: Filesystems::RootOnly }
}

/// Holds large/inner.bin, large/note.txt and note.txt.
fn sample_folder() -> TempDir {
    let root = TempDir::new().unwrap();
    fs::create_dir(root.path().join("large")).unwrap();
    fs::write(root.path().join("large/inner.bin"), vec![7; 900_000]).unwrap();
    fs::write(root.path().join("large/note.txt"), vec![7; 90_000]).unwrap();
    fs::write(root.path().join("note.txt"), vec![7; 9_000]).unwrap();
    root
}

fn complete(model: &mut Model, started: Option<StartedScan>) {
    let StartedScan { number, scan } = started.unwrap();
    model.finish_scan(number, scan.finish());
}

fn scanned(root: &Path) -> Model {
    let mut model = Model::new(target(root));
    let started = model.rescan();
    complete(&mut model, started);
    model
}

fn search_for(model: &mut Model, text: &str) {
    model.start_search();
    model.type_text(text);
    let report = Arc::clone(model.browser().unwrap().report());
    let matches = search::find(&report.tree, model.search_text().unwrap());
    let text = model.search_text().unwrap().to_string();
    model.set_matches(&report, &text, matches);
}

fn name(model: &Model, node: NodeId) -> String {
    model.browser().unwrap().node(node).name.to_string_lossy().into_owned()
}

fn row_names(model: &Model) -> Vec<String> {
    model.rows().iter().map(|&row| name(model, row)).collect()
}

fn open_folder_name(model: &Model) -> String {
    let path = model.browser().unwrap().report().tree.path(model.browser().unwrap().folder());
    path.file_name().unwrap().to_string_lossy().into_owned()
}

#[test]
fn a_finished_scan_is_shown() {
    let root = sample_folder();
    let mut model = Model::new(target(root.path()));
    assert!(model.rows().is_empty());
    let started = model.rescan();
    assert!(model.progress().is_some());
    complete(&mut model, started);
    assert!(model.progress().is_none());
    assert_eq!(row_names(&model), ["large", "note.txt"]);
}

#[test]
fn a_cancelled_scan_changes_nothing_even_if_it_finishes_later() {
    let root = sample_folder();
    let mut model = scanned(root.path());
    fs::write(root.path().join("new"), "x").unwrap();
    let StartedScan { number, scan } = model.rescan().unwrap();
    let report = scan.finish();
    model.cancel_scan();

    assert!(model.finish_scan(number, report).is_none());
    assert_eq!(row_names(&model), ["large", "note.txt"]);
    assert_eq!(model.notice.as_deref(), Some(CANCELLED));
}

#[test]
fn a_second_scan_replaces_the_first() {
    let root = sample_folder();
    let mut model = Model::new(target(root.path()));
    let first = model.rescan().unwrap();
    let second = model.rescan().unwrap();
    assert!(!model.is_running(first.number) && model.is_running(second.number));
    model.finish_scan(first.number, first.scan.finish());
    assert!(model.browser().is_none());
    complete(&mut model, Some(second));
    assert!(model.browser().is_some());
}

#[test]
fn scanning_again_keeps_the_position_but_another_folder_starts_at_its_root() {
    let (root, other) = (sample_folder(), sample_folder());
    let mut model = scanned(root.path());
    model.open_selected();
    assert_eq!(open_folder_name(&model), "large");

    let started = model.rescan();
    complete(&mut model, started);
    assert_eq!(open_folder_name(&model), "large");

    let started = model.scan_folder(other.path().to_path_buf());
    assert_eq!(model.root(), other.path());
    complete(&mut model, started);
    assert_eq!(row_names(&model), ["large", "note.txt"]);
}

#[test]
fn cancelling_the_scan_of_another_folder_goes_back_to_the_shown_one() {
    let (root, other) = (sample_folder(), sample_folder());
    let mut model = scanned(root.path());
    model.scan_folder(other.path().to_path_buf()).unwrap();
    model.cancel_scan();
    assert_eq!(model.root(), root.path());
}

#[test]
fn a_folder_that_cannot_be_scanned_leaves_a_notice() {
    let root = sample_folder();
    let mut model = scanned(root.path());
    assert!(model.scan_folder(root.path().join("missing")).is_none());
    assert!(model.notice.as_ref().unwrap().contains("missing"));
    assert_eq!(row_names(&model), ["large", "note.txt"]);
}

#[test]
fn search_lists_matches_and_opening_one_shows_it_in_its_folder() {
    let root = sample_folder();
    let mut model = scanned(root.path());
    search_for(&mut model, "note");
    assert_eq!(row_names(&model), ["note.txt", "note.txt"]);
    assert_eq!(model.input_mode(), InputMode::Search);

    model.open_selected();
    assert_eq!(model.input_mode(), InputMode::Browse);
    assert_eq!(open_folder_name(&model), "large");
    assert_eq!(name(&model, model.selected_node().unwrap()), "note.txt");
}

#[test]
fn an_empty_search_shows_the_open_folder() {
    let root = sample_folder();
    let mut model = scanned(root.path());
    search_for(&mut model, "n");
    model.delete_character();
    let report = Arc::clone(model.browser().unwrap().report());
    model.set_matches(&report, "", search::Matches::default());
    assert_eq!(row_names(&model), ["large", "note.txt"]);
    model.end_search();
    assert_eq!(model.search_text(), None);
}

#[test]
fn late_matches_are_ignored() {
    let root = sample_folder();
    let mut model = scanned(root.path());
    let old = Arc::clone(model.browser().unwrap().report());
    model.start_search();
    model.type_text("no");
    model.set_matches(&old, "n", search::find(&old.tree, "n"));
    assert!(model.matches().is_none(), "matches for an earlier text");

    let started = model.rescan();
    complete(&mut model, started);
    model.set_matches(&old, "no", search::find(&old.tree, "no"));
    assert!(model.matches().is_none(), "matches in an earlier tree");
}

#[test]
fn a_new_scan_drops_everything_that_points_into_the_old_tree() {
    let root = sample_folder();
    let mut model = scanned(root.path());
    search_for(&mut model, "inner");
    model.hovered = model.selected_node();
    fs::remove_dir_all(root.path().join("large")).unwrap();
    let started = model.rescan();
    complete(&mut model, started);
    assert_eq!(model.hovered, None);
    assert_eq!(row_names(&model), ["note.txt"]);
    assert_eq!(model.search_text(), Some("inner"));
}

#[test]
fn selection_moves_in_the_visible_list() {
    let root = sample_folder();
    let mut model = scanned(root.path());
    model.select(Movement::Last);
    assert_eq!(model.selected_row(), 1);
    search_for(&mut model, "note");
    assert_eq!(model.selected_row(), 0);
    model.select(Movement::Next);
    assert_eq!(model.selected_row(), 1);
    model.select_row(99);
    assert_eq!(model.selected_row(), 1);
}
