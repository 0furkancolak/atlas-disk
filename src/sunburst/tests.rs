use super::*;
use crate::tree::ROOT;

const LIMITS: Limits = Limits { rings: 3, min_length: 0.01 };

/// The root holds big(600: x 400, y 200), file(395) and tiny(5).
fn sample() -> Tree {
    let mut tree = Tree::new("/".into(), 0);
    let big = tree.add(ROOT, "big".into(), NodeKind::Folder, 0);
    tree.add(big, "x".into(), NodeKind::File, 400);
    tree.add(big, "y".into(), NodeKind::File, 200);
    tree.add(ROOT, "file".into(), NodeKind::File, 395);
    tree.add(ROOT, "tiny".into(), NodeKind::File, 5);
    tree.add_up_sizes();
    tree
}

fn named(tree: &Tree, arcs: &[Arc], name: &str) -> Arc {
    *arcs.iter().find(|arc| tree.node(arc.node).name == name).unwrap()
}

#[test]
fn lengths_are_proportional_to_sizes() {
    let tree = sample();
    let arcs = layout(&tree, ROOT, LIMITS);
    for (name, length) in [("big", 0.6), ("x", 0.4), ("y", 0.2), ("file", 0.395)] {
        assert!((named(&tree, &arcs, name).length() - length).abs() < 1e-9, "{name}");
    }
    assert!(arcs.iter().all(|arc| tree.node(arc.node).name != "tiny"));
}

#[test]
fn contents_lie_outside_their_folder_and_nothing_overlaps() {
    let tree = sample();
    let arcs = layout(&tree, ROOT, LIMITS);
    let (big, x) = (named(&tree, &arcs, "big"), named(&tree, &arcs, "x"));
    assert_eq!((big.depth, x.depth), (0, 1));
    assert!(x.start >= big.start && x.end <= big.end);
    for (position, arc) in arcs.iter().enumerate() {
        for other in arcs[..position].iter().filter(|other| other.depth == arc.depth) {
            assert!(arc.start >= other.end || other.start >= arc.end, "{arc:?} {other:?}");
        }
    }
}

#[test]
fn deeper_levels_than_the_rings_are_left_out() {
    let tree = sample();
    let arcs = layout(&tree, ROOT, Limits { rings: 1, ..LIMITS });
    assert!(arcs.iter().all(|arc| arc.depth == 0));
}

#[test]
fn an_arc_is_found_by_angle_and_depth() {
    let tree = sample();
    let arcs = layout(&tree, ROOT, LIMITS);
    let name_at = |angle, depth| arc_at(&arcs, angle, depth).map(|arc| tree.node(arc.node).name.clone());
    assert_eq!(name_at(0.1, 0), Some("big".into()));
    assert_eq!(name_at(0.5, 1), Some("y".into()));
    assert_eq!(name_at(0.7, 1), None);
    assert_eq!(name_at(0.999, 0), None);
}

#[test]
fn folders_without_any_size_are_harmless() {
    let mut tree = Tree::new("/".into(), 0);
    tree.add(ROOT, "empty".into(), NodeKind::File, 0);
    tree.add_up_sizes();
    assert!(layout(&tree, ROOT, LIMITS).is_empty());
}
