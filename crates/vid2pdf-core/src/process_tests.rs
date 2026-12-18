use super::*;
use crate::test_util::touch;

/// An exit status for a process that exited with code 1.
fn failed() -> ExitStatus {
    #[cfg(unix)]
    use std::os::unix::process::ExitStatusExt;
    #[cfg(windows)]
    use std::os::windows::process::ExitStatusExt;

    // Unix keeps the exit code in the second byte of the raw wait status
    let raw = if cfg!(windows) { 1 } else { 1 << 8 };
    ExitStatus::from_raw(raw)
}

#[test]
fn output_from_a_successful_run_is_accepted() {
    assert!(check_ffmpeg_output(true, ExitStatus::default(), "").is_ok());
}

#[test]
fn no_output_is_reported_even_when_ffmpeg_failed() {
    for status in [ExitStatus::default(), failed()] {
        let err = check_ffmpeg_output(false, status, "  past the end\n").unwrap_err();
        assert!(
            matches!(&err, Error::NoFramesExtracted { stderr } if stderr == "past the end"),
            "{err:?}"
        );
    }
}

#[test]
fn output_from_a_failed_run_is_an_ffmpeg_failure() {
    let err = check_ffmpeg_output(true, failed(), "Invalid argument\n").unwrap_err();
    assert!(
        matches!(&err, Error::FfmpegFailed { status, stderr }
            if !status.success() && stderr == "Invalid argument"),
        "{err:?}"
    );
}

#[test]
fn source_must_be_an_existing_file() {
    let dir = tempfile::tempdir().unwrap();
    let file = dir.path().join("clip.mp4");
    touch(&file);

    assert!(require_source(&file).is_ok());
    for source in [dir.path().join("missing.mp4"), dir.path().to_path_buf()] {
        let err = require_source(&source).unwrap_err();
        assert!(
            matches!(&err, Error::SourceNotFound(path) if *path == source),
            "{err:?}"
        );
    }
}
