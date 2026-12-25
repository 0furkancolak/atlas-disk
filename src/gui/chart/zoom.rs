//! The movement from one folder to another that is drawn inside it.

use std::rc::Rc;
use std::time::{Duration, Instant};

use super::{Layout, Scene};
use crate::sunburst::Arc;
use crate::tree::NodeId;
use crate::treemap::Tile;

const DURATION: Duration = Duration::from_millis(340);

/// Where the inner folder is in the chart of the outer one.
#[derive(Debug, Clone, Copy)]
pub enum Focus {
    Arc(Arc),
    Tile(Tile),
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Direction {
    In,
    Out,
}

pub struct Zoom {
    pub outer: Rc<Layout>,
    pub inner: Rc<Layout>,
    pub focus: Focus,
    direction: Direction,
    started: Instant,
}

impl Zoom {
    /// Nothing if neither folder is visible in the chart of the other.
    pub fn between(old: &Scene, folder: NodeId, layout: &Rc<Layout>) -> Option<Self> {
        let (old_layout, new_layout) = (Rc::clone(&old.layout), Rc::clone(layout));
        let started = Instant::now();
        if let Some(focus) = old.layout.focus_on(folder) {
            let direction = Direction::In;
            return Some(Self { outer: old_layout, inner: new_layout, focus, direction, started });
        }
        let focus = layout.focus_on(old.folder)?;
        Some(Self { outer: new_layout, inner: old_layout, focus, direction: Direction::Out, started })
    }

    pub fn is_over(&self) -> bool {
        self.started.elapsed() >= DURATION
    }

    /// Zero shows the outer folder and one shows the inner folder.
    pub fn progress(&self, now: Instant) -> f64 {
        let elapsed = now.saturating_duration_since(self.started);
        let moved = eased((elapsed.as_secs_f64() / DURATION.as_secs_f64()).min(1.0));
        match self.direction {
            Direction::In => moved,
            Direction::Out => 1.0 - moved,
        }
    }
}

/// Starts and ends slowly.
fn eased(part: f64) -> f64 {
    if part < 0.5 { 4.0 * part.powi(3) } else { 1.0 - (-2.0 * part + 2.0).powi(3) / 2.0 }
}

pub fn between(start: f64, end: f64, progress: f64) -> f64 {
    start + (end - start) * progress
}

/// Shows a part of the outer rings as if it were everything.
#[derive(Debug, Clone, Copy)]
pub struct RingCamera {
    start: f64,
    end: f64,
    depth: f64,
}

impl RingCamera {
    pub const WHOLE: Self = Self { start: 0.0, end: 1.0, depth: 0.0 };

    /// Zero shows everything. One shows only what lies outside of `focus`.
    pub fn towards(focus: &Arc, progress: f64) -> Self {
        Self {
            start: between(0.0, focus.start, progress),
            end: between(1.0, focus.end, progress),
            depth: between(0.0, focus.depth as f64 + 1.0, progress),
        }
    }

    /// The angles that are visible of an arc, or nothing.
    pub fn angles(&self, start: f64, end: f64) -> Option<(f64, f64)> {
        let shown = |angle: f64| ((angle - self.start) / (self.end - self.start)).clamp(0.0, 1.0);
        let (start, end) = (shown(start), shown(end));
        (end > start).then_some((start, end))
    }

    pub fn depth(&self, depth: f64) -> f64 {
        depth - self.depth
    }
}

/// Shows a part of the outer tiles as if it were everything.
#[derive(Debug, Clone, Copy)]
pub struct TileCamera {
    whole: Tile,
    shown: Tile,
}

impl TileCamera {
    pub fn towards(whole: Tile, focus: &Tile, progress: f64) -> Self {
        let shown = Tile {
            left: between(whole.left, focus.left, progress),
            top: between(whole.top, focus.top, progress),
            right: between(whole.right, focus.right, progress),
            bottom: between(whole.bottom, focus.bottom, progress),
        };
        Self { whole, shown }
    }

    pub fn project(&self, tile: &Tile) -> Tile {
        stretch(tile, &self.shown, &self.whole)
    }
}

/// Moves a tile along when the area `from` becomes the area `to`.
pub fn stretch(tile: &Tile, from: &Tile, to: &Tile) -> Tile {
    let x = |value: f64| to.left + (value - from.left) / from.width() * to.width();
    let y = |value: f64| to.top + (value - from.top) / from.height() * to.height();
    Tile { left: x(tile.left), top: y(tile.top), right: x(tile.right), bottom: y(tile.bottom) }
}

#[cfg(test)]
mod tests;
