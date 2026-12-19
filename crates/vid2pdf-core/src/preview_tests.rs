use std::path::PathBuf;

use super::*;
use crate::{error::Error, test_util::touch};

#[test]
fn seeks_before_the_input_as_extraction_does() {
    let args = grab_args(Path::new("clip.mp4"), "1:05.500", 640);
    let seek = args.iter().position(|arg| arg == "-ss").unwrap();
    let input = args.iter().position(|arg| arg == "-i").unwrap();

    assert!(seek < input, "-ss must be an input option");
    assert_eq!(args[seek + 1], "1:05.500");
    assert_eq!(args[input + 1], "clip.mp4");
}

#[test]
fn missing_source_is_reported() {
    let dir = tempfile::tempdir().unwrap();
    let source = dir.path().join("missing.mp4");
    let err = grab_frame(Path::new("ffmpeg"), &source, "0", 640).unwrap_err();
    assert!(matches!(err, Error::SourceNotFound(path) if path == source));
}

#[test]
fn missing_ffmpeg_is_a_launch_error() {
    let dir = tempfile::tempdir().unwrap();
    let source = dir.path().join("clip.mp4");
    touch(&source);
    let ffmpeg: PathBuf = dir.path().join("no-such-ffmpeg");

    let err = grab_frame(&ffmpeg, &source, "0", 640).unwrap_err();
    assert!(matches!(err, Error::FfmpegLaunch { path, .. } if path == ffmpeg));
}
