//! Sunburst of a folder: each ring is one level deeper, and the length of an arc is its share.

use crate::tree::{NodeId, NodeKind, Tree};

/// A part of a ring. Angles are fractions of a full turn, clockwise from the top.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Arc {
    pub node: NodeId,
    pub start: f64,
    pub end: f64,
    /// Zero for the entries of the open folder.
    pub depth: usize,
}

impl Arc {
    pub fn length(&self) -> f64 {
        self.end - self.start
    }

    fn contains(&self, angle: f64, depth: usize) -> bool {
        self.depth == depth && (self.start..self.end).contains(&angle)
    }
}

/// What is too small or too deep to be drawn.
#[derive(Debug, Clone, Copy)]
pub struct Limits {
    pub rings: usize,
    /// Shorter arcs are left out. This also bounds the work for huge folders.
    pub min_length: f64,
}

/// Lays out the contents of `folder`. Folders come before the arcs outside of them.
pub fn layout(tree: &Tree, folder: NodeId, limits: Limits) -> Vec<Arc> {
    let mut arcs = Vec::new();
    add_entries(tree, &Arc { node: folder, start: 0.0, end: 1.0, depth: 0 }, 0, limits, &mut arcs);
    let mut next = 0;
    while let Some(&parent) = arcs.get(next) {
        next += 1;
        let is_folder = tree.node(parent.node).kind == NodeKind::Folder;
        if is_folder && parent.depth + 1 < limits.rings {
            add_entries(tree, &parent, parent.depth + 1, limits, &mut arcs);
        }
    }
    arcs
}

/// The space for the folder itself and for tiny entries stays empty at the end of its arc.
fn add_entries(tree: &Tree, parent: &Arc, depth: usize, limits: Limits, arcs: &mut Vec<Arc>) {
    let folder = tree.node(parent.node);
    let mut start = parent.start;
    for &entry in &folder.children {
        let size = tree.node(entry).size;
        let length = size as f64 / folder.size.max(1) as f64 * parent.length();
        // Entries are sorted by size, so all the others are shorter.
        if size == 0 || length < limits.min_length {
            break;
        }
        let end = (start + length).min(parent.end);
        arcs.push(Arc { node: entry, start, end, depth });
        start = end;
    }
}

pub fn arc_at(arcs: &[Arc], angle: f64, depth: usize) -> Option<&Arc> {
    arcs.iter().find(|arc| arc.contains(angle, depth))
}

#[cfg(test)]
mod tests;
