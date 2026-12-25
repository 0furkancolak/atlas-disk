use super::*;

#[test]
fn the_ending_decides_whatever_its_case() {
    for (name, expected) in [
        ("holiday.MOV", FileType::Video),
        ("a.b.jpg", FileType::Image),
        ("backup.tar.gz", FileType::Archive),
        ("libatlas.rlib", FileType::Program),
        ("Cargo.lock", FileType::Code),
    ] {
        assert_eq!(FileType::of(OsStr::new(name)), expected, "{name}");
    }
}

#[test]
fn names_without_a_known_ending_are_other() {
    for name in ["README", ".mp4", "file.", "file.unknown", ""] {
        assert_eq!(FileType::of(OsStr::new(name)), FileType::Other, "{name}");
    }
}

#[test]
fn no_ending_belongs_to_two_types() {
    let mut all: Vec<&str> = FileType::ALL.iter().flat_map(|kind| kind.extensions()).copied().collect();
    let count = all.len();
    all.sort_unstable();
    all.dedup();
    assert_eq!(all.len(), count);
}

#[test]
fn labels_can_be_read_back() {
    for kind in FileType::ALL {
        assert_eq!(FileType::from_label(&kind.label().to_lowercase()), Some(kind));
    }
    assert_eq!(FileType::from_label("film"), None);
}
