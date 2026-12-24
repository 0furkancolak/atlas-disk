use super::*;

const TOLERANCE: f64 = 1e-6;

/// Weight lists with very different shapes, all sorted from large to small.
fn weight_samples() -> Vec<Vec<u64>> {
    vec![
        vec![1],
        vec![6, 6, 4, 3, 2, 2, 1],
        vec![1; 100],
        vec![u64::MAX, 1_000_000, 1],
        vec![1_000_000, 1, 1, 1],
        (1..=500).rev().collect(),
        (0..60).rev().map(|power| 1 << power).collect(),
    ]
}

fn area_samples() -> Vec<Tile> {
    let sizes = [(1.0, 1.0), (80.0, 48.0), (3.0, 200.0), (500.0, 2.0)];
    sizes.map(|(width, height)| Tile::new(width, height)).to_vec()
}

fn for_every_sample(check: impl Fn(&[u64], Tile, &[Tile])) {
    for weights in weight_samples() {
        for area in area_samples() {
            check(&weights, area, &layout(&weights, area));
        }
    }
}

fn overlap(a: &Tile, b: &Tile) -> f64 {
    let width = a.right.min(b.right) - a.left.max(b.left);
    let height = a.bottom.min(b.bottom) - a.top.max(b.top);
    width.max(0.0) * height.max(0.0)
}

#[test]
fn areas_are_proportional_to_weights() {
    for_every_sample(|weights, area, tiles| {
        let total: f64 = weights.iter().map(|&weight| weight as f64).sum();
        for (&weight, tile) in weights.iter().zip(tiles) {
            let expected = weight as f64 / total * area.area();
            let difference = (tile.area() - expected).abs();
            assert!(difference < TOLERANCE * area.area(), "{weight}: {} != {expected}", tile.area());
        }
    });
}

#[test]
fn tiles_do_not_overlap() {
    for_every_sample(|_, _, tiles| {
        for (index, tile) in tiles.iter().enumerate() {
            for other in &tiles[index + 1..] {
                assert_eq!(overlap(tile, other), 0.0, "{tile:?} overlaps {other:?}");
            }
        }
    });
}

#[test]
fn tiles_stay_inside_and_fill_the_area() {
    for_every_sample(|weights, area, tiles| {
        assert_eq!(tiles.len(), weights.len());
        for tile in tiles {
            assert!(tile.left >= area.left && tile.right <= area.right, "{tile:?}");
            assert!(tile.top >= area.top && tile.bottom <= area.bottom, "{tile:?}");
        }
        let covered: f64 = tiles.iter().map(Tile::area).sum();
        assert!((covered - area.area()).abs() < TOLERANCE * area.area());
    });
}

#[test]
fn matches_the_example_from_the_paper() {
    let tiles = layout(&[6, 6, 4, 3, 2, 2, 1], Tile::new(6.0, 4.0));
    let close = |a: f64, b: f64| (a - b).abs() < TOLERANCE;
    assert!(close(tiles[0].width(), 3.0) && close(tiles[0].height(), 2.0));
    assert!(close(tiles[1].top, 2.0) && close(tiles[1].left, 0.0));
    assert!(close(tiles[2].left, 3.0) && close(tiles[2].height(), 7.0 / 3.0));
}

#[test]
fn equal_weights_give_nearly_square_tiles() {
    for tile in layout(&[1; 16], Tile::new(40.0, 40.0)) {
        assert!((tile.width() - 10.0).abs() < TOLERANCE && (tile.height() - 10.0).abs() < TOLERANCE);
    }
}

#[test]
fn zero_weights_get_empty_tiles() {
    let tiles = layout(&[5, 0, 0], Tile::new(10.0, 10.0));
    assert_eq!(tiles[0], Tile::new(10.0, 10.0));
    assert!(tiles[1..].iter().all(|tile| tile.area() == 0.0));
}

#[test]
fn empty_input_and_empty_areas_do_not_panic() {
    assert!(layout(&[], Tile::new(10.0, 10.0)).is_empty());
    for (width, height) in [(0.0, 0.0), (0.0, 5.0), (5.0, 0.0)] {
        let tiles = layout(&[3, 2, 1], Tile::new(width, height));
        assert_eq!(tiles.len(), 3);
        assert!(tiles.iter().all(|tile| tile.area() == 0.0));
    }
    assert!(layout(&[0, 0], Tile::new(5.0, 5.0)).iter().all(|tile| tile.area() == 0.0));
}
