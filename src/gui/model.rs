//! What the window shows, without anything that needs a window.

use std::path::PathBuf;
use std::sync::Arc;
use std::time::{Duration, Instant};

use super::keys::InputMode;
use super::search::Matches;
use crate::browser::{Browser, Movement};
use crate::scan::{Progress, Scan, ScanControl, ScanReport, Target};
use crate::tree::NodeId;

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

pub struct Model {
    /// The target of the scan that is shown.
    target: Target,
    browser: Option<Browser>,
    running: Option<Running>,
    scans_started: usize,
    search: Option<Search>,
    /// Outcome of the last action, until the next one.
    pub notice: Option<String>,
    pub hovered: Option<NodeId>,
}

impl Model {
    pub fn new(target: Target) -> Self {
        Self {
            target,
            browser: None,
            running: None,
            scans_started: 0,
            search: None,
            notice: None,
            hovered: None,
        }
    }

    pub fn browser(&self) -> Option<&Browser> {
        self.browser.as_ref()
    }

    /// The folder being scanned, or else the one that is shown.
    pub fn root(&self) -> &PathBuf {
        self.running.as_ref().map_or(&self.target.root, |running| &running.target.root)
    }

    pub fn rescan(&mut self) -> Option<StartedScan> {
        let target = self.running.as_ref().map_or(&self.target, |running| &running.target).clone();
        self.start_scan(target)
    }

    pub fn scan_folder(&mut self, root: PathBuf) -> Option<StartedScan> {
        self.start_scan(Target { root, ..self.target.clone() })
    }

    /// Keeps what is shown and leaves a notice if the scan cannot start.
    fn start_scan(&mut self, target: Target) -> Option<StartedScan> {
        match target.scan() {
            Ok(scan) => Some(self.watch(target, scan)),
            Err(error) => {
                self.notice = Some(format!("Could not scan {}: {error}", target.root.display()));
                None
            }
        }
    }

    /// Takes over a scan that has already started. It replaces the one that is running.
    pub fn watch(&mut self, target: Target, scan: Scan) -> StartedScan {
        self.cancel_scan();
        self.notice = None;
        self.scans_started += 1;
        let number = ScanNumber(self.scans_started);
        self.running = Some(Running { number, target, control: scan.control(), started: Instant::now() });
        StartedScan { number, scan }
    }

    pub fn cancel_scan(&mut self) {
        if let Some(running) = self.running.take() {
            running.control.cancel();
            self.notice = Some(CANCELLED.to_string());
        }
    }

    pub fn is_running(&self, number: ScanNumber) -> bool {
        self.running.as_ref().is_some_and(|running| running.number == number)
    }

    pub fn progress(&self) -> Option<(Progress, Duration)> {
        self.running.as_ref().map(|running| (running.control.progress(), running.started.elapsed()))
    }

    /// Shows a finished scan, unless it was cancelled or replaced in the meantime.
    /// Returns the report that is no longer shown.
    pub fn finish_scan(&mut self, number: ScanNumber, report: ScanReport) -> Option<Arc<ScanReport>> {
        let running = self.running.take_if(|running| running.number == number)?;
        // These point into the old tree.
        self.hovered = None;
        if let Some(search) = &mut self.search {
            search.matches = None;
        }
        let old = self.browser.as_ref().map(|browser| Arc::clone(browser.report()));
        match &mut self.browser {
            Some(browser) if running.target == self.target => browser.replace_report(report),
            _ => self.browser = Some(Browser::new(report)),
        }
        self.target = running.target;
        old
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
        let is_current = self.browser.as_ref().is_some_and(|browser| Arc::ptr_eq(browser.report(), report));
        if let Some(search) = self.search.as_mut().filter(|search| is_current && search.text == text) {
            search.matches = (!text.trim().is_empty()).then_some(matches);
            search.selected = 0;
        }
    }

    pub fn matches(&self) -> Option<&Matches> {
        self.search.as_ref()?.matches.as_ref()
    }

    /// What the list shows: the matches of a search, or else the open folder.
    pub fn rows(&self) -> &[NodeId] {
        match (self.matches(), &self.browser) {
            (Some(matches), _) => &matches.listed,
            (None, Some(browser)) => browser.entries(),
            (None, None) => &[],
        }
    }

    pub fn selected_row(&self) -> usize {
        match (&self.search, &self.browser) {
            (Some(search), _) if search.matches.is_some() => search.selected,
            (_, Some(browser)) => browser.selected(),
            _ => 0,
        }
    }

    pub fn selected_node(&self) -> Option<NodeId> {
        self.rows().get(self.selected_row()).copied()
    }

    pub fn select(&mut self, movement: Movement) {
        let position = movement.apply(self.selected_row(), self.rows().len());
        self.select_row(position);
    }

    pub fn select_row(&mut self, position: usize) {
        let Some(&node) = self.rows().get(position) else { return };
        match &mut self.search {
            Some(search) if search.matches.is_some() => search.selected = position,
            _ => self.with_browser(|browser| browser.show(node)),
        }
    }

    /// Opens the selected folder. A match of a search is shown in its folder instead.
    pub fn open_selected(&mut self) {
        let Some(node) = self.selected_node() else { return };
        if self.matches().is_some() {
            self.show(node);
        } else {
            self.open_folder(node);
        }
    }

    pub fn open_folder(&mut self, folder: NodeId) {
        self.end_search();
        self.with_browser(|browser| browser.open(folder));
    }

    /// Opens the folder that holds the entry and selects the entry.
    pub fn show(&mut self, entry: NodeId) {
        self.end_search();
        self.with_browser(|browser| browser.show(entry));
    }

    pub fn leave_folder(&mut self) {
        self.end_search();
        self.with_browser(Browser::leave_folder);
    }

    fn with_browser(&mut self, change: impl FnOnce(&mut Browser)) {
        self.notice = None;
        if let Some(browser) = &mut self.browser {
            change(browser);
        }
    }
}

#[cfg(test)]
mod tests;
