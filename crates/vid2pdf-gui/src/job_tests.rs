use std::{io, path::Path};

use super::*;

#[test]
fn no_frames_error_keeps_ffmpeg_output_as_details() {
    let err = JobError::from(Error::NoFramesExtracted {
        stderr: "Invalid data found".into(),
    });
    assert_eq!(
        err.message,
        "ffmpeg did not extract any frames, please check the start and end times"
    );
    assert_eq!(err.details.as_deref(), Some("Invalid data found"));
}

#[test]
fn empty_ffmpeg_output_has_no_details() {
    let err = JobError::from(Error::NoFramesExtracted {
        stderr: String::new(),
    });
    assert_eq!(err.details, None);
}

#[test]
fn message_includes_underlying_causes() {
    let err = JobError::from(Error::PdfWrite {
        path: "out.pdf".into(),
        source: io::Error::other("file is locked"),
    });
    assert_eq!(
        err.message,
        "failed to write PDF to 'out.pdf': file is locked"
    );
    assert_eq!(err.details, None);
}

#[test]
fn missing_source_fails_without_starting_ffmpeg() {
    let request = JobRequest {
        ffmpeg: "ffmpeg-that-is-never-run".into(),
        source: Path::new("no-such-video.mp4").into(),
        out_file: "no-such-video.pdf".into(),
        options: ExtractOptions::default(),
        estimated_frames: None,
    };
    let cancel = AtomicBool::new(false);

    let result = run(&request, &cancel, &|_| {});
    assert!(
        matches!(&result, JobResult::Failed(err) if err.message.starts_with("source video does not exist")),
        "{result:?}"
    );
}
