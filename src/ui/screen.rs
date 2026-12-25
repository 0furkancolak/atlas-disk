//! What the treemap screen shows and how each action changes it.

use ratatui::layout::Rect;

use super::keys::{self, Action};
use super::view::{self, Hit};
use crate::browser::{Browser, Movement};
use crate::date;
use crate::filter::Filter;
use crate::scan::ScanReport;
use crate::search::{self, Matches};
use crate::tree::NodeId;

/// Rows that one step of the mouse wheel moves.
const WHEEL_STEP: usize = 3;

/// Why the user left the treemap.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Request {
    Quit,
    Rescan,
}

#[derive(Debug, Default)]
pub struct Search {
    pub text: String,
    pub matches: Matches,
    pub selected: usize,
}

pub struct Screen {
    pub browser: Browser,
    pub filter: Filter,
    pub search: Option<Search>,
    /// Outcome of the last action, until the next one.
    pub notice: Option<String>,
}

impl Screen {
    pub fn new(report: ScanReport, filter: Filter) -> Self {
        Self { browser: Browser::new(filtered(report, filter)), filter, search: None, notice: None }
    }

    pub fn replace_report(&mut self, report: ScanReport) {
        self.browser.replace_report(filtered(report, self.filter));
        self.search = None;
    }

    pub fn action_for(&self, key: ratatui::crossterm::event::KeyEvent) -> Option<Action> {
        if self.search.is_some() { keys::search_action_for(key) } else { keys::action_for(key) }
    }

    /// `area` is the whole terminal, which tells what a click hits.
    pub fn apply(&mut self, action: Action, area: Rect) -> Option<Request> {
        self.notice = None;
        match action {
            Action::Quit => return Some(Request::Quit),
            Action::Rescan => return Some(Request::Rescan),
            Action::Select(movement) => self.select(movement),
            Action::ScrollUp => self.repeat(Movement::Previous),
            Action::ScrollDown => self.repeat(Movement::Next),
            Action::Open => self.open_selected(),
            Action::Leave => {
                self.search = None;
                self.browser.leave_folder();
            }
            Action::StartSearch => self.search = Some(Search::default()),
            Action::EndSearch => self.search = None,
            Action::Type(character) => self.edit_search(|text| text.push(character)),
            Action::DeleteCharacter => self.edit_search(|text| {
                text.pop();
            }),
            Action::Click(position) => {
                if let Some(hit) = view::hit_at(self, area, position) {
                    self.click(hit);
                }
            }
        }
        None
    }

    fn repeat(&mut self, movement: Movement) {
        for _ in 0..WHEEL_STEP {
            self.select(movement);
        }
    }

    fn select(&mut self, movement: Movement) {
        match &mut self.search {
            Some(search) => search.selected = movement.apply(search.selected, search.matches.listed.len()),
            None => self.browser.select(movement),
        }
    }

    /// Opens the selected folder. A match of a search is shown in its folder instead.
    fn open_selected(&mut self) {
        match &self.search {
            Some(_) => {
                if let Some(entry) = self.selected_match() {
                    self.browser.show(entry);
                }
                self.search = None;
            }
            None => self.browser.open_selected(),
        }
    }

    fn selected_match(&self) -> Option<NodeId> {
        let search = self.search.as_ref()?;
        search.matches.listed.get(search.selected).copied()
    }

    fn edit_search(&mut self, edit: impl FnOnce(&mut String)) {
        let Some(search) = &mut self.search else { return };
        edit(&mut search.text);
        search.matches = search::find(&self.browser.report().tree, &search.text);
        search.selected = 0;
    }

    /// The first click selects and the second one opens.
    fn click(&mut self, hit: Hit) {
        match hit {
            Hit::Entry(position) => {
                let Some(&entry) = self.browser.entries().get(position) else { return };
                self.search = None;
                if self.browser.selected() == position {
                    self.browser.open(entry);
                } else {
                    self.browser.show(entry);
                }
            }
            Hit::Match(position) => {
                let Some(search) = &mut self.search else { return };
                if search.selected == position {
                    self.open_selected();
                } else {
                    search.selected = position;
                }
            }
        }
    }
}

fn filtered(report: ScanReport, filter: Filter) -> ScanReport {
    if filter.is_active() { filter.apply(&report, date::now()) } else { report }
}

#[cfg(test)]
mod tests;
