use super::*;

fn given(text: &str) -> Option<OsString> {
    Some(OsString::from(text))
}

#[test]
fn sizes_can_have_units() {
    for (text, bytes) in [
        ("0", 0),
        ("500", 500),
        ("1K", 1024),
        ("10m", 10 << 20),
        ("2GiB", 2 << 30),
        ("1tb", 1 << 40),
        ("7B", 7),
    ] {
        assert_eq!(size(given(text)), Ok(bytes), "{text}");
    }
}

#[test]
fn bad_sizes_are_errors() {
    for text in ["", "M", "-1", "1.5G", "10X", "1 M", "99999999999999999999", "99999999999T"] {
        assert!(size(given(text)).is_err(), "{text:?} was accepted");
    }
    assert!(size(None).is_err());
}

#[test]
fn days_and_types_are_checked() {
    assert_eq!(days("--older-than", given("365")), Ok(365));
    assert!(days("--older-than", given("-1")).is_err());
    assert_eq!(file_type(given("video")), Ok(FileType::Video));
    assert!(file_type(given("film")).unwrap_err().contains("video"));
    assert_eq!(topic(given("types")), Ok(Topic::Types));
    assert!(topic(given("all")).is_err());
}
