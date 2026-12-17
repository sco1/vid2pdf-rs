use std::path::Path;

use crate::process::command;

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
    /// Container duration, in seconds.
    pub duration: Option<f64>,
    /// Average frame rate of the first video stream, in frames per second.
    pub fps: Option<f64>,
}

/// Probe `source` for its duration and frame rate using ffprobe.
///
/// ffprobe ships with ffmpeg, so it is expected in the same directory as `ffmpeg_exe`. A bare name
/// is assumed to be a `PATH` entry, and ffprobe will be looked up on the system `PATH` as well.
///
/// This blocks while ffprobe runs, which should be brief as only the file's headers are read.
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
        .args(["-v", "error", "-select_streams", "v:0"])
        .args(["-show_entries", "stream=avg_frame_rate:format=duration"])
        .args(["-of", "default=noprint_wrappers=1"])
        .arg(source)
        .output()
        .ok()?;

    if !output.status.success() {
        return None;
    }
    Some(parse_probe_output(&String::from_utf8_lossy(&output.stdout)))
}

/// Parse ffprobe's `key=value` output into [`VideoInfo`].
///
/// Unknown keys are ignored, and values ffprobe reports as unknown (`N/A`, or a `0/0` frame rate)
/// become `None`.
fn parse_probe_output(output: &str) -> VideoInfo {
    let mut info = VideoInfo {
        duration: None,
        fps: None,
    };

    for line in output.lines() {
        match line.trim().split_once('=') {
            Some(("duration", value)) => info.duration = parse_positive(value),
            Some(("avg_frame_rate", value)) => info.fps = parse_rate(value),
            _ => {}
        }
    }
    info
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
