//! Draws the nested treemap.

use gpui::{
    App, BorderStyle, Bounds, ContentMask, FontWeight, Hsla, Pixels, Window, fill, outline, point, px, size,
};

use super::Painter;
use super::label::{LINE_HEIGHT, Label, paint_line};
use super::zoom::{TileCamera, stretch};
use crate::format;
use crate::gui::palette::text_on;
use crate::gui::widgets::SMALL_SIZE;
use crate::tree::NodeId;
use crate::treemap::Tile;
use crate::treemap::nested::{NestedTile, Spacing};

const MIN_LABELLED_WIDTH: f32 = 64.;
pub const SPACING: Spacing = Spacing {
    header: 24.0,
    min_header_width: MIN_LABELLED_WIDTH as f64,
    padding: 3.0,
    min_inner_side: 12.0,
    min_area: 24.0,
};
const TEXT_INSET: Pixels = px(8.);
const LABEL_TOP: Pixels = px(5.);
/// Free space around each tile, so that neighbours are apart twice as far.
const TILE_MARGIN: Pixels = px(1.);

impl Painter<'_> {
    pub fn paint_tiles(&self, tiles: &[NestedTile], window: &mut Window, cx: &mut App) {
        for nested in tiles {
            let bounds = self.bounds_of(&nested.tile);
            let color = self.tile_color(nested);
            self.paint_tile(nested, bounds, 1., window);
            self.paint_tile_labels(nested, bounds, text_on(color), window, cx);
        }
        // On top of everything, because inner tiles would cover the frame of their folder.
        self.paint_tile_frame(tiles, self.style.selected, self.style.theme.accent, window);
        self.paint_tile_frame(tiles, self.style.hovered, self.style.theme.text, window);
    }

    pub fn paint_tile_zoom(
        &self,
        outer: &[NestedTile],
        inner: &[NestedTile],
        focus: &Tile,
        progress: f64,
        window: &mut Window,
        cx: &mut App,
    ) {
        let whole = Tile::new(self.area.size.width.into(), self.area.size.height.into());
        let camera = TileCamera::towards(whole, focus, progress);
        window.with_content_mask(Some(ContentMask { bounds: self.area }), |window| {
            for nested in outer {
                let bounds = self.bounds_of(&camera.project(&nested.tile));
                self.paint_tile(nested, bounds, 1., window);
            }
            // The inner folder is laid out for the whole area, so it fades in over the old tiles.
            let place = camera.project(focus);
            for nested in inner {
                let bounds = self.bounds_of(&stretch(&nested.tile, &whole, &place));
                let opacity = progress as f32;
                let color = self.tile_color(nested);
                self.paint_tile(nested, bounds, opacity, window);
                let text = text_on(color).opacity(opacity);
                self.paint_tile_labels(nested, bounds, text, window, cx);
            }
        });
    }

    /// A folder is a plain frame around its contents, so that the files stand out.
    fn paint_tile(&self, nested: &NestedTile, bounds: Bounds<Pixels>, opacity: f32, window: &mut Window) {
        window.paint_quad(fill(bounds, self.tile_color(nested).opacity(opacity)));
        if nested.has_contents {
            let border = self.style.theme.border.opacity(opacity);
            window.paint_quad(outline(bounds, border, BorderStyle::Solid));
        }
    }

    /// Folders that are too small to show their contents have the colour of what is in them.
    fn tile_color(&self, nested: &NestedTile) -> Hsla {
        if nested.has_contents {
            return self.style.theme.window;
        }
        self.color(nested.node, nested.depth)
    }

    fn bounds_of(&self, tile: &Tile) -> Bounds<Pixels> {
        let position = point(px(tile.left as f32), px(tile.top as f32));
        let extent = size(px(tile.width() as f32), px(tile.height() as f32));
        let bounds = Bounds::new(self.area.origin + position, extent);
        bounds.inset(TILE_MARGIN.min(shorter_side(&bounds) / 8.))
    }

    fn paint_tile_frame(&self, tiles: &[NestedTile], node: Option<NodeId>, color: Hsla, window: &mut Window) {
        let Some(nested) = tiles.iter().find(|nested| Some(nested.node) == node) else { return };
        let bounds = self.bounds_of(&nested.tile);
        let frame = outline(bounds, color, BorderStyle::Solid);
        window.paint_quad(frame.border_widths(px(2.)));
    }

    /// Folders with contents have room for one line above them, the others for two.
    fn paint_tile_labels(
        &self,
        nested: &NestedTile,
        bounds: Bounds<Pixels>,
        color: Hsla,
        window: &mut Window,
        cx: &mut App,
    ) {
        let has_room = bounds.size.width >= px(MIN_LABELLED_WIDTH) - TILE_MARGIN * 2.
            && bounds.size.height >= LINE_HEIGHT + LABEL_TOP;
        if !has_room {
            return;
        }
        let width = bounds.size.width - TEXT_INSET * 2.;
        let first_line = bounds.origin + point(TEXT_INSET, LABEL_TOP);
        let node = self.report.tree.node(nested.node);
        let weight = if nested.has_contents { FontWeight::SEMIBOLD } else { FontWeight::NORMAL };
        let name = Label { size: SMALL_SIZE, weight, color };
        let name = name.shape_to_fit(&format::clean_name(&node.name), width, window);
        paint_line(&name, first_line, window, cx);

        let size_text = Label { size: SMALL_SIZE, weight: FontWeight::NORMAL, color };
        let size_text = size_text.shape(&format::size(node.size), window);
        let offset = if nested.has_contents {
            let is_beside = name.width() + TEXT_INSET + size_text.width() <= width;
            is_beside.then(|| point(name.width() + TEXT_INSET, px(0.)))
        } else {
            let is_below = size_text.width() <= width && bounds.size.height >= LINE_HEIGHT * 2. + LABEL_TOP;
            is_below.then(|| point(px(0.), LINE_HEIGHT))
        };
        if let Some(offset) = offset {
            paint_line(&size_text, first_line + offset, window, cx);
        }
    }
}

fn shorter_side(bounds: &Bounds<Pixels>) -> Pixels {
    bounds.size.width.min(bounds.size.height)
}
