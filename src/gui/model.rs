//! What the window shows, without anything that needs a window.

use std::collections::BTreeSet;
use std::path::PathBuf;
use std::sync::Arc;
use std::time::{Duration, Instant};

use super::duplicate_search::DuplicateSearch;
use super::insights::{CleanupRow, Insights};
use super::keys::InputMode;
use super::panel::Panel;
use super::prepare::{Prepared, Request};
use crate::browser::{Browser, Movement};
use crate::cleanup::{self, Safety, Suggestion};
use crate::compare::Change;
use crate::filter::Filter;
use crate::format;
use crate::scan::{Filesystems, Progress, Scan, ScanControl, ScanReport, Target};
use crate::search::Matches;
use crate::snapshot::Snapshot;
use crate::trash::{self, Item};
use crate::tree::{NodeId, ROOT};

const CANCELLED: &str = "Scan cancelled.";

/// Tells apart the scans that were started one after another.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct ScanNumber(usize);

/// A scan that somebody has to wait for, outside the thread of the window.
pub struct StartedScan {
    pub number: ScanNumber,
    pub scan: Scan,
}

struct Running {
    number: ScanNumber,
    target: Target,
    control: ScanControl,
    started: Instant,
}

#[derive(Default)]
struct Search {
    text: String,
    matches: Option<Matches>,
    selected: usize,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum NoticeKind {
    Done,
    Problem,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum TrashJob {
    Idle,
    /// The user is asked, or the entries are being moved.
    Busy,
}

/// Outcome of an action.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Notice {
    pub kind: NoticeKind,
    pub text: String,
}

/// A complete report and what is shown of it.
struct Shown {
    /// Without the filter.
    full: Arc<ScanReport>,
    browser: Browser,
    insights: Arc<Insights>,
    changes: Option<Vec<Change>>,
}

pub struct Model {
    /// The target of the scan that is shown, or of the first one. Nothing until a folder is chosen.
    target: Option<Target>,
    shown: Option<Shown>,
    /// When the shown scan was saved, if it was opened from a file.
    saved_at: Option<i64>,
    running: Option<Running>,
    scans_started: usize,
    filter: Filter,
    earlier: Option<Arc<Snapshot>>,
    search: Option<Search>,
    panel: Option<Panel>,
    /// Position in the list of a panel, except for the contents of the open folder.
    panel_row: usize,
    pub duplicates: DuplicateSearch,
    /// Ticked in the list for cleaning up.
    marked: BTreeSet<NodeId>,
    pub trash_job: TrashJob,
    /// Outcome of the last action, until the next one.
    pub notice: Option<Notice>,
    pub hovered: Option<NodeId>,
}

impl Model {
    pub fn new(target: Option<Target>, filter: Filter) -> Self {
        Self {
            target,
            shown: None,
            saved_at: None,
            running: None,
            scans_started: 0,
            filter,
            earlier: None,
            search: None,
            panel: None,
            panel_row: 0,
            duplicates: DuplicateSearch::default(),
            marked: BTreeSet::new(),
            trash_job: TrashJob::Idle,
            notice: None,
            hovered: None,
        }
    }

    pub fn browser(&self) -> Option<&Browser> {
        self.shown.as_ref().map(|shown| &shown.browser)
    }

    pub fn insights(&self) -> Option<&Arc<Insights>> {
        self.shown.as_ref().map(|shown| &shown.insights)
    }

    /// What changed since the earlier scan that was chosen.
    pub fn changes(&self) -> Option<&[Change]> {
        self.shown.as_ref()?.changes.as_deref()
    }

    pub fn earlier(&self) -> Option<&Arc<Snapshot>> {
        self.earlier.as_ref()
    }

    pub fn saved_at(&self) -> Option<i64> {
        self.saved_at
    }

    pub fn filter(&self) -> Filter {
        self.filter
    }

    /// Everything that was scanned and how to scan it again, for saving it.
    pub fn full_scan(&self) -> Option<(Arc<ScanReport>, Target)> {
        Some((Arc::clone(&self.shown.as_ref()?.full), self.target.clone()?))
    }

    /// The folder being scanned, or else the one that is shown.
    pub fn root(&self) -> Option<&PathBuf> {
        self.current_target().map(|target| &target.root)
    }

    fn current_target(&self) -> Option<&Target> {
        self.running.as_ref().map(|running| &running.target).or(self.target.as_ref())
    }

    pub fn done(&mut self, text: String) {
        self.notice = Some(Notice { kind: NoticeKind::Done, text });
    }

    pub fn problem(&mut self, text: String) {
        self.notice = Some(Notice { kind: NoticeKind::Problem, text });
    }

    pub fn rescan(&mut self) -> Option<StartedScan> {
        self.start_scan(self.current_target()?.clone())
    }

    pub fn scan_folder(&mut self, root: PathBuf) -> Option<StartedScan> {
        let filesystems = self.target.as_ref().map_or(Filesystems::RootOnly, |target| target.filesystems);
        self.start_scan(Target { root, filesystems })
    }

    /// Keeps what is shown and leaves a notice if the scan cannot start.
    fn start_scan(&mut self, target: Target) -> Option<StartedScan> {
        match target.scan() {
            Ok(scan) => Some(self.watch(target, scan)),
            Err(error) => {
                self.problem(format!("Could not scan {}: {error}", target.root.display()));
                None
            }
        }
    }

    /// Takes over a scan that has already started. It replaces the one that is running.
    pub fn watch(&mut self, target: Target, scan: Scan) -> StartedScan {
        self.cancel_scan();
        self.notice = None;
        // So that a first scan can be repeated after it was cancelled.
        self.target.get_or_insert_with(|| target.clone());
        self.scans_started += 1;
        let number = ScanNumber(self.scans_started);
        self.running = Some(Running { number, target, control: scan.control(), started: Instant::now() });
        StartedScan { number, scan }
    }

    pub fn cancel_scan(&mut self) {
        if let Some(running) = self.running.take() {
            running.control.cancel();
            self.problem(CANCELLED.to_string());
        }
    }

    pub fn is_running(&self, number: ScanNumber) -> bool {
        self.running.as_ref().is_some_and(|running| running.number == number)
    }

    pub fn progress(&self) -> Option<(Progress, Duration)> {
        self.running.as_ref().map(|running| (running.control.progress(), running.started.elapsed()))
    }

    /// What has to be worked out before `full` can be shown.
    pub fn request_for(&self, full: Arc<ScanReport>) -> Request {
        Request { full, filter: self.filter, earlier: self.earlier.clone() }
    }

    /// The same for the report that is shown, after the filter or the earlier scan changed.
    pub fn request_again(&self) -> Option<Request> {
        self.shown.as_ref().map(|shown| self.request_for(Arc::clone(&shown.full)))
    }

    /// Shows a finished scan, unless it was cancelled or replaced in the meantime.
    /// Returns what is no longer shown, because freeing it takes long.
    pub fn finish_scan(&mut self, number: ScanNumber, prepared: Prepared) -> Option<impl Send + use<>> {
        let running = self.running.take_if(|running| running.number == number)?;
        self.saved_at = None;
        self.replace(running.target, prepared)
    }

    /// Shows a scan from a file. Cancels the running one.
    pub fn show_saved(
        &mut self,
        target: Target,
        saved_at: i64,
        prepared: Prepared,
    ) -> Option<impl Send + use<>> {
        self.cancel_scan();
        self.notice = None;
        self.saved_at = Some(saved_at);
        self.replace(target, prepared)
    }

    /// Shows the same scan with another filter. Ignored if there is a newer scan or filter.
    pub fn show_again(&mut self, prepared: Prepared) -> Option<impl Send + use<>> {
        let is_current = self.shown.as_ref().is_some_and(|shown| Arc::ptr_eq(&shown.full, &prepared.full));
        if !is_current || prepared.filter != self.filter || !self.is_for_the_earlier_scan(&prepared) {
            return None;
        }
        self.replace(self.target.clone()?, prepared)
    }

    fn is_for_the_earlier_scan(&self, prepared: &Prepared) -> bool {
        match (&self.earlier, &prepared.earlier) {
            (Some(wanted), Some(used)) => Arc::ptr_eq(wanted, used),
            (wanted, used) => wanted.is_none() && used.is_none(),
        }
    }

    fn replace(&mut self, target: Target, prepared: Prepared) -> Option<impl Send + use<>> {
        // These point into the old tree.
        self.hovered = None;
        self.duplicates.reset();
        self.marked.clear();
        self.panel_row = 0;
        if let Some(search) = &mut self.search {
            search.matches = None;
        }
        if prepared.has_other_root() {
            self.problem("The earlier scan is of another folder.".to_string());
        }
        let Prepared { full, report, insights, changes, .. } = prepared;
        let old = self.shown.take();
        let (browser, old_reports) = match old {
            Some(mut old) => {
                let old_reports = (old.full, Arc::clone(old.browser.report()), old.insights, old.changes);
                if self.target.as_ref() == Some(&target) {
                    old.browser.replace_report(report);
                } else {
                    old.browser = Browser::new(report);
                }
                (old.browser, Some(old_reports))
            }
            None => (Browser::new(report), None),
        };
        self.shown = Some(Shown { full, browser, insights, changes });
        self.target = Some(target);
        old_reports
    }

    /// Everything has to be prepared again if this returns true.
    pub fn set_filter(&mut self, filter: Filter) -> bool {
        let is_new = self.filter != filter;
        self.filter = filter;
        is_new
    }

    pub fn compare_with(&mut self, earlier: Snapshot) {
        self.earlier = Some(Arc::new(earlier));
        self.open_panel(Panel::Changes);
    }

    pub fn stop_comparing(&mut self) {
        self.earlier = None;
        if let Some(shown) = &mut self.shown {
            shown.changes = None;
        }
        self.panel_row = 0;
    }

    pub fn panel(&self) -> Option<Panel> {
        self.panel
    }

    pub fn open_panel(&mut self, panel: Panel) {
        self.end_search();
        self.panel = Some(panel);
        self.panel_row = 0;
    }

    pub fn toggle_panel(&mut self, panel: Panel) {
        if self.panel == Some(panel) && self.search.is_none() {
            self.close_panel();
        } else {
            self.open_panel(panel);
        }
    }

    pub fn close_panel(&mut self) {
        self.panel = None;
    }

    pub fn input_mode(&self) -> InputMode {
        if self.search.is_some() { InputMode::Search } else { InputMode::Browse }
    }

    /// The text of the search, or nothing while there is no search.
    pub fn search_text(&self) -> Option<&str> {
        self.search.as_ref().map(|search| search.text.as_str())
    }

    pub fn start_search(&mut self) {
        self.search.get_or_insert_default();
    }

    pub fn end_search(&mut self) {
        self.search = None;
    }

    /// The matches stay until new ones arrive, so that the list does not flicker.
    pub fn type_text(&mut self, text: &str) {
        let printable = text.chars().filter(|character| !character.is_control());
        self.search.get_or_insert_default().text.extend(printable);
    }

    pub fn delete_character(&mut self) {
        if let Some(search) = &mut self.search {
            search.text.pop();
        }
    }

    /// Ignores matches for another text or from a tree that is no longer shown.
    pub fn set_matches(&mut self, report: &Arc<ScanReport>, text: &str, matches: Matches) {
        let is_current = self.browser().is_some_and(|browser| Arc::ptr_eq(browser.report(), report));
        if let Some(search) = self.search.as_mut().filter(|search| is_current && search.text == text) {
            search.matches = (!text.trim().is_empty()).then_some(matches);
            search.selected = 0;
        }
    }

    pub fn matches(&self) -> Option<&Matches> {
        self.search.as_ref()?.matches.as_ref()
    }

    pub fn row_count(&self) -> usize {
        self.search_or_panel_rows().unwrap_or_else(|| self.contents().len())
    }

    /// The rows of a list other than the open folder.
    fn search_or_panel_rows(&self) -> Option<usize> {
        if let Some(matches) = self.matches() {
            return Some(matches.listed.len());
        }
        let insights = self.insights()?;
        match self.panel? {
            Panel::Contents | Panel::Filter => None,
            Panel::Files => Some(insights.files.len()),
            Panel::OldFiles => Some(insights.old_files.len()),
            Panel::Types => Some(insights.types.len()),
            Panel::Cleanup => Some(insights.cleanup.len()),
            Panel::Duplicates => Some(self.duplicates.rows().len()),
            Panel::Changes => Some(self.changes().map_or(0, <[Change]>::len)),
        }
    }

    /// The entry in a row. Some rows are about something else, such as a type.
    pub fn node_at(&self, row: usize) -> Option<NodeId> {
        if let Some(matches) = self.matches() {
            return matches.listed.get(row).copied();
        }
        let insights = self.insights()?;
        match self.panel {
            None | Some(Panel::Contents | Panel::Filter) => self.contents().get(row).copied(),
            Some(Panel::Files) => insights.files.get(row).copied(),
            Some(Panel::OldFiles) => insights.old_files.get(row).copied(),
            Some(Panel::Types) => None,
            Some(Panel::Cleanup) => Some(insights.cleanup.get(row)?.suggestion()?.entry),
            Some(Panel::Duplicates) => self.duplicates.rows().get(row)?.file(),
            Some(Panel::Changes) => self.changes()?.get(row)?.node,
        }
    }

    /// The entry for cleaning up in a row, if that list is open.
    pub fn suggestion_at(&self, row: usize) -> Option<Suggestion> {
        let is_shown = self.panel == Some(Panel::Cleanup) && self.matches().is_none();
        self.insights().filter(|_| is_shown)?.cleanup.get(row)?.suggestion()
    }

    pub fn is_marked(&self, entry: NodeId) -> bool {
        self.marked.contains(&entry)
    }

    pub fn toggle_mark(&mut self, row: usize) {
        let Some(suggestion) = self.suggestion_at(row) else { return };
        if suggestion.safety == Safety::Keep {
            self.problem(suggestion.reason.to_string());
        } else if !self.marked.remove(&suggestion.entry) {
            self.marked.insert(suggestion.entry);
        }
    }

    /// Ticks everything that programs create again, or takes these ticks away if all are set.
    pub fn mark_all_safe(&mut self) {
        let Some(insights) = self.insights() else { return };
        let found = insights.cleanup.iter().filter_map(|row| CleanupRow::suggestion(*row));
        let safe: BTreeSet<NodeId> = found
            .filter(|suggestion| suggestion.safety == Safety::Safe)
            .map(|suggestion| suggestion.entry)
            .collect();
        if safe.is_subset(&self.marked) {
            self.marked.retain(|entry| !safe.contains(entry));
        } else {
            self.marked.extend(safe);
        }
    }

    pub fn marked_total(&self) -> (usize, u64) {
        let Some(browser) = self.browser() else { return (0, 0) };
        let sizes = self.marked.iter().map(|&entry| browser.node(entry).size);
        (self.marked.len(), sizes.fold(0, u64::saturating_add))
    }

    /// The ticked entries while their list is open, or else the selected one.
    /// The error says why nothing can be moved.
    pub fn entries_for_trash(&self) -> Result<Vec<Item>, String> {
        if self.trash_job == TrashJob::Busy {
            return Err("Something is being moved already.".to_string());
        }
        if self.progress().is_some() {
            return Err("Wait for the scan, the list may be out of date.".to_string());
        }
        if self.saved_at.is_some() {
            return Err("This is a saved scan. Scan the folder again first.".to_string());
        }
        if self.filter.is_active() {
            return Err("Clear the filter first, it hides a part of what would go.".to_string());
        }
        let Some(browser) = self.browser() else { return Err("Nothing is selected.".to_string()) };
        let uses_marks = self.panel == Some(Panel::Cleanup) && self.matches().is_none();
        let entries: Vec<NodeId> = if uses_marks && !self.marked.is_empty() {
            self.marked.iter().copied().collect()
        } else {
            self.selected_node().into_iter().collect()
        };
        if entries.is_empty() {
            return Err("Nothing is selected.".to_string());
        }
        let home = cleanup::home();
        let items = entries.into_iter().map(|entry| {
            let path = browser.report().tree.path(entry);
            match cleanup::protection(&path, home.as_deref()) {
                Some(protection) => Err(format!("This stays: {}.", protection.reason)),
                None => Ok(Item { path, bytes: browser.node(entry).size }),
            }
        });
        items.collect()
    }

    /// Scans again, because only that shows what the disk really looks like now.
    pub fn finish_trash(&mut self, outcome: &trash::Outcome) -> Option<StartedScan> {
        self.trash_job = TrashJob::Idle;
        let started = if outcome.moved > 0 { self.rescan() } else { None };
        match outcome.problems.as_slice() {
            [] => self.done(moved_text(outcome)),
            [first, others @ ..] => {
                let others =
                    if others.is_empty() { String::new() } else { format!(" and {} more", others.len()) };
                self.problem(
                    format!("{} Not moved: {first}{others}", moved_text(outcome)).trim_start().to_string(),
                );
            }
        }
        started
    }

    fn contents(&self) -> &[NodeId] {
        self.browser().map_or(&[], Browser::entries)
    }

    pub fn selected_row(&self) -> usize {
        match &self.search {
            Some(search) if search.matches.is_some() => search.selected,
            _ if self.search_or_panel_rows().is_some() => self.panel_row,
            _ => self.browser().map_or(0, Browser::selected),
        }
    }

    pub fn selected_node(&self) -> Option<NodeId> {
        self.node_at(self.selected_row())
    }

    pub fn select(&mut self, movement: Movement) {
        let position = movement.apply(self.selected_row(), self.row_count());
        self.select_row(position);
    }

    pub fn select_row(&mut self, position: usize) {
        if position >= self.row_count() {
            return;
        }
        let is_other_list = self.search_or_panel_rows().is_some();
        let node = self.node_at(position);
        match &mut self.search {
            Some(search) if search.matches.is_some() => search.selected = position,
            _ if is_other_list => self.panel_row = position,
            _ => {
                if let Some(node) = node {
                    self.locate(node);
                }
            }
        }
    }

    /// Opens the selected folder. In lists from many folders it shows the entry in its place.
    pub fn open_selected(&mut self) {
        let Some(node) = self.selected_node() else { return };
        if self.search_or_panel_rows().is_some() {
            self.end_search();
            self.locate(node);
        } else {
            self.open_folder(node);
        }
    }

    pub fn open_folder(&mut self, folder: NodeId) {
        self.end_search();
        self.with_browser(|browser| browser.open(folder));
    }

    /// Opens the folder that holds the entry. The list stays as it is.
    pub fn locate(&mut self, entry: NodeId) {
        self.with_browser(|browser| browser.show(entry));
    }

    /// Selects an entry that was clicked in the chart.
    pub fn show(&mut self, entry: NodeId) {
        self.end_search();
        if self.search_or_panel_rows().is_some() {
            self.panel = Some(Panel::Contents);
        }
        self.locate(entry);
    }

    pub fn leave_folder(&mut self) {
        self.end_search();
        self.with_browser(Browser::leave_folder);
    }

    pub fn is_at_root(&self) -> bool {
        self.browser().is_none_or(|browser| browser.folder() == ROOT)
    }

    fn with_browser(&mut self, change: impl FnOnce(&mut Browser)) {
        self.notice = None;
        if let Some(shown) = &mut self.shown {
            change(&mut shown.browser);
        }
    }
}

fn moved_text(outcome: &trash::Outcome) -> String {
    if outcome.moved == 0 {
        return String::new();
    }
    let (entries, size) = (format::entries(outcome.moved), format::size(outcome.bytes));
    format!("Moved {entries} ({size}). Empty the {} to free the space.", trash::NAME)
}

#[cfg(test)]
mod tests;
