use std::ffi::OsString;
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
        start: Start::AtOnce,
        output: OutputMode::Automatic,
        folder_count: DEFAULT_FOLDER_COUNT,
        topic: Topic::Folders,
        filter: Filter::default(),
        files: ScanFiles::default(),
    };
    assert_eq!(scan_request(&[]), expected);
}

#[test]
fn reads_every_option() {
    let expected = ScanRequest {
        target: Target { root: PathBuf::from("/data"), filesystems: Filesystems::All },
        start: Start::AtOnce,
        output: OutputMode::Plain,
        folder_count: 5,
        topic: Topic::Folders,
        filter: Filter::default(),
        files: ScanFiles::default(),
    };
    assert_eq!(scan_request(&["--plain", "-n", "5", "/data", "--all-filesystems"]), expected);
}

#[test]
fn double_dash_allows_a_path_that_starts_with_a_dash() {
    assert_eq!(scan_request(&["--", "-p"]).target.root, PathBuf::from("-p"));
}

#[test]
fn accepts_a_path_that_is_not_utf8() {
    #[cfg(unix)]
    let path: OsString = std::os::unix::ffi::OsStringExt::from_vec(vec![b'a', 0xff]);
    #[cfg(windows)]
    let path: OsString = std::os::windows::ffi::OsStringExt::from_wide(&[0x61, 0xd800]);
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
    for option in ["--plain", "--json", "--csv", "--gui", "--all-filesystems", "--help", "--version"] {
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

#[test]
fn filters_are_combined() {
    let request = scan_request(&["--min-size", "1M", "--older-than=30", "--type", "video", "/data"]);
    let expected = Filter {
        min_size: 1 << 20,
        age: Some(AgeLimit::OlderThan(30)),
        file_type: Some(crate::filetype::FileType::Video),
    };
    assert_eq!((request.filter, request.output), (expected, OutputMode::Automatic));
}

#[test]
fn asking_for_a_text_leaves_out_the_treemap() {
    for arguments in [["--show", "types"], ["--save", "file"], ["--compare", "file"]] {
        assert_eq!(scan_request(&arguments).output, OutputMode::Plain, "{arguments:?}");
    }
    assert_eq!(scan_request(&["--open", "file"]).output, OutputMode::Automatic);
    assert_eq!(scan_request(&["--gui", "--compare", "file"]).output, OutputMode::Window);
}

#[test]
fn options_that_do_not_go_together_are_errors() {
    let bad: [&[&str]; 8] = [
        &["--open", "file", "/data"],
        &["--open", "file", "--save", "other"],
        &["--show", "types", "--compare", "file"],
        &["--show", "types", "--json"],
        &["--compare", "file", "--csv"],
        &["--save", "file", "--gui"],
        &["--older-than", "1", "--newer-than", "2"],
        &["--save"],
    ];
    for arguments in bad {
        assert!(parse_text(arguments).is_err(), "{arguments:?} was accepted");
    }
}

#[test]
fn choosing_the_folder_opens_the_window_and_names_nothing_to_scan() {
    let request = scan_request(&["--choose-folder", "--type", "image"]);
    assert_eq!((request.start, request.output), (Start::AfterChoosing, OutputMode::Window));
    assert_eq!(scan_request(&["--gui", "--choose-folder"]).start, Start::AfterChoosing);
    for other in
        [&["/data"][..], &["--open", "scan"], &["--all-filesystems"], &["--json"], &["--save", "scan"]]
    {
        let arguments = [&["--choose-folder"], other].concat();
        assert!(parse_text(&arguments).is_err(), "{arguments:?}");
    }
}
