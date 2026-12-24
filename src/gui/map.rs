//! Draws the nested treemap and finds the entry under the mouse.

use std::cell::RefCell;
use std::rc::Rc;
use std::sync::Arc;

use gpui::{
    App, BorderStyle, Bounds, Canvas, ContentMask, FontWeight, Hsla, Pixels, Point, ShapedLine, SharedString,
    Styled, TextAlign, TextRun, Window, canvas, fill, outline, point, px, size,
};

use super::theme::{Theme, TileKind};
use super::widgets::SMALL_SIZE;
use crate::browser::Browser;
use crate::format;
use crate::scan::ScanReport;
use crate::tree::{Node, NodeId, NodeKind};
use crate::treemap::Tile;
use crate::treemap::nested::{NestedTile, Spacing, layout_folder, tile_at};

const MIN_LABELLED_WIDTH: f32 = 64.;
const SPACING: Spacing = Spacing {
    header: 24.0,
    min_header_width: MIN_LABELLED_WIDTH as f64,
    padding: 3.0,
    min_inner_side: 12.0,
    min_area: 24.0,
};
const LINE_HEIGHT: Pixels = px(16.);
const TEXT_INSET: Pixels = px(8.);
const LABEL_TOP: Pixels = px(5.);
/// Free space around each tile, so that neighbours are apart twice as far.
const TILE_MARGIN: Pixels = px(1.);
const MAX_RADIUS: Pixels = px(6.);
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
            let node = self.report.tree.node(nested.node);
            let kind = match node.kind {
                NodeKind::Folder => TileKind::Folder { depth: nested.depth },
                NodeKind::File | NodeKind::ExtraHardLink => TileKind::File,
            };
            let bounds = self.bounds_of(&nested.tile);
            let color = self.theme.tile(nested.branch, kind);
            window.paint_quad(fill(bounds, color).corner_radii(radius(&bounds)));
            self.paint_labels(node, bounds, window, cx);
        }
        // On top of everything, because inner tiles would cover the frame of their folder.
        self.paint_frame(tiles, self.highlights.hovered, self.theme.text.opacity(0.6), window);
        self.paint_frame(tiles, self.highlights.selected, self.theme.accent, window);
    }

    fn bounds_of(&self, tile: &Tile) -> Bounds<Pixels> {
        let position = point(px(tile.left as f32), px(tile.top as f32));
        let extent = size(px(tile.width() as f32), px(tile.height() as f32));
        let bounds = Bounds::new(self.origin + position, extent);
        bounds.inset(TILE_MARGIN.min(shorter_side(&bounds) / 8.))
    }

    fn paint_frame(&self, tiles: &[NestedTile], node: Option<NodeId>, color: Hsla, window: &mut Window) {
        let Some(nested) = tiles.iter().find(|nested| Some(nested.node) == node) else { return };
        let bounds = self.bounds_of(&nested.tile);
        let frame = outline(bounds, color, BorderStyle::Solid);
        window.paint_quad(frame.border_widths(px(2.)).corner_radii(radius(&bounds)));
    }

    /// Folders have room for one line above their contents, files for two.
    fn paint_labels(&self, node: &Node, bounds: Bounds<Pixels>, window: &mut Window, cx: &mut App) {
        let has_room = bounds.size.width >= px(MIN_LABELLED_WIDTH) - TILE_MARGIN * 2.
            && bounds.size.height >= LINE_HEIGHT + LABEL_TOP;
        if !has_room {
            return;
        }
        let width = bounds.size.width - TEXT_INSET * 2.;
        let first_line = bounds.origin + point(TEXT_INSET, LABEL_TOP);
        let is_folder = node.kind == NodeKind::Folder;
        let weight = if is_folder { FontWeight::SEMIBOLD } else { FontWeight::MEDIUM };
        let name = Label { weight, color: self.theme.text };
        let name = name.shape_to_fit(&format::clean_name(&node.name), width, window);
        paint_line(&name, first_line, window, cx);

        let size_label = Label { weight: FontWeight::NORMAL, color: self.theme.text.opacity(0.75) };
        let size_text = size_label.shape(&format::size(node.size), window);
        let size_position = if is_folder {
            let is_beside = name.width() + TEXT_INSET + size_text.width() <= width;
            is_beside.then(|| point(name.width() + TEXT_INSET, px(0.)))
        } else {
            let is_below = size_text.width() <= width && bounds.size.height >= LINE_HEIGHT * 2. + LABEL_TOP;
            is_below.then(|| point(px(0.), LINE_HEIGHT))
        };
        if let Some(offset) = size_position {
            paint_line(&size_text, first_line + offset, window, cx);
        }
    }
}

fn shorter_side(bounds: &Bounds<Pixels>) -> Pixels {
    bounds.size.width.min(bounds.size.height)
}

fn radius(bounds: &Bounds<Pixels>) -> Pixels {
    MAX_RADIUS.min(shorter_side(bounds) / 4.)
}

/// How a line of text looks.
struct Label {
    weight: FontWeight,
    color: Hsla,
}

impl Label {
    fn shape(&self, text: &str, window: &Window) -> ShapedLine {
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
    fn shape_to_fit(&self, text: &str, width: Pixels, window: &Window) -> ShapedLine {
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
fn paint_line(line: &ShapedLine, origin: Point<Pixels>, window: &mut Window, cx: &mut App) {
    let _ = line.paint(origin, LINE_HEIGHT, TextAlign::Left, None, window, cx);
}
