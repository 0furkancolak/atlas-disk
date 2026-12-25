use super::*;
use crate::tree::ROOT;

const SPACING: Spacing =
    Spacing { header: 16.0, min_header_width: 40.0, padding: 3.0, min_inner_side: 10.0, min_area: 16.0 };

/// The root holds big(600: x 400, y 200), file(300) and tiny(100 files of size 1).
fn sample() -> Tree {
    let mut tree = Tree::new("/data".into(), 0);
    let big = tree.add(ROOT, "big".into(), NodeKind::Folder, 0);
    tree.add(big, "x".into(), NodeKind::File, 400);
    tree.add(big, "y".into(), NodeKind::File, 200);
    tree.add(ROOT, "file".into(), NodeKind::File, 300);
    let tiny = tree.add(ROOT, "tiny".into(), NodeKind::Folder, 0);
    for number in 0..100 {
        tree.add(tiny, number.to_string().into(), NodeKind::File, 1);
    }
    tree.add_up_sizes();
    tree
}

fn named<'a>(tree: &Tree, tiles: &'a [NestedTile], name: &str) -> &'a NestedTile {
    tiles.iter().find(|nested| tree.node(nested.node).name == name).unwrap()
}

#[test]
fn entries_are_drawn_inside_their_folder() {
    let tree = sample();
    let tiles = layout_folder(&tree, ROOT, Tile::new(800.0, 600.0), &SPACING);
    let (big, inside) = (named(&tree, &tiles, "big"), named(&tree, &tiles, "x"));
    assert_eq!((big.depth, inside.depth), (0, 1));
    assert_eq!(big.branch, inside.branch);
    assert_eq!((big.has_contents, inside.has_contents), (true, false));
    assert!(inside.tile.left >= big.tile.left + SPACING.padding);
    assert!(inside.tile.top >= big.tile.top + SPACING.header);
    assert!(inside.tile.right <= big.tile.right && inside.tile.bottom <= big.tile.bottom);
}

#[test]
fn areas_are_proportional_on_every_level() {
    let tree = sample();
    let tiles = layout_folder(&tree, ROOT, Tile::new(800.0, 600.0), &SPACING);
    let area = |name| named(&tree, &tiles, name).tile.area();
    assert!((area("big") / area("file") - 2.0).abs() < 1e-6);
    assert!((area("x") / area("y") - 2.0).abs() < 1e-6);
}

#[test]
fn the_innermost_tile_is_found() {
    let tree = sample();
    let tiles = layout_folder(&tree, ROOT, Tile::new(800.0, 600.0), &SPACING);
    let (big, inside) = (*named(&tree, &tiles, "big"), *named(&tree, &tiles, "x"));
    let center = ((inside.tile.left + inside.tile.right) / 2.0, (inside.tile.top + inside.tile.bottom) / 2.0);
    assert_eq!(tile_at(&tiles, center.0, center.1), Some(&inside));
    assert_eq!(tile_at(&tiles, big.tile.left + 1.0, big.tile.top + 1.0), Some(&big));
    assert_eq!(tile_at(&tiles, -1.0, 5.0), None);
    assert_eq!(tile_at(&tiles, 800.0, 5.0), None, "the right edge is outside");
}

#[test]
fn entries_that_are_too_small_leave_a_gap_instead_of_distorting_the_others() {
    const COUNT: u64 = 100_000;
    let mut tree = Tree::new("/".into(), 0);
    tree.add(ROOT, "half".into(), NodeKind::File, COUNT);
    for number in 0..COUNT {
        tree.add(ROOT, number.to_string().into(), NodeKind::File, 1);
    }
    tree.add_up_sizes();
    let tiles = layout_folder(&tree, ROOT, Tile::new(400.0, 300.0), &SPACING);
    assert_eq!(tiles.len(), 1);
    assert!((tiles[0].tile.area() - 400.0 * 300.0 / 2.0).abs() < 1e-3);
}

#[test]
fn any_window_size_and_empty_folders_are_fine() {
    let tree = sample();
    for side in 0..60 {
        for area in [Tile::new(f64::from(side), 7.0), Tile::new(30.0, f64::from(side))] {
            for nested in layout_folder(&tree, ROOT, area, &SPACING) {
                assert!(nested.tile.width() >= 0.0 && nested.tile.height() >= 0.0);
            }
        }
    }
    let empty = Tree::new("/".into(), 5);
    assert!(layout_folder(&empty, ROOT, Tile::new(100.0, 100.0), &SPACING).is_empty());
}

#[test]
fn folders_that_are_too_narrow_for_a_label_have_no_header() {
    let narrow = Tile::new(SPACING.min_header_width - 1.0, 100.0);
    let wide = Tile::new(SPACING.min_header_width, 100.0);
    assert_eq!(inner_area(&narrow, &SPACING).unwrap().top, SPACING.padding);
    assert_eq!(inner_area(&wide, &SPACING).unwrap().top, SPACING.header);
}
