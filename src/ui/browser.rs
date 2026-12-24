//! Which folder is open and which entry is selected.

use std::io;

use super::keys::Movement;
use crate::scan::ScanReport;
use crate::tree::{Node, NodeId, NodeKind, ROOT};

const PAGE_SIZE: usize = 10;

pub struct Browser {
    report: ScanReport,
    folder: NodeId,
    selected: usize,
}

impl Browser {
    pub fn new(report: ScanReport) -> Self {
        Self { report, folder: ROOT, selected: 0 }
    }

    pub fn report(&self) -> &ScanReport {
        &self.report
    }

    pub fn into_report(self) -> ScanReport {
        self.report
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

    pub fn select(&mut self, movement: Movement) {
        let last = self.entries().len().saturating_sub(1);
        let target = match movement {
            Movement::Previous => self.selected.saturating_sub(1),
            Movement::Next => self.selected + 1,
            Movement::PageUp => self.selected.saturating_sub(PAGE_SIZE),
            Movement::PageDown => self.selected + PAGE_SIZE,
            Movement::First => 0,
            Movement::Last => last,
        };
        self.selected = target.min(last);
    }

    /// Does nothing when the selection is not a folder.
    pub fn open_selected(&mut self) {
        let Some(&entry) = self.entries().get(self.selected) else { return };
        if self.node(entry).kind == NodeKind::Folder {
            self.folder = entry;
            self.selected = 0;
        }
    }

    /// Goes to the parent and selects the folder that was open. Stays at the scanned folder.
    pub fn leave_folder(&mut self) {
        let Some(parent) = self.node(self.folder).parent else { return };
        let left = std::mem::replace(&mut self.folder, parent);
        self.selected = self.entries().iter().position(|&entry| entry == left).unwrap_or(0);
    }
}

#[cfg(test)]
mod tests;
