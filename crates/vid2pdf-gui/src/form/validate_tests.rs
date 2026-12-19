use super::*;

#[test]
fn blank_times_are_valid() {
    assert_eq!(time_error("", ""), None);
    assert_eq!(time_error("  ", "\t"), None);
}

/// The accepted forms are tested in core's `parse_timestamp`; this checks how the form reports
/// them.
#[test]
fn parsed_times_are_valid_and_unparsed_times_report_the_format() {
    assert_eq!(time_error("1:05.5", "90"), None);
    assert_eq!(time_error("500ms", ""), Some(TIME_FORMAT_ERROR));
    assert_eq!(time_error("", "1:75"), Some(TIME_FORMAT_ERROR));
}

#[test]
fn end_must_follow_start() {
    assert_eq!(time_error("2:00", "1:00"), Some("End must be after Start"));
    assert_eq!(time_error("1:00", "60"), Some("End must be after Start"));
    assert_eq!(time_error("1:00", "1:00.5"), None);
}
