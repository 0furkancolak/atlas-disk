//! Where the shown scan comes from, and what the user wants to see of it.

use crate::filter::Filter;
use crate::scan::{Scan, Target};
use crate::snapshot::Snapshot;

pub enum Source {
    Running(Scan),
    /// Opened from a file.
    Saved(Box<Snapshot>),
}

/// Everything an interface needs to start.
pub struct Session {
    /// Scanned again on request.
    pub target: Target,
    pub source: Source,
    pub filter: Filter,
}
