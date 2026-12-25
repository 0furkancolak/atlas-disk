//! The chart that fills the window: rings or tiles, with a zoom from folder to folder.

mod label;
mod rings;
mod tiles;
mod zoom;

use std::cell::RefCell;
use std::rc::Rc;
use std::sync::Arc;
use std::time::{Duration, Instant};

use gpui::{
    App, BorderStyle, Bounds, Canvas, Edges, Pixels, Point, Styled, Window, canvas, fill, linear_color_stop,
    linear_gradient, outline, point, px, size,
};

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

/// Distance between the lines around the chart that look like depth lines on a sea chart.
const DEPTH_LINE_DISTANCE: Pixels = px(56.);
const PULSE_SECONDS: f32 = 3.;
const PULSE_WAVES: usize = 3;

#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub enum Shape {
    #[default]
    Rings,
    Tiles,
}

impl Shape {
    pub fn next(self) -> Self {
        match self {
            Self::Rings => Self::Tiles,
            Self::Tiles => Self::Rings,
        }
    }
}

/// What the chart shows and how.
#[derive(Clone)]
pub struct ChartStyle {
    pub shape: Shape,
    pub color_mode: ColorMode,
    pub theme: Theme,
    /// Space at the edges of the window that panels cover.
    pub margins: Edges<Pixels>,
    pub selected: Option<NodeId>,
    pub hovered: Option<NodeId>,
    pub now: i64,
    /// How long a scan has been running.
    pub pulse: Option<Duration>,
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
        let (shape, margins) = (style.shape, style.margins);
        canvas(
            move |window_bounds, window, _| {
                let was_moving = prepared.is_moving();
                if let Some((report, folder)) = shown {
                    prepared.update(report, folder, shape, free_area(window_bounds, margins));
                }
                // One more frame after the end, for what the window leaves out during the movement.
                if was_moving || prepared.is_moving() {
                    window.request_animation_frame();
                }
            },
            move |window_bounds, (), window, cx| {
                paint_water(window_bounds, free_area(window_bounds, style.margins), &style.theme, window);
                if let Some(elapsed) = style.pulse {
                    paint_pulse(free_area(window_bounds, style.margins), elapsed, &style.theme, window);
                }
                if let Some(scene) = painted.0.borrow().as_ref() {
                    scene.paint(&style, insights.as_deref(), window, cx);
                }
            },
        )
        .size_full()
    }

    pub fn is_moving(&self) -> bool {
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
        let painter = Painter { report: &self.report, insights, area: self.area, style };
        match &self.zoom {
            Some(zoom) => painter.paint_zoom(zoom, window, cx),
            None => painter.paint(&self.layout, window, cx),
        }
    }
}

struct Painter<'a> {
    report: &'a ScanReport,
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

pub fn free_area(window: Bounds<Pixels>, margins: Edges<Pixels>) -> Bounds<Pixels> {
    let extent = size(
        (window.size.width - margins.left - margins.right).max(px(0.)),
        (window.size.height - margins.top - margins.bottom).max(px(0.)),
    );
    Bounds::new(window.origin + point(margins.left, margins.top), extent)
}

/// Radius of the hole in the middle of the rings, where the size of the folder stands.
pub fn hole_radius(area: Bounds<Pixels>) -> Pixels {
    rings::radii(area).0
}

fn paint_water(window_bounds: Bounds<Pixels>, area: Bounds<Pixels>, theme: &Theme, window: &mut Window) {
    let surface = linear_color_stop(theme.water, 0.);
    window.paint_quad(fill(window_bounds, linear_gradient(180., surface, linear_color_stop(theme.deep, 1.))));
    let longest = window_bounds.size.width.max(window_bounds.size.height);
    let mut radius = rings::radii(area).1 + DEPTH_LINE_DISTANCE / 2.;
    while radius < longest {
        paint_circle(area.center(), radius, theme.depth_line, window);
        radius += DEPTH_LINE_DISTANCE;
    }
}

/// Circles that run outwards like the signal of a sonar while a scan is running.
fn paint_pulse(area: Bounds<Pixels>, elapsed: Duration, theme: &Theme, window: &mut Window) {
    let (hole, outer) = rings::radii(area);
    for wave in 0..PULSE_WAVES {
        let part = (elapsed.as_secs_f32() / PULSE_SECONDS + wave as f32 / PULSE_WAVES as f32).fract();
        let radius = hole + (outer - hole) * part;
        paint_circle(area.center(), radius, theme.accent.opacity(0.5 * (1. - part)), window);
    }
}

fn paint_circle(center: Point<Pixels>, radius: Pixels, color: gpui::Hsla, window: &mut Window) {
    let bounds = Bounds::centered_at(center, size(radius * 2., radius * 2.));
    let line = outline(bounds, color, BorderStyle::Solid);
    window.paint_quad(line.border_widths(px(1.)).corner_radii(radius));
}
