use super::*;

fn press(code: KeyCode, modifiers: KeyModifiers) -> Option<Action> {
    action_for(KeyEvent::new(code, modifiers))
}

#[test]
fn quits_with_q_escape_and_control_c() {
    assert_eq!(press(KeyCode::Char('q'), KeyModifiers::NONE), Some(Action::Quit));
    assert_eq!(press(KeyCode::Esc, KeyModifiers::NONE), Some(Action::Quit));
    assert_eq!(press(KeyCode::Char('c'), KeyModifiers::CONTROL), Some(Action::Quit));
}

#[test]
fn ignores_other_keys() {
    assert_eq!(press(KeyCode::Char('c'), KeyModifiers::NONE), None);
    assert_eq!(press(KeyCode::Char('j'), KeyModifiers::CONTROL), None);
    assert_eq!(press(KeyCode::Delete, KeyModifiers::NONE), None);
}

#[test]
fn arrows_move_and_open() {
    assert_eq!(press(KeyCode::Down, KeyModifiers::NONE), Some(Action::Select(Movement::Next)));
    assert_eq!(press(KeyCode::Right, KeyModifiers::NONE), Some(Action::Open));
    assert_eq!(press(KeyCode::Left, KeyModifiers::NONE), Some(Action::Leave));
}

#[test]
fn r_scans_again_but_control_r_does_not() {
    assert_eq!(press(KeyCode::Char('r'), KeyModifiers::NONE), Some(Action::Rescan));
    assert_eq!(press(KeyCode::Char('r'), KeyModifiers::CONTROL), None);
}

#[test]
fn letters_are_text_while_searching_but_control_c_still_quits() {
    let search = |code, modifiers| search_action_for(KeyEvent::new(code, modifiers));
    assert_eq!(search(KeyCode::Char('q'), KeyModifiers::NONE), Some(Action::Type('q')));
    assert_eq!(search(KeyCode::Char('Ş'), KeyModifiers::SHIFT), Some(Action::Type('Ş')));
    assert_eq!(search(KeyCode::Char('c'), KeyModifiers::CONTROL), Some(Action::Quit));
    assert_eq!(search(KeyCode::Char('x'), KeyModifiers::CONTROL), None);
    assert_eq!(search(KeyCode::Esc, KeyModifiers::NONE), Some(Action::EndSearch));
    assert_eq!(search(KeyCode::Down, KeyModifiers::NONE), Some(Action::Select(Movement::Next)));
}

#[test]
fn the_mouse_clicks_scrolls_and_goes_back() {
    let mouse =
        |kind| action_for_mouse(MouseEvent { kind, column: 3, row: 4, modifiers: KeyModifiers::NONE });
    let click = mouse(MouseEventKind::Down(MouseButton::Left));
    assert_eq!(click, Some(Action::Click(Position::new(3, 4))));
    assert_eq!(mouse(MouseEventKind::Down(MouseButton::Right)), Some(Action::Leave));
    assert_eq!(mouse(MouseEventKind::ScrollDown), Some(Action::ScrollDown));
    assert_eq!(mouse(MouseEventKind::Moved), None);
}
