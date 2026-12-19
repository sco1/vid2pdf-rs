use clap::CommandFactory;

use super::*;

/// Catches argument definition mistakes, such as clashing short flags, that clap otherwise reports
/// only when the arguments are parsed.
#[test]
fn cli_definition_is_valid() {
    Cli::command().debug_assert();
}

#[test]
fn no_frames_error_gains_ffmpeg_output() {
    let err = with_ffmpeg_output(
        CoreError::NoFramesExtracted {
            stderr: "Invalid data found".into(),
        }
        .into(),
    );
    assert_eq!(
        err.to_string(),
        "ffmpeg did not extract any frames, please check the start and end times\n\n\
         ffmpeg output:\nInvalid data found"
    );
}

#[test]
fn ffmpeg_failure_gains_ffmpeg_output() {
    let err = with_ffmpeg_output(
        CoreError::FfmpegFailed {
            status: process::ExitStatus::default(),
            stderr: "Invalid argument".into(),
        }
        .into(),
    );
    // The exit status is worded differently on each platform
    let text = err.to_string();
    assert!(text.starts_with("ffmpeg exited with "), "{text}");
    assert!(
        text.ends_with("\n\nffmpeg output:\nInvalid argument"),
        "{text}"
    );
}

#[test]
fn no_frames_error_without_output_is_unchanged() {
    let err = with_ffmpeg_output(
        CoreError::NoFramesExtracted {
            stderr: String::new(),
        }
        .into(),
    );
    assert!(
        matches!(
            err.downcast_ref::<CoreError>(),
            Some(CoreError::NoFramesExtracted { .. })
        ),
        "{err:?}"
    );
}

#[test]
fn other_errors_are_unchanged() {
    let core = with_ffmpeg_output(CoreError::FfmpegNotFound.into());
    assert!(
        matches!(
            core.downcast_ref::<CoreError>(),
            Some(CoreError::FfmpegNotFound)
        ),
        "{core:?}"
    );

    let other = with_ffmpeg_output(anyhow!("something else"));
    assert_eq!(other.to_string(), "something else");
}
