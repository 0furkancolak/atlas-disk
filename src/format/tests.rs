use std::ffi::OsStr;

use super::*;

#[test]
fn sizes_use_the_largest_fitting_unit() {
    let cases = [
        (0, "0 B"),
        (1023, "1023 B"),
        (1024, "1.0 KiB"),
        (1536, "1.5 KiB"),
        (1024 * 1024 - 1, "1.0 MiB"),
        (5 * 1024 * 1024 * 1024, "5.0 GiB"),
        (u64::MAX, "16.0 EiB"),
    ];
    for (bytes, expected) in cases {
        assert_eq!(size(bytes), expected);
    }
}

#[test]
fn percent_of_nothing_is_zero() {
    assert_eq!(percent(0, 0), "0.0%");
    assert_eq!(percent(1, 4), "25.0%");
}

#[test]
fn counts_agree_with_their_noun() {
    assert_eq!(count(1, "folder"), "1 folder");
    assert_eq!(count(0, "folder"), "0 folders");
}

#[test]
fn names_lose_escape_sequences_and_line_breaks() {
    assert_eq!(clean_name(OsStr::new("a\x1b[31m\nb")), "a\u{fffd}[31m\u{fffd}b");
    #[cfg(unix)]
    assert_eq!(clean_name(std::os::unix::ffi::OsStrExt::from_bytes(b"x\xff")), "x\u{fffd}");
    #[cfg(windows)]
    {
        let half_a_pair: std::ffi::OsString = std::os::windows::ffi::OsStringExt::from_wide(&[0x78, 0xd800]);
        assert_eq!(clean_name(&half_a_pair), "x\u{fffd}");
    }
    assert_eq!(clean_name(OsStr::new("şarkı 🎵")), "şarkı 🎵");
}

#[test]
fn differences_have_a_sign() {
    assert_eq!(difference(2048), "+2.0 KiB");
    assert_eq!(difference(-5), "-5 B");
    assert_eq!(difference(0), "+0 B");
}
