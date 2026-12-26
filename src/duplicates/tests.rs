use tempfile::TempDir;

use super::*;
use crate::scan::{Filesystems, Target};

const LARGE: usize = MIN_SIZE as usize + 5000;

fn tree(root: &TempDir) -> Tree {
    let target = Target { root: root.path().to_path_buf(), filesystems: Filesystems::RootOnly };
    target.scan().unwrap().finish().tree
}

fn write(root: &TempDir, name: &str, contents: &[u8]) {
    fs::write(root.path().join(name), contents).unwrap();
}

fn names(tree: &Tree, group: &Group) -> Vec<String> {
    let mut names: Vec<_> =
        group.files.iter().map(|&file| tree.node(file).name.to_string_lossy().into_owned()).collect();
    names.sort();
    names
}

#[test]
fn only_files_with_equal_contents_belong_together() {
    let root = TempDir::new().unwrap();
    let same = vec![7; LARGE];
    let mut other_end = same.clone();
    other_end[LARGE - 1] = 8;
    let mut other_start = same.clone();
    other_start[0] = 8;
    write(&root, "a", &same);
    write(&root, "b", &same);
    write(&root, "other_end", &other_end);
    write(&root, "other_start", &other_start);
    write(&root, "longer", &vec![7; LARGE + 1]);
    write(&root, "small1", b"x");
    write(&root, "small2", b"x");
    #[cfg(unix)]
    std::os::unix::fs::symlink("a", root.path().join("link")).unwrap();

    let tree = tree(&root);
    let found = find(&tree, &Control::default());

    assert_eq!(found.groups.len(), 1);
    assert_eq!(names(&tree, &found.groups[0]), ["a", "b"]);
    assert_eq!(found.groups[0].extra_bytes, tree.node(found.groups[0].files[0]).size);
    assert_eq!(found.unreadable, 0);
}

#[test]
fn hard_links_are_no_duplicates() {
    let root = TempDir::new().unwrap();
    write(&root, "a", &vec![7; LARGE]);
    fs::hard_link(root.path().join("a"), root.path().join("b")).unwrap();
    assert!(find(&tree(&root), &Control::default()).groups.is_empty());
}

#[test]
fn files_that_disappear_are_counted() {
    let root = TempDir::new().unwrap();
    write(&root, "a", &vec![7; LARGE]);
    let tree = tree(&root);
    fs::remove_file(root.path().join("a")).unwrap();
    assert_eq!(find(&tree, &Control::default()).unreadable, 1);
}

#[test]
fn a_cancelled_search_reads_nothing() {
    let root = TempDir::new().unwrap();
    write(&root, "a", &vec![7; LARGE]);
    write(&root, "b", &vec![7; LARGE]);
    let control = Control::default();
    control.cancel();
    assert!(find(&tree(&root), &control).groups.is_empty());
    assert_eq!(control.bytes_read(), 0);
}
