//! Finds files and folders by name.

use std::cmp::Reverse;

use crate::tree::{NodeId, Tree};

/// More matches than this are counted but not listed.
pub const MAX_LISTED: usize = 1000;

#[derive(Debug, Default, PartialEq, Eq)]
pub struct Matches {
    /// Largest first.
    pub listed: Vec<NodeId>,
    pub total: usize,
}

/// Finds every name that contains `text`. Ignores case and accents, so "sarki" finds "Şarkı".
pub fn find(tree: &Tree, text: &str) -> Matches {
    let wanted = fold(text.trim());
    if wanted.is_empty() {
        return Matches::default();
    }
    let is_match = |name: &std::ffi::OsStr| fold(&name.to_string_lossy()).contains(&wanted);
    let mut listed: Vec<NodeId> =
        tree.below_root().filter(|(_, node)| is_match(&node.name)).map(|(id, _)| id).collect();
    let total = listed.len();
    listed.sort_by_key(|&id| Reverse(tree.node(id).size));
    listed.truncate(MAX_LISTED);
    Matches { listed, total }
}

fn fold(text: &str) -> String {
    text.chars().flat_map(char::to_lowercase).filter(|c| !is_combining_mark(*c)).map(without_accent).collect()
}

/// macOS may store "ş" as "s" followed by a combining cedilla.
fn is_combining_mark(character: char) -> bool {
    ('\u{300}'..='\u{36f}').contains(&character)
}

/// Covers the accents of Turkish and the common ones of Western Europe.
fn without_accent(character: char) -> char {
    match character {
        'à'..='å' => 'a',
        'ç' => 'c',
        'è'..='ë' => 'e',
        'ğ' => 'g',
        'ì'..='ï' | 'ı' => 'i',
        'ñ' => 'n',
        'ò'..='ö' => 'o',
        'ş' => 's',
        'ù'..='ü' => 'u',
        _ => character,
    }
}

#[cfg(test)]
mod tests;
