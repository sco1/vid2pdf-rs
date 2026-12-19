use super::*;
use crate::test_util::assert_close;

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

#[test]
fn format_minutes_and_seconds() {
    assert_eq!(format_timestamp(0.0), "0:00.000");
    assert_eq!(format_timestamp(65.5), "1:05.500");
    assert_eq!(format_timestamp(599.999), "9:59.999");
}

#[test]
fn format_from_one_hour() {
    assert_eq!(format_timestamp(3600.0), "1:00:00.000");
    assert_eq!(format_timestamp(36_000.25), "10:00:00.250");
}

#[test]
fn format_rounds_down_to_the_millisecond() {
    // A frame at 31/30 s is formatted at or before its time, never after
    assert_eq!(format_timestamp(31.0 / 30.0), "0:01.033");
    assert_eq!(format_timestamp(1.0339), "0:01.033");
}

#[test]
fn format_absorbs_floating_point_error() {
    assert_eq!(format_timestamp(60.0 * (1.0 / 30.0)), "0:02.000");
    assert_eq!(format_timestamp(1.999_999_999_999_999_8), "0:02.000");
}

#[test]
fn format_negative_and_non_finite_as_zero() {
    for seconds in [-1.0, f64::NAN, f64::INFINITY, f64::NEG_INFINITY] {
        assert_eq!(format_timestamp(seconds), "0:00.000", "{seconds}");
    }
}

#[test]
fn durations_round_to_whole_seconds() {
    assert_eq!(format_duration(0.0), "0:00");
    assert_eq!(format_duration(65.4), "1:05");
    assert_eq!(format_duration(59.5), "1:00");
}

#[test]
fn durations_show_hours_from_one_hour() {
    assert_eq!(format_duration(3599.0), "59:59");
    assert_eq!(format_duration(3605.0), "1:00:05");
}

#[test]
fn negative_and_nan_durations_format_as_zero() {
    for seconds in [-5.0, f64::NAN] {
        assert_eq!(format_duration(seconds), "0:00", "{seconds}");
    }
}

#[test]
fn formatted_times_parse_back() {
    for seconds in [0.0, 0.5, 59.999, 65.5, 3599.999, 3605.125, 100_000.0] {
        let parsed = parse_timestamp(&format_timestamp(seconds)).unwrap();
        assert_close!(parsed, seconds, 1e-9, "formatted from {seconds}");
    }
}
