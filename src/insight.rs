//! Answers about a whole scan: which types and which files.

use std::cmp::Reverse;

use crate::date;
use crate::filetype::FileType;
use crate::tree::{Node, NodeId, NodeKind, Tree};

/// Files that nobody changed for this many days are old.
pub const OLD_AFTER_DAYS: u32 = 365;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct TypeTotal {
    pub file_type: FileType,
    pub files: usize,
    pub bytes: u64,
}

/// How much each type takes up, largest first. Types without files are left out.
pub fn type_totals(tree: &Tree) -> Vec<TypeTotal> {
    let mut totals = FileType::ALL.map(|file_type| TypeTotal { file_type, files: 0, bytes: 0 });
    for (_, node) in files(tree) {
        let total = &mut totals[FileType::of(&node.name) as usize];
        total.files += 1;
        total.bytes = total.bytes.saturating_add(node.size);
    }
    let mut found: Vec<TypeTotal> = totals.into_iter().filter(|total| total.files > 0).collect();
    found.sort_by_key(|total| Reverse(total.bytes));
    found
}

/// The largest files, whatever folder they are in.
pub fn largest_files(tree: &Tree, count: usize) -> Vec<NodeId> {
    largest(files(tree), count)
}

/// The largest among the files that nobody changed for a long time.
pub fn largest_old_files(tree: &Tree, count: usize, now: i64) -> Vec<NodeId> {
    largest(files(tree).filter(|(_, node)| date::days_between(node.modified, now) >= OLD_AFTER_DAYS), count)
}

fn files(tree: &Tree) -> impl Iterator<Item = (NodeId, &Node)> {
    tree.nodes().filter(|(_, node)| node.kind == NodeKind::File)
}

fn largest<'a>(files: impl Iterator<Item = (NodeId, &'a Node)>, count: usize) -> Vec<NodeId> {
    let mut found: Vec<(u64, NodeId)> = files.map(|(id, node)| (node.size, id)).collect();
    found.sort_by_key(|&(size, _)| Reverse(size));
    found.truncate(count);
    found.into_iter().map(|(_, id)| id).collect()
}

#[cfg(test)]
mod tests;
