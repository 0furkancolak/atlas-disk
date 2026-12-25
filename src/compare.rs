//! Finds what grew and what shrank between two scans of the same folder.

use std::cmp::Reverse;
use std::collections::HashMap;
use std::ffi::OsStr;
use std::path::PathBuf;

use crate::tree::{Node, NodeId, NodeKind, ROOT, Tree};

/// A file, or a folder that exists in only one of the scans.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Change {
    pub path: PathBuf,
    /// Its place in the newer scan, unless it is gone.
    pub node: Option<NodeId>,
    pub before: u64,
    pub after: u64,
}

impl Change {
    pub fn grown_by(&self) -> i128 {
        i128::from(self.after) - i128::from(self.before)
    }
}

/// Every change, the largest growth first and the largest loss last.
/// Folders that exist in both scans are not listed themselves, because their contents explain them.
pub fn changes(old: &Tree, new: &Tree) -> Vec<Change> {
    let mut found = Vec::new();
    let mut waiting = vec![(ROOT, ROOT)];
    while let Some((old_folder, new_folder)) = waiting.pop() {
        let mut old_children = children_by_name(old, old_folder);
        for &id in &new.node(new_folder).children {
            let node = new.node(id);
            let earlier = old_children.remove(node.name.as_os_str()).map(|id| (id, old.node(id)));
            match earlier {
                Some((old_id, earlier)) if are_folders(earlier, node) => waiting.push((old_id, id)),
                _ => {
                    let before = earlier.map_or(0, |(_, earlier)| earlier.size);
                    found.push(Change { path: new.path(id), node: Some(id), before, after: node.size });
                }
            }
        }
        let gone = old_children.into_values();
        found.extend(gone.map(|id| Change {
            path: old.path(id),
            node: None,
            before: old.node(id).size,
            after: 0,
        }));
    }
    found.retain(|change| change.before != change.after);
    found.sort_by(|a, b| (Reverse(a.grown_by()), &a.path).cmp(&(Reverse(b.grown_by()), &b.path)));
    found
}

fn children_by_name(tree: &Tree, folder: NodeId) -> HashMap<&OsStr, NodeId> {
    tree.node(folder).children.iter().map(|&id| (tree.node(id).name.as_os_str(), id)).collect()
}

fn are_folders(old: &Node, new: &Node) -> bool {
    old.kind == NodeKind::Folder && new.kind == NodeKind::Folder
}

#[cfg(test)]
mod tests;
