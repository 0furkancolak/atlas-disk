//! Leaves out the files that do not have a wanted size, age or type.

use crate::date;
use crate::filetype::FileType;
use crate::scan::ScanReport;
use crate::tree::{Node, NodeId, NodeKind, ROOT, Tree};

/// Conditions for files. Every condition that is set must hold.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct Filter {
    pub min_size: u64,
    pub age: Option<AgeLimit>,
    pub file_type: Option<FileType>,
}

/// Counted in days since the last change.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum AgeLimit {
    OlderThan(u32),
    NewerThan(u32),
}

impl Filter {
    pub fn is_active(&self) -> bool {
        *self != Self::default()
    }

    fn accepts(&self, node: &Node, now: i64) -> bool {
        let days = date::days_between(node.modified, now);
        let has_age = match self.age {
            None => true,
            Some(AgeLimit::OlderThan(limit)) => days >= limit,
            Some(AgeLimit::NewerThan(limit)) => days < limit,
        };
        let has_type = self.file_type.is_none_or(|wanted| FileType::of(&node.name) == wanted);
        node.size >= self.min_size && has_age && has_type
    }

    /// A report with the accepted files and the folders that lead to them.
    /// Folders count only by the files in them, not by the space for their own entries.
    pub fn apply(&self, report: &ScanReport, now: i64) -> ScanReport {
        let tree = &report.tree;
        let mut is_kept = vec![false; tree.len()];
        for (id, node) in tree.nodes().filter(|(_, node)| node.kind != NodeKind::Folder) {
            if self.accepts(node, now) {
                keep_with_parents(tree, id, &mut is_kept);
            }
        }
        let mut filtered = ScanReport {
            tree: Tree::new(tree.node(ROOT).name.clone(), 0),
            folders: 1,
            unreadable: report.unreadable.clone(),
            skipped_mounts: report.skipped_mounts,
            ..ScanReport::default()
        };
        filtered.tree.set_modified(ROOT, tree.node(ROOT).modified);
        copy_kept(tree, &is_kept, &mut filtered);
        filtered.tree.add_up_sizes();
        filtered
    }
}

fn keep_with_parents(tree: &Tree, id: NodeId, is_kept: &mut [bool]) {
    let mut next = Some(id);
    while let Some(id) = next.filter(|id| !is_kept[id.index()]) {
        is_kept[id.index()] = true;
        next = tree.node(id).parent;
    }
}

fn copy_kept(tree: &Tree, is_kept: &[bool], filtered: &mut ScanReport) {
    // Parents come before their children, so their new place is always known.
    let mut new_ids = vec![ROOT; tree.len()];
    for (id, node) in tree.nodes().filter(|(id, _)| is_kept[id.index()]) {
        let Some(parent) = node.parent else { continue };
        let size = if node.kind == NodeKind::Folder { 0 } else { node.size };
        let new = filtered.tree.add(new_ids[parent.index()], node.name.clone(), node.kind, size);
        filtered.tree.set_modified(new, node.modified);
        new_ids[id.index()] = new;
        match node.kind {
            NodeKind::Folder => filtered.folders += 1,
            NodeKind::File | NodeKind::ExtraHardLink => filtered.files += 1,
        }
    }
}

#[cfg(test)]
mod tests;
