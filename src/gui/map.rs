//! Draws the nested treemap and finds the entry under the mouse.

use std::cell::RefCell;
use std::rc::Rc;
use std::sync::Arc;

use gpui::{
    App, BorderStyle, Bounds, Canvas, ContentMask, Hsla, Pixels, Point, ShapedLine, SharedString, Styled,
    TextAlign, TextRun, Window, canvas, fill, outline, point, px, size,
};

use super::theme::Theme;
use crate::browser::Browser;
use crate::format;
use crate::scan::ScanReport;
use crate::tree::{Node, NodeId, NodeKind};
use crate::treemap::Tile;
use crate::treemap::nested::{NestedTile, Spacing, layout_folder, tile_at};

const SPACING: Spacing = Spacing { header: 18.0, padding: 3.0, min_inner_side: 12.0, min_area: 20.0 };
const FONT_SIZE: Pixels = px(11.);
const LINE_HEIGHT: Pixels = px(16.);
const TEXT_INSET: Pixels = px(4.);
/// Labels in narrower tiles would be nothing but an ellipsis.
const MIN_LABEL_WIDTH: Pixels = px(30.);
const ELLIPSIS: &str = "…";

/// The tiles of the last frame. They are laid out again only when something changed.
#[derive(Clone, Default)]
pub struct Map(Rc<RefCell<Layout>>);

#[derive(Default)]
struct Layout {
    bounds: Bounds<Pixels>,
    source: Option<(Arc<ScanReport>, NodeId)>,
    tiles: Rc<Vec<NestedTile>>,
}

/// Which entries stand out.
#[derive(Debug, Clone, Copy)]
pub struct Highlights {
    pub selected: Option<NodeId>,
    pub hovered: Option<NodeId>,
}

impl Map {
    /// The innermost entry at a position in the window.
    pub fn node_at(&self, position: Point<Pixels>) -> Option<NodeId> {
        let layout = self.0.borrow();
        let relative = position - layout.bounds.origin;
        tile_at(&layout.tiles, relative.x.into(), relative.y.into()).map(|nested| nested.node)
    }

    /// Frees the report that was drawn last. Needed when it is replaced.
    pub fn clear(&self) {
        *self.0.borrow_mut() = Layout::default();
    }

    pub fn element(
        &self,
        browser: &Browser,
        highlights: Highlights,
        theme: Theme,
    ) -> Canvas<Rc<Vec<NestedTile>>> {
        let layout = Rc::clone(&self.0);
        let report = Arc::clone(browser.report());
        let folder = browser.folder();
        let drawn_report = Arc::clone(&report);
        canvas(
            move |bounds, _, _| layout.borrow_mut().update(bounds, &report, folder),
            move |bounds, tiles, window, cx| {
                window.with_content_mask(Some(ContentMask { bounds }), |window| {
                    let painter = Painter { report: &drawn_report, origin: bounds.origin, theme, highlights };
                    painter.paint(&tiles, window, cx);
                });
            },
        )
        .size_full()
    }
}

impl Layout {
    fn update(
        &mut self,
        bounds: Bounds<Pixels>,
        report: &Arc<ScanReport>,
        folder: NodeId,
    ) -> Rc<Vec<NestedTile>> {
        let is_same_source = self
            .source
            .as_ref()
            .is_some_and(|(old_report, old_folder)| Arc::ptr_eq(old_report, report) && *old_folder == folder);
        if !is_same_source || self.bounds.size != bounds.size {
            let area = Tile::new(bounds.size.width.into(), bounds.size.height.into());
            self.tiles = Rc::new(layout_folder(&report.tree, folder, area, &SPACING));
            self.source = Some((Arc::clone(report), folder));
        }
        self.bounds = bounds;
        Rc::clone(&self.tiles)
    }
}

struct Painter<'a> {
    report: &'a ScanReport,
    origin: Point<Pixels>,
    theme: Theme,
    highlights: Highlights,
}

impl Painter<'_> {
    fn paint(&self, tiles: &[NestedTile], window: &mut Window, cx: &mut App) {
        for nested in tiles {
            let bounds = self.bounds_of(&nested.tile);
            window.paint_quad(fill(bounds, self.theme.tile(nested.branch, nested.depth)));
            window.paint_quad(outline(bounds, self.theme.background, BorderStyle::Solid));
            self.paint_labels(self.report.tree.node(nested.node), bounds, window, cx);
        }
        // On top of everything, because inner tiles would cover the frame of their folder.
        self.paint_frame(tiles, self.highlights.selected, self.theme.accent, window);
        self.paint_frame(tiles, self.highlights.hovered, self.theme.text, window);
    }

    fn bounds_of(&self, tile: &Tile) -> Bounds<Pixels> {
        let position = point(px(tile.left as f32), px(tile.top as f32));
        let extent = size(px(tile.width() as f32), px(tile.height() as f32));
        Bounds::new(self.origin + position, extent)
    }

    fn paint_frame(&self, tiles: &[NestedTile], node: Option<NodeId>, color: Hsla, window: &mut Window) {
        let Some(nested) = tiles.iter().find(|nested| Some(nested.node) == node) else { return };
        let frame = outline(self.bounds_of(&nested.tile), color, BorderStyle::Solid);
        window.paint_quad(frame.border_widths(px(2.)));
    }

    /// Folders have room for one line above their contents, files for two.
    fn paint_labels(&self, node: &Node, bounds: Bounds<Pixels>, window: &mut Window, cx: &mut App) {
        let width = bounds.size.width - TEXT_INSET * 2.;
        if width < MIN_LABEL_WIDTH || bounds.size.height < LINE_HEIGHT {
            return;
        }
        let first_line = bounds.origin + point(TEXT_INSET, px(1.));
        let name = shape_to_fit(&format::clean_name(&node.name), width, self.theme.text, window);
        paint_line(&name, first_line, window, cx);

        let text = format::size(node.size);
        let is_folder = node.kind == NodeKind::Folder;
        let muted = if is_folder { self.theme.text.opacity(0.7) } else { self.theme.text };
        let size_text = shape(&text, muted, window);
        if is_folder {
            if name.width() + TEXT_INSET * 2. + size_text.width() <= width {
                let position = first_line + point(name.width() + TEXT_INSET * 2., px(0.));
                paint_line(&size_text, position, window, cx);
            }
        } else if size_text.width() <= width && bounds.size.height >= LINE_HEIGHT * 2. {
            paint_line(&size_text, first_line + point(px(0.), LINE_HEIGHT), window, cx);
        }
    }
}

fn shape(text: &str, color: Hsla, window: &Window) -> ShapedLine {
    let run = TextRun {
        len: text.len(),
        font: window.text_style().font(),
        color,
        background_color: None,
        underline: None,
        strikethrough: None,
    };
    window.text_system().shape_line(SharedString::from(text.to_string()), FONT_SIZE, &[run], None)
}

/// Cuts text that is too wide and marks the cut.
fn shape_to_fit(text: &str, width: Pixels, color: Hsla, window: &Window) -> ShapedLine {
    let whole = shape(text, color, window);
    if whole.width() <= width {
        return whole;
    }
    let available = width - shape(ELLIPSIS, color, window).width();
    let end = whole.index_for_x(available).unwrap_or(0);
    shape(&format!("{}{ELLIPSIS}", &text[..end]), color, window)
}

/// A line that cannot be drawn, for example without any font, is left out.
fn paint_line(line: &ShapedLine, origin: Point<Pixels>, window: &mut Window, cx: &mut App) {
    let _ = line.paint(origin, LINE_HEIGHT, TextAlign::Left, None, window, cx);
}
