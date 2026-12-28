use super::*;

#[test]
fn the_startup_disk_is_not_scanned_twice() {
    let is_second = |root: &str, path: &str| is_second_view(OsStr::new(root), Path::new(path));
    assert!(is_second("/", "/System/Volumes/Data"));
    assert!(!is_second("/", "/Users"));
    assert!(!is_second("/System/Volumes", "/System/Volumes/Data"), "chosen by the user");
}
