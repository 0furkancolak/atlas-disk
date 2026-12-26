use super::system::{names_volume, readable_path};
use super::*;

#[test]
fn mounted_drives_are_told_from_junctions() {
    for volume in [r"\\?\Volume{0c5f}\", r"\\?\volume{0c5f}"] {
        assert!(names_volume(Path::new(volume)), "{volume}");
    }
    for other in [r"\\?\C:\data", r"C:\Volume{0c5f}", r"\\?\Volume{0c5f}\data", "data"] {
        assert!(!names_volume(Path::new(other)), "{other}");
    }
}

#[test]
fn people_see_short_paths() {
    let cases = [
        (r"\\?\C:\data\ş", r"C:\data\ş"),
        (r"\\?\C:\", r"C:\"),
        (r"\\?\UNC\server\share\x", r"\\server\share\x"),
        (r"C:\data", r"C:\data"),
        (r"\\?\Volume{0c5f}\x", r"\\?\Volume{0c5f}\x"),
    ];
    for (path, readable) in cases {
        assert_eq!(readable_path(Path::new(path)), Path::new(readable));
    }
}
