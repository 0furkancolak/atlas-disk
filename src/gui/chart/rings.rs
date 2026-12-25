//! Draws the sunburst.

use std::f64::consts::TAU;

use gpui::{App, Bounds, FontWeight, Path, PathBuilder, Pixels, Point, Window, point, px};

use super::label::{LINE_HEIGHT, Label, paint_line};
use super::zoom::{RingCamera, between};
use super::{Painter, Target};
use crate::format;
use crate::gui::palette::{on_panel, text_on};
use crate::gui::widgets::{SMALL_SIZE, TITLE_SIZE};
use crate::sunburst::{self, Arc, Limits};
use crate::tree::{ROOT, short_name};

const MAX_RINGS: usize = 5;
/// Fewer rings would be too thick.
const MIN_RINGS: usize = 2;
/// One ring more than visible, which appears while the chart zooms in.
pub const LIMITS: Limits = Limits { rings: MAX_RINGS + 1, min_length: 0.0012 };
/// The hole in the middle, as a part of the outer radius.
const HOLE: f64 = 0.34;
/// Below one, outer rings are thinner than inner ones.
const RING_GROWTH: f64 = 0.86;
/// Free space between arcs, in pixels.
const GAP: f64 = 1.5;
/// Longer arcs are drawn in parts, because a single curve cannot turn that far.
const MAX_CURVE: f64 = 0.24;
const MIN_LABEL_WIDTH: f64 = 40.0;
const LABEL_PADDING: f64 = 10.0;
/// Smaller holes have no room for three lines of text.
const MIN_HOLE_WITH_TEXT: Pixels = px(48.);
const MIDDLE_LINE_HEIGHT: Pixels = px(20.);

/// The inner and the outer edge of all rings together.
pub fn radii(area: Bounds<Pixels>) -> (Pixels, Pixels) {
    let outer = area.size.width.min(area.size.height) / 2.;
    (outer * HOLE as f32, outer)
}

/// Where the rings are on the screen.
#[derive(Debug, Clone, Copy)]
struct Geometry {
    center: Point<Pixels>,
    hole: Pixels,
    outer: Pixels,
    /// How many rings share the space. Not a whole number while the chart zooms.
    rings: f64,
}

impl Geometry {
    fn new(area: Bounds<Pixels>, rings: f64) -> Self {
        let (hole, outer) = radii(area);
        Self { center: area.center(), hole, outer, rings }
    }

    /// The inner edge of a ring. Negative depths shrink into the middle.
    fn radius(&self, depth: f64) -> f64 {
        let (hole, outer) = (f64::from(self.hole), f64::from(self.outer));
        if depth < 0.0 {
            return hole * (1.0 + depth).max(0.0);
        }
        let part = (depth / self.rings).min(1.0);
        between(hole, outer, part.powf(RING_GROWTH))
    }

    fn point(&self, angle: f64, radius: f64) -> Point<Pixels> {
        let (sin, cos) = (angle * TAU).sin_cos();
        self.center + point(px((radius * sin) as f32), px((-radius * cos) as f32))
    }
}

/// An arc as it is drawn.
#[derive(Debug, Clone, Copy)]
struct Segment {
    start: f64,
    end: f64,
    inner: f64,
    outer: f64,
}

impl Segment {
    fn new(arc: &Arc, camera: RingCamera, geometry: &Geometry) -> Option<Self> {
        let (start, end) = camera.angles(arc.start, arc.end)?;
        let depth = camera.depth(arc.depth as f64);
        let (inner, outer) = (geometry.radius(depth), geometry.radius(depth + 1.0));
        let middle = (inner + outer) / 2.0;
        // A full turn has no neighbour to keep away from.
        let gap = if end - start > 0.999 { 0.0 } else { GAP / (TAU * middle.max(1.0)) };
        let segment = Self { start, end: end - gap.min((end - start) / 2.0), inner, outer: outer - GAP };
        (segment.outer > segment.inner).then_some(segment)
    }

    fn path(&self, geometry: &Geometry) -> Option<Path> {
        let mut builder = PathBuilder::fill();
        builder.move_to(geometry.point(self.start, self.outer));
        add_curve(&mut builder, geometry, self.outer, self.start, self.end);
        builder.line_to(geometry.point(self.end, self.inner));
        add_curve(&mut builder, geometry, self.inner, self.end, self.start);
        builder.close();
        builder.build().ok()
    }

    /// The largest upright rectangle around the middle of the arc, roughly.
    fn label_room(&self) -> (f64, f64) {
        let thickness = self.outer - self.inner;
        let length = (self.end - self.start).min(0.25) * TAU * (self.inner + self.outer) / 2.0;
        let (sin, cos) = ((self.start + self.end) / 2.0 * TAU).sin_cos();
        let (sideways, upright) = (sin.abs().max(0.01), cos.abs().max(0.01));
        ((thickness / sideways).min(length / upright), (thickness / upright).min(length / sideways))
    }
}

fn add_curve(builder: &mut PathBuilder, geometry: &Geometry, radius: f64, from: f64, to: f64) {
    let parts = ((to - from).abs() / MAX_CURVE).ceil().max(1.0) as usize;
    let radii = point(px(radius as f32), px(radius as f32));
    for part in 1..=parts {
        let angle = between(from, to, part as f64 / parts as f64);
        builder.arc_to(radii, px(0.), false, to > from, geometry.point(angle, radius));
    }
}

/// As many rings as there are levels, so that shallow folders fill the space too.
pub fn needed_rings(arcs: &[Arc]) -> f64 {
    let levels = arcs.iter().map(|arc| arc.depth + 1).max().unwrap_or(0);
    levels.clamp(MIN_RINGS, MAX_RINGS) as f64
}

pub fn target_at(arcs: &[Arc], area: Bounds<Pixels>, position: Point<Pixels>) -> Option<Target> {
    let geometry = Geometry::new(area, needed_rings(arcs));
    let offset = position - geometry.center;
    let (x, y) = (f64::from(offset.x), f64::from(offset.y));
    let radius = x.hypot(y);
    if radius < f64::from(geometry.hole) {
        return Some(Target::Center);
    }
    let depth = (0..MAX_RINGS).find(|&depth| radius < geometry.radius(depth as f64 + 1.0))?;
    let angle = (x.atan2(-y) / TAU).rem_euclid(1.0);
    sunburst::arc_at(arcs, angle, depth).map(|arc| Target::Entry(arc.node))
}

impl Painter<'_> {
    pub fn paint_rings(&self, arcs: &[Arc], window: &mut Window, cx: &mut App) {
        let geometry = Geometry::new(self.area, needed_rings(arcs));
        for arc in arcs {
            let Some(segment) = Segment::new(arc, RingCamera::WHOLE, &geometry) else { continue };
            self.paint_segment(arc, &segment, arc.depth, &geometry, window);
            self.paint_ring_label(arc, &segment, &geometry, window, cx);
        }
        self.paint_ring_frame(arcs, &geometry, window);
        self.paint_middle(&geometry, window, cx);
    }

    /// Names the entry under the mouse, or else the open folder.
    fn paint_middle(&self, geometry: &Geometry, window: &mut Window, cx: &mut App) {
        if geometry.hole < MIN_HOLE_WITH_TEXT {
            return;
        }
        let tree = &self.report.tree;
        let folder = tree.node(self.folder);
        let (node, note) = match self.style.hovered.map(|hovered| tree.node(hovered)) {
            Some(node) => (node, format::percent(node.size, folder.size)),
            None if self.folder == ROOT => (folder, format::count(self.report.files, "file")),
            None => (folder, "Click to go back".to_string()),
        };
        let theme = &self.style.theme;
        let small = Label { size: SMALL_SIZE, weight: FontWeight::NORMAL, color: theme.muted };
        let large = Label { size: TITLE_SIZE, weight: FontWeight::SEMIBOLD, color: theme.text };
        let lines = [(&small, short_name(node)), (&large, format::size(node.size)), (&small, note)];
        let width = geometry.hole * 1.6;
        let mut top = geometry.center.y - MIDDLE_LINE_HEIGHT * lines.len() as f32 / 2.;
        for (label, text) in lines {
            let line = label.shape_to_fit(&text, width, window);
            let left = geometry.center.x - line.width() / 2.;
            paint_line(&line, point(left, top), window, cx);
            top += MIDDLE_LINE_HEIGHT;
        }
    }

    pub fn paint_ring_zoom(
        &self,
        outer: &[Arc],
        inner: &[Arc],
        focus: &Arc,
        progress: f64,
        window: &mut Window,
    ) {
        let rings = between(needed_rings(outer), needed_rings(inner), progress);
        let geometry = Geometry::new(self.area, rings);
        let camera = RingCamera::towards(focus, progress);
        let is_replaced = |arc: &Arc| {
            arc.depth > focus.depth && arc.start >= focus.start - 1e-9 && arc.end <= focus.end + 1e-9
        };
        for arc in outer.iter().filter(|arc| !is_replaced(arc)) {
            if let Some(segment) = Segment::new(arc, camera, &geometry) {
                self.paint_segment(arc, &segment, arc.depth, &geometry, window);
            }
        }
        // The layout of the inner folder has more detail than the outer one had room for.
        let place = |angle: f64| between(focus.start, focus.end, angle);
        for arc in inner {
            let depth = focus.depth + 1 + arc.depth;
            let placed = Arc { start: place(arc.start), end: place(arc.end), depth, ..*arc };
            if let Some(segment) = Segment::new(&placed, camera, &geometry) {
                self.paint_segment(arc, &segment, arc.depth, &geometry, window);
            }
        }
    }

    fn paint_segment(
        &self,
        arc: &Arc,
        segment: &Segment,
        depth: usize,
        geometry: &Geometry,
        window: &mut Window,
    ) {
        if let Some(path) = segment.path(geometry) {
            window.paint_path(path, self.arc_color(arc, depth));
        }
    }

    fn arc_color(&self, arc: &Arc, depth: usize) -> gpui::Hsla {
        on_panel(self.color(arc.node, depth), 1.0 - 0.06 * depth as f32, &self.style.theme)
    }

    fn paint_ring_label(
        &self,
        arc: &Arc,
        segment: &Segment,
        geometry: &Geometry,
        window: &mut Window,
        cx: &mut App,
    ) {
        let (width, height) = segment.label_room();
        if width - LABEL_PADDING < MIN_LABEL_WIDTH || height < f64::from(LINE_HEIGHT) + 2.0 {
            return;
        }
        let color = text_on(self.arc_color(arc, arc.depth));
        let label = Label { size: SMALL_SIZE, weight: FontWeight::NORMAL, color };
        let name = format::clean_name(&self.report.tree.node(arc.node).name);
        let line = label.shape_to_fit(&name, px((width - LABEL_PADDING) as f32), window);
        let middle =
            geometry.point((segment.start + segment.end) / 2.0, (segment.inner + segment.outer) / 2.0);
        paint_line(&line, middle - point(line.width() / 2., LINE_HEIGHT / 2.), window, cx);
    }

    /// Marks the selected entry and the one under the mouse.
    fn paint_ring_frame(&self, arcs: &[Arc], geometry: &Geometry, window: &mut Window) {
        let theme = &self.style.theme;
        let marks = [(self.style.selected, theme.accent), (self.style.hovered, theme.text)];
        for (node, color) in marks {
            let marked = arcs.iter().find(|arc| Some(arc.node) == node);
            let Some(segment) = marked.and_then(|arc| Segment::new(arc, RingCamera::WHOLE, geometry)) else {
                continue;
            };
            // A line along the outer edge.
            let edge = Segment { inner: segment.outer - 1.0, outer: segment.outer + 3.0, ..segment };
            if let Some(path) = edge.path(geometry) {
                window.paint_path(path, color);
            }
        }
    }
}

#[cfg(test)]
mod tests;
