//! Runs the real program in a pseudo terminal and uses it like a person would.

mod session;

use std::fs;

use rustix::process::Signal;
use session::Session;
use tempfile::TempDir;

const ENTER: &str = "\r";
const BACKSPACE: &str = "\x7f";
const CONTROL_C: &str = "\x03";
const CLEAR_SCREEN: &str = "\x1b[2J";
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
fn a_termination_signal_restores_the_terminal() {
    for signal in [Signal::TERM, Signal::INT, Signal::HUP] {
        let root = sample_folder();
        let mut session = Session::start(root.path());
        session.wait_for("zzzzz");
        session.signal(signal);

        let (code, output) = session.finish();
        assert_eq!(code, Some(130));
        assert!(output.contains(LEAVE_FULL_SCREEN));
    }
}

#[test]
fn survives_shrinking_to_a_tiny_terminal() {
    let root = sample_folder();
    let mut session = Session::start(root.path());
    session.wait_for("zzzzz");
    for (columns, rows) in [(1, 1), (5, 2), (90, 25)] {
        session.resize(columns, rows);
        session.signal(Signal::WINCH);
        session.wait_for(CLEAR_SCREEN);
    }
    session.wait_for("zzzzz");
    session.send("q");
    assert_eq!(session.finish().0, Some(0));
}
