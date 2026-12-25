//! Which folder is open and which entry is selected. Shared by the terminal and the window.

use std::ffi::OsString;
use std::io;
use std::sync::Arc;

use crate::scan::ScanReport;
use crate::tree::{Node, NodeId, NodeKind, ROOT};

const PAGE_SIZE: usize = 10;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Movement {
    Previous,
    Next,
    PageUp,
    PageDown,
    First,
    Last,
}

impl Movement {
    /// The position after moving in a list with `count` rows. Stays inside the list.
    pub fn apply(self, position: usize, count: usize) -> usize {
        let last = count.saturating_sub(1);
        let target = match self {
            Movement::Previous => position.saturating_sub(1),
            Movement::Next => position + 1,
            Movement::PageUp => position.saturating_sub(PAGE_SIZE),
            Movement::PageDown => position + PAGE_SIZE,
            Movement::First => 0,
            Movement::Last => last,
        };
        target.min(last)
    }
}

pub struct Browser {
    report: Arc<ScanReport>,
    folder: NodeId,
    selected: usize,
}

impl Browser {
    pub fn new(report: impl Into<Arc<ScanReport>>) -> Self {
        Self { report: report.into(), folder: ROOT, selected: 0 }
    }

    pub fn report(&self) -> &Arc<ScanReport> {
        &self.report
    }

    pub fn folder(&self) -> NodeId {
        self.folder
    }

    /// Entries of the open folder, largest first.
    pub fn entries(&self) -> &[NodeId] {
        &self.node(self.folder).children
    }

    pub fn node(&self, id: NodeId) -> &Node {
        self.report.tree.node(id)
    }

    /// Why the open folder could not be read completely, if that is the case.
    pub fn read_error(&self) -> Option<&io::Error> {
        let path = self.report.tree.path(self.folder);
        self.report.unreadable.iter().find(|folder| folder.path == path).map(|folder| &folder.error)
    }

    /// Position of the selection in `entries`. Zero when the folder is empty.
    pub fn selected(&self) -> usize {
        self.selected
    }

    pub fn selected_entry(&self) -> Option<NodeId> {
        self.entries().get(self.selected).copied()
    }

    pub fn select(&mut self, movement: Movement) {
        self.selected = movement.apply(self.selected, self.entries().len());
    }

    /// Does nothing when the selection is not a folder.
    pub fn open_selected(&mut self) {
        if let Some(entry) = self.selected_entry() {
            self.open(entry);
        }
    }

    /// Does nothing when the entry is not a folder.
    pub fn open(&mut self, entry: NodeId) {
        if self.node(entry).kind == NodeKind::Folder {
            self.folder = entry;
            self.selected = 0;
        }
    }

    /// Goes to the parent and selects the folder that was open. Stays at the scanned folder.
    pub fn leave_folder(&mut self) {
        self.show(self.folder);
    }

    /// Opens the folder that holds the entry and selects the entry there.
    pub fn show(&mut self, entry: NodeId) {
        let Some(parent) = self.node(entry).parent else { return };
        self.folder = parent;
        self.selected = self.entries().iter().position(|&other| other == entry).unwrap_or(0);
    }

    /// Takes over a newer scan of the same root and stays as close to the current position as
    /// the folders that still exist allow.
    pub fn replace_report(&mut self, report: impl Into<Arc<ScanReport>>) {
        let folder_names = self.names_from_root(self.folder);
        let selected_name = self.selected_entry().map(|entry| self.node(entry).name.clone());

        *self = Self::new(report);
        for name in folder_names {
            match self.child_named(&name) {
                Some(child) if self.node(child).kind == NodeKind::Folder => self.open(child),
                _ => return,
            }
        }
        if let Some(entry) = selected_name.and_then(|name| self.child_named(&name)) {
            self.show(entry);
        }
    }

    fn names_from_root(&self, folder: NodeId) -> Vec<OsString> {
        let lineage = self.report.tree.lineage(folder);
        lineage.into_iter().skip(1).map(|id| self.node(id).name.clone()).collect()
    }

    fn child_named(&self, name: &OsString) -> Option<NodeId> {
        self.entries().iter().copied().find(|&entry| self.node(entry).name == *name)
    }
}

#[cfg(test)]
mod tests;
