//! What there is room for in a window of some size.

use gpui::{Pixels, Size, px};

#[cfg(test)]
use crate::gui::widgets::{BAR_HEIGHT, ROW_HEIGHT};

pub const PANEL_WIDTH: Pixels = px(340.);
pub const DETAILS_HEIGHT: Pixels = px(64.);

/// In narrower windows the panel takes the place of the chart.
const MIN_WIDE: Pixels = px(760.);
const MIN_FOR_EVERYTHING: Pixels = px(760.);
const MIN_FOR_LEGEND_NAMES: Pixels = px(620.);
const MIN_HEIGHT_FOR_LEGEND: Pixels = px(400.);
const MIN_HEIGHT_FOR_DETAILS: Pixels = px(520.);

#[derive(Debug, Clone, Copy)]
pub struct Space {
    pub is_narrow: bool,
    pub shows_legend: bool,
    pub shows_details: bool,
    /// Without room for their names, the colours explain themselves in tooltips.
    pub has_legend_names: bool,
    /// The chart is wide enough for a sentence above it and for all details below it.
    pub is_chart_wide: bool,
}

impl Space {
    pub fn new(window: Size<Pixels>, shows_panel: bool) -> Self {
        let is_narrow = window.width < MIN_WIDE;
        let chart_width = chart_width(window.width, is_narrow, shows_panel);
        Self {
            is_narrow,
            shows_legend: window.height >= MIN_HEIGHT_FOR_LEGEND,
            shows_details: window.height >= MIN_HEIGHT_FOR_DETAILS,
            has_legend_names: chart_width >= MIN_FOR_LEGEND_NAMES,
            is_chart_wide: chart_width >= MIN_FOR_EVERYTHING,
        }
    }

    /// What the bars leave of the height of the window.
    #[cfg(test)]
    fn chart_height(&self, window_height: Pixels) -> Pixels {
        let legend = if self.shows_legend { ROW_HEIGHT } else { px(0.) };
        let details = if self.shows_details { DETAILS_HEIGHT } else { px(0.) };
        window_height - BAR_HEIGHT * 2. - legend - details - ROW_HEIGHT
    }
}

fn chart_width(window_width: Pixels, is_narrow: bool, shows_panel: bool) -> Pixels {
    if shows_panel && !is_narrow { window_width - PANEL_WIDTH } else { window_width }
}

#[cfg(test)]
mod tests;
