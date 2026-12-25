//! Which key does what.

use ratatui::crossterm::event::{
    KeyCode, KeyEvent, KeyEventKind, KeyModifiers, MouseButton, MouseEvent, MouseEventKind,
};
use ratatui::layout::Position;

use crate::browser::Movement;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Action {
    Quit,
    Select(Movement),
    Open,
    Leave,
    Rescan,
    StartSearch,
    EndSearch,
    Type(char),
    DeleteCharacter,
    Click(Position),
    ScrollUp,
    ScrollDown,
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
        KeyCode::Char('r') => Some(Action::Rescan),
        KeyCode::Char('/') => Some(Action::StartSearch),
        _ => None,
    }
}

/// While a search is open, letters belong to its text.
pub fn search_action_for(key: KeyEvent) -> Option<Action> {
    let is_typed = !key.modifiers.intersects(KeyModifiers::CONTROL | KeyModifiers::ALT);
    match key.code {
        _ if key.kind == KeyEventKind::Release => None,
        KeyCode::Esc => Some(Action::EndSearch),
        KeyCode::Enter => Some(Action::Open),
        KeyCode::Backspace => Some(Action::DeleteCharacter),
        KeyCode::Char(character) if is_typed => Some(Action::Type(character)),
        KeyCode::Char('c') => action_for(key),
        KeyCode::Up | KeyCode::Down | KeyCode::PageUp | KeyCode::PageDown | KeyCode::Home | KeyCode::End => {
            action_for(key)
        }
        _ => None,
    }
}

pub fn action_for_mouse(event: MouseEvent) -> Option<Action> {
    match event.kind {
        MouseEventKind::Down(MouseButton::Left) => {
            Some(Action::Click(Position::new(event.column, event.row)))
        }
        MouseEventKind::Down(MouseButton::Right) => Some(Action::Leave),
        MouseEventKind::ScrollUp => Some(Action::ScrollUp),
        MouseEventKind::ScrollDown => Some(Action::ScrollDown),
        _ => None,
    }
}

#[cfg(test)]
mod tests;
