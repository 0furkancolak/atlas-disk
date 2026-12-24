//! Which key does what in the window.

use gpui::Keystroke;

use crate::browser::Movement;

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Command {
    Select(Movement),
    Open,
    Leave,
    Rescan,
    ChooseFolder,
    Reveal,
    ChangeTheme,
    StartSearch,
    /// Ends the search, or cancels the scan when there is no search.
    Cancel,
    CancelScan,
    Type(String),
    DeleteCharacter,
    Paste,
}

/// Whether the main modifier is held: Command on macOS, Control elsewhere.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum MainModifier {
    Held,
    Free,
}

/// How a shortcut with the main modifier is written on this system.
pub fn shortcut_label(key: &str) -> String {
    if cfg!(target_os = "macos") { format!("⌘{key}") } else { format!("Ctrl+{key}") }
}

/// Where typed letters go.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum InputMode {
    Browse,
    Search,
}

pub fn command_for(key: &Keystroke, main: MainModifier, mode: InputMode) -> Option<Command> {
    if main == MainModifier::Held {
        return shortcut(key);
    }
    if key.modifiers.control || key.modifiers.platform {
        return None;
    }
    movement(key).map(Command::Select).or_else(|| match mode {
        InputMode::Browse => browse_command(key),
        InputMode::Search => search_command(key),
    })
}

fn shortcut(key: &Keystroke) -> Option<Command> {
    match key.key.as_str() {
        "f" => Some(Command::StartSearch),
        "o" => Some(Command::ChooseFolder),
        "r" if key.modifiers.shift => Some(Command::Reveal),
        "r" => Some(Command::Rescan),
        "t" => Some(Command::ChangeTheme),
        "v" => Some(Command::Paste),
        "up" => Some(Command::Leave),
        "down" => Some(Command::Open),
        _ => None,
    }
}

fn movement(key: &Keystroke) -> Option<Movement> {
    match key.key.as_str() {
        "up" => Some(Movement::Previous),
        "down" => Some(Movement::Next),
        "pageup" => Some(Movement::PageUp),
        "pagedown" => Some(Movement::PageDown),
        "home" => Some(Movement::First),
        "end" => Some(Movement::Last),
        _ => None,
    }
}

fn browse_command(key: &Keystroke) -> Option<Command> {
    match key.key.as_str() {
        "enter" | "right" | "l" => Some(Command::Open),
        "backspace" | "left" | "h" => Some(Command::Leave),
        "k" => Some(Command::Select(Movement::Previous)),
        "j" => Some(Command::Select(Movement::Next)),
        "r" => Some(Command::Rescan),
        "/" => Some(Command::StartSearch),
        "escape" => Some(Command::Cancel),
        _ => None,
    }
}

fn search_command(key: &Keystroke) -> Option<Command> {
    match key.key.as_str() {
        "enter" => Some(Command::Open),
        "backspace" => Some(Command::DeleteCharacter),
        "escape" => Some(Command::Cancel),
        _ => {
            let typed = key.key_char.as_ref().filter(|text| !text.contains(char::is_control))?;
            Some(Command::Type(typed.clone()))
        }
    }
}

#[cfg(test)]
mod tests;
