use super::*;

#[test]
fn missing_frame_has_a_short_message() {
    let report = describe_error(Error::NoFramesExtracted {
        stderr: "detail".into(),
    });
    assert_eq!(report.message, "No frame at this time");
    assert_eq!(report.details.as_deref(), Some("detail"));
}

#[test]
fn invalid_png_is_reported() {
    let report = decode_png(b"not a png").unwrap_err();
    assert_eq!(report.message, "The preview frame could not be decoded");
}
