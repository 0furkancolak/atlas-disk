use super::*;

#[test]
fn short_text_stays_as_it_is() {
    assert_eq!(shorten("name", 4), "name");
    assert_eq!(shorten("", 0), "");
}

#[test]
fn cut_text_ends_with_an_ellipsis_and_fits() {
    assert_eq!(shorten("abcdef", 4), "abc…");
    assert_eq!(shorten("abcdef", 1), "…");
    assert_eq!(shorten("abcdef", 0), "");
}

#[test]
fn wide_characters_are_never_split() {
    assert_eq!(shorten("音楽フォルダ", 4), "音…");
    assert_eq!(wrap("音楽", 3), ["音", "楽"]);
    assert_eq!(wrap("a音b", 1), ["a", "b"]);
}

#[test]
fn wrapped_lines_hold_the_whole_text() {
    assert_eq!(wrap("abcdefgh", 3), ["abc", "def", "gh"]);
    assert_eq!(wrap("", 3), [""]);
}

#[test]
fn limited_lines_mark_what_is_missing() {
    assert_eq!(wrap_at_most("abcdef", 3, 2), ["abc", "def"]);
    assert_eq!(wrap_at_most("abcdefgh", 3, 2), ["abc", "de…"]);
    assert!(wrap_at_most("abc", 3, 0).is_empty());
}
