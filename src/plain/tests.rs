use std::path::PathBuf;

use super::*;
use crate::scan::UnreadableFolder;
use crate::tree::{NodeKind, Tree};

const MIB: u64 = 1024 * 1024;

fn sample_report() -> ScanReport {
    let mut tree = Tree::new("/data".into(), 0);
    let media = tree.add(ROOT, "media".into(), NodeKind::Folder, 0);
    let films = tree.add(media, "films".into(), NodeKind::Folder, 0);
    tree.add(films, "one".into(), NodeKind::File, 3 * MIB);
    tree.add(ROOT, "notes".into(), NodeKind::File, MIB);
    tree.add_up_sizes();
    ScanReport { tree, files: 2, folders: 3, ..ScanReport::default() }
}

fn unreadable(count: usize) -> Vec<UnreadableFolder> {
    let folder = |number| UnreadableFolder {
        path: PathBuf::from(format!("/data/{number}")),
        error: io::ErrorKind::PermissionDenied.into(),
    };
    (0..count).map(folder).collect()
}

fn written(write: impl Fn(&mut Vec<u8>) -> io::Result<()>) -> String {
    let mut output = Vec::new();
    write(&mut output).unwrap();
    String::from_utf8(output).unwrap()
}

#[test]
fn prints_the_total_and_the_largest_folders() {
    let text = written(|output| write_largest_folders(&sample_report(), 10, output));
    let expected = "\
/data
4.0 MiB in 2 files and 3 folders

    3.0 MiB  75.0%  media
    3.0 MiB  75.0%  media/films
";
    assert_eq!(text, expected.replace("media/", &format!("media{}", std::path::MAIN_SEPARATOR)));
}

#[test]
fn prints_no_more_folders_than_requested() {
    let text = written(|output| write_largest_folders(&sample_report(), 1, output));
    assert!(text.ends_with("media\n"));
}

#[test]
fn a_complete_scan_has_no_omissions() {
    assert_eq!(written(|output| write_omissions(&sample_report(), output)), "");
}

#[test]
fn counts_every_omission_but_lists_only_the_first() {
    let report = ScanReport { unreadable: unreadable(12), skipped_mounts: 1, ..sample_report() };
    let text = written(|output| write_omissions(&report, output));
    assert!(text.starts_with("Skipped 1 mount point on other file systems"));
    assert!(text.contains("Could not fully read 12 folders:\n  /data/0: "));
    assert!(text.ends_with("  and 2 more\n"));
}
