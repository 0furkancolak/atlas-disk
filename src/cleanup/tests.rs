use super::*;
use crate::tree::ROOT;

const HOME: &str = if cfg!(windows) { r"C:\Users\ada" } else { "/home/ada" };
const MIB: u64 = 1024 * 1024;

/// Builds a tree below the home folder. Paths that end with a slash are folders.
/// Every file takes up `size`.
fn tree(paths: &[&str], size: u64) -> Tree {
    let mut tree = Tree::new(HOME.into(), 0);
    for path in paths {
        let is_folder = path.ends_with('/');
        let names: Vec<&str> = path.trim_end_matches('/').split('/').collect();
        let mut parent = ROOT;
        for (position, name) in names.iter().enumerate() {
            let known = tree.node(parent).children.iter().copied().find(|&id| tree.node(id).name == *name);
            let is_file = !is_folder && position + 1 == names.len();
            let kind = if is_file { NodeKind::File } else { NodeKind::Folder };
            let size = if is_file { size } else { 0 };
            parent = known.unwrap_or_else(|| tree.add(parent, name.into(), kind, size));
        }
    }
    tree.add_up_sizes();
    tree
}

fn found_with_size(paths: &[&str], size: u64) -> Vec<(Safety, String)> {
    let tree = tree(paths, size);
    let found = find(&tree, Some(Path::new(HOME)));
    let shown = |suggestion: Suggestion| {
        let path = tree.path(suggestion.entry);
        let below_home = path.strip_prefix(HOME).unwrap().to_string_lossy().replace('\\', "/");
        (suggestion.safety, below_home)
    };
    found.into_iter().map(shown).collect()
}

fn found(paths: &[&str]) -> Vec<(Safety, String)> {
    found_with_size(paths, MIB)
}

fn one(safety: Safety, path: &str) -> Vec<(Safety, String)> {
    vec![(safety, path.to_string())]
}

#[test]
fn entries_inside_a_suggestion_are_not_listed_again() {
    let paths =
        ["shop/package.json", "shop/node_modules/x/node_modules/y.js", "shop/node_modules/x/package.json"];
    assert_eq!(found(&paths), one(Safety::Safe, "shop/node_modules"));
}

#[test]
fn common_names_need_a_proof_beside_them() {
    assert!(found(&["tool/target/x"]).is_empty());
    assert_eq!(found(&["tool/target/x", "tool/Cargo.toml"]), one(Safety::Safe, "tool/target"));
    assert!(found(&["tool/build/x", "tool/Cargo.toml"]).is_empty());
    assert_eq!(found(&["tools/node_modules/x"]), one(Safety::LookFirst, "tools/node_modules"));
}

#[test]
fn parts_of_installed_programs_are_not_called_safe() {
    let extension = [".editor/extensions/x/package.json", ".editor/extensions/x/node_modules/y.js"];
    assert_eq!(found(&extension), one(Safety::LookFirst, ".editor/extensions/x/node_modules"));
    let bundled = ["Applications/Editor.app/package.json", "Applications/Editor.app/node_modules/y.js"];
    assert_eq!(found(&bundled), one(Safety::LookFirst, "Applications/Editor.app"));
}

#[test]
fn every_cache_has_its_own_line_and_those_of_the_system_need_a_look() {
    let paths = ["Library/Caches/Editor/x", "Library/Caches/com.apple.maps/x", ".cache/pip/x"];
    let expected = [
        (Safety::Safe, "Library/Caches/Editor".to_string()),
        (Safety::Safe, ".cache/pip".to_string()),
        (Safety::LookFirst, "Library/Caches/com.apple.maps".to_string()),
    ];
    let mut found = found(&paths);
    found.sort();
    let mut expected = expected.to_vec();
    expected.sort();
    assert_eq!(found, expected);
}

#[test]
fn installers_are_only_listed_among_the_downloads() {
    assert_eq!(
        found(&["Downloads/Editor.DMG", "Work/disk.dmg"]),
        one(Safety::LookFirst, "Downloads/Editor.DMG")
    );
}

#[test]
fn small_entries_are_left_out() {
    assert!(found_with_size(&["tool/target/x", "tool/Cargo.toml"], MIB - 1).is_empty());
}

#[test]
fn large_private_data_is_listed_as_something_to_keep() {
    let paths = ["Pictures/Family.photoslibrary/originals/x", "code/.git/objects/x", "code/film.mkv"];
    let mut kept = found_with_size(&paths, 200 * MIB);
    kept.sort();
    let expected = ["Pictures/Family.photoslibrary", "code/.git"];
    assert_eq!(kept, expected.map(|path| (Safety::Keep, path.to_string())));
    assert!(found(&paths).is_empty(), "small ones are not worth a line");
}

#[test]
fn a_cache_among_protected_data_is_still_found() {
    let cache = "Library/Containers/org.example/Data/Library/Caches/pages/x";
    let paths = [cache, "Library/Containers/org.example/Data/mail"];
    let found = found_with_size(&paths, 200 * MIB);
    let expected = [
        (Safety::Safe, "Library/Containers/org.example/Data/Library/Caches/pages".to_string()),
        (Safety::Keep, "Library/Containers/org.example".to_string()),
    ];
    assert_eq!(found, expected);
}
