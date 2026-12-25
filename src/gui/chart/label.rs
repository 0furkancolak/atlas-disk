//! Single lines of text on the chart.

use gpui::{App, FontWeight, Hsla, Pixels, Point, ShapedLine, SharedString, TextAlign, TextRun, Window, px};

use crate::gui::widgets::SMALL_SIZE;

pub const LINE_HEIGHT: Pixels = px(16.);
const ELLIPSIS: &str = "…";

/// How a line of text looks.
pub struct Label {
    pub weight: FontWeight,
    pub color: Hsla,
}

impl Label {
    pub fn shape(&self, text: &str, window: &Window) -> ShapedLine {
        let mut font = window.text_style().font();
        font.weight = self.weight;
        let run = TextRun {
            len: text.len(),
            font,
            color: self.color,
            background_color: None,
            underline: None,
            strikethrough: None,
        };
        window.text_system().shape_line(SharedString::from(text.to_string()), SMALL_SIZE, &[run], None)
    }

    /// Cuts text that is too wide and marks the cut.
    pub fn shape_to_fit(&self, text: &str, width: Pixels, window: &Window) -> ShapedLine {
        let whole = self.shape(text, window);
        if whole.width() <= width {
            return whole;
        }
        let available = width - self.shape(ELLIPSIS, window).width();
        let end = whole.index_for_x(available).unwrap_or(0);
        self.shape(&format!("{}{ELLIPSIS}", &text[..end]), window)
    }
}

/// A line that cannot be drawn, for example without any font, is left out.
pub fn paint_line(line: &ShapedLine, origin: Point<Pixels>, window: &mut Window, cx: &mut App) {
    let _ = line.paint(origin, LINE_HEIGHT, TextAlign::Left, None, window, cx);
}
