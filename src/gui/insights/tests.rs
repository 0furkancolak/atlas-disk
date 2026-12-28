use super::*;
use crate::tree::ROOT;

#[test]
fn folders_take_the_main_type_and_the_latest_change_of_their_contents() {
    let mut tree = Tree::new("/".into(), 0);
    let media = tree.add(ROOT, "media".into(), NodeKind::Folder, 0);
    tree.set_modified(media, 999);
    let deep = tree.add(media, "deep".into(), NodeKind::Folder, 0);
    for (folder, name, size, modified) in
        [(deep, "a.mp4", 50, 10), (media, "b.jpg", 60, 30), (deep, "c.mp4", 20, 20)]
    {
        let file = tree.add(folder, name.into(), NodeKind::File, size);
        tree.set_modified(file, modified);
    }
    tree.add_up_sizes();
    let insights = Insights::new(&tree, 0);

    let expected = Traits { file_type: FileType::Video, modified: 30 };
    assert_eq!(insights.traits(media), Some(expected));
    assert_eq!(insights.traits(ROOT), Some(expected));
    assert_eq!(insights.traits(deep), Some(Traits { modified: 20, ..expected }));
}

#[test]
fn only_the_safe_group_is_offered_for_deleting() {
    let heading = |safety, bytes| CleanupRow::Heading { safety, entries: 1, bytes };
    let offered = |rows: Vec<CleanupRow>| Insights::with_cleanup(rows).safe_to_delete();
    assert_eq!(offered(vec![heading(Safety::Safe, 5), heading(Safety::LookFirst, 9)]), 5);
    assert_eq!(offered(vec![heading(Safety::Keep, 9)]), 0);
}

#[test]
fn an_empty_folder_keeps_its_own_time() {
    let mut tree = Tree::new("/".into(), 0);
    tree.set_modified(ROOT, 7);
    let expected = Traits { file_type: FileType::Other, modified: 7 };
    assert_eq!(Insights::new(&tree, 0).traits(ROOT), Some(expected));
}
