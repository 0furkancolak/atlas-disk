use std::fs;

use tempfile::TempDir;

use super::*;

/// Stands for a home folder, so that nothing real is touched.
fn sample() -> (TempDir, PathBuf) {
    let folder = TempDir::new().unwrap();
    let home = folder.path().canonicalize().unwrap();
    fs::create_dir_all(home.join("code/target")).unwrap();
    fs::create_dir(home.join(".ssh")).unwrap();
    fs::write(home.join("code/target/x"), "x").unwrap();
    (folder, home)
}

fn item(path: PathBuf) -> Item {
    Item { path, bytes: 10 }
}

fn remove(path: &Path) -> io::Result<()> {
    fs::remove_dir_all(path)
}

#[test]
fn a_problem_does_not_stop_the_other_entries() {
    let (_folder, home) = sample();
    let items = [home.join(".ssh"), home.join("gone"), home.join("code/target")].map(item);
    let outcome = move_all_with(&items, Some(&home), remove);

    assert_eq!((outcome.moved, outcome.bytes), (1, 10));
    assert_eq!(outcome.problems, [".ssh: Holds keys and passwords", "gone: it is not there any more"]);
    assert!(home.join(".ssh").exists());
    assert!(!home.join("code/target").exists());
}

#[cfg(unix)]
#[test]
fn a_folder_that_became_a_link_is_not_followed() {
    let (_folder, home) = sample();
    fs::rename(home.join("code"), home.join("moved")).unwrap();
    std::os::unix::fs::symlink(home.join("moved"), home.join("code")).unwrap();
    let outcome = move_all_with(&[item(home.join("code/target"))], Some(&home), remove);

    assert_eq!(outcome.moved, 0);
    assert!(home.join("moved/target").exists());
}

#[cfg(target_os = "macos")]
#[test]
fn an_application_that_is_running_is_noticed() {
    let program = std::env::current_exe().unwrap();
    assert!(system::is_running(program.parent().unwrap()));
    assert!(!system::is_running(&sample().1));
}

/// Only on a machine of the CI, because it leaves an entry in the real Recycle Bin.
#[cfg(windows)]
#[test]
fn windows_takes_a_folder_and_reports_what_it_cannot_take() {
    if std::env::var_os("CI").is_none() {
        return;
    }
    let (folder, _) = sample();
    let target = folder.path().join("code").join("target");
    system::move_to_trash(&target).unwrap();
    assert!(!target.exists());
    assert!(system::move_to_trash(&target).is_err());
}
