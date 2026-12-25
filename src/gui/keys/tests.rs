use gpui::Modifiers;

use super::*;

fn key(name: &str, typed: Option<&str>) -> Keystroke {
    let key_char = typed.map(str::to_string);
    Keystroke { modifiers: Modifiers::default(), key: name.to_string(), key_char }
}

fn browse(name: &str) -> Option<Command> {
    command_for(&key(name, None), MainModifier::Free, InputMode::Browse)
}

fn shortcut_for(name: &str) -> Option<Command> {
    command_for(&key(name, None), MainModifier::Held, InputMode::Search)
}

#[test]
fn letters_are_commands_while_browsing_and_text_while_searching() {
    let r = key("r", Some("r"));
    assert_eq!(command_for(&r, MainModifier::Free, InputMode::Browse), Some(Command::Rescan));
    let typed = command_for(&r, MainModifier::Free, InputMode::Search);
    assert_eq!(typed, Some(Command::Type("r".to_string())));
    let turkish = command_for(&key("s", Some("ş")), MainModifier::Free, InputMode::Search);
    assert_eq!(turkish, Some(Command::Type("ş".to_string())));
}

#[test]
fn the_same_keys_as_in_the_terminal_move_around() {
    assert_eq!(browse("down"), Some(Command::Select(Movement::Next)));
    assert_eq!(browse("j"), Some(Command::Select(Movement::Next)));
    assert_eq!(browse("enter"), Some(Command::Open));
    assert_eq!(browse("backspace"), Some(Command::Leave));
    assert_eq!(browse("x"), None);
}

#[test]
fn shortcuts_work_while_searching() {
    assert_eq!(shortcut_for("f"), Some(Command::StartSearch));
    assert_eq!(shortcut_for("r"), Some(Command::Rescan));
    assert_eq!(shortcut_for("o"), Some(Command::ChooseFolder));
    assert_eq!(shortcut_for("t"), Some(Command::ChangeTheme));
    let mut reveal = key("r", None);
    reveal.modifiers.shift = true;
    assert_eq!(command_for(&reveal, MainModifier::Held, InputMode::Browse), Some(Command::Reveal));
}

#[test]
fn keys_without_text_type_nothing() {
    for name in ["f5", "tab", "shift"] {
        assert_eq!(command_for(&key(name, None), MainModifier::Free, InputMode::Search), None);
    }
    assert_eq!(command_for(&key("tab", Some("\t")), MainModifier::Free, InputMode::Search), None);
}

#[test]
fn number_keys_open_the_panels() {
    assert_eq!(browse("1"), Some(Command::TogglePanel(Panel::Contents)));
    assert_eq!(browse("8"), Some(Command::TogglePanel(Panel::Filter)));
    assert_eq!((browse("0"), browse("9")), (None, None));
    let typed = command_for(&key("1", Some("1")), MainModifier::Free, InputMode::Search);
    assert_eq!(typed, Some(Command::Type("1".to_string())));
}
