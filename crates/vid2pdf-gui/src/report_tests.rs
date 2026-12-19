use std::{io, process::ExitStatus};

use super::*;

#[test]
fn no_frames_error_keeps_ffmpeg_output_as_details() {
    let report = ErrorReport::from(Error::NoFramesExtracted {
        stderr: "Invalid data found".into(),
    });
    assert_eq!(
        report.message,
        "ffmpeg did not extract any frames, please check the start and end times"
    );
    assert_eq!(report.details.as_deref(), Some("Invalid data found"));
}

#[test]
fn ffmpeg_failure_keeps_only_its_status_in_the_message() {
    let report = ErrorReport::from(Error::FfmpegFailed {
        status: ExitStatus::default(),
        stderr: "Invalid argument".into(),
    });
    assert!(
        !report.message.contains("Invalid argument"),
        "{}",
        report.message
    );
    assert_eq!(report.details.as_deref(), Some("Invalid argument"));
}

#[test]
fn message_includes_underlying_causes() {
    let report = ErrorReport::from(Error::PdfWrite {
        path: "out.pdf".into(),
        source: io::Error::other("file is locked"),
    });
    assert_eq!(
        report.message,
        "failed to write PDF to 'out.pdf': file is locked"
    );
    assert_eq!(report.details, None);
}
