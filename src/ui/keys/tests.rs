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
