//! Treemap of a folder with the contents of its subfolders drawn inside them.

use super::{Tile, layout};
use crate::tree::{NodeId, NodeKind, Tree};

/// Space that folders keep free around their contents, in pixels.
#[derive(Debug, Clone, Copy)]
pub struct Spacing {
    pub header: f64,
    /// Narrower folders have no header, because no label fits there.
    pub min_header_width: f64,
    pub padding: f64,
    /// Contents are drawn only if both sides of the space for them have this length.
    pub min_inner_side: f64,
    /// Entries with a smaller area are left out. This also bounds the work for huge folders.
    pub min_area: f64,
}

#[derive(Debug, Clone, Copy, PartialEq)]
pub struct NestedTile {
    pub node: NodeId,
    /// Zero for the entries of the open folder.
    pub depth: usize,
    /// Position in `depth` zero of the entry that this one belongs to.
    pub branch: usize,
    /// Whether tiles of its entries are drawn inside this one.
    pub has_contents: bool,
    pub tile: Tile,
}

/// Lays out the contents of `folder`. Folders come before the tiles inside them.
pub fn layout_folder(tree: &Tree, folder: NodeId, area: Tile, spacing: &Spacing) -> Vec<NestedTile> {
    let mut tiles: Vec<NestedTile> = layout_entries(tree, folder, area, spacing.min_area)
        .into_iter()
        .enumerate()
        .map(|(branch, (node, tile))| NestedTile { node, depth: 0, branch, has_contents: false, tile })
        .collect();

    let mut next = 0;
    while let Some(&parent) = tiles.get(next) {
        next += 1;
        if tree.node(parent.node).kind != NodeKind::Folder {
            continue;
        }
        let Some(inner) = inner_area(&parent.tile, spacing) else { continue };
        let entries = layout_entries(tree, parent.node, inner, spacing.min_area);
        tiles[next - 1].has_contents = !entries.is_empty();
        let (depth, branch) = (parent.depth + 1, parent.branch);
        tiles.extend(entries.into_iter().map(|(node, tile)| NestedTile {
            node,
            depth,
            branch,
            has_contents: false,
            tile,
        }));
    }
    tiles
}

/// The innermost tile at a position.
pub fn tile_at(tiles: &[NestedTile], x: f64, y: f64) -> Option<&NestedTile> {
    tiles.iter().rev().find(|nested| nested.tile.contains(x, y))
}

fn inner_area(tile: &Tile, spacing: &Spacing) -> Option<Tile> {
    let has_header = tile.width() >= spacing.min_header_width;
    let inner = Tile {
        left: tile.left + spacing.padding,
        top: tile.top + if has_header { spacing.header } else { spacing.padding },
        right: tile.right - spacing.padding,
        bottom: tile.bottom - spacing.padding,
    };
    let is_large_enough = inner.width() >= spacing.min_inner_side && inner.height() >= spacing.min_inner_side;
    is_large_enough.then_some(inner)
}

/// Tiles for the entries that are large enough. The others leave their share of the area empty.
fn layout_entries(tree: &Tree, folder: NodeId, area: Tile, min_area: f64) -> Vec<(NodeId, Tile)> {
    let entries = &tree.node(folder).children;
    let total: f64 = entries.iter().map(|&entry| tree.node(entry).size as f64).sum();
    let is_visible = |entry: &NodeId| {
        let size = tree.node(*entry).size;
        size > 0 && size as f64 / total * area.area() >= min_area
    };
    let (visible, hidden) = entries.split_at(entries.partition_point(is_visible));

    let mut weights: Vec<u64> = visible.iter().map(|&entry| tree.node(entry).size).collect();
    let hidden_size = hidden.iter().fold(0_u64, |sum, &entry| sum.saturating_add(tree.node(entry).size));
    // `layout` needs sorted weights, so the hidden entries together take the place that fits.
    let hidden_position = weights.partition_point(|&weight| weight >= hidden_size);
    weights.insert(hidden_position, hidden_size);

    let mut tiles = layout(&weights, area);
    tiles.remove(hidden_position);
    visible.iter().copied().zip(tiles).collect()
}

#[cfg(test)]
mod tests;
