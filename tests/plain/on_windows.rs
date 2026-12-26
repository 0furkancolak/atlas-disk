use std::ffi::OsStr;
use std::fs::File;
use std::os::windows::process::CommandExt;
use std::process::Child;
use std::thread;
use std::time::{Duration, Instant};

use winapi_util::{HandleRef, console};
use windows_sys::Win32::Foundation::STATUS_CONTROL_C_EXIT;
use windows_sys::Win32::System::Console::{
    AllocConsole, CTRL_BREAK_EVENT, ENABLE_LINE_INPUT, GenerateConsoleCtrlEvent,
};

use super::*;

const TIMEOUT: Duration = Duration::from_secs(20);
const CREATE_NEW_PROCESS_GROUP: u32 = 0x0000_0200;
/// The group that every user belongs to, whatever the language of the system calls it.
const EVERYONE: &str = "*S-1-1-0";

/// Changes who may list a folder.
fn icacls(folder: &Path, arguments: [&str; 2]) {
    let output = Command::new("icacls").arg(folder).args(arguments).output().unwrap();
    assert!(output.status.success(), "{output:?}");
}

/// Runs the program while nobody may list `locked`.
fn run_without_access(root: &Path, locked: &Path) -> (Option<i32>, String, String) {
    icacls(locked, ["/deny", &format!("{EVERYONE}:(RD)")]);
    let result = run(atlas_disk().arg(root));
    // Otherwise the folder could not be removed after the test.
    icacls(locked, ["/remove:d", EVERYONE]);
    result
}

#[test]
fn unreadable_folders_are_reported_and_the_rest_is_shown() {
    let root = sample_folder();
    let locked = root.path().join("locked");
    fs::create_dir(&locked).unwrap();

    let (code, stdout, stderr) = run_without_access(root.path(), &locked);

    assert_eq!(code, Some(0));
    assert!(stdout.contains(r"large\nested"), "{stdout}");
    assert!(stderr.starts_with("Could not fully read 1 folder:\n"), "{stderr}");
    assert!(stderr.contains("locked: Access is denied"), "{stderr}");
    assert!(!stderr.contains(r"\\?\"), "{stderr}");
}

#[test]
fn a_root_that_cannot_be_read_is_an_error() {
    let root = TempDir::new().unwrap();
    let (code, stdout, stderr) = run_without_access(root.path(), root.path());
    assert_eq!((code, stdout.as_str()), (Some(1), ""));
    assert!(stderr.contains("Access is denied"), "{stderr}");
}

fn open_console(name: &str) -> File {
    File::options().read(true).write(true).open(name).unwrap()
}

/// In raw mode, which the treemap uses, a program receives single keys instead of lines.
fn receives_lines(keyboard: &File) -> bool {
    console::mode(HandleRef::from_file(keyboard)).unwrap() & ENABLE_LINE_INPUT != 0
}

fn wait_until(what: &str, mut is_reached: impl FnMut() -> bool) {
    let deadline = Instant::now() + TIMEOUT;
    while !is_reached() {
        assert!(Instant::now() < deadline, "{what}");
        thread::sleep(Duration::from_millis(20));
    }
}

fn start_treemap(folder: &OsStr, keyboard: &File) -> Child {
    atlas_disk()
        .arg(folder)
        .stdin(keyboard.try_clone().unwrap())
        .stdout(open_console("CONOUT$"))
        // Ctrl+Break is sent to a process group, which must not contain the tests.
        .creation_flags(CREATE_NEW_PROCESS_GROUP)
        .spawn()
        .unwrap()
}

#[test]
fn ctrl_break_ends_the_treemap_and_restores_the_console() {
    // SAFETY: the function takes no arguments. It fails when there is a console already.
    unsafe { AllocConsole() };
    let keyboard = open_console("CONIN$");
    assert!(receives_lines(&keyboard));
    let root = sample_folder();

    let mut child = start_treemap(root.path().as_os_str(), &keyboard);
    wait_until("the treemap did not start", || !receives_lines(&keyboard));
    // SAFETY: the function takes no pointers, and the child leads a process group of its own.
    assert_ne!(unsafe { GenerateConsoleCtrlEvent(CTRL_BREAK_EVENT, child.id()) }, 0);

    let mut status = None;
    wait_until("the program did not end", || {
        status = child.try_wait().unwrap();
        status.is_some()
    });
    assert_eq!(status.unwrap().code(), Some(STATUS_CONTROL_C_EXIT));
    assert!(receives_lines(&keyboard), "the console is still in raw mode");
}
