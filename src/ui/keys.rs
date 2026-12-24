//! Which key does what.

use ratatui::crossterm::event::{KeyCode, KeyEvent, KeyEventKind, KeyModifiers};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Action {
    Quit,
    Select(Movement),
    Open,
    Leave,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Movement {
    Previous,
    Next,
    PageUp,
    PageDown,
    First,
    Last,
}

pub fn action_for(key: KeyEvent) -> Option<Action> {
    if key.kind == KeyEventKind::Release {
        return None;
    }
    if key.modifiers.contains(KeyModifiers::CONTROL) {
        return (key.code == KeyCode::Char('c')).then_some(Action::Quit);
    }
    match key.code {
        KeyCode::Char('q') | KeyCode::Esc => Some(Action::Quit),
        KeyCode::Up | KeyCode::Char('k') => Some(Action::Select(Movement::Previous)),
        KeyCode::Down | KeyCode::Char('j') => Some(Action::Select(Movement::Next)),
        KeyCode::PageUp => Some(Action::Select(Movement::PageUp)),
        KeyCode::PageDown => Some(Action::Select(Movement::PageDown)),
        KeyCode::Home => Some(Action::Select(Movement::First)),
        KeyCode::End => Some(Action::Select(Movement::Last)),
        KeyCode::Enter | KeyCode::Right | KeyCode::Char('l') => Some(Action::Open),
        KeyCode::Backspace | KeyCode::Left | KeyCode::Char('h') => Some(Action::Leave),
        _ => None,
    }
}

#[cfg(test)]
mod tests;
