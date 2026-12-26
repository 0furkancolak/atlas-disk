use super::*;

/// Files directly in the root and in the folder "sub".
fn tree(top: &[(&str, u64)], sub: &[(&str, u64)]) -> Tree {
    let mut tree = Tree::new("/d".into(), 0);
    for (name, size) in top {
        tree.add(ROOT, name.into(), NodeKind::File, *size);
    }
    if !sub.is_empty() {
        let folder = tree.add(ROOT, "sub".into(), NodeKind::Folder, 0);
        for (name, size) in sub {
            tree.add(folder, name.into(), NodeKind::File, *size);
        }
    }
    tree.add_up_sizes();
    tree
}

fn summary(old: &Tree, new: &Tree) -> Vec<(String, u64, u64)> {
    // Windows joins the names with a backslash.
    let shown = |path: PathBuf| path.to_string_lossy().replace('\\', "/");
    let describe = |change: Change| (shown(change.path), change.before, change.after);
    changes(old, new).into_iter().map(describe).collect()
}

#[test]
fn lists_growth_first_and_losses_last() {
    let old = tree(&[("same", 5), ("gone", 7)], &[("log", 10)]);
    let new = tree(&[("same", 5), ("fresh", 3)], &[("log", 90)]);
    let expected = [("/d/sub/log".into(), 10, 90), ("/d/fresh".into(), 0, 3), ("/d/gone".into(), 7, 0)];
    assert_eq!(summary(&old, &new), expected);
}

#[test]
fn a_new_folder_is_one_change() {
    let (old, new) = (tree(&[], &[]), tree(&[], &[("a", 1), ("b", 2)]));
    assert_eq!(summary(&old, &new), [("/d/sub".into(), 0, 3)]);
    assert_eq!(summary(&new, &old), [("/d/sub".into(), 3, 0)]);
}

#[test]
fn a_file_that_became_a_folder_is_one_change() {
    let (old, new) = (tree(&[("sub", 10)], &[]), tree(&[], &[("a", 1)]));
    assert_eq!(summary(&old, &new), [("/d/sub".into(), 10, 1)]);
}

#[test]
fn equal_scans_have_no_changes() {
    let tree = tree(&[("a", 1)], &[("b", 2)]);
    assert!(changes(&tree, &tree).is_empty());
}
