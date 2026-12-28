use std::path::PathBuf;

use super::*;

fn home() -> PathBuf {
    PathBuf::from(if cfg!(windows) { r"C:\Users\ada" } else { "/home/ada" })
}

fn below_home(path: &str) -> Option<Protection> {
    protection(&home().join(path), Some(&home()))
}

#[test]
fn the_way_to_the_home_folder_is_protected() {
    let home = home();
    for path in home.ancestors() {
        assert!(protection(path, Some(&home)).is_some(), "{path:?}");
    }
}

#[test]
fn main_folders_stay_but_their_contents_may_go() {
    for folder in ["Documents", "Downloads", "Library/Caches", "Library/Application Support"] {
        let protection = below_home(folder).unwrap_or_else(|| panic!("{folder} is not protected"));
        assert!(!protection.covers_contents, "{folder}");
        assert_eq!(below_home(&format!("{folder}/something")), None, "{folder}");
    }
    for folder in [
        "Library",
        "Library/Unknown",
        "AppData",
        "AppData/Local",
        "AppData/Roaming",
        ".config",
        ".local",
        ".local/share",
    ] {
        assert!(below_home(folder).is_some(), "{folder}");
    }
}

#[test]
fn private_data_is_protected_with_everything_in_it() {
    for path in [
        ".ssh",
        ".SSH/id_ed25519",
        "Library/Keychains/login.keychain-db",
        "Library/Mail/V10",
        "Library/Mobile Documents/notes",
        "Library/Application Support/MobileSync/Backup/x",
        "Library/Containers/com.docker.docker/Data/vms/0/data/Docker.raw",
        "Pictures/Family.photoslibrary/originals",
        "code/.git",
        "code/.git/objects/pack",
        ".Trash/old",
        ".local/share/Trash/files/old",
    ] {
        assert!(below_home(path).is_some_and(|protection| protection.covers_contents), "{path}");
    }
}

#[test]
fn an_application_goes_as_a_whole_or_not_at_all() {
    assert_eq!(below_home("Applications/Editor.app"), None);
    assert!(below_home("Applications/Editor.app/Contents").is_some());
}

#[test]
fn own_files_and_caches_may_go() {
    for path in ["film.mkv", "code/target", ".cache/pip", "Library/Caches/Editor", ".github", "Library2"] {
        assert_eq!(below_home(path), None, "{path}");
    }
    assert_eq!(below_home("Library/Containers/org.example/Data/Library/Caches/pages"), None);
}

#[test]
fn unclear_paths_are_protected() {
    assert!(protection(Path::new("relative/path"), None).is_some());
    assert!(below_home("code/../.ssh").is_some());
}

#[cfg(unix)]
#[test]
fn the_system_and_other_accounts_are_protected() {
    let is_protected = |path| protection(Path::new(path), Some(&home())).is_some();
    let other_account = if cfg!(target_os = "macos") { "/Users/bob/film.mkv" } else { "/home/bob/film.mkv" };
    for path in ["/", "/usr", "/usr/lib/x", "/etc/passwd", "/Applications", "/Volumes/Disk", other_account] {
        assert!(is_protected(path), "{path}");
    }
    for path in
        ["/Applications/Editor.app", "/Volumes/Disk/film.mkv", "/media/ada/Disk/film.mkv", "/mnt/disk/x"]
    {
        assert!(!is_protected(path), "{path}");
    }
    assert!(is_protected("/media/ada/Disk"));
}

#[test]
fn systems_accounts_and_backups_on_other_disks_are_protected() {
    let protection = |path: &str| on_other_disk(&path.split('/').collect::<Vec<_>>());
    for path in [
        "System/Library",
        "Windows/System32",
        ".Spotlight-V100",
        "Backups.backupdb/Mac/Latest",
        "2026-12-28-101500.backup/Data/film.mkv",
        "Mac.backupbundle/bands/1",
        "Users/bob/.ssh/id_ed25519",
        "Users/bob/Library/Mail",
    ] {
        assert!(protection(path).is_some_and(|protection| protection.covers_contents), "{path}");
    }
    for path in ["Users", "Users/bob", "home/bob", "Users/bob/Documents"] {
        assert!(protection(path).is_some_and(|protection| !protection.covers_contents), "{path}");
    }
    for path in ["film.mkv", "Projects/app/target", "Users/bob/film.mkv", "Archive/old.backup"] {
        assert_eq!(protection(path), None, "{path}");
    }
}

#[cfg(windows)]
#[test]
fn the_system_and_other_accounts_are_protected() {
    let is_protected = |path| protection(Path::new(path), Some(&home())).is_some();
    for path in [r"C:\", r"C:\windows\System32", r"C:\Program Files\Editor", r"C:\Users\bob\film.mkv", r"D:\"]
    {
        assert!(is_protected(path), "{path}");
    }
    assert!(!is_protected(r"D:\film.mkv"));
}
