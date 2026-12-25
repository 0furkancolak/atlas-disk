//! The state of the search for files with the same contents.

use std::sync::Arc;

use crate::duplicates::{Control, Duplicates};
use crate::tree::NodeId;

#[derive(Debug, Default)]
pub enum DuplicateSearch {
    #[default]
    NotStarted,
    Running(Arc<Control>),
    Done(Found),
}

#[derive(Debug, Default)]
pub struct Found {
    rows: Vec<Row>,
    pub groups: usize,
    pub extra_bytes: u64,
    pub unreadable: usize,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Row {
    /// Stands above the files of a group.
    Heading {
        copies: usize,
        extra_bytes: u64,
    },
    File(NodeId),
}

impl Row {
    pub fn file(self) -> Option<NodeId> {
        match self {
            Self::Heading { .. } => None,
            Self::File(file) => Some(file),
        }
    }
}

impl DuplicateSearch {
    /// Replaces a search that is running.
    pub fn start(&mut self) -> Arc<Control> {
        self.reset();
        let control = Arc::new(Control::default());
        *self = Self::Running(Arc::clone(&control));
        control
    }

    /// Stops a running search and forgets the result.
    pub fn reset(&mut self) {
        if let Self::Running(control) = self {
            control.cancel();
        }
        *self = Self::NotStarted;
    }

    pub fn is_running(&self, control: &Arc<Control>) -> bool {
        matches!(self, Self::Running(running) if Arc::ptr_eq(running, control))
    }

    /// Ignores the result of a search that was stopped or replaced.
    pub fn finish(&mut self, control: &Arc<Control>, found: Duplicates) {
        if self.is_running(control) {
            *self = Self::Done(Found::new(&found));
        }
    }

    pub fn rows(&self) -> &[Row] {
        match self {
            Self::Done(found) => &found.rows,
            Self::NotStarted | Self::Running(_) => &[],
        }
    }
}

impl Found {
    fn new(duplicates: &Duplicates) -> Self {
        let rows = duplicates.groups.iter().flat_map(|group| {
            let heading = Row::Heading { copies: group.files.len(), extra_bytes: group.extra_bytes };
            std::iter::once(heading).chain(group.files.iter().copied().map(Row::File))
        });
        let extra = duplicates.groups.iter().map(|group| group.extra_bytes);
        Self {
            rows: rows.collect(),
            groups: duplicates.groups.len(),
            extra_bytes: extra.fold(0, u64::saturating_add),
            unreadable: duplicates.unreadable,
        }
    }
}
