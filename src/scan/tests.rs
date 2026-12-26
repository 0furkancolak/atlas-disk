#[cfg(unix)]
use std::os::unix::fs::symlink;

use tempfile::TempDir;

use super::*;
use crate::tree::ROOT;

const LONG_WAIT: Duration = Duration::from_secs(30);

fn scan(root: &Path) -> ScanReport {
    let scan = start(root, Filesystems::RootOnly).unwrap();
    assert!(scan.wait(LONG_WAIT), "the scan did not end");
    scan.finish()
}

fn write_file(path: PathBuf, size: usize) {
    fs::write(path, vec![7; size]).unwrap();
}

fn allocated(path: PathBuf) -> u64 {
    Entry::read_root(&path).unwrap().allocated
}

#[test]
fn adds_up_allocated_sizes_of_nested_folders() {
    let root = TempDir::new().unwrap();
    fs::create_dir_all(root.path().join("a/b")).unwrap();
    write_file(root.path().join("top"), 10_000);
    write_file(root.path().join("a/b/deep"), 100_000);

    let report = scan(root.path());

    let paths = ["", "top", "a", "a/b", "a/b/deep"];
    let expected: u64 = paths.iter().map(|path| allocated(root.path().join(path))).sum();
    assert_eq!(report.tree.node(ROOT).size, expected);
    assert_eq!((report.files, report.folders), (2, 3));
    assert!(report.unreadable.is_empty());
}

#[test]
fn files_carry_the_time_of_their_last_change() {
    let root = TempDir::new().unwrap();
    let path = root.path().join("old");
    write_file(path.clone(), 1);
    let changed = std::time::UNIX_EPOCH + Duration::from_secs(1_000_000);
    fs::File::options().write(true).open(path).unwrap().set_modified(changed).unwrap();

    let report = scan(root.path());
    let file = report.tree.node(ROOT).children[0];
    assert_eq!(report.tree.node(file).modified, 1_000_000);
}

#[cfg(unix)]
#[test]
fn sparse_files_count_by_allocated_size() {
    const APPARENT_SIZE: u64 = 1 << 30;
    let root = TempDir::new().unwrap();
    let file = fs::File::create(root.path().join("sparse")).unwrap();
    file.set_len(APPARENT_SIZE).unwrap();

    assert!(scan(root.path()).tree.node(ROOT).size < APPARENT_SIZE / 100);
}

#[test]
fn hard_links_count_once_under_the_smallest_path() {
    let root = TempDir::new().unwrap();
    for folder in ["a", "b", "c"] {
        fs::create_dir(root.path().join(folder)).unwrap();
    }
    write_file(root.path().join("b/file"), 200_000);
    fs::hard_link(root.path().join("b/file"), root.path().join("a/file")).unwrap();
    fs::hard_link(root.path().join("b/file"), root.path().join("c/file")).unwrap();

    let report = scan(root.path());

    let largest = report.tree.node(report.tree.node(ROOT).children[0]);
    assert_eq!(largest.name, "a");
    let single = allocated(root.path().join("a/file"));
    let folders: u64 = ["", "a", "b", "c"].iter().map(|path| allocated(root.path().join(path))).sum();
    assert_eq!(report.tree.node(ROOT).size, folders + single);
}

#[cfg(unix)]
#[test]
fn symbolic_links_are_not_followed() {
    let outside = TempDir::new().unwrap();
    write_file(outside.path().join("big"), 500_000);
    let root = TempDir::new().unwrap();
    symlink(outside.path(), root.path().join("elsewhere")).unwrap();
    symlink(root.path(), root.path().join("loop")).unwrap();
    symlink("missing", root.path().join("broken")).unwrap();

    let report = scan(root.path());

    assert_eq!((report.files, report.folders), (3, 1));
    assert!(report.unreadable.is_empty());
    let kinds = report.tree.node(ROOT).children.iter().map(|&id| report.tree.node(id).kind);
    assert!(kinds.into_iter().all(|kind| kind == crate::tree::NodeKind::File));
}

#[cfg(unix)]
#[test]
fn the_named_folder_may_be_a_symbolic_link() {
    let target = TempDir::new().unwrap();
    write_file(target.path().join("file"), 1);
    let links = TempDir::new().unwrap();
    let link = links.path().join("link");
    symlink(target.path(), &link).unwrap();

    assert_eq!(scan(&link).files, 1);
}

#[test]
fn a_missing_root_or_a_file_is_an_error() {
    let root = TempDir::new().unwrap();
    write_file(root.path().join("file"), 1);
    let error = |name| start(&root.path().join(name), Filesystems::RootOnly).err().map(|e| e.kind());

    assert_eq!(error("missing"), Some(io::ErrorKind::NotFound));
    assert_eq!(error("file"), Some(io::ErrorKind::NotADirectory));
}

#[test]
fn folders_larger_than_one_batch_are_complete() {
    const FILES: usize = BATCH_SIZE * 2 + 1;
    let root = TempDir::new().unwrap();
    for number in 0..FILES {
        write_file(root.path().join(number.to_string()), 0);
    }
    assert_eq!(scan(root.path()).files, FILES);
}

/// State for tests that feed the scan by hand, without threads.
fn shared_for(root: &Path, filesystems: Filesystems) -> Shared {
    Shared::new(root.to_path_buf(), Entry::read_root(root).unwrap(), filesystems)
}

fn entry_on_device(root: &Path, device_offset: u64) -> Entry {
    let device = Entry::read_root(root).unwrap().id.device + device_offset;
    let id = entry::FileId { device, number: 0 };
    Entry { name: "mounted".into(), kind: EntryKind::Folder, id, allocated: 4096, modified: 0 }
}

#[test]
fn other_file_systems_are_skipped_unless_requested() {
    let root = TempDir::new().unwrap();
    for (filesystems, folders, skipped) in [(Filesystems::RootOnly, 1, 1), (Filesystems::All, 2, 0)] {
        let shared = shared_for(root.path(), filesystems);
        let job = shared.next_job().unwrap();
        shared.add_entries(&job, vec![entry_on_device(root.path(), 1)]);
        let report = shared.take_report();
        assert_eq!((report.folders, report.skipped_mounts), (folders, skipped));
    }
}

#[test]
fn a_folder_that_appears_twice_is_counted_once() {
    let root = TempDir::new().unwrap();
    let shared = shared_for(root.path(), Filesystems::RootOnly);
    let job = shared.next_job().unwrap();
    shared.add_entries(&job, vec![entry_on_device(root.path(), 0), entry_on_device(root.path(), 0)]);
    assert_eq!(shared.progress().folders, 2);
}

#[test]
fn a_folder_that_cannot_be_read_is_reported_but_a_deleted_one_is_not() {
    let root = TempDir::new().unwrap();
    let shared = shared_for(root.path(), Filesystems::RootOnly);
    // Listing a plain file fails for every user, unlike a permission test that root would pass.
    write_file(root.path().join("file"), 1);
    scan_folder(&shared, &FolderJob { path: root.path().join("file"), node: ROOT });
    scan_folder(&shared, &FolderJob { path: root.path().join("deleted"), node: ROOT });

    let unreadable = shared.take_report().unreadable;
    assert_eq!(unreadable.len(), 1);
    assert_eq!(unreadable[0].path, root.path().join("file"));
}

#[test]
fn cancelling_releases_waiting_threads() {
    let root = TempDir::new().unwrap();
    let shared = Arc::new(shared_for(root.path(), Filesystems::RootOnly));
    // This job is never finished, so every other thread would wait forever.
    let _held = shared.next_job().unwrap();
    let waiting = {
        let shared = Arc::clone(&shared);
        thread::spawn(move || shared.next_job().is_none())
    };
    assert!(!shared.wait_until_over(Duration::from_millis(50)));

    shared.cancel();

    assert!(waiting.join().unwrap());
    assert!(shared.wait_until_over(Duration::ZERO));
}

#[cfg(feature = "gui")]
#[test]
fn the_numbers_stay_after_the_report_was_taken() {
    let root = tempfile::TempDir::new().unwrap();
    fs::write(root.path().join("file"), "x").unwrap();
    let target = Target { root: root.path().to_path_buf(), filesystems: Filesystems::RootOnly };
    let scan = target.scan().unwrap();
    let control = scan.control();
    let report = scan.finish();
    assert_eq!((report.files, control.progress().files), (1, 1));
}

#[cfg(windows)]
mod on_windows;
