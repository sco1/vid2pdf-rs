use std::{fmt, path::Path};

use crate::{
    ffmpeg::ExtractOptions,
    probe::{VideoInfo, probe_video},
    timestamp::parse_timestamp,
};

/// Estimated frame count above which a request needs confirmation.
const MAX_FRAMES: f64 = 3600.0;

/// Requested span above which a request needs confirmation when the frame rate is unknown.
///
/// Equivalent to [`MAX_FRAMES`] at 30 frames per second.
const MAX_SPAN_SECONDS: f64 = 120.0;

/// Whether an extraction request is small enough to run without confirmation.
#[derive(Debug, Clone, Copy, PartialEq)]
pub enum SizeCheck {
    /// The request is within the limits, or its size could not be determined.
    Proceed,
    /// The request exceeds the limits and should be confirmed before extracting.
    Confirm(LargeRequest),
}

/// Size of an extraction request that exceeds the limits.
///
/// Its [`Display`](fmt::Display) output describes the request for use in a confirmation prompt,
/// e.g. `~5400 frames (3:00 at 30 fps)`, or `a 3:00 span` when the frame rate is unknown.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct LargeRequest {
    /// Length of the requested span, in seconds.
    pub span_seconds: f64,
    /// Average frame rate of the source video, if known.
    pub fps: Option<f64>,
}

impl LargeRequest {
    /// Estimated number of frames the request will extract, if the frame rate is known.
    pub fn estimated_frames(&self) -> Option<u64> {
        self.fps.map(|fps| (self.span_seconds * fps).round() as u64)
    }
}

impl fmt::Display for LargeRequest {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let span = format_clock(self.span_seconds);
        match (self.estimated_frames(), self.fps) {
            (Some(frames), Some(fps)) => {
                write!(f, "~{frames} frames ({span} at {} fps)", format_fps(fps))
            }
            _ => write!(f, "a {span} span"),
        }
    }
}

/// Check whether extracting `source` with `opts` is large enough to need confirmation.
///
/// The source is probed with ffprobe, which should be located alongside `ffmpeg_exe`, for its
/// duration and frame rate. The requested span runs from the start time (default `0`) to the end
/// time, or to the video's duration if no end time is given; an end time past the duration is
/// capped to it.
///
/// * If the frame rate is known, the request needs confirmation when the estimated frame count
///   exceeds 3600.
/// * Otherwise, it needs confirmation when the span exceeds 120 seconds.
/// * If the span cannot be determined, e.g. a timestamp cannot be parsed, or there is no end time
///   and ffprobe is unavailable, the request proceeds without confirmation.
///
/// # Examples
/// ```no_run
/// use std::path::Path;
///
/// use vid2pdf_core::{ExtractOptions, FrameFormat, SizeCheck, check_request, resolve_ffmpeg};
///
/// let ffmpeg = resolve_ffmpeg(None)?;
/// let opts = ExtractOptions { start: None, end: Some("2:30".into()), format: FrameFormat::Jpeg };
///
/// if let SizeCheck::Confirm(request) = check_request(&ffmpeg, Path::new("clip.mp4"), &opts) {
///     println!("This will extract {request}");
/// }
/// # Ok::<(), anyhow::Error>(())
/// ```
pub fn check_request(ffmpeg_exe: &Path, source: &Path, opts: &ExtractOptions) -> SizeCheck {
    let info = probe_video(ffmpeg_exe, source);
    assess(opts.start.as_deref(), opts.end.as_deref(), info)
}

/// Decide whether a request needs confirmation from its timestamps and probed video properties.
fn assess(start: Option<&str>, end: Option<&str>, info: Option<VideoInfo>) -> SizeCheck {
    let duration = info.and_then(|i| i.duration);
    let fps = info.and_then(|i| i.fps);

    let Some(span_seconds) = requested_span(start, end, duration) else {
        return SizeCheck::Proceed;
    };

    let too_large = match fps {
        Some(fps) => span_seconds * fps > MAX_FRAMES,
        None => span_seconds > MAX_SPAN_SECONDS,
    };

    if too_large {
        SizeCheck::Confirm(LargeRequest { span_seconds, fps })
    } else {
        SizeCheck::Proceed
    }
}

/// Length of the requested span in seconds, or `None` if it cannot be determined.
fn requested_span(start: Option<&str>, end: Option<&str>, duration: Option<f64>) -> Option<f64> {
    let start = match start {
        Some(text) => parse_timestamp(text)?,
        None => 0.0,
    };
    let end = match end {
        Some(text) => parse_timestamp(text)?,
        None => duration?,
    };
    let end = duration.map_or(end, |d| end.min(d));

    Some((end - start).max(0.0))
}

/// Format seconds as `M:SS`, or `H:MM:SS` from one hour, rounding to the nearest second.
fn format_clock(seconds: f64) -> String {
    let total = seconds.round() as u64;
    let (hours, minutes, seconds) = (total / 3600, (total / 60) % 60, total % 60);
    if hours > 0 {
        format!("{hours}:{minutes:02}:{seconds:02}")
    } else {
        format!("{minutes}:{seconds:02}")
    }
}

/// Format a frame rate without decimals when it is whole, e.g. `30`, otherwise as `29.97`.
fn format_fps(fps: f64) -> String {
    if (fps - fps.round()).abs() < 0.005 {
        format!("{fps:.0}")
    } else {
        format!("{fps:.2}")
    }
}

#[cfg(test)]
#[path = "size_check_tests.rs"]
mod tests;
