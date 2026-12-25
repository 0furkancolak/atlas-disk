use std::path::Path;

use super::*;

/// root(1) holds small.txt(10) and media(2), which holds film(100) and photos(3), which holds a(50).
fn sample() -> (Tree, NodeId, NodeId) {
    let mut tree = Tree::new("/data".into(), 1);
    tree.add(ROOT, "small.txt".into(), NodeKind::File, 10);
    let media = tree.add(ROOT, "media".into(), NodeKind::Folder, 2);
    let photos = tree.add(media, "photos".into(), NodeKind::Folder, 3);
    tree.add(photos, "a".into(), NodeKind::File, 50);
    tree.add(media, "film".into(), NodeKind::File, 100);
    tree.add_up_sizes();
    (tree, media, photos)
}

fn names(tree: &Tree, ids: &[NodeId]) -> Vec<String> {
    ids.iter().map(|&id| tree.node(id).name.to_string_lossy().into_owned()).collect()
}

#[test]
fn folders_include_themselves_and_everything_below() {
    let (tree, media, photos) = sample();
    assert_eq!(tree.node(photos).size, 53);
    assert_eq!(tree.node(media).size, 155);
    assert_eq!(tree.node(ROOT).size, 166);
}

#[test]
fn children_are_sorted_by_size_and_then_by_name() {
    let (tree, media, _) = sample();
    assert_eq!(names(&tree, &tree.node(ROOT).children), ["media", "small.txt"]);
    assert_eq!(names(&tree, &tree.node(media).children), ["film", "photos"]);

    let mut equal = Tree::new("/".into(), 0);
    equal.add(ROOT, "b".into(), NodeKind::File, 1);
    equal.add(ROOT, "a".into(), NodeKind::File, 1);
    equal.add_up_sizes();
    assert_eq!(names(&equal, &equal.node(ROOT).children), ["a", "b"]);
}

#[test]
fn path_joins_the_names_from_the_root() {
    let (tree, _, photos) = sample();
    assert_eq!(tree.path(photos), Path::new("/data/media/photos"));
    assert_eq!(tree.path(ROOT), Path::new("/data"));
}

#[test]
fn largest_folders_leave_out_the_root_and_respect_the_count() {
    let (tree, _, _) = sample();
    assert_eq!(names(&tree, &tree.largest_folders(10)), ["media", "photos"]);
    assert_eq!(names(&tree, &tree.largest_folders(1)), ["media"]);
}

#[test]
fn very_deep_trees_do_not_overflow_the_stack() {
    const DEPTH: usize = 200_000;
    let mut tree = Tree::new("/".into(), 1);
    let mut parent = ROOT;
    for _ in 0..DEPTH {
        parent = tree.add(parent, "d".into(), NodeKind::Folder, 1);
    }
    tree.add_up_sizes();
    assert_eq!(tree.node(ROOT).size, DEPTH as u64 + 1);
    assert_eq!(tree.largest_folders(DEPTH).len(), DEPTH);
}

#[test]
fn huge_sizes_do_not_overflow() {
    let mut tree = Tree::new("/".into(), 1);
    tree.add(ROOT, "a".into(), NodeKind::File, u64::MAX);
    tree.add_up_sizes();
    assert_eq!(tree.node(ROOT).size, u64::MAX);
}
