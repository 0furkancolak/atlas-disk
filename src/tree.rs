//! The scanned files and folders with their sizes.

use std::cmp::Reverse;
use std::ffi::OsString;
use std::path::PathBuf;

/// Position of a node in its tree. Parents always come before their children.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub struct NodeId(usize);

pub const ROOT: NodeId = NodeId(0);

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum NodeKind {
    Folder,
    /// Anything that is not a folder, symbolic links included.
    File,
    /// Another name of a file whose size is already counted elsewhere.
    ExtraHardLink,
}

#[derive(Debug)]
pub struct Node {
    pub name: OsString,
    pub kind: NodeKind,
    /// Allocated bytes. For folders this includes the contents once `add_up_sizes` has run.
    pub size: u64,
    pub parent: Option<NodeId>,
    pub children: Vec<NodeId>,
}

#[derive(Debug, Default)]
pub struct Tree {
    nodes: Vec<Node>,
}

impl Tree {
    /// The root carries its full path as its name.
    pub fn new(root_path: OsString, root_size: u64) -> Self {
        let kind = NodeKind::Folder;
        Self {
            nodes: vec![Node { name: root_path, kind, size: root_size, parent: None, children: Vec::new() }],
        }
    }

    pub fn add(&mut self, parent: NodeId, name: OsString, kind: NodeKind, size: u64) -> NodeId {
        let id = NodeId(self.nodes.len());
        self.nodes.push(Node { name, kind, size, parent: Some(parent), children: Vec::new() });
        self.nodes[parent.0].children.push(id);
        id
    }

    pub fn node(&self, id: NodeId) -> &Node {
        &self.nodes[id.0]
    }

    pub fn mark_as_extra_hard_link(&mut self, id: NodeId) {
        self.nodes[id.0].kind = NodeKind::ExtraHardLink;
        self.nodes[id.0].size = 0;
    }

    /// The nodes on the way from the root to `id`, both included.
    pub fn lineage(&self, id: NodeId) -> Vec<NodeId> {
        let mut nodes: Vec<NodeId> = std::iter::successors(Some(id), |&id| self.node(id).parent).collect();
        nodes.reverse();
        nodes
    }

    pub fn path(&self, id: NodeId) -> PathBuf {
        self.lineage(id).into_iter().map(|id| &self.node(id).name).collect()
    }

    /// Every node except the root.
    #[cfg(feature = "gui")]
    pub fn below_root(&self) -> impl Iterator<Item = (NodeId, &Node)> {
        self.nodes.iter().enumerate().skip(1).map(|(index, node)| (NodeId(index), node))
    }

    /// Adds the size of every node to its parents and puts the largest children first.
    /// Must run exactly once, after the last `add`.
    pub fn add_up_sizes(&mut self) {
        // Children come after their parents, so walking backwards sees finished totals only.
        for index in (0..self.nodes.len()).rev() {
            let size = self.nodes[index].size;
            if let Some(NodeId(parent)) = self.nodes[index].parent {
                self.nodes[parent].size = self.nodes[parent].size.saturating_add(size);
            }
        }
        for index in 0..self.nodes.len() {
            let mut children = std::mem::take(&mut self.nodes[index].children);
            children.sort_by_key(|&child| (Reverse(self.node(child).size), &self.node(child).name));
            self.nodes[index].children = children;
        }
    }

    /// The largest folders below the root. Equal sizes keep their order in the tree.
    pub fn largest_folders(&self, count: usize) -> Vec<NodeId> {
        let mut folders = self.folders_below_root();
        folders.sort_by_key(|&folder| Reverse(self.node(folder).size));
        folders.truncate(count);
        folders
    }

    fn folders_below_root(&self) -> Vec<NodeId> {
        let mut found = Vec::new();
        // An explicit stack, because deep trees would overflow a recursive walk.
        let mut waiting = vec![ROOT];
        while let Some(folder) = waiting.pop() {
            if folder != ROOT {
                found.push(folder);
            }
            let children = self.node(folder).children.iter().rev().copied();
            waiting.extend(children.filter(|&child| self.node(child).kind == NodeKind::Folder));
        }
        found
    }
}

#[cfg(test)]
mod tests;
