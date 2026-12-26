//! Runs the real program in a pseudo terminal and uses it like a person would.
#![cfg(unix)]

mod session;

use std::fs;

use rustix::process::Signal;
use session::Session;
use tempfile::TempDir;

const ENTER: &str = "\r";
const BACKSPACE: &str = "\x7f";
const CONTROL_C: &str = "\x03";
const CLEAR_SCREEN: &str = "\x1b[2J";
const HIDE_CURSOR: &str = "\x1b[?25l";
const SHOW_CURSOR: &str = "\x1b[?25h";
/// Shells report a program that a signal ended as 128 plus the signal number.
const SIGNAL_EXIT_BASE: i32 = 128;
const STOP_MOUSE: &str = "\x1b[?1000l";
const LEAVE_FULL_SCREEN: &str = "\x1b[?1049l";

/// The names share no letters: the program only sends screen cells that changed,
/// so a common letter would split the name in the output.
fn sample_folder() -> TempDir {
    let root = TempDir::new().unwrap();
    fs::create_dir(root.path().join("ooooo")).unwrap();
    fs::write(root.path().join("ooooo/wwwww"), vec![7; 500_000]).unwrap();
    fs::write(root.path().join("zzzzz"), vec![7; 50_000]).unwrap();
    root
}

#[test]
fn opens_a_folder_goes_back_and_quits() {
    let root = sample_folder();
    let mut session = Session::start(root.path());
    session.wait_for("zzzzz");
    session.send(ENTER);
    session.wait_for("wwwww");
    session.send(BACKSPACE);
    session.wait_for("zzzzz");
    session.send("q");

    let (code, output) = session.finish();
    assert_eq!(code, Some(0));
    assert!(output.contains(LEAVE_FULL_SCREEN));
    assert!(root.path().join("ooooo/wwwww").exists());
}

#[test]
fn control_c_quits_and_restores_the_terminal() {
    let root = sample_folder();
    let mut session = Session::start(root.path());
    session.wait_for("zzzzz");
    session.send(CONTROL_C);

    let (code, output) = session.finish();
    assert_eq!(code, Some(0));
    assert!(output.contains(LEAVE_FULL_SCREEN));
}

#[test]
fn a_termination_signal_restores_the_terminal_and_the_cursor() {
    for signal in [Signal::TERM, Signal::INT, Signal::HUP, Signal::QUIT] {
        let root = sample_folder();
        let mut session = Session::start(root.path());
        session.wait_for("zzzzz");
        session.signal(signal);

        let (code, output) = session.finish();
        assert_eq!(code, Some(SIGNAL_EXIT_BASE + signal.as_raw()), "{signal:?}");
        assert!(output.contains(LEAVE_FULL_SCREEN), "{signal:?}");
        assert!(output.contains(STOP_MOUSE), "{signal:?} left the mouse to the program");
        assert!(output.rfind(SHOW_CURSOR) > output.rfind(HIDE_CURSOR), "{signal:?} left the cursor hidden");
    }
}

#[test]
fn survives_shrinking_to_a_tiny_terminal() {
    let root = sample_folder();
    let mut session = Session::start(root.path());
    session.wait_for("zzzzz");
    // Every step waits for output that only a frame of the new size contains. A key that arrives
    // together with a size change may stay unread until the next key, see the README.
    for (columns, rows, sign) in [(1, 1, CLEAR_SCREEN), (5, 3, "\x1b[3;1H"), (90, 25, "\x1b[25;1H")] {
        session.resize(columns, rows);
        session.signal(Signal::WINCH);
        session.wait_for(sign);
    }
    session.send("q");
    assert_eq!(session.finish().0, Some(0));
}

#[test]
fn r_scans_again_and_reports_a_folder_that_is_gone() {
    let root = sample_folder();
    let mut session = Session::start(root.path());
    session.wait_for("zzzzz");
    fs::write(root.path().join("QQQQQ"), vec![7; 900_000]).unwrap();
    session.send("r");
    session.wait_for("QQQQQ");

    fs::remove_dir_all(root.path()).unwrap();
    session.send("r");
    session.wait_for("Could not scan again");
    session.send("q");
    assert_eq!(session.finish().0, Some(0));
}

#[test]
fn searches_and_reacts_to_the_mouse() {
    let root = sample_folder();
    let mut session = Session::start(root.path());
    session.wait_for("zzzzz");
    session.send("/www");
    session.wait_for("1 match");
    session.send(ENTER);
    session.wait_for("wwwww");
    // The right button goes back.
    session.send("\x1b[<2;5;5M");
    session.wait_for("zzzzz");
    // The first row of the list is the folder, which is selected already.
    session.send("\x1b[<0;80;3M");
    session.wait_for("wwwww");
    session.send("q");
    assert_eq!(session.finish().0, Some(0));
}
