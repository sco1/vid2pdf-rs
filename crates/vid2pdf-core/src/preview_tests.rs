use std::path::PathBuf;

use super::*;

/// The value following `flag` in `args`, if `flag` is present.
fn value_after<'a>(args: &'a [OsString], flag: &str) -> Option<&'a OsString> {
    let index = args.iter().position(|arg| arg == flag)?;
    args.get(index + 1)
}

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
fn writes_one_png_frame_to_stdout() {
    let args = grab_args(Path::new("clip.mp4"), "0", 640);
    assert_eq!(value_after(&args, "-frames:v").unwrap(), "1");
    assert_eq!(value_after(&args, "-c:v").unwrap(), "png");
    assert_eq!(value_after(&args, "-f").unwrap(), "image2pipe");
    assert_eq!(args.last().unwrap(), "pipe:1");
}

#[test]
fn scales_to_fit_the_max_edge() {
    let args = grab_args(Path::new("clip.mp4"), "0", 960);
    let filter = value_after(&args, "-vf").unwrap().to_str().unwrap();
    assert!(filter.contains("'min(iw,960)':'min(ih,960)'"), "{filter}");
    assert!(
        filter.contains("force_original_aspect_ratio=decrease"),
        "{filter}"
    );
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
    std::fs::write(&source, b"").unwrap();
    let ffmpeg: PathBuf = dir.path().join("no-such-ffmpeg");

    let err = grab_frame(&ffmpeg, &source, "0", 640).unwrap_err();
    assert!(matches!(err, Error::FfmpegLaunch { path, .. } if path == ffmpeg));
}
