//! Everything the window knows about a scan beyond its tree. Takes too long for the window thread.

use crate::filetype::FileType;
use crate::insight::{self, Suggestion, TypeTotal};
use crate::tree::{NodeId, NodeKind, Tree};

/// Enough to scroll through, few enough to sort quickly.
const LISTED_FILES: usize = 500;

#[derive(Debug, Default)]
pub struct Insights {
    pub types: Vec<TypeTotal>,
    pub files: Vec<NodeId>,
    pub old_files: Vec<NodeId>,
    pub cleanup: Vec<Suggestion>,
    traits: Vec<Traits>,
}

/// What the colour of an entry depends on. For folders it describes the contents.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Traits {
    /// The type that takes up the most.
    pub file_type: FileType,
    /// The latest change of any file.
    pub modified: i64,
}

impl Insights {
    pub fn new(tree: &Tree, now: i64) -> Self {
        Self {
            types: insight::type_totals(tree),
            files: insight::largest_files(tree, LISTED_FILES),
            old_files: insight::largest_old_files(tree, LISTED_FILES, now),
            cleanup: insight::cleanup_suggestions(tree),
            traits: traits(tree),
        }
    }

    pub fn traits(&self, node: NodeId) -> Option<Traits> {
        self.traits.get(node.index()).copied()
    }
}

/// Passes what is known about each entry on to its folder.
fn traits(tree: &Tree) -> Vec<Traits> {
    let mut sizes = vec![None::<Box<[u64; FileType::COUNT]>>; tree.len()];
    let mut found: Vec<Traits> = tree
        .nodes()
        .map(|(_, node)| {
            let is_folder = node.kind == NodeKind::Folder;
            let modified = if is_folder && !node.children.is_empty() { i64::MIN } else { node.modified };
            Traits { file_type: FileType::of(&node.name), modified }
        })
        .collect();

    // Backwards, so that a folder is complete before it is added to its parent.
    for (id, node) in tree.nodes().rev() {
        let own_sizes = sizes[id.index()].take();
        if node.kind == NodeKind::Folder {
            found[id.index()].file_type = own_sizes.as_deref().map_or(FileType::Other, largest_type);
        }
        let Some(parent) = node.parent else { continue };
        let modified = found[id.index()].modified;
        let parent_traits = &mut found[parent.index()];
        parent_traits.modified = parent_traits.modified.max(modified);
        let parent_sizes = sizes[parent.index()].get_or_insert_default();
        match own_sizes {
            Some(own) => add(parent_sizes, &own),
            None if node.kind == NodeKind::Folder => {}
            None => {
                let total = &mut parent_sizes[FileType::of(&node.name) as usize];
                *total = total.saturating_add(node.size);
            }
        }
    }
    found
}

fn add(sums: &mut [u64; FileType::COUNT], sizes: &[u64; FileType::COUNT]) {
    for (sum, size) in sums.iter_mut().zip(sizes) {
        *sum = sum.saturating_add(*size);
    }
}

fn largest_type(sizes: &[u64; FileType::COUNT]) -> FileType {
    let largest = FileType::ALL.into_iter().max_by_key(|&file_type| sizes[file_type as usize]);
    largest.unwrap_or(FileType::Other)
}

#[cfg(test)]
mod tests;
