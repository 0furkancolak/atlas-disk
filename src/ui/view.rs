//! Draws the screens.

mod map;
mod text;

use std::time::Duration;

use ratatui::Frame;
use ratatui::layout::{Constraint, Layout, Rect};
use ratatui::style::{Color, Style, Stylize};
use ratatui::text::Line;
use ratatui::widgets::{List, Paragraph, Wrap};

use crate::browser::Browser;
use crate::format;
use crate::scan::{Progress, ScanReport};
use crate::tree::{Node, NodeKind};

const QUIT_HELP: &str = "q quit";
const KEY_HELP: &str = "up/down select  enter open  backspace back  r rescan";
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

/// `notice` tells the outcome of the last action. It takes the place of the warnings.
pub fn draw_browser(frame: &mut Frame, browser: &Browser, notice: Option<&str>) {
    let selected_name = selected_name_lines(browser, frame.area());
    let rows = [
        Constraint::Length(1),
        Constraint::Length(1),
        Constraint::Min(0),
        Constraint::Length(selected_name.len() as u16),
        Constraint::Length(1),
    ];
    let [path, summary, body, name, footer] = Layout::vertical(rows).areas(frame.area());

    draw_path(frame, path, browser);
    frame.render_widget(Line::from(summary_text(browser)), summary);
    let [map, list] = split_body(body);
    map::draw(frame, map, browser);
    draw_list(frame, list, browser);
    frame.render_widget(Paragraph::new(selected_name), name);
    frame.render_widget(footer_line(browser.report(), notice), footer);
}

/// The full name of the selection, because the list may have to cut it.
fn selected_name_lines(browser: &Browser, screen: Rect) -> Vec<Line<'static>> {
    let name = browser.entries().get(browser.selected()).map(|&entry| label(browser.node(entry)));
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
    let height = usize::from(area.height);
    let first = first_visible(browser.selected(), entries.len(), height);
    let folder_size = browser.node(browser.folder()).size;
    // Only visible rows are built, because a folder can hold millions of entries.
    let rows = entries.iter().enumerate().skip(first).take(height).map(|(position, &entry)| {
        let line = Line::from(row_text(browser.node(entry), folder_size, usize::from(area.width)));
        if position == browser.selected() { line.style(SELECTED) } else { line }
    });
    frame.render_widget(List::new(rows), area);
}

/// Keeps the selection in the middle, except near both ends of the list.
fn first_visible(selected: usize, count: usize, height: usize) -> usize {
    selected.saturating_sub(height / 2).min(count.saturating_sub(height))
}

fn row_text(node: &Node, folder_size: u64, columns: usize) -> String {
    let name = label(node);
    if columns < NUMBERS_WIDTH + MIN_NAME_WIDTH {
        return text::shorten(&name, columns);
    }
    let (size, share) = (format::size(node.size), format::percent(node.size, folder_size));
    format!("{size:>11} {share:>6} {}", text::shorten(&name, columns - NUMBERS_WIDTH))
}

fn label(node: &Node) -> String {
    let name = format::clean_name(&node.name);
    match node.kind {
        NodeKind::Folder => format!("{name}/"),
        NodeKind::File => name,
        NodeKind::ExtraHardLink => format!("{name} (hard link)"),
    }
}

#[cfg(test)]
mod tests;
