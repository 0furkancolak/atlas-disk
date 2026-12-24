//! Runs the real program without a terminal, where it prints plain text.

use std::fs::{self, Permissions};
use std::os::unix::fs::{MetadataExt, PermissionsExt};
use std::os::unix::process::CommandExt;
use std::path::Path;
use std::process::{Command, Output, Stdio};

use tempfile::TempDir;

/// The user "nobody" on Linux. Any user without special rights would do.
const UNPRIVILEGED_USER: u32 = 65534;

fn atlas_disk() -> Command {
    Command::new(env!("CARGO_BIN_EXE_atlas-disk"))
}

fn run(command: &mut Command) -> (Option<i32>, String, String) {
    let Output { status, stdout, stderr } = command.output().unwrap();
    (status.code(), String::from_utf8(stdout).unwrap(), String::from_utf8(stderr).unwrap())
}

fn write_file(path: impl AsRef<Path>, size: usize) {
    fs::write(path, vec![7; size]).unwrap();
}

fn sample_folder() -> TempDir {
    let root = TempDir::new().unwrap();
    fs::create_dir_all(root.path().join("large/nested")).unwrap();
    fs::create_dir(root.path().join("small")).unwrap();
    write_file(root.path().join("large/nested/data"), 3_000_000);
    write_file(root.path().join("small/data"), 10_000);
    root
}

#[test]
fn lists_the_largest_folders_first() {
    let root = sample_folder();
    let (code, stdout, stderr) = run(atlas_disk().arg(root.path()));

    assert_eq!((code, stderr.as_str()), (Some(0), ""));
    assert!(stdout.contains("in 2 files and 4 folders"), "{stdout}");
    let folders: Vec<&str> =
        stdout.lines().skip(3).filter_map(|line| line.split_whitespace().last()).collect();
    assert_eq!(folders, ["large", "large/nested", "small"]);
}

#[test]
fn the_total_agrees_with_du() {
    let root = sample_folder();
    fs::hard_link(root.path().join("large/nested/data"), root.path().join("small/link")).unwrap();
    // Less than 1 MiB in total would be shown in KiB, the unit of `du -k`.
    fs::remove_file(root.path().join("large/nested/data")).unwrap();
    write_file(root.path().join("small/link"), 300_000);
    fs::hard_link(root.path().join("small/link"), root.path().join("large/second")).unwrap();

    let (_, du, _) = run(Command::new("du").arg("-sk").arg(root.path()));
    let kibibytes = du.split_whitespace().next().unwrap();
    let (_, stdout, _) = run(atlas_disk().arg("--plain").arg(root.path()));

    assert!(stdout.contains(&format!("\n{kibibytes}.0 KiB in ")), "du: {du}\natlas-disk: {stdout}");
}

#[test]
fn unreadable_folders_are_reported_and_the_rest_is_shown() {
    let root = sample_folder();
    fs::set_permissions(root.path(), Permissions::from_mode(0o755)).unwrap();
    let locked = root.path().join("locked");
    fs::create_dir(&locked).unwrap();
    fs::set_permissions(&locked, Permissions::from_mode(0o000)).unwrap();

    let mut command = atlas_disk();
    command.arg(root.path());
    let runs_as_root = fs::metadata(root.path()).unwrap().uid() == 0;
    if runs_as_root {
        // Root could read the locked folder.
        command.uid(UNPRIVILEGED_USER);
    }
    let (code, stdout, stderr) = run(&mut command);

    assert_eq!(code, Some(0));
    assert!(stdout.contains("large/nested"), "{stdout}");
    assert!(stderr.starts_with("Could not fully read 1 folder:\n"), "{stderr}");
    assert!(stderr.contains("locked: Permission denied"), "{stderr}");
}

#[test]
fn scanning_changes_nothing() {
    let root = sample_folder();
    let snapshot = |path: &str| {
        let metadata = fs::metadata(root.path().join(path)).unwrap();
        (metadata.len(), metadata.mtime_nsec(), metadata.ctime_nsec(), metadata.mode())
    };
    let paths = ["", "large", "large/nested", "large/nested/data", "small", "small/data"];
    let before = paths.map(snapshot);
    run(atlas_disk().arg(root.path()));
    assert_eq!(paths.map(snapshot), before);
}

#[test]
fn bad_paths_and_options_fail_with_a_message() {
    let root = sample_folder();
    let (code, stdout, stderr) = run(atlas_disk().arg(root.path().join("missing")));
    assert_eq!((code, stdout.as_str()), (Some(1), ""));
    assert!(stderr.contains("missing: No such file"), "{stderr}");

    let (code, _, stderr) = run(atlas_disk().arg(root.path().join("small/data")));
    assert_eq!(code, Some(1));
    assert!(stderr.contains("not a folder"), "{stderr}");

    let (code, _, stderr) = run(atlas_disk().arg("--delete"));
    assert_eq!(code, Some(2));
    assert!(stderr.contains("unknown option '--delete'"), "{stderr}");
}

#[test]
fn a_reader_that_leaves_early_is_not_an_error() {
    let root = sample_folder();
    let mut child =
        atlas_disk().arg(root.path()).stdout(Stdio::piped()).stderr(Stdio::piped()).spawn().unwrap();
    drop(child.stdout.take());
    let output = child.wait_with_output().unwrap();
    assert!(output.status.success());
    assert!(output.stderr.is_empty());
}
