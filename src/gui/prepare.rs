//! Turns a report into what the window shows. Takes too long for the window thread.

use std::sync::Arc;

use super::insights::Insights;
use crate::compare::{self, Change};
use crate::filter::Filter;
use crate::insight;
use crate::scan::ScanReport;
use crate::snapshot::Snapshot;
use crate::tree::{ROOT, Tree};

pub struct Request {
    pub full: Arc<ScanReport>,
    pub filter: Filter,
    pub earlier: Option<Arc<Snapshot>>,
}

pub struct Prepared {
    pub full: Arc<ScanReport>,
    pub filter: Filter,
    pub earlier: Option<Arc<Snapshot>>,
    /// What the filter leaves of the full report.
    pub report: Arc<ScanReport>,
    pub insights: Arc<Insights>,
    /// Nothing without an earlier scan, or if that is of another folder.
    pub changes: Option<Vec<Change>>,
}

impl Request {
    pub fn prepare(self, now: i64) -> Prepared {
        let Self { full, filter, earlier } = self;
        let report = filtered(&full, filter, now);
        let mut insights = Insights::new(&report.tree, now);
        if filter.file_type.is_some() {
            // The list of types is used to choose another one, so it needs all of them.
            let every_type = Filter { file_type: None, ..filter };
            insights.types = insight::type_totals(&filtered(&full, every_type, now).tree);
        }
        let changes = earlier
            .as_ref()
            .filter(|earlier| have_same_root(&earlier.report.tree, &full.tree))
            .map(|earlier| compare_filtered(&earlier.report, &report, filter, now));
        Prepared { full, filter, earlier, report, insights: Arc::new(insights), changes }
    }
}

impl Prepared {
    pub fn has_other_root(&self) -> bool {
        self.earlier.is_some() && self.changes.is_none()
    }
}

fn filtered(report: &Arc<ScanReport>, filter: Filter, now: i64) -> Arc<ScanReport> {
    if filter.is_active() { Arc::new(filter.apply(report, now)) } else { Arc::clone(report) }
}

fn compare_filtered(earlier: &ScanReport, report: &ScanReport, filter: Filter, now: i64) -> Vec<Change> {
    if filter.is_active() {
        compare::changes(&filter.apply(earlier, now).tree, &report.tree)
    } else {
        compare::changes(&earlier.tree, &report.tree)
    }
}

fn have_same_root(first: &Tree, second: &Tree) -> bool {
    first.path(ROOT) == second.path(ROOT)
}
