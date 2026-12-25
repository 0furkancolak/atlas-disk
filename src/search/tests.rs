use super::*;
use crate::tree::{NodeKind, ROOT};

fn tree_with(names: &[(&str, u64)]) -> Tree {
    let mut tree = Tree::new("/data".into(), 0);
    for (name, size) in names {
        tree.add(ROOT, (*name).into(), NodeKind::File, *size);
    }
    tree.add_up_sizes();
    tree
}

fn found(tree: &Tree, text: &str) -> Vec<String> {
    let matches = find(tree, text);
    matches.listed.iter().map(|&id| tree.node(id).name.to_string_lossy().into_owned()).collect()
}

#[test]
fn matches_parts_of_names_and_lists_the_largest_first() {
    let tree = tree_with(&[("notes.txt", 1), ("old notes", 9), ("photo", 5)]);
    assert_eq!(found(&tree, "NOTES"), ["old notes", "notes.txt"]);
    assert!(found(&tree, "missing").is_empty());
}

#[test]
fn case_and_accents_do_not_matter() {
    let decomposed = "s\u{327}arki";
    let tree = tree_with(&[("ŞARKI", 4), ("şarkı", 3), (decomposed, 2), ("İstanbul", 1)]);
    for text in ["sarki", "ŞARKI", "şarkı", "Sarkı"] {
        assert_eq!(found(&tree, text).len(), 3, "{text}");
    }
    assert_eq!(found(&tree, "istanbul"), ["İstanbul"]);
}

#[test]
fn empty_text_finds_nothing_and_the_root_is_never_found() {
    let tree = tree_with(&[("a", 1)]);
    assert_eq!(find(&tree, "  "), Matches::default());
    assert!(found(&tree, "data").is_empty());
}

#[test]
fn long_lists_are_cut_but_counted() {
    let mut tree = Tree::new("/".into(), 0);
    for number in 0..MAX_LISTED + 5 {
        tree.add(ROOT, format!("file {number}").into(), NodeKind::File, 1);
    }
    let matches = find(&tree, "file");
    assert_eq!((matches.listed.len(), matches.total), (MAX_LISTED, MAX_LISTED + 5));
}
