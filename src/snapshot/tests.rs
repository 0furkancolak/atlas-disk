use tempfile::TempDir;

use super::*;

const DATA: &str = if cfg!(windows) { r"C:\data" } else { "/data" };

/// A name that no text can hold.
#[cfg(unix)]
fn strange_name() -> OsString {
    std::os::unix::ffi::OsStringExt::from_vec(vec![b'a', 0xff, b'\n'])
}

/// Two halves of character pairs, beside a whole pair.
#[cfg(windows)]
fn strange_name() -> OsString {
    std::os::windows::ffi::OsStringExt::from_wide(&[0x61, 0xdfff, 0xd83c, 0xdfb5, 0xd800, 0x62])
}

fn sample() -> (Target, ScanReport) {
    let mut tree = Tree::new(DATA.into(), 1);
    let folder = tree.add(ROOT, "sub".into(), NodeKind::Folder, 2);
    let file = tree.add(folder, strange_name(), NodeKind::File, 40);
    tree.set_modified(file, -5);
    tree.add(ROOT, "link".into(), NodeKind::ExtraHardLink, 0);
    tree.add_up_sizes();
    let unreadable = vec![UnreadableFolder { path: "/data/x".into(), error: io::Error::other("denied") }];
    let target = Target { root: DATA.into(), filesystems: Filesystems::All };
    (target, ScanReport { tree, files: 2, folders: 2, unreadable, skipped_mounts: 3 })
}

fn rows(report: &ScanReport) -> Vec<(PathBuf, NodeKind, u64, i64)> {
    let tree = &report.tree;
    tree.nodes().map(|(id, node)| (tree.path(id), node.kind, node.size, node.modified)).collect()
}

#[test]
fn an_opened_scan_equals_the_saved_one() {
    let (target, report) = sample();
    let folder = TempDir::new().unwrap();
    let path = folder.path().join("scan");
    save(&path, &target, &report, 99).unwrap();
    let opened = open(&path).unwrap();

    assert_eq!((opened.target, opened.saved_at), (target, 99));
    assert_eq!(rows(&opened.report), rows(&report));
    assert_eq!((opened.report.files, opened.report.folders), (2, 2));
    assert_eq!(opened.report.skipped_mounts, 3);
    assert_eq!(opened.report.unreadable[0].error.to_string(), "denied");
}

#[test]
fn an_existing_file_is_never_replaced() {
    let (target, report) = sample();
    let folder = TempDir::new().unwrap();
    let path = folder.path().join("precious");
    fs::write(&path, "text").unwrap();
    assert_eq!(save(&path, &target, &report, 0).unwrap_err().kind(), ErrorKind::AlreadyExists);
    assert_eq!(fs::read(&path).unwrap(), b"text");
}

#[test]
fn every_damaged_file_is_an_error_and_not_a_crash() {
    let (target, report) = sample();
    let contents = encode(&target, &report, 0);
    for length in 0..contents.len() {
        assert!(decode(&contents[..length]).is_err(), "cut at {length}");
    }
    for position in 0..contents.len() {
        let mut damaged = contents.clone();
        damaged[position] ^= 0xff;
        // Some bytes, such as those of a size, can hold any value.
        let _ = decode(&damaged);
    }
    let longer = [contents.as_slice(), b"x"].concat();
    assert!(decode(&longer).is_err());
}

#[test]
fn names_cannot_lead_out_of_the_folder() {
    for name in ["..", ".", "", "a/b", "/etc"] {
        let mut tree = Tree::new(DATA.into(), 0);
        tree.add(ROOT, name.into(), NodeKind::File, 1);
        tree.add_up_sizes();
        let (target, _) = sample();
        let report = ScanReport { tree, ..ScanReport::default() };
        assert!(decode(&encode(&target, &report, 0)).is_err(), "{name:?}");
    }
}

#[test]
fn folders_and_other_files_are_not_opened() {
    let folder = TempDir::new().unwrap();
    assert!(open(folder.path()).is_err());
    let path = folder.path().join("other");
    fs::write(&path, "hello").unwrap();
    assert_eq!(open(&path).unwrap_err().kind(), ErrorKind::InvalidData);
}

#[cfg(windows)]
#[test]
fn names_cannot_name_a_drive_or_hold_broken_bytes() {
    for name in ["C:", r"C:\x", r"a\b", r"\\server\share"] {
        assert!(!is_file_name(OsStr::new(name)), "{name}");
    }
    for bytes in [&[0xff][..], &[b'a', 0xed, 0xa0], &[0xed, 0xa0, b'x']] {
        assert_eq!(text::from_bytes(bytes), None, "{bytes:?}");
    }
}
