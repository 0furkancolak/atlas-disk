use std::ffi::OsString;
use std::os::unix::ffi::OsStringExt;
use std::path::PathBuf;

use super::*;

fn parse_text(arguments: &[&str]) -> Result<Command, String> {
    parse(arguments.iter().map(OsString::from))
}

fn scan_request(arguments: &[&str]) -> ScanRequest {
    match parse_text(arguments) {
        Ok(Command::Scan(request)) => request,
        other => panic!("expected a scan, got {other:?}"),
    }
}

#[test]
fn defaults_to_the_current_folder_on_one_file_system() {
    let expected = ScanRequest {
        target: Target { root: PathBuf::from("."), filesystems: Filesystems::RootOnly },
        output: OutputMode::Automatic,
        folder_count: DEFAULT_FOLDER_COUNT,
    };
    assert_eq!(scan_request(&[]), expected);
}

#[test]
fn reads_every_option() {
    let expected = ScanRequest {
        target: Target { root: PathBuf::from("/data"), filesystems: Filesystems::All },
        output: OutputMode::Plain,
        folder_count: 5,
    };
    assert_eq!(scan_request(&["--plain", "-n", "5", "/data", "--all-filesystems"]), expected);
}

#[test]
fn double_dash_allows_a_path_that_starts_with_a_dash() {
    assert_eq!(scan_request(&["--", "-p"]).target.root, PathBuf::from("-p"));
}

#[test]
fn accepts_a_path_that_is_not_utf8() {
    let path = OsString::from_vec(vec![b'a', 0xff]);
    let Ok(Command::Scan(request)) = parse([path.clone()]) else { panic!("expected a scan") };
    assert_eq!(request.target.root, PathBuf::from(path));
}

#[test]
fn help_and_version_win_over_other_arguments() {
    assert_eq!(parse_text(&["/data", "--help"]), Ok(Command::Help));
    assert_eq!(parse_text(&["-V"]), Ok(Command::Version));
}

#[test]
fn rejects_bad_input() {
    let bad: [&[&str]; 8] = [
        &["--delete"],
        &["-x"],
        &["one", "two"],
        &[""],
        &["-n"],
        &["-n", "0"],
        &["-n", "many"],
        &["-n", "99999999999999999999999"],
    ];
    for arguments in bad {
        assert!(parse_text(arguments).is_err(), "{arguments:?} was accepted");
    }
}

#[test]
fn a_long_option_takes_its_value_after_an_equals_sign_too() {
    assert_eq!(scan_request(&["--count=5", "/data"]), scan_request(&["--count", "5", "/data"]));
    for bad in ["--count=", "--count=0", "--count=5=5", "--unknown=5", "--=5", "-n=5"] {
        assert!(parse_text(&[bad]).is_err(), "{bad} was accepted");
    }
}

#[test]
fn an_option_without_a_value_rejects_one() {
    for option in ["--plain", "--json", "--gui", "--all-filesystems", "--help", "--version"] {
        let expected = format!("option '{option}' does not take a value");
        assert_eq!(parse_text(&[&format!("{option}=yes")]), Err(expected));
    }
}

#[test]
fn an_equals_sign_in_a_path_is_kept() {
    assert_eq!(scan_request(&["a=b"]).target.root, PathBuf::from("a=b"));
    assert_eq!(scan_request(&["--", "--count=5"]).target.root, PathBuf::from("--count=5"));
}

#[test]
fn only_one_kind_of_output_can_be_chosen() {
    assert_eq!(scan_request(&["--json"]).output, OutputMode::Json);
    assert_eq!(scan_request(&["--gui", "--gui"]).output, OutputMode::Window);
    for pair in [["--plain", "--json"], ["--json", "--gui"], ["--gui", "-p"]] {
        assert!(parse_text(&pair).is_err(), "{pair:?} was accepted");
    }
}
