use std::fs;
use std::path::Path;

use tempfile::TempDir;

use super::*;
use crate::date;
use crate::filetype::FileType;
use crate::gui::duplicate_search::Row;
use crate::scan::Filesystems;
use crate::search;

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
    let prepared = model.request_for(Arc::new(scan.finish())).prepare(date::now());
    model.finish_scan(number, prepared);
}

fn scanned(root: &Path) -> Model {
    let mut model = Model::new(Some(target(root)), Filter::default());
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
    (0..model.row_count()).filter_map(|row| Some(name(model, model.node_at(row)?))).collect()
}

fn open_folder_name(model: &Model) -> String {
    let path = model.browser().unwrap().report().tree.path(model.browser().unwrap().folder());
    path.file_name().unwrap().to_string_lossy().into_owned()
}

#[test]
fn a_finished_scan_is_shown() {
    let root = sample_folder();
    let mut model = Model::new(Some(target(root.path())), Filter::default());
    assert_eq!(model.row_count(), 0);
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
    let report = model.request_for(Arc::new(scan.finish())).prepare(date::now());
    model.cancel_scan();

    assert!(model.finish_scan(number, report).is_none());
    assert_eq!(row_names(&model), ["large", "note.txt"]);
    assert_eq!(model.notice.unwrap().text, CANCELLED);
}

#[test]
fn a_second_scan_replaces_the_first() {
    let root = sample_folder();
    let mut model = Model::new(Some(target(root.path())), Filter::default());
    let first = model.rescan().unwrap();
    let second = model.rescan().unwrap();
    assert!(!model.is_running(first.number) && model.is_running(second.number));
    let late = model.request_for(Arc::new(first.scan.finish())).prepare(date::now());
    assert!(model.finish_scan(first.number, late).is_none());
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
    assert_eq!(model.root().unwrap(), other.path());
    complete(&mut model, started);
    assert_eq!(row_names(&model), ["large", "note.txt"]);
}

#[test]
fn cancelling_the_scan_of_another_folder_goes_back_to_the_shown_one() {
    let (root, other) = (sample_folder(), sample_folder());
    let mut model = scanned(root.path());
    model.scan_folder(other.path().to_path_buf()).unwrap();
    model.cancel_scan();
    assert_eq!(model.root().unwrap(), root.path());
}

#[test]
fn a_folder_that_cannot_be_scanned_leaves_a_notice() {
    let root = sample_folder();
    let mut model = scanned(root.path());
    assert!(model.scan_folder(root.path().join("missing")).is_none());
    assert!(model.notice.as_ref().unwrap().text.contains("missing"));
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

fn prepare_again(model: &mut Model) {
    let prepared = model.request_again().unwrap().prepare(date::now());
    model.show_again(prepared);
}

#[test]
fn a_filter_limits_what_is_shown_and_can_be_taken_back() {
    let root = sample_folder();
    let mut model = scanned(root.path());
    let documents = Filter { file_type: Some(FileType::Document), ..Filter::default() };
    assert!(model.set_filter(documents));
    assert!(!model.set_filter(documents));
    prepare_again(&mut model);
    model.open_panel(Panel::Files);
    assert_eq!(row_names(&model), ["note.txt", "note.txt"]);
    model.open_panel(Panel::Types);
    assert_eq!(model.row_count(), 2, "all types stay visible, so that another one can be chosen");

    model.set_filter(Filter::default());
    prepare_again(&mut model);
    model.open_panel(Panel::Files);
    assert_eq!(model.row_count(), 3);
}

#[test]
fn a_result_for_an_earlier_filter_is_ignored() {
    let root = sample_folder();
    let mut model = scanned(root.path());
    let late = model.request_again().unwrap().prepare(date::now());
    model.set_filter(Filter { min_size: 1 << 40, ..Filter::default() });
    assert!(model.show_again(late).is_none());
}

#[test]
fn rows_of_a_panel_are_shown_in_their_folder() {
    let root = sample_folder();
    let mut model = scanned(root.path());
    model.toggle_panel(Panel::Files);
    assert_eq!(row_names(&model), ["inner.bin", "note.txt", "note.txt"]);
    model.select(Movement::Next);
    model.open_selected();
    assert_eq!(open_folder_name(&model), "large");
    assert_eq!((model.panel(), model.selected_row()), (Some(Panel::Files), 1));

    model.toggle_panel(Panel::Files);
    assert_eq!(model.panel(), None);
    assert_eq!(name(&model, model.selected_node().unwrap()), "note.txt");
}

#[test]
fn a_comparison_lists_what_grew() {
    let root = sample_folder();
    let mut model = scanned(root.path());
    let (report, target) = model.full_scan().unwrap();
    let saved = root.path().join("scan");
    crate::snapshot::save(&saved, &target, &report, 0).unwrap();
    let earlier = crate::snapshot::open(&saved).unwrap();
    fs::remove_file(&saved).unwrap();

    fs::write(root.path().join("large/new.bin"), vec![7; 50_000]).unwrap();
    let started = model.rescan();
    complete(&mut model, started);
    model.compare_with(earlier);
    prepare_again(&mut model);
    assert_eq!(row_names(&model), ["new.bin"]);
    model.stop_comparing();
    assert_eq!(model.row_count(), 0);
}

#[test]
fn duplicates_are_listed_below_a_heading_and_forgotten_after_a_change() {
    let root = sample_folder();
    for file in ["one", "large/two"] {
        fs::write(root.path().join(file), vec![7; 2_000_000]).unwrap();
    }
    let mut model = scanned(root.path());
    let control = model.duplicates.start();
    let report = Arc::clone(model.browser().unwrap().report());
    let found = crate::duplicates::find(&report.tree, &control);
    model.duplicates.finish(&control, found);
    model.open_panel(Panel::Duplicates);
    assert!(matches!(model.duplicates.rows()[0], Row::Heading { copies: 2, .. }));
    assert_eq!(model.row_count(), 3);
    assert_eq!(model.selected_node(), None);

    let started = model.rescan();
    complete(&mut model, started);
    assert_eq!(model.row_count(), 0);
}

#[test]
fn nothing_is_scanned_until_a_folder_is_chosen() {
    let root = sample_folder();
    let mut model = Model::new(None, Filter::default());
    assert!(model.rescan().is_none());
    assert!(model.root().is_none() && model.notice.is_none());

    model.scan_folder(root.path().to_path_buf()).unwrap();
    model.cancel_scan();
    let started = model.rescan();
    complete(&mut model, started);
    assert_eq!(row_names(&model), ["large", "note.txt"]);
}

/// Holds a project with a folder that cargo creates again, and a node_modules of unknown origin.
/// The folder stands for the home folder, because the temporary one is a part of the system.
fn cleanup_model() -> (TempDir, Model) {
    // A hidden folder, which is the default, would look like the folder of a program.
    let root = tempfile::Builder::new().prefix("atlas").tempdir().unwrap();
    for folder in ["tool/target", "other/node_modules"] {
        fs::create_dir_all(root.path().join(folder)).unwrap();
        fs::write(root.path().join(folder).join("x"), vec![7; 2_000_000]).unwrap();
    }
    fs::write(root.path().join("tool/Cargo.toml"), "x").unwrap();
    let mut model = scanned(root.path());
    let shown = model.shown.as_mut().unwrap();
    let found = cleanup::find(&shown.full.tree, Some(&root.path().canonicalize().unwrap()));
    let mut insights = Insights::new(&shown.full.tree, date::now());
    insights.cleanup = found.into_iter().map(CleanupRow::Entry).collect();
    shown.insights = Arc::new(insights);
    model.open_panel(Panel::Cleanup);
    (root, model)
}

#[test]
fn only_safe_entries_are_ticked_together() {
    let (_root, mut model) = cleanup_model();
    assert_eq!(row_names(&model), ["target", "node_modules"]);
    model.mark_all_safe();
    let marked = |model: &Model| [0, 1].map(|row| model.is_marked(model.node_at(row).unwrap()));
    assert_eq!(marked(&model), [true, false]);
    model.toggle_mark(1);
    assert_eq!(model.marked_total().0, 2);
    model.mark_all_safe();
    assert_eq!(marked(&model), [false, true]);
}

#[test]
fn nothing_goes_while_the_list_may_be_incomplete_or_old() {
    let (_root, mut model) = cleanup_model();
    let refusal = |model: &Model| model.entries_for_trash().unwrap_err();

    model.filter.min_size = 1;
    assert!(refusal(&model).contains("filter"));
    model.filter = Filter::default();
    model.saved_at = Some(0);
    assert!(refusal(&model).contains("saved scan"));
    model.saved_at = None;
    model.trash_job = TrashJob::Busy;
    assert!(refusal(&model).contains("already"));
    model.trash_job = TrashJob::Idle;
    let _started = model.rescan();
    assert!(refusal(&model).contains("Wait"));
}

#[test]
fn a_move_is_followed_by_a_new_scan_and_keeps_its_message() {
    let (_root, mut model) = cleanup_model();
    model.mark_all_safe();
    let outcome = trash::Outcome { moved: 1, bytes: 1024, problems: vec!["x: in use".to_string()] };
    let started = model.finish_trash(&outcome);
    assert!(started.is_some());
    complete(&mut model, started);
    assert_eq!(model.marked_total(), (0, 0));
    let notice = model.notice.take().unwrap();
    assert_eq!(notice.kind, NoticeKind::Problem);
    assert!(notice.text.contains("Moved 1 entry") && notice.text.contains("x: in use"), "{}", notice.text);

    assert!(model.finish_trash(&trash::Outcome::default()).is_none(), "nothing changed on the disk");
}
