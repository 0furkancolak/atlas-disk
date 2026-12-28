use gpui::Modifiers;

use super::*;

fn key(name: &str, typed: Option<&str>) -> Keystroke {
    let key_char = typed.map(str::to_string);
    Keystroke { modifiers: Modifiers::default(), key: name.to_string(), key_char }
}

fn browse(name: &str) -> Option<Command> {
    command_for(&key(name, None), InputMode::Browse)
}

/// The command of a key that is pressed together with the main modifier.
fn shortcut_for(name: &str, modifiers: Modifiers) -> Option<Command> {
    let pressed = Keystroke { modifiers, ..key(name, None) };
    let is_pressed = |binding: &'static str| Keystroke::parse(binding).unwrap() == pressed;
    shortcuts().into_iter().find(|(binding, _)| is_pressed(binding)).map(|(_, command)| command)
}

fn main_modifier() -> Modifiers {
    let is_mac = cfg!(target_os = "macos");
    Modifiers { platform: is_mac, control: !is_mac, ..Modifiers::default() }
}

#[test]
fn letters_are_commands_while_browsing_and_text_while_searching() {
    let r = key("r", Some("r"));
    assert_eq!(command_for(&r, InputMode::Browse), Some(Command::Rescan));
    let typed = command_for(&r, InputMode::Search);
    assert_eq!(typed, Some(Command::Type("r".to_string())));
    let turkish = command_for(&key("s", Some("ş")), InputMode::Search);
    assert_eq!(turkish, Some(Command::Type("ş".to_string())));
}

#[test]
fn the_same_keys_as_in_the_terminal_move_around() {
    assert_eq!(browse("down"), Some(Command::Select(Movement::Next)));
    assert_eq!(browse("j"), Some(Command::Select(Movement::Next)));
    assert_eq!(browse("enter"), Some(Command::Open));
    assert_eq!(browse("backspace"), Some(Command::Leave));
    assert_eq!(browse("space"), Some(Command::ToggleMark));
    assert_eq!(browse("x"), None);
}

#[test]
fn shortcuts_have_the_same_keys_in_menus_and_bindings() {
    let shortcut = |name| shortcut_for(name, main_modifier());
    let shifted = |name| shortcut_for(name, Modifiers { shift: true, ..main_modifier() });
    assert_eq!(shortcut("f"), Some(Command::StartSearch));
    assert_eq!(shortcut("r"), Some(Command::Rescan));
    assert_eq!(shifted("r"), Some(Command::Reveal));
    assert_eq!(shortcut("o"), Some(Command::ChooseFolder));
    assert_eq!(shifted("o"), Some(Command::OpenScan));
    assert_eq!(shortcut("s"), Some(Command::SaveScan));
    assert_eq!(shortcut("d"), Some(Command::CompareWithScan));
    assert_eq!(shortcut("backspace"), Some(Command::MoveToTrash));
    assert_eq!(shortcut("e"), Some(Command::ExportCsv));
    assert_eq!(shortcut("t"), Some(Command::ChangeTheme));
    assert_eq!(shortcut("v"), Some(Command::Paste));
    assert_eq!(shortcut("up"), Some(Command::Leave));
    assert_eq!(shortcut("down"), Some(Command::Open));
    assert_eq!(shortcut("x"), None);
}

#[test]
fn letters_with_the_main_modifier_are_never_typed() {
    let pressed = Keystroke { modifiers: main_modifier(), ..key("r", Some("r")) };
    assert_eq!(command_for(&pressed, InputMode::Search), None);
    assert_eq!(command_for(&pressed, InputMode::Browse), None);
}

#[test]
fn shortcuts_are_written_as_the_system_does() {
    let (plain, shifted) = (shortcut_label(&Command::ChooseFolder), shortcut_label(&Command::OpenScan));
    if cfg!(target_os = "macos") {
        assert_eq!((plain.as_str(), shifted.as_str()), ("⌘O", "⇧⌘O"));
    } else {
        assert_eq!((plain.as_str(), shifted.as_str()), ("Ctrl+O", "Ctrl+Shift+O"));
    }
}

#[test]
fn keys_without_text_type_nothing() {
    for name in ["f5", "tab", "shift"] {
        assert_eq!(command_for(&key(name, None), InputMode::Search), None);
    }
    assert_eq!(command_for(&key("tab", Some("\t")), InputMode::Search), None);
}

#[test]
fn number_keys_open_the_panels() {
    assert_eq!(browse("1"), Some(Command::TogglePanel(Panel::Contents)));
    assert_eq!(browse("8"), Some(Command::TogglePanel(Panel::Filter)));
    assert_eq!((browse("0"), browse("9")), (None, None));
    let typed = command_for(&key("1", Some("1")), InputMode::Search);
    assert_eq!(typed, Some(Command::Type("1".to_string())));
}

#[test]
fn only_commands_that_bring_a_result_work_without_one() {
    for command in [Command::StartSearch, Command::SaveScan, Command::CompareWithScan, Command::Reveal] {
        assert!(command.needs_result(), "{command:?}");
    }
    for command in [Command::ChooseFolder, Command::OpenScan] {
        assert!(!command.needs_result(), "{command:?}");
    }
}

#[test]
fn commands_without_a_shortcut_show_none() {
    assert_eq!(shortcut_label(&Command::LookForUpdate), "");
}
