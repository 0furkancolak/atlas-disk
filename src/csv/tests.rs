use super::*;
use crate::tree::{ROOT, Tree};

#[test]
fn every_entry_is_one_row() {
    let mut tree = Tree::new("/d".into(), 1);
    let file = tree.add(ROOT, "a,\"b\"\n.mp4".into(), NodeKind::File, 5);
    tree.set_modified(file, date::SECONDS_PER_DAY);
    tree.add_up_sizes();
    let mut output = Vec::new();
    write_report(&ScanReport { tree, ..ScanReport::default() }, &mut output).unwrap();
    let expected = "path,kind,type,bytes,modified\n\
        \"/d\",folder,,6,1970-01-01\n\
        \"/d/a,\"\"b\"\"\u{fffd}.mp4\",file,Video,5,1970-01-02\n";
    let expected = expected.replace("/d/a", &format!("/d{}a", std::path::MAIN_SEPARATOR));
    assert_eq!(String::from_utf8(output).unwrap(), expected);
}
