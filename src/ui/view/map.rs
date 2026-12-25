//! Draws the open folder as a treemap.

use ratatui::Frame;
use ratatui::layout::{Position, Rect};
use ratatui::style::{Color, Style};
use ratatui::text::Line;
use ratatui::widgets::Block;

use super::SELECTED;
use super::text::{shorten, width};
use crate::browser::Browser;
use crate::format;
use crate::tree::Node;
use crate::treemap::{self, Tile};

/// A terminal cell is about twice as high as it is wide.
const CELL_HEIGHT: f64 = 2.0;
/// Dark backgrounds from the 256 colour palette, which the macOS Terminal supports too.
const TILE_COLORS: [Color; 7] = [
    Color::Indexed(24),
    Color::Indexed(130),
    Color::Indexed(29),
    Color::Indexed(90),
    Color::Indexed(238),
    Color::Indexed(88),
    Color::Indexed(61),
];

pub fn draw(frame: &mut Frame, area: Rect, browser: &Browser) {
    let entries = browser.entries();
    for (position, cells) in cell_layout(&entry_sizes(browser), area).into_iter().enumerate() {
        if cells.is_empty() {
            continue;
        }
        let node = browser.node(entries[position]);
        let style = if position == browser.selected() { SELECTED } else { tile_style(position) };
        frame.render_widget(Block::new().style(style), cells);
        for (row, text) in cells.rows().zip(tile_texts(node, usize::from(cells.width))) {
            frame.render_widget(Line::from(text), row);
        }
    }
}

/// The position in the list of the entry whose tile is there.
pub fn entry_at(browser: &Browser, area: Rect, position: Position) -> Option<usize> {
    cell_layout(&entry_sizes(browser), area).iter().position(|cells| cells.contains(position))
}

fn entry_sizes(browser: &Browser) -> Vec<u64> {
    browser.entries().iter().map(|&entry| browser.node(entry).size).collect()
}

/// The name, and the size if it fits: "17." instead of "17.7 MiB" would be misread.
fn tile_texts(node: &Node, columns: usize) -> Vec<String> {
    let mut texts = vec![shorten(&format::label(node), columns)];
    let size = format::size(node.size);
    if width(&size) <= columns {
        texts.push(size);
    }
    texts
}

fn tile_style(position: usize) -> Style {
    Style::new().fg(Color::White).bg(TILE_COLORS[position % TILE_COLORS.len()])
}

/// One rectangle per size. Entries too small for a single cell get an empty one.
pub fn cell_layout(sizes: &[u64], area: Rect) -> Vec<Rect> {
    let bounds = Tile::new(f64::from(area.width), f64::from(area.height) * CELL_HEIGHT);
    treemap::layout(sizes, bounds).iter().map(|tile| to_cells(tile, area)).collect()
}

fn to_cells(tile: &Tile, area: Rect) -> Rect {
    // The values are never negative and never larger than the area, so they fit into u16.
    let left = tile.left.round() as u16;
    let right = tile.right.round() as u16;
    let top = (tile.top / CELL_HEIGHT).round() as u16;
    let bottom = (tile.bottom / CELL_HEIGHT).round() as u16;
    Rect::new(area.x + left, area.y + top, right - left, bottom - top)
}
