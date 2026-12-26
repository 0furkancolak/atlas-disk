//! Runs the real program without a terminal, where it prints plain text.

use std::fs;
use std::path::{MAIN_SEPARATOR_STR, Path, PathBuf};
use std::process::{Command, Output, Stdio};

use tempfile::TempDir;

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

/// A path as the program prints it on this system.
fn shown(path: &str) -> String {
    path.replace('/', MAIN_SEPARATOR_STR)
}

/// The full path as the program prints it: Windows adds a start that people do not know.
fn full_path(path: &Path) -> PathBuf {
    let path = path.canonicalize().unwrap();
    path.to_str().unwrap().trim_start_matches(r"\\?\").into()
}

/// What reading a file must not change.
#[cfg(unix)]
fn state(metadata: &fs::Metadata) -> impl PartialEq + std::fmt::Debug + use<> {
    use std::os::unix::fs::MetadataExt;
    (metadata.len(), metadata.mtime_nsec(), metadata.ctime_nsec(), metadata.mode())
}

/// What reading a file must not change.
#[cfg(windows)]
fn state(metadata: &fs::Metadata) -> impl PartialEq + std::fmt::Debug + use<> {
    use std::os::windows::fs::MetadataExt;
    (metadata.len(), metadata.last_write_time(), metadata.creation_time(), metadata.file_attributes())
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
    assert_eq!(folders, ["large", &shown("large/nested"), "small"]);
}

#[test]
fn scanning_changes_nothing() {
    let root = sample_folder();
    let snapshot = |path: &str| state(&fs::metadata(root.path().join(path)).unwrap());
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
    let reason = if cfg!(windows) { "The system cannot find the file" } else { "No such file" };
    assert!(stderr.contains(&format!("missing: {reason}")), "{stderr}");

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

#[test]
fn json_output_agrees_with_the_folders() {
    let root = sample_folder();
    let (code, stdout, stderr) = run(atlas_disk().args(["--json", "-n", "2"]).arg(root.path()));
    assert_eq!((code, stderr.as_str()), (Some(0), ""));

    let value: serde_json::Value = serde_json::from_str(&stdout).unwrap();
    assert_eq!((&value["files"], &value["folders"]), (&2.into(), &4.into()));
    let folders = value["largest_folders"].as_array().unwrap();
    assert_eq!(folders.len(), 2);
    let large = full_path(root.path()).join("large");
    assert_eq!(folders[0]["path"], large.to_str().unwrap());
    // Written bytes that are not zero always take up at least their own length.
    assert!(folders[1]["bytes"].as_u64().unwrap() >= 3_000_000);
}

#[cfg(not(feature = "gui"))]
#[test]
fn a_build_without_the_window_says_how_to_get_it() {
    let (code, stdout, stderr) = run(atlas_disk().arg("--gui"));
    assert_eq!((code, stdout.as_str()), (Some(1), ""));
    assert!(stderr.contains("--features gui"), "{stderr}");
}

#[cfg(all(feature = "gui", target_os = "linux"))]
#[test]
fn the_window_needs_a_display() {
    let root = sample_folder();
    let mut command = atlas_disk();
    command.arg("--gui").arg(root.path()).env_remove("DISPLAY").env_remove("WAYLAND_DISPLAY");
    let (code, stdout, stderr) = run(&mut command);
    assert_eq!((code, stdout.as_str()), (Some(1), ""));
    assert!(stderr.contains("no display"), "{stderr}");
}

#[test]
fn a_saved_scan_can_be_opened_and_compared() {
    let (root, saved) = (sample_folder(), TempDir::new().unwrap());
    let file = saved.path().join("scan");
    let (code, first, stderr) = run(atlas_disk().arg("--save").arg(&file).arg(root.path()));
    assert_eq!(code, Some(0), "{stderr}");
    assert!(stderr.contains("Saved the scan"), "{stderr}");

    write_file(root.path().join("small/grown"), 5_000_000);
    let (_, opened, _) = run(atlas_disk().arg("--open").arg(&file));
    assert_eq!(opened, first);
    let (code, changes, _) = run(atlas_disk().arg("--compare").arg(&file).arg(root.path()));
    assert_eq!(code, Some(0));
    assert!(changes.contains("1 grew or are new, 0 shrank"), "{changes}");
    assert!(changes.contains(&shown("small/grown")), "{changes}");

    let (code, _, stderr) = run(atlas_disk().arg("--save").arg(&file).arg(root.path()));
    assert_eq!(code, Some(1));
    assert!(stderr.contains("already exists, choose another name"), "{stderr}");
}

#[test]
fn a_filter_limits_every_output() {
    let root = sample_folder();
    write_file(root.path().join("small/film.mp4"), 200_000);
    let filtered = |options: &[&str]| run(atlas_disk().args(options).arg(root.path())).1;
    let types = filtered(&["--show", "types", "--type", "video"]);
    assert!(types.contains("Video") && types.lines().count() == 1, "{types}");
    let csv = filtered(&["--csv", "--min-size", "1M"]);
    assert_eq!(csv.lines().filter(|line| line.contains(",file,")).count(), 1, "{csv}");
    assert!(!csv.contains("1970-01-01"), "{csv}");
}

#[test]
fn duplicates_are_listed_and_left_alone() {
    let root = sample_folder();
    fs::copy(root.path().join("large/nested/data"), root.path().join("small/copy")).unwrap();
    let (code, stdout, _) = run(atlas_disk().args(["--show", "duplicates"]).arg(root.path()));
    assert_eq!(code, Some(0));
    assert!(stdout.contains("1 group"), "{stdout}");
    assert!(
        stdout.contains(&shown("large/nested/data")) && stdout.contains(&shown("small/copy")),
        "{stdout}"
    );
    assert!(root.path().join("small/copy").exists());
}

/// macOS starts an app without arguments and terminal, in `/` and with a short PATH.
/// Without a display the window cannot open, so the message shows that the program tried to
/// open it instead of scanning the disk. On macOS this test would really open a window.
#[cfg(target_os = "linux")]
#[test]
fn a_program_in_an_app_opens_the_window_instead_of_scanning() {
    let built = Path::new(env!("CARGO_BIN_EXE_atlas-disk"));
    // Next to the program, because links do not reach other file systems.
    let folder = TempDir::new_in(built.parent().unwrap()).unwrap();
    let programs = folder.path().join("atlas-disk.app/Contents/MacOS");
    fs::create_dir_all(&programs).unwrap();
    let program = programs.join("atlas-disk");
    // A copy could not always be started: a test that starts a program at the same moment may
    // still hold it open for writing.
    fs::hard_link(built, &program).unwrap();

    let mut command = Command::new(&program);
    command.env_clear().env("PATH", "/usr/bin:/bin").current_dir("/").stdin(Stdio::null());
    let (code, stdout, stderr) = run(&mut command);
    let expected = if cfg!(feature = "gui") { "there is no display" } else { "this build has no window" };
    assert_eq!((code, stdout.as_str()), (Some(1), ""));
    assert!(stderr.contains(expected), "{stderr}");
}

/// Asks for a window in an environment without a display.
#[cfg(all(feature = "gui", target_os = "linux"))]
fn window_without_display() -> Command {
    let mut command = atlas_disk();
    command.arg("--choose-folder").env_remove("DISPLAY").env_remove("WAYLAND_DISPLAY");
    command
}

#[test]
#[cfg(all(feature = "gui", target_os = "linux"))]
fn a_window_without_a_display_is_an_error() {
    let (code, _, stderr) = run(&mut window_without_display());
    assert_eq!(code, Some(1));
    assert!(stderr.contains("there is no display"), "{stderr}");
}

#[test]
#[cfg(all(feature = "gui", target_os = "linux"))]
fn an_unreachable_display_is_an_error() {
    let folder = TempDir::new().unwrap();
    let nowhere = folder.path().join("no-such-socket");
    let mut command = window_without_display();
    command.env("WAYLAND_DISPLAY", nowhere).env("XDG_RUNTIME_DIR", folder.path());
    let (code, _, stderr) = run(&mut command);
    assert_eq!(code, Some(1));
    assert!(stderr.contains("could not open the window"), "{stderr}");
}

#[cfg(unix)]
mod on_unix {
    use std::fs::Permissions;
    use std::io::Read;
    use std::os::unix::fs::{MetadataExt, PermissionsExt};
    use std::os::unix::process::{CommandExt, ExitStatusExt};

    use rustix::process::{Pid, Signal, kill_process};

    use super::*;

    /// The user "nobody" on Linux. Any user without special rights would do.
    const UNPRIVILEGED_USER: u32 = 65534;

    /// Scans a folder without the right of root to read everything.
    fn unprivileged(folder: &Path) -> Command {
        let mut command = atlas_disk();
        command.arg(folder);
        let runs_as_root = fs::metadata(folder).unwrap().uid() == 0;
        if runs_as_root {
            command.uid(UNPRIVILEGED_USER);
        }
        command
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

        let (code, stdout, stderr) = run(&mut unprivileged(root.path()));
        // Otherwise the folder could not be removed after the test.
        fs::set_permissions(&locked, Permissions::from_mode(0o755)).unwrap();

        assert_eq!(code, Some(0));
        assert!(stdout.contains("large/nested"), "{stdout}");
        assert!(stderr.starts_with("Could not fully read 1 folder:\n"), "{stderr}");
        assert!(stderr.contains("locked: Permission denied"), "{stderr}");
    }

    #[test]
    fn a_root_that_cannot_be_read_is_an_error() {
        let root = TempDir::new().unwrap();
        fs::set_permissions(root.path(), Permissions::from_mode(0o000)).unwrap();
        let (code, stdout, stderr) = run(&mut unprivileged(root.path()));
        fs::set_permissions(root.path(), Permissions::from_mode(0o755)).unwrap();

        assert_eq!((code, stdout.as_str()), (Some(1), ""));
        assert!(stderr.contains("Permission denied"), "{stderr}");
    }

    #[test]
    fn a_signal_ends_the_program_while_it_prints() {
        let root = TempDir::new().unwrap();
        // More output than a pipe can hold, so that the program waits for its reader.
        for number in 0..2000 {
            fs::create_dir(root.path().join(format!("{number:0100}"))).unwrap();
        }
        for signal in [Signal::TERM, Signal::HUP] {
            let mut child =
                atlas_disk().args(["-n", "2000"]).arg(root.path()).stdout(Stdio::piped()).spawn().unwrap();
            let mut first_byte = [0];
            child.stdout.as_mut().unwrap().read_exact(&mut first_byte).unwrap();
            kill_process(Pid::from_child(&child), signal).unwrap();
            // A shell reports this as 128 plus the signal number, the exit code of the treemap.
            assert_eq!(child.wait().unwrap().signal(), Some(signal.as_raw()));
        }
    }
}

#[cfg(windows)]
#[path = "plain/on_windows.rs"]
mod on_windows;
