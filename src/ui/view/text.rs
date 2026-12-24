//! Fits text into a number of terminal columns.

use ratatui::style::Style;
use ratatui::text::Span;

const ELLIPSIS: &str = "…";

pub fn width(text: &str) -> usize {
    Span::raw(text).width()
}

/// Cuts text that is too wide and marks the cut with an ellipsis.
pub fn shorten(text: &str, columns: usize) -> String {
    if width(text) <= columns {
        return text.to_string();
    }
    if columns == 0 {
        return String::new();
    }
    let start = wrap(text, columns - 1).into_iter().next().unwrap_or_default();
    start + ELLIPSIS
}

/// Breaks text into lines at any character, because file names rarely have spaces.
/// Characters wider than a whole line are left out.
pub fn wrap(text: &str, columns: usize) -> Vec<String> {
    let mut lines = vec![String::new()];
    let mut used = 0;
    for character in Span::raw(text).styled_graphemes(Style::new()) {
        let needed = width(character.symbol);
        if needed > columns {
            continue;
        }
        if used + needed > columns {
            lines.push(String::new());
            used = 0;
        }
        used += needed;
        if let Some(line) = lines.last_mut() {
            line.push_str(character.symbol);
        }
    }
    lines
}

/// Like `wrap`, but marks the end when the text needs more than `max_lines`.
pub fn wrap_at_most(text: &str, columns: usize, max_lines: usize) -> Vec<String> {
    let mut lines = wrap(text, columns);
    if lines.len() > max_lines {
        lines.truncate(max_lines);
        if let Some(last) = lines.last_mut() {
            // The mark makes a full line too wide, which cuts it one column earlier.
            *last = shorten(&format!("{last}{ELLIPSIS}"), columns);
        }
    }
    lines
}

#[cfg(test)]
mod tests;
