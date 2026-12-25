use gpui::size;

use super::*;
use crate::tree::{NodeKind, ROOT, Tree};

fn area() -> Bounds<Pixels> {
    Bounds::new(point(px(100.), px(50.)), size(px(400.), px(300.)))
}

/// One file fills the right half and the other one the left half.
fn halves() -> (Tree, Vec<Arc>) {
    let mut tree = Tree::new("/".into(), 0);
    tree.add(ROOT, "right".into(), NodeKind::File, 5);
    tree.add(ROOT, "very left".into(), NodeKind::File, 5);
    tree.add_up_sizes();
    let arcs = sunburst::layout(&tree, ROOT, LIMITS);
    (tree, arcs)
}

#[test]
fn the_mouse_finds_the_arc_that_is_drawn_there() {
    let (tree, arcs) = halves();
    let geometry = Geometry::new(area(), needed_rings(&arcs));
    let middle = (geometry.radius(0.0) + geometry.radius(1.0)) / 2.0;
    for (angle, name) in [(0.01, "right"), (0.25, "right"), (0.75, "very left"), (0.99, "very left")] {
        let target = target_at(&arcs, area(), geometry.point(angle, middle));
        let Some(Target::Entry(node)) = target else { panic!("nothing at {angle}") };
        assert_eq!(tree.node(node).name, name);
    }
}

#[test]
fn the_middle_and_the_outside_are_no_entries() {
    let (_, arcs) = halves();
    assert_eq!(target_at(&arcs, area(), area().center()), Some(Target::Center));
    assert_eq!(target_at(&arcs, area(), area().origin), None);
}

#[test]
fn rings_follow_each_other_up_to_the_edge() {
    let geometry = Geometry::new(area(), MAX_RINGS as f64);
    let radii: Vec<f64> = (0..=MAX_RINGS).map(|depth| geometry.radius(depth as f64)).collect();
    assert!(radii.is_sorted_by(|a, b| a < b), "{radii:?}");
    assert_eq!(radii[MAX_RINGS], 150.0);
    assert_eq!(geometry.radius(MAX_RINGS as f64 + 5.0), 150.0);
    assert_eq!(geometry.radius(-1.0), 0.0);
}

#[test]
fn every_length_can_be_drawn() {
    let geometry = Geometry::new(area(), MAX_RINGS as f64);
    for end in [0.0005, 0.1, 0.5, 0.75, 1.0] {
        let arc = Arc { node: ROOT, start: 0.0, end, depth: 0 };
        let segment = Segment::new(&arc, RingCamera::WHOLE, &geometry).unwrap();
        assert!(segment.path(&geometry).is_some(), "{end}");
    }
}

#[test]
fn shallow_folders_use_fewer_rings() {
    let arc = |depth| Arc { node: ROOT, start: 0.0, end: 1.0, depth };
    assert_eq!(needed_rings(&[]), 2.0);
    assert_eq!(needed_rings(&[arc(0), arc(1), arc(2)]), 3.0);
    assert_eq!(needed_rings(&[arc(5)]), 5.0);
}
