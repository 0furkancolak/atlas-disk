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

#[cfg(target_os = "linux")]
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

#[cfg(windows)]
#[test]
fn explorer_selects_the_entry_and_a_missing_one_is_an_error() {
    let command = command_for(Path::new(r"C:\my data\a, b"));
    assert_eq!(command.get_program(), "explorer.exe");
    assert_eq!(arguments(&command), [r#"/select,"C:\my data\a, b""#]);
    assert!(reveal(Path::new(r"C:\no such file")).is_err());
}
