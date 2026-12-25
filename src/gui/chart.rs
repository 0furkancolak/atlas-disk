//! The chart: tiles or rings, with a zoom from folder to folder.

mod label;
mod rings;
mod tiles;
mod zoom;

use std::cell::RefCell;
use std::rc::Rc;
use std::sync::Arc;
use std::time::Instant;

use gpui::{App, Bounds, Canvas, Pixels, Point, Styled, Window, canvas};

use super::insights::Insights;
use super::palette::ColorMode;
use super::theme::Theme;
use crate::browser::Browser;
use crate::scan::ScanReport;
use crate::sunburst;
use crate::tree::NodeId;
use crate::treemap::Tile;
use crate::treemap::nested::{self, NestedTile};
use zoom::{Focus, Zoom};

#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub enum Shape {
    #[default]
    Tiles,
    Rings,
}

impl Shape {
    pub fn next(self) -> Self {
        match self {
            Self::Rings => Self::Tiles,
            Self::Tiles => Self::Rings,
        }
    }

    pub fn label(self) -> &'static str {
        match self {
            Self::Tiles => "Map",
            Self::Rings => "Rings",
        }
    }

    pub fn explanation(self) -> &'static str {
        match self {
            Self::Tiles => "The larger a box, the more space it takes. Click a folder to open it.",
            Self::Rings => "The longer an arc, the more space it takes. Click a folder to open it.",
        }
    }
}

/// What the chart shows and how.
#[derive(Clone)]
pub struct ChartStyle {
    pub shape: Shape,
    pub color_mode: ColorMode,
    pub theme: Theme,
    pub selected: Option<NodeId>,
    pub hovered: Option<NodeId>,
    pub now: i64,
}

/// What the mouse is over.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Target {
    Entry(NodeId),
    /// The middle of the rings, which stands for the open folder.
    Center,
}

/// The arcs or tiles of one folder.
enum Layout {
    Rings(Vec<sunburst::Arc>),
    Tiles(Vec<NestedTile>),
}

struct Scene {
    report: Arc<ScanReport>,
    folder: NodeId,
    shape: Shape,
    area: Bounds<Pixels>,
    layout: Rc<Layout>,
    zoom: Option<Zoom>,
}

/// The chart of the last frame. It is laid out again only when something changed.
#[derive(Clone, Default)]
pub struct Chart(Rc<RefCell<Option<Scene>>>);

impl Chart {
    /// Nothing while the chart is moving.
    pub fn target_at(&self, position: Point<Pixels>) -> Option<Target> {
        let scene = self.0.borrow();
        let scene = scene.as_ref().filter(|scene| scene.zoom.is_none())?;
        match &*scene.layout {
            Layout::Rings(arcs) => rings::target_at(arcs, scene.area, position),
            Layout::Tiles(tiles) => {
                let relative = position - scene.area.origin;
                let tile = nested::tile_at(tiles, relative.x.into(), relative.y.into())?;
                Some(Target::Entry(tile.node))
            }
        }
    }

    /// Frees the report that was drawn last. Needed when it is replaced.
    pub fn clear(&self) {
        *self.0.borrow_mut() = None;
    }

    pub fn element(
        &self,
        browser: Option<&Browser>,
        insights: Option<Arc<Insights>>,
        style: ChartStyle,
    ) -> Canvas<()> {
        let shown = browser.map(|browser| (Arc::clone(browser.report()), browser.folder()));
        let (prepared, painted) = (self.clone(), self.clone());
        let shape = style.shape;
        canvas(
            move |area, window, _| {
                let was_moving = prepared.is_moving();
                if let Some((report, folder)) = shown {
                    prepared.update(report, folder, shape, area);
                }
                // One more frame after the end, to draw what is left out during the movement.
                if was_moving || prepared.is_moving() {
                    window.request_animation_frame();
                }
            },
            move |_, (), window, cx| {
                if let Some(scene) = painted.0.borrow().as_ref() {
                    scene.paint(&style, insights.as_deref(), window, cx);
                }
            },
        )
        .size_full()
    }

    fn is_moving(&self) -> bool {
        let scene = self.0.borrow();
        scene.as_ref().and_then(|scene| scene.zoom.as_ref()).is_some_and(|zoom| !zoom.is_over())
    }

    fn update(&self, report: Arc<ScanReport>, folder: NodeId, shape: Shape, area: Bounds<Pixels>) {
        let mut current = self.0.borrow_mut();
        let old = current.take();
        let is_same_kind = |old: &Scene| {
            Arc::ptr_eq(&old.report, &report) && old.shape == shape && old.area.size == area.size
        };
        *current = Some(match old.filter(is_same_kind) {
            Some(mut old) if old.folder == folder => {
                old.area = area;
                old.zoom = old.zoom.take_if(|zoom| !zoom.is_over());
                old
            }
            old => {
                let layout = Rc::new(Layout::new(&report, folder, shape, area));
                let zoom = old.and_then(|old| Zoom::between(&old, folder, &layout));
                Scene { report, folder, shape, area, layout, zoom }
            }
        });
    }
}

impl Layout {
    fn new(report: &ScanReport, folder: NodeId, shape: Shape, area: Bounds<Pixels>) -> Self {
        match shape {
            Shape::Rings => Self::Rings(sunburst::layout(&report.tree, folder, rings::LIMITS)),
            Shape::Tiles => {
                let whole = Tile::new(area.size.width.into(), area.size.height.into());
                Self::Tiles(nested::layout_folder(&report.tree, folder, whole, &tiles::SPACING))
            }
        }
    }

    /// Where the folder is drawn, if it is large enough.
    fn focus_on(&self, folder: NodeId) -> Option<Focus> {
        match self {
            Self::Rings(arcs) => arcs.iter().find(|arc| arc.node == folder).copied().map(Focus::Arc),
            Self::Tiles(tiles) => {
                tiles.iter().find(|nested| nested.node == folder).map(|nested| Focus::Tile(nested.tile))
            }
        }
    }
}

impl Scene {
    fn paint(&self, style: &ChartStyle, insights: Option<&Insights>, window: &mut Window, cx: &mut App) {
        let painter = Painter { report: &self.report, folder: self.folder, insights, area: self.area, style };
        match &self.zoom {
            Some(zoom) => painter.paint_zoom(zoom, window, cx),
            None => painter.paint(&self.layout, window, cx),
        }
    }
}

struct Painter<'a> {
    report: &'a ScanReport,
    /// The open one.
    folder: NodeId,
    insights: Option<&'a Insights>,
    area: Bounds<Pixels>,
    style: &'a ChartStyle,
}

impl Painter<'_> {
    fn paint(&self, layout: &Layout, window: &mut Window, cx: &mut App) {
        match layout {
            Layout::Rings(arcs) => self.paint_rings(arcs, window, cx),
            Layout::Tiles(tiles) => self.paint_tiles(tiles, window, cx),
        }
    }

    fn paint_zoom(&self, zoom: &Zoom, window: &mut Window, cx: &mut App) {
        let progress = zoom.progress(Instant::now());
        match (&*zoom.outer, &*zoom.inner, zoom.focus) {
            (Layout::Rings(outer), Layout::Rings(inner), Focus::Arc(focus)) => {
                self.paint_ring_zoom(outer, inner, &focus, progress, window);
            }
            (Layout::Tiles(outer), Layout::Tiles(inner), Focus::Tile(focus)) => {
                self.paint_tile_zoom(outer, inner, &focus, progress, window, cx);
            }
            // Both layouts always have the shape of the scene.
            _ => {}
        }
    }

    fn color(&self, node: NodeId, depth: usize) -> gpui::Hsla {
        let traits = self.insights.and_then(|insights| insights.traits(node));
        self.style.color_mode.color(traits, depth, self.style.now)
    }
}
