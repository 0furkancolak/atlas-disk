use super::*;

const IN_APP: &str = "/Applications/atlas-disk.app/Contents/MacOS/atlas-disk";

fn arguments_of(program: &str, given: &[&str]) -> Vec<OsString> {
    arguments(Some(Path::new(program)), given.iter().map(OsString::from))
}

#[test]
fn the_app_lets_the_user_choose_a_folder() {
    assert_eq!(arguments_of(IN_APP, &[]), ["--choose-folder"]);
}

#[test]
fn given_arguments_stay_as_they_are() {
    assert_eq!(arguments_of(IN_APP, &["--version"]), ["--version"]);
}

#[test]
fn other_places_are_no_app() {
    for program in [
        "/usr/local/bin/atlas-disk",
        "/work/MacOS/atlas-disk",
        "/work/Contents/MacOS/atlas-disk",
        "/work/atlas.app/atlas-disk",
        "atlas-disk",
    ] {
        assert!(arguments_of(program, &[]).is_empty(), "{program}");
    }
    assert!(arguments(None, std::iter::empty()).is_empty());
}
