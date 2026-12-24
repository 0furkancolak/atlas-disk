use std::ffi::OsStr;

use super::*;

fn arguments(command: &Command) -> Vec<&OsStr> {
    command.get_args().collect()
}

#[cfg(target_os = "macos")]
#[test]
fn finder_selects_the_entry() {
    let command = command_for(Path::new("/data/file"));
    assert_eq!(command.get_program(), "open");
    assert_eq!(arguments(&command), ["-R", "/data/file"]);
}

#[cfg(not(target_os = "macos"))]
#[test]
fn opens_a_folder_itself_and_the_folder_of_a_file() {
    let root = tempfile::TempDir::new().unwrap();
    let file = root.path().join("file");
    std::fs::write(&file, "").unwrap();
    for path in [root.path(), &file] {
        let command = command_for(path);
        assert_eq!(command.get_program(), "xdg-open");
        assert_eq!(arguments(&command), [root.path()]);
    }
}
