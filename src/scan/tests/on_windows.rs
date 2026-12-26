//! Links and small sizes on NTFS, made with the tools of Windows itself.

use std::ffi::OsStr;
use std::process::Command;

use super::*;

const LARGE: usize = 4_000_000;

fn run(program: &str, arguments: &[&OsStr]) {
    let output = Command::new(program).args(arguments).output().unwrap();
    assert!(output.status.success(), "{program}: {output:?}");
}

/// Unlike symbolic links, junctions need no special right.
fn make_junction(link: &Path, target: &Path) {
    let words = ["/C", "mklink", "/J"].map(OsStr::new);
    run("cmd", &[words.as_slice(), &[link.as_os_str(), target.as_os_str()]].concat());
}

fn size_of_only_file(root: &TempDir) -> u64 {
    let report = scan(root.path());
    assert_eq!(report.files, 1);
    report.tree.node(report.tree.node(ROOT).children[0]).size
}

#[test]
fn junctions_are_not_followed() {
    let outside = TempDir::new().unwrap();
    write_file(outside.path().join("big"), LARGE);
    let root = TempDir::new().unwrap();
    make_junction(&root.path().join("elsewhere"), outside.path());
    make_junction(&root.path().join("loop"), root.path());

    let report = scan(root.path());

    assert_eq!((report.files, report.folders), (2, 1));
    assert!(report.unreadable.is_empty());
    assert!(report.tree.node(ROOT).size < LARGE as u64 / 10);
}

#[test]
fn the_named_folder_may_be_a_junction() {
    let target = TempDir::new().unwrap();
    write_file(target.path().join("file"), 1);
    let links = TempDir::new().unwrap();
    let link = links.path().join("link");
    make_junction(&link, target.path());

    assert_eq!(scan(&link).files, 1);
}

#[test]
fn ordinary_files_count_in_whole_blocks() {
    let root = TempDir::new().unwrap();
    write_file(root.path().join("file"), LARGE + 1);
    let size = size_of_only_file(&root);
    assert!(size > LARGE as u64 + 1 && size.is_multiple_of(4096), "{size}");
}

#[test]
fn compressed_files_count_by_their_compressed_size() {
    let root = TempDir::new().unwrap();
    let file = root.path().join("file");
    write_file(file.clone(), LARGE);
    run("compact", &["/C".as_ref(), file.as_os_str()]);
    let size = size_of_only_file(&root);
    assert!(size > 0 && size < LARGE as u64 / 4, "{size}");
}

#[test]
fn sparse_files_count_by_allocated_size() {
    let root = TempDir::new().unwrap();
    let path = root.path().join("sparse");
    let file = fs::File::create(&path).unwrap();
    run("fsutil", &["sparse".as_ref(), "setflag".as_ref(), path.as_os_str()]);
    file.set_len(LARGE as u64).unwrap();
    drop(file);
    assert!(size_of_only_file(&root) < LARGE as u64 / 10);
}

#[test]
fn deep_folders_are_read_and_shown_with_short_paths() {
    let root = TempDir::new().unwrap();
    let long_root = fs::canonicalize(root.path()).unwrap();
    // Together longer than the 260 characters that Windows once allowed.
    let deep = (0..4).fold(long_root, |folder, _| folder.join("x".repeat(100)));
    fs::create_dir_all(&deep).unwrap();
    write_file(deep.join("file"), 1);

    let report = scan(root.path());

    assert_eq!((report.files, report.folders), (1, 5));
    assert!(!report.tree.node(ROOT).name.to_string_lossy().starts_with(r"\\?\"));
}
