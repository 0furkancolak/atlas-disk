//! Turns sizes, shares and file names into text that is safe to print.

use std::ffi::OsStr;

use crate::tree::{Node, NodeKind};

const UNITS: [&str; 6] = ["KiB", "MiB", "GiB", "TiB", "PiB", "EiB"];
const UNIT_STEP: f64 = 1024.0;
/// From here on, one decimal would round up to "1024.0", so the next unit is used.
const LARGEST_SHOWN: f64 = 1023.95;

pub fn size(bytes: u64) -> String {
    if bytes < 1024 {
        return format!("{bytes} B");
    }
    let mut value = bytes as f64 / UNIT_STEP;
    let mut unit = 0;
    while value >= LARGEST_SHOWN && unit + 1 < UNITS.len() {
        value /= UNIT_STEP;
        unit += 1;
    }
    format!("{value:.1} {}", UNITS[unit])
}

/// A change of a size, with its sign.
pub fn difference(bytes: i128) -> String {
    let sign = if bytes < 0 { "-" } else { "+" };
    let amount = u64::try_from(bytes.unsigned_abs()).unwrap_or(u64::MAX);
    format!("{sign}{}", size(amount))
}

pub fn percent(part: u64, whole: u64) -> String {
    let share = if whole == 0 { 0.0 } else { part as f64 / whole as f64 };
    format!("{:.1}%", share * 100.0)
}

/// A count with its noun, such as "1 folder" or "2 folders".
pub fn count(number: usize, noun: &str) -> String {
    let plural = if number == 1 { "" } else { "s" };
    format!("{number} {noun}{plural}")
}

/// "1 entry" or "2 entries".
pub fn entries(number: usize) -> String {
    if number == 1 { "1 entry".to_string() } else { format!("{number} entries") }
}

/// File names may hold escape sequences or line breaks that would disturb the terminal.
pub fn clean_name(name: &OsStr) -> String {
    let replace_control = |c: char| if c.is_control() { char::REPLACEMENT_CHARACTER } else { c };
    name.to_string_lossy().chars().map(replace_control).collect()
}

/// The name as the lists show it: folders end with a slash.
pub fn label(node: &Node) -> String {
    let name = clean_name(&node.name);
    match node.kind {
        NodeKind::Folder => format!("{name}/"),
        NodeKind::File => name,
        NodeKind::ExtraHardLink => format!("{name} (hard link)"),
    }
}

#[cfg(test)]
mod tests;
