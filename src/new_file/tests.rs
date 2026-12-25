use std::fs;

use tempfile::TempDir;

use super::*;

#[test]
fn an_existing_file_is_kept_and_the_message_says_what_to_do() {
    let folder = TempDir::new().unwrap();
    let path = folder.path().join("scan");
    fs::write(&path, "precious").unwrap();
    let error = create(&path).unwrap_err();
    assert_eq!(error.kind(), ErrorKind::AlreadyExists);
    assert!(error.to_string().contains("choose another name"));
    assert_eq!(fs::read_to_string(&path).unwrap(), "precious");
}
