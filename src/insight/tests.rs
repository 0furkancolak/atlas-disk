use super::*;
use crate::date::SECONDS_PER_DAY;
use crate::tree::ROOT;

const NOW: i64 = 1000 * SECONDS_PER_DAY;

fn names(tree: &Tree, ids: impl IntoIterator<Item = NodeId>) -> Vec<String> {
    ids.into_iter().map(|id| tree.path(id).to_string_lossy().replace('\\', "/")).collect()
}

/// /a.mp4(5), /sub/b.mp4(9, new), /sub/c.txt(7) and a second name of b.mp4.
fn sample() -> Tree {
    let mut tree = Tree::new("/".into(), 100);
    tree.add(ROOT, "a.mp4".into(), NodeKind::File, 5);
    let sub = tree.add(ROOT, "sub".into(), NodeKind::Folder, 100);
    let new = tree.add(sub, "b.mp4".into(), NodeKind::File, 9);
    tree.set_modified(new, NOW);
    tree.add(sub, "c.txt".into(), NodeKind::File, 7);
    tree.add(sub, "link.mp4".into(), NodeKind::ExtraHardLink, 0);
    tree.add_up_sizes();
    tree
}

#[test]
fn types_are_added_up_without_folders_and_extra_links() {
    let video = TypeTotal { file_type: FileType::Video, files: 2, bytes: 14 };
    let document = TypeTotal { file_type: FileType::Document, files: 1, bytes: 7 };
    assert_eq!(type_totals(&sample()), [video, document]);
}

#[test]
fn largest_files_come_from_every_folder() {
    let tree = sample();
    assert_eq!(names(&tree, largest_files(&tree, 2)), ["/sub/b.mp4", "/sub/c.txt"]);
    assert_eq!(names(&tree, largest_old_files(&tree, 9, NOW)), ["/sub/c.txt", "/a.mp4"]);
}

fn suggested(paths: &[(&str, NodeKind)]) -> Vec<String> {
    let mut tree = Tree::new("/".into(), 0);
    for (path, kind) in paths {
        let (folder, name) = path.rsplit_once('/').unwrap_or(("", path));
        let parent = tree.nodes().find(|(id, _)| tree.path(*id).ends_with(folder)).map(|(id, _)| id);
        tree.add(if folder.is_empty() { ROOT } else { parent.unwrap() }, name.into(), *kind, 1);
    }
    tree.add_up_sizes();
    names(&tree, cleanup_suggestions(&tree).into_iter().map(|suggestion| suggestion.folder))
}

#[test]
fn folders_inside_a_suggestion_are_not_listed_again() {
    let (folder, file) = (NodeKind::Folder, NodeKind::File);
    let paths = [("node_modules", folder), ("node_modules/x", folder), ("node_modules/x/.cache", folder)];
    assert_eq!(suggested(&paths), ["/node_modules"]);
    assert!(suggested(&[("node_modules", file)]).is_empty());
}

#[test]
fn common_names_need_a_proof_beside_them() {
    let (folder, file) = (NodeKind::Folder, NodeKind::File);
    assert!(suggested(&[("target", folder)]).is_empty());
    assert_eq!(suggested(&[("target", folder), ("Cargo.toml", file)]), ["/target"]);
    assert!(suggested(&[("build", folder), ("Cargo.toml", file)]).is_empty());
}
