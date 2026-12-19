use super::*;

#[test]
fn ffmpeg_failure_message_leaves_out_its_output() {
    let err = Error::FfmpegFailed {
        status: ExitStatus::default(),
        stderr: "Invalid argument".into(),
    };
    assert!(!err.to_string().contains("Invalid argument"), "{err}");
    assert_eq!(err.ffmpeg_stderr(), Some("Invalid argument"));
}

#[test]
fn empty_ffmpeg_output_is_none() {
    let failed = Error::FfmpegFailed {
        status: ExitStatus::default(),
        stderr: String::new(),
    };
    let no_frames = Error::NoFramesExtracted {
        stderr: String::new(),
    };
    assert_eq!(failed.ffmpeg_stderr(), None);
    assert_eq!(no_frames.ffmpeg_stderr(), None);
}

#[test]
fn other_errors_have_no_ffmpeg_output() {
    let err = Error::SourceNotFound("clip.mp4".into());
    assert_eq!(err.ffmpeg_stderr(), None);
}
