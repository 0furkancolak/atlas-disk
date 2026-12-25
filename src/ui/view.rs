//! Draws the screens.

mod map;
mod text;

use std::time::Duration;

use ratatui::Frame;
use ratatui::layout::{Constraint, Layout, Position, Rect};
use ratatui::style::{Color, Style, Stylize};
use ratatui::text::Line;
use ratatui::widgets::{List, Paragraph, Wrap};

use super::screen::{Screen, Search};
use crate::browser::Browser;
use crate::format;
use crate::scan::{Progress, ScanReport};
use crate::tree::{Node, NodeId, ROOT};

const QUIT_HELP: &str = "q quit";
const KEY_HELP: &str = "up/down select  enter open  backspace back  r rescan  / search";
/// Columns that the size and the share take up in the list.
const NUMBERS_WIDTH: usize = 19;
/// The list leaves out the numbers when fewer columns than this remain for the name.
const MIN_NAME_WIDTH: usize = 5;
/// The full name of the selection may use one line out of this many.
const LINES_PER_NAME_LINE: usize = 3;
const SELECTED: Style = Style::new().fg(Color::Black).bg(Color::White);
/// Narrower terminals show the list below the treemap instead of beside it.
const SIDE_BY_SIDE_WIDTH: u16 = 70;

pub fn draw_progress(frame: &mut Frame, progress: &Progress, elapsed: Duration) {
    let lines = vec![
        Line::from(format!("Scanning... {} s", elapsed.as_secs())).bold(),
        Line::from(format::count(progress.files, "file")),
        Line::from(format::count(progress.folders, "folder")),
        Line::from(format::size(progress.bytes)),
        Line::from(format!("{} unreadable", format::count(progress.unreadable, "folder"))),
        Line::from("q quit").dim(),
    ];
    frame.render_widget(Paragraph::new(lines), frame.area());
}

/// What a click can hit, with its position in the list.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Hit {
    Entry(usize),
    Match(usize),
}

struct Areas {
    path: Rect,
    summary: Rect,
    map: Rect,
    list: Rect,
    name: Rect,
    footer: Rect,
}

impl Areas {
    fn new(screen: Rect, name_lines: usize) -> Self {
        let rows = [
            Constraint::Length(1),
            Constraint::Length(1),
            Constraint::Min(0),
            Constraint::Length(name_lines as u16),
            Constraint::Length(1),
        ];
        let [path, summary, body, name, footer] = Layout::vertical(rows).areas(screen);
        let [map, list] = split_body(body);
        Self { path, summary, map, list, name, footer }
    }
}

pub fn draw_screen(frame: &mut Frame, screen: &Screen) {
    let browser = &screen.browser;
    let Some(search) = &screen.search else {
        draw_browser(frame, browser, screen.notice.as_deref());
        if screen.filter.is_active() {
            let summary = Areas::new(frame.area(), 0).summary;
            frame.render_widget(Line::from("filtered").right_aligned().yellow(), summary);
        }
        return;
    };
    let selected = search.matches.listed.get(search.selected).copied();
    let selected_name = selected_name_lines(browser, selected, frame.area());
    let areas = Areas::new(frame.area(), selected_name.len());
    draw_path(frame, areas.path, browser);
    frame.render_widget(Line::from(matches_text(search)), areas.summary);
    map::draw(frame, areas.map, browser);
    draw_rows(frame, areas.list, browser, &Rows::of_search(browser, search));
    frame.render_widget(Paragraph::new(selected_name), areas.name);
    let help = "  enter show  esc end search".dim();
    let input = format!("Search: {}_", search.text).bold();
    frame.render_widget(Line::from(vec![input, help]), areas.footer);
}

/// `notice` tells the outcome of the last action. It takes the place of the warnings.
pub fn draw_browser(frame: &mut Frame, browser: &Browser, notice: Option<&str>) {
    let selected_name = selected_name_lines(browser, browser.selected_entry(), frame.area());
    let areas = Areas::new(frame.area(), selected_name.len());
    draw_path(frame, areas.path, browser);
    frame.render_widget(Line::from(summary_text(browser)), areas.summary);
    map::draw(frame, areas.map, browser);
    draw_list(frame, areas.list, browser);
    frame.render_widget(Paragraph::new(selected_name), areas.name);
    frame.render_widget(footer_line(browser.report(), notice), areas.footer);
}

/// What is drawn at a position of a terminal with this area.
pub fn hit_at(screen: &Screen, area: Rect, position: Position) -> Option<Hit> {
    let browser = &screen.browser;
    let (selected, rows, hit): (_, _, fn(usize) -> Hit) = match &screen.search {
        Some(search) => {
            let selected = search.matches.listed.get(search.selected).copied();
            (selected, Rows::of_search(browser, search), Hit::Match)
        }
        None => (browser.selected_entry(), Rows::of_folder(browser), Hit::Entry),
    };
    let areas = Areas::new(area, selected_name_lines(browser, selected, area).len());
    if areas.list.contains(position) {
        let row = usize::from(position.y - areas.list.y) + rows.first_visible(areas.list);
        return (row < rows.nodes.len()).then(|| hit(row));
    }
    map::entry_at(browser, areas.map, position).map(Hit::Entry)
}

/// The full name of the selection, because the list may have to cut it.
fn selected_name_lines(browser: &Browser, selected: Option<NodeId>, screen: Rect) -> Vec<Line<'static>> {
    let name = selected.map(|entry| format::label(browser.node(entry)));
    let max_lines = (usize::from(screen.height) / LINES_PER_NAME_LINE).max(1);
    let lines = text::wrap_at_most(&name.unwrap_or_default(), usize::from(screen.width), max_lines);
    lines.into_iter().map(Line::from).collect()
}

fn split_body(body: Rect) -> [Rect; 2] {
    let parts = [Constraint::Percentage(60), Constraint::Percentage(40)];
    if body.width >= SIDE_BY_SIDE_WIDTH {
        Layout::horizontal(parts).spacing(1).areas(body)
    } else {
        Layout::vertical(parts).areas(body)
    }
}

fn draw_path(frame: &mut Frame, area: Rect, browser: &Browser) {
    let path = browser.report().tree.path(browser.folder());
    let line = Line::from(format::clean_name(path.as_os_str())).bold();
    // The end of a long path matters most, and right alignment cuts off the start.
    let is_too_long = line.width() > usize::from(area.width);
    frame.render_widget(if is_too_long { line.right_aligned() } else { line }, area);
}

fn summary_text(browser: &Browser) -> String {
    let size = format::size(browser.node(browser.folder()).size);
    let count = browser.entries().len();
    let entries = if count == 1 { "1 entry".to_string() } else { format!("{count} entries") };
    let incomplete = if browser.read_error().is_some() { ", not fully read" } else { "" };
    format!("{size} in {entries}{incomplete}")
}

fn matches_text(search: &Search) -> String {
    let (listed, total) = (search.matches.listed.len(), search.matches.total);
    match total {
        _ if search.text.trim().is_empty() => "Type a part of a name".to_string(),
        1 => "1 match".to_string(),
        _ if listed < total => format!("{total} matches, {listed} largest shown"),
        _ => format!("{total} matches"),
    }
}

fn footer_line(report: &ScanReport, notice: Option<&str>) -> Line<'static> {
    // Warnings can push the rest of the help off a narrow screen, but not the way out.
    let mut parts = vec![QUIT_HELP.bold(), "  ".into()];
    if let Some(notice) = notice {
        parts.push(notice.to_string().yellow());
        return Line::from(parts);
    }
    if !report.unreadable.is_empty() {
        parts.push(format!("{} unreadable  ", format::count(report.unreadable.len(), "folder")).yellow());
    }
    if report.skipped_mounts > 0 {
        parts.push(format!("{} skipped  ", format::count(report.skipped_mounts, "mount point")).yellow());
    }
    parts.push(KEY_HELP.dim());
    Line::from(parts)
}

fn draw_list(frame: &mut Frame, area: Rect, browser: &Browser) {
    let entries = browser.entries();
    if entries.is_empty() {
        let message = match browser.read_error() {
            Some(error) => format!("(could not be read: {error})"),
            None => "(empty folder)".to_string(),
        };
        frame.render_widget(Paragraph::new(message).wrap(Wrap { trim: true }), area);
        return;
    }
    draw_rows(frame, area, browser, &Rows::of_folder(browser));
}

/// The rows of a list, whether they fit or not.
struct Rows<'a> {
    nodes: &'a [NodeId],
    selected: usize,
    /// The size that the shares refer to.
    whole_size: u64,
}

impl<'a> Rows<'a> {
    fn of_folder(browser: &'a Browser) -> Self {
        let whole_size = browser.node(browser.folder()).size;
        Self { nodes: browser.entries(), selected: browser.selected(), whole_size }
    }

    /// Matches come from different folders, so their shares refer to the whole scan.
    fn of_search(browser: &Browser, search: &'a Search) -> Self {
        let whole_size = browser.node(ROOT).size;
        Self { nodes: &search.matches.listed, selected: search.selected, whole_size }
    }

    fn first_visible(&self, area: Rect) -> usize {
        first_visible(self.selected, self.nodes.len(), usize::from(area.height))
    }
}

fn draw_rows(frame: &mut Frame, area: Rect, browser: &Browser, rows: &Rows) {
    let first = rows.first_visible(area);
    // Only visible rows are built, because a folder can hold millions of entries.
    let visible = rows.nodes.iter().enumerate().skip(first).take(usize::from(area.height));
    let lines = visible.map(|(position, &entry)| {
        let line = Line::from(row_text(browser.node(entry), rows.whole_size, usize::from(area.width)));
        if position == rows.selected { line.style(SELECTED) } else { line }
    });
    frame.render_widget(List::new(lines), area);
}

/// Keeps the selection in the middle, except near both ends of the list.
fn first_visible(selected: usize, count: usize, height: usize) -> usize {
    selected.saturating_sub(height / 2).min(count.saturating_sub(height))
}

fn row_text(node: &Node, folder_size: u64, columns: usize) -> String {
    let name = format::label(node);
    if columns < NUMBERS_WIDTH + MIN_NAME_WIDTH {
        return text::shorten(&name, columns);
    }
    let (size, share) = (format::size(node.size), format::percent(node.size, folder_size));
    format!("{size:>11} {share:>6} {}", text::shorten(&name, columns - NUMBERS_WIDTH))
}

#[cfg(test)]
mod tests;
