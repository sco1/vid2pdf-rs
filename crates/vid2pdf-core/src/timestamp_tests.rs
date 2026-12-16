use super::*;

#[test]
fn plain_seconds() {
    assert_eq!(parse_timestamp("90"), Some(90.0));
    assert_eq!(parse_timestamp("0"), Some(0.0));
}

#[test]
fn fractional_seconds() {
    assert_eq!(parse_timestamp("90.25"), Some(90.25));
}

#[test]
fn plain_seconds_may_exceed_sixty() {
    assert_eq!(parse_timestamp("3600"), Some(3600.0));
}

#[test]
fn minutes_and_seconds() {
    assert_eq!(parse_timestamp("01:30"), Some(90.0));
    assert_eq!(parse_timestamp("1:30"), Some(90.0));
}

#[test]
fn hours_minutes_and_seconds() {
    assert_eq!(parse_timestamp("1:02:03"), Some(3723.0));
    assert_eq!(parse_timestamp("01:02:03.5"), Some(3723.5));
}

#[test]
fn hours_are_unbounded() {
    assert_eq!(parse_timestamp("100:00:00"), Some(360_000.0));
}

#[test]
fn surrounding_whitespace_is_ignored() {
    assert_eq!(parse_timestamp(" 1:30 "), Some(90.0));
}

#[test]
fn clock_components_must_be_below_sixty() {
    for text in ["1:60", "60:00", "1:60:00", "0:59.99", "1:00:60"] {
        let expected_ok = text == "0:59.99";
        assert_eq!(parse_timestamp(text).is_some(), expected_ok, "{text}");
    }
}

#[test]
fn only_seconds_may_be_fractional() {
    assert_eq!(parse_timestamp("1.5:30"), None);
    assert_eq!(parse_timestamp("1:1.5:30"), None);
}

#[test]
fn unsupported_forms_are_rejected() {
    let rejected = [
        "", "abc", ".5", "5.", "1.2.3", "-5", "+5", "1e3", "inf", "500ms", "5s", ":30", "1:",
        "1::30", "1:2:3:4",
    ];
    for text in rejected {
        assert_eq!(parse_timestamp(text), None, "{text}");
    }
}
