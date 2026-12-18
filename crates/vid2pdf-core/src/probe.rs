use std::path::Path;

use crate::{process::command, timestamp::parse_timestamp};

const FFPROBE_BIN: &str = if cfg!(windows) {
    "ffprobe.exe"
} else {
    "ffprobe"
};

/// Video properties reported by ffprobe.
///
/// A property can be `None` if ffprobe could not determine it, e.g. a file that's not actually a
/// video stream.
#[derive(Debug, Clone, Copy, PartialEq)]
#[non_exhaustive]
pub struct VideoInfo {
    /// Length of the first video stream, in seconds.
    pub duration: Option<f64>,
    /// Average frame rate of the first video stream, in frames per second.
    pub fps: Option<f64>,
}

/// Probe `source` for the length and frame rate of its first video stream using ffprobe.
///
/// ffprobe ships with ffmpeg, so it is expected in the same directory as `ffmpeg_exe`. A bare name
/// is assumed to be a `PATH` entry, and ffprobe will be looked up on the system `PATH` as well.
///
/// Video duration is determined according to the following precedence:
///   1. The video stream's length
///   2. The video stream's `DURATION` tag, e.g. MKV and WebM
///   3. The container's length; this may run past the last frame, e.g. when the audio is longer
///      than the video
///
/// Blocks while ffprobe runs. Probing should be brief, as only the file's headers are read.
///
/// Returns `None` if ffprobe cannot be run or exits unsuccessfully, e.g. because it is missing or
/// `source` is not a media file.
///
/// # Examples
/// ```no_run
/// use std::path::Path;
///
/// use vid2pdf_core::{probe_video, resolve_ffmpeg};
///
/// let ffmpeg = resolve_ffmpeg(None)?;
/// match probe_video(&ffmpeg, Path::new("clip.mp4")).and_then(|info| info.duration) {
///     Some(seconds) => println!("{seconds:.1} s long"),
///     None => println!("unknown length"),
/// }
/// # Ok::<(), vid2pdf_core::Error>(())
/// ```
pub fn probe_video(ffmpeg_exe: &Path, source: &Path) -> Option<VideoInfo> {
    let ffprobe = ffmpeg_exe.with_file_name(FFPROBE_BIN);
    let output = command(ffprobe)
        // Log only errors, hiding the version banner and warnings about the file
        .args(["-v", "error"])
        // Report only the first video stream; the container's entries are reported regardless
        .args(["-select_streams", "v:0"])
        // From the first video stream: average frame rate, length, and DURATION tag
        // From the container: length
        .args([
            "-show_entries",
            "stream=avg_frame_rate,duration:stream_tags=DURATION:format=duration",
        ])
        // Flat output names each value by section, so we can tell the stream and container apart
        .args(["-of", "flat"])
        .arg(source)
        .output()
        .ok()?;

    if !output.status.success() {
        return None;
    }
    Some(parse_probe_output(&String::from_utf8_lossy(&output.stdout)))
}

/// Parse ffprobe's flat output, e.g. `streams.stream.0.duration="12.5"`, into [`VideoInfo`].
///
/// Unknown keys are ignored, and values ffprobe reports as unknown (`N/A`, or a `0/0` frame rate)
/// become `None`.
///
/// Video duration is determined according to the following precedence:
///   1. The video stream's length
///   2. The video stream's `DURATION` tag, e.g. MKV and WebM
///   3. The container's length
fn parse_probe_output(output: &str) -> VideoInfo {
    let (mut stream, mut tag, mut container, mut fps) = (None, None, None, None);

    for line in output.lines() {
        let Some((key, value)) = line.trim().split_once('=') else {
            continue;
        };
        let value = value.trim_matches('"');
        match key {
            "streams.stream.0.avg_frame_rate" => fps = parse_rate(value),
            "streams.stream.0.duration" => stream = parse_positive(value),
            "format.duration" => container = parse_positive(value),
            // Tag names keep the case the file gives them
            key if key.eq_ignore_ascii_case("streams.stream.0.tags.DURATION") => {
                tag = parse_timestamp(value).filter(|seconds| *seconds > 0.0);
            }
            _ => {}
        }
    }

    VideoInfo {
        duration: stream.or(tag).or(container),
        fps,
    }
}

/// Parse a frame rate given as a fraction, e.g. `30000/1001`.
fn parse_rate(value: &str) -> Option<f64> {
    let (numerator, denominator) = value.split_once('/')?;
    let rate = parse_positive(numerator)? / parse_positive(denominator)?;
    rate.is_finite().then_some(rate)
}

/// Parse a finite, positive number, rejecting `N/A` and other non-numeric values.
fn parse_positive(value: &str) -> Option<f64> {
    value
        .parse::<f64>()
        .ok()
        .filter(|v| v.is_finite() && *v > 0.0)
}

#[cfg(test)]
#[path = "probe_tests.rs"]
mod tests;
