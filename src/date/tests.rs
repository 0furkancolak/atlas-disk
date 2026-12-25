use super::*;

#[test]
fn days_are_named_correctly() {
    for (days, expected) in [
        (0, "1970-01-01"),
        (-1, "1969-12-31"),
        (11_016, "2000-02-29"),
        (11_017, "2000-03-01"),
        (19_782, "2024-02-29"),
        (20_818, "2026-12-31"),
        (47_541, "2100-03-01"),
    ] {
        assert_eq!(day(days * SECONDS_PER_DAY), expected);
        assert_eq!(day(days * SECONDS_PER_DAY + SECONDS_PER_DAY - 1), expected);
    }
}

#[test]
fn extreme_times_do_not_overflow() {
    for seconds in [i64::MIN, i64::MAX] {
        assert!(!day(seconds).is_empty());
    }
    assert_eq!(days_between(i64::MIN, i64::MAX), u32::MAX);
}

#[test]
fn ages_are_full_days_and_never_negative() {
    assert_eq!(days_between(0, SECONDS_PER_DAY - 1), 0);
    assert_eq!(days_between(0, SECONDS_PER_DAY), 1);
    assert_eq!(days_between(SECONDS_PER_DAY * 5, 0), 0);
}
