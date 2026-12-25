//! Squarified treemap layout: splits an area into tiles that are proportional to weights
//! and as close to squares as possible (Bruls, Huizing and van Wijk).

#[cfg(feature = "gui")]
pub mod nested;

/// A rectangle given by its edges. Neighbours share the exact same edge value,
/// so rounding the edges to terminal cells can neither overlap nor leave a gap.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Tile {
    pub left: f64,
    pub top: f64,
    pub right: f64,
    pub bottom: f64,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Axis {
    Horizontal,
    Vertical,
}

impl Tile {
    pub fn new(width: f64, height: f64) -> Self {
        Self { left: 0.0, top: 0.0, right: width, bottom: height }
    }

    pub fn width(&self) -> f64 {
        self.right - self.left
    }

    pub fn height(&self) -> f64 {
        self.bottom - self.top
    }

    pub fn area(&self) -> f64 {
        self.width() * self.height()
    }

    #[cfg(feature = "gui")]
    fn contains(&self, x: f64, y: f64) -> bool {
        (self.left..self.right).contains(&x) && (self.top..self.bottom).contains(&y)
    }

    fn longer_axis(&self) -> Axis {
        if self.width() >= self.height() { Axis::Horizontal } else { Axis::Vertical }
    }

    fn shorter_side(&self) -> f64 {
        self.width().min(self.height())
    }

    /// Cuts the tile at `length` from its start on the axis and returns both parts.
    fn split(&self, axis: Axis, length: f64) -> (Self, Self) {
        let (mut first, mut rest) = (*self, *self);
        match axis {
            Axis::Horizontal => {
                let cut = (self.left + length).min(self.right);
                first.right = cut;
                rest.left = cut;
            }
            Axis::Vertical => {
                let cut = (self.top + length).min(self.bottom);
                first.bottom = cut;
                rest.top = cut;
            }
        }
        (first, rest)
    }
}

/// Returns one tile per weight, in the same order. `weights` must be sorted from large to small.
/// Weights of zero get an empty tile.
pub fn layout(weights: &[u64], area: Tile) -> Vec<Tile> {
    debug_assert!(weights.is_sorted_by(|a, b| a >= b));
    let total: f64 = weights.iter().map(|&weight| weight as f64).sum();
    let mut rest = area;
    let mut tiles = Vec::with_capacity(weights.len());

    if total > 0.0 && area.area() > 0.0 {
        let scale = area.area() / total;
        let areas: Vec<f64> =
            weights.iter().take_while(|&&weight| weight > 0).map(|&weight| weight as f64 * scale).collect();
        while tiles.len() < areas.len() {
            let waiting = &areas[tiles.len()..];
            let row = &waiting[..best_row_length(waiting, rest.shorter_side())];
            rest = place_row(row, rest, &mut tiles);
        }
    }

    let empty = Tile { right: area.left, bottom: area.top, ..area };
    tiles.resize(weights.len(), empty);
    tiles
}

/// How many of the areas should share the next row: as many as keep improving the worst shape.
fn best_row_length(areas: &[f64], side: f64) -> usize {
    let largest = areas[0];
    let mut sum = 0.0;
    let mut best_ratio = f64::INFINITY;
    for (length, &area) in areas.iter().enumerate() {
        sum += area;
        let ratio = worst_aspect_ratio(largest, area, sum, side);
        if length > 0 && ratio > best_ratio {
            return length;
        }
        best_ratio = ratio;
    }
    areas.len()
}

/// Worst aspect ratio in a row along `side`. Only the largest and smallest tile can be the worst.
fn worst_aspect_ratio(largest: f64, smallest: f64, row_area: f64, side: f64) -> f64 {
    let thickness = row_area / side;
    let ratio_of = |area: f64| {
        let length = area / thickness;
        (length / thickness).max(thickness / length)
    };
    ratio_of(largest).max(ratio_of(smallest))
}

/// Cuts a row off the longer axis of `rest`, fills it with tiles and returns what remains.
fn place_row(areas: &[f64], rest: Tile, tiles: &mut Vec<Tile>) -> Tile {
    let row_axis = rest.longer_axis();
    let tile_axis = match row_axis {
        Axis::Horizontal => Axis::Vertical,
        Axis::Vertical => Axis::Horizontal,
    };
    let row_area: f64 = areas.iter().sum();
    let side = rest.shorter_side();
    let (mut row, remaining) = rest.split(row_axis, row_area / side);

    let last = areas.len() - 1;
    for area in &areas[..last] {
        let (tile, row_rest) = row.split(tile_axis, area / row_area * side);
        tiles.push(tile);
        row = row_rest;
    }
    // The last tile takes the remainder, so rounding errors cannot leave a gap.
    tiles.push(row);
    remaining
}

#[cfg(test)]
mod tests;
