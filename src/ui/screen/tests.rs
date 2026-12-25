use ratatui::crossterm::event::{KeyCode, KeyEvent, KeyModifiers};
use ratatui::layout::Position;

use super::*;
use crate::filetype::FileType;
use crate::tree::{NodeKind, ROOT, Tree};

const AREA: Rect = Rect::new(0, 0, 100, 20);
/// The first row of the list, on the right.
const FIRST_ROW: Position = Position::new(80, 2);
const SECOND_ROW: Position = Position::new(80, 3);

/// The root holds media(100) with film.mkv, and notes.txt(10).
fn report() -> ScanReport {
    let mut tree = Tree::new("/data".into(), 0);
    let media = tree.add(ROOT, "media".into(), NodeKind::Folder, 0);
    tree.add(media, "film.mkv".into(), NodeKind::File, 100);
    tree.add(ROOT, "notes.txt".into(), NodeKind::File, 10);
    tree.add_up_sizes();
    ScanReport { tree, ..ScanReport::default() }
}

fn screen() -> Screen {
    Screen::new(report(), Filter::default())
}

fn selected(screen: &Screen) -> &str {
    let entry = screen.browser.selected_entry().unwrap();
    screen.browser.node(entry).name.to_str().unwrap()
}

fn type_text(screen: &mut Screen, text: &str) {
    for character in text.chars() {
        let key = KeyEvent::new(KeyCode::Char(character), KeyModifiers::NONE);
        let action = screen.action_for(key).unwrap();
        assert_eq!(screen.apply(action, AREA), None, "{character} left the screen");
    }
}

#[test]
fn searching_finds_files_in_every_folder() {
    let mut screen = screen();
    type_text(&mut screen, "/film");
    assert_eq!(screen.search.as_ref().unwrap().matches.total, 1);
    screen.apply(Action::Open, AREA);
    assert!(screen.search.is_none());
    assert_eq!(selected(&screen), "film.mkv");
}

#[test]
fn letters_that_are_commands_can_be_searched_for() {
    let mut screen = screen();
    type_text(&mut screen, "/qrjk");
    assert_eq!(screen.search.as_ref().unwrap().text, "qrjk");
    screen.apply(Action::DeleteCharacter, AREA);
    assert_eq!(screen.search.as_ref().unwrap().text, "qrj");
    screen.apply(Action::EndSearch, AREA);
    assert!(screen.search.is_none());
}

#[test]
fn a_click_selects_and_a_second_click_opens() {
    let mut screen = screen();
    screen.apply(Action::Click(SECOND_ROW), AREA);
    assert_eq!(selected(&screen), "notes.txt");
    screen.apply(Action::Click(FIRST_ROW), AREA);
    assert_eq!(selected(&screen), "media");
    screen.apply(Action::Click(FIRST_ROW), AREA);
    assert_eq!(selected(&screen), "film.mkv");
}

#[test]
fn tiles_can_be_clicked_too() {
    let mut screen = screen();
    // The smaller of two tiles is at the end of the map.
    screen.apply(Action::Click(Position::new(58, 16)), AREA);
    assert_eq!(selected(&screen), "notes.txt");
    screen.apply(Action::Click(Position::new(1, 3)), AREA);
    assert_eq!(selected(&screen), "media");
}

#[test]
fn clicks_beside_everything_do_nothing() {
    let mut screen = screen();
    for position in [(0, 0), (80, 15), (99, 19), (200, 200)] {
        screen.apply(Action::Click(position.into()), AREA);
    }
    assert_eq!(selected(&screen), "media");
}

#[test]
fn matches_can_be_clicked() {
    let mut screen = screen();
    type_text(&mut screen, "/e");
    assert_eq!(screen.search.as_ref().unwrap().matches.total, 2);
    screen.apply(Action::Click(SECOND_ROW), AREA);
    screen.apply(Action::Click(SECOND_ROW), AREA);
    assert_eq!(selected(&screen), "notes.txt");
}

#[test]
fn a_filter_also_holds_after_a_new_scan() {
    let filter = Filter { file_type: Some(FileType::Video), ..Filter::default() };
    let mut screen = Screen::new(report(), filter);
    assert_eq!(screen.browser.entries().len(), 1);
    screen.replace_report(report());
    assert_eq!(screen.browser.entries().len(), 1);
}
