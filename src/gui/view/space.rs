//! Where the panels float, and what the chart has left between them.

use gpui::{Bounds, Edges, Pixels, Point, Size, px};

use crate::gui::chart::{self, Shape};

/// Distance of everything that floats from the edges of the window.
pub const EDGE: Pixels = px(16.);
pub const GAP: Pixels = px(8.);
pub const BAR_HEIGHT: Pixels = px(48.);
pub const NOTE_HEIGHT: Pixels = px(32.);
pub const RAIL_WIDTH: Pixels = px(48.);
pub const PANEL_WIDTH: Pixels = px(320.);
pub const PLATE_WIDTH: Pixels = px(256.);

/// Below this width the bars at the top need two rows, and panels cover the chart.
const MIN_WIDE: Pixels = px(860.);
/// Enough for the chart between a panel and a plate.
const MIN_EXTRA_WIDE: Pixels = px(1160.);
const MIN_TALL: Pixels = px(560.);
const MIN_FOR_LEGEND: Pixels = px(560.);
/// Lower windows with two rows at the top leave out the path.
const MIN_FOR_PATH_ROW: Pixels = px(400.);

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum WidthClass {
    Narrow,
    Wide,
    ExtraWide,
}

#[derive(Debug, Clone, Copy)]
pub struct Space {
    window: Size<Pixels>,
    width: WidthClass,
    pub margins: Edges<Pixels>,
    pub shows_plates: bool,
    pub shows_path: bool,
}

impl Space {
    pub fn new(window: Size<Pixels>, shape: Shape, shows_panel: bool, shows_notes: bool) -> Self {
        let width = match window.width {
            width if width >= MIN_EXTRA_WIDE => WidthClass::ExtraWide,
            width if width >= MIN_WIDE => WidthClass::Wide,
            _ => WidthClass::Narrow,
        };
        let shows_plates = window.height >= MIN_TALL
            && match width {
                WidthClass::ExtraWide => true,
                WidthClass::Wide => !shows_panel,
                WidthClass::Narrow => false,
            };
        let bar = EDGE + BAR_HEIGHT + GAP;
        let rail = EDGE + RAIL_WIDTH + EDGE;
        let is_narrow = width == WidthClass::Narrow;
        let left = if shows_panel && !is_narrow { rail + PANEL_WIDTH + GAP } else { rail };
        // Rings leave the corners free, so the plate fits there without a margin.
        let needs_room = shows_plates && (shows_panel || shape == Shape::Tiles);
        let right = if needs_room { EDGE + PLATE_WIDTH + EDGE } else { EDGE };
        let shows_path = !is_narrow || window.height >= MIN_FOR_PATH_ROW;
        let top = if is_narrow && shows_path { bar + BAR_HEIGHT + GAP } else { bar };
        let bottom = if shows_notes { bar + NOTE_HEIGHT + GAP } else { bar };
        let margins = Edges { top: top + GAP, right, bottom: bottom + GAP, left };
        Self { window, width, margins, shows_plates, shows_path }
    }

    pub fn is_narrow(&self) -> bool {
        self.width == WidthClass::Narrow
    }

    pub fn has_legend(&self) -> bool {
        self.window.width >= MIN_FOR_LEGEND
    }

    pub fn is_extra_wide(&self) -> bool {
        self.width == WidthClass::ExtraWide
    }

    /// Below the bars at the top.
    pub fn side_top(&self) -> Pixels {
        self.margins.top - GAP
    }

    /// Above the dock.
    pub fn side_bottom(&self) -> Pixels {
        EDGE + BAR_HEIGHT + GAP
    }

    pub fn chart(&self) -> Bounds<Pixels> {
        chart::free_area(Bounds::new(Point::default(), self.window), self.margins)
    }
}

#[cfg(test)]
mod tests;
